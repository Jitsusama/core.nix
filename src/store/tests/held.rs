//! The record of what was held back from a machine where a part of
//! it can't be read: the messages of its hour, the file of what is
//! older beside it, or the record itself.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use crate::store::Store;
use crate::store::folders::Folders;

/// A minute, in milliseconds.
const MINUTE: i64 = 60 * 1000;

/// A store whose folders are this account's alone to write in: it,
/// its claims and its messages folder.
fn kept() -> (tempfile::TempDir, Folders, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mesh, claims) = (dir.path().join("mesh"), dir.path().join("claims"));
    let (presence, messages) = (mesh.join("presence"), mesh.join("messages"));
    for own in [&presence, &messages, &claims] {
        fs::create_dir_all(own).expect("a folder");
    }
    for own in [&presence, &messages, &mesh, &claims] {
        moded(own, 0o755);
    }
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    (dir, store, claims, messages)
}

/// Now, in milliseconds.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    i64::try_from(since.expect("after the epoch").as_millis()).expect("fits")
}

/// The id of a message sent at `at`, the `nth`.
fn sent_at(at: i64, nth: usize) -> String {
    format!("{at}-TIDE01-1-{nth:04x}")
}

/// A message kept in `store`, sent `ago` milliseconds ago, the
/// `nth`, by its id.
fn kept_sent(store: &Folders, ago: i64, nth: usize) -> String {
    let id = sent_at(now() - ago, nth);
    store
        .put_message(&id, &json!({"id": id}))
        .expect("the message is kept");
    id
}

/// Sets the mode of the folder at `path`.
fn moded(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
}

/// Each line said on this thread since it had said `before` of them.
fn said_since(before: usize) -> Vec<String> {
    crate::lines::said().into_iter().skip(before).collect()
}

/// Takes the messages folder away, as an account that may write in
/// the mesh's root can, and answers where it lies meanwhile. Root
/// can't list one that isn't there either, so this is a fault for
/// every account.
fn put_aside(messages: &Path) -> PathBuf {
    let aside = messages.with_extension("aside");
    fs::rename(messages, &aside).expect("the folder is put aside");
    aside
}

/// A record of what was held back from kestrel, kept by the one of
/// six messages of its hour that isn't, in a store that keeps the
/// six: the five it holds, the record's path, and the record as
/// written.
fn kept_by_what_isnt(store: &Folders, claims: &Path) -> (Vec<String>, PathBuf, String) {
    let sent: Vec<String> = (0..6)
        .map(|nth| kept_sent(store, 5 * MINUTE, nth))
        .collect();
    let record = claims.join("kestrel.held");
    let written = json!({"at": now(), "but": [sent[0]], "and": []}).to_string();
    fs::write(&record, &written).expect("the record is written");
    (sent[1..].to_vec(), record, written)
}

/// A message's id a link came to hold back of its own, the `nth`,
/// which the store holds none of.
fn held_since(nth: usize) -> String {
    sent_at(now() - 2 * MINUTE, nth)
}

/// The line said of a record of kestrel's whose hour's messages
/// can't all be listed, as far as the count of those answered.
const UNLISTED: &str = "the messages of the hour the record of what was held back from kestrel \
                        was kept against can't all be listed, so the ";

// Council 000135, three readers, on the hour kept by what isn't
// held: such a record reads only against the store's listing, and
// a listing that failed read as an empty one. The record then
// answered as held nothing it didn't name, with not a word said,
// and the next keep wrote that over it: an hour of lines held
// back, judged again by no link after. One read so stands, said.
// Council 000139, three readers: a keep refused until the listing
// mends loses what its link holds where the link ends first, and
// waits for good on a fault that stays. A keep made meanwhile
// only names what its link holds beside the record, which needs
// no listing. The messages folder taken away is such a fault,
// where it read as an empty one too (two readers).
#[test]
fn a_record_whose_hours_messages_cant_be_listed_stands_until_it_is_read() {
    let (_dir, store, claims, messages) = kept();
    let (held, record, written) = kept_by_what_isnt(&store, &claims);
    // What the link that opens comes to hold of its own.
    let since = BTreeSet::from([held_since(9)]);
    let before = crate::lines::said().len();

    let aside = put_aside(&messages);
    let read = store.held_back("kestrel", 0);
    let kept = store.keep_held_back("kestrel", &since, 0);
    let stands = fs::read(&record).expect("the record reads");
    fs::rename(aside, &messages).expect("the folder is put back");

    let said = said_since(before);
    assert!(
        read.is_empty() && said.iter().any(|line| line.starts_with(UNLISTED)),
        "what couldn't be listed isn't answered, and that is said: {read:?}, {said:?}"
    );
    kept.expect("a keep made meanwhile is kept");
    let stands: serde_json::Value = serde_json::from_slice(&stands).expect("a record");
    let written: serde_json::Value = serde_json::from_str(&written).expect("a record");
    assert_eq!(
        (&stands["at"], &stands["but"], &stands["and"]),
        (&written["at"], &written["but"], &json!(since)),
        "the hour stands as it was written, with what the link holds named beside it"
    );

    let all: BTreeSet<String> = held.iter().chain(&since).cloned().collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "the next link reads what the record held and what the link held since"
    );
}

