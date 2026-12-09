use presage::Error;
use presage::libsignal_service::push_service::ServiceError;
use presage::libsignal_service::websocket::registration::{
    AuthCredentials, RegistrationLockFailure, RegistrationSessionMetadataResponse,
};
use presage::manager::PinRemovalError;
use presage::manager::RestoreError;
use signal_register::pin::{PinFailure, RemovalFailure, pin_failure_for, removal_failure_for};
use signal_register::presage_registrar::{event_for, unlock_event_for};
use signal_register::registration::{Cause, Event, Failure};

type PresageError = Error<std::io::Error>;

#[test]
fn missing_captcha_asks_for_one() {
    assert_eq!(
        event_for(&PresageError::CaptchaRequired),
        Event::CaptchaRequired
    );
}

#[test]
fn wrong_code_is_rejected() {
    assert_eq!(
        event_for(&PresageError::UnverifiedRegistrationSession),
        Event::Failed(Failure::CodeRejected)
    );
}

#[test]
fn unexpected_errors_are_named_by_their_type() {
    assert_eq!(
        event_for(&PresageError::NotYetRegisteredError),
        Event::Failed(Failure::Unexpected(Cause::Kind(
            "NotYetRegisteredError".into()
        )))
    );
}

#[test]
fn an_unexpected_answer_is_named_by_its_status_only() {
    let error = PresageError::ServiceError(ServiceError::UnhandledResponseCode {
        status: http::StatusCode::UNPROCESSABLE_ENTITY,
        body: "secret".into(),
    });

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::Unexpected(Cause::Status(422)))
    );
}

// What an error carries can be private: only the type's name is kept.
#[test]
fn an_unexpected_service_error_is_named_by_its_type_only() {
    let error = PresageError::ServiceError(ServiceError::InvalidFrame { reason: "secret" });

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::Unexpected(Cause::Kind("InvalidFrame".into())))
    );
}

#[test]
fn rate_limit_asks_to_try_later() {
    let error = PresageError::ServiceError(ServiceError::RateLimitExceeded { retry_after: None });

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::RateLimited { retry_after: None })
    );
}

#[test]
fn registration_lock_explains_how_to_turn_it_off() {
    let error = PresageError::ServiceError(ServiceError::Locked(RegistrationLockFailure {
        length: None,
        time_remaining: None,
        svr1_credentials: None,
        svr2_credentials: None,
    }));

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::RegistrationLocked { runs_out_in: None })
    );
}

// Signal gives the lock's remaining time in milliseconds.
#[test]
fn registration_lock_tells_when_it_runs_out() {
    let error = PresageError::ServiceError(ServiceError::Locked(RegistrationLockFailure {
        length: None,
        time_remaining: Some(6 * 86_400 * 1000),
        svr1_credentials: None,
        svr2_credentials: None,
    }));

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::RegistrationLocked {
            runs_out_in: Some(6 * 86_400)
        })
    );
}

fn session(requested: &[&str]) -> RegistrationSessionMetadataResponse {
    RegistrationSessionMetadataResponse {
        id: "session".into(),
        next_sms: None,
        next_call: None,
        next_verification_attempt: None,
        allowed_to_request_code: false,
        requested_information: requested.iter().map(|r| r.to_string()).collect(),
        verified: false,
    }
}

#[test]
fn rejected_captcha_asks_for_another() {
    let error = PresageError::RequestingCodeForbidden(session(&["captcha"]));

    assert_eq!(event_for(&error), Event::CaptchaRequired);
}

#[test]
fn signal_refusing_to_send_a_code_fails() {
    for error in [
        PresageError::RequestingCodeForbidden(session(&[])),
        PresageError::PushChallengeRequired,
    ] {
        assert_eq!(event_for(&error), Event::Failed(Failure::CodeRefused));
    }
}

#[test]
fn connection_problems_say_signal_was_unreachable() {
    for error in [
        ServiceError::Timeout { reason: "test" },
        ServiceError::SendError {
            reason: "test".into(),
        },
        ServiceError::WsClosing { reason: "test" },
        ServiceError::IO(std::io::Error::other("test")),
    ] {
        assert_eq!(
            event_for(&PresageError::ServiceError(error)),
            Event::Failed(Failure::Unreachable)
        );
    }
}

#[test]
fn rate_limit_keeps_signals_wait() {
    let error = PresageError::ServiceError(ServiceError::RateLimitExceeded {
        retry_after: Some(chrono::Duration::seconds(2400)),
    });

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::RateLimited {
            retry_after: Some(2400)
        })
    );
}

#[test]
fn session_rate_limit_waits_for_signal() {
    let limited = |retry_after: Option<i64>, next_sms: Option<i32>| {
        PresageError::ServiceError(ServiceError::VerificationSessionRateLimited {
            session: RegistrationSessionMetadataResponse {
                next_sms,
                ..session(&[])
            },
            retry_after: retry_after.map(chrono::Duration::seconds),
        })
    };

    for (error, retry_after) in [
        (limited(Some(120), Some(600)), Some(120)),
        (limited(None, Some(600)), Some(600)),
        (limited(None, None), None),
    ] {
        assert_eq!(
            event_for(&error),
            Event::Failed(Failure::RateLimited { retry_after })
        );
    }
}

