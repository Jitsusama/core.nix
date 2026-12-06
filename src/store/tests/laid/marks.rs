//! Where the close is at its strictest: only on a machine where an
//! answering end of a build that keeps copies has answered, as its
//! mark among the claims says (the owner's ruling of 6 December 2026
//! on the third round). An end from before runs as the node's account
//! and writes each line a far machine sends for its group to write,
//! with no copy, so until the mark stands such a file is the
//! account's own still, and only what other accounts laid before
//! their files were judged is taken as it stood. A store turns the
//! stricter rule on as the mark is laid, with no start; and what an
//! end from before writes after it is judged as it is listed, left
//! out where it is left unread, and written over with a copy when it
//! is sent again, waking nobody a second time.

use super::*;

/// The mark's name among the claims.
const MARK: &str = "ends.keep-copies";

/// A worker machine's mesh as [`unopened`] makes one, where no
/// answering end of a build that keeps copies has answered yet.
fn unmarked() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let (dir, mesh, claims) = unopened();
    fs::remove_file(claims.join(MARK)).expect("no mark");
    (dir, mesh, claims)
}

/// An end of a build that keeps copies answers a link on the machine
/// whose `mesh` and `claims` these are, in a process of its own: the
/// one place these tests say it, so they stand on the code from
/// before an end said so.
fn end_answers(mesh: &Path, claims: &Path) -> std::io::Result<()> {
    Folders::open(mesh, claims)?.keeps_copies()
}

/// The name of the file of the message `id`.
fn file(id: &str) -> String {
    format!("{id}.json")
}

/// The same end, and the store it serves with: whether it laid its
/// mark, beside the store that asked to. Where the test needs to read
/// through the end's own store, or to see what it says.
fn end_serves(mesh: &Path, claims: &Path) -> (Folders, std::io::Result<()>) {
    let laid = end_answers(mesh, claims);
    let store = Folders::open(mesh, claims).expect("the end's folders open");
    (store, laid)
}

/// What the marker `name` among `claims` says.
fn marker(claims: &Path, name: &str) -> Value {
    let marked = fs::read(claims.join(name)).expect("the marker");
    serde_json::from_slice(&marked).expect("a record")
}

/// A line home relays for HERON001, held elsewhere, under the id
/// that ends `tail`, laid in `messages` as an end from before writes
/// it: the id, and what it says.
fn relayed(messages: &Path, tail: &str) -> (String, Value) {
    let id = sent_by("HERON001", 2_000, tail);
    let said = says(&id, "HERON001", "a line home relays");
    lay_as(messages, &file(&id), &said, 0o660);
    (id, said)
}

/// The twin of the pin beside it in `modes.rs`, for a room made
/// before its answering end followed what the node took: no end of a
/// build that keeps copies answers there, so no mark stands, and a
/// line that end relays from a sender held elsewhere is read and
/// listed as it was before the stricter rule. Another account's file
/// is judged as ever, the store lays no mark of its own, and the log
/// says the stricter close is off.
#[test]
fn with_no_mark_a_line_an_end_from_before_relays_is_read() {
    let (_dir, mesh, claims) = unmarked();
    let messages = mesh.join("messages");
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("HERON001", 2_000, "u1");
    let said = says(&id, "HERON001", "a line home relays to a seat here");
    lay_as(&messages, &file(&id), &said, 0o660);
    assert_eq!(store.message(&id), Some(said), "a seat here is told of it");
    let forged = sent_by("HERON001", 1_000, "u2");
    let as_far = says(&forged, "HERON001", "as a cell held elsewhere");
    lay(&messages, &forged, &as_far, true);
    assert_eq!(store.message(&forged), None, "another account's is judged");
    assert_eq!(store.message_ids(0), [id], "and the line is listed");
    assert!(!claims.join(MARK).exists(), "a store lays no mark itself");
    assert!(
        !claims.join("messages.first-closed").exists(),
        "and takes nothing of the account's own as it stood"
    );
    assert_eq!(
        lines_saying("the stricter close is off here"),
        1,
        "the log says the stricter close is off, the once"
    );
    bounds::hour_passes(&store);
    assert_eq!(store.message_ids(0).len(), 1, "an hour on it is listed");
    assert_eq!(
        lines_saying("is read as its own, said at most hourly"),
        2,
        "and the log says so again, and nothing of what stood"
    );
}

