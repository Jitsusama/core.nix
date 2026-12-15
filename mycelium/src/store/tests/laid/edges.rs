//! Edges of the close: a copy kept where nothing renames without
//! replacing, a copy another process kept first, each bound of a stamp
//! to the millisecond, what a cause refused within the hour, a copy
//! that can't be read this once, a copy under a name no tidy reads the
//! stamp of, a copy that goes by a message standing once the folder
//! is the account's alone, a copy cut short as it was written, and a
//! put where something stands under its day's name or its own.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use super::bounds::{hour_passes, opens_anything};
use super::*;
use crate::store::folder::Folder;

/// Keeps `bytes` as the copy of `name` in a closed `folder` as a file
/// system that renames nothing without replacing has it kept, and says
/// whether it kept them.
fn keep_by_link(folder: &Folder, name: &str, bytes: &[u8]) -> io::Result<bool> {
    folder.keep_by_link(name, bytes)
}

/// What judging `bytes`, found as another account's file of the
/// message `id` with no copy kept of it, takes them as: whatever was
/// kept since they were found.
fn judged_late(store: &Folders, id: &str, bytes: &[u8]) -> Option<Value> {
    store.judged_late(id, bytes)
}

/// Whether another account's file of the message `id`, saying `said`,
/// is stamped to be taken at `now`.
fn timely(id: &str, said: &Value, now: i64) -> bool {
    Folders::timely(id, said, now)
}

