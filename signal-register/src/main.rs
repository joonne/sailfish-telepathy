//! D-Bus activated helper that registers this device as the primary Signal
//! device, or links it to Signal on another phone. Exits shortly after the registration ends, or when left unused.
//!
//! No tracing subscriber is installed on purpose: Presage and libsignal log
//! phone numbers and identifiers, and nothing here should reach the journal.

use std::process::ExitCode;
use std::time::Duration;

use signal_register::paths::store_root;
use signal_register::presage_registrar::PresageRegistrar;
use signal_register::service;

/// Lets the final StateChanged signal reach the account plugin.
const FINISH_DELAY: Duration = Duration::from_secs(2);
/// Exit if activated but never started, as the Telegram helper does, once
/// any account asked to be forgotten has been and any PIN asked for is set.
const IDLE_EXIT: Duration = Duration::from_secs(60);

#[tokio::main]
async fn main() -> ExitCode {
    let Some(root) = store_root(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME")) else {
        eprintln!("signal-register: HOME is not set");
        return ExitCode::FAILURE;
    };
    let connection = match zbus::Connection::session().await {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("signal-register: cannot connect to the session bus: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut served = match service::serve(
        connection.clone(),
        PresageRegistrar::spawn(root, connection),
    )
    .await
    {
        Ok(served) => served,
        Err(error) => {
            eprintln!("signal-register: cannot start the service: {error}");
            return ExitCode::FAILURE;
        }
    };
    if tokio::time::timeout(IDLE_EXIT, served.finished())
        .await
        .is_err()
        && served.is_idle()
    {
        served.settled().await;
        return ExitCode::SUCCESS;
    }
    served.finished().await;
    tokio::time::sleep(FINISH_DELAY).await;
    served.settled().await;
    ExitCode::SUCCESS
}