/// A presence and a holding are held to the same: with no mark, one
/// an end from before writes for its group to write is read as the
/// account's own, and nothing that stands is made its alone to write.
#[test]
fn with_no_mark_a_presence_and_a_holding_an_end_from_before_writes_are_read() {
    let (_dir, mesh, claims) = unmarked();
    let leases = mesh.join("leases");
    fs::create_dir_all(&leases).expect("the folder");
    fs::set_permissions(&leases, fs::Permissions::from_mode(0o770)).expect("shared");
    let present = json!({"session": "s-heron", "addresses": ["HERON001"],
                         "groups": [], "state": "listening"});
    lay_as(&mesh.join("presence"), "s-heron.json", &present, 0o660);
    let change = json!({"kind": "change", "subject": "core.nix:flake.nix"});
    let holding = json!({"session": "s-heron", "leases": [change]});
    lay_as(&leases, "s-heron.json", &holding, 0o660);
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    let sessions = store.presences().into_iter();
    let sessions: Vec<String> = sessions.map(|presence| presence.session).collect();
    assert_eq!(sessions, ["s-heron"], "the presence is read");
    assert_eq!(store.holdings(), [holding], "and the holding");
    for folder in [&mesh.join("presence"), &leases] {
        let left = mode_of(&folder.join("s-heron.json"));
        assert_eq!(left, 0o660, "what stood is left as it was written");
    }
    for kind in ["presence", "leases"] {
        let marker = claims.join(format!("{kind}.first-closed"));
        assert!(!marker.exists(), "{kind}: nothing is taken as it stood");
    }
    assert_eq!(
        lines_saying("the stricter close is off here"),
        1,
        "and the log says the stricter close is off"
    );
}

/// What other accounts laid before their files were judged is taken
/// as it stood where no mark stands too, the once: on a room whose
/// answering end is of a build from before, no opening at the
/// strictest ever comes, and a line a session let go since laid for
/// itself would be left unread there for good.
#[test]
fn with_no_mark_what_other_accounts_laid_before_is_read_as_it_stood() {
    let (_dir, mesh, claims) = unmarked();
    let messages = mesh.join("messages");
    let gone = sent_by("TERN0001", 3_000, "g1");
    let said = says(&gone, "TERN0001", "a line of a seat let go since");
    lay(&day_folder(&messages, &gone), &gone, &said, true);
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    assert_eq!(store.message(&gone), Some(said), "read as it stood");
    assert!(
        claims.join("messages-own").join(file(&gone)).is_file(),
        "from a copy kept as the folder was first opened"
    );
    let since = sent_by("TERN0001", 1_000, "g2");
    lay(&messages, &since, &says(&since, "TERN0001", "since"), true);
    let again = Folders::open(&mesh, &claims).expect("a later start");
    assert_eq!(again.message(&since), None, "one laid since is judged");
    assert_eq!(again.message_ids(0), [gone], "at a later start too");
    assert_eq!(
        lines_saying("taking what other accounts laid in the message folder"),
        1,
        "and it is said the once"
    );
}

