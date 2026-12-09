use signal_register::presage_registrar::to_rewrite;

#[test]
fn what_was_restored_is_written_again_once_locked_again() {
    assert_eq!(
        to_rewrite(Ok(Some("contents")), true),
        Some(Some("contents"))
    );
}

#[test]
fn an_empty_storage_service_gets_what_this_device_knows() {
    assert_eq!(to_rewrite::<&str>(Ok(None), true), Some(None));
}

// Unread contents under the old key are not overwritten.
#[test]
fn a_failed_restore_writes_nothing() {
    assert_eq!(to_rewrite::<&str>(Err(()), true), None);
}

// Under a key no PIN backs up, the contents could not be restored again.
#[test]
fn without_the_lock_again_nothing_is_written() {
    assert_eq!(to_rewrite(Ok(Some("contents")), false), None);
}
