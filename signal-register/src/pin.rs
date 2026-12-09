//! Why setting or removing a PIN failed, in words for the account page.

use presage::manager::PinRemovalError;

use crate::presage_registrar::unreachable;

/// Never carries the PIN, the number or Signal's own message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinFailure {
    NotRegistered,
    Unreachable,
    Other,
}

impl PinFailure {
    pub fn detail(self) -> &'static str {
        match self {
            PinFailure::NotRegistered => "This Signal account is not registered on this phone",
            PinFailure::Unreachable => {
                "Could not reach Signal. Check the connection and try again."
            }
            PinFailure::Other => "Setting the PIN failed",
        }
    }
}

/// The failure a Presage error stands for.
pub fn pin_failure_for<S: std::error::Error>(error: &presage::Error<S>) -> PinFailure {
    match error {
        presage::Error::NotYetRegisteredError => PinFailure::NotRegistered,
        presage::Error::ServiceError(error) if unreachable(error) => PinFailure::Unreachable,
        _ => PinFailure::Other,
    }
}

/// Why removing a PIN failed. Never carries the number or Signal's message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemovalFailure {
    NotRegistered,
    /// Nothing changed: Signal could not be reached.
    Unreachable,
    /// Registration lock is off, but the backup under the PIN is kept.
    BackupKept,
    Other,
}

impl RemovalFailure {
    pub fn detail(self) -> &'static str {
        match self {
            RemovalFailure::NotRegistered => PinFailure::NotRegistered.detail(),
            RemovalFailure::Unreachable => PinFailure::Unreachable.detail(),
            RemovalFailure::BackupKept => {
                "Registration lock is off, but Signal still keeps the PIN backup. Try again to delete it."
            }
            RemovalFailure::Other => "Removing the PIN failed",
        }
    }
}

/// The failure a failed removal stands for.
pub fn removal_failure_for<S: std::error::Error>(
    error: &PinRemovalError<presage::Error<S>>,
) -> RemovalFailure {
    match error {
        PinRemovalError::BackupKept(_) => RemovalFailure::BackupKept,
        PinRemovalError::LockStillOn(error) => match pin_failure_for(error) {
            PinFailure::NotRegistered => RemovalFailure::NotRegistered,
            PinFailure::Unreachable => RemovalFailure::Unreachable,
            PinFailure::Other => RemovalFailure::Other,
        },
    }
}
