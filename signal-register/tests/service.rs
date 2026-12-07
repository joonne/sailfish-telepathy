mod common;

use common::TestBus;
use futures_util::StreamExt;
use signal_register::registration::Event;
use signal_register::service::{self, Registrar};

const SERVICE: &str = "io.github.sailfish_telepathy.SignalRegister";
const PATH: &str = "/io/github/sailfish_telepathy/SignalRegister";

/// Answers every registration attempt with a captcha request.
struct WantsCaptcha;

impl Registrar for WantsCaptcha {
    async fn forget(&self, _phone: String) {}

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
    async fn forget(&self, _phone: String) {}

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
    async fn forget(&self, _phone: String) {}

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

#[tokio::test]
async fn forget_answers_at_once_and_forgets_in_the_background() {
    let bus = TestBus::start();
    let registrar = Forgetful::default();
    let _service = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");

    let () = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        client(&bus).await.call("Forget", &("+447700900123",)),
    )
    .await
    .expect("answered within 5 s")
    .expect("Forget accepted");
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

/// Forgets once told to.
#[derive(Clone, Default)]
struct ForgetsWhenTold {
    told: std::sync::Arc<tokio::sync::Notify>,
}

impl Registrar for ForgetsWhenTold {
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
async fn forgetting_keeps_the_service_running_until_done() {
    let bus = TestBus::start();
    let registrar = ForgetsWhenTold::default();
    let mut served = service::serve(bus.connect().await, registrar.clone())
        .await
        .expect("service starts");
    let () = client(&bus)
        .await
        .call("Forget", &("+447700900123",))
        .await
        .expect("Forget accepted");

    let early =
        tokio::time::timeout(std::time::Duration::from_millis(200), served.forgotten()).await;
    registrar.told.notify_one();
    let done = tokio::time::timeout(std::time::Duration::from_secs(5), served.forgotten()).await;

    assert!(early.is_err(), "done before forgetting ended");
    assert!(done.is_ok(), "not done within 5 s of forgetting ending");
}
