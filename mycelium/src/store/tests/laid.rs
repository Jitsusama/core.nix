//! Messages in a folder other accounts may write in, as a worker
//! machine's is: what the node's account wrote is read from its own copy,
//! and a file with no copy speaks only where it bears a message's mark
//! and, another account's, only as a session held here, within what a
//! worker's session may say. What is refused is remembered up to a
//! bound and said once a cause.
//!
//! The security desk's row of 5 December 2026: every seat of a room is one
//! account that may write in `messages/`, so a seat could lay a file there
//! saying it is from any cell on any machine, or write over one the node
//! had put, and the node and each link passed it on as that cell's word.
//! The folder's files stay as they are, since every build reads a plain
//! file of one name, so whoever writes a message as the node's account
//! keeps a copy in a folder of the account's alone and reads that back
//! (the owner's rulings of 6 December 2026).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::store::Store;
use crate::store::folders::Folders;

mod ahead;
mod below;
mod bounds;
mod edges;
mod filed;
mod handed;
mod looks;
mod marks;
mod misnamed;
mod modes;
mod reach;
mod stray;
mod symlinked;

/// A week, in milliseconds: how long the mesh keeps a message.
const WEEK: i64 = 7 * 24 * 60 * 60 * 1000;

/// A worker machine's mesh and a store on it: its presence and messages
/// folders are ones its group may write in, and the claims the account's
/// alone. With them, its messages folder and the folder of the account's
/// own that keeps a copy of each message it writes there.
fn worker_store() -> (tempfile::TempDir, Folders, PathBuf, PathBuf) {
    let (dir, mesh, claims) = unopened();
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    // Each folder is opened once before anything is laid, as a node's
    // start does, so what a test lays stands as laid since.
    assert!(store.message_ids(0).is_empty(), "the messages opened");
    assert!(store.presences().is_empty(), "and the presences");
    (
        dir,
        store,
        mesh.join("messages"),
        claims.join("messages-own"),
    )
}

/// A worker machine's mesh as [`worker_store`] makes one, which no store has
/// opened yet: its folder, and the claims'. An answering end of a
/// build that keeps copies has answered on it, as its mark among the
/// claims says, so its folders are closed at their strictest.
fn unopened() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mesh = dir.path().join("mesh");
    fs::create_dir_all(&mesh).expect("the mesh");
    // Whatever this run's mask leaves a folder made anew.
    fs::set_permissions(&mesh, fs::Permissions::from_mode(0o755)).expect("its own");
    for shared in ["presence", "messages"] {
        fs::create_dir_all(mesh.join(shared)).expect("the folder");
        fs::set_permissions(mesh.join(shared), fs::Permissions::from_mode(0o770)).expect("shared");
    }
    let claims = dir.path().join("claims");
    fs::create_dir_all(&claims).expect("the claims");
    fs::set_permissions(&claims, fs::Permissions::from_mode(0o700)).expect("its own");
    fs::write(claims.join("ends.keep-copies"), "0").expect("its end's mark");
    (dir, mesh, claims)
}

/// Now, in milliseconds.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    i64::try_from(since.expect("after the epoch").as_millis()).expect("fits")
}

/// The id of a message `sender` sent `ago` milliseconds ago, `tail` its end.
fn sent_by(sender: &str, ago: i64, tail: &str) -> String {
    format!("{}-{sender}-1-{tail}", now() - ago)
}

/// What a message `id` from `from` says.
fn says(id: &str, from: &str, text: &str) -> Value {
    json!({"id": id, "from": from, "intent": "fyi", "text": text})
}

/// Lays `said` as the file of the message `id` in `folder`, staged and
/// renamed in, with no copy kept of it: as the node's account's own, the
/// way an end from before the copies writes one, or as `anothers`. A test
/// runs as one account, so another's is a file any may execute, which no
/// message is and a test's build reads so.
fn lay(folder: &Path, id: &str, said: &Value, anothers: bool) {
    lay_bytes(folder, id, said.to_string().as_bytes(), anothers);
}

/// Lays `bytes` as [`lay`] lays what a message says.
fn lay_bytes(folder: &Path, id: &str, bytes: &[u8], anothers: bool) {
    let staged = folder.join(format!(".{id}.json.tmp"));
    fs::write(&staged, bytes).expect("staged");
    let mode = if anothers { 0o645 } else { 0o644 };
    fs::set_permissions(&staged, fs::Permissions::from_mode(mode)).expect("its mode");
    fs::rename(&staged, folder.join(format!("{id}.json"))).expect("laid");
}

