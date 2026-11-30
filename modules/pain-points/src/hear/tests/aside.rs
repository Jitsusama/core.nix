//! A pain sent before the misses ledger began, set aside by its keeper.

use super::*;
use crate::hear::aside::{FILE, set};
use terminal_kit::Exit;

/// A place holding one pain heard at 19:50 on 16 November and sent, with
/// a misses ledger that began after it, so none of its lines holds it.
fn sent_before_the_ledger(name: &str) -> (Place, Ears) {
    let place = Place::new(name);
    place.routes();
    fs::write(place.root.join("misses.jsonl"), "").expect("a ledger begun");
    let said = [user("a", "2026-11-16T19:50:00.000Z", "where are we at?")];
    place.log("src", "s-live", Path::new("/home/j/src"), &said);
    let mut ears = place.ears();
    ears.misses_from = i64::MAX;
    let hour = hear(&ears, CELLS, &mut |_, _| true).expect("a run");
    assert_eq!(hour.open, 1, "heard and sent: {hour:?}");
    let misses = fs::read_to_string(place.root.join("misses.jsonl")).expect("the ledger");
    assert_eq!(
        misses, "",
        "a pain sent before the ledger began was written to it"
    );
    ears.at = AT + 3 * DAY_MS;
    (place, ears)
}

fn flags<'a>(place: &Place, pain: &str, why: &str) -> BTreeMap<&'a str, String> {
    BTreeMap::from([
        ("--pain", pain.to_owned()),
        ("--why", why.to_owned()),
        ("--state", place.root.join("state").display().to_string()),
        ("--ledgers", place.root.display().to_string()),
        ("--at", (AT + 3 * DAY_MS).to_string()),
    ])
}

/// On 30 November the hour counted 16 pains lost that nothing could close,
/// status asks from 16 November its keeper said were no pains to land.
#[test]
fn a_pain_no_misses_line_holds_is_set_aside_by_its_entry_and_closes() {
    let (place, later) = sent_before_the_ledger("aside");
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
    // Its file unread, nobody's word is read: the pain stays as it stood.
    let file = place.root.join("state").join(FILE);
    fs::remove_file(&file).expect("the file taken away");
    fs::create_dir(&file).expect("a folder in its place");
    let hour = hear(&later, CELLS, &mut |_, _| true).expect("a fifth run");
    assert_eq!(
        (hour.lost, place.heard()[0].none.as_deref()),
        (0, Some(reworded)),
        "an unread file reopened what it had closed: {hour:?}"
    );
}

#[test]
fn a_pain_is_set_aside_only_once_named_alone_with_why_and_no_misses_line() {
    let (place, _) = sent_before_the_ledger("aside-refused");
    let entry = place.heard()[0].entry.clone();
    let refused = |given: BTreeMap<&str, String>| set(&given).expect_err("refused");
    let failed = refused(flags(&place, &entry, "  "));
    assert!(
        matches!(failed.exit, Exit::Usage),
        "no why: {}",
        failed.what
    );
    let failed = refused(flags(&place, "ffffffff", "a nudge"));
    assert!(
        matches!(failed.exit, Exit::NotFound),
        "no such pain: {}",
        failed.what
    );
    let key = place.heard()[0].key.clone();
    let line = json!({"at": "2026-11-16T14:50:00-05:00", "pain": key, "owner": "ABC123"});
    fs::write(place.root.join("misses.jsonl"), line.to_string() + "\n").expect("its line");
    let failed = refused(flags(&place, &entry, "a nudge"));
    assert!(
        matches!(failed.exit, Exit::Usage)
            && failed
                .then
                .as_deref()
                .is_some_and(|then| then.contains("test --miss 2026-11-16T14:50:00-05:00 --none")),
        "a pain its misses line holds wasn't sent there: {} {:?}",
        failed.what,
        failed.then
    );
    let file = place.root.join("state").join(FILE);
    assert!(!file.exists(), "a refusal set something aside");
    fs::remove_file(place.root.join("state/heard.jsonl")).expect("nothing heard");
    let failed = refused(flags(&place, &entry, "a nudge"));
    assert!(
        matches!(failed.exit, Exit::NotFound),
        "nothing heard: {}",
        failed.what
    );
}