// Council 000139, four readers: the link that read short holds
// none of what it wasn't answered, so each keep it makes for as
// long as it stands must carry what the record held, not only the
// first that can list the hour; and that must end once a link
// reads the record whole and holds it itself, or nothing could
// leave the record within its week.
#[test]
fn what_a_record_read_late_held_rides_each_keep_until_a_link_reads_it_whole() {
    let (_dir, store, claims, messages) = kept();
    let (held, _record, _written) = kept_by_what_isnt(&store, &claims);
    let (first, second) = (held_since(9), held_since(10));
    let aside = put_aside(&messages);
    let short = store.held_back("kestrel", 0);
    fs::rename(aside, &messages).expect("the folder is put back");
    assert!(short.is_empty(), "the link is answered none: {short:?}");

    let keep = |ids: &[&String]| {
        let ids = ids.iter().copied().cloned().collect();
        store
            .keep_held_back("kestrel", &ids, 0)
            .expect("what was held back is kept");
    };
    keep(&[&first]);
    keep(&[&first, &second]);
    let all: BTreeSet<String> = held.iter().chain([&first, &second]).cloned().collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "the second keep carries what the record held as the first did"
    );
    // The link that read it whole lets all but one go.
    keep(&[&second]);
    assert_eq!(
        store.held_back("kestrel", 0),
        BTreeSet::from([second]),
        "once a link read it whole, a keep writes what that link holds alone"
    );
}

// Council 000139, test-skeptic: the read short of its hour was
// proved only where it answered none. One short of a day's folder
// answers what the record names and what was listed of the rest,
// says how many with the folder that wasn't listed, and stands.
#[test]
fn a_record_read_short_of_one_folder_answers_what_it_names_and_what_was_listed() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (_dir, store, claims, messages) = kept();
    let top: Vec<String> = (0..4)
        .map(|nth| kept_sent(&store, 5 * MINUTE, nth))
        .collect();
    let at = now() - 6 * MINUTE;
    let name = crate::store::folders::day_of(at).expect("a day");
    let day = messages.join(&name);
    fs::create_dir_all(&day).expect("the day's folder");
    let in_day = sent_at(at, 20);
    let file = day.join(format!("{in_day}.json"));
    fs::write(file, json!({"id": in_day}).to_string()).expect("a message of the day");
    let named = held_since(9);
    let written = json!({"at": now(), "but": [top[0]], "and": [named]}).to_string();
    fs::write(claims.join("kestrel.held"), written).expect("the record is written");
    let before = crate::lines::said().len();

    moded(&day, 0o000);
    let read = store.held_back("kestrel", 0);
    moded(&day, 0o755);

    let said = said_since(before);
    let answered: BTreeSet<String> = top[1..].iter().chain([&named]).cloned().collect();
    let wanted = format!("{UNLISTED}4 of it that are named or were listed");
    let line = said.iter().find(|line| line.starts_with(&wanted));
    assert_eq!(
        read, answered,
        "the three listed and the one named: {said:?}"
    );
    assert!(
        line.is_some_and(|line| line.contains(&format!("messages/{name}: "))),
        "and the line says how many, and the folder that wasn't listed: {said:?}"
    );
    let all: BTreeSet<String> = answered.iter().chain([&in_day]).cloned().collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "it stood, so the next link reads the one of the folder too"
    );
}

