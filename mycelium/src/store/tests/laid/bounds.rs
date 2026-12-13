//! What bounds a file another account laid, past whom it speaks as, and
//! what becomes of the copies: the second council's findings on the
//! close (6 December 2026). A laid file is held to a stamp a tidy
//! reads, to a size, to its session's own quest where it invites and
//! to a name no session elsewhere has; one that can't be opened, kept
//! or judged is never taken; and the copies go hourly, with the folder
//! once it is the account's alone, and never for a file in a day's
//! folder that is not its own.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::store::folder::Folder;

/// Takes the hour between two lettings-go of the copies as passed.
pub(super) fn hour_passes(store: &Folders) {
    store.hour_passes();
}

/// Keeps `bytes` as the copy of `name` in a closed `folder`, and says
/// whether it kept them.
fn keep(folder: &Folder, name: &str, bytes: &[u8]) -> io::Result<bool> {
    folder.keep(name, bytes)
}

/// Says the presence of `session`, held here, answering to `address`
/// and working on `quest`.
fn hold_on_quest(store: &Folders, session: &str, address: &str, quest: &str) {
    let body = json!({"session": session, "addresses": [address], "groups": [],
                      "state": "listening", "quest": quest});
    store.put_own_presence(session, &body).expect("held");
}

/// The ids of the messages `watching` was told of since it was last
/// asked.
fn told_of(watching: &mut crate::store::Changes) -> Vec<String> {
    let mut ids = Vec::new();
    while let Ok(change) = watching.changes.try_recv() {
        if let crate::store::Change::Message(id) = change {
            ids.push(id);
        }
    }
    ids
}

/// Whether this test may open a file whatever its mode says, as root
/// may: a test of a file made unreadable proves nothing then, and says
/// so, since it ends green having asked nothing.
pub(super) fn opens_anything(dir: &Path) -> bool {
    let probe = dir.join("probe");
    fs::write(&probe, b"x").expect("a probe");
    fs::set_permissions(&probe, fs::Permissions::from_mode(0o000)).expect("closed");
    let opens = fs::read(&probe).is_ok();
    if opens {
        eprintln!("this account opens a file whatever its mode, so this test asked nothing");
    }
    opens
}

/// A copy goes by its message's stamp, so another account's file is
/// taken only where a tidy reads its stamp, and within the week: a
/// stamp of fewer digits would leave a copy that never goes, and one
/// over a week old a copy let go as it is kept.
#[test]
fn a_file_stamped_as_no_tidy_reads_or_over_a_week_ago_is_refused() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let short = "1-OSPREY01-1-q1".to_owned();
    // Each bound is held to the millisecond against a fixed clock
    // elsewhere, so these stand an hour clear of it.
    let stale = sent_by("OSPREY01", WEEK + 60_000, "q2");
    let within = sent_by("OSPREY01", WEEK - 60 * 60_000, "q3");
    for id in [&short, &stale, &within] {
        lay(&messages, id, &says(id, "OSPREY01", "word"), true);
    }
    for id in [&short, &stale] {
        assert_eq!(store.message(id), None, "{id} is stamped as no message is");
        assert!(
            !own.join(format!("{id}.json")).exists(),
            "and no copy is kept of it"
        );
    }
    assert!(
        store.message(&within).is_some(),
        "one within the week is taken"
    );
    assert_eq!(store.message_ids(0), [within], "which alone is listed");
    assert_eq!(lines_saying("no tidy reads the time of"), 1, "said");
    assert_eq!(lines_saying("stamped over a week before"), 1, "each");
}