/// The names in the folder at `path`, in order.
fn names_in(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = (fs::read_dir(path).expect("listed"))
        .map(|entry| entry.expect("an entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Where a file system renames nothing without replacing, a copy is
/// kept by a second name given only where none stands, and the name it
/// was staged under is let go either way: a copy of two names would
/// read as none.
#[test]
fn a_copy_is_kept_by_a_second_name_where_nothing_renames_without_replacing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = dir.path().join("shared");
    fs::create_dir_all(&shared).expect("the folder");
    let own = Folder::own_at(&dir.path().join("own")).expect("its own");
    let folder = Folder::open(&shared, &[])
        .expect("opened")
        .closed_by(Arc::new(own), |_, _| true);
    assert!(
        keep_by_link(&folder, "a.json", b"first").expect("kept"),
        "kept where none stands"
    );
    assert_eq!(
        folder.kept("a.json").expect("a copy of one name reads"),
        Some(b"first".to_vec())
    );
    assert!(
        !keep_by_link(&folder, "a.json", b"second").expect("asked"),
        "one stands already"
    );
    assert_eq!(
        folder.kept("a.json").expect("read"),
        Some(b"first".to_vec()),
        "and is left as it was"
    );
    assert_eq!(
        names_in(&dir.path().join("own")),
        ["a.json"],
        "with no name left staged beside it, kept or not"
    );
}

/// Two processes of the account may find one file with no copy: the
/// one that keeps a copy second takes what the first kept, never what
/// it read itself, and refuses nothing.
#[test]
fn a_file_another_process_kept_a_copy_of_first_is_taken_as_that_copy() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-gull", "GULL0001");
    let id = sent_by("GULL0001", 1_000, "e1");
    let first = says(&id, "GULL0001", "as the first to judge it read it");
    let second = says(&id, "GULL0001", "as it reads since");
    store.put_message(&id, &first).expect("kept first");
    lay(&messages, &id, &second, true);
    assert_eq!(store.message(&id), Some(first.clone()), "read by its copy");
    assert_eq!(
        judged_late(&store, &id, second.to_string().as_bytes()),
        Some(first),
        "judged with no copy in hand, it is taken as the copy kept since"
    );
    assert_eq!(lines_saying("unread"), 0, "and nothing is refused");
}

/// Another account's file is taken stamped up to a minute past the
/// node's clock and up to a week before it, each to the millisecond:
/// what a tidy lets go and what a worker's node allows its socket.
#[test]
fn a_laid_files_stamp_is_held_to_the_millisecond() {
    const AHEAD: i64 = 60_000;
    let at = 1_800_000_000_000_i64;
    let stamped = |sent: i64| {
        let id = format!("{sent}-OSPREY01-1-f1");
        let said = says(&id, "OSPREY01", "word");
        timely(&id, &said, at)
    };
    assert!(stamped(at), "now");
    assert!(stamped(at + AHEAD), "a minute ahead to the millisecond");
    assert!(!stamped(at + AHEAD + 1), "and not one more");
    assert!(stamped(at - WEEK), "a week back to the millisecond");
    assert!(!stamped(at - WEEK - 1), "and not one more");
}

/// What a cause refused within the hour of its first line is said an
/// hour on with how many and the latest, as a message is next listed:
/// a burst is told though nothing like it is refused again.
#[test]
fn what_a_cause_refused_within_the_hour_is_said_an_hour_on() {
    let (_dir, store, messages, _own) = worker_store();
    let ids: Vec<String> = ["g1", "g2", "g3"]
        .iter()
        .map(|tail| sent_by("GULL0001", 2_000, tail))
        .collect();
    for id in &ids {
        lay(&messages, id, &says(id, "GULL0001", "as nobody"), true);
        assert_eq!(store.message(id), None, "{id} speaks as nobody held here");
    }
    let first = format!("left the message {} unread", ids[0]);
    let since = "unread since this was last said";
    assert_eq!(
        lines_saying(&first),
        1,
        "the first is said as it is refused"
    );
    assert!(store.message_ids(0).is_empty(), "listed within the hour");
    assert_eq!(lines_saying(since), 0, "nothing more is said of it");

    hour_passes(&store);
    assert!(store.message_ids(0).is_empty(), "listed an hour on");
    let latest = format!("left 2 messages {since}, the latest {}", ids[2]);
    assert_eq!(lines_saying(&latest), 1, "the two since are said");
    hour_passes(&store);
    assert!(store.message_ids(0).is_empty(), "and an hour after that");
    assert_eq!(
        lines_saying(since),
        1,
        "nothing refused since, nothing said"
    );

    // One refused past the hour, with nothing listed between, is said
    // as it is refused, counted with none before it.
    hour_passes(&store);
    let later = sent_by("GULL0001", 1_000, "g4");
    lay(
        &messages,
        &later,
        &says(&later, "GULL0001", "as nobody"),
        true,
    );
    assert_eq!(store.message(&later), None, "refused as the others were");
    let alone = format!("left 1 messages {since}, the latest {later}");
    assert_eq!(lines_saying(&alone), 1, "said with its own count");
}

/// A presence copy that can't be read this once says nothing of who is
/// held: passed over, a session held here would have its file refused
/// for good. The file is left for the next ask.
#[test]
fn a_file_is_left_for_the_next_ask_while_a_presence_copy_cant_be_read() {
    let (dir, store, messages, _own) = worker_store();
    if opens_anything(dir.path()) {
        return;
    }
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("OSPREY01", 1_000, "h1");
    let said = says(&id, "OSPREY01", "a hand's line");
    lay(&messages, &id, &said, true);
    let copy = (dir.path().join("claims").join("presence-own")).join("s-osprey.json");
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o000)).expect("closed");
    assert_eq!(store.message(&id), None, "it can't be judged");
    assert!(store.message_ids(0).contains(&id), "nor is it refused");
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o600)).expect("opened");
    assert_eq!(store.message(&id), Some(said), "taken once it can be");
}

