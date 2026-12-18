//! The cases of how long `mycelium share` is told to wait: a time
//! typed, or none. A module of the command's cases, whose imports
//! they share.

use super::*;

/// How long a share to tern that waits, with `words` typed after it,
/// was told to wait, as its line holds it.
fn told(words: &[&str]) -> String {
    let share = [
        "m",
        "share",
        "QEST-20261218-TOLD01",
        "--to",
        "tern",
        "--wait",
    ];
    let typed = share.iter().chain(words).copied();
    let line = Command::try_parse_from(typed).expect("a share's words");
    match line.action {
        Some(Action::Share(sharing)) => format!("{:?}", sharing.within),
        _ => panic!("the words typed are a share's"),
    }
}

// A share typed with no time was read as told 120 seconds, so its
// wait could not tell the two apart: one told none goes on while
// files land, and one told 120 keeps them whole.
#[test]
fn a_share_typed_with_no_time_to_wait_is_told_none_and_not_two_minutes() {
    assert_eq!(told(&[]), "None", "typed with no time, it is told none");
    assert_eq!(
        told(&["--within", "120"]),
        "Some(120)",
        "and 120 typed is a time told, as any typed is"
    );
}
