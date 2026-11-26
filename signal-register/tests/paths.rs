use std::path::PathBuf;

use signal_register::paths::store_root;

#[test]
fn stores_live_under_xdg_data_home() {
    assert_eq!(
        store_root(Some("/data".into()), Some("/home/u".into())),
        Some(PathBuf::from("/data/telepathy-signal"))
    );
}

#[test]
fn stores_fall_back_to_local_share_in_home() {
    assert_eq!(
        store_root(None, Some("/home/u".into())),
        Some(PathBuf::from("/home/u/.local/share/telepathy-signal"))
    );
}

#[test]
fn no_home_means_no_store_root() {
    assert_eq!(store_root(None, None), None);
}

#[test]
fn empty_xdg_data_home_counts_as_unset() {
    assert_eq!(
        store_root(Some("".into()), Some("/home/u".into())),
        Some(PathBuf::from("/home/u/.local/share/telepathy-signal"))
    );
}
