mod common;

use common::TestBus;
use futures_util::StreamExt;
use presage::pin::Pin;
use signal_register::pin::{PinFailure, RemovalFailure};
use signal_register::registration::Event;
use signal_register::service::{self, Registrar};

const SERVICE: &str = "io.github.sailfish_telepathy.SignalRegister";
const PATH: &str = "/io/github/sailfish_telepathy/SignalRegister";

/// Answers every registration attempt with a captcha request.
struct WantsCaptcha;

impl Registrar for WantsCaptcha {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn forget(&self, _phone: String) {}

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN in this test")
    }

    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        Event::CaptchaRequired
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no code in this test")
    }
}

async fn client(bus: &TestBus) -> zbus::Proxy<'static> {
    zbus::Proxy::new(&bus.connect().await, SERVICE, PATH, SERVICE)
        .await
        .expect("proxy")
}

async fn next_state(states: &mut zbus::proxy::SignalStream<'_>) -> (String, String) {
    let message = tokio::time::timeout(std::time::Duration::from_secs(5), states.next())
        .await
        .expect("StateChanged within 5 s")
        .expect("signal stream open");
    message.body().deserialize().expect("(ss) body")
}

#[tokio::test]
async fn start_asks_for_a_captcha() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, WantsCaptcha)
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let mut states = proxy
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");

    let () = proxy
        .call("Start", &("+358401234567",))
        .await
        .expect("Start accepted");

    assert_eq!(next_state(&mut states).await, ("captcha".into(), "".into()));
}

#[tokio::test]
async fn submit_before_start_is_refused() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, WantsCaptcha)
        .await
        .expect("service starts");

    let error = client(&bus)
        .await
        .call::<_, _, ()>("Submit", &("123456",))
        .await
        .expect_err("Submit refused");

    assert!(
        matches!(&error, zbus::Error::MethodError(name, Some(text), _)
            if name.as_str() == "org.freedesktop.DBus.Error.Failed"
                && text == "No captcha or code is expected now"),
        "unexpected error: {error:?}"
    );
}

/// Never answers, like Signal's servers while the user is away.
struct Silent;

impl Registrar for Silent {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        std::future::pending().await
    }

    async fn await_link(&self) -> Event {
        std::future::pending().await
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        std::future::pending().await
    }
    async fn forget(&self, _phone: String) {}

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        std::future::pending().await
    }

    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        std::future::pending().await
    }

    async fn confirm(&self, _code: String) -> Event {
        std::future::pending().await
    }
}

#[tokio::test]
async fn caller_leaving_the_bus_cancels_the_registration() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, Silent)
        .await
        .expect("service starts");
    let watcher = client(&bus).await;
    let mut states = watcher
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");
    let caller = bus.connect().await;
    let () = zbus::Proxy::new(&caller, SERVICE, PATH, SERVICE)
        .await
        .expect("proxy")
        .call("Start", &("+358401234567",))
        .await
        .expect("Start accepted");
    assert_eq!(next_state(&mut states).await, ("captcha".into(), "".into()));

    caller.close().await.expect("caller leaves");

    assert_eq!(
        next_state(&mut states).await,
        ("failed".into(), "Registration cancelled".into())
    );
}

/// Sends a code once given a captcha, and records what it was given.
#[derive(Clone, Default)]
struct Scripted {
    given: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Registrar for Scripted {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn forget(&self, _phone: String) {}

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN in this test")
    }

    async fn register(&self, _phone: String, captcha: Option<String>) -> Event {
        match captcha {
            None => Event::CaptchaRequired,
            Some(token) => {
                self.given.lock().unwrap().push(token);
                Event::CodeSent
            }
        }
    }

    async fn confirm(&self, code: String) -> Event {
        self.given.lock().unwrap().push(code);
        Event::Registered
    }
}

#[tokio::test]
async fn full_registration_passes_captcha_and_code_to_signal() {
    let bus = TestBus::start();
    let registrar = Scripted::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let mut states = proxy
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");
    let mut seen = Vec::new();

    let () = proxy
        .call("Start", &("+358401234567",))
        .await
        .expect("Start");
    seen.push(next_state(&mut states).await.0);
    let () = proxy
        .call("Submit", &("captcha-token",))
        .await
        .expect("captcha");
    seen.push(next_state(&mut states).await.0);
    seen.push(next_state(&mut states).await.0);
    let () = proxy.call("Submit", &("123456",)).await.expect("code");
    seen.push(next_state(&mut states).await.0);
    seen.push(next_state(&mut states).await.0);

    assert_eq!(
        seen,
        ["captcha", "connecting", "code", "connecting", "done"]
    );
    assert_eq!(
        *registrar.given.lock().unwrap(),
        ["captcha-token", "123456"]
    );
}

