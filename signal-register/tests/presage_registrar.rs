use signal_register::presage_registrar::PresageRegistrar;
use signal_register::registration::{Event, Failure};
use signal_register::service::Registrar;

#[tokio::test]
async fn unopenable_store_fails_registration() {
    let registrar = PresageRegistrar::spawn("/nonexistent/telepathy-signal".into());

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
