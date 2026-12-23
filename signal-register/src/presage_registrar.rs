//! Registers this device with Signal through Presage.

use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use presage::Manager;
use presage::libsignal_service::configuration::SignalServers;
use presage::libsignal_service::libsignal_account_keys::AccountEntropyPool;
use presage::libsignal_service::prelude::phonenumber;
use presage::libsignal_service::provisioning::ProvisioningError;
use presage::libsignal_service::push_service::ServiceError;
use presage::libsignal_service::websocket::registration::AuthCredentials;
use presage::manager::{
    Confirmation, PinRemovalError, Registered, RegistrationOptions, RestoreError, Verified,
    restore_svr_key,
};
use presage::model::identity::OnNewIdentity;
use presage::pin::Pin;
use presage::store::StateStore;
use presage_store_sqlite::SqliteStore;
use tokio::sync::{mpsc, oneshot};

use crate::forget::{SETTINGS, forget_account, sweep};
use crate::pin::{PinFailure, RemovalFailure, pin_failure_for, removal_failure_for};
use crate::registration::{Cause, Event, Failure};
use crate::service::Registrar;

/// Registers a new primary device with Signal, or links this one to
/// Signal on another phone. Presage's futures are not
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
    Unlock {
        pin: Pin,
        reply: oneshot::Sender<Event>,
    },
    Link {
        phone: String,
        again: bool,
        reply: oneshot::Sender<Event>,
    },
    AwaitLink {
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
    IsLinked {
        phone: String,
        reply: oneshot::Sender<bool>,
    },
    /// Takes the number's linked device off its account.
    Leave {
        phone: String,
        reply: oneshot::Sender<()>,
    },
    RemovePin {
        phone: String,
        reply: oneshot::Sender<Result<(), RemovalFailure>>,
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

    async fn link(&self, phone: String, again: bool) -> Event {
        sweep(&self.connection, &self.root).await;
        if again {
            // Linking clears no store, but a primary's must never be replaced.
            if !self.is_linked(phone.clone()).await {
                return Event::Failed(Failure::NotLinked);
            }
        } else if self.root.join(&phone).exists() {
            return Event::Failed(Failure::AlreadyOnThisPhone);
        }
        self.ask(
            |reply| Request::Link {
                phone,
                again,
                reply,
            },
            Event::Failed(Failure::Other),
        )
        .await
    }

    async fn await_link(&self) -> Event {
        self.ask(
            |reply| Request::AwaitLink { reply },
            Event::Failed(Failure::Other),
        )
        .await
    }

    async fn unlock(&self, pin: Pin) -> Event {
        self.ask(
            |reply| Request::Unlock { pin, reply },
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

    async fn is_linked(&self, phone: String) -> bool {
        self.ask(|reply| Request::IsLinked { phone, reply }, false)
            .await
    }

    async fn remove_pin(&self, phone: String) -> Result<(), RemovalFailure> {
        self.ask(
            |reply| Request::RemovePin { phone, reply },
            Err(RemovalFailure::Other),
        )
        .await
    }

    async fn forget(&self, phone: String) {
        let leaving = phone.clone();
        forget_account(&self.connection, &self.root, &phone, SETTINGS, || {
            self.ask(
                |reply| Request::Leave {
                    phone: leaving,
                    reply,
                },
                (),
            )
        })
        .await;
    }
}

async fn serve_requests(root: PathBuf, mut requests: mpsc::UnboundedReceiver<Request>) {
    let mut confirmation = None;
    let mut locked = None;
    let mut linking: Option<Linking> = None;
    while let Some(request) = requests.recv().await {
        match request {
            Request::Link {
                phone,
                again,
                mut reply,
            } => {
                // An earlier link stops before the next one clears its store.
                linking = None;
                let started = start_link(&root, phone, again);
                tokio::select! {
                    shown = started => match shown {
                        Ok((event, started)) => {
                            linking = started;
                            let _ = reply.send(event);
                        }
                        Err(event) => { let _ = reply.send(event); }
                    },
                    () = reply.closed() => {}
                }
            }
            Request::AwaitLink { mut reply } => {
                let Some(Linking { task, done }) = linking.take() else {
                    let _ = reply.send(Event::Failed(Failure::Other));
                    continue;
                };
                tokio::select! {
                    event = done => {
                        let _ = reply.send(event.unwrap_or(Event::Failed(Failure::Other)));
                    }
                    () = reply.closed() => {
                        drop(task);
                        let _ = std::fs::remove_dir_all(root.join(LINKING));
                    }
                }
            }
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
                    event = confirm(code, &mut confirmation, &mut locked) => { let _ = reply.send(event); }
                    () = reply.closed() => {}
                }
            }
            Request::Unlock { pin, mut reply } => {
                tokio::select! {
                    event = unlock(&pin, &mut locked) => { let _ = reply.send(event); }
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
            Request::IsLinked { phone, reply } => {
                let _ = reply.send(is_linked(&root, &phone).await);
            }
            Request::Leave { phone, reply } => {
                leave(&root, &phone).await;
                let _ = reply.send(());
            }
            // Runs to the end, as setting does.
            Request::RemovePin { phone, reply } => {
                let _ = reply.send(remove_pin(&root, &phone).await);
            }
        }
    }
}

/// The name this phone gets in the list of linked devices.
const DEVICE_NAME: &str = "Sailfish OS";

/// A link shown for the other phone to scan, being waited on. Dropping
/// it stops the link.
struct Linking {
    task: Aborted,
    done: oneshot::Receiver<Event>,
}

/// A task that stops when this is dropped, as when the caller cancels.
struct Aborted(tokio::task::JoinHandle<()>);

impl Drop for Aborted {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Asks Signal for a link in a fresh store, and keeps the link waiting
/// for the scan on this thread. Answers with the QR code to show, or the
/// event the attempt failed with.
async fn start_link(
    root: &Path,
    phone: String,
    again: bool,
) -> Result<(Event, Option<Linking>), Event> {
    let failed = Event::Failed(Failure::Other);
    let path = prepare_linking(root).map_err(|_| failed.clone())?;
    let store = SqliteStore::open_with_passphrase(
        path.to_str().ok_or(failed.clone())?,
        None,
        OnNewIdentity::Trust,
    )
    .await
    .map_err(|_| failed.clone())?;
    let (url_sender, url) = futures_channel::oneshot::channel();
    let (finished, done) = oneshot::channel();
    let root = root.to_path_buf();
    let task = Aborted(tokio::task::spawn_local(async move {
        let linked = Manager::link_secondary_device(
            store,
            SignalServers::Production,
            DEVICE_NAME.into(),
            url_sender,
        )
        .await;
        let event = match linked {
            Ok(manager) => {
                let number = manager
                    .registration_data()
                    .phone_number
                    .format()
                    .mode(phonenumber::Mode::E164)
                    .to_string();
                drop(manager);
                match finish_link(&root, &phone, &number, again) {
                    Ok(()) => Event::Registered,
                    Err(failure) => Event::Failed(failure),
                }
            }
            Err(error) => {
                let _ = std::fs::remove_dir_all(root.join(LINKING));
                event_for(&error)
            }
        };
        let _ = finished.send(event);
    }));
    match url.await {
        Ok(url) => match crate::qr::rows(url.as_str()) {
            Some(rows) => Ok((Event::LinkReady(rows), Some(Linking { task, done }))),
            None => Err(failed),
        },
        // The link failed before Signal gave one: the task says why.
        Err(_) => Err(done.await.unwrap_or(failed)),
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

/// Whether a registration's device id is a linked device's: Presage keeps
/// none for a primary it registered, and Signal numbers the primary 1.
pub fn is_linked_device(device_id: Option<u32>) -> bool {
    device_id.is_some_and(|id| id != 1)
}

/// Whether the number's store here is a linked device's.
async fn is_linked(root: &Path, phone: &str) -> bool {
    if !has_store(root, phone) {
        return false;
    }
    let Ok(store) = open_store(root, phone).await else {
        return false;
    };
    matches!(
        store.load_registration_data().await,
        Ok(Some(data)) if is_linked_device(data.device_id)
    )
}

/// How long a removed account waits to leave Signal before its store goes
/// anyway: offline, the main phone keeps listing it until removed there.
const LEAVE_WAIT: std::time::Duration = std::time::Duration::from_secs(15);

/// Takes the number's linked device off its account, so the main phone no
/// longer lists it. Nothing for a primary, which has no account to leave.
async fn leave(root: &Path, phone: &str) {
    if !is_linked(root, phone).await {
        return;
    }
    let Ok(store) = open_store(root, phone).await else {
        return;
    };
    let Ok(manager) = Manager::load_registered(store).await else {
        return;
    };
    let _ = tokio::time::timeout(LEAVE_WAIT, manager.unlink_self()).await;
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

/// Turns the registered number's registration lock off, then deletes the
/// backup under its PIN.
async fn remove_pin(root: &Path, phone: &str) -> Result<(), RemovalFailure> {
    if !has_store(root, phone) {
        return Err(RemovalFailure::NotRegistered);
    }
    let store = open_store(root, phone)
        .await
        .map_err(|()| RemovalFailure::Other)?;
    let mut manager = Manager::load_registered(store)
        .await
        .map_err(|error| removal_failure_for(&PinRemovalError::LockStillOn(error)))?;
    manager
        .remove_pin()
        .await
        .map_err(|error| removal_failure_for(&error))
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

/// A verified registration Signal refused as locked, with the login to
/// its PIN backup.
struct Locked {
    verified: Manager<SqliteStore, Verified>,
    login: AuthCredentials,
}

async fn confirm(
    code: String,
    confirmation: &mut Option<Manager<SqliteStore, Confirmation>>,
    locked: &mut Option<Locked>,
) -> Event {
    let Some(manager) = confirmation.take() else {
        return Event::Failed(Failure::Other);
    };
    let verified = match manager.verify_code(code).await {
        Ok(verified) => verified,
        Err(error) => return event_for(&error),
    };
    match verified.register_account(None).await {
        Ok(_) => Event::Registered,
        Err(error) => {
            if let Some(ServiceError::Locked(lock)) = signal_answer(&error)
                && let Some(login) = &lock.svr2_credentials
            {
                *locked = Some(Locked {
                    verified,
                    login: login.clone(),
                });
            }
            event_for(&error)
        }
    }
}

/// Restores the locked number's key with `pin` and registers with it, then
/// keeps registration lock on under the same PIN for the new account key.
async fn unlock(pin: &Pin, locked: &mut Option<Locked>) -> Event {
    let Some(Locked { verified, login }) = locked.as_ref() else {
        return Event::Failed(Failure::Other);
    };
    let svr_key = match restore_svr_key(SignalServers::Production, login, pin).await {
        Ok(svr_key) => svr_key,
        Err(error) => return unlock_event_for(&error),
    };
    match verified.register_account(Some(&svr_key)).await {
        Ok(mut manager) => {
            *locked = None;
            // Groups and contacts come back before the new key replaces the old.
            let restored = manager.restore_from_storage(&svr_key).await.map_err(drop);
            let locked_again = lock_again(&mut manager, pin).await.is_ok();
            if let Some(previous) = to_rewrite(restored, locked_again) {
                // Failing here costs only the Storage Service, not the registration.
                let _ = manager.rewrite_storage(previous.as_ref()).await;
            }
            if locked_again {
                Event::Registered
            } else {
                Event::RegisteredWithoutLock
            }
        }
        Err(error) => event_for(&error),
    }
}

/// The restored key only let the registration through: a new account key
/// is backed up under the PIN, and registration lock turned on with it.
async fn lock_again(manager: &mut Manager<SqliteStore, Registered>, pin: &Pin) -> Result<(), ()> {
    let account_key = AccountEntropyPool::generate(&mut rand::rng());
    manager
        .store()
        .store_account_entropy_pool(Some(&account_key))
        .await
        .map_err(drop)?;
    manager.back_up_account_key(pin).await.map_err(drop)?;
    manager.turn_on_registration_lock().await.map_err(drop)
}

/// What to write to the Storage Service under the new account key after a
/// re-registration with the PIN: what was restored, once it was read and
/// the new key is backed up under the PIN. Otherwise nothing, so unread
/// contents stay, and none end up under a key no PIN restores.
pub fn to_rewrite<T>(restored: Result<Option<T>, ()>, locked_again: bool) -> Option<Option<T>> {
    restored.ok().filter(|_| locked_again)
}

/// The registration event a failed restore of the key stands for.
pub fn unlock_event_for(error: &RestoreError) -> Event {
    match error {
        RestoreError::WrongPin { tries_left } => Event::WrongPin {
            tries_left: *tries_left,
        },
        RestoreError::NoBackup => Event::NoPinBackup,
        RestoreError::Other(_) => Event::Failed(Failure::Unreachable),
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

/// The folder a link is made in, under the stores' `root`. Its name is no
/// phone number, so neither sweeping nor the connection manager takes it
/// for a store.
const LINKING: &str = ".linking";

/// Creates an empty `<root>/.linking/`, readable only by this user, and
/// returns the store path inside it: Presage clears the store a link
/// starts from, so it never gets a number's own.
pub fn prepare_linking(root: &Path) -> std::io::Result<PathBuf> {
    let directory = root.join(LINKING);
    match std::fs::remove_dir_all(&directory) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)?;
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700))?;
    Ok(directory.join("store.db3"))
}

/// The files of a store: the database and SQLite's journals.
const STORE_FILES: [&str; 3] = ["store.db3", "store.db3-wal", "store.db3-shm"];

/// Makes the finished link `phone`'s store, if the phone that scanned it
/// uses Signal with `linked` = `phone`: a new folder if `phone` has none
/// here yet, or, linking `again`, in place of the store in its folder,
/// keeping the rest. Otherwise the link is deleted.
pub fn finish_link(root: &Path, phone: &str, linked: &str, again: bool) -> Result<(), Failure> {
    let staging = root.join(LINKING);
    let folder = root.join(phone);
    let finished = if linked != phone {
        Err(Failure::OtherNumber)
    } else if again {
        replace_store(&staging, &folder).map_err(|_| Failure::Other)
    } else if folder.exists() {
        Err(Failure::AlreadyOnThisPhone)
    } else {
        std::fs::rename(&staging, &folder).map_err(|_| Failure::Other)
    };
    if finished.is_err() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    finished
}

/// Moves the store in `staging` into `folder` in place of the one there.
fn replace_store(staging: &Path, folder: &Path) -> std::io::Result<()> {
    for file in STORE_FILES {
        match std::fs::remove_file(folder.join(file)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    for file in STORE_FILES {
        if staging.join(file).exists() {
            std::fs::rename(staging.join(file), folder.join(file))?;
        }
    }
    std::fs::remove_dir_all(staging)
}

/// A wait Signal gave, in whole seconds; a negative one is no wait to report.
fn seconds(wait: i64) -> Option<u64> {
    u64::try_from(wait).ok()
}

/// The registration event a Presage error stands for.
pub fn event_for<S: std::error::Error>(error: &presage::Error<S>) -> Event {
    if let Some(error) = signal_answer(error) {
        return answer_event(error);
    }
    match error {
        presage::Error::CaptchaRequired => Event::CaptchaRequired,
        presage::Error::AlreadyRegisteredError => Event::Failed(Failure::AlreadyOnThisPhone),
        presage::Error::RequestingCodeForbidden(session) if session.captcha_required() => {
            Event::CaptchaRequired
        }
        presage::Error::UnverifiedRegistrationSession => Event::Failed(Failure::CodeRejected),
        presage::Error::RequestingCodeForbidden(_) | presage::Error::PushChallengeRequired => {
            Event::Failed(Failure::CodeRefused)
        }
        error => Event::Failed(Failure::Unexpected(Cause::Kind(type_name(error)))),
    }
}

/// Signal's answer in a Presage error: registering wraps it in a
/// provisioning error.
fn signal_answer<S: std::error::Error>(error: &presage::Error<S>) -> Option<&ServiceError> {
    match error {
        presage::Error::ServiceError(error)
        | presage::Error::ProvisioningError(ProvisioningError::ServiceError(error)) => Some(error),
        _ => None,
    }
}

/// The registration event an answer from Signal stands for.
fn answer_event(error: &ServiceError) -> Event {
    match error {
        ServiceError::RateLimitExceeded { retry_after } => Event::Failed(Failure::RateLimited {
            retry_after: retry_after.and_then(|wait| seconds(wait.num_seconds())),
        }),
        // The session's own countdown stands in when Signal sends no Retry-After.
        ServiceError::VerificationSessionRateLimited {
            session,
            retry_after,
        } => Event::Failed(Failure::RateLimited {
            retry_after: retry_after
                .and_then(|wait| seconds(wait.num_seconds()))
                .or_else(|| session.next_sms.and_then(|wait| seconds(wait.into()))),
        }),
        // Signal gives the remaining time in milliseconds, and the PIN
        // backup's login only if there is a backup.
        ServiceError::Locked(lock) if lock.svr2_credentials.is_some() => Event::Locked {
            runs_out_in: lock.time_remaining.map(|ms| ms.div_ceil(1000)),
        },
        ServiceError::Locked(lock) => Event::Failed(Failure::RegistrationLocked {
            runs_out_in: lock.time_remaining.map(|ms| ms.div_ceil(1000)),
        }),
        error if unreachable(error) => Event::Failed(Failure::Unreachable),
        ServiceError::UnhandledResponseCode { status, .. } => {
            Event::Failed(Failure::Unexpected(Cause::Status(status.as_u16())))
        }
        error => Event::Failed(Failure::Unexpected(Cause::Kind(type_name(error)))),
    }
}

/// The name an enum's debug output starts with; the rest, which can hold
/// private data, is dropped.
fn type_name(error: &impl std::fmt::Debug) -> String {
    format!("{error:?}")
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect()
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
