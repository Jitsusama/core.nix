//! A message asked for by its id that isn't here is answered by the
//! listing kept of the messages, with no folder of the mesh's
//! opened, while the store's watch stands and that listing does.
//!
//! The measure these hold: a node of 46 links at rest spent a
//! fiftieth of its own time answering asks for one message each,
//! most of them for a question its answer was held back for that
//! hadn't come, and three fifths of that went on opening the mesh's
//! folder anew at each ask. Each case is red where an ask for a
//! message that isn't here opens a folder, and says beside it the
//! fault of its own that turns it red: an ask answered as not here
//! for a message that is.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::json;

use super::super::{Folders, day_of, now};
use super::{HOUR, KEPT_AT, kept_sent, message_told, sent_at_the, store};
use crate::store::{Changes, Store};

/// How often `store`, or any clone of it, opened a folder of the
/// mesh's by its name.
fn opened(store: &Folders) -> u64 {
    store.counted.opened.load(Ordering::Relaxed)
}

/// A store whose watch stands, with what keeps it standing and the
/// one message it holds, sent at `at`: listed from `since` and asked
/// for once, as a link's first keep leaves it.
fn kept_listed(at: i64, since: i64) -> (tempfile::TempDir, Folders, Changes, String) {
    let (dir, store) = store();
    let watch = store.changes().expect("the store tells its changes");
    let kept = kept_sent(&store, at, 0);
    assert_eq!(
        store.message_ids(since),
        std::slice::from_ref(&kept),
        "the listing names other than the one message kept"
    );
    assert!(
        store.message(&kept).is_some(),
        "the one message kept isn't answered"
    );
    (dir, store, watch, kept)
}

/// How many folders of the mesh's `store` opened to answer forty
/// asks, each for a message sent after `at` that it never held.
fn opened_for_none(store: &Folders, at: i64) -> u64 {
    let before = opened(store);
    for nth in 1..=40 {
        let unheld = sent_at_the(at + 1000 * nth, 0x100 + nth);
        assert_eq!(
            store.message(&unheld),
            None,
            "ask {nth} answered a message the store never held"
        );
    }
    opened(store) - before
}

// The asks a link's keep makes for a question that hasn't come open
// nothing; and a message that comes after it was asked for and not
// here is answered at its next ask, whether the store put it, filed
// it in its day's folder, or the watch told of it.
#[tokio::test]
async fn asks_for_a_message_not_here_open_no_folder_while_the_listing_stands() {
    let (_dir, store, mut changes, _kept) = kept_listed(KEPT_AT, 0);
    assert_eq!(
        opened_for_none(&store, KEPT_AT),
        0,
        "forty asks for messages that aren't here opened a folder of the mesh's"
    );

    let put = kept_sent(&store, KEPT_AT + 1000, 0x101);
    let filed = sent_at_the(KEPT_AT + 2000, 0x102);
    (store.file_message(&filed, &json!({"id": filed}))).expect("one filed in its day");
    let laid = sent_at_the(KEPT_AT + 3000, 0x103);
    let said = json!({"id": laid}).to_string();
    fs::write(store.messages().join(format!("{laid}.json")), said).expect("one laid");
    assert!(
        message_told(&mut changes, &laid).await,
        "the watch didn't tell of the message laid"
    );
    for (id, how) in [(&put, "put"), (&filed, "filed"), (&laid, "laid")] {
        assert!(
            store.message(id).is_some(),
            "the message {how} since it was asked for and not here isn't answered"
        );
    }
}

