use signal_register::registration::{
    Backend, Cause, Effect, Event, Failure, Rejected, State, step,
};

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

fn pin(typed: &str) -> presage::pin::Pin {
    presage::pin::Pin::parse(typed).unwrap()
}

const SIX_DAYS: Option<u64> = Some(6 * 86_400);

#[test]
fn a_locked_number_asks_for_its_pin() {
    let (state, effects) = step(
        State::Confirming,
        Event::Locked {
            runs_out_in: SIX_DAYS,
        },
    )
    .unwrap();

    assert_eq!(
        state,
        State::Pin {
            runs_out_in: SIX_DAYS
        }
    );
    assert_eq!(effects, vec![Effect::StateChanged("pin", String::new())]);
}

#[test]
fn a_submitted_pin_unlocks_the_registration() {
    let (state, effects) = step(
        State::Pin {
            runs_out_in: SIX_DAYS,
        },
        Event::Submit(" 2580 ".into()),
    )
    .unwrap();

    assert_eq!(
        state,
        State::Unlocking {
            runs_out_in: SIX_DAYS
        }
    );
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", String::new()),
            Effect::Backend(Backend::Unlock { pin: pin("2580") }),
        ]
    );
}

#[test]
fn a_submission_that_is_not_a_pin_is_rejected() {
    assert_eq!(
        step(
            State::Pin { runs_out_in: None },
            Event::Submit("258".into())
        ),
        Err(Rejected::NotAPin)
    );
}

#[test]
fn a_wrong_pin_asks_again_with_the_tries_left() {
    for (tries_left, detail) in [
        (3, "Wrong PIN. 3 tries left."),
        (1, "Wrong PIN. 1 try left."),
    ] {
        let (state, effects) = step(
            State::Unlocking {
                runs_out_in: SIX_DAYS,
            },
            Event::WrongPin { tries_left },
        )
        .unwrap();

        assert_eq!(
            state,
            State::Pin {
                runs_out_in: SIX_DAYS
            }
        );
        assert_eq!(effects, vec![Effect::StateChanged("pin", detail.into())]);
    }
}

#[test]
fn a_wrong_pin_with_no_tries_left_says_when_the_lock_runs_out() {
    let (state, effects) = step(
        State::Unlocking {
            runs_out_in: SIX_DAYS,
        },
        Event::WrongPin { tries_left: 0 },
    )
    .unwrap();

    assert_eq!(state, State::Failed);
    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "Wrong PIN, and no tries are left: Signal has deleted the PIN backup. Wait about 6 days for the registration lock to run out, then try again.".into()
        )]
    );
}

#[test]
fn no_pin_backup_says_to_wait_for_the_lock() {
    let (state, effects) =
        step(State::Unlocking { runs_out_in: None }, Event::NoPinBackup).unwrap();

    assert_eq!(state, State::Failed);
    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "Signal has no PIN backup for this number. Wait for the registration lock to run out, up to a week, then try again.".into()
        )]
    );
}

// The verified session is kept, so the PIN can be tried again.
#[test]
fn an_unreachable_signal_asks_for_the_pin_again() {
    let (state, effects) = step(
        State::Unlocking {
            runs_out_in: SIX_DAYS,
        },
        Event::Failed(Failure::Unreachable),
    )
    .unwrap();

    assert_eq!(
        state,
        State::Pin {
            runs_out_in: SIX_DAYS
        }
    );
    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "pin",
            "Could not reach Signal. Check the connection and try again.".into()
        )]
    );
}

#[test]
fn an_unlocked_registration_is_done() {
    let (state, effects) = step(State::Unlocking { runs_out_in: None }, Event::Registered).unwrap();

    assert_eq!(state, State::Done);
    assert_eq!(effects, vec![Effect::StateChanged("done", String::new())]);
}

#[test]
fn an_unlocked_registration_without_the_lock_back_on_says_to_set_the_pin() {
    let (state, effects) = step(
        State::Unlocking { runs_out_in: None },
        Event::RegisteredWithoutLock,
    )
    .unwrap();

    assert_eq!(state, State::Done);
    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "done",
            "Registered, but registration lock is off. Set the PIN again on the account page."
                .into()
        )]
    );
}

