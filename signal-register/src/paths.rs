//! Where Signal stores live on the device.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// `$XDG_DATA_HOME/telepathy-signal`, or `$HOME/.local/share/telepathy-signal`.
/// An empty `XDG_DATA_HOME` counts as unset, as the XDG spec says.
pub fn store_root(xdg_data_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let data_home = match xdg_data_home.filter(|value| !value.is_empty()) {
        Some(data_home) => PathBuf::from(data_home),
        None => PathBuf::from(home?).join(".local/share"),
    };
    Some(data_home.join("telepathy-signal"))
}

/// The folder of `number`'s store: `<root>/<number>`, for a number written as
/// `+` and digits only, so the folder is always directly under `root`.
pub fn store_dir(root: &Path, number: &str) -> Option<PathBuf> {
    is_number(number).then(|| root.join(number))
}

/// `+` and digits only, as stores' folders are named.
pub fn is_number(text: &str) -> bool {
    text.strip_prefix('+')
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}
