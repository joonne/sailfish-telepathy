mod common;

use std::time::Duration;

use common::TestBus;
use signal_register::forget::{Patience, forget_account, sweep};

const NUMBER: &str = "+447700900123";
const OTHER: &str = "+447700900456";

const SIGNAL: &str = "/org/freedesktop/Telepathy/Account/signal/signal/account0";

const QUICK: Patience = Patience {
    every: Duration::from_millis(10),
    checks: 3,
};

/// Leaving Signal when it has nothing to leave: a primary's store.
async fn stays() {}

/// A store root with a store for `NUMBER` and one for `OTHER`.
fn stores() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary root");
    for number in [NUMBER, OTHER] {
        std::fs::create_dir(root.path().join(number)).expect("store folder");
        std::fs::write(root.path().join(number).join("store.db3"), b"").expect("store");
    }
    root
}

#[tokio::test]
async fn a_removed_accounts_store_is_deleted() {
    let bus = TestBus::start();
    let _mission_control =
        common::mission_control::serve(&bus, vec![(SIGNAL, Some(OTHER))], vec![]).await;
    let root = stores();

    forget_account(&bus.connect().await, root.path(), NUMBER, QUICK, stays).await;

    assert!(!root.path().join(NUMBER).exists());
    assert!(root.path().join(OTHER).join("store.db3").exists());
}

#[tokio::test]
async fn a_listed_accounts_store_stays() {
    let bus = TestBus::start();
    let _mission_control =
        common::mission_control::serve(&bus, vec![(SIGNAL, Some(NUMBER))], vec![]).await;
    let root = stores();

    forget_account(&bus.connect().await, root.path(), NUMBER, QUICK, stays).await;

    assert!(root.path().join(NUMBER).join("store.db3").exists());
}

#[tokio::test]
async fn something_other_than_a_number_deletes_nothing() {
    let bus = TestBus::start();
    let _mission_control = common::mission_control::serve(&bus, vec![], vec![]).await;
    let root = stores();
    let inside = root.path().join(NUMBER).join("inside");
    std::fs::create_dir(&inside).expect("inside folder");

    forget_account(
        &bus.connect().await,
        &inside,
        "+447700900123/..",
        QUICK,
        stays,
    )
    .await;

    assert!(inside.exists());
}

#[tokio::test]
async fn sweeping_deletes_stores_without_an_account() {
    let bus = TestBus::start();
    let _mission_control =
        common::mission_control::serve(&bus, vec![(SIGNAL, Some(OTHER))], vec![]).await;
    let root = stores();
    std::fs::create_dir(root.path().join("spike-old-1765000000")).expect("other folder");

    sweep(&bus.connect().await, root.path()).await;

    assert!(!root.path().join(NUMBER).exists());
    assert!(root.path().join(OTHER).join("store.db3").exists());
    assert!(root.path().join("spike-old-1765000000").exists());
}

#[tokio::test]
async fn without_mission_control_sweeping_deletes_nothing() {
    let bus = TestBus::start();
    let root = stores();

    sweep(&bus.connect().await, root.path()).await;

    assert!(root.path().join(NUMBER).join("store.db3").exists());
    assert!(root.path().join(OTHER).join("store.db3").exists());
}

#[tokio::test]
async fn sweeping_a_missing_root_does_nothing() {
    let bus = TestBus::start();
    let _mission_control = common::mission_control::serve(&bus, vec![], vec![]).await;

    sweep(
        &bus.connect().await,
        std::path::Path::new("/nonexistent/telepathy-signal"),
    )
    .await;
}

// A linked device removed from Settings leaves the main phone's list of
// linked devices: it needs its store to, so that goes after.
#[tokio::test]
async fn a_removed_account_leaves_signal_before_its_store_goes() {
    let bus = TestBus::start();
    let _mission_control =
        common::mission_control::serve(&bus, vec![(SIGNAL, Some(OTHER))], vec![]).await;
    let root = stores();
    let store = root.path().join(NUMBER).join("store.db3");
    let store_when_leaving = std::cell::Cell::new(None);

    forget_account(&bus.connect().await, root.path(), NUMBER, QUICK, || async {
        store_when_leaving.set(Some(store.exists()));
    })
    .await;

    assert_eq!(store_when_leaving.get(), Some(true));
    assert!(!root.path().join(NUMBER).exists());
}

#[tokio::test]
async fn a_listed_account_does_not_leave_signal() {
    let bus = TestBus::start();
    let _mission_control =
        common::mission_control::serve(&bus, vec![(SIGNAL, Some(NUMBER))], vec![]).await;
    let root = stores();
    let left = std::cell::Cell::new(false);

    forget_account(&bus.connect().await, root.path(), NUMBER, QUICK, || async {
        left.set(true);
    })
    .await;

    assert!(!left.get());
}
