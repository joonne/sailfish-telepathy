//! The SignalRegister D-Bus service: feeds method calls and back-end results
//! through the registration state machine and carries out its effects.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use futures_util::StreamExt;
use presage::pin::Pin as SignalPin;
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;
use zbus::message::Header;
use zbus::names::{BusName, UniqueName};
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};

use crate::pin::{PinFailure, RemovalFailure};
use crate::registration::{Backend, Effect, Event, Rejected, State, step};

pub const NAME: &str = "io.github.sailfish_telepathy.SignalRegister";
pub const PATH: &str = "/io/github/sailfish_telepathy/SignalRegister";

/// The Signal side of registration. Each call resolves to the next event.
pub trait Registrar: Send + Sync + 'static {
    fn register(
        &self,
        phone: String,
        captcha: Option<String>,
    ) -> impl Future<Output = Event> + Send;
    fn confirm(&self, code: String) -> impl Future<Output = Event> + Send;
    /// Asks Signal for a link that makes this phone a secondary device of
    /// the number's Signal on another phone; `again` in place of the
    /// number's linked device store, which must be one.
    fn link(&self, phone: String, again: bool) -> impl Future<Output = Event> + Send;
    /// Waits for the other phone to scan the link.
    fn await_link(&self) -> impl Future<Output = Event> + Send;
    /// Restores the locked number's key with `pin` and registers with it.
    fn unlock(&self, pin: SignalPin) -> impl Future<Output = Event> + Send;
    /// Forgets the number's account once it has been removed.
    fn forget(&self, phone: String) -> impl Future<Output = ()> + Send;
    /// Backs the number's account key up under `pin` and turns on
    /// registration lock.
    fn set_pin(
        &self,
        phone: String,
        pin: SignalPin,
    ) -> impl Future<Output = Result<(), PinFailure>> + Send;
    /// Whether a PIN set here keeps registration lock on for the number.
    fn has_pin(&self, phone: String) -> impl Future<Output = bool> + Send;
    /// Whether the number's account here is linked to Signal on another
    /// phone, rather than registered here.
    fn is_linked(&self, phone: String) -> impl Future<Output = bool> + Send;
    /// Turns the number's registration lock off and deletes its PIN backup.
    fn remove_pin(&self, phone: String) -> impl Future<Output = Result<(), RemovalFailure>> + Send;
}

type Reply = Pin<Box<dyn Future<Output = Event> + Send>>;
type Forgetting = Pin<Box<dyn Future<Output = ()> + Send>>;
type Forgetter = Box<dyn Fn(String) -> Forgetting + Send + Sync>;
type SettingPin = Pin<Box<dyn Future<Output = Result<(), PinFailure>> + Send>>;
type PinSetter = Box<dyn Fn(String, SignalPin) -> SettingPin + Send + Sync>;
type AskingPin = Pin<Box<dyn Future<Output = bool> + Send>>;
type PinAsker = Box<dyn Fn(String) -> AskingPin + Send + Sync>;
type AskingLinked = Pin<Box<dyn Future<Output = bool> + Send>>;
type LinkedAsker = Box<dyn Fn(String) -> AskingLinked + Send + Sync>;
type RemovingPin = Pin<Box<dyn Future<Output = Result<(), RemovalFailure>> + Send>>;
type PinRemover = Box<dyn Fn(String) -> RemovingPin + Send + Sync>;

struct Shared {
    state: Mutex<State>,
    run: Box<dyn Fn(Backend) -> Option<Reply> + Send + Sync>,
    forget: Forgetter,
    set_pin: PinSetter,
    has_pin: PinAsker,
    is_linked: LinkedAsker,
    remove_pin: PinRemover,
    connection: Connection,
    task: std::sync::Mutex<Option<JoinHandle<()>>>,
    caller_watch: std::sync::Mutex<Option<JoinHandle<()>>>,
    states: watch::Sender<State>,
    /// How many forgettings and PIN changes are under way.
    busy: watch::Sender<usize>,
}

/// Counts as busy while held.
struct Busy(watch::Sender<usize>);

impl Busy {
    fn start(busy: &watch::Sender<usize>) -> Self {
        busy.send_modify(|count| *count += 1);
        Busy(busy.clone())
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.send_modify(|count| *count -= 1);
    }
}

fn forgetter<R: Registrar>(registrar: Arc<R>) -> Forgetter {
    Box::new(move |phone| {
        let registrar = registrar.clone();
        Box::pin(async move { registrar.forget(phone).await })
    })
}

fn pin_setter<R: Registrar>(registrar: Arc<R>) -> PinSetter {
    Box::new(move |phone, pin| {
        let registrar = registrar.clone();
        Box::pin(async move { registrar.set_pin(phone, pin).await })
    })
}

