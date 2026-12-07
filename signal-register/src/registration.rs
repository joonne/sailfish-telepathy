//! Registration flow of the SignalRegister D-Bus service, as a pure state machine.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Idle,
    Connecting { phone: String },
    Captcha { phone: String },
    Code,
    Confirming,
    Done,
    Failed,
}

impl State {
    /// A registration is in progress and waiting for the user or the backend.
    fn is_waiting(&self) -> bool {
        matches!(
            self,
            State::Connecting { .. } | State::Captcha { .. } | State::Code | State::Confirming
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Start(String),
    CaptchaRequired,
    Submit(String),
    CodeSent,
    Registered,
    Failed(Failure),
    Cancel,
}

/// Why registration failed. The user-visible detail comes only from this, so it
/// never carries the phone number, captcha token or code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    CodeRejected,
    /// Signal's wait before the next attempt, in seconds, when it gave one.
    RateLimited {
        retry_after: Option<u64>,
    },
    /// When the lock runs out, in seconds, when Signal said.
    RegistrationLocked {
        runs_out_in: Option<u64>,
    },
    CodeRefused,
    Unreachable,
    /// The number's store here is registered: its account was not removed.
    AlreadyOnThisPhone,
    Other,
}

impl Failure {
    fn detail(self) -> String {
        match self {
            Failure::RateLimited {
                retry_after: Some(seconds),
            } => format!("Too many attempts. Try again in about {}.", wait(seconds)),
            Failure::RegistrationLocked {
                runs_out_in: Some(seconds),
            } => format!(
                "This number has a Signal registration lock. Turn off the PIN registration lock in Signal on your other phone and try again, or wait about {} for the lock to run out.",
                wait(seconds)
            ),
            failure => failure.fixed_detail().into(),
        }
    }

    fn fixed_detail(self) -> &'static str {
        match self {
            Failure::CodeRejected => "Signal did not accept the code",
            Failure::RateLimited { .. } => "Too many attempts. Try again later.",
            Failure::RegistrationLocked { .. } => {
                "This number has a Signal registration lock. Turn off the PIN registration lock in Signal on your other phone, then try again."
            }
            Failure::CodeRefused => "Signal refused to send a registration code",
            Failure::Unreachable => "Could not reach Signal. Check the connection and try again.",
            Failure::AlreadyOnThisPhone => {
                "This number already has a Signal account on this phone. Remove it in Settings > Accounts, then try again."
            }
            Failure::Other => "Registration failed",
        }
    }
}

/// A wait in whole minutes, hours once minutes get hard to read, and days
/// beyond two of them.
fn wait(seconds: u64) -> String {
    match seconds.div_ceil(60) {
        0 | 1 => "a minute".into(),
        minutes if minutes <= 90 => format!("{minutes} minutes"),
        minutes if seconds <= 48 * 3600 => format!("{} hours", minutes.div_ceil(60)),
        _ => format!("{} days", seconds.div_ceil(86_400)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    Register {
        phone: String,
        captcha: Option<String>,
    },
    Confirm {
        code: String,
    },
    Abort,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    StateChanged(&'static str, String),
    Backend(Backend),
}

/// A call the caller made in a state that does not accept it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejected {
    Busy,
    NotExpected,
    /// Registering again would replace this device's Signal identity.
    AlreadyRegistered,
}

pub fn step(state: State, event: Event) -> Result<(State, Vec<Effect>), Rejected> {
    accept(&state, &event)?;
    Ok(transition(state, event))
}

fn accept(state: &State, event: &Event) -> Result<(), Rejected> {
    match (state, event) {
        (State::Done, Event::Start(_)) => Err(Rejected::AlreadyRegistered),
        (state, Event::Start(_)) if state.is_waiting() => Err(Rejected::Busy),
        (State::Captcha { .. } | State::Code, Event::Submit(_)) => Ok(()),
        (_, Event::Submit(_)) => Err(Rejected::NotExpected),
        _ => Ok(()),
    }
}

fn transition(state: State, event: Event) -> (State, Vec<Effect>) {
    match (state, event) {
        // Each register opens a Signal session, and Signal refuses a second one
        // this soon: the captcha comes first so the phone registers once.
        (_, Event::Start(phone)) => (
            State::Captcha { phone },
            vec![Effect::StateChanged("captcha", String::new())],
        ),
        (State::Connecting { phone }, Event::CaptchaRequired) => (
            State::Captcha { phone },
            vec![Effect::StateChanged("captcha", String::new())],
        ),
        (State::Captcha { phone }, Event::Submit(captcha)) => register(phone, captcha),
        (State::Connecting { .. }, Event::CodeSent) => (
            State::Code,
            vec![Effect::StateChanged("code", String::new())],
        ),
        (State::Code, Event::Submit(code)) => (
            State::Confirming,
            vec![
                Effect::StateChanged("connecting", String::new()),
                Effect::Backend(Backend::Confirm { code }),
            ],
        ),
        (State::Confirming, Event::Registered) => (
            State::Done,
            vec![Effect::StateChanged("done", String::new())],
        ),
        (state, Event::Failed(failure)) if state.is_waiting() => (
            State::Failed,
            vec![Effect::StateChanged("failed", failure.detail())],
        ),
        (state, Event::Cancel) if state.is_waiting() => (
            State::Failed,
            vec![
                Effect::Backend(Backend::Abort),
                Effect::StateChanged("failed", "Registration cancelled".into()),
            ],
        ),
        (state, _) => (state, vec![]),
    }
}

fn register(phone: String, captcha: String) -> (State, Vec<Effect>) {
    (
        State::Connecting {
            phone: phone.clone(),
        },
        vec![
            Effect::StateChanged("connecting", String::new()),
            Effect::Backend(Backend::Register {
                phone,
                captcha: Some(captcha),
            }),
        ],
    )
}
