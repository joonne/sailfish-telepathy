//! Mission Control's accounts, read over D-Bus.

use std::collections::HashMap;

use zbus::Connection;
use zbus::proxy::CacheProperties;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

const SERVICE: &str = "org.freedesktop.Telepathy.AccountManager";
const PATH: &str = "/org/freedesktop/Telepathy/AccountManager";
const ACCOUNT: &str = "org.freedesktop.Telepathy.Account";

async fn proxy<'a>(
    connection: &Connection,
    path: &'a str,
    interface: &'a str,
) -> zbus::Result<zbus::Proxy<'a>> {
    zbus::proxy::Builder::new(connection)
        .destination(SERVICE)?
        .path(path)?
        .interface(interface)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// Every account, valid or not, as its object path and `account` parameter.
/// `None` when any of it cannot be read: a partial list would lose numbers.
pub async fn accounts(connection: &Connection) -> Option<Vec<(String, Option<String>)>> {
    let manager = proxy(connection, PATH, SERVICE).await.ok()?;
    let mut paths: Vec<OwnedObjectPath> = manager.get_property("ValidAccounts").await.ok()?;
    paths.extend(
        manager
            .get_property::<Vec<OwnedObjectPath>>("InvalidAccounts")
            .await
            .ok()?,
    );
    let mut listed = Vec::with_capacity(paths.len());
    for path in paths {
        let account = proxy(connection, path.as_str(), ACCOUNT).await.ok()?;
        let parameters: HashMap<String, OwnedValue> =
            account.get_property("Parameters").await.ok()?;
        let number = parameters
            .get("account")
            .and_then(|value| String::try_from(value.clone()).ok());
        listed.push((path.to_string(), number));
    }
    Some(listed)
}