/// Lays `said` as the file `name` in `folder` with `mode`, staged and
/// renamed in: no bit of it that any may execute, so it is the node's
/// account's as a test's build reads one.
fn lay_as(folder: &Path, name: &str, said: &Value, mode: u32) {
    let staged = folder.join(format!(".{name}.tmp"));
    fs::write(&staged, said.to_string()).expect("staged");
    fs::set_permissions(&staged, fs::Permissions::from_mode(mode)).expect("its mode");
    fs::rename(&staged, folder.join(name)).expect("laid");
}

/// The folder of the day the message `id` says it was sent on, in
/// `messages`, made where it is missing: named from the id, as the node
/// names it, so a test that runs through midnight finds the same one.
fn day_folder(messages: &Path, id: &str) -> PathBuf {
    let at = crate::store::folders::sent_at(id).expect("a stamped id");
    let day = messages.join(crate::store::folders::day_of(at).expect("a day"));
    fs::create_dir_all(&day).expect("its day's folder");
    day
}

/// The mode of the file at `path`, its permission bits alone.
fn mode_of(path: &Path) -> u32 {
    let found = fs::metadata(path).expect("the file");
    found.permissions().mode() & 0o777
}

/// Says the presence of `session`, held here, answering to `address`.
fn hold_here(store: &Folders, session: &str, address: &str) {
    let body = json!({"session": session, "addresses": [address], "groups": [],
                      "state": "listening"});
    store.put_own_presence(session, &body).expect("held");
}

/// How many lines this thread's log holds that say `what`.
fn lines_saying(what: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|line| line.contains(what)).count()
}

/// What the node's account put is read from its copy, whatever a session
/// makes of the file every end reads: written over, or taken away.
#[test]
fn a_message_the_node_put_is_read_from_its_own_copy() {
    let (_dir, store, messages, own) = worker_store();
    let id = sent_by("OSPREY01", 1_000, "a1");
    let said = says(&id, "OSPREY01", "as it was said");
    assert!(store.put_message(&id, &said).expect("put"), "newly put");
    let file = format!("{id}.json");
    assert!(own.join(&file).is_file(), "a copy is kept of it");
    // Under the mask most runs have, this holds whatever mode the file
    // was opened with: `tests/masked.rs` takes the mask away, and is
    // the test that fails where a file is opened for more.
    assert_eq!(
        mode_of(&messages.join(&file)) & 0o533,
        0o400,
        "none but the node's account writes the file in place"
    );
    assert_eq!(
        lines_saying("other accounts may write in the messages' folder"),
        1,
        "and the log said the folder was found so, once"
    );

    lay(
        &messages,
        &id,
        &says(&id, "OSPREY01", "as a seat would have it"),
        true,
    );
    assert_eq!(
        store.message(&id),
        Some(said.clone()),
        "a file laid over it is never read"
    );
    assert!(
        !store.put_message(&id, &json!({})).expect("asked"),
        "said already, by its copy"
    );

    fs::remove_file(messages.join(&file)).expect("taken away");
    assert_eq!(
        store.message(&id),
        Some(said),
        "nor is it gone with its file"
    );
    assert_eq!(store.message_ids(0), [id], "and it is listed still");
}

/// No message says a session, which is how a file with no copy is known
/// from a presence or a holding given a message's name: so none is put
/// that says one.
#[test]
fn a_message_is_put_without_a_session_of_its_own() {
    let (_dir, store, _messages, _own) = worker_store();
    let id = sent_by("OSPREY01", 1_000, "b1");
    let mut said = says(&id, "OSPREY01", "word");
    said["session"] = json!("s-osprey");
    store.put_message(&id, &said).expect("put");
    let kept = store.message(&id).expect("kept");
    assert_eq!(kept.get("session"), None, "the word is left out");
    assert_eq!(
        kept.get("text"),
        Some(&json!("word")),
        "and the rest stands"
    );
}

