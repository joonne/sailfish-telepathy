mod common;

use common::TestBus;
use signal_register::mission_control::accounts;

const NUMBER: &str = "+447700900123";
const OTHER: &str = "+447700900456";

const SIGNAL: &str = "/org/freedesktop/Telepathy/Account/signal/signal/account0";
const DISABLED: &str = "/org/freedesktop/Telepathy/Account/signal/signal/account1";
const PHONE: &str = "/org/freedesktop/Telepathy/Account/ring/tel/account0";

#[tokio::test]
async fn every_account_with_its_number() {
    let bus = TestBus::start();
    let _mission_control = common::mission_control::serve(
        &bus,
        vec![(SIGNAL, Some(NUMBER)), (PHONE, None)],
        vec![(DISABLED, Some(OTHER))],
    )
    .await;

    let mut listed = accounts(&bus.connect().await).await.expect("listed");
    listed.sort();

    assert_eq!(
        listed,
        vec![
            (PHONE.to_owned(), None),
            (SIGNAL.to_owned(), Some(NUMBER.to_owned())),
            (DISABLED.to_owned(), Some(OTHER.to_owned())),
        ]
    );
}

#[tokio::test]
async fn no_mission_control_lists_nothing() {
    let bus = TestBus::start();

    assert_eq!(accounts(&bus.connect().await).await, None);
}
