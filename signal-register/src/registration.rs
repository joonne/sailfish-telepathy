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
    RateLimited,
    RegistrationLocked,
    CodeRefused,
    Unreachable,
    Other,
}

impl Failure {
    fn detail(self) -> &'static str {
        match self {
            Failure::CodeRejected => "Signal did not accept the code",
            Failure::RateLimited => "Too many attempts. Try again later.",
            Failure::RegistrationLocked => {
                "This number has a Signal registration lock. Turn off the PIN registration lock in Signal on your other phone, then try again."
            }
            Failure::CodeRefused => "Signal refused to send a registration code",
            Failure::Unreachable => "Could not reach Signal. Check the connection and try again.",
            Failure::Other => "Registration failed",
        }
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
    StateChanged(&'static str, &'static str),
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
        (_, Event::Start(phone)) => register(phone, None),
        (State::Connecting { phone }, Event::CaptchaRequired) => (
            State::Captcha { phone },
            vec![Effect::StateChanged("captcha", "")],
        ),
        (State::Captcha { phone }, Event::Submit(captcha)) => register(phone, Some(captcha)),
        (State::Connecting { .. }, Event::CodeSent) => {
            (State::Code, vec![Effect::StateChanged("code", "")])
        }
        (State::Code, Event::Submit(code)) => (
            State::Confirming,
            vec![
                Effect::StateChanged("connecting", ""),
                Effect::Backend(Backend::Confirm { code }),
            ],
        ),
        (State::Confirming, Event::Registered) => {
            (State::Done, vec![Effect::StateChanged("done", "")])
        }
        (state, Event::Failed(failure)) if state.is_waiting() => (
            State::Failed,
            vec![Effect::StateChanged("failed", failure.detail())],
        ),
        (state, Event::Cancel) if state.is_waiting() => (
            State::Failed,
            vec![
                Effect::Backend(Backend::Abort),
                Effect::StateChanged("failed", "Registration cancelled"),
            ],
        ),
        (state, _) => (state, vec![]),
    }
}

fn register(phone: String, captcha: Option<String>) -> (State, Vec<Effect>) {
    (
        State::Connecting {
            phone: phone.clone(),
        },
        vec![
            Effect::StateChanged("connecting", ""),
            Effect::Backend(Backend::Register { phone, captcha }),
        ],
    )
}
