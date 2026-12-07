//! A fake Mission Control: its account manager and accounts' parameters.

use std::collections::HashMap;

use zbus::interface;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::TestBus;

/// An account's object path and `account` parameter.
pub type Listed = (&'static str, Option<&'static str>);

struct AccountManager {
    valid: Vec<&'static str>,
    invalid: Vec<&'static str>,
}

fn paths(paths: &[&str]) -> Vec<OwnedObjectPath> {
    paths
        .iter()
        .map(|path| OwnedObjectPath::try_from(*path).expect("object path"))
        .collect()
}

#[interface(name = "org.freedesktop.Telepathy.AccountManager")]
impl AccountManager {
    #[zbus(property)]
    fn valid_accounts(&self) -> Vec<OwnedObjectPath> {
        paths(&self.valid)
    }

    #[zbus(property)]
    fn invalid_accounts(&self) -> Vec<OwnedObjectPath> {
        paths(&self.invalid)
    }
}

struct Account {
    number: Option<&'static str>,
}

#[interface(name = "org.freedesktop.Telepathy.Account")]
impl Account {
    #[zbus(property)]
    fn parameters(&self) -> HashMap<String, OwnedValue> {
        self.number
            .iter()
            .map(|number| {
                (
                    "account".to_owned(),
                    Value::from(*number).try_into().expect("owned value"),
                )
            })
            .collect()
    }
}

/// Serves Mission Control on `bus` until the returned connection is dropped.
pub async fn serve(bus: &TestBus, valid: Vec<Listed>, invalid: Vec<Listed>) -> zbus::Connection {
    let connection = bus.connect().await;
    let server = connection.object_server();
    server
        .at(
            "/org/freedesktop/Telepathy/AccountManager",
            AccountManager {
                valid: valid.iter().map(|(path, _)| *path).collect(),
                invalid: invalid.iter().map(|(path, _)| *path).collect(),
            },
        )
        .await
        .expect("account manager");
    for (path, number) in valid.into_iter().chain(invalid) {
        server.at(path, Account { number }).await.expect("account");
    }
    connection
        .request_name("org.freedesktop.Telepathy.AccountManager")
        .await
        .expect("bus name");
    connection
}