/// An end from before the copies writes a message with none. It is the
/// node's account's own, so it is taken where it bears a message's mark,
/// its `id` the one its name is of and no `session`, and kept as a copy
/// from then on; any other file of that account's is none.
#[test]
fn a_file_of_the_nodes_account_with_no_copy_is_taken_by_its_mark() {
    let (_dir, store, messages, own) = worker_store();
    let (older, moved) = (
        sent_by("OSPREY01", 3_000, "c1"),
        sent_by("OSPREY01", 2_500, "c2"),
    );
    lay(
        &messages,
        &older,
        &says(&older, "OSPREY01", "from before"),
        false,
    );
    lay(
        &day_folder(&messages, &moved),
        &moved,
        &says(&moved, "OSPREY01", "moved since"),
        false,
    );
    for (id, text) in [(&older, "from before"), (&moved, "moved since")] {
        assert_eq!(store.message(id), Some(says(id, "OSPREY01", text)));
        assert!(
            own.join(format!("{id}.json")).is_file(),
            "kept as a copy once read"
        );
    }
    // Written in place since, as its mode may let a session: read once.
    lay(
        &messages,
        &older,
        &says(&older, "OSPREY01", "rewritten"),
        false,
    );
    assert_eq!(
        store.message(&older),
        Some(says(&older, "OSPREY01", "from before"))
    );
    assert!(
        !store.put_message(&older, &json!({})).expect("asked"),
        "said already"
    );

    // A presence of the account's, or another message, given the name.
    let renamed = sent_by("GULL0001", 2_000, "c3");
    lay(
        &messages,
        &renamed,
        &json!({"session": "s-gull", "id": renamed, "from": "GULL0001"}),
        false,
    );
    let another = sent_by("GULL0001", 1_500, "c4");
    lay(
        &messages,
        &another,
        &says(&older, "GULL0001", "another's words"),
        false,
    );
    assert_eq!(
        store.message(&renamed),
        None,
        "one that says a session is no message"
    );
    assert_eq!(
        store.message(&another),
        None,
        "nor is one that says it is another"
    );
    let listed = store.message_ids(0);
    assert!(
        !listed.contains(&renamed) && !listed.contains(&another),
        "neither is listed again"
    );
    assert_eq!(listed.len(), 2, "and the two taken are");
}

/// A file another account laid speaks only as a session held here: one
/// the node keeps its own copy of the presence of, with no machine to its
/// name. It is judged once, and what is taken is kept as a copy.
#[test]
fn a_message_another_account_laid_speaks_only_as_a_session_held_here() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let far = json!({"session": "s-tern", "addresses": ["TERN0001"], "groups": []});
    store
        .put_presence("s-tern", "tern", &far)
        .expect("carried in");
    // A presence with no copy vouches for nothing, though it is read.
    let presence = messages.parent().expect("the mesh").join("presence");
    lay(
        &presence,
        "s-heron",
        &json!({"session": "s-heron", "addresses": ["HERON001"]}),
        false,
    );

    let held = sent_by("OSPREY01", 9_000, "d1");
    lay(
        &messages,
        &held,
        &says(&held, "OSPREY01", "a hand's line"),
        true,
    );
    assert_eq!(
        store.message(&held),
        Some(says(&held, "OSPREY01", "a hand's line"))
    );
    assert!(own.join(format!("{held}.json")).is_file(), "kept as a copy");

    let none = sent_by("GULL0001", 8_000, "d2");
    lay(
        &messages,
        &none,
        &says(&none, "GULL0001", "as no session"),
        true,
    );
    let carried = sent_by("TERN0001", 7_000, "d3");
    lay(
        &messages,
        &carried,
        &says(&carried, "TERN0001", "as one elsewhere"),
        true,
    );
    let uncopied = sent_by("HERON001", 6_000, "d4");
    lay(
        &messages,
        &uncopied,
        &says(&uncopied, "HERON001", "as one with no copy"),
        true,
    );
    let sessioned = sent_by("OSPREY01", 5_000, "d5");
    let mut body = says(&sessioned, "OSPREY01", "says a session");
    body["session"] = json!("s-osprey");
    lay(&messages, &sessioned, &body, true);
    let misnamed = sent_by("GULL0001", 4_000, "d6");
    lay(
        &messages,
        &misnamed,
        &says(&misnamed, "OSPREY01", "under another's id"),
        true,
    );
    let anothers = sent_by("OSPREY01", 3_000, "d7");
    lay(
        &messages,
        &anothers,
        &says(&held, "OSPREY01", "says it is another"),
        true,
    );
    let refused = [&none, &carried, &uncopied, &sessioned, &misnamed, &anothers];
    for id in refused {
        assert_eq!(store.message(id), None, "{id} speaks as nobody held here");
        assert!(
            !own.join(format!("{id}.json")).exists(),
            "and no copy is kept of it"
        );
    }
    assert_eq!(
        store.message_ids(0),
        std::slice::from_ref(&held),
        "none of them is listed again"
    );
    assert_eq!(
        lines_saying("no session held here answers to"),
        1,
        "each kind said once"
    );

    // Judged once: what was refused stays so, and what was taken stands
    // though its session is let go and its file written over.
    hold_here(&store, "s-gull", "GULL0001");
    assert_eq!(store.message(&none), None, "one refused is not read again");
    store.remove_own_presence("s-osprey").expect("let go");
    lay(
        &messages,
        &held,
        &says(&held, "OSPREY01", "rewritten"),
        true,
    );
    assert_eq!(
        store.message(&held),
        Some(says(&held, "OSPREY01", "a hand's line"))
    );
}