#[test]
fn a_store_already_registered_is_its_own_failure() {
    assert_eq!(
        event_for(&PresageError::AlreadyRegisteredError),
        Event::Failed(Failure::AlreadyOnThisPhone)
    );
}

#[test]
fn a_pin_for_an_unregistered_number_says_so() {
    assert_eq!(
        pin_failure_for(&PresageError::NotYetRegisteredError),
        PinFailure::NotRegistered
    );
}

#[test]
fn a_pin_without_a_connection_asks_to_check_it() {
    let error = PresageError::ServiceError(ServiceError::Timeout {
        reason: "no network",
    });

    assert_eq!(pin_failure_for(&error), PinFailure::Unreachable);
}

#[test]
fn a_pin_the_backup_failed_for_fails_generically() {
    assert_eq!(
        pin_failure_for(&PresageError::Svr2("enclave".into())),
        PinFailure::Other
    );
}

// Signal gives the PIN backup's login only when the number has a backup.
#[test]
fn a_lock_with_a_pin_backup_asks_for_the_pin() {
    let error = PresageError::ServiceError(ServiceError::Locked(RegistrationLockFailure {
        length: None,
        time_remaining: Some(6 * 86_400 * 1000),
        svr1_credentials: None,
        svr2_credentials: Some(AuthCredentials {
            username: "user".into(),
            password: "password".into(),
        }),
    }));

    assert_eq!(
        event_for(&error),
        Event::Locked {
            runs_out_in: Some(6 * 86_400)
        }
    );
}

#[test]
fn a_wrong_pin_tells_the_tries_left() {
    assert_eq!(
        unlock_event_for(&RestoreError::WrongPin { tries_left: 4 }),
        Event::WrongPin { tries_left: 4 }
    );
}

#[test]
fn a_missing_pin_backup_says_so() {
    assert_eq!(
        unlock_event_for(&RestoreError::NoBackup),
        Event::NoPinBackup
    );
}

// Asking the PIN again costs no try: only a wrong PIN does.
#[test]
fn other_restore_failures_count_as_signal_unreachable() {
    assert_eq!(
        unlock_event_for(&RestoreError::Other("connection reset".into())),
        Event::Failed(Failure::Unreachable)
    );
}

/// Registering wraps Signal's answer in a provisioning error.
fn while_registering(error: ServiceError) -> PresageError {
    PresageError::ProvisioningError(
        presage::libsignal_service::provisioning::ProvisioningError::ServiceError(error),
    )
}

#[test]
fn a_lock_answered_to_registering_asks_for_the_pin() {
    let error = while_registering(ServiceError::Locked(RegistrationLockFailure {
        length: None,
        time_remaining: Some(6 * 86_400 * 1000),
        svr1_credentials: None,
        svr2_credentials: Some(AuthCredentials {
            username: "user".into(),
            password: "password".into(),
        }),
    }));

    assert_eq!(
        event_for(&error),
        Event::Locked {
            runs_out_in: Some(6 * 86_400)
        }
    );
}

#[test]
fn a_rate_limit_answered_to_registering_asks_to_wait() {
    let error = while_registering(ServiceError::RateLimitExceeded { retry_after: None });

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::RateLimited { retry_after: None })
    );
}

#[test]
fn an_unexpected_answer_to_registering_is_named_by_its_status() {
    let error = while_registering(ServiceError::UnhandledResponseCode {
        status: http::StatusCode::UNPROCESSABLE_ENTITY,
        body: "secret".into(),
    });

    assert_eq!(
        event_for(&error),
        Event::Failed(Failure::Unexpected(Cause::Status(422)))
    );
}

#[test]
fn a_pin_removal_without_a_connection_asks_to_check_it() {
    let error = PinRemovalError::LockStillOn(PresageError::ServiceError(ServiceError::Timeout {
        reason: "no network",
    }));

    assert_eq!(removal_failure_for(&error), RemovalFailure::Unreachable);
}

#[test]
fn a_pin_removal_for_a_number_not_registered_says_so() {
    let error = PinRemovalError::LockStillOn(PresageError::NotYetRegisteredError);

    assert_eq!(removal_failure_for(&error), RemovalFailure::NotRegistered);
}

#[test]
fn a_backup_not_deleted_is_kept_whatever_the_cause() {
    let error = PinRemovalError::BackupKept(PresageError::Svr2("enclave".into()));

    assert_eq!(removal_failure_for(&error), RemovalFailure::BackupKept);
}

#[test]
fn a_lock_not_turned_off_otherwise_fails_generically() {
    let error = PinRemovalError::LockStillOn(PresageError::Svr2("enclave".into()));

    assert_eq!(removal_failure_for(&error), RemovalFailure::Other);
}
