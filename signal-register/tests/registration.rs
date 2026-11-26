use signal_register::registration::{Backend, Effect, Event, Failure, Rejected, State, step};

#[test]
fn start_registers_the_phone_without_a_captcha() {
    let (state, effects) = step(State::Idle, Event::Start("+358401234567".into())).unwrap();

    assert_eq!(
        state,
        State::Connecting {
            phone: "+358401234567".into()
        }
    );
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", ""),
            Effect::Backend(Backend::Register {
                phone: "+358401234567".into(),
                captcha: None
            }),
        ]
    );
}

fn phone() -> String {
    "+358401234567".into()
}

#[test]
fn captcha_required_asks_the_user_for_a_captcha() {
    let (state, effects) =
        step(State::Connecting { phone: phone() }, Event::CaptchaRequired).unwrap();

    assert_eq!(state, State::Captcha { phone: phone() });
    assert_eq!(effects, vec![Effect::StateChanged("captcha", "")]);
}

#[test]
fn submitted_captcha_registers_the_phone_with_it() {
    let (state, effects) = step(
        State::Captcha { phone: phone() },
        Event::Submit("signal-hcaptcha.token".into()),
    )
    .unwrap();

    assert_eq!(state, State::Connecting { phone: phone() });
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", ""),
            Effect::Backend(Backend::Register {
                phone: phone(),
                captcha: Some("signal-hcaptcha.token".into())
            }),
        ]
    );
}

#[test]
fn code_sent_asks_the_user_for_the_code() {
    let (state, effects) = step(State::Connecting { phone: phone() }, Event::CodeSent).unwrap();

    assert_eq!(state, State::Code);
    assert_eq!(effects, vec![Effect::StateChanged("code", "")]);
}

#[test]
fn submitted_code_is_confirmed() {
    let (state, effects) = step(State::Code, Event::Submit("123456".into())).unwrap();

    assert_eq!(state, State::Confirming);
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", ""),
            Effect::Backend(Backend::Confirm {
                code: "123456".into()
            }),
        ]
    );
}

#[test]
fn registered_finishes_the_registration() {
    let (state, effects) = step(State::Confirming, Event::Registered).unwrap();

    assert_eq!(state, State::Done);
    assert_eq!(effects, vec![Effect::StateChanged("done", "")]);
}

#[test]
fn backend_failure_fails_the_registration_from_any_waiting_state() {
    for waiting in [
        State::Connecting { phone: phone() },
        State::Captcha { phone: phone() },
        State::Code,
        State::Confirming,
    ] {
        let (state, effects) = step(waiting, Event::Failed(Failure::CodeRejected)).unwrap();

        assert_eq!(state, State::Failed);
        assert_eq!(
            effects,
            vec![Effect::StateChanged(
                "failed",
                "Signal did not accept the code"
            )]
        );
    }
}

#[test]
fn cancel_stops_the_backend_and_fails_the_registration() {
    let (state, effects) = step(State::Code, Event::Cancel).unwrap();

    assert_eq!(state, State::Failed);
    assert_eq!(
        effects,
        vec![
            Effect::Backend(Backend::Abort),
            Effect::StateChanged("failed", "Registration cancelled"),
        ]
    );
}

#[test]
fn start_is_rejected_while_a_registration_is_running() {
    assert_eq!(
        step(State::Code, Event::Start(phone())),
        Err(Rejected::Busy)
    );
}

#[test]
fn submit_is_rejected_when_no_input_is_expected() {
    for state in [
        State::Idle,
        State::Connecting { phone: phone() },
        State::Confirming,
        State::Done,
        State::Failed,
    ] {
        assert_eq!(
            step(state, Event::Submit("123456".into())),
            Err(Rejected::NotExpected)
        );
    }
}

#[test]
fn start_is_rejected_after_registration_succeeded() {
    assert_eq!(
        step(State::Done, Event::Start(phone())),
        Err(Rejected::AlreadyRegistered)
    );
}