#[test]
fn the_pin_step_can_be_cancelled() {
    let (state, effects) = step(State::Pin { runs_out_in: None }, Event::Cancel).unwrap();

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
fn an_unexpected_failure_says_what_it_was() {
    for (cause, detail) in [
        (Cause::Status(422), "Registration failed (HTTP 422)"),
        (
            Cause::Kind("InvalidFrame".into()),
            "Registration failed (InvalidFrame)",
        ),
    ] {
        let (_, effects) =
            step(State::Confirming, Event::Failed(Failure::Unexpected(cause))).unwrap();

        assert_eq!(effects, vec![Effect::StateChanged("failed", detail.into())]);
    }
}

// Linking makes this phone a secondary device of the user's Signal on
// another phone: no captcha or code, the other phone scans a QR code.
#[test]
fn link_asks_signal_for_a_link_to_show_as_a_qr_code() {
    let (state, effects) = step(State::Idle, Event::Link(phone())).unwrap();

    assert_eq!(state, State::Linking);
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", String::new()),
            Effect::Backend(Backend::Link {
                phone: phone(),
                again: false
            }),
        ]
    );
}

fn qr() -> String {
    "1110111\n1000001\n1110111".into()
}

#[test]
fn a_link_from_signal_is_shown_and_waited_on() {
    let (state, effects) = step(State::Linking, Event::LinkReady(qr())).unwrap();

    assert_eq!(state, State::Scanning);
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("qr", qr()),
            Effect::Backend(Backend::AwaitLink),
        ]
    );
}

#[test]
fn a_scanned_link_is_done() {
    let (state, effects) = step(State::Scanning, Event::Registered).unwrap();

    assert_eq!(state, State::Done);
    assert_eq!(effects, vec![Effect::StateChanged("done", String::new())]);
}

#[test]
fn a_link_that_fails_while_shown_fails_the_linking() {
    let (state, effects) = step(State::Scanning, Event::Failed(Failure::Unreachable)).unwrap();

    assert_eq!(state, State::Failed);
    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "Could not reach Signal. Check the connection and try again.".into()
        )]
    );
}

#[test]
fn cancelling_a_shown_link_stops_waiting_for_it() {
    let (state, effects) = step(State::Scanning, Event::Cancel).unwrap();

    assert_eq!(state, State::Failed);
    assert_eq!(effects[0], Effect::Backend(Backend::Abort));
}

#[test]
fn linking_again_once_done_is_refused() {
    assert_eq!(
        step(State::Done, Event::Link(phone())),
        Err(Rejected::AlreadyRegistered)
    );
}

#[test]
fn linking_while_registering_is_refused() {
    assert_eq!(step(State::Code, Event::Link(phone())), Err(Rejected::Busy));
    assert_eq!(
        step(State::Scanning, Event::Start(phone())),
        Err(Rejected::Busy)
    );
}

#[test]
fn nothing_is_submitted_while_linking() {
    assert_eq!(
        step(State::Scanning, Event::Submit("123456".into())),
        Err(Rejected::NotExpected)
    );
}

#[test]
fn a_link_scanned_by_another_number_says_so() {
    let (state, effects) = step(State::Scanning, Event::Failed(Failure::OtherNumber)).unwrap();

    assert_eq!(state, State::Failed);
    assert_eq!(
        effects,
        vec![Effect::StateChanged(
            "failed",
            "The phone that scanned the code uses Signal with another number. In Signal on that phone, remove this phone from Linked devices, then try again with its number.".into()
        )]
    );
}

// Signal on the main phone unlinked this one: linking again replaces the
// number's store, which only a linked device's may be.
#[test]
fn relink_links_again_in_place_of_the_numbers_store() {
    let (state, effects) = step(State::Idle, Event::Relink(phone())).unwrap();

    assert_eq!(state, State::Linking);
    assert_eq!(
        effects,
        vec![
            Effect::StateChanged("connecting", String::new()),
            Effect::Backend(Backend::Link {
                phone: phone(),
                again: true
            }),
        ]
    );
}

#[test]
fn relinking_while_registering_is_refused() {
    assert_eq!(
        step(State::Code, Event::Relink(phone())),
        Err(Rejected::Busy)
    );
}
