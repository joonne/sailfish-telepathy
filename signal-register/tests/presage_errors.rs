use presage::Error;
use presage::libsignal_service::push_service::ServiceError;
use presage::libsignal_service::websocket::registration::{
    RegistrationLockFailure, RegistrationSessionMetadataResponse,
};
use signal_register::presage_registrar::event_for;
use signal_register::registration::{Event, Failure};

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
fn unexpected_errors_fail_generically() {
    assert_eq!(
        event_for(&PresageError::NotYetRegisteredError),
        Event::Failed(Failure::Other)
    );
}

#[test]
fn rate_limit_asks_to_try_later() {
    let error = PresageError::ServiceError(ServiceError::RateLimitExceeded { retry_after: None });

    assert_eq!(event_for(&error), Event::Failed(Failure::RateLimited));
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
        Event::Failed(Failure::RegistrationLocked)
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
