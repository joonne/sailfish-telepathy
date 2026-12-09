//! Registers this device with Signal through Presage.

use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use presage::Manager;
use presage::libsignal_service::configuration::SignalServers;
use presage::libsignal_service::prelude::phonenumber;
use presage::libsignal_service::push_service::ServiceError;
use presage::manager::{Confirmation, RegistrationOptions};
use presage::model::identity::OnNewIdentity;
use presage::pin::Pin;
use presage::store::StateStore;
use presage_store_sqlite::SqliteStore;
use tokio::sync::{mpsc, oneshot};

use crate::forget::{SETTINGS, forget_account, sweep};
use crate::pin::{PinFailure, pin_failure_for};
use crate::registration::{Event, Failure};
use crate::service::Registrar;

/// Registers a new primary device with Signal. Presage's futures are not
/// `Send`, so it runs on its own thread; this handle forwards requests to it.
pub struct PresageRegistrar {
    requests: mpsc::UnboundedSender<Request>,
    root: PathBuf,
    /// The session bus, where Mission Control lists the accounts.
    connection: zbus::Connection,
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
    SetPin {
        phone: String,
        pin: Pin,
        reply: oneshot::Sender<Result<(), PinFailure>>,
    },
    HasPin {
        phone: String,
        reply: oneshot::Sender<bool>,
    },
}

impl PresageRegistrar {
    /// Starts the Presage thread. Each phone number's store is kept under `root`.
    pub fn spawn(root: PathBuf, connection: zbus::Connection) -> Self {
        let (requests, receiver) = mpsc::unbounded_channel();
        let thread_root = root.clone();
        std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            let local = tokio::task::LocalSet::new();
            runtime.block_on(local.run_until(serve_requests(thread_root, receiver)));
        });
        PresageRegistrar {
            requests,
            root,
            connection,
        }
    }

    /// Hands `request` to the Presage thread; `lost` if it never answers.
    async fn ask<T>(&self, request: impl FnOnce(oneshot::Sender<T>) -> Request, lost: T) -> T {
        let (reply, answer) = oneshot::channel();
        if self.requests.send(request(reply)).is_err() {
            return lost;
        }
        answer.await.unwrap_or(lost)
    }
}

impl Registrar for PresageRegistrar {
    async fn register(&self, phone: String, captcha: Option<String>) -> Event {
        // A store left by an account removed from Settings' list would refuse
        // the registration as already registered.
        sweep(&self.connection, &self.root).await;
        self.ask(
            |reply| Request::Register {
                phone,
                captcha,
                reply,
            },
            Event::Failed(Failure::Other),
        )
        .await
    }

    async fn confirm(&self, code: String) -> Event {
        self.ask(
            |reply| Request::Confirm { code, reply },
            Event::Failed(Failure::Other),
        )
        .await
    }

    async fn set_pin(&self, phone: String, pin: Pin) -> Result<(), PinFailure> {
        self.ask(
            |reply| Request::SetPin { phone, pin, reply },
            Err(PinFailure::Other),
        )
        .await
    }

    async fn has_pin(&self, phone: String) -> bool {
        self.ask(|reply| Request::HasPin { phone, reply }, false)
            .await
    }

    async fn forget(&self, phone: String) {
        forget_account(&self.connection, &self.root, &phone, SETTINGS).await;
    }
}

