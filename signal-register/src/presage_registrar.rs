//! Registers this device with Signal through Presage.

use presage::Manager;
use presage::libsignal_service::configuration::SignalServers;
use presage::libsignal_service::prelude::phonenumber;
use presage::libsignal_service::push_service::ServiceError;
use presage::manager::{Confirmation, RegistrationOptions};
use presage::model::identity::OnNewIdentity;
use presage_store_sqlite::SqliteStore;
use tokio::sync::{mpsc, oneshot};

use crate::registration::{Event, Failure};
use crate::service::Registrar;

/// Registers a new primary device with Signal. Presage's futures are not
/// `Send`, so it runs on its own thread; this handle forwards requests to it.
pub struct PresageRegistrar {
    requests: mpsc::UnboundedSender<Request>,
}

enum Request {
    Register {
        phone: String,
        captcha: Option<String>,
        reply: oneshot::Sender<Event>,
    },
    Confirm {
        code: String,
        reply: oneshot::Sender<Event>,
    },
}

impl PresageRegistrar {
    /// Starts the Presage thread, which opens the store at `path`.
    pub fn spawn(path: String, passphrase: Option<String>) -> Self {
        let (requests, receiver) = mpsc::unbounded_channel();
        std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let local = tokio::task::LocalSet::new();
            runtime.block_on(local.run_until(serve_requests(path, passphrase, receiver)));
        });
        PresageRegistrar { requests }
    }

    async fn ask(&self, request: impl FnOnce(oneshot::Sender<Event>) -> Request) -> Event {
        let (reply, answer) = oneshot::channel();
        if self.requests.send(request(reply)).is_err() {
            return Event::Failed(Failure::Other);
        }
        answer.await.unwrap_or(Event::Failed(Failure::Other))
    }
}

impl Registrar for PresageRegistrar {
    async fn register(&self, phone: String, captcha: Option<String>) -> Event {
        self.ask(|reply| Request::Register {
            phone,
            captcha,
            reply,
        })
        .await
    }

    async fn confirm(&self, code: String) -> Event {
        self.ask(|reply| Request::Confirm { code, reply }).await
    }
}

async fn serve_requests(
    path: String,
    passphrase: Option<String>,
    mut requests: mpsc::UnboundedReceiver<Request>,
) {
    // Dropping the requests answers each with a failure.
    let Ok(store) =
        SqliteStore::open_with_passphrase(&path, passphrase.as_deref(), OnNewIdentity::Trust).await
    else {
        return;
    };
    let mut confirmation = None;
    while let Some(request) = requests.recv().await {
        match request {
            Request::Register {
                phone,
                captcha,
                mut reply,
            } => {
                // A cancelled registration drops `reply`; stop talking to Signal then.
                tokio::select! {
                    event = register(&store, &phone, captcha.as_deref(), &mut confirmation) => {
                        let _ = reply.send(event);
                    }
                    () = reply.closed() => {}
                }
            }
            Request::Confirm { code, mut reply } => {
                tokio::select! {
                    event = confirm(code, &mut confirmation) => { let _ = reply.send(event); }
                    () = reply.closed() => {}
                }
            }
        }
    }
}

async fn register(
    store: &SqliteStore,
    phone: &str,
    captcha: Option<&str>,
    confirmation: &mut Option<Manager<SqliteStore, Confirmation>>,
) -> Event {
    let Ok(phone_number) = phonenumber::parse(None, phone) else {
        return Event::Failed(Failure::Other);
    };
    let options = RegistrationOptions {
        signal_servers: SignalServers::Production,
        phone_number,
        use_voice_call: false,
        captcha,
        // Never clear a store that is already registered.
        force: false,
    };
    match Manager::register(store.clone(), options).await {
        Ok(manager) => {
            *confirmation = Some(manager);
            Event::CodeSent
        }
        Err(error) => event_for(&error),
    }
}

async fn confirm(
    code: String,
    confirmation: &mut Option<Manager<SqliteStore, Confirmation>>,
) -> Event {
    let Some(manager) = confirmation.take() else {
        return Event::Failed(Failure::Other);
    };
    match manager.confirm_verification_code(code).await {
        Ok(_) => Event::Registered,
        Err(error) => event_for(&error),
    }
}

/// The registration event a Presage error stands for.
pub fn event_for<S: std::error::Error>(error: &presage::Error<S>) -> Event {
    match error {
        presage::Error::CaptchaRequired => Event::CaptchaRequired,
        presage::Error::RequestingCodeForbidden(session) if session.captcha_required() => {
            Event::CaptchaRequired
        }
        presage::Error::UnverifiedRegistrationSession => Event::Failed(Failure::CodeRejected),
        presage::Error::ServiceError(ServiceError::RateLimitExceeded { .. }) => {
            Event::Failed(Failure::RateLimited)
        }
        presage::Error::ServiceError(ServiceError::Locked(_)) => {
            Event::Failed(Failure::RegistrationLocked)
        }
        presage::Error::RequestingCodeForbidden(_) | presage::Error::PushChallengeRequired => {
            Event::Failed(Failure::CodeRefused)
        }
        presage::Error::ServiceError(
            ServiceError::Timeout { .. }
            | ServiceError::SendError { .. }
            | ServiceError::WsError(_)
            | ServiceError::WsClosing { .. }
            | ServiceError::IO(_),
        ) => Event::Failed(Failure::Unreachable),
        _ => Event::Failed(Failure::Other),
    }
}