// Council 000139, three readers: a record whose own file can't be
// opened, for a want of descriptors or a mode that may lift, was
// taken as empty and written over by the next keep, as one that
// parses as none is. It stands, said, and a keep writes nothing
// over what it can't read.
#[test]
fn a_record_whose_file_cant_be_opened_stands_until_it_can() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (_dir, store, claims, _messages) = kept();
    let (held, record, written) = kept_by_what_isnt(&store, &claims);
    let since = BTreeSet::from([held_since(9)]);
    let before = crate::lines::said().len();

    moded(&record, 0o000);
    let read = store.held_back("kestrel", 0);
    let kept = store.keep_held_back("kestrel", &since, 0);
    moded(&record, 0o644);

    let said = said_since(before);
    let wanted = "the record of what was held back from kestrel can't be opened, so none of \
                  it is judged again yet, and it stands, written over by none, until it is \
                  read: ";
    assert!(
        read.is_empty() && said.iter().any(|line| line.starts_with(wanted)),
        "none of it is answered, and that is said: {read:?}, {said:?}"
    );
    let stands = fs::read_to_string(&record).expect("the record reads");
    assert_eq!(
        (kept.is_err(), stands == written),
        (true, true),
        "a keep that can't read the record writes nothing over it: {kept:?}, {stands}"
    );
    store
        .keep_held_back("kestrel", &since, 0)
        .expect("a keep that can read the record is kept");
    let all: BTreeSet<String> = held.iter().chain(&since).cloned().collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "the next link reads what the record held and what the link held since"
    );
}

// Council 000139, two readers: a record that stood unread and has
// come to read as no record by the keep holds nothing to keep, so
// the keep writes over it, and that was said nowhere, the log left
// holding only that the record stood.
#[test]
fn a_record_that_stood_and_reads_as_none_by_the_keep_is_said_and_written_over() {
    let (_dir, store, claims, messages) = kept();
    let (_held, record, _written) = kept_by_what_isnt(&store, &claims);
    let since = BTreeSet::from([held_since(9)]);
    let aside = put_aside(&messages);
    let short = store.held_back("kestrel", 0);
    fs::rename(aside, &messages).expect("the folder is put back");
    fs::write(&record, "5").expect("one that is a number");
    let before = crate::lines::said().len();

    store
        .keep_held_back("kestrel", &since, 0)
        .expect("what the link holds is kept");

    let said = said_since(before);
    let wanted = "the record of what was held back from kestrel, which stood unread, reads as \
                  none any more, so it is written over and none of it is judged again: ";
    assert!(
        short.is_empty() && said.len() == 1 && said[0].starts_with(wanted),
        "the one line says the record is none any more: {said:?}"
    );
    assert_eq!(
        store.held_back("kestrel", 0),
        since,
        "and the record holds what the link does"
    );
}

// The same council: a keep lists the hour too, and one that
// lists short of a folder would write as not held only what it
// listed, so whatever that folder holds that isn't held back is
// answered as held by the read after. A keep whose listing fails
// names each it holds.
#[test]
fn a_keep_whose_listing_fails_names_each_it_holds() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (_dir, store, _claims, messages) = kept();
    let top: Vec<String> = (0..20)
        .map(|nth| kept_sent(&store, 5 * MINUTE, nth))
        .collect();
    // Twenty more in their day's folder, where the tidy leaves one.
    let at = now() - 6 * MINUTE;
    let day = messages.join(crate::store::folders::day_of(at).expect("a day"));
    fs::create_dir_all(&day).expect("the day's folder");
    let in_day: Vec<String> = (20..40).map(|nth| sent_at(at, nth)).collect();
    for id in &in_day {
        let file = day.join(format!("{id}.json"));
        fs::write(file, json!({"id": id}).to_string()).expect("a message of the day");
    }
    // All but one of each are held back.
    let held: BTreeSet<String> = top[1..].iter().chain(&in_day[1..]).cloned().collect();

    moded(&day, 0o000);
    let kept = store.keep_held_back("kestrel", &held, 0);
    moded(&day, 0o755);

    kept.expect("what was held back is kept");
    assert_eq!(
        store.held_back("kestrel", 0),
        held,
        "one of the folder that wasn't listed, and isn't held back, is answered as held"
    );
}