fn members(interface: &zbus_xml::Interface<'_>) -> Vec<String> {
    let args = |args: &[zbus_xml::Arg]| {
        args.iter()
            .map(|arg| format!("{:?}{:?}", arg.ty(), arg.direction()))
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut members: Vec<String> = interface
        .methods()
        .iter()
        .map(|m| format!("method {}({})", m.name(), args(m.args())))
        .chain(
            interface
                .signals()
                .iter()
                .map(|s| format!("signal {}({})", s.name(), args(s.args()))),
        )
        .collect();
    members.sort();
    members
}

#[tokio::test]
async fn exported_interface_matches_the_xml_contract() {
    let contract = zbus_xml::Node::from_reader(
        std::fs::File::open("data/io.github.sailfish_telepathy.SignalRegister.xml")
            .expect("contract file"),
    )
    .expect("contract parses");
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, WantsCaptcha)
        .await
        .expect("service starts");
    let introspection: String = client(&bus)
        .await
        .connection()
        .call_method(
            Some(SERVICE),
            PATH,
            Some("org.freedesktop.DBus.Introspectable"),
            "Introspect",
            &(),
        )
        .await
        .expect("introspect")
        .body()
        .deserialize()
        .expect("xml string");
    let exported = zbus_xml::Node::from_reader(introspection.as_bytes()).expect("exported parses");

    let find = |node: &zbus_xml::Node<'_>| {
        members(
            node.interfaces()
                .iter()
                .find(|i| i.name() == SERVICE)
                .expect("SignalRegister interface"),
        )
    };
    assert_eq!(find(&exported), find(&contract));
}

#[tokio::test]
async fn finishes_once_the_registration_ends() {
    let bus = TestBus::start();
    let mut served = service::serve(bus.connect().await, Silent)
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let () = proxy
        .call("Start", &("+358401234567",))
        .await
        .expect("Start");
    let () = proxy.call("Cancel", &()).await.expect("Cancel");

    tokio::time::timeout(std::time::Duration::from_secs(5), served.finished())
        .await
        .expect("finished within 5 s");
}

/// Records the numbers to forget, then takes as long as Settings' cancel window.
#[derive(Clone, Default)]
struct Forgetful {
    forgetting: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Registrar for Forgetful {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN in this test")
    }

    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        unreachable!("no registration in this test")
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no registration in this test")
    }

    async fn forget(&self, phone: String) {
        self.forgetting.lock().unwrap().push(phone);
        std::future::pending::<()>().await;
    }
}

// Mission Control's accounts plugin calls this however Settings deleted the
// account, with its Telepathy parameters.
#[tokio::test]
async fn a_deleted_account_is_forgotten() {
    let bus = TestBus::start();
    let registrar = Forgetful::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let parameters = std::collections::HashMap::from([("account", "+447700900123")]);

    let () = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        client(&bus).await.call("AccountDeleted", &(parameters,)),
    )
    .await
    .expect("answered within 5 s")
    .expect("AccountDeleted accepted");
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        while registrar.forgetting.lock().unwrap().is_empty() {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("forgetting within 5 s");

    assert_eq!(
        *registrar.forgetting.lock().unwrap(),
        vec!["+447700900123".to_owned()]
    );
}

#[tokio::test]
async fn a_deleted_account_without_a_number_is_refused() {
    let bus = TestBus::start();
    let registrar = Forgetful::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let parameters = std::collections::HashMap::<&str, &str>::new();

    let answer: zbus::Result<()> = client(&bus)
        .await
        .call("AccountDeleted", &(parameters,))
        .await;

    assert!(answer.is_err());
    assert!(registrar.forgetting.lock().unwrap().is_empty());
}

/// Forgets once told to.
#[derive(Clone, Default)]
struct ForgetsWhenTold {
    told: std::sync::Arc<tokio::sync::Notify>,
}

impl Registrar for ForgetsWhenTold {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN in this test")
    }

    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        unreachable!("no registration in this test")
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no registration in this test")
    }

    async fn forget(&self, _phone: String) {
        self.told.notified().await;
    }
}

