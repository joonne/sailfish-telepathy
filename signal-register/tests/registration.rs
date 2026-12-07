use signal_register::registration::{Backend, Effect, Event, Failure, Rejected, State, step};

// Each registration call opens a Signal session, and Signal refuses a second
// one this soon: so the captcha comes first and the phone registers once.
#[test]
fn start_asks_for_a_captcha_before_contacting_signal() {
    let (state, effects) = step(State::Idle, Event::Start("+358401234567".into())).unwrap();

    assert_eq!(
        state,
        State::Captcha {
            phone: "+358401234567".into()
        }
    );
    assert_eq!(
        effects,
        vec![Effect::StateChanged("captcha", String::new())]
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
    assert_eq!(
        effects,
        vec![Effect::StateChanged("captcha", String::new())]
    );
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
            Effect::StateChanged("connecting", String::new()),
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
    assert_eq!(effects, vec![Effect::StateChanged("code", String::new())]);
}

#[test]
fn submitted_code_is_confirmed() {
    let (state, effects) = step(State::Code, Event::Submit("123456".into())).unwrap();

    assert_eq!(state, State::Confirming);
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", String::new()),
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
    assert_eq!(effects, vec![Effect::StateChanged("done", String::new())]);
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
                "Signal did not accept the code".into()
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
            Effect::StateChanged("failed", "Registration cancelled".into()),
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

#[test]
fn rate_limit_tells_how_long_to_wait() {
    let failure = Failure::RateLimited {
        retry_after: Some(40 * 60),
    };

    let (_, effects) = step(State::Captcha { phone: phone() }, Event::Failed(failure)).unwrap();

    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "Too many attempts. Try again in about 40 minutes.".into()
        )]
    );
}

#[test]
fn rate_limit_wait_reads_naturally() {
    for (seconds, wait) in [
        (30, "a minute"),
        (60, "a minute"),
        (61, "2 minutes"),
        (90 * 60, "90 minutes"),
        (90 * 60 + 1, "2 hours"),
        (3 * 3600, "3 hours"),
        (24 * 3600, "24 hours"),
        (48 * 3600, "48 hours"),
        (48 * 3600 + 1, "3 days"),
        (7 * 86_400, "7 days"),
    ] {
        let failure = Failure::RateLimited {
            retry_after: Some(seconds),
        };

        let (_, effects) = step(State::Code, Event::Failed(failure)).unwrap();

        assert_eq!(
            effects,
            vec![Effect::StateChanged(
                "failed",
                format!("Too many attempts. Try again in about {wait}.")
            )],
            "{seconds} s"
        );
    }
}

#[test]
fn registration_lock_says_how_to_turn_it_off() {
    let failure = Failure::RegistrationLocked { runs_out_in: None };

    let (_, effects) = step(State::Code, Event::Failed(failure)).unwrap();

    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "This number has a Signal registration lock. Turn off the PIN registration lock in Signal on your other phone, then try again.".into()
        )]
    );
}

// Without the other phone, waiting is the way in.
#[test]
fn registration_lock_says_when_it_runs_out() {
    let failure = Failure::RegistrationLocked {
        runs_out_in: Some(6 * 86_400),
    };

    let (_, effects) = step(State::Code, Event::Failed(failure)).unwrap();

    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "This number has a Signal registration lock. Turn off the PIN registration lock in Signal on your other phone and try again, or wait about 6 days for the lock to run out.".into()
        )]
    );
}

#[test]
fn a_number_already_on_this_phone_says_where_to_remove_it() {
    let (_, effects) = step(
        State::Connecting { phone: phone() },
        Event::Failed(Failure::AlreadyOnThisPhone),
    )
    .unwrap();

    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "This number already has a Signal account on this phone. Remove it in Settings > Accounts, then try again.".into()
        )]
    );
}
