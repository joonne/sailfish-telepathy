use std::cell::{Cell, RefCell};
use std::time::Duration;

use signal_register::forget::{Patience, forget_when_removed, signal_numbers};

const NUMBER: &str = "+447700900123";
const OTHER: &str = "+447700900456";

const PATIENCE: Patience = Patience {
    every: Duration::from_secs(2),
    checks: 15,
};

/// Mission Control's Signal accounts at each check, then the last one again.
fn listing(
    answers: Vec<Option<Vec<&'static str>>>,
) -> impl Fn() -> std::future::Ready<Option<Vec<String>>> {
    let answers = RefCell::new(answers);
    move || {
        let mut answers = answers.borrow_mut();
        let answer = if answers.len() > 1 {
            answers.remove(0)
        } else {
            answers[0].clone()
        };
        std::future::ready(answer.map(|numbers| numbers.into_iter().map(String::from).collect()))
    }
}

#[tokio::test(start_paused = true)]
async fn the_data_goes_once_the_account_is_gone() {
    let removed = Cell::new(false);

    forget_when_removed(
        NUMBER,
        listing(vec![Some(vec![NUMBER, OTHER]), Some(vec![OTHER])]),
        || async { removed.set(true) },
        PATIENCE,
    )
    .await;

    assert!(removed.get());
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_removal_keeps_the_data() {
    let removed = Cell::new(false);

    forget_when_removed(
        NUMBER,
        listing(vec![Some(vec![NUMBER, OTHER])]),
        || async { removed.set(true) },
        PATIENCE,
    )
    .await;

    assert!(!removed.get());
}

#[tokio::test(start_paused = true)]
async fn without_mission_control_nothing_is_removed() {
    let removed = Cell::new(false);

    forget_when_removed(
        NUMBER,
        listing(vec![None]),
        || async { removed.set(true) },
        PATIENCE,
    )
    .await;

    assert!(!removed.get());
}

#[tokio::test(start_paused = true)]
async fn the_account_is_looked_for_after_each_wait() {
    let started = tokio::time::Instant::now();

    forget_when_removed(
        NUMBER,
        listing(vec![Some(vec![NUMBER]), Some(vec![NUMBER]), Some(vec![])]),
        || async {},
        PATIENCE,
    )
    .await;

    assert_eq!(started.elapsed(), Duration::from_secs(6));
}

#[test]
fn signal_numbers_are_the_signal_accounts_numbers() {
    let accounts = vec![
        (
            "/org/freedesktop/Telepathy/Account/signal/signal/account0".to_owned(),
            Some(NUMBER.to_owned()),
        ),
        (
            "/org/freedesktop/Telepathy/Account/haze/telegram_tdlib/account1".to_owned(),
            Some(OTHER.to_owned()),
        ),
        (
            "/org/freedesktop/Telepathy/Account/ring/tel/account2".to_owned(),
            None,
        ),
        (
            "/org/freedesktop/Telepathy/Account/signal/signal/account3".to_owned(),
            None,
        ),
    ];

    assert_eq!(signal_numbers(accounts), vec![NUMBER.to_owned()]);
}

#[test]
fn leftovers_are_number_folders_without_an_account() {
    let folders = vec![
        NUMBER.to_owned(),
        OTHER.to_owned(),
        "spike-old-1765000000".to_owned(),
        "+44770090012a".to_owned(),
    ];

    assert_eq!(
        signal_register::forget::leftovers(folders, &[OTHER.to_owned()]),
        vec![NUMBER.to_owned()]
    );
}