/// The node's own word goes over a file laid under its id, which says
/// nothing of whether the message was said.
#[test]
fn a_message_is_put_over_a_file_laid_under_its_id() {
    let (_dir, store, messages, _own) = worker_store();
    let id = sent_by("GULL0001", 1_000, "e1");
    lay(&messages, &id, &says(&id, "GULL0001", "laid first"), true);
    assert_eq!(store.message(&id), None, "the laid file is none");
    let said = says(&id, "GULL0001", "the node's word");
    assert!(
        store.put_message(&id, &said).expect("put"),
        "not said already"
    );
    assert_eq!(store.message(&id), Some(said), "and read from then on");
    assert_eq!(store.message_ids(0), [id], "and listed");
}

/// A copy goes when its message is a week old, as the message does,
/// whether its file went with it or was taken away before.
#[test]
fn a_copy_is_let_go_once_its_message_is_a_week_old() {
    let (_dir, store, messages, own) = worker_store();
    let old = sent_by("OSPREY01", WEEK + 60_000, "f1");
    let orphan = sent_by("OSPREY01", WEEK + 30_000, "f2");
    let new = sent_by("OSPREY01", 1_000, "f3");
    for id in [&old, &orphan, &new] {
        store
            .put_message(id, &says(id, "OSPREY01", "word"))
            .expect("put");
    }
    fs::remove_file(messages.join(format!("{orphan}.json"))).expect("taken away");
    let copy = |id: &str| own.join(format!("{id}.json")).exists();
    assert!(
        copy(&old) && copy(&orphan) && copy(&new),
        "each has its copy"
    );
    store.tidy_messages(now()).expect("tidied");
    assert!(
        !messages.join(format!("{old}.json")).exists(),
        "the old message went"
    );
    assert!(!copy(&old) && !copy(&orphan), "and so did the old copies");
    assert!(copy(&new), "one within the week stays");
    assert_eq!(store.message_ids(0), [new], "which alone is listed");
}

/// A file that can't be read for what it is, too large or of two names
/// or no record at all, is refused as any other is: once, and not listed
/// again, so nothing reads it at every pass.
#[test]
fn a_file_that_reads_as_no_message_is_refused_once() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let large = sent_by("OSPREY01", 4_000, "g1");
    let mut padded = says(&large, "OSPREY01", "padded");
    padded["text"] = json!("x".repeat(9 << 20));
    lay(&messages, &large, &padded, true);
    let twice = sent_by("OSPREY01", 3_000, "g2");
    lay(
        &messages,
        &twice,
        &says(&twice, "OSPREY01", "of two names"),
        false,
    );
    fs::hard_link(
        messages.join(format!("{twice}.json")),
        messages.join("a-second-name"),
    )
    .expect("a second name");
    let torn = sent_by("OSPREY01", 2_000, "g3");
    lay_bytes(&messages, &torn, b"{\"id\": ", true);
    for id in [&large, &twice, &torn] {
        assert_eq!(store.message(id), None, "{id} is no message");
        assert!(
            !own.join(format!("{id}.json")).exists(),
            "and no copy is kept of it"
        );
    }
    assert_eq!(
        store.message_ids(0),
        Vec::<String>::new(),
        "none of them is listed again"
    );
    assert_eq!(
        lines_saying("it reads as no message"),
        1,
        "said once for the two that read as none"
    );
    assert_eq!(
        lines_saying("larger than a laid message may be"),
        1,
        "and the large one by its size, unread"
    );
}

