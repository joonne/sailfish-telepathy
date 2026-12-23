//! Registration flow of the SignalRegister D-Bus service, as a pure state machine.

use presage::pin::Pin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Idle,
    Connecting {
        phone: String,
    },
    Captcha {
        phone: String,
    },
    Code,
    Confirming,
    /// The number has registration lock: its PIN restores the key to
    /// register with. The lock runs out in `runs_out_in` seconds if known.
    Pin {
        runs_out_in: Option<u64>,
    },
    Unlocking {
        runs_out_in: Option<u64>,
    },
    /// Waiting for Signal's link for the other phone to scan.
    Linking,
    /// The QR code is shown; waiting for the other phone to scan it.
    Scanning,
    Done,
    Failed,
}

impl State {
    /// A registration is in progress and waiting for the user or the backend.
    fn is_waiting(&self) -> bool {
        matches!(
            self,
            State::Connecting { .. }
                | State::Captcha { .. }
                | State::Code
                | State::Confirming
                | State::Pin { .. }
                | State::Unlocking { .. }
                | State::Linking
                | State::Scanning
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Start(String),
    /// Link this phone to the number's Signal on another phone.
    Link(String),
    /// Link again a number whose linked device was unlinked.
    Relink(String),
    /// Signal's link, as QR code rows of 1 (dark) and 0 (light).
    LinkReady(String),
    CaptchaRequired,
    Submit(String),
    CodeSent,
    Registered,
    /// Registered with the PIN, but the new account key could not be backed
    /// up under it, so registration lock goes off.
    RegisteredWithoutLock,
    /// Signal refused the number as locked and gave the PIN backup's login.
    Locked {
        runs_out_in: Option<u64>,
    },
    WrongPin {
        tries_left: u32,
    },
    NoPinBackup,
    Failed(Failure),
    Cancel,
}

/// Why registration failed. The user-visible detail comes only from this, so it
/// never carries the phone number, captcha token or code.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The phone that scanned the link uses Signal with another number.
    OtherNumber,
    /// Linking again needs the number's account here to be a linked device.
    NotLinked,
    /// An error no other failure stands for, named by its cause.
    Unexpected(Cause),
    Other,
}

/// What an unexpected error was: Signal's HTTP status, or the error type's
/// name. Never a message or an answer's body, which can be private.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cause {
    Status(u16),
    Kind(String),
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
            Failure::Unexpected(Cause::Status(status)) => {
                format!("Registration failed (HTTP {status})")
            }
            Failure::Unexpected(Cause::Kind(kind)) => format!("Registration failed ({kind})"),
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
            Failure::OtherNumber => {
                "The phone that scanned the code uses Signal with another number. In Signal on that phone, remove this phone from Linked devices, then try again with its number."
            }
            Failure::NotLinked => {
                "This Signal account is not linked to another phone. Remove it in Settings > Accounts, then add it again."
            }
            Failure::Unexpected(_) | Failure::Other => "Registration failed",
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
    /// Restore the key with the PIN and register with it.
    Unlock {
        pin: Pin,
    },
    /// Ask Signal for a link that makes this phone a secondary device;
    /// `again` in place of the number's linked device store.
    Link {
        phone: String,
        again: bool,
    },
    /// Wait for the other phone to scan the link.
    AwaitLink,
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
    NotAPin,
}

pub fn step(state: State, event: Event) -> Result<(State, Vec<Effect>), Rejected> {
    accept(&state, &event)?;
    Ok(transition(state, event))
}

fn accept(state: &State, event: &Event) -> Result<(), Rejected> {
    match (state, event) {
        (State::Done, Event::Start(_) | Event::Link(_) | Event::Relink(_)) => {
            Err(Rejected::AlreadyRegistered)
        }
        (state, Event::Start(_) | Event::Link(_) | Event::Relink(_)) if state.is_waiting() => {
            Err(Rejected::Busy)
        }
        (State::Captcha { .. } | State::Code, Event::Submit(_)) => Ok(()),
        (State::Pin { .. }, Event::Submit(pin)) if Pin::parse(pin).is_some() => Ok(()),
        (State::Pin { .. }, Event::Submit(_)) => Err(Rejected::NotAPin),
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
        (_, Event::Link(phone)) => link(phone, false),
        (_, Event::Relink(phone)) => link(phone, true),
        (State::Linking, Event::LinkReady(qr)) => (
            State::Scanning,
            vec![
                Effect::StateChanged("qr", qr),
                Effect::Backend(Backend::AwaitLink),
            ],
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
        (State::Confirming | State::Unlocking { .. } | State::Scanning, Event::Registered) => (
            State::Done,
            vec![Effect::StateChanged("done", String::new())],
        ),
        (State::Confirming, Event::Locked { runs_out_in }) => pin(runs_out_in, String::new()),
        (State::Pin { runs_out_in }, Event::Submit(typed)) => (
            State::Unlocking { runs_out_in },
            vec![
                Effect::StateChanged("connecting", String::new()),
                Effect::Backend(Backend::Unlock {
                    pin: Pin::parse(&typed).expect("accepted as a PIN"),
                }),
            ],
        ),
        (State::Unlocking { runs_out_in }, Event::WrongPin { tries_left: 0 }) => failed(format!(
            "Wrong PIN, and no tries are left: Signal has deleted the PIN backup. {}",
            wait_for_the_lock(runs_out_in)
        )),
        (State::Unlocking { runs_out_in }, Event::WrongPin { tries_left }) => pin(
            runs_out_in,
            match tries_left {
                1 => "Wrong PIN. 1 try left.".into(),
                tries => format!("Wrong PIN. {tries} tries left."),
            },
        ),
        (State::Unlocking { runs_out_in }, Event::NoPinBackup) => failed(format!(
            "Signal has no PIN backup for this number. {}",
            wait_for_the_lock(runs_out_in)
        )),
        (State::Unlocking { .. }, Event::RegisteredWithoutLock) => (
            State::Done,
            vec![Effect::StateChanged(
                "done",
                "Registered, but registration lock is off. Set the PIN again on the account page."
                    .into(),
            )],
        ),
        (State::Unlocking { runs_out_in }, Event::Failed(Failure::Unreachable)) => {
            pin(runs_out_in, Failure::Unreachable.detail())
        }
        (state, Event::Failed(failure)) if state.is_waiting() => failed(failure.detail()),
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

fn pin(runs_out_in: Option<u64>, detail: String) -> (State, Vec<Effect>) {
    (
        State::Pin { runs_out_in },
        vec![Effect::StateChanged("pin", detail)],
    )
}

fn failed(detail: String) -> (State, Vec<Effect>) {
    (State::Failed, vec![Effect::StateChanged("failed", detail)])
}

fn wait_for_the_lock(runs_out_in: Option<u64>) -> String {
    match runs_out_in {
        Some(seconds) => format!(
            "Wait about {} for the registration lock to run out, then try again.",
            wait(seconds)
        ),
        None => "Wait for the registration lock to run out, up to a week, then try again.".into(),
    }
}

fn link(phone: String, again: bool) -> (State, Vec<Effect>) {
    (
        State::Linking,
        vec![
            Effect::StateChanged("connecting", String::new()),
            Effect::Backend(Backend::Link { phone, again }),
        ],
    )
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
