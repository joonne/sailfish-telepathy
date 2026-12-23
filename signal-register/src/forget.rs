//! Forgetting a removed account: its store goes once Mission Control no longer
//! lists it. Settings asks before its cancel window ends, so this waits.

use std::future::Future;
use std::path::Path;
use std::time::Duration;

use zbus::Connection;

use crate::mission_control;
use crate::paths::{is_number, store_dir};

/// Settings waits about five seconds before deleting; Mission Control follows.
pub const SETTINGS: Patience = Patience {
    every: Duration::from_secs(2),
    checks: 15,
};

/// How often, and how many times, to look for the account.
#[derive(Debug, Clone, Copy)]
pub struct Patience {
    pub every: Duration,
    pub checks: u32,
}

/// Calls `remove` once `accounts` (Mission Control's Signal numbers) no
/// longer has `number`.
pub async fn forget_when_removed<A, F, R>(
    number: &str,
    accounts: A,
    remove: impl FnOnce() -> R,
    patience: Patience,
) where
    A: Fn() -> F,
    F: Future<Output = Option<Vec<String>>>,
    R: Future<Output = ()>,
{
    for _ in 0..patience.checks {
        tokio::time::sleep(patience.every).await;
        if accounts()
            .await
            .is_some_and(|numbers| !numbers.iter().any(|n| n == number))
        {
            remove().await;
            return;
        }
    }
}

/// Telepathy account object paths name the connection manager and protocol.
const SIGNAL_ACCOUNTS: &str = "/org/freedesktop/Telepathy/Account/signal/signal/";

/// The numbers of the Signal accounts among Mission Control's accounts, given
/// as each account's object path and `account` parameter.
pub fn signal_numbers(accounts: Vec<(String, Option<String>)>) -> Vec<String> {
    accounts
        .into_iter()
        .filter(|(path, _)| path.starts_with(SIGNAL_ACCOUNTS))
        .filter_map(|(_, number)| number)
        .collect()
}

/// Deletes `number`'s store under `root` once Mission Control, on
/// `connection`, no longer lists a Signal account for it: after `leave`,
/// which takes a linked device off the account while it has the store.
pub async fn forget_account<L>(
    connection: &Connection,
    root: &Path,
    number: &str,
    patience: Patience,
    leave: impl FnOnce() -> L,
) where
    L: Future<Output = ()>,
{
    let Some(store) = store_dir(root, number) else {
        return;
    };
    forget_when_removed(
        number,
        || async {
            mission_control::accounts(connection)
                .await
                .map(signal_numbers)
        },
        || async {
            leave().await;
            // Nothing to do if it cannot be deleted; a later registration replaces it.
            let _ = std::fs::remove_dir_all(&store);
        },
        patience,
    )
    .await;
}

/// The store folders, by name, whose number has no Signal account: left
/// behind by an account removed where we could not see it.
pub fn leftovers(folders: Vec<String>, accounts: &[String]) -> Vec<String> {
    folders
        .into_iter()
        .filter(|folder| is_number(folder) && !accounts.contains(folder))
        .collect()
}

/// Deletes the stores under `root` whose number has no Signal account in
/// Mission Control, on `connection`. Nothing if Mission Control cannot be read.
pub async fn sweep(connection: &Connection, root: &Path) {
    let Some(accounts) = mission_control::accounts(connection)
        .await
        .map(signal_numbers)
    else {
        return;
    };
    let folders = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    for folder in leftovers(folders, &accounts) {
        // One left in place fails its registration as already registered.
        let _ = std::fs::remove_dir_all(root.join(folder));
    }
}
