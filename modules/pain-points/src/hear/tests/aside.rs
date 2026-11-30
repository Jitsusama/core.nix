//! A pain sent before the misses ledger began, set aside by its keeper.

use super::*;
use crate::hear::aside::{FILE, set};
use crate::hear::missed::{FROM_MS, PAIN};
use terminal_kit::{Exit, Failure};

/// A place holding the pains `said` in one session on 16 November, each
/// sent, with no misses ledger yet in its folder, as one begun on 24
/// November, the cutoff `aside` reads too, holds none of their lines; and
/// ears three days on.
fn sent_before_the_ledger(name: &str, said: &[String]) -> (Place, Ears) {
    let place = Place::new(name);
    place.routes();
    place.log("src", "s-live", Path::new("/home/j/src"), said);
    let mut ears = place.ears();
    ears.misses_from = FROM_MS;
    let hour = hear(&ears, CELLS, &mut |_, _| true).expect("a run");
    assert_eq!(hour.open, said.len(), "heard and sent: {hour:?}");
    assert!(
        !place.root.join("misses.jsonl").exists(),
        "a pain sent before the ledger began was written to it"
    );
    ears.at = AT + 3 * DAY_MS;
    (place, ears)
}

fn asked() -> Vec<String> {
    vec![user("a", "2026-11-16T19:50:00.000Z", "where are we at?")]
}

fn flags<'a>(place: &Place, pain: &str, why: &str) -> BTreeMap<&'a str, String> {
    BTreeMap::from([
        ("--pain", pain.to_owned()),
        ("--why", why.to_owned()),
        ("--state", place.root.join("state").display().to_string()),
        ("--at", (AT + 3 * DAY_MS).to_string()),
    ])
}

/// Rewrites each pain heard as `change` says.
fn rewrite(place: &Place, change: impl Fn(&mut Value)) {
    let at = place.root.join("state/heard.jsonl");
    let text = fs::read_to_string(&at).expect("what it heard");
    let lines: String = text
        .lines()
        .map(|line| {
            let mut line: Value = serde_json::from_str(line).expect("a heard line");
            change(&mut line);
            line.to_string() + "\n"
        })
        .collect();
    fs::write(&at, lines).expect("what it heard, rewritten");
}

/// Makes the pain `key` one the misses ledger holds a line of, sent the
/// moment that ledger began, so the word that closes it is the ledger's.
fn ledgered(place: &Place, key: &str) {
    rewrite(place, |line| {
        if line["key"] == key {
            line["routed_at"] = json!(FROM_MS);
        }
    });
}

/// On 30 November the hour counted 16 pains lost that nothing could close,
/// status asks from 16 November its keeper said were no pains to land.
/// No misses ledger is there at all, which holds no word yet rather than
/// stopping every aside (#7704's round, D).
#[test]
fn a_pain_no_misses_line_holds_is_set_aside_by_its_entry_and_closes() {
    let (place, later) = sent_before_the_ledger("aside", &asked());
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a second run");
    assert_eq!((hour.open, hour.lost), (0, 1), "it stands lost: {hour:?}");
    let entry = place.heard()[0].entry.clone();
    let why = "a status ask, answered then";
    let said = set(&flags(&place, &format!("#{entry}"), why)).expect("set aside");
    assert!(said.contains("set aside"), "it didn't say so: {said}");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a third run");
    let kept = place.heard();
    assert_eq!(
        (hour.open, hour.lost, hour.closed),
        (0, 0, 1),
        "its keeper's word didn't close it: {hour:?}"
    );
    assert_eq!(
        (
            kept[0].none.as_deref(),
            kept[0].closed_at,
            kept[0].closed_by.as_deref()
        ),
        (Some(why), Some(later.at), None),
        "why, when it was read, or no landing, wasn't kept with it"
    );
    // Said again in other words, the newest why is the one kept.
    let reworded = "a nudge, answered then";
    set(&flags(&place, &entry, reworded)).expect("set aside again");
    hear(&later, CELLS, &mut |_, _| true).expect("a fourth run");
    assert_eq!(
        place.heard()[0].none.as_deref(),
        Some(reworded),
        "the reworded why wasn't kept"
    );
    // Its line torn reopens nothing, and is said (#7704's round, D).
    let file = place.root.join("state").join(FILE);
    let text = fs::read_to_string(&file).expect("the asides");
    fs::write(&file, &text[..text.len() / 2]).expect("its line torn");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a fifth run");
    assert_eq!(
        (hour.lost, place.heard()[0].none.as_deref()),
        (0, Some(reworded)),
        "a torn line reopened its pain: {hour:?}"
    );
    assert!(
        hour.troubles
            .iter()
            .any(|t| t.contains("1 lines that won't read")),
        "the torn line wasn't said: {:?}",
        hour.troubles
    );
}

