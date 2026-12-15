//! What a file's mode says of who wrote its words, and what becomes of
//! what a build from before left: the third council's findings on the
//! close and the ruling on them (6 December 2026). A file of the
//! account's that another account may write in place is no word of its
//! own; what a folder held before it was closed is taken as it stood
//! the once, so none goes unread, and nothing is taken later that
//! stood under another name then; the copies outlast the turn to a
//! folder of the account's alone; a holding of leases is held to the
//! same; and words a file holds already are not new when they are put.

use super::*;

/// What a presence of `session` says, answering to `address`.
fn present(session: &str, address: &str) -> Value {
    json!({"session": session, "addresses": [address], "groups": [],
           "state": "listening"})
}

/// The session of each presence `store` reads, in order.
fn sessions_of(store: &Folders) -> Vec<String> {
    let mut sessions: Vec<String> = (store.presences().into_iter())
        .map(|presence| presence.session)
        .collect();
    sessions.sort();
    sessions
}

/// A file of the node's account that its group or any other account
/// may write in place says nothing of who wrote its words: a session that
/// may write it gives it any, and a fresh name by a rename. So it is
/// none of the account's own, whatever sender it says, at the top or
/// in its day's folder; it is judged as a session's file is, so one that
/// speaks as a session held here is taken as that session's.
#[test]
fn a_file_the_accounts_group_may_write_is_not_taken_as_its_own() {
    let (_dir, store, messages, own) = worker_store();
    assert!(store.message_ids(0).is_empty(), "opened, holding nothing");
    let loose = [
        (sent_by("GULL0001", 3_000, "m1"), 0o660),
        (sent_by("GULL0001", 2_500, "m2"), 0o664),
        (sent_by("GULL0001", 2_000, "m3"), 0o646),
    ];
    for (at, (id, mode)) in loose.iter().enumerate() {
        let folder = if at == 1 {
            day_folder(&messages, id)
        } else {
            messages.clone()
        };
        let said = says(id, "GULL0001", "as a seat would have it");
        lay_as(&folder, &format!("{id}.json"), &said, *mode);
        assert_eq!(store.message(id), None, "{mode:o} is no word of its own");
        assert!(!own.join(format!("{id}.json")).exists(), "nor kept as one");
    }
    let tight = sent_by("GULL0001", 1_500, "m4");
    let said = says(&tight, "GULL0001", "from before the copies");
    lay_as(&messages, &format!("{tight}.json"), &said, 0o644);
    assert_eq!(
        store.message(&tight),
        Some(said),
        "one it alone may write is"
    );
    assert_eq!(store.message_ids(0), [tight], "which alone is listed");

    hold_here(&store, "s-osprey", "OSPREY01");
    let held = sent_by("OSPREY01", 1_000, "m5");
    let said = says(&held, "OSPREY01", "a hand's line");
    lay_as(&messages, &format!("{held}.json"), &said, 0o660);
    assert_eq!(
        store.message(&held),
        Some(said),
        "one that speaks as a session held here is taken as a seat's is"
    );
    assert_eq!(
        lines_saying("another account laid it or may write it in place, and no session"),
        1,
        "and the log's words for the first refused are true of the account's own"
    );
    assert_eq!(
        lines_saying("as an end of a build from before writes one"),
        1,
        "which it says the file is, once, so nobody looks for a seat"
    );
}