#[tokio::test]
async fn forgetting_a_deleted_account_keeps_the_service_running_until_done() {
    let bus = TestBus::start();
    let registrar = ForgetsWhenTold::default();
    let mut served = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let () = client(&bus)
        .await
        .call(
            "AccountDeleted",
            &(std::collections::HashMap::from([(
                "account",
                "+447700900123",
            )]),),
        )
        .await
        .expect("Forget accepted");

    let early = tokio::time::timeout(std::time::Duration::from_millis(200), served.settled()).await;
    registrar.told.notify_one();
    let done = tokio::time::timeout(std::time::Duration::from_secs(5), served.settled()).await;

    assert!(early.is_err(), "done before forgetting ended");
    assert!(done.is_ok(), "not done within 5 s of forgetting ending");
}

/// Sets PINs with the given outcome, and records for which number and PIN.
#[derive(Clone)]
struct Pins {
    outcome: Result<(), PinFailure>,
    set: std::sync::Arc<std::sync::Mutex<Vec<(String, Pin)>>>,
}

impl Pins {
    fn answering(outcome: Result<(), PinFailure>) -> Self {
        Pins {
            outcome,
            set: Default::default(),
        }
    }
}

impl Registrar for Pins {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        unreachable!("no registration in this test")
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no registration in this test")
    }

    async fn forget(&self, _phone: String) {}

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, phone: String, pin: Pin) -> Result<(), PinFailure> {
        self.set.lock().unwrap().push((phone, pin));
        self.outcome
    }
}

fn failed_with(error: &zbus::Error) -> Option<&str> {
    match error {
        zbus::Error::MethodError(name, text, _)
            if name.as_str() == "org.freedesktop.DBus.Error.Failed" =>
        {
            text.as_deref()
        }
        _ => None,
    }
}

#[tokio::test]
async fn set_pin_sets_the_numbers_pin_with_signal() {
    let bus = TestBus::start();
    let registrar = Pins::answering(Ok(()));
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");

    let () = client(&bus)
        .await
        .call("SetPin", &("+447700900123", " 2580 "))
        .await
        .expect("SetPin succeeds");

    assert_eq!(
        *registrar.set.lock().unwrap(),
        vec![("+447700900123".to_owned(), Pin::parse("2580").unwrap())]
    );
}

#[tokio::test]
async fn a_pin_of_fewer_than_four_digits_is_refused_before_signal() {
    let bus = TestBus::start();
    let registrar = Pins::answering(Ok(()));
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");

    let error = client(&bus)
        .await
        .call::<_, _, ()>("SetPin", &("+447700900123", "258"))
        .await
        .expect_err("SetPin refused");

    assert_eq!(failed_with(&error), Some("A PIN has at least four digits"));
    assert!(registrar.set.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_pin_signal_could_not_be_reached_for_says_so() {
    let bus = TestBus::start();
    let _service = service::serve(
        bus.connect().await,
        Pins::answering(Err(PinFailure::Unreachable)),
    )
    .await
    .expect("service starts");

    let error = client(&bus)
        .await
        .call::<_, _, ()>("SetPin", &("+447700900123", "2580"))
        .await
        .expect_err("SetPin fails");

    assert_eq!(
        failed_with(&error),
        Some("Could not reach Signal. Check the connection and try again.")
    );
}

#[tokio::test]
async fn setting_a_pin_keeps_the_service_running_until_done() {
    let bus = TestBus::start();
    let mut served = service::serve(bus.connect().await, Silent)
        .await
        .expect("service starts");
    let caller = client(&bus).await;
    let setting = tokio::spawn(async move {
        let _ = caller
            .call::<_, _, ()>("SetPin", &("+447700900123", "2580"))
            .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let settled =
        tokio::time::timeout(std::time::Duration::from_millis(200), served.settled()).await;

    assert!(settled.is_err(), "settled while a PIN was being set");
    setting.abort();
}

/// Knows which numbers have a PIN.
struct KnowsPins(&'static str);

impl Registrar for KnowsPins {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        unreachable!("no registration in this test")
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no registration in this test")
    }

    async fn forget(&self, _phone: String) {}

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN set in this test")
    }

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, phone: String) -> bool {
        phone == self.0
    }
}

#[tokio::test]
async fn has_pin_says_whether_the_number_has_one() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, KnowsPins("+447700900123"))
        .await
        .expect("service starts");
    let proxy = client(&bus).await;

    let with: bool = proxy
        .call("HasPin", &("+447700900123",))
        .await
        .expect("HasPin answers");
    let without: bool = proxy
        .call("HasPin", &("+447700900456",))
        .await
        .expect("HasPin answers");

    assert_eq!((with, without), (true, false));
}

/// A locked number: the code leads to the PIN, which registers it.
#[derive(Clone, Default)]
struct Locked {
    unlocked_with: std::sync::Arc<std::sync::Mutex<Vec<Pin>>>,
}