/// A file its account made unreadable is mended by that account alone,
/// so it is refused as any other that reads as no message: once, and
/// not listed again.
#[test]
fn a_file_the_nodes_account_may_not_open_is_refused_once() {
    let (dir, store, messages, _own) = worker_store();
    if opens_anything(dir.path()) {
        return;
    }
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("OSPREY01", 1_000, "r1");
    lay(&messages, &id, &says(&id, "OSPREY01", "word"), true);
    let file = messages.join(format!("{id}.json"));
    fs::set_permissions(&file, fs::Permissions::from_mode(0o001)).expect("closed");
    assert_eq!(store.message(&id), None, "it can't be opened");
    assert_eq!(
        store.message_ids(0),
        Vec::<String>::new(),
        "and it is not listed again"
    );
    fs::set_permissions(&file, fs::Permissions::from_mode(0o645)).expect("opened");
    assert_eq!(store.message(&id), None, "judged once, it stays refused");
    assert_eq!(lines_saying("it reads as no message"), 1, "and said once");

    // One of the account's own that it may not open is held to the same.
    let own = sent_by("GULL0001", 500, "r2");
    lay(&messages, &own, &says(&own, "GULL0001", "word"), false);
    let file = messages.join(format!("{own}.json"));
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).expect("closed");
    assert_eq!(store.message(&own), None, "its own can't be opened either");
    assert_eq!(
        store.message_ids(0),
        Vec::<String>::new(),
        "and is not listed again"
    );
    assert_eq!(
        lines_saying("it reads as no message"),
        1,
        "counted with the first, and said no more within the hour"
    );
}

/// A copy is kept of each file taken, in the node's account's own
/// folder, so another account's file is taken only up to a size.
#[test]
fn a_laid_file_larger_than_a_line_may_be_is_refused() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let large = sent_by("OSPREY01", 2_000, "s1");
    let long = sent_by("OSPREY01", 1_000, "s2");
    lay(
        &messages,
        &large,
        &says(&large, "OSPREY01", &"x".repeat(300 * 1024)),
        true,
    );
    lay(
        &messages,
        &long,
        &says(&long, "OSPREY01", &"x".repeat(100 * 1024)),
        true,
    );
    assert_eq!(store.message(&large), None, "300 KiB is no line");
    assert!(
        !own.join(format!("{large}.json")).exists(),
        "and no copy is kept of it"
    );
    assert!(store.message(&long).is_some(), "100 KiB is taken");
    assert_eq!(lines_saying("larger than a laid message may be"), 1, "said");

    // The bound to the byte: 256 KiB is taken, and one more is not.
    let most = 256 * 1024;
    for (tail, over) in [("s3", 0), ("s4", 1)] {
        let id = sent_by("OSPREY01", 500, tail);
        let bare = says(&id, "OSPREY01", "").to_string().len();
        let said = says(&id, "OSPREY01", &"x".repeat(most + over - bare));
        assert_eq!(said.to_string().len(), most + over, "to the byte");
        lay(&messages, &id, &said, true);
        assert_eq!(store.message(&id).is_some(), over == 0, "{over} past");
    }
}

/// A worker's socket lets a session invite only to its own quest, and
/// a laid file is held to the same: by the quest its session's
/// presence names, so one that names none invites nowhere.
#[test]
fn a_laid_file_invites_only_to_its_sessions_own_quest() {
    let (_dir, store, messages, _own) = worker_store();
    hold_on_quest(&store, "s-osprey", "OSPREY01", "QEST-20260101-AB12CD");
    hold_here(&store, "s-gull", "GULL0001");
    let invites = |sender: &str, tail: &str, invite: Value| {
        let id = sent_by(sender, 1_000, tail);
        let mut said = says(&id, sender, "join us");
        said["invite"] = invite;
        lay(&messages, &id, &said, true);
        store.message(&id)
    };
    assert!(
        invites("OSPREY01", "t1", json!("#quest/ab12cd")).is_some(),
        "its own quest"
    );
    assert!(
        invites("OSPREY01", "t2", Value::Null).is_some(),
        "or nowhere"
    );
    let refused = [
        ("OSPREY01", "t3", json!("#quest/zz99zz"), "another quest"),
        ("OSPREY01", "t4", json!("#harness"), "a group of one part"),
        ("OSPREY01", "t5", json!(["#quest/ab12cd"]), "no words"),
        ("GULL0001", "t6", json!("#quest/ab12cd"), "with no quest"),
    ];
    for (sender, tail, invite, what) in refused {
        assert_eq!(invites(sender, tail, invite), None, "{what} is refused");
    }
    assert_eq!(
        lines_saying("invites to a group that is not"),
        1,
        "said once for them all"
    );
}