// The same council, four readers: what is older than the hour
// lies in a file of its own, and where that couldn't be read the
// hour's record went with it, taken as empty in a line that named
// neither file. The hour is read without it, and the line says
// which file it is.
#[test]
fn what_is_older_that_cant_be_read_takes_none_of_the_hour_with_it() {
    let (_dir, store, claims, _messages) = kept();
    let hours = BTreeSet::from([
        sent_at(now() - 5 * MINUTE, 0),
        sent_at(now() - 6 * MINUTE, 1),
    ]);
    let record = json!({"at": now(), "and": hours}).to_string();
    fs::write(claims.join("kestrel.held"), record).expect("the record is written");
    fs::write(claims.join("kestrel.heldlong"), b"{no list").expect("what is older");
    let before = crate::lines::said().len();
    let read = store.held_back("kestrel", 0);
    let said = said_since(before);
    let wanted = "what was held back from kestrel from before its hour, kept in \
                  kestrel.heldlong, can't be read, so none of that is judged again: ";
    assert_eq!(read, hours, "the hour's record is read whole: {said:?}");
    assert!(
        said.len() == 1 && said[0].starts_with(wanted),
        "and the one line names the file that can't be read: {said:?}"
    );
}

// The same council, three readers: a record that parses and is
// of neither shape was said in the words of a reader that tries
// both, that it matched no variant, which names nothing to mend.
// It is said by what is wrong with the shape it nearest is.
#[test]
fn a_record_of_neither_shape_is_said_by_what_is_wrong_with_it() {
    let (_dir, store, claims, _messages) = kept();
    let unknown = json!({"at": 5, "and": [], "kept": true}).to_string();
    fs::write(claims.join("kestrel.held"), unknown).expect("one with a word too many");
    fs::write(claims.join("tern.held"), "5").expect("one that is a number");
    let before = crate::lines::said().len();
    let read = (store.held_back("kestrel", 0), store.held_back("tern", 0));
    let said = said_since(before);
    assert_eq!(
        read,
        (BTreeSet::new(), BTreeSet::new()),
        "neither holds any"
    );
    let named = |line: &str, what: &str| {
        line.starts_with("the record of what was held back from ") && line.contains(what)
    };
    assert!(
        said.len() == 2
            && named(&said[0], "unknown field `kept`")
            && named(&said[1], "integer `5`"),
        "each is said by what is wrong with it: {said:?}"
    );
}

// Council 000140, three readers: the file of what is older than
// the hour held the same fault the record beside it was mended
// for. One that couldn't be opened for a cause that may pass, a
// want of descriptors as a node opens its links, was taken as
// none, and the next keep wrote over it: what was held back from
// before the hour, up to a week of it, judged again by no link.
// It stands with its record, said, until a keep can read it.
#[test]
fn a_file_of_what_is_older_that_cant_be_opened_stands_with_its_record() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (_dir, store, claims, _messages) = kept();
    let (hours, old) = (held_since(0), sent_at(now() - 180 * MINUTE, 1));
    let record = json!({"at": now(), "and": [hours]}).to_string();
    fs::write(claims.join("kestrel.held"), record).expect("the record is written");
    let older = claims.join("kestrel.heldlong");
    let written = json!([old]).to_string();
    fs::write(&older, &written).expect("what is older is written");
    let since = BTreeSet::from([held_since(9)]);
    let before = crate::lines::said().len();

    moded(&older, 0o000);
    let read = store.held_back("kestrel", 0);
    let kept = store.keep_held_back("kestrel", &since, 0);
    moded(&older, 0o644);

    let said = said_since(before);
    let wanted = "what was held back from kestrel from before its hour, kept in \
                  kestrel.heldlong, can't be opened, so what is older is judged again by none \
                  yet, and its record stands until that is read";
    assert!(
        read == BTreeSet::from([hours.clone()]) && said.iter().any(|line| line.starts_with(wanted)),
        "the hour's is answered, and what is older is said to stand: {read:?}, {said:?}"
    );
    kept.expect("a keep made meanwhile is kept");
    assert_eq!(
        fs::read_to_string(&older).expect("what is older reads"),
        written,
        "and that keep writes nothing over what it couldn't read"
    );
    let stands = fs::read_to_string(claims.join("kestrel.held")).expect("the record reads");
    assert!(
        (since.iter().chain([&hours])).all(|id| stands.contains(id.as_str())),
        "it names what its link holds beside what the record held: {stands}"
    );
    store
        .keep_held_back("kestrel", &since, 0)
        .expect("a keep that can read what is older is kept");
    let all: BTreeSet<String> = [hours, old].into_iter().chain(since).collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "the next link reads the hour's, what is older and what the link held since"
    );
}

