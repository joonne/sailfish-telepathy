mod common;

use signal_register::presage_registrar::PresageRegistrar;
use signal_register::registration::{Event, Failure};
use signal_register::service::Registrar;

#[tokio::test]
async fn unopenable_store_fails_registration() {
    let registrar = PresageRegistrar::spawn(
        "/nonexistent/telepathy-signal".into(),
        common::TestBus::start().connect().await,
    );

    assert_eq!(
        registrar.register("+358401234567".into(), None).await,
        Event::Failed(Failure::Other)
    );
}

#[test]
fn store_lives_in_a_private_directory_per_phone_number() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().expect("temp dir");

    let path = signal_register::presage_registrar::prepare_store(root.path(), "+358401234567")
        .expect("store directory");

    assert_eq!(path, root.path().join("+358401234567/store.db3"));
    let mode = std::fs::metadata(path.parent().unwrap())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[tokio::test]
async fn forgetting_deletes_a_removed_accounts_store() {
    let bus = common::TestBus::start();
    let _mission_control = common::mission_control::serve(&bus, vec![], vec![]).await;
    let root = tempfile::tempdir().expect("temp dir");
    std::fs::create_dir(root.path().join("+447700900123")).expect("store folder");
    let registrar = PresageRegistrar::spawn(root.path().into(), bus.connect().await);

    registrar.forget("+447700900123".into()).await;

    assert!(!root.path().join("+447700900123").exists());
}

#[tokio::test]
async fn a_pin_for_a_number_without_a_store_is_not_registered() {
    let root = tempfile::tempdir().expect("temp dir");
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    let set = registrar
        .set_pin(
            "+447700900123".into(),
            presage::pin::Pin::parse("2580").unwrap(),
        )
        .await;

    assert_eq!(set, Err(signal_register::pin::PinFailure::NotRegistered));
    assert!(!root.path().join("+447700900123").exists());
}

#[tokio::test]
async fn a_number_without_a_store_has_no_pin() {
    let root = tempfile::tempdir().expect("temp dir");
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    assert!(!registrar.has_pin("+447700900123".into()).await);
    assert!(!root.path().join("+447700900123").exists());
}

/// A store for `phone` under `root`, with registration lock on or off.
async fn store_with_lock(root: &std::path::Path, phone: &str, on: bool) {
    use presage::store::StateStore;
    let path = signal_register::presage_registrar::prepare_store(root, phone).expect("store path");
    let store = presage_store_sqlite::SqliteStore::open_with_passphrase(
        path.to_str().unwrap(),
        None,
        presage::model::identity::OnNewIdentity::Trust,
    )
    .await
    .expect("store opens");
    store
        .store_registration_lock(on)
        .await
        .expect("lock stored");
}

#[tokio::test]
async fn a_number_whose_store_keeps_the_lock_has_a_pin() {
    let root = tempfile::tempdir().expect("temp dir");
    store_with_lock(root.path(), "+447700900123", true).await;
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    assert!(registrar.has_pin("+447700900123".into()).await);
}

#[tokio::test]
async fn a_number_whose_store_has_no_lock_has_no_pin() {
    let root = tempfile::tempdir().expect("temp dir");
    store_with_lock(root.path(), "+447700900123", false).await;
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    assert!(!registrar.has_pin("+447700900123".into()).await);
}