/// Two sessions held here may answer to one name a while, as one
/// started in another's place does until the first is let go. An
/// invite is taken to the quest either names, whichever presence is
/// read last.
#[test]
fn an_invite_is_taken_to_a_quest_either_session_of_its_senders_names() {
    let (_dir, store, messages, own) = worker_store();
    hold_on_quest(&store, "s-a", "OSPREY01", "QEST-20260101-AB12CD");
    // Read after it, by its name, and on no quest.
    hold_here(&store, "s-b", "OSPREY01");
    let id = sent_by("OSPREY01", 1_000, "y1");
    let mut said = says(&id, "OSPREY01", "join us");
    said["invite"] = json!("#quest/ab12cd");
    lay(&messages, &id, &said, true);
    assert_eq!(store.message(&id), Some(said), "to the first's quest");
    assert!(own.join(format!("{id}.json")).is_file(), "and kept");
}

/// A session elsewhere answers to 64 of the addresses it lists: the
/// first, and of the rest those it lists last, as a worker's gate
/// holds them (`forage::judged_by`). Until 11 December 2026 the
/// first 64 were read, so the newest of one that listed more spoke
/// for a session here that listed it too.
#[test]
fn a_name_a_session_elsewhere_lists_past_its_first_64_speaks_for_none_here() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "PAST0069");
    hold_here(&store, "s-wren", "PAST0000");
    let mut listed = vec!["TERN0001".to_owned()];
    listed.extend((0..70).map(|nth| format!("PAST{nth:04}")));
    let far = json!({"session": "s-tern", "addresses": listed, "groups": []});
    store
        .put_presence("s-tern", "tern", &far)
        .expect("carried in");
    let laid_from = |sender: &str, tail: &str| {
        let id = sent_by(sender, 1_000, tail);
        lay(&messages, &id, &says(&id, sender, "word"), true);
        store.message(&id)
    };

    assert_eq!(laid_from("PAST0069", "u1"), None, "the last it lists");
    assert!(
        laid_from("PAST0000", "u2").is_some(),
        "its oldest, past the 64 it answers to, is the session's here"
    );
}

/// A name a session held elsewhere answers to is no session's here to
/// speak as, as the home end of a link takes it, though a presence
/// here lists it too. And the sessions held are read again once a
/// presence changes under the name it had.
#[test]
fn a_name_a_session_elsewhere_answers_to_speaks_for_none_here() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "TERN0001");
    let far = json!({"session": "s-tern", "addresses": ["TERN0001"], "groups": []});
    store
        .put_presence("s-tern", "tern", &far)
        .expect("carried in");
    let laid_from = |sender: &str, tail: &str| {
        let id = sent_by(sender, 1_000, tail);
        lay(&messages, &id, &says(&id, sender, "word"), true);
        store.message(&id)
    };
    assert_eq!(laid_from("TERN0001", "u1"), None, "a name taken elsewhere");
    assert!(
        laid_from("S-OSPREY", "u2").is_some(),
        "its own id is its own still"
    );
    assert_eq!(
        lines_saying("a session held elsewhere answers to"),
        1,
        "said"
    );

    assert_eq!(laid_from("HERON01", "u3"), None, "nobody's yet");
    hold_here(&store, "s-osprey", "HERON01");
    assert!(
        laid_from("HERON01", "u4").is_some(),
        "its session's presence said again, under the name it had, vouches"
    );
}