/// Asides that can't be read reopen nothing they closed, still let the
/// misses ledger's word close a pain, and say so (#7704's round, C).
#[test]
fn asides_unread_reopen_nothing_and_leave_the_ledgers_word_closing() {
    let said = [
        user("a", "2026-11-16T19:50:00.000Z", "where are we at?"),
        user("b", "2026-11-16T19:52:00.000Z", "no, that's broken again"),
    ];
    let (place, later) = sent_before_the_ledger("aside-unread", &said);
    let kept = place.heard();
    let (asked, broken) = (&kept[0], &kept[1]);
    ledgered(&place, &broken.key);
    set(&flags(&place, &asked.entry, "a status ask")).expect("set aside");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a second run");
    assert_eq!(hour.closed, 1, "the aside closed it: {hour:?}");
    let file = place.root.join("state").join(FILE);
    fs::remove_file(&file).expect("the file taken away");
    fs::create_dir(&file).expect("a folder in its place");
    let line = json!({"at": "x", PAIN: broken.key, "none": "he was teasing", "none_at_ms": AT});
    fs::write(place.root.join("misses.jsonl"), line.to_string() + "\n").expect("its line");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a third run");
    let kept = place.heard();
    assert_eq!(
        (
            kept[0].none.as_deref(),
            kept[1].none.as_deref(),
            hour.closed
        ),
        (Some("a status ask"), Some("he was teasing"), 2),
        "an unread file reopened its pain, or stopped the ledger's word: {hour:?}"
    );
    assert!(
        hour.troubles
            .iter()
            .any(|t| t.contains(FILE) && t.contains("couldn't be read")),
        "the unread file wasn't said: {:?}",
        hour.troubles
    );
    // The ledger's word, still read, takes its none back: the pain it
    // closed reopens, though the asides can't be read (#7704's round, A).
    let taken_back = json!({"at": "x", PAIN: broken.key});
    fs::write(
        place.root.join("misses.jsonl"),
        taken_back.to_string() + "\n",
    )
    .expect("back");
    hear(&later, CELLS, &mut |_, _| true).expect("a fourth run");
    let kept = place.heard();
    assert_eq!(
        (kept[0].none.as_deref(), kept[1].none.as_deref()),
        (Some("a status ask"), None),
        "the ledger's none taken back didn't reopen its pain, or the aside's did"
    );
}

