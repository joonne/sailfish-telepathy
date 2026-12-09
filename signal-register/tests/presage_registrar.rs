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