/// The refused are remembered up to a bound, sixty-four in a test's
/// build, the first judged the first forgotten: a session laying files
/// without end costs the node a bounded memory, and one forgotten is
/// only judged again.
#[test]
fn the_refused_are_remembered_up_to_a_bound() {
    let (_dir, store, messages, _own) = worker_store();
    let ids: Vec<String> = (0..70)
        .map(|nth| sent_by("GULL0001", 100_000 - nth * 1_000, &format!("h{nth}")))
        .collect();
    for id in &ids {
        lay(&messages, id, &says(id, "GULL0001", "as nobody"), true);
        assert_eq!(store.message(id), None, "{id} speaks as nobody held here");
    }
    assert_eq!(
        store.message_ids(0),
        ids[..6],
        "the six judged first are forgotten, so they are listed again"
    );
    assert_eq!(store.message(&ids[0]), None, "and judged again, as before");
    assert_eq!(
        store.message_ids(0),
        ids[1..7],
        "which forgets the one judged next"
    );
    assert_eq!(
        lines_saying("no session held here answers to"),
        1,
        "said once, however many there are"
    );
    assert_eq!(
        lines_saying("so the first judged are forgotten"),
        1,
        "and that the bound was reached is said the once"
    );
}

/// Another account's file stamped past this node's clock is refused: a
/// copy goes by its message's stamp, so one from next year would be
/// kept a year. A minute ahead is a clock's drift, as a worker's node
/// allows a message said through its socket.
#[test]
fn a_file_stamped_past_the_nodes_clock_is_refused() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    // The minute is held to the millisecond against a fixed clock
    // elsewhere, so the one ahead stands ten minutes clear of it.
    let soon = sent_by("OSPREY01", -30_000, "i1");
    let ahead = sent_by("OSPREY01", -600_000, "i2");
    for id in [&soon, &ahead] {
        lay(&messages, id, &says(id, "OSPREY01", "word"), true);
    }
    assert_eq!(
        store.message(&soon),
        Some(says(&soon, "OSPREY01", "word")),
        "half a minute ahead is taken"
    );
    assert_eq!(store.message(&ahead), None, "ten minutes is not");
    assert!(
        !own.join(format!("{ahead}.json")).exists(),
        "so no copy is kept past its week by what a stamp says"
    );
    assert_eq!(lines_saying("stamped over a minute past"), 1, "and said");
}

/// Each new file is judged by the sessions held as it is first read: one
/// held since vouches for it, by an address or its id however cased, and
/// one let go vouches for none after.
#[test]
fn each_new_file_is_judged_by_who_is_held_as_it_is_read() {
    let (_dir, store, messages, _own) = worker_store();
    let laid_from = |sender: &str, from: &str, tail: &str| {
        let id = sent_by(sender, 1_000, tail);
        lay(&messages, &id, &says(&id, from, "word"), true);
        id
    };
    let before = laid_from("GULL0001", "GULL0001", "k1");
    assert_eq!(store.message(&before), None, "nobody held answers to it");
    hold_here(&store, "s-gull", "GULL0001");
    let presence = messages.parent().expect("the mesh").join("presence");
    // As for a message, `tests/masked.rs` is what fails where this is
    // opened for more.
    assert_eq!(
        mode_of(&presence.join("s-gull.json")) & 0o533,
        0o400,
        "a presence is written as a message is: none but its account writes it"
    );
    let addressed = laid_from("GULL0001", "gull0001", "k2");
    let by_session = laid_from("S-GULL", "s-gull", "k3");
    for id in [&addressed, &by_session] {
        assert!(
            store.message(id).is_some(),
            "{id} speaks as the session held since"
        );
    }
    store.remove_own_presence("s-gull").expect("let go");
    let after = laid_from("GULL0001", "GULL0001", "k4");
    assert_eq!(
        store.message(&after),
        None,
        "one let go vouches for none after"
    );
    assert!(
        store.message(&addressed).is_some(),
        "and what it vouched for stands"
    );
}

/// A file in its day's folder, where the mesh's tidy moves one, is
/// judged as one at the top is.
#[test]
fn a_file_in_its_days_folder_is_judged_as_one_at_the_top() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let held = sent_by("OSPREY01", 2_000, "l1");
    let unheld = sent_by("GULL0001", 1_000, "l2");
    for (id, from) in [(&held, "OSPREY01"), (&unheld, "GULL0001")] {
        let day = day_folder(&messages, id);
        lay(&day, id, &says(id, from, "moved since"), true);
    }
    assert_eq!(
        store.message(&held),
        Some(says(&held, "OSPREY01", "moved since"))
    );
    assert!(own.join(format!("{held}.json")).is_file(), "kept as a copy");
    assert_eq!(store.message(&unheld), None, "as nobody held here");
    assert_eq!(store.message_ids(0), [held], "which is not listed again");
}