fn pin_asker<R: Registrar>(registrar: Arc<R>) -> PinAsker {
    Box::new(move |phone| {
        let registrar = registrar.clone();
        Box::pin(async move { registrar.has_pin(phone).await })
    })
}

fn linked_asker<R: Registrar>(registrar: Arc<R>) -> LinkedAsker {
    Box::new(move |phone| {
        let registrar = registrar.clone();
        Box::pin(async move { registrar.is_linked(phone).await })
    })
}

fn pin_remover<R: Registrar>(registrar: Arc<R>) -> PinRemover {
    Box::new(move |phone| {
        let registrar = registrar.clone();
        Box::pin(async move { registrar.remove_pin(phone).await })
    })
}

fn runner<R: Registrar>(registrar: Arc<R>) -> Box<dyn Fn(Backend) -> Option<Reply> + Send + Sync> {
    Box::new(move |backend| {
        let registrar = registrar.clone();
        match backend {
            Backend::Register { phone, captcha } => {
                Some(Box::pin(
                    async move { registrar.register(phone, captcha).await },
                ))
            }
            Backend::Confirm { code } => {
                Some(Box::pin(async move { registrar.confirm(code).await }))
            }
            Backend::Unlock { pin } => Some(Box::pin(async move { registrar.unlock(pin).await })),
            Backend::Link { phone, again } => {
                Some(Box::pin(async move { registrar.link(phone, again).await }))
            }
            Backend::AwaitLink => Some(Box::pin(async move { registrar.await_link().await })),
            Backend::Abort => None,
        }
    })
}

type Handled = Pin<Box<dyn Future<Output = Result<(), Rejected>> + Send>>;

/// Boxed with an explicit `Send` bound because back-end results re-enter it.
fn handle(shared: Arc<Shared>, event: Event) -> Handled {
    Box::pin(async move {
        let mut state = shared.state.lock().await;
        let (next, effects) = step(state.clone(), event)?;
        *state = next;
        shared.states.send_replace(state.clone());
        for effect in effects {
            match effect {
                Effect::StateChanged(name, detail) => {
                    // A failed broadcast leaves nothing to recover; the state stays correct.
                    let _ = shared
                        .connection
                        .emit_signal(None::<()>, PATH, NAME, "StateChanged", &(name, detail))
                        .await;
                }
                Effect::Backend(Backend::Abort) => {
                    if let Some(task) = shared.task.lock().expect("task lock").take() {
                        task.abort();
                    }
                }
                Effect::Backend(backend) => {
                    if let Some(reply) = (shared.run)(backend) {
                        let shared_for_task = shared.clone();
                        let task = tokio::spawn(async move {
                            let event = reply.await;
                            // Late results after a cancel are ignored by the state machine.
                            let _ = handle(shared_for_task, event).await;
                        });
                        *shared.task.lock().expect("task lock") = Some(task);
                    }
                }
            }
        }
        Ok(())
    })
}

/// Cancels the registration when the caller that started it leaves the bus.
async fn watch_caller(shared: Arc<Shared>, caller: UniqueName<'static>) {
    let Ok(bus) = fdo::DBusProxy::new(&shared.connection).await else {
        return;
    };
    let Ok(mut owner_changes) = bus
        .receive_name_owner_changed_with_args(&[(0, caller.as_str())])
        .await
    else {
        return;
    };
    // The caller may have left before the subscription took effect.
    let present = bus
        .name_has_owner(BusName::from(caller.clone()))
        .await
        .unwrap_or(false);
    let watched = shared.clone();
    let watch = tokio::spawn(async move {
        if present {
            while let Some(change) = owner_changes.next().await {
                if change.args().is_ok_and(|args| args.new_owner().is_none()) {
                    break;
                }
            }
        }
        let _ = handle(watched, Event::Cancel).await;
    });
    if let Some(previous) = shared
        .caller_watch
        .lock()
        .expect("watch lock")
        .replace(watch)
    {
        previous.abort();
    }
}

fn rejected(rejection: Rejected) -> fdo::Error {
    fdo::Error::Failed(
        match rejection {
            Rejected::Busy => "A registration is already running",
            Rejected::NotExpected => "No captcha or code is expected now",
            Rejected::AlreadyRegistered => "This device is already registered",
            Rejected::NotAPin => "A PIN has at least four digits",
        }
        .to_owned(),
    )
}

struct Service {
    shared: Arc<Shared>,
}

#[interface(name = "io.github.sailfish_telepathy.SignalRegister")]
impl Service {
    async fn start(&self, #[zbus(header)] header: Header<'_>, phone: String) -> fdo::Result<()> {
        handle(self.shared.clone(), Event::Start(phone))
            .await
            .map_err(rejected)?;
        if let Some(caller) = header.sender() {
            watch_caller(self.shared.clone(), caller.to_owned()).await;
        }
        Ok(())
    }