/// An answer to a message whose copy can't be read this once is left
/// for the next ask: read as answering nothing, an answer to what was
/// the whole machine's would be taken and kept.
#[test]
fn an_answer_is_left_for_the_next_ask_while_what_it_answers_cant_be_read() {
    let (dir, store, messages, own) = worker_store();
    if opens_anything(dir.path()) {
        return;
    }
    hold_here(&store, "s-osprey", "OSPREY01");
    let wide = sent_by("GULL0001", 9_000, "i1");
    let mut to_all = says(&wide, "GULL0001", "to all here");
    to_all["to"] = json!(["#machine"]);
    store.put_message(&wide, &to_all).expect("put");
    let id = sent_by("OSPREY01", 1_000, "i2");
    let mut answer = says(&id, "OSPREY01", "an answer");
    answer["re"] = json!(wide);
    lay(&messages, &id, &answer, true);

    let copy = own.join(format!("{wide}.json"));
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o000)).expect("closed");
    assert_eq!(store.message(&id), None, "it can't be judged");
    assert!(
        !own.join(format!("{id}.json")).exists(),
        "and is not taken as answering nothing"
    );
    assert!(store.message_ids(0).contains(&id), "nor refused");
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o600)).expect("opened");
    assert_eq!(store.message(&id), None, "judged once it can be");
    assert!(
        !store.message_ids(0).contains(&id),
        "and refused, as an answer to the whole machine's is"
    );
}

/// A far end may name a message as no tidy reads a stamp from. A copy
/// kept under such a name goes once it was written a week ago, since
/// no stamp of its own would ever let it go.
#[test]
fn a_copy_under_a_name_no_tidy_stamps_goes_a_week_after_it_was_written() {
    let (_dir, store, _messages, own) = worker_store();
    let (aged, fresh) = ("1-OSPREY01-1-k1", "2-OSPREY01-1-k2");
    for id in [aged, fresh] {
        store
            .put_message(id, &says(id, "OSPREY01", "word"))
            .expect("put");
    }
    let copy = |id: &str| own.join(format!("{id}.json"));
    let long_ago = SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60);
    let file = fs::File::options()
        .write(true)
        .open(copy(aged))
        .expect("opened");
    file.set_modified(long_ago).expect("aged");
    hour_passes(&store);
    let next = sent_by("OSPREY01", 1_000, "k3");
    store
        .put_message(&next, &says(&next, "OSPREY01", "word"))
        .expect("put");
    assert!(!copy(aged).exists(), "the one written a week ago is let go");
    assert!(copy(fresh).is_file(), "and one written since is kept");
}

/// In a folder turned the account's alone no copy is kept of a message
/// that comes, so what says the clock is right there is a message
/// standing: with none stamped within the week kept or standing no
/// copy goes, and with one standing those a week old do.
#[test]
fn a_copy_goes_by_a_message_standing_once_the_folder_is_the_accounts_alone() {
    let (_dir, store, messages, own) = worker_store();
    let old = sent_by("OSPREY01", WEEK + 60_000, "x1");
    let said = says(&old, "OSPREY01", "word");
    store.put_message(&old, &said).expect("put");
    let copy = own.join(format!("{old}.json"));
    assert!(copy.is_file(), "a copy is kept of it");
    fs::set_permissions(&messages, fs::Permissions::from_mode(0o700)).expect("its own");
    hour_passes(&store);
    assert_eq!(store.message(&old), Some(said), "read by its copy");
    assert!(
        copy.is_file(),
        "which stays, nothing saying the clock is right"
    );

    let fresh = sent_by("GULL0001", 1_000, "x2");
    lay(&messages, &fresh, &says(&fresh, "GULL0001", "word"), false);
    hour_passes(&store);
    assert!(store.message(&fresh).is_some(), "one that stands is read");
    assert!(
        !copy.exists(),
        "and says the clock is right, so the copy goes"
    );
}