/// A ledger gone or unread reopens none it closed, and asides still close
/// beside it (#7704's round, B and C).
#[test]
fn a_ledger_gone_or_unread_reopens_nothing_and_asides_still_close() {
    let said = [
        user("a", "2026-11-16T19:50:00.000Z", "where are we at?"),
        user("b", "2026-11-16T19:52:00.000Z", "no, that's broken again"),
    ];
    let (place, later) = sent_before_the_ledger("aside-ledger", &said);
    let kept = place.heard();
    let (asked, broken) = (&kept[0], &kept[1]);
    ledgered(&place, &broken.key);
    let misses = place.root.join("misses.jsonl");
    let line = json!({"at": "x", PAIN: broken.key, "none": "he was teasing", "none_at_ms": AT});
    fs::write(&misses, line.to_string() + "\n").expect("its line");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a second run");
    assert_eq!(hour.closed, 1, "the ledger closed it: {hour:?}");
    fs::remove_file(&misses).expect("the ledger gone");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a third run");
    assert_eq!(
        (place.heard()[1].none.as_deref(), hour.closed),
        (Some("he was teasing"), 1),
        "a ledger gone reopened what it closed: {hour:?}"
    );
    // The run wrote its line again, as one owed a line has it written.
    fs::remove_file(&misses).expect("the ledger written again");
    fs::create_dir(&misses).expect("a folder in its place");
    set(&flags(&place, &asked.entry, "a status ask")).expect("set aside");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a fourth run");
    let kept = place.heard();
    assert_eq!(
        (
            kept[0].none.as_deref(),
            kept[1].none.as_deref(),
            hour.closed
        ),
        (Some("a status ask"), Some("he was teasing"), 2),
        "an unread ledger stopped the aside, or reopened its own: {hour:?}"
    );
}

#[test]
fn a_pain_is_set_aside_only_once_named_alone_with_why_on_one_line_and_never_ledgered() {
    let (place, _) = sent_before_the_ledger("aside-refused", &asked());
    let entry = place.heard()[0].entry.clone();
    let refused = |given: BTreeMap<&str, String>| set(&given).expect_err("refused");
    let usage = |failed: &Failure, what: &str| {
        assert!(
            matches!(failed.exit, Exit::Usage),
            "{what}: {}",
            failed.what
        );
    };
    usage(&refused(flags(&place, &entry, "  ")), "no why");
    usage(
        &refused(flags(&place, &entry, "a nudge\nand more")),
        "two lines",
    );
    let failed = refused(flags(&place, "ffffffff", "a nudge"));
    assert!(
        matches!(failed.exit, Exit::NotFound) && failed.what.starts_with("0 pains"),
        "no such pain: {}",
        failed.what
    );
    // Sent since the ledger began, or not yet sent, its misses line holds
    // it or will (#7704's round, A).
    for (owed, what) in [
        (json!({"routed_at": FROM_MS}), "sent since"),
        (json!({"to": null}), "unsent"),
    ] {
        rewrite(&place, |line| {
            for (field, value) in owed.as_object().expect("fields") {
                line[field] = value.clone();
            }
        });
        let failed = refused(flags(&place, &entry, "a nudge"));
        usage(&failed, what);
        assert!(
            failed
                .then
                .as_deref()
                .is_some_and(|then| then.contains("test --miss AT --none")),
            "{what} wasn't sent to its misses line: {:?}",
            failed.then
        );
        rewrite(&place, |line| {
            line["routed_at"] = json!(AT);
            line["to"] = json!("ORCH01");
        });
    }
    assert!(
        !place.root.join("state").join(FILE).exists(),
        "a refusal set something aside"
    );
    // Entries are only a session's own, so one two sessions share is
    // refused, and its key names it alone.
    let text = fs::read_to_string(place.root.join("state/heard.jsonl")).expect("heard");
    let mut twin: Value = serde_json::from_str(text.trim()).expect("one line");
    twin["key"] = json!("s-other/a");
    twin["session"] = json!("s-other");
    fs::write(
        place.root.join("state/heard.jsonl"),
        format!("{text}{twin}\n"),
    )
    .expect("a twin");
    let failed = refused(flags(&place, &entry, "a nudge"));
    assert!(
        matches!(failed.exit, Exit::NotFound) && failed.what.starts_with("2 pains"),
        "a shared entry: {}",
        failed.what
    );
    let said = set(&flags(&place, "s-other/a", "a nudge")).expect("named by its key");
    assert!(said.contains("s-other/a"), "the key named another: {said}");
    fs::remove_file(place.root.join("state/heard.jsonl")).expect("nothing heard");
    let failed = refused(flags(&place, &entry, "a nudge"));
    assert!(
        matches!(failed.exit, Exit::NotFound) && failed.what.contains("couldn't be read"),
        "nothing heard: {}",
        failed.what
    );
}
