//! The cases of a daemon asking how long it is until any watch is told
//! of the records that cost it to make, so that it makes them only
//! then.

use super::*;

// The shut launcher watches the agents' rows at ten seconds and their
// summary at none, and the daemon made both each second for it.
#[test]
fn a_daemon_is_told_how_long_until_a_watch_is_told_of_what_costs_to_make() {
    let (shared, mut client, _folder) = served("told-in", Box::new(|_| None));
    shared.change(vec![row("agents", "O", "kelp")], json!({}));
    let rows = || shared.told_in(|kind, _| kind != "summary", None);
    let in_talks = || shared.told_in(|_, place| place.is_none_or(|place| place == "talks"), None);
    let none = rows();
    client.ask(&json!({"id": "light", "ask": "watch", "kind": "summary", "place": "agents"}));
    let light = (rows(), in_talks());
    client.ask(&json!({"id": "slow", "ask": "watch", "kind": "row", "every": 60_000}));
    let both = json!({"id": "both", "ask": "watch", "kind": ["row", "summary"],
        "place": ["agents", "talks"], "every": 10_000});
    client.ask(&both);
    let paced = (rows(), in_talks());
    client.ask(&json!({"id": "keyed", "ask": "watch", "keys": ["row:agents:O"]}));
    let keyed = (rows(), in_talks());
    client.ask(&json!({"id": "keyed", "ask": "unwatch"}));
    client.ask(&json!({"id": "both", "ask": "unwatch"}));
    let left = (rows(), in_talks());
    let (ten, minute) = (Duration::from_secs(10), Duration::from_secs(60));
    assert_eq!(
        (none, light, paced, keyed, left),
        (
            None,
            (None, None),
            (Some(ten), Some(ten)),
            (Some(Duration::ZERO), Some(ten)),
            (Some(minute), Some(minute))
        ),
        "no watch; one of the summary in another place names neither; the shorter of \
         two paces, by kind and by place, each holding nothing back; a row's key \
         watched with no pace is told at once, and is in no place asked of; and the \
         pace left once those two end, its watch naming every place"
    );
}

// Made a pace after the last making, the rows were ten seconds old as
// the shut launcher was told them, and it held them ten more.
#[test]
fn a_paced_watch_holds_from_when_its_records_are_owed_a_making() {
    let (shared, mut client, _folder) = served("told-in-owed", Box::new(|_| None));
    shared.change(vec![row("agents", "O", "kelp")], json!({}));
    client.ask(&json!({"id": "rows", "ask": "watch", "kind": "row", "every": 10_000}));
    let rows = |owed| shared.told_in(|kind, _| kind == "row", owed);
    let ago = |ms| Instant::now().checked_sub(Duration::from_millis(ms));
    let ten = Duration::from_secs(10);
    let unheld = rows(None);
    // Owed since five seconds ago, then no longer: a making that moved
    // nothing leaves no hold behind it.
    let half = rows(ago(5_000));
    let ended = rows(None);
    // Owed since nine and a half seconds ago, as a daemon that makes
    // them just ahead of the telling would find it, and asked again.
    let since = ago(9_500);
    let held = (rows(since), rows(since));
    let asked = Instant::now();
    shared.change(vec![row("agents", "O", "wrack")], json!({}));
    let told = client.heard();
    let took = asked.elapsed();
    let after = rows(None);
    assert_eq!(
        (unheld, ended, told["changed"].clone(), after),
        (
            Some(ten),
            Some(ten),
            json!([row("agents", "O", "wrack")]),
            Some(ten)
        ),
        "its whole pace while it holds nothing, and again once nothing is owed; the \
         row made ahead of the telling told as it then reads; and its whole pace \
         again once told"
    );
    let within =
        |left: Option<Duration>, ms| left.is_some_and(|left| left <= Duration::from_millis(ms));
    assert!(
        within(half, 5_000) && within(held.0, 500) && within(held.1, 500),
        "five seconds were left of the hold at most, then half a second, and still \
         when asked again: {half:?}, {held:?}"
    );
    assert!(
        took < Duration::from_secs(5),
        "the row was told as the hold begun ended, not a pace after it was made: {took:?}"
    );
}

// A making that takes longer than it was begun ahead lands after the
// hold, which ended holding nothing: the rows were told a pace later.
#[test]
fn what_lands_after_the_hold_it_was_owed_is_told_as_it_lands() {
    let (shared, mut client, _folder) = served("told-in-late", Box::new(|_| None));
    shared.change(vec![row("agents", "O", "kelp")], json!({}));
    client.ask(&json!({"id": "rows", "ask": "watch", "kind": "row", "every": 10_000}));
    let rows = |owed| shared.told_in(|kind, _| kind == "row", owed);
    // Owed since eleven seconds ago: the hold has passed.
    let since = Instant::now().checked_sub(Duration::from_secs(11));
    let passed = (rows(since), rows(since));
    let asked = Instant::now();
    shared.change(vec![row("agents", "O", "wrack")], json!({}));
    let told = client.heard();
    let took = asked.elapsed();
    // What moves next is held a whole pace, as any move is.
    let after = rows(None);
    shared.change(vec![row("agents", "O", "dulse")], json!({}));
    let next = rows(None);
    assert_eq!(
        (passed, told["changed"].clone(), after),
        (
            (Some(Duration::ZERO), Some(Duration::ZERO)),
            json!([row("agents", "O", "wrack")]),
            Some(Duration::from_secs(10))
        ),
        "no time is left of a hold that passed, however often asked; the row is \
         told as it lands; and nothing is held after"
    );
    assert!(
        took < Duration::from_secs(5) && next.is_some_and(|next| next > Duration::from_secs(9)),
        "told at once, not a pace after it landed, and the next move held a pace: \
         {took:?}, {next:?}"
    );
}