/// An end that tidies nothing lets its copies go too: at most hourly,
/// as a message is put or one with no copy is taken.
#[test]
fn the_copies_a_week_old_are_let_go_hourly_as_messages_are_put_or_taken() {
    let (_dir, store, messages, own) = worker_store();
    let copy = |id: &str| own.join(format!("{id}.json")).exists();
    let put = |ago: i64, tail: &str| {
        let id = sent_by("OSPREY01", ago, tail);
        store
            .put_message(&id, &says(&id, "OSPREY01", "word"))
            .expect("put");
        id
    };
    let old = put(WEEK + 60_000, "v1");
    let new = put(2_000, "v2");
    assert!(
        copy(&old) && copy(&new),
        "within the hour of the first put, nothing is let go"
    );
    hour_passes(&store);
    let newer = put(1_000, "v3");
    assert!(!copy(&old), "an hour on, a put lets the old copy go");
    assert!(copy(&new) && copy(&newer), "and none within the week");

    // An end from before the copies wrote this one, over a week ago.
    let older = sent_by("OSPREY01", WEEK + 30_000, "v4");
    lay(&messages, &older, &says(&older, "OSPREY01", "word"), false);
    hour_passes(&store);
    assert!(store.message(&older).is_some(), "taken by its mark");
    assert!(!copy(&older), "and its copy, a week old, let go as it is");
}

/// A write staged among the copies that its writer never placed is let
/// go once it is an hour old, and no sooner: where it is a copy's
/// second name, the copy reads as none until it goes.
#[test]
fn a_write_left_staged_among_the_copies_goes_once_it_is_an_hour_old() {
    let (_dir, store, _messages, own) = worker_store();
    let id = sent_by("OSPREY01", 2_000, "w1");
    store
        .put_message(&id, &says(&id, "OSPREY01", "word"))
        .expect("put");
    let (left, fresh) = (
        own.join(".left.json.1.1.mycelium.tmp"),
        own.join(".fresh.json.1.2.mycelium.tmp"),
    );
    for staged in [&left, &fresh] {
        fs::write(staged, b"{").expect("staged");
    }
    let long_ago = SystemTime::now() - Duration::from_secs(2 * 60 * 60);
    let file = fs::File::options().write(true).open(&left).expect("opened");
    file.set_modified(long_ago).expect("aged");
    hour_passes(&store);
    let next = sent_by("OSPREY01", 1_000, "w2");
    store
        .put_message(&next, &says(&next, "OSPREY01", "word"))
        .expect("put");
    assert!(!left.exists(), "the one left hours ago is let go");
    assert!(
        fresh.exists(),
        "and one staged since is some writer's still"
    );
    assert!(own.join(format!("{id}.json")).is_file(), "as each copy is");
}

/// A message put again where an end from before the copies wrote it is
/// not new, at the top or in its day's folder, and its file is left as
/// that end wrote it.
#[test]
fn a_message_an_older_end_wrote_is_not_put_again() {
    let (_dir, store, messages, own) = worker_store();
    let (top, moved) = (
        sent_by("OSPREY01", 2_000, "x1"),
        sent_by("OSPREY01", 1_000, "x2"),
    );
    lay(
        &messages,
        &top,
        &says(&top, "OSPREY01", "as first said"),
        false,
    );
    lay(
        &day_folder(&messages, &moved),
        &moved,
        &says(&moved, "OSPREY01", "as first said"),
        false,
    );
    for id in [&top, &moved] {
        let again = says(id, "OSPREY01", "said again");
        assert!(!store.put_message(id, &again).expect("asked"), "not new");
        assert!(
            !own.join(format!("{id}.json")).exists(),
            "and nothing is kept of the second saying"
        );
        assert_eq!(
            store.message(id),
            Some(says(id, "OSPREY01", "as first said")),
            "the first stands"
        );
        assert!(own.join(format!("{id}.json")).is_file(), "kept once read");
    }
}