// Councils 000140 and 000142: a file of what is older that never
// opens, as one of another owner or mode doesn't, must not stand
// for good, each keep reading the hour to write none of it. Sixty
// keeps, an hour of one link's, and it is taken as none, said, and
// written over, as every such file was before it stood at all.
#[test]
fn a_file_of_what_is_older_that_stays_shut_is_given_up_at_its_sixtieth_keep() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (_dir, store, claims, _messages) = kept();
    let (hours, old) = (held_since(0), sent_at(now() - 180 * MINUTE, 1));
    let record = json!({"at": now(), "and": [hours]}).to_string();
    fs::write(claims.join("kestrel.held"), record).expect("the record is written");
    let older = claims.join("kestrel.heldlong");
    fs::write(&older, json!([old]).to_string()).expect("what is older is written");
    let since = BTreeSet::from([held_since(9)]);

    moded(&older, 0o000);
    let _ = store.held_back("kestrel", 0);
    let before = crate::lines::said().len();
    for keep in 1..60 {
        store
            .keep_held_back("kestrel", &since, 0)
            .unwrap_or_else(|error| panic!("keep {keep} is kept: {error}"));
    }
    let stood = (
        said_since(before),
        fs::metadata(&older).expect("it is there"),
    );
    assert!(
        stood.0.is_empty() && stood.1.permissions().mode().trailing_zeros() >= 9,
        "it stands, unsaid and untouched, through fifty-nine keeps: {stood:?}"
    );
    store
        .keep_held_back("kestrel", &since, 0)
        .expect("the sixtieth is kept");

    let said = said_since(before);
    let wanted = "what was held back from kestrel from before its hour, kept in \
                  kestrel.heldlong, couldn't be opened by any of 60 keeps, so it is taken as \
                  none, none of that is judged again, and it is written over: ";
    assert!(
        said.len() == 1 && said[0].starts_with(wanted),
        "the sixtieth says it is given up, once: {said:?}"
    );
    let all: BTreeSet<String> = [hours].into_iter().chain(since.clone()).collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "the next link reads the hour's and what the link held, and none of what was older"
    );
    store
        .keep_held_back("kestrel", &since, 0)
        .expect("a keep after is kept");
    assert_eq!(
        said_since(before).len(),
        1,
        "and nothing more is said of it"
    );
}

// Council 000140, four readers: a keep whose own listing fails
// names each message it holds, which is the megabytes a minute
// the hour's record was shaped to end, and no line said a listing
// had failed or which folder. It is said, once until a keep can
// list again. Each keep here lists for itself, ten seconds past
// the one before (council 000142: two that share one listing ask
// nothing of the once).
#[tokio::test(start_paused = true)]
async fn a_keep_whose_listing_fails_says_so_once_until_a_keep_lists_again() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let (_dir, store, _claims, messages) = kept();
    let name = crate::store::folders::day_of(now()).expect("a day");
    let day = messages.join(&name);
    fs::create_dir_all(&day).expect("the day's folder");
    let held = BTreeSet::from([held_since(9)]);
    let before = crate::lines::said().len();
    let past_a_shared_listing = std::time::Duration::from_secs(11);
    let mut said = Vec::new();

    // Shut for two keeps, open for one, and shut for one more.
    for (mode, machine) in [
        (0o000, "kestrel"),
        (0o000, "tern"),
        (0o755, "kestrel"),
        (0o000, "tern"),
    ] {
        moded(&day, mode);
        let kept = store.keep_held_back(machine, &held, 0);
        moded(&day, 0o755);
        kept.expect("each is kept");
        said.push(said_since(before).len());
        tokio::time::advance(past_a_shared_listing).await;
    }

    assert_eq!(
        said,
        [1, 1, 1, 2],
        "said as a listing first fails, and again only once one listed between"
    );
    let wanted = format!(
        "the messages of the last hour can't all be listed, so each keep of what was held \
         back names every message it holds until they can: messages/{name}: "
    );
    let lines = said_since(before);
    assert!(
        lines.iter().all(|line| line.starts_with(&wanted)),
        "each line says the folder that wasn't listed: {lines:?}"
    );
}

