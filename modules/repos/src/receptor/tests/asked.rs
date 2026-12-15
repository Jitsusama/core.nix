//! How each change named came to ask a review the receptor counts, said
//! to mycelium as `--asked owner/name#N=WAY` only where the machine
//! turns it on: `directly` where it asks the login, else `through:` the
//! declared team it asks, as GitHub spells that team.

use super::*;

/// The teams the work realm's machine declares.
const TEAMS: &str = "kestrel-co/infra,osprey/tools";

/// What mycelium is told of `seen` by the work realm's receptor
/// declaring [`TEAMS`], saying how each review was asked where `says`.
fn said(says: bool, seen: &Seen) -> Vec<String> {
    receptor("/nix/store/x-mycelium/bin/mycelium")
        .with_teams(Some(TEAMS.into()))
        .saying_asked(says)
        .arguments(seen, NOW, 4242)
        .into_iter()
        .map(|word| word.into_string().expect("words of unicode"))
        .collect()
}

/// The ways `words` says, in order.
fn ways(words: &[String]) -> Vec<&str> {
    words
        .windows(2)
        .filter(|pair| pair[0] == "--asked")
        .map(|pair| pair[1].as_str())
        .collect()
}

/// `change`, asking the review of the login as `of` and of `through`.
fn asking(of: &[&str], through: &[&str], number: u64) -> Change {
    let mut change = numbered("kestrel-co/tool", number, change("asked", NOW - 60, of));
    change.review_asked_through = through.iter().copied().map(str::to_owned).collect();
    change
}

#[test]
fn each_change_named_is_said_asked_directly_or_through_the_declared_team_it_asks() {
    let seen = seen(
        &[(
            "github:kestrel-co/tool",
            vec![
                asking(&["jsama"], &[], 3),
                asking(&[], &["kestrel-co/payments", "Osprey/Tools"], 2),
                asking(&["JSAMA"], &["kestrel-co/infra"], 1),
            ],
        )],
        &[],
    );
    let words = said(true, &seen);
    assert_eq!(
        ways(&words),
        [
            "kestrel-co/tool#3=directly",
            "kestrel-co/tool#2=through:Osprey/Tools",
            "kestrel-co/tool#1=directly",
        ],
        "a change wasn't said asked of the login directly, or through the declared team it \
         asks as GitHub spells that team, or an ask of the login didn't come before a team's: \
         {words:?}"
    );
    let first = words.iter().position(|word| word == "--asked");
    let last_item = words.iter().rposition(|word| word == "--item");
    assert!(
        first > last_item,
        "the ways weren't said after every item they name: {words:?}"
    );
}

#[test]
fn no_way_is_said_unless_the_machine_turns_it_on() {
    let seen = seen(
        &[("github:kestrel-co/tool", vec![asking(&["jsama"], &[], 3)])],
        &[],
    );
    let words = said(false, &seen);
    assert!(
        ways(&words).is_empty() && !words.iter().any(|word| word == "--asked"),
        "a way was said though the machine never turned it on: {words:?}"
    );
    let default: Vec<String> = receptor("/nix/store/x-mycelium/bin/mycelium")
        .arguments(&seen, NOW, 4242)
        .into_iter()
        .map(|word| word.into_string().expect("words of unicode"))
        .collect();
    assert!(
        !default.iter().any(|word| word == "--asked"),
        "a receptor said a way by default: {default:?}"
    );
}

#[test]
fn a_way_is_said_only_of_a_change_named_and_once_of_one_two_clones_read() {
    let older = asking(&[], &["kestrel-co/infra"], 7);
    let mut newer = asking(&["jsama"], &[], 7);
    newer.updated_at = NOW - 30;
    let unnamed = Change {
        github: None,
        ..asking(&["jsama"], &[], 8)
    };
    let seen = seen(
        &[
            ("github:kestrel-co/tool", vec![older, unnamed]),
            ("github:kestrel-co/tool-again", vec![newer]),
        ],
        &[],
    );
    let words = said(true, &seen);
    assert_eq!(
        ways(&words),
        ["kestrel-co/tool#7=directly"],
        "a way was said of a change no item names, or twice of one, or not by its newest \
         copy: {words:?}"
    );
}

#[test]
fn no_way_is_said_while_no_change_is_named() {
    let seen = seen(
        &[("github:kestrel-co/tool", vec![asking(&["jsama"], &[], 3)])],
        &["github:kestrel-co/other: the read timed out"],
    );
    let words = said(true, &seen);
    assert!(
        ways(&words).is_empty(),
        "a way was said of a change while a repository went unread and none was named: \
         {words:?}"
    );
}