/// A file no copy can be kept of is not taken: taken with none, it
/// would be judged again at each read and could say something else
/// each time. It is left for the next ask, and said once.
/// Asked on a runtime: off Linux the store judges its sessions from
/// a task of the runtime it is asked in, so its changes can't be
/// asked for without one.
#[tokio::test]
async fn a_file_no_copy_can_be_kept_of_is_left_unread_until_one_can() {
    let (dir, store, messages, own) = worker_store();
    if opens_anything(dir.path()) {
        return;
    }
    hold_here(&store, "s-osprey", "OSPREY01");
    let first = sent_by("OSPREY01", 3_000, "y1");
    store
        .put_message(&first, &says(&first, "OSPREY01", "word"))
        .expect("put");
    let laid: Vec<String> = ["y2", "y3"]
        .iter()
        .map(|tail| sent_by("OSPREY01", 1_000, tail))
        .collect();
    for id in &laid {
        lay(&messages, id, &says(id, "OSPREY01", "a hand's line"), true);
    }
    fs::set_permissions(&own, fs::Permissions::from_mode(0o500)).expect("closed");
    let mut watching = store.changes().expect("watched");
    for id in &laid {
        assert_eq!(store.message(id), None, "no copy can be kept of {id}");
    }
    assert_eq!(lines_saying("couldn't keep a copy"), 1, "said once");
    assert_eq!(
        told_of(&mut watching),
        std::slice::from_ref(&laid[0]),
        "those watching are told of the first again as the next is asked"
    );
    hour_passes(&store);
    assert_eq!(store.message(&laid[0]), None, "nor an hour on");
    assert_eq!(
        told_of(&mut watching),
        std::slice::from_ref(&laid[1]),
        "and of the one left since, the minute past"
    );
    assert_eq!(
        lines_saying("couldn't keep a copy"),
        2,
        "said again by then"
    );
    fs::set_permissions(&own, fs::Permissions::from_mode(0o700)).expect("opened");
    for id in &laid {
        assert!(store.message(id).is_some(), "taken once one can");
        assert!(own.join(format!("{id}.json")).is_file(), "with its copy");
    }
}

/// A file that can't be judged because the presences can't be read is
/// left for the next ask, not refused: the fault says nothing of it.
/// Asked on a runtime: off Linux the store judges its sessions from
/// a task of the runtime it is asked in, so its changes can't be
/// asked for without one.
#[tokio::test]
async fn a_file_is_left_for_the_next_ask_while_the_presences_cant_be_read() {
    let (dir, store, messages, _own) = worker_store();
    if opens_anything(dir.path()) {
        return;
    }
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("OSPREY01", 1_000, "z1");
    lay(
        &messages,
        &id,
        &says(&id, "OSPREY01", "a hand's line"),
        true,
    );
    let presence = messages.parent().expect("the mesh").join("presence");
    let mut watching = store.changes().expect("watched");
    fs::set_permissions(&presence, fs::Permissions::from_mode(0o000)).expect("closed");
    assert_eq!(store.message(&id), None, "it can't be judged");
    assert_eq!(store.message(&id), None, "nor at the next ask");
    assert_eq!(
        told_of(&mut watching),
        std::slice::from_ref(&id),
        "which those watching are told to make, once within the minute"
    );
    let said = || lines_saying("couldn't read the presences held here");
    assert_eq!(said(), 1, "said once");
    hour_passes(&store);
    assert_eq!(store.message(&id), None, "nor an hour on");
    assert_eq!(said(), 2, "said again by then");
    fs::set_permissions(&presence, fs::Permissions::from_mode(0o770)).expect("opened");
    assert!(store.message(&id).is_some(), "taken once it can be");
}