/// A message an end from before the copies wrote, moved to its day's
/// folder since, is the one read, whatever another account lays under
/// its id at the top: the first file found is not the message where a
/// file of the node's account stands.
#[test]
fn the_accounts_own_file_in_its_day_stands_over_anothers_at_the_top() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("OSPREY01", 1_000, "m1");
    let nodes = says(&id, "OSPREY01", "the node's, moved since");
    lay(&day_folder(&messages, &id), &id, &nodes, false);
    lay(
        &messages,
        &id,
        &says(&id, "OSPREY01", "a seat's, laid since"),
        true,
    );
    assert_eq!(store.message(&id), Some(nodes), "the account's own is read");
    assert!(
        !store.put_message(&id, &json!({})).expect("asked"),
        "and it is said already"
    );
}

/// A refusal lasts only while no copy is kept: once another end of the
/// node's account takes or puts the message, it is read and listed.
#[test]
fn a_refusal_is_forgotten_once_a_copy_is_kept() {
    let (_dir, store, messages, own) = worker_store();
    let id = sent_by("GULL0001", 1_000, "n1");
    lay(&messages, &id, &says(&id, "GULL0001", "as nobody"), true);
    assert_eq!(store.message(&id), None, "refused");
    assert_eq!(store.message_ids(0), Vec::<String>::new(), "and unlisted");
    let kept = says(&id, "GULL0001", "as another end of the account kept it");
    fs::write(own.join(format!("{id}.json")), kept.to_string()).expect("kept");
    assert_eq!(
        store.message_ids(0),
        std::slice::from_ref(&id),
        "listed with its copy"
    );
    assert_eq!(store.message(&id), Some(kept), "and read from it");
}

/// A clock far ahead lets no copy go, as it lets no message go: with
/// no copy stamped within the week nothing says the clock is right.
#[test]
fn a_clock_far_ahead_lets_no_copy_go() {
    let (_dir, store, _messages, own) = worker_store();
    let id = sent_by("OSPREY01", 1_000, "o1");
    let said = says(&id, "OSPREY01", "word");
    store.put_message(&id, &said).expect("put");
    store.tidy_messages(now() + 2 * WEEK).expect("tidied");
    assert!(
        own.join(format!("{id}.json")).is_file(),
        "its copy stays through a tidy two weeks ahead"
    );
    assert_eq!(store.message(&id), Some(said), "and it is read still");
}

/// A cause of a refusal: the words the log says of it, the sender its
/// file's id names, and what the file of that id says.
type Cause = (&'static str, &'static str, fn(&str) -> Value);

/// Each cause is said for the first file refused for it, and for no
/// file after: the log names what to look for without a line a file.
#[test]
fn each_cause_of_a_refusal_is_said_once() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let causes: [Cause; 6] = [
        ("from nobody", "OSPREY01", |id| json!({"id": id})),
        ("a sender its id doesn't name", "GULL0001", |id| {
            says(id, "OSPREY01", "word")
        }),
        (
            "it says a session",
            "OSPREY01",
            |id| json!({"id": id, "from": "OSPREY01", "session": "s-osprey"}),
        ),
        ("it says it is another message", "OSPREY01", |_| {
            says("another", "OSPREY01", "word")
        }),
        ("no session held here answers", "GULL0001", |id| {
            says(id, "GULL0001", "word")
        }),
        ("it reads as no message", "OSPREY01", |_| json!(["none"])),
    ];
    for round in ["p", "q"] {
        for (nth, (words, sender, body)) in causes.iter().enumerate() {
            let id = sent_by(sender, 1_000, &format!("{round}{nth}"));
            lay(&messages, &id, &body(&id), true);
            assert_eq!(store.message(&id), None, "refused: {words}");
        }
    }
    for (words, _, _) in causes {
        assert_eq!(lines_saying(words), 1, "{words:?} is said once");
    }
}

/// The store in memory keeps a message as the folders do, less a
/// `session` of its own, so a node over either says the same record.
#[test]
fn a_message_kept_in_memory_says_no_session_either() {
    let store = crate::store::memory::Memory::default();
    let mut said = says("1-OSPREY01-1-r1", "OSPREY01", "word");
    said["session"] = json!("s-osprey");
    store.put_message("1-OSPREY01-1-r1", &said).expect("put");
    assert_eq!(
        store.message("1-OSPREY01-1-r1"),
        Some(says("1-OSPREY01-1-r1", "OSPREY01", "word")),
        "the word is left out, and the rest stands"
    );
}
