//! Where the close is at its strictest: only on a machine where an
//! answering end of a build that keeps copies has answered, as its
//! mark among the claims says (the owner's ruling of 6 December 2026
//! on the third round). An end from before runs as the node's account
//! and writes each line a far machine sends for its group to write,
//! with no copy, so until the mark stands such a file is the
//! account's own still, and only what other accounts laid before
//! their files were judged is taken as it stood. A store turns the
//! stricter rule on as the mark is laid, with no start; and what an
//! end from before writes after it is left out of each listing and is
//! new when it is sent again.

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

/// The name of the file of the message `id`.
fn file(id: &str) -> String {
    format!("{id}.json")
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

    fs::write(claims.join(MARK), "0").expect("an end of this build answers");
    for id in [read, stood] {
        assert_eq!(store.message(id), Some(said(id)), "what stood is read");
        assert!(own.join(file(id)).is_file(), "from a copy kept of it");
    }
    assert!(
        claims.join("messages.first-closed").is_file(),
        "taken as it stood as the mark was first seen"
    );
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

/// Under the mark a listing leaves out a message whose file is the
/// account's own that others may write in place, with no copy: none
/// reads it, so a far end that holds it must not be told it is held,
/// or it would never send it again. One the account alone may write
/// is listed, at the top or in its day's folder.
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
}

/// A line an end from before wrote under the mark is left unread, so
/// when a far end sends it again it is new, whenever it was stamped:
/// it is written over the file with a copy, and wakes its session.
/// The words a file holds already are not new only where the file
/// may have been read.
#[test]
fn a_line_left_unread_and_sent_again_is_new() {
    let (_dir, store, messages, own) = room();
    let late = sent_by("HERON001", 60_000, "n1");
    let fresh = sent_by("HERON001", 0, "n2");
    let said = |id: &str| says(id, "HERON001", "a line home relays");
    for id in [&late, &fresh] {
        lay_as(&messages, &file(id), &said(id), 0o660);
        assert_eq!(store.message(id), None, "left unread as it was written");
        assert!(
            store.put_message(id, &said(id)).expect("put"),
            "sent again, it is new to the session it wakes"
        );
        assert_eq!(store.message(id), Some(said(id)), "and is read");
        assert!(own.join(file(id)).is_file(), "from a copy");
        assert_eq!(mode_of(&messages.join(file(id))), 0o644, "its file closed");
        assert!(
            !store.put_message(id, &said(id)).expect("put"),
            "and sent once more it is not new"
        );
    }
}