/// A closed folder reads a message at the top or in its own day's
/// folder, so a file laid in another day's is none and is not listed.
#[test]
fn a_file_in_a_day_that_is_not_its_own_is_not_listed() {
    let (_dir, store, messages, _own) = worker_store();
    let id = sent_by("OSPREY01", 1_000, "aa1");
    let moved = sent_by("OSPREY01", 2_000, "aa2");
    let another = messages.join("2020-01-01");
    fs::create_dir_all(&another).expect("a day long gone");
    lay(&another, &id, &says(&id, "OSPREY01", "misfiled"), false);
    lay(
        &day_folder(&messages, &moved),
        &moved,
        &says(&moved, "OSPREY01", "moved since"),
        false,
    );
    assert_eq!(store.message(&id), None, "it is read as none");
    assert_eq!(
        store.message_ids(0),
        [moved],
        "and only its day's is listed"
    );
}

/// An answer to what was the whole machine's is refused where the
/// node's account vouches for the message answered: by its copy, or by
/// a file of its own from before the copies, at the top or in its day.
#[test]
fn a_laid_answer_to_what_was_the_whole_machines_is_refused() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let wide = |id: &str| {
        let mut said = says(id, "GULL0001", "to all here");
        said["to"] = json!(["#machine"]);
        said
    };
    let copied = sent_by("GULL0001", 9_000, "ac1");
    store.put_message(&copied, &wide(&copied)).expect("put");
    let uncopied = sent_by("GULL0001", 8_000, "ac2");
    lay(&messages, &uncopied, &wide(&uncopied), false);
    let moved = sent_by("GULL0001", 7_000, "ac3");
    lay(&day_folder(&messages, &moved), &moved, &wide(&moved), false);
    for (nth, answered) in [&copied, &uncopied, &moved].into_iter().enumerate() {
        let id = sent_by("OSPREY01", 1_000, &format!("ad{nth}"));
        let mut said = says(&id, "OSPREY01", "an answer");
        said["re"] = json!(answered);
        lay(&messages, &id, &said, true);
        assert_eq!(store.message(&id), None, "an answer to {answered}");
    }
    let plain = sent_by("OSPREY01", 500, "ad9");
    let mut said = says(&plain, "OSPREY01", "an answer");
    said["re"] = json!(sent_by("GULL0001", 6_000, "ac4"));
    lay(&messages, &plain, &said, true);
    assert!(
        store.message(&plain).is_some(),
        "an answer to one it holds none of is a worker's to say"
    );
    // Nor does it vouch for one another account laid, which stands
    // refused: judging the answer never judges what it answers.
    let sessions = sent_by("GULL0001", 5_000, "ac5");
    lay(&messages, &sessions, &wide(&sessions), true);
    let answer = sent_by("OSPREY01", 400, "ad8");
    let mut said = says(&answer, "OSPREY01", "an answer");
    said["re"] = json!(sessions);
    lay(&messages, &answer, &said, true);
    assert!(
        store.message(&answer).is_some(),
        "an answer to one another account laid is a worker's to say too"
    );
}

/// A copy that stands is this account's own word, or what it took
/// once, so one kept after it changes nothing and leaves no write
/// staged.
#[test]
fn a_copy_kept_already_is_left_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = dir.path().join("shared");
    fs::create_dir_all(&shared).expect("the folder");
    let own = Folder::own_at(&dir.path().join("own")).expect("its own");
    let folder = Folder::open(&shared, &[])
        .expect("opened")
        .closed_by(Arc::new(own), |_, _| true);
    assert!(keep(&folder, "a.json", b"first").expect("kept"), "kept");
    assert!(
        !keep(&folder, "a.json", b"second").expect("asked"),
        "one stands already"
    );
    assert_eq!(
        folder.kept("a.json").expect("read"),
        Some(b"first".to_vec()),
        "and is left as it was"
    );
    assert_eq!(folder.copies().expect("listed"), ["a.json"]);
    assert_eq!(
        fs::read_dir(dir.path().join("own"))
            .expect("listed")
            .count(),
        1,
        "with no write left staged beside it"
    );
}