impl Registrar for Locked {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }
    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        Event::CodeSent
    }

    async fn confirm(&self, _code: String) -> Event {
        Event::Locked { runs_out_in: None }
    }

    async fn unlock(&self, pin: Pin) -> Event {
        self.unlocked_with.lock().unwrap().push(pin);
        Event::Registered
    }

    async fn forget(&self, _phone: String) {}

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN set in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }
}

#[tokio::test]
async fn a_locked_number_registers_with_its_pin() {
    let bus = TestBus::start();
    let registrar = Locked::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let mut states = proxy
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");
    let mut seen = Vec::new();

    let () = proxy
        .call("Start", &("+447700900123",))
        .await
        .expect("Start");
    seen.push(next_state(&mut states).await.0);
    let () = proxy
        .call("Submit", &("captcha-token",))
        .await
        .expect("captcha");
    seen.push(next_state(&mut states).await.0);
    seen.push(next_state(&mut states).await.0);
    let () = proxy.call("Submit", &("123456",)).await.expect("code");
    seen.push(next_state(&mut states).await.0);
    seen.push(next_state(&mut states).await.0);
    let () = proxy.call("Submit", &("2580",)).await.expect("PIN");
    seen.push(next_state(&mut states).await.0);
    seen.push(next_state(&mut states).await.0);

    assert_eq!(
        seen,
        [
            "captcha",
            "connecting",
            "code",
            "connecting",
            "pin",
            "connecting",
            "done"
        ]
    );
    assert_eq!(
        *registrar.unlocked_with.lock().unwrap(),
        vec![Pin::parse("2580").unwrap()]
    );
}

#[tokio::test]
async fn a_pin_of_fewer_than_four_digits_is_refused_in_the_pin_step() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, Locked::default())
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let mut states = proxy
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");
    let () = proxy
        .call("Start", &("+447700900123",))
        .await
        .expect("Start");
    let () = proxy
        .call("Submit", &("captcha-token",))
        .await
        .expect("captcha");
    let () = proxy.call("Submit", &("123456",)).await.expect("code");
    while next_state(&mut states).await.0 != "pin" {}

    let error = proxy
        .call::<_, _, ()>("Submit", &("258",))
        .await
        .expect_err("short PIN refused");

    assert_eq!(failed_with(&error), Some("A PIN has at least four digits"));
}

/// Removes PINs with an outcome, keeping the numbers.
#[derive(Clone)]
struct Removes {
    outcome: Result<(), RemovalFailure>,
    removed: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Removes {
    fn answering(outcome: Result<(), RemovalFailure>) -> Self {
        Removes {
            outcome,
            removed: Default::default(),
        }
    }
}

impl Registrar for Removes {
    async fn is_linked(&self, _phone: String) -> bool {
        unreachable!("no linked account asked about in this test")
    }

    async fn link(&self, _phone: String, _again: bool) -> Event {
        unreachable!("no linking in this test")
    }

    async fn await_link(&self) -> Event {
        unreachable!("no linking in this test")
    }

    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        unreachable!("no registration in this test")
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no registration in this test")
    }

    async fn forget(&self, _phone: String) {}

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN set in this test")
    }

    async fn remove_pin(&self, phone: String) -> Result<(), RemovalFailure> {
        self.removed.lock().unwrap().push(phone);
        self.outcome
    }
}

#[tokio::test]
async fn remove_pin_removes_the_numbers_pin_with_signal() {
    let bus = TestBus::start();
    let registrar = Removes::answering(Ok(()));
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");

    let () = client(&bus)
        .await
        .call("RemovePin", &("+447700900123",))
        .await
        .expect("RemovePin succeeds");

    assert_eq!(
        *registrar.removed.lock().unwrap(),
        vec!["+447700900123".to_owned()]
    );
}

// The lock is off; only the backup at Signal is left to delete.
#[tokio::test]
async fn a_kept_backup_says_the_lock_is_off_and_to_try_again() {
    let bus = TestBus::start();
    let _service = service::serve(
        bus.connect().await,
        Removes::answering(Err(RemovalFailure::BackupKept)),
    )
    .await
    .expect("service starts");

    let error = client(&bus)
        .await
        .call::<_, _, ()>("RemovePin", &("+447700900123",))
        .await
        .expect_err("RemovePin fails");

    assert_eq!(
        failed_with(&error),
        Some(
            "Registration lock is off, but Signal still keeps the PIN backup. Try again to delete it."
        )
    );
}