// Council 000135: a node taken back to a build from before the
// hour's record and forward again holds a list of ids with a file
// of what is older left beside it from before. Pinned as main
// reads it: the list is the whole of the record, the file beside
// it read by none, and the next keep writes that file over.
#[test]
fn a_file_of_what_is_older_left_beside_an_older_builds_list_is_read_by_none() {
    let (_dir, store, claims, _messages) = kept();
    let lately = sent_at(now() - 30 * MINUTE, 0);
    let hours_ago = sent_at(now() - 180 * MINUTE, 1);
    let left = sent_at(now() - 300 * MINUTE, 2);
    let list = BTreeSet::from([lately, hours_ago.clone()]);
    fs::write(claims.join("kestrel.held"), json!(list).to_string()).expect("a list");
    let older = claims.join("kestrel.heldlong");
    fs::write(&older, json!([left]).to_string()).expect("what was left beside it");
    assert_eq!(
        store.held_back("kestrel", 0),
        list,
        "the list is answered, and nothing of the file beside it"
    );
    store
        .keep_held_back("kestrel", &list, 0)
        .expect("what was held back is kept");
    let written = fs::read_to_string(&older).expect("what is older reads");
    assert_eq!(
        (written, store.held_back("kestrel", 0)),
        (json!([hours_ago]).to_string(), list),
        "the keep writes what is older over what was left, and the record reads the same"
    );
}

// The same council: a record that names none as not held holds
// all the store holds of its hour, and one with no such list
// holds only what it names. Pinned as main reads the two, with
// nothing said of either.
#[test]
fn a_record_naming_none_unheld_holds_its_hour_and_one_with_no_such_list_none_of_it() {
    let (_dir, store, claims, _messages) = kept();
    let sent: BTreeSet<String> = (0..3)
        .map(|nth| kept_sent(&store, 5 * MINUTE, nth))
        .collect();
    let all = json!({"at": now(), "but": [], "and": []}).to_string();
    fs::write(claims.join("kestrel.held"), all).expect("one naming none unheld");
    let none = json!({"at": now(), "and": []}).to_string();
    fs::write(claims.join("tern.held"), none).expect("one with no such list");
    let before = crate::lines::said().len();
    assert_eq!(
        (store.held_back("kestrel", 0), store.held_back("tern", 0)),
        (sent, BTreeSet::new()),
        "the first holds each of its hour, the second none"
    );
    let said = said_since(before);
    assert!(said.is_empty(), "and nothing is said of either: {said:?}");
}

// Council 000140, test-skeptic: #1751's tests make one keep
// while the hour stays unlisted, so a keep that took the record
// as read by then, and let the keep after write over it, passed
// them. Pinned as main keeps: each keep made meanwhile names what
// its link holds then beside the record, which stands, and what
// a keep before it named stays named, the second here holding
// none of the first's (council 000142).
#[test]
fn each_keep_made_while_the_hour_stays_unlisted_names_what_its_link_holds_then() {
    let (_dir, store, claims, messages) = kept();
    let (held, _record, _written) = kept_by_what_isnt(&store, &claims);
    let (first, second) = (held_since(9), held_since(10));
    let aside = put_aside(&messages);
    let short = store.held_back("kestrel", 0);
    let kept = [
        store.keep_held_back("kestrel", &BTreeSet::from([first.clone()]), 0),
        store.keep_held_back("kestrel", &BTreeSet::from([second.clone()]), 0),
    ];
    fs::rename(aside, &messages).expect("the folder is put back");

    assert!(
        short.is_empty() && kept.iter().all(Result::is_ok),
        "the link is answered none and each keep is kept: {short:?}, {kept:?}"
    );
    let all: BTreeSet<String> = held.into_iter().chain([first, second]).collect();
    assert_eq!(
        store.held_back("kestrel", 0),
        all,
        "the next link reads what the record held and what each keep named"
    );
}