/// The stricter rule comes on as the mark is laid, in a store that
/// stands already, with no start. What an end from before wrote until
/// then is taken as it stood, by a copy; what another account laid
/// meanwhile was judged, so it is not taken after all; and a file of
/// the account's own that others may write, laid after, is left
/// unread.
#[test]
fn a_store_turns_the_stricter_close_on_as_the_mark_is_laid() {
    let (_dir, mesh, claims) = unmarked();
    let (messages, own) = (mesh.join("messages"), claims.join("messages-own"));
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    hold_here(&store, "s-osprey", "OSPREY01");
    let lines = ["t1", "t2", "t3", "t4"].map(|tail| sent_by("HERON001", 2_000, tail));
    let [read, stood, forged, after] = &lines;
    let said = |id: &str| says(id, "HERON001", "a line home relays");
    lay_as(&messages, &file(read), &said(read), 0o660);
    assert_eq!(store.message(read), Some(said(read)), "read with no mark");
    lay_as(&messages, &file(stood), &said(stood), 0o660);
    lay(&messages, forged, &said(forged), true);
    assert_eq!(store.message(forged), None, "another account's is refused");

    end_answers(&mesh, &claims).expect("an end of this build answers");
    assert!(claims.join(MARK).is_file(), "and lays its mark");
    // Before the store that stands looks again: the end took it.
    for id in [read, stood] {
        assert!(own.join(file(id)).is_file(), "the end kept a copy of it");
    }
    assert!(
        marker(&claims, "messages.first-closed")
            .get("done")
            .is_some(),
        "taken as it stood before the mark was laid"
    );
    for id in [read, stood] {
        assert_eq!(store.message(id), Some(said(id)), "what stood is read");
    }
    assert_eq!(store.message(forged), None, "what was refused stays so");
    assert!(!own.join(file(forged)).exists(), "and is not taken");
    lay_as(&messages, &file(after), &said(after), 0o660);
    assert_eq!(store.message(after), None, "one laid after is left unread");
    let mut listed = store.message_ids(0);
    listed.sort();
    assert_eq!(listed, [read.clone(), stood.clone()], "and unlisted");
    assert_eq!(
        lines_saying("so the stricter close is on here from now"),
        1,
        "and the log says the rule came on"
    );
}

/// The mark is laid only once what stood was taken. While another
/// process is taking it still, an end that answers lays none, or a
/// store that saw the mark would refuse and leave out each file that
/// process hadn't reached yet: it says so and serves with the
/// stricter close off. The next end lays it, having taken again what
/// stands then, the line written meanwhile among it.
#[test]
fn an_end_lays_no_mark_while_what_stood_is_being_taken() {
    let (_dir, mesh, claims) = unmarked();
    let taking = claims.join("messages.first-closed");
    let began = json!({ "began": now() });
    fs::write(&taking, began.to_string()).expect("an opening under way");
    let (end, laid) = end_serves(&mesh, &claims);
    laid.expect("an end answers");
    assert!(
        !claims.join(MARK).exists(),
        "no mark while one is under way"
    );
    assert_eq!(
        lines_saying("so it leaves the mark for the next end to lay"),
        1,
        "and the log says why"
    );
    let (id, said) = relayed(&mesh.join("messages"), "w1");
    let read = end.message(&id);
    assert_eq!(read.as_ref(), Some(&said), "it serves with the close off");
    let done = json!({"began": now(), "done": now()});
    fs::write(&taking, done.to_string()).expect("the opening done");
    let (next, laid) = end_serves(&mesh, &claims);
    laid.expect("the next end answers");
    assert!(claims.join(MARK).is_file(), "the next end lays it");
    assert_eq!(next.message(&id), Some(said), "having taken what stood");
    assert!(claims.join("messages-own").join(file(&id)).is_file());
}

/// A taking begun over ten minutes ago and never done was cut short:
/// it holds no mark off, and the end that answers takes again what
/// stands and lays its mark.
#[test]
fn an_end_takes_again_what_was_cut_short_and_lays_its_mark() {
    let (_dir, mesh, claims) = unmarked();
    let began = json!({ "began": now() - 11 * 60 * 1000 });
    fs::write(claims.join("messages.first-closed"), began.to_string()).expect("cut short");
    let (id, said) = relayed(&mesh.join("messages"), "x1");
    let (end, laid) = end_serves(&mesh, &claims);
    laid.expect("an end answers");
    assert!(claims.join(MARK).is_file(), "it lays its mark");
    assert_eq!(end.message(&id), Some(said), "having taken what stood");
    assert!(
        marker(&claims, "messages.first-closed")
            .get("done")
            .is_some(),
        "and marked that taking done"
    );
}

