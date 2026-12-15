//! How a refresh dates the repositories it couldn't read, from the
//! refresh kept before it, so a receptor can tell one slow answer from a
//! repository that stays unread.

use super::*;

const NOW: u64 = 1_800_000_000;

/// GitHub giving up on a repository's query, as a refresh says it.
const GAVE_UP: &str = "not readable here: GitHub gave up on the query (504 Gateway Timeout)";

/// A refresh at `at` that read `read` and couldn't read `unread`, each
/// said with `why`.
fn refreshed(at: u64, read: &[&str], unread: &[(&str, &str)]) -> Seen {
    let mut seen = Seen::new(at);
    for key in read {
        seen.changes.insert((*key).to_owned(), Vec::new());
    }
    for (key, why) in unread {
        seen.unread.push(format!("{key}: {why}"));
    }
    seen
}

#[test]
fn a_repository_first_unread_is_dated_by_the_refresh_that_couldnt_read_it() {
    let before = refreshed(NOW - 300, &["github:kestrel-co/infra"], &[]);
    for kept in [None, Some(&before)] {
        let mut seen = refreshed(NOW, &[], &[("github:kestrel-co/infra", GAVE_UP)]);
        seen.date_unread(kept);
        assert_eq!(
            seen.unread_since,
            BTreeMap::from([("github:kestrel-co/infra".to_owned(), NOW)]),
            "a repository unread for the first time, with a refresh kept before \
             it: {}",
            kept.is_some()
        );
    }
}

#[test]
fn a_repository_unread_again_keeps_when_it_first_went_unread() {
    let mut first = refreshed(NOW - 600, &[], &[("github:kestrel-co/infra", GAVE_UP)]);
    first.date_unread(None);
    let mut second = refreshed(NOW - 300, &[], &[("github:kestrel-co/infra", GAVE_UP)]);
    second.date_unread(Some(&first));
    let mut third = refreshed(
        NOW,
        &[],
        &[("github:kestrel-co/infra", "not readable here")],
    );
    third.date_unread(Some(&second));
    assert_eq!(
        third.unread_since,
        BTreeMap::from([("github:kestrel-co/infra".to_owned(), NOW - 600)]),
        "three refreshes in a row couldn't read it, for one reason or another"
    );
}

#[test]
fn a_repository_read_again_is_dated_no_more_and_its_next_miss_dates_anew() {
    let mut first = refreshed(NOW - 600, &[], &[("github:kestrel-co/infra", GAVE_UP)]);
    first.date_unread(None);
    let mut read = refreshed(NOW - 300, &["github:kestrel-co/infra"], &[]);
    read.date_unread(Some(&first));
    assert!(
        read.unread_since.is_empty(),
        "a refresh that read it still dates it: {:?}",
        read.unread_since
    );
    let mut missed = refreshed(NOW, &[], &[("github:kestrel-co/infra", GAVE_UP)]);
    missed.date_unread(Some(&read));
    assert_eq!(
        missed.unread_since,
        BTreeMap::from([("github:kestrel-co/infra".to_owned(), NOW)]),
        "a miss after a read is dated by itself, not by the miss before the read"
    );
}

#[test]
fn neither_a_repository_its_asker_cant_see_nor_github_itself_is_dated() {
    let unseen = unseen_through(Through::App);
    let mut seen = refreshed(
        NOW,
        &["github:kestrel-co/tool"],
        &[
            ("github:kestrel-co/gone", &unseen),
            ("GitHub", "no reason given"),
        ],
    );
    seen.date_unread(None);
    assert!(
        seen.unread_since.is_empty(),
        "a repository that stays unseen, or GitHub, was dated: {:?}",
        seen.unread_since
    );
}

#[test]
fn the_dates_are_kept_and_read_back_and_a_file_without_them_reads_as_none() {
    let mut seen = refreshed(NOW, &[], &[("github:kestrel-co/infra", GAVE_UP)]);
    seen.date_unread(None);
    let written = serde_json::to_string(&seen).expect("it writes");
    let back: Seen = serde_json::from_str(&written).expect("it reads back");
    assert_eq!(back, seen, "what was written didn't read back as it was");
    let older = serde_json::to_string(&refreshed(NOW, &["github:kestrel-co/infra"], &[]))
        .expect("it writes");
    assert!(
        !older.contains("unread_since"),
        "a refresh with nothing unread wrote the key: {older}"
    );
    let read: Seen = serde_json::from_str(&older).expect("a file without dates reads");
    assert!(read.unread_since.is_empty(), "dates came of nothing");
}