/// What an end from before writes once the stricter close stands, as
/// where a machine falls back to its image's build for a while. That
/// end runs as the node's account and writes each line home relays
/// for its group to write, keeping no copy, and nothing in the folder
/// tells such a file from one a session wrote in place. So a line from a
/// sender held elsewhere is left unread and out of the listing, so
/// home sends it again, and the log says what wrote it. Where no end
/// of a build that keeps copies has answered, its twin in `marks.rs`
/// holds: the line is read.
#[test]
fn a_line_an_end_from_before_relays_after_the_first_opening_is_left_unread() {
    let (_dir, store, messages, own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("HERON001", 2_000, "r1");
    let said = says(&id, "HERON001", "a line home relays to a seat here");
    lay_as(&messages, &format!("{id}.json"), &said, 0o660);
    assert_eq!(store.message(&id), None, "no seat here is told of it");
    assert!(!own.join(format!("{id}.json")).exists(), "nor is it kept");
    assert!(store.message_ids(0).is_empty(), "and no listing names it");
    assert_eq!(
        lines_saying("and no session held here answers to its sender"),
        1,
        "the log says why it is left"
    );
    assert_eq!(
        lines_saying("as an end of a build from before writes one"),
        1,
        "and what wrote it, so the end is started again on this build"
    );
}

/// A presence is held to the same: one of the account's that another
/// may write in place is not read, where one it alone may write is.
#[test]
fn a_presence_the_accounts_group_may_write_is_not_read_as_its_own() {
    let (dir, store, _messages, _own) = worker_store();
    let presence = dir.path().join("mesh").join("presence");
    assert!(sessions_of(&store).is_empty(), "opened, holding nothing");
    lay_as(
        &presence,
        "s-gull.json",
        &present("s-gull", "GULL0001"),
        0o660,
    );
    lay_as(
        &presence,
        "s-skua.json",
        &present("s-skua", "SKUA0001"),
        0o646,
    );
    lay_as(
        &presence,
        "s-tern.json",
        &present("s-tern", "TERN0001"),
        0o644,
    );
    assert_eq!(
        sessions_of(&store),
        ["s-tern"],
        "only the one no other account may write in place"
    );
    assert_eq!(
        lines_saying("nor a file of its account's alone to write that says what a presence"),
        1,
        "and the log's words are true of a file of the account's own"
    );
}

/// Until its folder was closed every message standing was read as it
/// stood, whoever laid it, and a build from before wrote each file for
/// its group to write. At the account's first opening on a build that
/// asks more of a file, a copy is kept of each message that stands, at
/// the top or in its own day's folder, so each is read as it stood
/// then whatever is written to its file since; and each presence of
/// the account's own is made its alone to write. None a machine holds
/// goes unread.
#[test]
fn what_stood_before_the_first_start_is_read_after_it() {
    let (dir, mesh, claims) = unopened();
    let (messages, presence) = (mesh.join("messages"), mesh.join("presence"));
    let top = sent_by("GULL0001", 3_000, "n1");
    let moved = sent_by("GULL0001", 2_000, "n2");
    let sessions = sent_by("TERN0001", 1_000, "n3");
    let day = day_folder(&messages, &moved);
    let file = |id: &str| format!("{id}.json");
    let stood = [
        (&top, &messages, "GULL0001", 0o660),
        (&moved, &day, "GULL0001", 0o664),
        // A line a session let go since laid for itself.
        (&sessions, &messages, "TERN0001", 0o675),
    ];
    for (id, folder, from, mode) in stood {
        lay_as(folder, &file(id), &says(id, from, "held"), mode);
    }
    lay_as(
        &presence,
        "s-gull.json",
        &present("s-gull", "GULL0001"),
        0o660,
    );

    let store = Folders::open(&mesh, &claims).expect("the folders open");
    assert_eq!(sessions_of(&store), ["s-gull"], "its presences are read");
    assert_eq!(mode_of(&presence.join("s-gull.json")), 0o640);
    assert_eq!(store.message_ids(0).len(), 3, "and its messages listed");
    for (id, folder, from, mode) in stood {
        let kept = claims.join("messages-own").join(file(id));
        assert!(kept.is_file(), "a copy is kept of {id} as it is opened");
        assert_eq!(mode_of(&folder.join(file(id))), mode, "its file left");
        // What is written to the file since, by a name or through what
        // was held open, changes nothing read.
        fs::write(folder.join(file(id)), says(id, from, "since").to_string()).expect("written");
        assert_eq!(
            store.message(id),
            Some(says(id, from, "held")),
            "what the room held is read as it stood"
        );
    }
    assert_eq!(
        lines_saying("kept a copy of 2 of the messages this node's account laid"),
        1,
        "the account's own are said once, with how many"
    );
    assert_eq!(
        lines_saying("kept a copy of 1 of the messages other accounts laid"),
        1,
        "and other accounts' apart"
    );
    assert_eq!(
        lines_saying("leave to write from 1 of the files"),
        1,
        "and the presences"
    );
    drop(dir);
}

/// Only what stood as a message then is taken: a file of the account's
/// that its group may write, standing under another name, in a folder
/// that is no day's, in a day that is not its own or stamped ahead of
/// the clock, is one another account may give any words and bring in
/// under their id whenever it likes. Each is left as it is, and judged
/// as any file laid is once it stands as a message.
#[test]
fn what_stood_as_no_message_at_the_first_start_is_none_brought_in_after() {
    let (dir, mesh, claims) = unopened();
    let (messages, presence) = (mesh.join("messages"), mesh.join("presence"));
    let file = |id: &str| format!("{id}.json");
    let ids: Vec<String> = ["v1", "v2", "v3"]
        .iter()
        .map(|tail| sent_by("GULL0001", 2_000, tail))
        .collect();
    let ahead = sent_by("GULL0001", -600_000, "v4");
    let hoard = messages.join("hoard");
    let other_day = messages.join("2020-01-01");
    for folder in [&hoard, &other_day] {
        fs::create_dir_all(folder).expect("a folder");
    }
    let said = |id: &str| says(id, "GULL0001", "as a seat would have it");
    lay_as(&messages, "parked.json", &said(&ids[0]), 0o660);
    lay_as(&hoard, &file(&ids[1]), &said(&ids[1]), 0o660);
    lay_as(&other_day, &file(&ids[2]), &said(&ids[2]), 0o660);
    lay_as(&messages, &file(&ahead), &said(&ahead), 0o660);
    lay_as(
        &presence,
        "parked.json",
        &present("s-gull", "GULL0001"),
        0o660,
    );

    let store = Folders::open(&mesh, &claims).expect("the folders open");
    assert!(sessions_of(&store).is_empty(), "the presences opened");
    assert!(
        store.message_ids(0).is_empty(),
        "and the messages: what others may write in place is in no listing"
    );
    fs::rename(messages.join("parked.json"), messages.join(file(&ids[0]))).expect("named");
    fs::rename(hoard.join(file(&ids[1])), messages.join(file(&ids[1]))).expect("named");
    let day = day_folder(&messages, &ids[2]);
    fs::rename(other_day.join(file(&ids[2])), day.join(file(&ids[2]))).expect("named");
    fs::rename(presence.join("parked.json"), presence.join("s-gull.json")).expect("named");
    for id in ids.iter().chain([&ahead]) {
        assert_eq!(store.message(id), None, "{id} is none of its own");
        let kept = claims.join("messages-own").join(file(id));
        assert!(!kept.exists(), "and no copy was kept of it");
    }
    assert!(sessions_of(&store).is_empty(), "nor is the presence read");
    assert_eq!(
        mode_of(&presence.join("s-gull.json")),
        0o660,
        "which was left as it was laid"
    );
    assert_eq!(lines_saying("kept a copy of"), 0, "nothing was taken");
    assert_eq!(
        lines_saying("took other accounts' leave"),
        0,
        "or tightened"
    );
    drop(dir);
}

/// It is marked before anything is taken and done the once, however it
/// went: where the mark can't be written nothing is taken, so what
/// stands is judged as any file laid is, and a start that can write it
/// takes what stands then.
#[test]
fn a_first_start_that_cant_mark_itself_takes_nothing_until_one_can() {
    let (dir, mesh, claims) = unopened();
    if bounds::opens_anything(dir.path()) {
        return;
    }
    let messages = mesh.join("messages");
    let id = sent_by("GULL0001", 2_000, "w1");
    let file = format!("{id}.json");
    lay_as(&messages, &file, &says(&id, "GULL0001", "held"), 0o660);
    for own in ["messages-own", "presence-own"] {
        fs::create_dir_all(claims.join(own)).expect("its own");
        fs::set_permissions(claims.join(own), fs::Permissions::from_mode(0o700)).expect("alone");
    }
    fs::set_permissions(&claims, fs::Permissions::from_mode(0o500)).expect("read only");
    {
        let first = Folders::open(&mesh, &claims).expect("the folders open");
        assert_eq!(first.message(&id), None, "nothing is taken unmarked");
        assert!(!claims.join("messages-own").join(&file).exists());
        assert_eq!(
            lines_saying("couldn't mark what other accounts laid in the message folder"),
            1,
            "and the log says why"
        );
        assert_eq!(
            lines_saying("couldn't mark the message folder as first opened"),
            0,
            "the account's own waits with theirs, untried"
        );
    }
    fs::set_permissions(&claims, fs::Permissions::from_mode(0o700)).expect("its own");
    {
        let second = Folders::open(&mesh, &claims).expect("the folders open");
        assert_eq!(
            second.message(&id),
            Some(says(&id, "GULL0001", "held")),
            "a start that can mark itself takes what stands"
        );
        let mark = fs::read(claims.join("messages.first-closed")).expect("marked");
        let mark: Value = serde_json::from_slice(&mark).expect("a record");
        assert!(mark.get("done").is_some(), "and marked done once it is");
    }
    // Marked, it is found so whether or not the claims can be written.
    fs::set_permissions(&claims, fs::Permissions::from_mode(0o500)).expect("read only");
    let third = Folders::open(&mesh, &claims).expect("the folders open");
    assert!(third.message(&id).is_some(), "read from its copy");
    fs::set_permissions(&claims, fs::Permissions::from_mode(0o700)).expect("its own");
    assert_eq!(
        lines_saying("couldn't mark what other accounts laid in the message folder"),
        1,
        "a start that finds theirs marked says nothing of marking it"
    );
    assert_eq!(
        lines_saying("couldn't mark the message folder as first opened"),
        0,
        "nor the account's own"
    );
    drop(dir);
}

/// A first opening marks when it began before it takes anything, and
/// that it is done after. One begun over ten minutes ago and never
/// done was cut short: a later start says so once and takes nothing,
/// since a file found now may have been laid since; one begun within
/// them may be under way in another process still, and is left
/// unsaid.
#[test]
fn a_first_start_cut_short_is_said_once_by_a_later_one_and_takes_nothing() {
    let (dir, mesh, claims) = unopened();
    let id = sent_by("GULL0001", 2_000, "ct1");
    let file = format!("{id}.json");
    let held = says(&id, "GULL0001", "held");
    lay_as(&mesh.join("messages"), &file, &held, 0o660);
    let mark = claims.join("messages.first-closed");
    let began = |ago: i64| json!({"began": now() - ago}).to_string();
    let cut = || lines_saying("was cut short before it was done");
    fs::write(&mark, began(60_000)).expect("begun a minute ago");
    {
        let beside = Folders::open(&mesh, &claims).expect("the folders open");
        assert_eq!(beside.message(&id), None, "nothing is taken twice");
        assert_eq!(cut(), 0, "one that may be under way still is left unsaid");
    }
    fs::write(&mark, began(11 * 60_000)).expect("begun long ago");
    for _ in 0..2 {
        let later = Folders::open(&mesh, &claims).expect("the folders open");
        assert_eq!(later.message(&id), None, "nor by a later start");
        assert!(!claims.join("messages-own").join(&file).exists());
    }
    assert_eq!(cut(), 1, "said by the start that finds it, the once");
    let marked: Value =
        serde_json::from_slice(&fs::read(&mark).expect("marked")).expect("a record");
    assert!(marked.get("cut").is_some(), "and marked as said");
    drop(dir);
}

/// It is done the once: a file found for its group to write at any
/// later start is one another account may have written since, and is
/// none of the account's own.
#[test]
fn a_second_start_takes_no_leave_from_a_file_laid_since() {
    let (dir, mesh, claims) = unopened();
    let (messages, presence) = (mesh.join("messages"), mesh.join("presence"));
    {
        let first = Folders::open(&mesh, &claims).expect("the folders open");
        assert!(first.message_ids(0).is_empty(), "the messages opened");
        assert!(sessions_of(&first).is_empty(), "and the presences");
    }
    let since = sent_by("GULL0001", 1_000, "p1");
    let file = format!("{since}.json");
    lay_as(&messages, &file, &says(&since, "GULL0001", "since"), 0o664);
    lay_as(
        &presence,
        "s-gull.json",
        &present("s-gull", "GULL0001"),
        0o660,
    );

    let second = Folders::open(&mesh, &claims).expect("the folders open");
    assert_eq!(second.message(&since), None, "none of its own");
    assert!(sessions_of(&second).is_empty(), "nor is the presence");
    assert!(
        !claims.join("messages-own").join(&file).exists(),
        "no copy is kept of it"
    );
    assert_eq!(mode_of(&presence.join("s-gull.json")), 0o660, "left so");
    assert_eq!(lines_saying("kept a copy of"), 0, "nothing said");
    assert_eq!(
        lines_saying("took other accounts' leave"),
        0,
        "of either folder"
    );
    drop(dir);
}

/// A holding of leases is closed as a presence is. One of the account's
/// that its group may write is none of its own, as a session may have
/// given it any words; and one that stood so when the folder was first
/// opened closed is made the account's alone to write, so no holding
/// a build from before wrote is lost.
#[test]
fn a_holding_its_group_may_write_is_read_only_where_it_stood_at_the_first_start() {
    let (dir, mesh, claims) = unopened();
    let leases = mesh.join("leases");
    fs::create_dir_all(&leases).expect("the folder");
    fs::set_permissions(&leases, fs::Permissions::from_mode(0o770)).expect("shared");
    let holding = |session: &str| {
        let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
        json!({"session": session, "leases": [change]})
    };
    lay_as(&leases, "s-before.json", &holding("s-before"), 0o660);

    let store = Folders::open(&mesh, &claims).expect("the folders open");
    assert_eq!(
        store.holdings(),
        [holding("s-before")],
        "what stood at the first start is read"
    );
    assert_eq!(
        mode_of(&leases.join("s-before.json")),
        0o640,
        "and made the account's alone to write"
    );
    lay_as(&leases, "s-since.json", &holding("s-since"), 0o660);
    assert_eq!(
        store.holdings(),
        [holding("s-before")],
        "one found so since is none of its own"
    );
    assert_eq!(mode_of(&leases.join("s-since.json")), 0o660, "and is left");
    assert_eq!(
        lines_saying("may be written in place by another account"),
        1,
        "which the log says of it"
    );
    drop(dir);
}

/// Words a file holds already are not new when they are put: a message
/// a machine held before its folder was closed, refused there since and
/// sent again by a far end, is vouched for from then on and wakes
/// nobody a second time. Other words under the id are new, and are
/// written over what was laid.
#[test]
fn a_message_put_in_the_words_a_file_holds_already_is_not_new() {
    let (_dir, store, messages, own) = worker_store();
    let top = sent_by("GULL0001", 3_000, "s1");
    let moved = sent_by("GULL0001", 2_000, "s2");
    let other = sent_by("GULL0001", 1_000, "s3");
    let held = |id: &str| says(id, "GULL0001", "held before the close");
    // An end from before wrote a far end's `session` at the top as it
    // came, which no put says since: the words are the same but for it.
    let mut with_session = held(&top);
    with_session["session"] = json!("s-gull");
    lay(&messages, &top, &with_session, true);
    lay(&day_folder(&messages, &moved), &moved, &held(&moved), true);
    lay(
        &messages,
        &other,
        &says(&other, "GULL0001", "a seat's"),
        true,
    );
    for id in [&top, &moved] {
        assert_eq!(
            store.message(id),
            None,
            "refused, from no session held here"
        );
        assert!(
            !store.put_message(id, &held(id)).expect("put"),
            "the words its file holds are not new"
        );
        assert_eq!(store.message(id), Some(held(id)), "and are vouched for now");
        assert!(own.join(format!("{id}.json")).is_file(), "by a copy");
    }
    let sent = says(&other, "GULL0001", "the far end's");
    assert!(
        store.put_message(&other, &sent).expect("put"),
        "other words under the id are new"
    );
    assert_eq!(store.message(&other), Some(sent), "and are what is read");
    let mut listed = store.message_ids(0);
    listed.sort();
    assert_eq!(listed, [top, moved, other], "each is listed once");
}

/// The copies outlast the turn to a folder of the account's alone: a
/// message a copy is kept of is read from it still, so a file laid
/// over it while others might write there is never read as it; a file
/// with no copy is read as it stands; and the copies go by their week,
/// as messages newer than they are stand in the folder.
#[test]
fn a_copy_is_read_while_it_stands_once_the_folder_is_the_accounts_alone() {
    let (_dir, store, messages, own) = worker_store();
    let old = sent_by("OSPREY01", WEEK + 60_000, "t1");
    let new = sent_by("OSPREY01", 2_000, "t2");
    let bare = sent_by("GULL0001", 1_000, "t3");
    for id in [&old, &new] {
        store
            .put_message(id, &says(id, "OSPREY01", "as it was said"))
            .expect("put");
        lay(&messages, id, &says(id, "OSPREY01", "laid over it"), true);
    }
    lay(&messages, &bare, &says(&bare, "GULL0001", "a seat's"), true);
    assert_eq!(store.message(&bare), None, "refused while others may write");

    fs::set_permissions(&messages, fs::Permissions::from_mode(0o700)).expect("its own");
    for id in [&old, &new] {
        assert_eq!(
            store.message(id),
            Some(says(id, "OSPREY01", "as it was said")),
            "read from its copy, not from what was laid over it"
        );
        assert!(own.join(format!("{id}.json")).is_file(), "which stands");
    }
    // One whose file was taken away while others might write there is
    // said already by its copy alone.
    fs::remove_file(messages.join(format!("{new}.json"))).expect("taken away");
    for id in [&old, &new] {
        assert!(
            !store.put_message(id, &json!({})).expect("asked"),
            "and is said already"
        );
    }
    assert_eq!(
        store.message(&new),
        Some(says(&new, "OSPREY01", "as it was said")),
        "and read by it"
    );
    assert_eq!(
        store.message(&bare),
        Some(says(&bare, "GULL0001", "a seat's")),
        "a file with no copy is read as it stands"
    );

    bounds::hour_passes(&store);
    assert_eq!(
        store.message(&old),
        Some(says(&old, "OSPREY01", "laid over it")),
        "a week on its copy is gone, and its file read as it stands"
    );
    assert!(
        !own.join(format!("{old}.json")).exists(),
        "let go by its week"
    );
    assert!(own.join(format!("{new}.json")).is_file(), "and no sooner");
}