    async fn link(&self, #[zbus(header)] header: Header<'_>, phone: String) -> fdo::Result<()> {
        handle(self.shared.clone(), Event::Link(phone))
            .await
            .map_err(rejected)?;
        if let Some(caller) = header.sender() {
            watch_caller(self.shared.clone(), caller.to_owned()).await;
        }
        Ok(())
    }

    async fn relink(&self, #[zbus(header)] header: Header<'_>, phone: String) -> fdo::Result<()> {
        handle(self.shared.clone(), Event::Relink(phone))
            .await
            .map_err(rejected)?;
        if let Some(caller) = header.sender() {
            watch_caller(self.shared.clone(), caller.to_owned()).await;
        }
        Ok(())
    }

    async fn submit(&self, value: String) -> fdo::Result<()> {
        handle(self.shared.clone(), Event::Submit(value))
            .await
            .map_err(rejected)
    }

    /// Answers at once, then forgets the account deleted in Settings,
    /// however it was deleted: Mission Control's accounts plugin calls this
    /// with its Telepathy parameters, the number in "account".
    async fn account_deleted(&self, parameters: HashMap<String, String>) -> fdo::Result<()> {
        let phone = parameters
            .get("account")
            .ok_or_else(|| fdo::Error::InvalidArgs("No account parameter".to_owned()))?;
        let forgetting = (self.shared.forget)(phone.clone());
        let busy = Busy::start(&self.shared.busy);
        tokio::spawn(async move {
            forgetting.await;
            drop(busy);
        });
        Ok(())
    }

    /// Answers once the PIN is set; the PIN is not kept.
    async fn set_pin(&self, phone: String, pin: String) -> fdo::Result<()> {
        let pin = SignalPin::parse(&pin)
            .ok_or_else(|| fdo::Error::Failed("A PIN has at least four digits".to_owned()))?;
        let _busy = Busy::start(&self.shared.busy);
        (self.shared.set_pin)(phone, pin)
            .await
            .map_err(|failure| fdo::Error::Failed(failure.detail().to_owned()))
    }

    async fn has_pin(&self, phone: String) -> bool {
        let _busy = Busy::start(&self.shared.busy);
        (self.shared.has_pin)(phone).await
    }

    async fn is_linked(&self, phone: String) -> bool {
        let _busy = Busy::start(&self.shared.busy);
        (self.shared.is_linked)(phone).await
    }

    async fn remove_pin(&self, phone: String) -> fdo::Result<()> {
        let _busy = Busy::start(&self.shared.busy);
        (self.shared.remove_pin)(phone)
            .await
            .map_err(|failure| fdo::Error::Failed(failure.detail().to_owned()))
    }

    async fn cancel(&self) -> fdo::Result<()> {
        handle(self.shared.clone(), Event::Cancel)
            .await
            .map_err(rejected)
    }

    #[zbus(signal)]
    async fn state_changed(
        emitter: &SignalEmitter<'_>,
        state: &str,
        detail: &str,
    ) -> zbus::Result<()>;
}

/// The running service. Dropping it does not stop the service; closing its
/// connection does.
pub struct Served {
    pub connection: Connection,
    states: watch::Receiver<State>,
    busy: watch::Receiver<usize>,
}

impl Served {
    /// Resolves once the registration has succeeded or failed.
    pub async fn finished(&mut self) {
        let _ = self
            .states
            .wait_for(|state| matches!(state, State::Done | State::Failed))
            .await;
    }

    /// Resolves once no account is being forgotten and no PIN being changed.
    pub async fn settled(&mut self) {
        let _ = self.busy.wait_for(|count| *count == 0).await;
    }

    /// No registration has been started yet.
    pub fn is_idle(&self) -> bool {
        *self.states.borrow() == State::Idle
    }
}

/// Exports the service on `connection` and claims its bus name.
pub async fn serve<R: Registrar>(connection: Connection, registrar: R) -> zbus::Result<Served> {
    let (states, state_changes) = watch::channel(State::Idle);
    let (busy, busy_changes) = watch::channel(0);
    let registrar = Arc::new(registrar);
    let shared = Arc::new(Shared {
        state: Mutex::new(State::Idle),
        run: runner(registrar.clone()),
        forget: forgetter(registrar.clone()),
        set_pin: pin_setter(registrar.clone()),
        has_pin: pin_asker(registrar.clone()),
        is_linked: linked_asker(registrar.clone()),
        remove_pin: pin_remover(registrar),
        connection: connection.clone(),
        task: std::sync::Mutex::new(None),
        caller_watch: std::sync::Mutex::new(None),
        states,
        busy,
    });
    connection
        .object_server()
        .at(PATH, Service { shared })
        .await?;
    connection.request_name(NAME).await?;
    Ok(Served {
        connection,
        states: state_changes,
        busy: busy_changes,
    })
}
