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

// Presage starts linking by clearing the store's registration: it must
// only ever get a fresh one, never a number's store.
#[test]
fn linking_gets_a_fresh_private_store_of_its_own() {
    use std::os::unix::fs::PermissionsExt;
    let root = tempfile::tempdir().expect("temp dir");
    let left = signal_register::presage_registrar::prepare_linking(root.path()).unwrap();
    std::fs::write(&left, b"an earlier attempt").unwrap();

    let path = signal_register::presage_registrar::prepare_linking(root.path()).unwrap();

    assert_eq!(path, root.path().join(".linking/store.db3"));
    assert!(!path.exists());
    let mode = std::fs::metadata(path.parent().unwrap())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o700);
}

#[test]
fn a_link_for_the_number_becomes_its_store() {
    use signal_register::presage_registrar::{finish_link, prepare_linking};
    let root = tempfile::tempdir().expect("temp dir");
    std::fs::write(prepare_linking(root.path()).unwrap(), b"linked").unwrap();

    let finished = finish_link(root.path(), "+447700900123", "+447700900123", false);

    assert_eq!(finished, Ok(()));
    assert_eq!(
        std::fs::read(root.path().join("+447700900123/store.db3")).unwrap(),
        b"linked"
    );
    assert!(!root.path().join(".linking").exists());
}

#[test]
fn a_link_for_another_number_is_dropped() {
    use signal_register::presage_registrar::{finish_link, prepare_linking};
    let root = tempfile::tempdir().expect("temp dir");
    std::fs::write(prepare_linking(root.path()).unwrap(), b"linked").unwrap();

    let finished = finish_link(root.path(), "+447700900123", "+447700900999", false);

    assert_eq!(finished, Err(Failure::OtherNumber));
    assert!(!root.path().join("+447700900123").exists());
    assert!(!root.path().join("+447700900999").exists());
    assert!(!root.path().join(".linking").exists());
}

#[test]
fn a_link_never_replaces_a_numbers_store() {
    use signal_register::presage_registrar::{finish_link, prepare_linking, prepare_store};
    let root = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        prepare_store(root.path(), "+447700900123").unwrap(),
        b"primary",
    )
    .unwrap();
    std::fs::write(prepare_linking(root.path()).unwrap(), b"linked").unwrap();

    let finished = finish_link(root.path(), "+447700900123", "+447700900123", false);

    assert_eq!(finished, Err(Failure::AlreadyOnThisPhone));
    assert_eq!(
        std::fs::read(root.path().join("+447700900123/store.db3")).unwrap(),
        b"primary"
    );
    assert!(!root.path().join(".linking").exists());
}

#[tokio::test]
async fn linking_a_number_with_a_store_here_is_refused_before_asking_signal() {
    let root = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        signal_register::presage_registrar::prepare_store(root.path(), "+447700900123").unwrap(),
        b"primary",
    )
    .unwrap();
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    assert_eq!(
        registrar.link("+447700900123".into(), false).await,
        Event::Failed(Failure::AlreadyOnThisPhone)
    );
    assert!(!root.path().join(".linking").exists());
}

// Presage keeps no device id for a registered primary; Signal gives a
// linked device its own, never the primary's 1.
#[test]
fn only_a_device_id_other_than_the_primarys_is_linked() {
    use signal_register::presage_registrar::is_linked_device;

    assert!(!is_linked_device(None));
    assert!(!is_linked_device(Some(1)));
    assert!(is_linked_device(Some(2)));
}

#[tokio::test]
async fn a_number_without_a_store_is_not_linked() {
    let root = tempfile::tempdir().expect("temp dir");
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    assert!(!registrar.is_linked("+447700900123".into()).await);
    assert!(!root.path().join("+447700900123").exists());
}

// The account stays: its folder keeps what else the connection manager
// keeps there, only the store is the new link's.
#[test]
fn a_link_again_replaces_only_the_numbers_store() {
    use signal_register::presage_registrar::{finish_link, prepare_linking, prepare_store};
    let root = tempfile::tempdir().expect("temp dir");
    let old = prepare_store(root.path(), "+447700900123").unwrap();
    std::fs::write(&old, b"unlinked").unwrap();
    std::fs::write(old.with_extension("db3-wal"), b"old journal").unwrap();
    std::fs::write(root.path().join("+447700900123/links"), b"kept").unwrap();
    std::fs::write(prepare_linking(root.path()).unwrap(), b"linked").unwrap();

    let finished = finish_link(root.path(), "+447700900123", "+447700900123", true);

    assert_eq!(finished, Ok(()));
    let folder = root.path().join("+447700900123");
    assert_eq!(std::fs::read(folder.join("store.db3")).unwrap(), b"linked");
    assert!(!folder.join("store.db3-wal").exists());
    assert_eq!(std::fs::read(folder.join("links")).unwrap(), b"kept");
    assert!(!root.path().join(".linking").exists());
}

#[tokio::test]
async fn linking_again_a_number_whose_store_is_not_linked_is_refused() {
    let root = tempfile::tempdir().expect("temp dir");
    std::fs::write(
        signal_register::presage_registrar::prepare_store(root.path(), "+447700900123").unwrap(),
        b"primary",
    )
    .unwrap();
    let registrar =
        PresageRegistrar::spawn(root.path().into(), common::TestBus::start().connect().await);

    assert_eq!(
        registrar.link("+447700900123".into(), true).await,
        Event::Failed(Failure::NotLinked)
    );
    assert_eq!(
        std::fs::read(root.path().join("+447700900123/store.db3")).unwrap(),
        b"primary"
    );
}
