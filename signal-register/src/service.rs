//! The SignalRegister D-Bus service: feeds method calls and back-end results
//! through the registration state machine and carries out its effects.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use futures_util::StreamExt;
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;
use zbus::message::Header;
use zbus::names::{BusName, UniqueName};
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};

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
    /// Forgets the number's account once it has been removed.
    fn forget(&self, phone: String) -> impl Future<Output = ()> + Send;
}

type Reply = Pin<Box<dyn Future<Output = Event> + Send>>;
type Forgetting = Pin<Box<dyn Future<Output = ()> + Send>>;
type Forgetter = Box<dyn Fn(String) -> Forgetting + Send + Sync>;

struct Shared {
    state: Mutex<State>,
    run: Box<dyn Fn(Backend) -> Option<Reply> + Send + Sync>,
    forget: Forgetter,
    connection: Connection,
    task: std::sync::Mutex<Option<JoinHandle<()>>>,
    caller_watch: std::sync::Mutex<Option<JoinHandle<()>>>,
    states: watch::Sender<State>,
    /// How many forgettings are under way.
    forgetting: watch::Sender<usize>,
}

fn forgetter<R: Registrar>(registrar: Arc<R>) -> Forgetter {
    Box::new(move |phone| {
        let registrar = registrar.clone();
        Box::pin(async move { registrar.forget(phone).await })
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

    async fn submit(&self, value: String) -> fdo::Result<()> {
        handle(self.shared.clone(), Event::Submit(value))
            .await
            .map_err(rejected)
    }

    /// Answers at once; Settings deletes the account only after this.
    async fn forget(&self, phone: String) {
        let forgetting = (self.shared.forget)(phone);
        self.shared.forgetting.send_modify(|count| *count += 1);
        let shared = self.shared.clone();
        tokio::spawn(async move {
            forgetting.await;
            shared.forgetting.send_modify(|count| *count -= 1);
        });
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
    forgetting: watch::Receiver<usize>,
}

impl Served {
    /// Resolves once the registration has succeeded or failed.
    pub async fn finished(&mut self) {
        let _ = self
            .states
            .wait_for(|state| matches!(state, State::Done | State::Failed))
            .await;
    }

    /// Resolves once no account is being forgotten.
    pub async fn forgotten(&mut self) {
        let _ = self.forgetting.wait_for(|count| *count == 0).await;
    }

    /// No registration has been started yet.
    pub fn is_idle(&self) -> bool {
        *self.states.borrow() == State::Idle
    }
}

/// Exports the service on `connection` and claims its bus name.
pub async fn serve<R: Registrar>(connection: Connection, registrar: R) -> zbus::Result<Served> {
    let (states, state_changes) = watch::channel(State::Idle);
    let (forgetting, forgetting_changes) = watch::channel(0);
    let registrar = Arc::new(registrar);
    let shared = Arc::new(Shared {
        state: Mutex::new(State::Idle),
        run: runner(registrar.clone()),
        forget: forgetter(registrar),
        connection: connection.clone(),
        task: std::sync::Mutex::new(None),
        caller_watch: std::sync::Mutex::new(None),
        states,
        forgetting,
    });
    connection
        .object_server()
        .at(PATH, Service { shared })
        .await?;
    connection.request_name(NAME).await?;
    Ok(Served {
        connection,
        states: state_changes,
        forgetting: forgetting_changes,
    })
}