// The listing vouches for no longer than it stands: a file laid
// where no watch looks, in a day's folder, is answered half a minute
// on, when the ask reads the disk again.
#[tokio::test(start_paused = true)]
async fn a_message_no_watch_told_of_is_answered_once_the_listing_stood_half_a_minute() {
    let (_dir, store, _watch, _kept) = kept_listed(KEPT_AT, 0);
    assert_eq!(
        opened_for_none(&store, KEPT_AT),
        0,
        "forty asks for messages that aren't here opened a folder of the mesh's"
    );

    let filed = sent_at_the(KEPT_AT + 1000, 0x201);
    (store.file_message(&filed, &json!({"id": filed}))).expect("one filed in its day");
    let day = day_of(KEPT_AT).expect("a day");
    let unseen = sent_at_the(KEPT_AT + 2000, 0x202);
    let file = store.messages().join(day).join(format!("{unseen}.json"));
    fs::write(file, json!({"id": unseen}).to_string()).expect("one laid in the day's folder");
    tokio::time::advance(Duration::from_secs(30)).await;
    assert!(
        store.message(&unseen).is_some(),
        "one no watch told of isn't answered half a minute on"
    );
}

// Nothing tells of a message once no watch stands, so what is kept
// vouches for nothing then, and each ask reads the disk.
#[tokio::test(start_paused = true)]
async fn a_message_laid_once_no_watch_stands_is_answered_from_the_disk() {
    let (_dir, store, watch, _kept) = kept_listed(KEPT_AT, 0);
    assert_eq!(
        opened_for_none(&store, KEPT_AT),
        0,
        "forty asks for messages that aren't here opened a folder of the mesh's"
    );

    drop(watch);
    let laid = sent_at_the(KEPT_AT + 1000, 0x301);
    let said = json!({"id": laid}).to_string();
    fs::write(store.messages().join(format!("{laid}.json")), said).expect("one laid");
    assert!(
        store.message(&laid).is_some(),
        "one laid with no watch standing isn't answered"
    );
}

// A listing holds no day's folder from before the time it was
// listed from, so it vouches for no message sent before that.
#[tokio::test(start_paused = true)]
async fn a_message_sent_before_the_listing_was_listed_from_is_answered_from_the_disk() {
    let (_dir, store, _watch, _kept) = kept_listed(KEPT_AT, KEPT_AT);
    assert_eq!(
        opened_for_none(&store, KEPT_AT),
        0,
        "forty asks for messages that aren't here opened a folder of the mesh's"
    );

    let older = sent_at_the(KEPT_AT - 48 * HOUR, 0x401);
    (store.file_message(&older, &json!({"id": older}))).expect("one filed in its day");
    assert!(
        store.message(&older).is_some(),
        "one sent before the listing was listed from isn't answered"
    );
}

// A copy kept while the folder was closed is read ahead of any file,
// and no listing of a folder that is the account's alone names it:
// while one still stands the listing vouches for nothing.
#[tokio::test(start_paused = true)]
async fn a_copy_kept_while_the_folder_was_closed_is_answered_though_no_listing_names_it() {
    let (_dir, store, _watch, _kept) = kept_listed(KEPT_AT, 0);
    assert_eq!(
        opened_for_none(&store, KEPT_AT),
        0,
        "forty asks for messages that aren't here opened a folder of the mesh's"
    );

    // Stamped a minute ago, so the copy isn't let go as a week old.
    let at = now() - 60_000;
    let (dir, store) = super::store();
    let copy = sent_at_the(at + 1000, 0x501);
    let own = dir.path().join("claims").join("messages-own");
    fs::create_dir(&own).expect("the copies' folder");
    fs::set_permissions(&own, fs::Permissions::from_mode(0o700)).expect("its own");
    let said = json!({"id": copy}).to_string();
    fs::write(own.join(format!("{copy}.json")), said).expect("a copy kept");
    let _watch = store.changes().expect("the store tells its changes");
    let kept = kept_sent(&store, at, 0);
    assert_eq!(
        store.message_ids(0),
        std::slice::from_ref(&kept),
        "the listing names other than the one message kept"
    );
    assert!(
        store.message(&copy).is_some(),
        "the copy kept while the folder was closed isn't answered"
    );
    assert_ne!(
        opened_for_none(&store, at),
        0,
        "asks beside a copy that still stands were answered with no folder opened"
    );
}