async fn serve_requests(root: PathBuf, mut requests: mpsc::UnboundedReceiver<Request>) {
    let mut confirmation = None;
    while let Some(request) = requests.recv().await {
        match request {
            Request::Register {
                phone,
                captcha,
                mut reply,
            } => {
                let Ok(store) = open_store(&root, &phone).await else {
                    let _ = reply.send(Event::Failed(Failure::Other));
                    continue;
                };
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
            // Runs to the end: a backup cut short is left half done.
            Request::SetPin { phone, pin, reply } => {
                let _ = reply.send(set_pin(&root, &phone, &pin).await);
            }
            Request::HasPin { phone, reply } => {
                let _ = reply.send(has_pin(&root, &phone).await);
            }
        }
    }
}

/// Opens the phone number's store. No passphrase: the store relies on the
/// encrypted home partition (docs/signal-architecture.md, open question 1).
async fn open_store(root: &Path, phone: &str) -> Result<SqliteStore, ()> {
    let path = prepare_store(root, phone).map_err(|_| ())?;
    let path = path.to_str().ok_or(())?;
    SqliteStore::open_with_passphrase(path, None, OnNewIdentity::Trust)
        .await
        .map_err(|_| ())
}

/// Whether the number has a store here. Check before opening one for
/// anything but registering: opening creates it.
fn has_store(root: &Path, phone: &str) -> bool {
    root.join(phone).join("store.db3").exists()
}

/// Whether the number's store keeps registration lock on.
async fn has_pin(root: &Path, phone: &str) -> bool {
    if !has_store(root, phone) {
        return false;
    }
    match open_store(root, phone).await {
        Ok(store) => store.registration_lock().await.unwrap_or(false),
        Err(()) => false,
    }
}

/// Backs the registered number's account key up under `pin`, then turns
/// registration lock on.
async fn set_pin(root: &Path, phone: &str, pin: &Pin) -> Result<(), PinFailure> {
    if !has_store(root, phone) {
        return Err(PinFailure::NotRegistered);
    }
    let store = open_store(root, phone)
        .await
        .map_err(|()| PinFailure::Other)?;
    let mut manager = Manager::load_registered(store)
        .await
        .map_err(|error| pin_failure_for(&error))?;
    manager
        .back_up_account_key(pin)
        .await
        .map_err(|error| pin_failure_for(&error))?;
    manager
        .turn_on_registration_lock()
        .await
        .map_err(|error| pin_failure_for(&error))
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

/// Creates `<root>/<phone>/`, readable only by this user, and returns the
/// store path inside it.
pub fn prepare_store(root: &Path, phone: &str) -> std::io::Result<PathBuf> {
    let directory = root.join(phone);
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)?;
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700))?;
    Ok(directory.join("store.db3"))
}

/// A wait Signal gave, in whole seconds; a negative one is no wait to report.
fn seconds(wait: i64) -> Option<u64> {
    u64::try_from(wait).ok()
}

/// The registration event a Presage error stands for.
pub fn event_for<S: std::error::Error>(error: &presage::Error<S>) -> Event {
    match error {
        presage::Error::CaptchaRequired => Event::CaptchaRequired,
        presage::Error::AlreadyRegisteredError => Event::Failed(Failure::AlreadyOnThisPhone),
        presage::Error::RequestingCodeForbidden(session) if session.captcha_required() => {
            Event::CaptchaRequired
        }
        presage::Error::UnverifiedRegistrationSession => Event::Failed(Failure::CodeRejected),
        presage::Error::ServiceError(ServiceError::RateLimitExceeded { retry_after }) => {
            Event::Failed(Failure::RateLimited {
                retry_after: retry_after.and_then(|wait| seconds(wait.num_seconds())),
            })
        }
        // The session's own countdown stands in when Signal sends no Retry-After.
        presage::Error::ServiceError(ServiceError::VerificationSessionRateLimited {
            session,
            retry_after,
        }) => Event::Failed(Failure::RateLimited {
            retry_after: retry_after
                .and_then(|wait| seconds(wait.num_seconds()))
                .or_else(|| session.next_sms.and_then(|wait| seconds(wait.into()))),
        }),
        // Signal gives the remaining time in milliseconds.
        presage::Error::ServiceError(ServiceError::Locked(lock)) => {
            Event::Failed(Failure::RegistrationLocked {
                runs_out_in: lock.time_remaining.map(|ms| ms.div_ceil(1000)),
            })
        }
        presage::Error::RequestingCodeForbidden(_) | presage::Error::PushChallengeRequired => {
            Event::Failed(Failure::CodeRefused)
        }
        presage::Error::ServiceError(error) if unreachable(error) => {
            Event::Failed(Failure::Unreachable)
        }
        _ => Event::Failed(Failure::Other),
    }
}

/// Signal could not be reached, rather than refusing.
pub(crate) fn unreachable(error: &ServiceError) -> bool {
    matches!(
        error,
        ServiceError::Timeout { .. }
            | ServiceError::SendError { .. }
            | ServiceError::WsError(_)
            | ServiceError::WsClosing { .. }
            | ServiceError::IO(_)
    )
}
