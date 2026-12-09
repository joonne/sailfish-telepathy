//! Why setting a PIN failed, in words for the account page.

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