/// An end that can't lay its mark serves with the stricter close off,
/// and so does every store on the machine: a line an end from before
/// relays is read as the account's own still. The end that can lay
/// it later takes again what stands then, so the line written
/// between is read under the mark too.
#[test]
fn an_end_that_cant_lay_its_mark_leaves_the_stricter_close_off() {
    let (_dir, mesh, claims) = unmarked();
    fs::create_dir(claims.join(MARK)).expect("a folder where the mark goes");
    let (end, laid) = end_serves(&mesh, &claims);
    assert!(laid.is_err(), "it says it couldn't");
    let (id, said) = relayed(&mesh.join("messages"), "c1");
    let read = end.message(&id);
    assert_eq!(read.as_ref(), Some(&said), "read as its own still");
    assert_eq!(
        lines_saying("the stricter close is off here"),
        1,
        "and the log says the stricter close is off"
    );
    fs::remove_dir(claims.join(MARK)).expect("the mark can be laid");
    let (next, laid) = end_serves(&mesh, &claims);
    laid.expect("the next end answers");
    assert!(claims.join(MARK).is_file(), "and lays the mark");
    assert_eq!(next.message(&id), Some(said), "having taken what stood");
    assert!(claims.join("messages-own").join(file(&id)).is_file());
}

/// What other accounts laid is taken before the account's own, so
/// the account's marker with none of theirs says theirs were judged
/// since: a file of another account's that stands then is judged as
/// it comes, and never taken as it stood, and neither is a line the
/// account wrote since its own were taken.
#[test]
fn where_the_accounts_own_was_taken_what_others_laid_is_judged() {
    let (_dir, mesh, claims) = unopened();
    let messages = mesh.join("messages");
    let done = json!({"began": now(), "done": now()});
    fs::write(claims.join("messages.first-closed"), done.to_string()).expect("taken before");
    let forged = sent_by("TERN0001", 3_000, "j1");
    let said = says(&forged, "TERN0001", "as a cell held nowhere here");
    lay(&day_folder(&messages, &forged), &forged, &said, true);
    let (since, _) = relayed(&messages, "j2");
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    assert_eq!(store.message(&forged), None, "judged, and refused");
    assert_eq!(store.message(&since), None, "as the account's own since is");
    assert!(store.message_ids(0).is_empty(), "and in no listing");
    assert!(!claims.join("messages-own").join(file(&forged)).exists());
    assert_eq!(
        lines_saying("taking what other accounts laid in the message folder"),
        0,
        "nothing of theirs is taken as it stood"
    );
}

/// Under the mark a listing leaves out a message whose file is the
/// account's own that others may write in place, with no copy, where
/// judging it takes none: nothing reads it, so a far end that holds
/// it must not be told it is held, or it would never send it again.
/// One the account alone may write is listed, at the top or in its
/// day's folder. A store that never held the close off says nothing
/// of its coming on.
#[test]
fn under_the_mark_a_listing_leaves_out_what_an_end_from_before_wrote() {
    let (_dir, store, messages, _own) = room();
    let ids = ["l1", "l2", "l3", "l4"].map(|tail| sent_by("HERON001", 2_000, tail));
    let [top, in_day, tight, tight_day] = &ids;
    let said = |id: &str| says(id, "HERON001", "a line home relays");
    lay_as(&messages, &file(top), &said(top), 0o660);
    lay_as(&messages, &file(tight), &said(tight), 0o644);
    let day = day_folder(&messages, in_day);
    lay_as(&day, &file(in_day), &said(in_day), 0o664);
    lay_as(&day, &file(tight_day), &said(tight_day), 0o644);
    // A store that judged none of them, as the end of each dial is.
    let mut listed = store.message_ids(0);
    listed.sort();
    assert_eq!(
        listed,
        [tight.clone(), tight_day.clone()],
        "only what the account alone may write is held"
    );
    for id in [top, in_day] {
        assert_eq!(store.message(id), None, "what is left out is unread");
    }
    assert_eq!(
        lines_saying("so the stricter close is on here from now"),
        0,
        "nothing says the rule came on, where it was on all along"
    );
}

/// Such a file that judging does take is listed, by a copy kept as it
/// is: a line of a session held here, laid while nothing watched, is
/// read at a node's start only if the listing names it.
#[test]
fn under_the_mark_a_loose_line_of_a_session_held_here_is_taken_as_it_is_listed() {
    let (_dir, store, messages, own) = room();
    hold_here(&store, "s-osprey", "OSPREY01");
    let id = sent_by("OSPREY01", 2_000, "h1");
    let said = says(&id, "OSPREY01", "a line of a seat here");
    lay_as(&messages, &file(&id), &said, 0o660);
    assert_eq!(store.message_ids(0).len(), 1, "listed, read by none");
    assert!(
        own.join(file(&id)).is_file(),
        "taken as a seat's is, by a copy"
    );
    assert_eq!(store.message(&id), Some(said), "and read");
}