/// Every copy is kept of what read as a message, so one that doesn't
/// was cut short as it was written, as a machine that lost power
/// leaves one. It is let go and what stands under its name judged
/// afresh: left, it would hide its message for the week.
#[test]
fn a_copy_cut_short_is_let_go_and_its_file_judged_afresh() {
    let (_dir, store, messages, own) = worker_store();
    let id = sent_by("OSPREY01", 1_000, "z1");
    let said = says(&id, "OSPREY01", "as it was said");
    store.put_message(&id, &said).expect("put");
    let copy = own.join(format!("{id}.json"));
    fs::write(&copy, b"{\"id\":").expect("cut short");
    assert_eq!(
        store.message(&id),
        Some(said.clone()),
        "read from its file, which is the account's own"
    );
    let kept = fs::read(&copy).expect("kept again");
    assert_eq!(
        serde_json::from_slice::<Value>(&kept).ok(),
        Some(said),
        "and its copy is whole again"
    );
    let cut = || lines_saying("reads as no message, as one cut short");
    assert_eq!(cut(), 1, "said once");

    // A put lets a copy cut short go too: with no file standing, the
    // message is new, not one said already.
    let gone = sent_by("OSPREY01", 1_500, "z2");
    let again = says(&gone, "OSPREY01", "put twice");
    store.put_message(&gone, &again).expect("put");
    fs::write(own.join(format!("{gone}.json")), b"{\"id\":").expect("cut short");
    fs::remove_file(messages.join(format!("{gone}.json"))).expect("its file gone");
    assert!(store.put_message(&gone, &again).expect("put"), "new again");
    assert_eq!(store.message(&gone), Some(again), "and read");
    assert_eq!(cut(), 2, "its copy let go and said");

    // And so does whoever asks what an answer answers: the message is
    // read from its file, never taken as none.
    hold_here(&store, "s-osprey", "OSPREY01");
    let wide = sent_by("GULL0001", 9_000, "z3");
    let mut to_all = says(&wide, "GULL0001", "to all here");
    to_all["to"] = json!(["#machine"]);
    store.put_message(&wide, &to_all).expect("put");
    fs::write(own.join(format!("{wide}.json")), b"{\"id\":").expect("cut short");
    let answering = sent_by("OSPREY01", 1_000, "z4");
    let mut answer = says(&answering, "OSPREY01", "an answer");
    answer["re"] = json!(wide);
    lay(&messages, &answering, &answer, true);
    assert_eq!(
        store.message(&answering),
        None,
        "refused as an answer to all"
    );
    assert!(
        !store.message_ids(0).contains(&answering),
        "not left or taken"
    );
}

/// Nothing standing in the shared folder fails a put, since any
/// account that may write there can lay it: a day's folder that can't
/// be opened, a file or a link under a day's name, a link under the
/// message's own. Each put lands and is read back from its copy. A
/// message an end from before the copies wrote into a day's folder
/// that can't be opened is put again, which is the lesser harm.
#[test]
fn a_put_lands_whatever_stands_under_its_days_name_or_its_own() {
    let (dir, store, messages, own) = worker_store();
    if opens_anything(dir.path()) {
        return;
    }
    let day = 24 * 60 * 60 * 1000;
    let ids: Vec<String> = (0..4_i64)
        .map(|days| sent_by("GULL0001", days * day + 2_000, &format!("u{days}")))
        .collect();
    let said = |id: &str| says(id, "GULL0001", "whatever stands there");
    let days_name = |id: &str| {
        let at = crate::store::folders::sent_at(id).expect("a stamped id");
        messages.join(crate::store::folders::day_of(at).expect("a day"))
    };
    let closed = day_folder(&messages, &ids[0]);
    lay(&closed, &ids[0], &said(&ids[0]), false);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).expect("closed");
    fs::write(days_name(&ids[1]), b"no folder").expect("a file under a day's name");
    std::os::unix::fs::symlink("nowhere", days_name(&ids[2])).expect("a link under one");
    std::os::unix::fs::symlink("nowhere", messages.join(format!("{}.json", ids[3])))
        .expect("a link under a message's name");
    for id in &ids {
        assert!(store.put_message(id, &said(id)).expect("put"), "{id} lands");
        assert_eq!(store.message(id), Some(said(id)), "{id} is read back");
        assert!(own.join(format!("{id}.json")).is_file(), "from its copy");
    }
    let listed = store.message_ids(0);
    assert!(
        ids.iter().all(|id| listed.contains(id)),
        "and each is listed"
    );
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).expect("opened");
}
