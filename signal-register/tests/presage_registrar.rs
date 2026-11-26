use signal_register::presage_registrar::PresageRegistrar;
use signal_register::registration::{Event, Failure};
use signal_register::service::Registrar;

#[tokio::test]
async fn unopenable_store_fails_registration() {
    let registrar = PresageRegistrar::spawn("/nonexistent/signal/store.db3".into(), None);

    assert_eq!(
        registrar.register("+358401234567".into(), None).await,
        Event::Failed(Failure::Other)
    );
}
