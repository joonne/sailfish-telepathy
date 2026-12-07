use std::path::PathBuf;

use signal_register::paths::{store_dir, store_root};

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

#[test]
fn a_numbers_store_is_its_folder_under_the_root() {
    assert_eq!(
        store_dir(&PathBuf::from("/data/telepathy-signal"), "+447700900123"),
        Some(PathBuf::from("/data/telepathy-signal/+447700900123"))
    );
}

#[test]
fn only_a_phone_number_names_a_store() {
    let root = PathBuf::from("/data/telepathy-signal");
    for not_a_number in [
        "",
        "+",
        "447700900123",
        "+44770090012a",
        "+../..",
        "../+1",
        "+1/2",
    ] {
        assert_eq!(store_dir(&root, not_a_number), None, "{not_a_number:?}");
    }
}