/// A line an end from before wrote under the mark is left unread, so
/// a far end sends it again: it is written over the file with a copy,
/// at the top or from its day's folder, and is read. It wakes nobody
/// a second time, since the end that wrote it woke its sessions then.
/// Other words under its name are new, as ever.
#[test]
fn a_line_left_unread_and_sent_again_is_read_and_wakes_nobody_twice() {
    let (_dir, store, messages, own) = room();
    let top = sent_by("HERON001", 60_000, "n1");
    let in_day = sent_by("HERON001", 0, "n2");
    let said = |id: &str| says(id, "HERON001", "a line home relays");
    lay_as(&messages, &file(&top), &said(&top), 0o660);
    let day = day_folder(&messages, &in_day);
    lay_as(&day, &file(&in_day), &said(&in_day), 0o664);
    for id in [&top, &in_day] {
        assert_eq!(store.message(id), None, "left unread as it was written");
        assert!(
            !store.put_message(id, &said(id)).expect("put"),
            "sent again, it wakes nobody a second time"
        );
        assert_eq!(store.message(id), Some(said(id)), "and is read");
        assert!(own.join(file(id)).is_file(), "from a copy");
        let mode = mode_of(&messages.join(file(id)));
        assert_eq!(mode & 0o022, 0, "its file the account's alone to write");
    }
    let other = sent_by("HERON001", 1_000, "n3");
    let rewritten = says(&other, "HERON001", "as a seat rewrote it");
    lay_as(&messages, &file(&other), &rewritten, 0o660);
    assert!(
        store.put_message(&other, &said(&other)).expect("put"),
        "other words under its name are new"
    );
    assert_eq!(store.message(&other), Some(said(&other)), "and read");
}

/// Where this machine heard a line is no part of its words: each link
/// says it by its own far end's name, so the line an end from before
/// wrote as heard from kestrel and osprey sends again is the same
/// line, and wakes nobody a second time.
#[test]
fn a_line_sent_again_by_another_far_machine_wakes_nobody_either() {
    let (_dir, store, messages, own) = room();
    let id = sent_by("HERON001", 2_000, "k1");
    let heard = |from: &str| {
        let mut said = says(&id, "HERON001", "a line two machines hold");
        said["heardFrom"] = json!(from);
        said
    };
    lay_as(&messages, &file(&id), &heard("kestrel"), 0o660);
    assert_eq!(store.message(&id), None, "left unread as it was written");
    assert!(
        !store.put_message(&id, &heard("osprey")).expect("put"),
        "sent again by another machine, it wakes nobody"
    );
    assert_eq!(store.message(&id), Some(heard("osprey")), "and is read");
    assert!(own.join(file(&id)).is_file(), "from a copy");
}

/// So is a line that stood before the stricter close and was passed
/// over as it came on, as one that says a `session` at its top is: it
/// is in no listing, a far end sends it again, and it wakes nobody.
#[test]
fn a_line_passed_over_as_the_close_came_on_wakes_nobody_when_sent_again() {
    let (_dir, mesh, claims) = unopened();
    let id = sent_by("GULL0001", 3_000, "p1");
    let held = says(&id, "GULL0001", "held before the close");
    let mut with_session = held.clone();
    with_session["session"] = json!("s-gull");
    lay_as(&mesh.join("messages"), &file(&id), &with_session, 0o660);
    let store = Folders::open(&mesh, &claims).expect("the folders open");
    assert_eq!(store.message(&id), None, "no message says a session");
    assert!(store.message_ids(0).is_empty(), "so it is in no listing");
    assert!(
        !store.put_message(&id, &held).expect("put"),
        "sent again, it wakes nobody a second time"
    );
    assert_eq!(store.message(&id), Some(held.clone()), "and is read");
    let copy = claims.join("messages-own").join(file(&id));
    assert!(copy.is_file(), "from a copy kept as it was put");
    let shared = fs::read(mesh.join("messages").join(file(&id))).expect("its file");
    let shared: Value = serde_json::from_slice(&shared).expect("a message");
    assert_eq!(shared, held, "its file written over, so it says no session");
}