#[tokio::test]
async fn removing_a_pin_keeps_the_service_running_until_done() {
    let bus = TestBus::start();
    let mut served = service::serve(bus.connect().await, Silent)
        .await
        .expect("service starts");
    let caller = client(&bus).await;
    let removing = tokio::spawn(async move {
        let _ = caller
            .call::<_, _, ()>("RemovePin", &("+447700900123",))
            .await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(200)).await;

    let settled =
        tokio::time::timeout(std::time::Duration::from_millis(200), served.settled()).await;

    assert!(settled.is_err(), "settled while a PIN was being removed");
    removing.abort();
}

/// Gives a link once asked, and reports it scanned once waited on.
#[derive(Clone, Default)]
struct Links {
    linked: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl Registrar for Links {
    async fn is_linked(&self, phone: String) -> bool {
        phone == "+447700900123"
    }

    async fn link(&self, phone: String, again: bool) -> Event {
        self.linked
            .lock()
            .unwrap()
            .push(format!("{phone}{}", if again { " again" } else { "" }));
        Event::LinkReady("111\n101\n111".into())
    }

    async fn await_link(&self) -> Event {
        Event::Registered
    }

    async fn remove_pin(&self, _phone: String) -> Result<(), RemovalFailure> {
        unreachable!("no PIN removed in this test")
    }

    async fn forget(&self, _phone: String) {}

    async fn unlock(&self, _pin: Pin) -> Event {
        unreachable!("no locked number in this test")
    }

    async fn has_pin(&self, _phone: String) -> bool {
        unreachable!("no PIN asked about in this test")
    }

    async fn set_pin(&self, _phone: String, _pin: Pin) -> Result<(), PinFailure> {
        unreachable!("no PIN in this test")
    }

    async fn register(&self, _phone: String, _captcha: Option<String>) -> Event {
        unreachable!("no registration in this test")
    }

    async fn confirm(&self, _code: String) -> Event {
        unreachable!("no code in this test")
    }
}

#[tokio::test]
async fn link_shows_the_qr_code_until_it_is_scanned() {
    let bus = TestBus::start();
    let registrar = Links::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let mut states = proxy
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");

    let () = proxy
        .call("Link", &("+358401234567",))
        .await
        .expect("Link accepted");

    assert_eq!(
        next_state(&mut states).await,
        ("connecting".into(), "".into())
    );
    assert_eq!(
        next_state(&mut states).await,
        ("qr".into(), "111\n101\n111".into())
    );
    assert_eq!(next_state(&mut states).await, ("done".into(), "".into()));
    assert_eq!(*registrar.linked.lock().unwrap(), vec!["+358401234567"]);
}

#[tokio::test]
async fn caller_leaving_the_bus_cancels_the_linking() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, Silent)
        .await
        .expect("service starts");
    let watcher = client(&bus).await;
    let mut states = watcher
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");
    let caller = bus.connect().await;
    let () = zbus::Proxy::new(&caller, SERVICE, PATH, SERVICE)
        .await
        .expect("proxy")
        .call("Link", &("+358401234567",))
        .await
        .expect("Link accepted");
    assert_eq!(
        next_state(&mut states).await,
        ("connecting".into(), "".into())
    );

    caller.close().await.expect("caller leaves");

    assert_eq!(
        next_state(&mut states).await,
        ("failed".into(), "Registration cancelled".into())
    );
}

#[tokio::test]
async fn is_linked_answers_whether_the_numbers_account_is_a_linked_device() {
    let bus = TestBus::start();
    let _service = service::serve(bus.connect().await, Links::default())
        .await
        .expect("service starts");
    let proxy = client(&bus).await;

    let linked: bool = proxy
        .call("IsLinked", &("+447700900123",))
        .await
        .expect("answer");
    let other: bool = proxy
        .call("IsLinked", &("+358401234567",))
        .await
        .expect("answer");

    assert!(linked);
    assert!(!other);
}

#[tokio::test]
async fn relink_links_the_number_again() {
    let bus = TestBus::start();
    let registrar = Links::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let proxy = client(&bus).await;
    let mut states = proxy
        .receive_signal("StateChanged")
        .await
        .expect("subscribe");

    let () = proxy
        .call("Relink", &("+358401234567",))
        .await
        .expect("Relink accepted");

    assert_eq!(
        next_state(&mut states).await,
        ("connecting".into(), "".into())
    );
    assert_eq!(
        next_state(&mut states).await,
        ("qr".into(), "111\n101\n111".into())
    );
    assert_eq!(next_state(&mut states).await, ("done".into(), "".into()));
    assert_eq!(
        *registrar.linked.lock().unwrap(),
        vec!["+358401234567 again"]
    );
}
