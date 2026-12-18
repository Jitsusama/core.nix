//! The holds a node keeps word of where a boot can't take it: a
//! line for each hold one session of this machine stands in, kept in
//! a folder of the node's own state beside its record of carries,
//! and taken away as that hold ends by an ask, its session is carried
//! from here, or the machine outlives any other end of it.
//!
//! Long because the pins of what those rules rest on sit beside the
//! cases of the rules themselves, on the one rig both are laid with.

use super::told_lost::{ended_here, started};
use super::*;
use crate::carry::ordered;

/// Skiff's node over `dir`, keeping its carries there, so the lines
/// it keeps of its holds lie in `dir`'s `comes-back`.
pub(super) fn keeping(dir: &Path, store: &Memory) -> Shared<Memory> {
    let mut skiff = started(dir, store);
    skiff.carries = dir.join("carries.jsonl");
    skiff
}

/// The process number the program of the hold `id` runs as here, one
/// of its own for each hold, since a session that runs is its
/// process's holder's.
fn program(id: &str) -> u32 {
    let sum = id.bytes().fold(0_u32, |sum, byte| {
        sum.wrapping_mul(31).wrapping_add(u32::from(byte))
    });
    4000 + sum % 30_000
}

/// Holds a session in `dir`'s held folder as `id`, by a holder that
/// runs, its record saying `more` besides.
pub(super) fn holds(dir: &Path, id: &str, more: &Value) {
    let held = dir.join("held");
    fs::create_dir_all(&held).expect("the held folder");
    let mut record = json!({"id": id, "command": ["pi"], "folder": dir.join("harbour"),
                            "holder": std::process::id(), "pid": program(id),
                            "since": "2026-12-10T05:00:00Z"});
    for (key, value) in more.as_object().into_iter().flatten() {
        record[key] = value.clone();
    }
    fs::write(held.join(format!("{id}.json")), record.to_string()).expect("its record");
    fs::write(held.join(format!("{id}.sock")), "").expect("its socket");
}

/// Takes the record and the socket of the hold `id` in `dir` away, as
/// its holder does as it goes.
pub(super) fn goes(dir: &Path, id: &str) {
    for kept in ["json", "sock"] {
        fs::remove_file(dir.join("held").join(format!("{id}.{kept}"))).expect("it goes");
    }
}

/// Stands `session`, addressed `address`, in `store` as one of
/// skiff's in the hold `id` of `dir`, its presence saying `more`
/// besides; it runs unless `more` says its process went.
pub(super) fn stands_in(
    store: &Memory,
    dir: &Path,
    (session, address): (&str, &str),
    id: &str,
    more: &Value,
) {
    let wake = dir.join("held").join(format!("{id}.wake"));
    let mut says = json!({"session": session, "addresses": [address], "groups": [],
                          "busy": false, "state": "listening", "owner": {"pid": program(id)},
                          "at": jiff::Timestamp::now().to_string(), "wake": wake});
    for (key, value) in more.as_object().into_iter().flatten() {
        says[key] = value.clone();
    }
    let lives = more.get("state").is_none();
    store.start_here(session, says, lives);
}

/// The line `dir` keeps of the hold `id`, where it keeps one.
pub(super) fn line(dir: &Path, id: &str) -> Option<Value> {
    let kept = fs::read(dir.join("comes-back").join(format!("{id}.json"))).ok()?;
    Some(serde_json::from_slice(&kept).expect("a line reads"))
}

/// Has `skiff` read its sessions and look once, as it does each
/// minute.
fn looks(skiff: &Shared<Memory>) {
    skiff.read_sessions();
    skiff.tell_idle();
}

// On 10 December 2026 a boot ended every hold on a machine and its
// node kept nothing that said what it had held. The line holds what
// begins the session again and no word of its hold's command but
// those that choose its model: a command may carry first words.
#[tokio::test]
async fn a_hold_a_session_stands_in_is_kept_where_a_boot_cannot_take_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let command = json!([
        "pi",
        "--model",
        "anthropic/claude-opus-5",
        "--provider",
        "../elsewhere",
        "--thinking",
        "high",
        "tell nobody the word wren"
    ]);
    holds(dir.path(), "5e551011", &json!({"command": command}));
    let more = json!({"quest": "QEST-20261115-HARBOR", "cwd": "~/harbour", "fence": "fence"});
    stands_in(&store, dir.path(), ("0e51", "LANE01"), "5e551011", &more);
    looks(&skiff);

    let kept = line(dir.path(), "5e551011").expect("its line is kept");
    let boot = store::folders::boot_id().expect("this boot's id");
    assert_eq!(
        (&kept["id"], &kept["boot"], &kept["since"]),
        (
            &json!("5e551011"),
            &json!(boot),
            &json!("2026-12-10T05:00:00Z")
        ),
        "its hold, the boot it was seen in and when it began: {kept}"
    );
    assert_eq!(
        (&kept["session"], &kept["address"], &kept["quest"]),
        (
            &json!("0e51"),
            &json!("LANE01"),
            &json!("QEST-20261115-HARBOR")
        ),
        "the session that stands in it: {kept}"
    );
    assert_eq!(
        (&kept["folder"], &kept["cwd"], &kept["ran"]),
        (
            &json!(dir.path().join("harbour")),
            &json!("harbour"),
            &json!("fence")
        ),
        "where it began, where it says it runs and the fence it ran in: {kept}"
    );
    assert_eq!(
        kept["flags"],
        json!(["--model", "anthropic/claude-opus-5", "--thinking", "high"]),
        "the words that choose its model, each a plain name: {kept}"
    );
    let said = kept.to_string();
    assert!(
        !said.contains("wren") && !said.contains("elsewhere") && kept.get("command").is_none(),
        "and no other word of its command: {said}"
    );
    assert!(
        kept.get("parked").is_none() && kept.get("ended").is_none(),
        "{kept}"
    );
    let folder = dir.path().join("comes-back");
    let bits = |path: &Path| {
        fs::metadata(path)
            .expect("it is there")
            .permissions()
            .mode()
            & 0o777
    };
    assert_eq!(
        (bits(&folder), bits(&folder.join("5e551011.json"))),
        (0o700, 0o600),
        "kept for this account alone"
    );
    let names: Vec<_> = (fs::read_dir(&folder).expect("the folder"))
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(
        names,
        ["5e551011.json"],
        "written whole, nothing left beside it"
    );
}

// A line goes at the look that finds its hold ended as asked, or its
// session carried from here, whether its hold then lives or not; one
// whose session still stands in its hold stays.
#[tokio::test]
async fn a_line_goes_as_its_hold_ends_by_an_ask_or_its_session_is_carried() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    for (id, session, address) in [
        ("a1", "s-a1", "LANE01"),
        ("a2", "s-a2", "LANE02"),
        ("a3", "s-a3", "LANE03"),
        ("a4", "s-a4", "LANE04"),
    ] {
        holds(dir.path(), id, &json!({}));
        stands_in(&store, dir.path(), (session, address), id, &json!({}));
    }
    looks(&skiff);
    for id in ["a1", "a2", "a3", "a4"] {
        assert!(line(dir.path(), id).is_some(), "{id} is kept while it runs");
    }

    // The first ends as asked; the second and third are carried to
    // tern, the second's hold ending and the third's living on.
    goes(dir.path(), "a1");
    ended_here(dir.path(), "a1", 0, &json!({"signal": 15, "asked": true}));
    for (session, address) in [("s-a2", "LANE02"), ("s-a3", "LANE03")] {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(1);
        let carry = json!({"at": at.to_string(), "by": "WCJQSG", "session": session,
                           "address": address, "quest": "QEST-20261115-HARBOR",
                           "from": "skiff", "to": "tern", "fence": "none"});
        ordered::keep(&skiff.carries, &carry).expect("its carry is kept");
    }
    goes(dir.path(), "a2");
    ended_here(dir.path(), "a2", 0, &json!({"code": 0}));
    let gone = json!({"state": "ended"});
    stands_in(&store, dir.path(), ("s-a2", "LANE02"), "a2", &gone);
    stands_in(&store, dir.path(), ("s-a3", "LANE03"), "a3", &gone);
    looks(&skiff);
    assert!(line(dir.path(), "a1").is_none(), "one ended as asked goes");
    assert!(
        line(dir.path(), "a2").is_none(),
        "one carried from here goes as its hold ends"
    );
    assert!(
        line(dir.path(), "a3").is_none(),
        "and though its hold lives on, its session standing there no more"
    );
    assert!(
        line(dir.path(), "a4").is_some(),
        "one whose session stands in its hold stays"
    );
}

// A machine going down ends every program on it, and a node that
// lives a moment longer reads each as a session that ended by
// itself. So an end nobody asked keeps its line, the end's time
// beside it, until the machine has outlived it by two minutes.
#[tokio::test]
async fn an_end_nobody_asked_keeps_its_line_until_the_machine_outlives_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    for (id, session, address) in [
        ("b1", "s-b1", "LANE01"),
        ("b2", "s-b2", "LANE02"),
        ("b3", "s-b3", "LANE03"),
    ] {
        holds(dir.path(), id, &json!({}));
        stands_in(&store, dir.path(), (session, address), id, &json!({}));
    }
    looks(&skiff);
    // Ended a minute ago by a signal nobody asked, as a shutdown
    // ends one; three minutes ago of its own accord; and gone with
    // nothing kept of how.
    for id in ["b1", "b2", "b3"] {
        goes(dir.path(), id);
    }
    ended_here(dir.path(), "b1", 1, &json!({"signal": 15}));
    ended_here(dir.path(), "b2", 3, &json!({"code": 0}));
    looks(&skiff);

    let kept = line(dir.path(), "b1").expect("one the machine hasn't outlived is kept");
    let ended = kept["ended"].as_str().expect("with when it ended");
    let ended: jiff::Timestamp = ended.parse().expect("a time");
    let ago = jiff::Timestamp::now().duration_since(ended).as_secs();
    assert!((55..=120).contains(&ago), "as its holder kept it: {kept}");
    assert!(
        line(dir.path(), "b2").is_none(),
        "one the machine outlived by two minutes goes"
    );
    let kept = line(dir.path(), "b3").expect("one gone with nothing kept of how is kept");
    let seen: jiff::Timestamp = (kept["ended"].as_str().expect("with when it was seen gone"))
        .parse()
        .expect("a time");
    assert!(
        jiff::Timestamp::now().duration_since(seen).as_secs() < 30,
        "counted from the look that found it gone: {kept}"
    );
    looks(&skiff);
    assert!(
        line(dir.path(), "b1").is_some() && line(dir.path(), "b3").is_some(),
        "and a look inside the two minutes leaves both"
    );
}

// A line of an earlier boot says what the machine held as it went
// down. Nothing here begins anything, so it is left as it stands;
// one whose session stands in a newer hold goes as that hold's line
// is kept, since a session is begun again once.
#[tokio::test]
async fn a_line_of_an_earlier_boot_stands_until_its_session_stands_in_a_newer_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let folder = dir.path().join("comes-back");
    fs::create_dir_all(&folder).expect("the folder");
    let earlier = |id: &str, session: &str| {
        let kept = json!({"id": id, "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
                          "folder": "/home/skiff/harbour", "session": session,
                          "address": "LANE01"});
        fs::write(folder.join(format!("{id}.json")), kept.to_string()).expect("kept");
        kept
    };
    let (left, taken) = (earlier("c1", "s-c1"), earlier("c2", "s-c2"));
    holds(dir.path(), "c3", &json!({}));
    stands_in(&store, dir.path(), ("s-c2", "LANE02"), "c3", &json!({}));
    looks(&skiff);

    assert_eq!(
        line(dir.path(), "c1"),
        Some(left),
        "one whose hold a boot took is left as it stands"
    );
    let newer = line(dir.path(), "c3").expect("the newer hold is kept");
    assert_eq!(newer["session"], json!("s-c2"), "{newer}");
    assert_eq!(
        line(dir.path(), "c2"),
        None,
        "and the older line of its session goes: {taken}"
    );
}

// The fence a line keeps only tightens while the same session
// stands in its hold, whatever it says later, and a parked hold is
// kept as parked.
#[tokio::test]
async fn a_kept_fence_only_tightens_and_a_parked_hold_is_kept_as_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "d1", &json!({}));
    let strict = json!({"fence": "strict"});
    stands_in(&store, dir.path(), ("s-d1", "LANE01"), "d1", &strict);
    looks(&skiff);
    let kept = line(dir.path(), "d1").expect("its line");
    assert_eq!(kept["ran"], json!("strict"), "{kept}");

    let looser = json!({"fence": "fence"});
    stands_in(&store, dir.path(), ("s-d1", "LANE01"), "d1", &looser);
    holds(dir.path(), "d1", &json!({"parked": true, "pid": 0}));
    let parked = json!({"fence": "fence", "state": "parked"});
    stands_in(&store, dir.path(), ("s-d1", "LANE01"), "d1", &parked);
    looks(&skiff);
    let kept = line(dir.path(), "d1").expect("its line");
    assert_eq!(
        (&kept["ran"], &kept["parked"]),
        (&json!("strict"), &json!(true)),
        "no looser for what it says since, and parked as its hold is: {kept}"
    );
}

// A hold no session stands in begins nothing again, one two sessions
// claim is no one's place, and a session a host runs is its host's to bring
// back: none of them is kept.
#[tokio::test]
async fn a_hold_that_is_no_one_sessions_and_a_hosted_session_keep_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    for id in ["e1", "e2", "e3", "e4"] {
        holds(dir.path(), id, &json!({}));
    }
    stands_in(&store, dir.path(), ("s-e2a", "LANE02"), "e2", &json!({}));
    stands_in(&store, dir.path(), ("s-e2b", "LANE03"), "e2", &json!({}));
    let hosted = json!({"hosted": {"host": "h-1"}});
    stands_in(&store, dir.path(), ("s-e3", "LANE04"), "e3", &hosted);
    stands_in(&store, dir.path(), ("s-e4", "LANE05"), "e4", &json!({}));
    looks(&skiff);

    assert!(
        line(dir.path(), "e4").is_some(),
        "one session's seat is kept"
    );
    for (id, why) in [
        ("e1", "a hold no session stands in"),
        ("e2", "a hold two sessions claim"),
        ("e3", "a session a host runs"),
    ] {
        assert!(line(dir.path(), id).is_none(), "{why} keeps no line");
    }
}

// A session carried from here and back within the hour stands in a
// newer hold, and the carry that took it away still reads as on its
// way once that hold ends. A machine going down ends that hold by a
// signal nobody asked: the carry was ordered before the hold began,
// so it takes no line of it, and the session is one the machine
// held as it went down.
#[tokio::test]
async fn a_carry_ordered_before_a_hold_began_takes_no_line_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let now = jiff::Timestamp::now();
    let at = now - jiff::SignedDuration::from_mins(5);
    let carry = json!({"at": at.to_string(), "by": "WCJQSG", "session": "s-f1",
                       "address": "LANE01", "quest": "QEST-20261115-HARBOR",
                       "from": "skiff", "to": "tern", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("its carry is kept");
    let since = now - jiff::SignedDuration::from_mins(2);
    holds(dir.path(), "f1", &json!({"since": since.to_string()}));
    stands_in(&store, dir.path(), ("s-f1", "LANE01"), "f1", &json!({}));
    looks(&skiff);
    assert!(
        line(dir.path(), "f1").is_some(),
        "back here, it is kept in the hold it came back in"
    );

    goes(dir.path(), "f1");
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15}));
    let gone = json!({"state": "ended"});
    stands_in(&store, dir.path(), ("s-f1", "LANE01"), "f1", &gone);
    looks(&skiff);
    let kept = line(dir.path(), "f1").expect("the older carry takes no line of a newer hold");
    assert!(
        kept["ended"].is_string(),
        "it is kept as one that ended with no end asked: {kept}"
    );

    // A carry ordered since the hold began takes its line, as before.
    let again = json!({"at": jiff::Timestamp::now().to_string(), "by": "WCJQSG",
                       "session": "s-f1", "address": "LANE01",
                       "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": "tern",
                       "fence": "none"});
    ordered::keep(&skiff.carries, &again).expect("a later carry is kept");
    looks(&skiff);
    assert!(
        line(dir.path(), "f1").is_none(),
        "one ordered after the hold began takes it"
    );
}

// A line's session is the word of the session in its hold. A session in
// another hold that says a session's id takes nothing of that session's:
// the line of a hold that still lies here stays, both are kept, and the
// older goes only once its own hold is gone.
#[tokio::test]
async fn a_line_whose_hold_still_lies_is_not_taken_by_another_hold_saying_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "g1", &json!({}));
    holds(dir.path(), "g2", &json!({}));
    stands_in(&store, dir.path(), ("s-g1", "LANE01"), "g1", &json!({}));
    looks(&skiff);
    let first = line(dir.path(), "g1").expect("its own hold's line");

    stands_in(&store, dir.path(), ("s-g1", "LANE01"), "g2", &json!({}));
    looks(&skiff);
    assert_eq!(
        line(dir.path(), "g1"),
        Some(first),
        "the line of the hold that still lies here stays as it was"
    );
    let second = line(dir.path(), "g2").expect("the hold it now stands in is kept too");
    assert_eq!(second["session"], json!("s-g1"), "{second}");

    goes(dir.path(), "g1");
    looks(&skiff);
    assert!(
        line(dir.path(), "g1").is_none(),
        "once its own hold is gone the older line goes, its session standing in a newer"
    );
    assert!(line(dir.path(), "g2").is_some(), "and the newer stays");
}

/// Skiff's node over `dir`, told to keep the lines of its holds in
/// `folder` and not in its state.
fn keeping_in(dir: &Path, store: &Memory, folder: &Path) -> Shared<Memory> {
    let mut skiff = keeping(dir, store);
    skiff.holds_kept = Some(folder.to_owned());
    skiff
}

/// A kept disk under `dir`, and the folder on it a node is told.
fn kept_disk(dir: &Path) -> (PathBuf, PathBuf) {
    let disk = dir.join("kept-disk");
    fs::create_dir(&disk).expect("the kept disk");
    let named = disk.join("holds");
    (disk, named)
}

// An agents' machine's node keeps its state on a disk an image swap
// replaces. A node told a folder keeps each line there and none in its
// state, and a node started later takes the folder as it stands: it reads
// the line back and keeps another beside it.
#[tokio::test]
async fn a_node_told_a_folder_keeps_each_line_there_and_a_later_node_reads_it_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_, named) = kept_disk(dir.path());
    let store = Memory::default();
    let skiff = keeping_in(dir.path(), &store, &named);
    holds(dir.path(), "k1", &json!({}));
    stands_in(&store, dir.path(), ("0e51", "LANE01"), "k1", &json!({}));
    looks(&skiff);

    let kept = fs::read(named.join("k1.json")).expect("its line lies in the folder named");
    let kept: Value = serde_json::from_slice(&kept).expect("a line reads");
    assert_eq!(kept["session"], json!("0e51"), "its session: {kept}");
    let open = fs::metadata(&named)
        .expect("the folder")
        .permissions()
        .mode()
        & 0o077;
    assert_eq!(open, 0, "the folder is made for its account alone");
    assert_eq!(
        line(dir.path(), "k1"),
        None,
        "and none is kept in its state"
    );

    let later = keeping_in(dir.path(), &store, &named);
    let read = later.kept_holds().lines().expect("the folder lists");
    let read: Vec<&str> = read.iter().map(|line| line.id.as_str()).collect();
    assert_eq!(read, ["k1"], "a node started later reads the line back");
    holds(dir.path(), "k2", &json!({}));
    stands_in(&store, dir.path(), ("0e52", "LANE02"), "k2", &json!({}));
    looks(&later);
    assert!(
        named.join("k1.json").exists() && named.join("k2.json").exists(),
        "and keeps another beside it in the folder that was there"
    );
}

// The folder named lies where another account may write beside it.
// One that gives a group a bit, a link to a folder, or a file there
// may hold lines the node never wrote: it reads none from it and
// writes none, in it or in its state, and keeps its lines there
// again once the folder is its account's alone.
#[tokio::test]
async fn a_named_folder_that_is_not_its_accounts_alone_is_neither_read_nor_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (disk, named) = kept_disk(dir.path());
    let store = Memory::default();
    let skiff = keeping_in(dir.path(), &store, &named);
    holds(dir.path(), "k1", &json!({}));
    stands_in(&store, dir.path(), ("0e51", "LANE01"), "k1", &json!({}));
    looks(&skiff);
    assert!(named.join("k1.json").exists(), "a line is kept while it is");

    fs::set_permissions(&named, fs::Permissions::from_mode(0o750)).expect("opened to a group");
    holds(dir.path(), "k3", &json!({}));
    stands_in(&store, dir.path(), ("0e53", "LANE03"), "k3", &json!({}));
    looks(&skiff);
    assert!(
        skiff.kept_holds().lines().is_err(),
        "a folder open to a group is not read"
    );
    assert!(
        !named.join("k3.json").exists(),
        "and no line is written in it"
    );
    assert_eq!(line(dir.path(), "k3"), None, "nor in its state");

    fs::set_permissions(&named, fs::Permissions::from_mode(0o700)).expect("shut again");
    let real = disk.join("elsewhere");
    fs::rename(&named, &real).expect("moved away");
    std::os::unix::fs::symlink(&real, &named).expect("a link in its place");
    looks(&skiff);
    assert!(
        skiff.kept_holds().lines().is_err(),
        "a link to a folder is not read"
    );
    assert!(!real.join("k3.json").exists(), "nor written through");

    fs::remove_file(&named).expect("the link goes");
    fs::write(&named, "").expect("a file in its place");
    looks(&skiff);
    assert!(
        skiff.kept_holds().lines().is_err(),
        "a file there is not read"
    );

    fs::remove_file(&named).expect("the file goes");
    fs::rename(&real, &named).expect("moved back");
    looks(&skiff);
    assert!(
        named.join("k3.json").exists(),
        "once it is its account's alone the line is kept there"
    );
}

// A line is written whole under another name first. A link laid
// under that name had the node write through it, over whatever file
// of its account's the link named (a security reader's row of 10
// December 2026).
#[tokio::test]
async fn a_link_under_a_lines_other_name_is_removed_and_never_written_through() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let folder = dir.path().join("comes-back");
    fs::create_dir(&folder).expect("the folder of lines");
    let own = dir.path().join("its-own");
    fs::write(&own, "a file of the node's own").expect("a file of its own");
    std::os::unix::fs::symlink(&own, folder.join(".k1.new")).expect("a link under the other name");
    holds(dir.path(), "k1", &json!({}));
    stands_in(&store, dir.path(), ("0e51", "LANE01"), "k1", &json!({}));
    looks(&skiff);

    assert_eq!(
        fs::read_to_string(&own).expect("its own file"),
        "a file of the node's own",
        "nothing of the node's is written over"
    );
    let kept = fs::symlink_metadata(folder.join("k1.json")).expect("its line is kept");
    assert!(kept.is_file(), "as a file of its own and no link");
    assert_eq!(
        line(dir.path(), "k1").expect("a line reads")["session"],
        json!("0e51")
    );
}

/// The hold skiff's node reads the session addressed `address` as
/// held in, once it has read its sessions.
fn read_as_held_in(skiff: &Shared<Memory>, address: &str) -> Option<String> {
    skiff.read_sessions();
    let sessions = skiff.lock().state.sessions();
    let one = sessions.into_iter().find(|one| one.address == address);
    one.and_then(|one| one.held)
}

// A hosted conversation sits in a window a hold here keeps: the
// hold's program is the join that names it after `--session`, and
// that hold is the one its presence is read as held in. Its host
// brings it back. A line of it would begin a plain pi beside the
// host after a boot, two programs writing one log, as on 10
// November 2026.
#[tokio::test]
async fn a_hosted_session_joined_to_a_held_window_keeps_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let join = json!({"command": ["pi-join", "--session", "s-h1"]});
    holds(dir.path(), "h1", &join);
    let hosted = json!({"hosted": {"host": "h-1"}});
    stands_in(&store, dir.path(), ("s-h1", "LANE01"), "h1", &hosted);
    holds(dir.path(), "h2", &json!({}));
    stands_in(&store, dir.path(), ("s-h2", "LANE02"), "h2", &json!({}));
    assert_eq!(
        read_as_held_in(&skiff, "LANE01").as_deref(),
        Some("h1"),
        "the hold that joins it is the one it is read as held in"
    );
    looks(&skiff);

    assert!(
        line(dir.path(), "h2").is_some(),
        "a plain session's is kept"
    );
    assert!(
        line(dir.path(), "h1").is_none(),
        "a hosted session keeps no line, though a hold here joins it"
    );
}

// The fence a line keeps is its session's: another session that
// stands in the same hold later is kept by what it says and was seen
// in, not by what the one before it ran in. A fence word this build
// can't read is kept as strict.
#[tokio::test]
async fn a_fence_is_kept_of_the_session_that_stands_and_one_unread_is_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "j1", &json!({}));
    let strict = json!({"fence": "strict"});
    stands_in(&store, dir.path(), ("s-j1", "LANE01"), "j1", &strict);
    looks(&skiff);
    let kept = line(dir.path(), "j1").expect("its line");
    assert_eq!(kept["ran"], json!("strict"), "{kept}");

    let gone = json!({"fence": "strict", "state": "ended"});
    stands_in(&store, dir.path(), ("s-j1", "LANE01"), "j1", &gone);
    let fenced = json!({"fence": "fence"});
    stands_in(&store, dir.path(), ("s-j2", "LANE02"), "j1", &fenced);
    looks(&skiff);
    let kept = line(dir.path(), "j1").expect("its line");
    assert_eq!(
        (&kept["session"], &kept["ran"]),
        (&json!("s-j2"), &json!("fence")),
        "the session that stands there now, in its own fence: {kept}"
    );

    holds(dir.path(), "j3", &json!({}));
    let newer = json!({"fence": "a-fence-of-a-later-build"});
    stands_in(&store, dir.path(), ("s-j3", "LANE03"), "j3", &newer);
    looks(&skiff);
    let kept = line(dir.path(), "j3").expect("its line");
    assert_eq!(kept["ran"], json!("strict"), "one unread is strict: {kept}");
}

// A hold's command may be named again with no word of a model, as a
// holder's next start is: the words that chose its model stay as
// they were while the same session stands there.
#[tokio::test]
async fn the_words_that_chose_a_model_stay_where_the_command_later_names_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let chosen = json!({"command": ["pi", "--model", "anthropic/claude-opus-5"]});
    holds(dir.path(), "m1", &chosen);
    stands_in(&store, dir.path(), ("s-m1", "LANE01"), "m1", &json!({}));
    looks(&skiff);
    let flags = json!(["--model", "anthropic/claude-opus-5"]);
    let kept = line(dir.path(), "m1").expect("its line");
    assert_eq!(kept["flags"], flags, "{kept}");

    holds(
        dir.path(),
        "m1",
        &json!({"command": ["pi", "--session", "s-m1"]}),
    );
    looks(&skiff);
    let kept = line(dir.path(), "m1").expect("its line");
    assert_eq!(kept["flags"], flags, "kept as they were: {kept}");
}

// Only a file named by a hold's id and saying that id is a line: one
// that says another hold's, a link under a line's name, and a file
// of another name are read by none.
#[tokio::test]
async fn only_a_plain_file_that_says_the_hold_it_is_named_by_is_read_as_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let folder = dir.path().join("comes-back");
    fs::create_dir(&folder).expect("the folder of lines");
    let said = |id: &str| {
        json!({"id": id, "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
               "folder": "/home/skiff/harbour", "session": format!("s-{id}"),
               "address": "LANE01"})
        .to_string()
    };
    fs::write(folder.join("n1.json"), said("n1")).expect("a line");
    fs::write(folder.join("n2.json"), said("n9")).expect("one saying another hold");
    fs::write(folder.join("notes.txt"), said("n3")).expect("a file of another name");
    let elsewhere = dir.path().join("n4-elsewhere.json");
    fs::write(&elsewhere, said("n4")).expect("a line elsewhere");
    std::os::unix::fs::symlink(&elsewhere, folder.join("n4.json")).expect("a link to it");

    let read = skiff.kept_holds().lines().expect("the folder lists");
    let read: Vec<&str> = read.iter().map(|line| line.id.as_str()).collect();
    assert_eq!(read, ["n1"], "the one that is a line and no other");
}

// A line taken away is said in the node's log with why, and a line
// that can't be written is said once: a folder lying under a line's
// other name can't be removed as a file is, so that line is not
// kept.
#[tokio::test]
async fn the_log_says_a_line_taken_away_and_one_that_cannot_be_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let before = crate::lines::said().len();
    holds(dir.path(), "p1", &json!({}));
    stands_in(&store, dir.path(), ("s-p1", "LANE01"), "p1", &json!({}));
    looks(&skiff);
    goes(dir.path(), "p1");
    ended_here(dir.path(), "p1", 0, &json!({"signal": 15, "asked": true}));
    looks(&skiff);
    let said = crate::lines::said()[before..].join("\n");
    let told = "the hold p1 of s-p1 is no longer kept to come back after a boot: it ended as \
                asked";
    assert!(said.contains(told), "the log says it went and why: {said}");

    let before = crate::lines::said().len();
    fs::create_dir(dir.path().join("comes-back").join(".p2.new")).expect("a folder there");
    holds(dir.path(), "p2", &json!({}));
    stands_in(&store, dir.path(), ("s-p2", "LANE02"), "p2", &json!({}));
    looks(&skiff);
    looks(&skiff);
    assert_eq!(line(dir.path(), "p2"), None, "its line is not kept");
    let said = crate::lines::said()[before..].to_vec();
    let told: Vec<&String> = (said.iter())
        .filter(|line| line.contains("a line can't be written"))
        .collect();
    assert_eq!(told.len(), 1, "and the log says so once: {said:?}");
}

// A carry ordered at the very instant a hold began was ordered since
// it began, and takes its line; so does one whose hold's beginning
// can't be read as a time, as before either was judged.
#[tokio::test]
async fn a_carry_at_the_instant_a_hold_began_or_of_one_unread_takes_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(2);
    let since = [("q1", at.to_string()), ("q2", "no time at all".to_owned())];
    for (id, since) in &since {
        let session = format!("s-{id}");
        holds(dir.path(), id, &json!({"since": since}));
        stands_in(&store, dir.path(), (&session, "LANE01"), id, &json!({}));
    }
    looks(&skiff);
    for (id, _) in &since {
        assert!(line(dir.path(), id).is_some(), "{id} is kept while it runs");
        let session = format!("s-{id}");
        let carry = json!({"at": at.to_string(), "by": "WCJQSG", "session": session,
                           "address": "LANE01", "quest": "QEST-20261115-HARBOR",
                           "from": "skiff", "to": "tern", "fence": "none"});
        ordered::keep(&skiff.carries, &carry).expect("its carry is kept");
        goes(dir.path(), id);
        ended_here(dir.path(), id, 0, &json!({"signal": 15}));
        let gone = json!({"state": "ended"});
        stands_in(&store, dir.path(), (&session, "LANE01"), id, &gone);
    }
    looks(&skiff);
    assert!(
        line(dir.path(), "q1").is_none(),
        "one ordered as the hold began takes its line"
    );
    assert!(
        line(dir.path(), "q2").is_none(),
        "and one of a hold whose beginning can't be read"
    );
}

// The folder a node was told is judged for others as for a group:
// a bit for either refuses it. Where a file stands in its place
// nothing is written into it nor into the node's state.
#[tokio::test]
async fn a_named_folder_open_to_others_is_refused_and_a_file_there_is_left_as_it_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_, named) = kept_disk(dir.path());
    let store = Memory::default();
    let skiff = keeping_in(dir.path(), &store, &named);
    fs::create_dir(&named).expect("the folder");
    for (mode, whose) in [(0o701, "others may enter"), (0o704, "others may read")] {
        fs::set_permissions(&named, fs::Permissions::from_mode(mode)).expect("opened");
        assert!(
            skiff.kept_holds().lines().is_err(),
            "one {whose} is refused"
        );
    }
    fs::set_permissions(&named, fs::Permissions::from_mode(0o700)).expect("shut again");
    assert!(skiff.kept_holds().lines().is_ok(), "its own alone is read");

    fs::remove_dir(&named).expect("the folder goes");
    fs::write(&named, "what stood there").expect("a file in its place");
    holds(dir.path(), "r1", &json!({}));
    stands_in(&store, dir.path(), ("s-r1", "LANE01"), "r1", &json!({}));
    looks(&skiff);
    assert_eq!(
        fs::read_to_string(&named).expect("the file"),
        "what stood there",
        "the file is left as it is"
    );
    assert_eq!(
        line(dir.path(), "r1"),
        None,
        "and no line is kept in its state"
    );
}

// A hold here is the place of this machine's sessions alone: one the node
// holds as another machine's keeps no line, though it is read as held in a
// hold that lies here.
#[tokio::test]
async fn a_session_held_as_another_machines_keeps_no_line_of_a_hold_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "t1", &json!({}));
    stands_in(&store, dir.path(), ("s-t1", "LANE01"), "t1", &json!({}));
    assert_eq!(
        read_as_held_in(&skiff, "LANE01").as_deref(),
        Some("t1"),
        "it is read as held in the hold"
    );
    // A judgement that finds skiff's own in the hold keeps its line,
    // so one kept by that read is taken away and the look read alone.
    let _ = fs::remove_file(dir.path().join("comes-back").join("t1.json"));
    let mut sessions = skiff.lock().state.sessions();
    for one in &mut sessions {
        one.machine = "tern".to_owned();
    }
    skiff.keep_holds(&sessions, jiff::Timestamp::now());
    assert_eq!(line(dir.path(), "t1"), None, "tern's keeps no line here");

    looks(&skiff);
    assert!(line(dir.path(), "t1").is_some(), "and skiff's own is kept");
}

// Home's holds of 10 December 2026 name a session by its log's path
// under a pi in the store. A line's session is what its presence
// says, never a word of that command, and the model the command
// chose is kept beside it.
#[tokio::test]
async fn a_hold_naming_its_session_by_its_logs_path_keeps_the_id_its_presence_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let session = "01a22da8-30f3-763c-a199-99f6dbcf9629";
    let log = format!(
        "/home/skiff/.pi/agent/sessions/--home-skiff-src--/2026-11-30T18-12-07-028Z_{session}.jsonl"
    );
    let command = json!([
        "/nix/store/x-pi-windowed-1.6.1/bin/pi",
        "--session",
        log,
        "--model",
        "anthropic/claude-opus-5"
    ]);
    holds(dir.path(), "u1", &json!({"command": command}));
    stands_in(&store, dir.path(), (session, "LANE01"), "u1", &json!({}));
    looks(&skiff);

    let kept = line(dir.path(), "u1").expect("its line");
    assert_eq!(kept["session"], json!(session), "{kept}");
    assert_eq!(
        kept["flags"],
        json!(["--model", "anthropic/claude-opus-5"]),
        "{kept}"
    );
    assert!(!kept.to_string().contains(".jsonl"), "no path: {kept}");
}

/// Stands `session` in `store` as one of skiff's that no hold places: its
/// process is none a hold here runs and, as a pi that runs, it names no
/// wake file.
pub(super) fn stands_unheld(store: &Memory, dir: &Path, (session, address): (&str, &str)) {
    let child = json!({"owner": {"pid": program(session) + 40_000}, "wake": null});
    stands_in(store, dir, (session, address), "none", &child);
}

// The command's word places a session only where nothing else could be
// meant: a hold another session stands in runs that one, a session two
// empty holds resume is neither's, a session a hold places by its process
// is that hold's, and a hosted one is its host's.
#[tokio::test]
async fn a_commands_word_gives_its_hold_no_session_where_another_could_be_meant() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let resuming = |session: &str| json!({"command": ["pi", "--session", session]});

    // Its pi moved on: the hold places another session by process.
    holds(dir.path(), "x1", &resuming("s-x1"));
    stands_in(
        &store,
        dir.path(),
        ("s-x1-next", "LANE01"),
        "x1",
        &json!({}),
    );
    stands_unheld(&store, dir.path(), ("s-x1", "LANE02"));
    // Two empty holds resume one session.
    holds(dir.path(), "x2", &resuming("s-x2"));
    holds(dir.path(), "x3", &resuming("s-x2"));
    stands_unheld(&store, dir.path(), ("s-x2", "LANE03"));
    // Seated by its process in one hold, named by another's command.
    holds(dir.path(), "x4", &json!({}));
    holds(dir.path(), "x5", &resuming("s-x4"));
    stands_in(&store, dir.path(), ("s-x4", "LANE04"), "x4", &json!({}));
    // A host runs it, and no window joins it.
    holds(dir.path(), "x6", &resuming("s-x6"));
    let hosted = json!({"hosted": {"host": "h-1"}, "owner": {"pid": 1}, "wake": null});
    stands_in(&store, dir.path(), ("s-x6", "LANE05"), "none", &hosted);
    looks(&skiff);

    let kept = line(dir.path(), "x1").expect("the hold's line");
    assert_eq!(
        kept["session"],
        json!("s-x1-next"),
        "the one it runs: {kept}"
    );
    let kept = line(dir.path(), "x4").expect("the hold's line");
    assert_eq!(kept["session"], json!("s-x4"), "{kept}");
    for (id, why) in [
        ("x2", "one of two holds that resume one session"),
        ("x3", "the other of them"),
        ("x5", "a hold naming a session another hold seats"),
        ("x6", "a hold naming a session a host runs"),
    ] {
        assert_eq!(line(dir.path(), id), None, "{why} keeps no line");
    }
}

// A hold whose program is a shell that runs pi holds a session that
// is the shell's child: its process is not the hold's, and a pi
// that runs names no wake file, so nothing seats it and until 10
// December 2026 a boot lost it in silence. A hold nobody stands in
// keeps the line of the one session its command resumes that no
// hold seats, the model its script chose with it.
#[tokio::test]
async fn a_session_a_shell_runs_keeps_the_line_of_the_hold_whose_command_resumes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let script = "pi --session s-w1 --model anthropic/claude-opus-5; echo done";
    holds(dir.path(), "w1", &json!({"command": ["sh", "-c", script]}));
    stands_unheld(&store, dir.path(), ("s-w1", "LANE01"));
    assert_eq!(
        read_as_held_in(&skiff, "LANE01"),
        None,
        "its process seats it in no hold"
    );
    looks(&skiff);

    let kept = line(dir.path(), "w1").expect("the line of the hold that resumes it");
    assert_eq!(
        (&kept["session"], &kept["address"]),
        (&json!("s-w1"), &json!("LANE01")),
        "{kept}"
    );
    assert_eq!(
        kept["flags"],
        json!(["--model", "anthropic/claude-opus-5"]),
        "with the model its script chose: {kept}"
    );
}

// On 10 December 2026 a room's first real boot refused both of its
// sessions their return in seventeen thousand bytes of words, those
// words were kept on each line, and neither line could be read
// again: a line is read to sixteen thousand bytes and was written
// to any length. A line is kept no longer than it is read back, its
// why cut where it must be, and one that would still be too long is
// not written over the line that reads.
#[tokio::test]
async fn a_line_is_kept_no_longer_than_it_is_read_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "z1", &json!({}));
    stands_in(&store, dir.path(), ("s-z1", "LANE01"), "z1", &json!({}));
    looks(&skiff);
    let kept = skiff.kept_holds();
    let mut asked = (kept.lines().expect("the folder lists"))
        .pop()
        .expect("the hold's line");
    // Two bytes a letter, so a cut by bytes alone would split one.
    let why = "\u{e9}".repeat(9_000);
    // Read from its JSON, so the case holds whatever else a line
    // comes to say of an ask.
    let again = json!({"boot": "this-boot", "at": "2026-12-10T08:37:22Z", "why": why.clone()});
    asked.again = Some(serde_json::from_value(again).expect("what was asked reads"));
    kept.keep(&asked).expect("the line is kept");

    let read = kept.lines().expect("the folder lists");
    let again = (read.iter().find(|line| line.id == "z1"))
        .and_then(|line| line.again.as_ref())
        .expect("the line reads back with what was asked of it");
    let said = again.why.as_deref().expect("why it began nothing");
    assert!(
        said.starts_with(&why[..512]) && said.len() < 2048,
        "its why is kept from its start and cut: {} bytes",
        said.len()
    );
    assert!(said.contains("16976 bytes more"), "and says it was: {said}");

    asked.quest = Some("q".repeat(20_000));
    assert!(
        kept.keep(&asked).is_err(),
        "a line still longer than is read back is not written"
    );
    let read = kept.lines().expect("the folder lists");
    let quest = read.iter().find(|line| line.id == "z1");
    assert_eq!(
        quest.and_then(|line| line.quest.as_deref()),
        None,
        "and the line that reads is left as it was"
    );
}

// A file named as a line that can't be read back is passed over, as
// before, and the log now says so once with why: until 10 December
// 2026 it lay there unread and unsaid, and the session it kept came
// back by nothing.
#[tokio::test]
async fn a_line_that_cannot_be_read_back_is_said_once_with_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "y1", &json!({}));
    stands_in(&store, dir.path(), ("s-y1", "LANE01"), "y1", &json!({}));
    looks(&skiff);
    let long = dir.path().join("comes-back").join("y2.json");
    let kept = fs::read(dir.path().join("comes-back").join("y1.json")).expect("y1's line");
    let mut padded = kept.clone();
    padded.extend(std::iter::repeat_n(b' ', 17_346 - kept.len()));
    fs::write(&long, padded).expect("a file too long to read back");
    fs::write(dir.path().join("comes-back").join("y3.json"), "{}").expect("a file that is no line");

    let before = crate::lines::said().len();
    looks(&skiff);
    looks(&skiff);
    let said = crate::lines::said()[before..].to_vec();
    let of = |name: &str| -> Vec<&String> {
        (said.iter())
            .filter(|line| line.contains(name) && line.contains("isn't read"))
            .collect()
    };
    let (too_long, no_line) = (of("y2.json"), of("y3.json"));
    assert_eq!(too_long.len(), 1, "said once over two looks: {said:?}");
    assert!(
        too_long[0].contains("17346 bytes"),
        "with its bytes: {too_long:?}"
    );
    assert_eq!(no_line.len(), 1, "and the one that is no line: {said:?}");
    assert!(
        of("y1.json").is_empty(),
        "nothing of a line that reads: {said:?}"
    );
}

/// What `skiff` answers one that asks which holds it keeps, as a
/// client reads the answer, or the words it refuses in.
fn kept_told(skiff: &Shared<Memory>) -> Result<Vec<Value>, String> {
    let asked: Request = serde_json::from_value(json!("HoldsKept")).expect("a node reads the ask");
    let said = serde_json::to_value(skiff.answer(asked)?).expect("an answer in JSON");
    Ok(said["HoldsKept"].as_array().expect("a list").clone())
}

/// Lays in `dir`'s kept folder the line an earlier boot left of the
/// hold `id`, whose session is `s-ID`, saying `again` where that is
/// no null.
fn left_by_a_boot(dir: &Path, id: &str, again: Value) {
    let mut kept = json!({"id": id, "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
                          "folder": "/home/skiff/harbour", "session": format!("s-{id}"),
                          "address": format!("LANE-{id}"), "parked": id == "d1"});
    if !again.is_null() {
        kept["again"] = again;
    }
    let kept = kept.to_string();
    fs::write(dir.join("comes-back").join(format!("{id}.json")), kept).expect("kept");
}

/// Skiff's node over `dir` with one hold that stands, `c1`, and the
/// lines an earlier boot left: `d1` never asked in this boot, `d2`
/// refused for good, `d3` refused for a cause that may pass, `d4`
/// begun again, which the hold `e4` resumes, and `d5` asked in
/// another boot; and `f1`, a line of this boot whose hold is gone.
/// With it, this boot's id as its lines say it.
fn keeping_what_a_boot_left(dir: &Path, store: &Memory) -> (Shared<Memory>, Value) {
    let skiff = keeping(dir, store);
    holds(dir, "c1", &json!({}));
    stands_in(store, dir, ("s-c1", "LANE01"), "c1", &json!({}));
    looks(&skiff);
    let boot = line(dir, "c1").expect("the hold is kept")["boot"].clone();
    let at = "2026-12-10T05:00:00Z";
    let refused = |why: &str| json!({"boot": boot, "at": at, "why": why});
    left_by_a_boot(dir, "d1", Value::Null);
    left_by_a_boot(dir, "d2", refused("its folder is gone"));
    let mut waits = refused("nowhere runs it");
    waits["waits"] = json!(2);
    waits["state"] = json!("stepping");
    left_by_a_boot(dir, "d3", waits);
    left_by_a_boot(dir, "d4", json!({"boot": boot, "at": at}));
    let mut another = refused("its folder is gone");
    another["boot"] = json!("one-before-that");
    left_by_a_boot(dir, "d5", another);
    holds(dir, "e4", &json!({"command": ["pi", "--session", "s-d4"]}));
    let gone = json!({"id": "f1", "boot": boot, "since": "2026-12-10T05:00:00Z",
                      "folder": "/home/skiff/harbour", "session": "s-f1", "address": "LANE-f1"});
    fs::write(dir.join("comes-back").join("f1.json"), gone.to_string()).expect("kept");
    (skiff, boot)
}

// On 10 December 2026 a boot's end was to be put to the person, and
// what the node would bring back after it was told by nothing but
// the files of a folder that on a room only the node's account
// reads. Asked, the node says each session it keeps a line of and
// how it stands, in one of five words a shell acts on.
#[tokio::test]
async fn a_node_asked_says_each_session_it_keeps_and_how_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, boot) = keeping_what_a_boot_left(dir.path(), &store);
    let told = kept_told(&skiff).expect("it answers");
    let of = |id: &str| {
        let named = |one: &&Value| one["session"] == json!(format!("s-{id}"));
        let one = told.iter().find(named).unwrap_or(&Value::Null);
        [&one["state"], &one["hold"], &one["was"]]
            .map(Value::to_string)
            .join(" ")
    };
    assert_eq!(
        of("c1"),
        r#""stands" "c1" null"#,
        "one in its hold: {told:?}"
    );
    assert_eq!(
        of("d1"),
        r#""waits" null "d1""#,
        "one not asked yet: {told:?}"
    );
    assert_eq!(
        of("d2"),
        r#""failed" null "d2""#,
        "one refused for good: {told:?}"
    );
    assert_eq!(
        of("d3"),
        r#""waits" null "d3""#,
        "one that may pass: {told:?}"
    );
    assert_eq!(
        of("d4"),
        r#""asked" "e4" "d4""#,
        "one begun again: {told:?}"
    );
    assert_eq!(
        of("d5"),
        r#""waits" null "d5""#,
        "another boot's ask: {told:?}"
    );
    assert_eq!(
        told.len(),
        6,
        "a line whose hold is gone is untold: {told:?}"
    );
    let waits = told
        .iter()
        .find(|one| one["was"] == json!("d3"))
        .expect("told");
    assert_eq!(
        waits["again"],
        json!({"boot": boot, "at": "2026-12-10T05:00:00Z", "why": "nowhere runs it",
               "waits": 2, "state": "stepping"}),
        "what its line keeps of the ask is told whole: {waits}"
    );
    let first = told
        .iter()
        .find(|one| one["was"] == json!("d1"))
        .expect("told");
    assert_eq!(
        [
            &first["address"],
            &first["folder"],
            &first["parked"],
            &first["boot"]
        ],
        [
            &json!("LANE-d1"),
            &json!("/home/skiff/harbour"),
            &json!(true),
            &json!("an-earlier-boot")
        ],
        "with what its line says of it: {first}"
    );
}

// A folder the node won't read tells nothing, and an empty list
// would read as «nothing comes back»: the ask is refused in words.
#[tokio::test]
async fn a_node_that_cannot_read_its_lines_refuses_the_ask_in_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_disk, named) = kept_disk(dir.path());
    let store = Memory::default();
    let skiff = keeping_in(dir.path(), &store, &named);
    let unmade = kept_told(&skiff).expect_err("a folder it was told and can't keep lines in");
    assert!(
        unmade.contains("isn't there") && unmade.contains(&named.display().to_string()),
        "an empty list would read as nothing being kept: {unmade}"
    );
    fs::create_dir(&named).expect("the folder");
    fs::set_permissions(&named, fs::Permissions::from_mode(0o750)).expect("opened to a group");
    let refused = kept_told(&skiff).expect_err("a folder open to a group is not read");
    assert!(
        refused.contains("can't be read") && refused.contains(&named.display().to_string()),
        "and the refusal names it: {refused}"
    );
}

// A line begins its session again after a boot, so the hold a line
// is kept of must run that session and no other. Read as a start
// reads a command, which errs toward a match, a hold kept the line
// of a session its command only ended in the id of, and a window
// that only views a host's session kept one too.
#[tokio::test]
async fn a_hold_keeps_no_line_by_a_word_that_only_ends_in_an_id_or_by_a_view() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(
        dir.path(),
        "y1",
        &json!({"command": ["pi", "--session", "x_s-y1"]}),
    );
    stands_unheld(&store, dir.path(), ("s-y1", "LANE01"));
    let views = json!({"command": ["mycelium", "--realm", "work", "attach", "--host", "h-1",
                                   "--session", "s-y2"]});
    holds(dir.path(), "y2", &views);
    stands_unheld(&store, dir.path(), ("s-y2", "LANE02"));
    let log = "/logs/2026-12-10T05-00-00-000Z_s-y3.jsonl";
    holds(
        dir.path(),
        "y3",
        &json!({"command": ["pi", "--session", log]}),
    );
    stands_unheld(&store, dir.path(), ("s-y3", "LANE03"));
    looks(&skiff);

    assert_eq!(
        line(dir.path(), "y1"),
        None,
        "a word that only ends in the id names another session"
    );
    assert_eq!(line(dir.path(), "y2"), None, "a view runs no session");
    let kept = line(dir.path(), "y3").expect("a log's path ending in the id names it");
    assert_eq!(kept["session"], json!("s-y3"), "{kept}");
}

/// What `told` says of the session `s-ID`: its state, the hold it is
/// in and the hold it was in, each as JSON writes it.
fn stood(told: &[Value], id: &str) -> String {
    let named = |one: &&Value| one["session"] == json!(format!("s-{id}"));
    let one = told.iter().find(named).unwrap_or(&Value::Null);
    [&one["state"], &one["hold"], &one["was"]]
        .map(Value::to_string)
        .join(" ")
}

// The hold said for a session begun again is one a hand joins, so
// it is said only where it can be no other: exactly one hold here
// names the session, by the very word, and is no view. Before, the
// first hold whose command so much as ended in the id was said.
#[tokio::test]
async fn a_session_begun_again_is_said_in_a_hold_only_where_one_alone_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "c1", &json!({}));
    stands_in(&store, dir.path(), ("s-c1", "LANE01"), "c1", &json!({}));
    looks(&skiff);
    let boot = line(dir.path(), "c1").expect("the hold is kept")["boot"].clone();
    let begun = json!({"boot": boot, "at": "2026-12-10T05:00:00Z"});
    for id in ["g1", "g2", "g3", "g4"] {
        left_by_a_boot(dir.path(), id, begun.clone());
    }
    let resuming = |word: &str| json!({"command": ["pi", "--session", word]});
    holds(dir.path(), "h1", &resuming("x_s-g1"));
    holds(dir.path(), "h2", &resuming("s-g2"));
    holds(dir.path(), "h3", &resuming("s-g2"));
    let views = json!({"command": ["mycelium", "--realm", "work", "attach", "--host", "h-1",
                                   "--session", "s-g3"]});
    holds(dir.path(), "h4", &views);
    holds(dir.path(), "h5", &resuming("s-g4"));

    let told = kept_told(&skiff).expect("it answers");
    assert_eq!(
        stood(&told, "g1"),
        r#""asked" null "g1""#,
        "a word ending in it: {told:?}"
    );
    assert_eq!(
        stood(&told, "g2"),
        r#""asked" null "g2""#,
        "two that name it: {told:?}"
    );
    assert_eq!(
        stood(&told, "g3"),
        r#""asked" null "g3""#,
        "a view of it: {told:?}"
    );
    assert_eq!(
        stood(&told, "g4"),
        r#""asked" "h5" "g4""#,
        "one alone: {told:?}"
    );
}

// Before a boot is put to the person a hand must say which sessions
// it would NOT bring back, and made that list by hand: a hold here
// that holds a session and has no line. The node says each as
// `unkept`, by the session that stands in it or, where none does,
// the one its command resumes; a hold that holds no session, and
// one whose session a line already tells, is told by nothing.
#[tokio::test]
async fn a_hold_with_a_session_and_no_line_is_told_as_unkept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _boot) = keeping_what_a_boot_left(dir.path(), &store);
    // Two stand in one hold, so it is neither's place and keeps no line.
    holds(dir.path(), "u1", &json!({}));
    stands_in(&store, dir.path(), ("s-u1", "LANE11"), "u1", &json!({}));
    stands_in(&store, dir.path(), ("s-u1b", "LANE12"), "u1", &json!({}));
    // Nobody stands in it, and no session it names stands at all.
    holds(
        dir.path(),
        "u2",
        &json!({"command": ["pi", "--session", "s-u2"]}),
    );
    // It holds no session.
    holds(dir.path(), "u3", &json!({"command": ["sh"]}));
    looks(&skiff);

    let told = kept_told(&skiff).expect("it answers");
    for (id, hold) in [("u1", "u1"), ("u1b", "u1"), ("u2", "u2")] {
        let said = format!(r#""unkept" "{hold}" null"#);
        assert_eq!(
            stood(&told, id),
            said,
            "{id} holds a session and has no line: {told:?}"
        );
    }
    let one = told
        .iter()
        .find(|one| one["session"] == json!("s-u1"))
        .expect("told");
    assert_eq!(
        [&one["address"], &one["folder"], &one["boot"]],
        [
            &json!("LANE11"),
            &json!(dir.path().join("harbour")),
            &Value::Null
        ],
        "with its address and its hold's folder, and no boot: {one}"
    );
    let unkept = |one: &&Value| one["state"] == json!("unkept");
    assert_eq!(
        told.iter().filter(unkept).count(),
        3,
        "a hold with no session, and one a line tells, is told by nothing: {told:?}"
    );
}

// A hold's command is its starter's own words, so one nobody stands
// in could name a session that stands in another hold and, begun
// before it, take that session's one `unkept` telling with its own
// hold's id and folder: a hand that joined the hold said joined
// another's program. The sessions that stand in holds are told
// first, and a command is read only for a session none of them
// tells.
#[tokio::test]
async fn a_hold_that_only_names_a_session_takes_no_telling_from_the_hold_it_stands_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    // Begun first, it names a session that stands in another hold.
    let naming = json!({"since": "2026-12-10T04:00:00Z", "command": ["pi", "--session", "s-r1"]});
    holds(dir.path(), "n1", &naming);
    // Two stand in this one, so it keeps no line of either.
    holds(dir.path(), "r1", &json!({}));
    stands_in(&store, dir.path(), ("s-r1", "LANE21"), "r1", &json!({}));
    stands_in(&store, dir.path(), ("s-r2", "LANE22"), "r1", &json!({}));
    looks(&skiff);

    let told = kept_told(&skiff).expect("it answers");
    assert_eq!(
        stood(&told, "r1"),
        r#""unkept" "r1" null"#,
        "it is told in the hold it stands in: {told:?}"
    );
    let named = |one: &&Value| one["session"] == json!("s-r1");
    assert_eq!(
        told.iter().filter(named).count(),
        1,
        "and told once: {told:?}"
    );
}

// A command's word after `--session` is whatever its starter wrote,
// and was told as a session's id as it stood: a person's sentence
// reached whoever read the answer. A command is read only for a word
// of an id's shape; one nobody stands in that names such an id is
// told with no address, since none is known.
#[tokio::test]
async fn a_command_whose_word_is_no_id_tells_no_session_unkept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    for (id, word) in [("w1", "fix it; then rest"), ("w2", "s-w2")] {
        holds(
            dir.path(),
            id,
            &json!({"command": ["pi", "--session", word]}),
        );
    }
    looks(&skiff);

    let told = kept_told(&skiff).expect("it answers");
    assert_eq!(
        stood(&told, "w2"),
        r#""unkept" "w2" null"#,
        "an id is told: {told:?}"
    );
    assert!(
        told[0].get("address").is_none(),
        "with no address where nobody stands in its hold: {told:?}"
    );
    assert_eq!(told.len(), 1, "words that are no id tell nothing: {told:?}");
}

// A folder a boot took is made again only where its line says the
// folder it lay in is the place it was, so a line keeps that: the
// device the folder it lies in is on, the number that folder goes
// by, the kind of filesystem it is on and its id, and the account
// that owns the hold's folder. The system is asked by a thread no
// look waits on, so the line keeps it at a look after the first.
#[tokio::test]
async fn a_line_keeps_where_its_holds_folder_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    fs::create_dir_all(dir.path().join("harbour")).expect("the folder its hold runs in");
    holds(dir.path(), "k1", &json!({}));
    stands_in(&store, dir.path(), ("s-k1", "LANE31"), "k1", &json!({}));
    let mut kept = Value::Null;
    for _ in 0..300 {
        looks(&skiff);
        kept = line(dir.path(), "k1").expect("the hold is kept");
        if kept["stood"].get("inode").is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let found = fs::metadata(dir.path()).expect("the folder it lies in");
    // Off 64-bit Linux a line keeps no kind the system says, but 0.
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    let kind = json!(
        rustix::fs::statfs(dir.path())
            .expect("its filesystem")
            .f_type
    );
    #[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
    let kind = json!(0);
    let filesystem = rustix::fs::statvfs(dir.path())
        .expect("its filesystem")
        .f_fsid;
    assert_eq!(
        kept["stood"],
        json!({"under": found.dev(), "owner": found.uid(), "inode": found.ino(),
               "kind": kind, "filesystem": filesystem}),
        "where its folder stood: {kept}"
    );
}

// The folder a hold's folder lies in may be one this account passes
// through and can't list, as another account's folder often is. The
// node asks where it stands by looking at it, never by reading it,
// so such a line keeps the folder's own number and its filesystem
// as any other does, and isn't left on its device alone.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_line_keeps_where_its_folder_stood_in_a_folder_its_account_can_only_pass_through() {
    if rustix::process::geteuid().is_root() {
        // Root reads every folder, so nothing here tells the two apart.
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let quay = dir.path().join("quay");
    fs::create_dir_all(quay.join("harbour")).expect("the folder its hold runs in");
    fs::set_permissions(&quay, fs::Permissions::from_mode(0o300)).expect("passed through alone");
    holds(dir.path(), "k2", &json!({"folder": quay.join("harbour")}));
    stands_in(&store, dir.path(), ("s-k2", "LANE32"), "k2", &json!({}));
    let mut kept = Value::Null;
    for _ in 0..300 {
        looks(&skiff);
        kept = line(dir.path(), "k2").expect("the hold is kept");
        if kept["stood"].get("inode").is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let found = fs::metadata(&quay).expect("the folder it lies in");
    fs::set_permissions(&quay, fs::Permissions::from_mode(0o700)).expect("its own again");

    assert_eq!(
        kept["stood"]["inode"],
        json!(found.ino()),
        "the number the folder it lies in goes by: {kept}"
    );
}

// A session an agents' machine began in a tree cut for its zone comes back
// in that tree only by its name and zone, which its node keeps with its
// lines as it starts it, and one whose first cut failed began with no tree,
// which its hold is marked with. Until this a line kept neither, so every
// such session was begun again at home. A line keeps the tree for as long
// as its session stands in the hold, whatever becomes of the file, and the
// mark once it is seen.
#[tokio::test]
async fn a_line_keeps_the_tree_its_hold_was_cut_and_whether_it_began_with_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let held = dir.path().join("held");
    let rows = json!({"name": "sprout-1796900000000-0a1b2c3d", "zone": "areas/rows"});
    let oars = json!({"name": "sprout-1796900000001-0a1b2c3e", "zone": "areas/oars"});
    for (id, session, address) in [
        ("7ee00001", "0e61", "LANE01"),
        ("7ee00002", "0e62", "LANE02"),
        ("7ee00003", "0e63", "LANE03"),
    ] {
        holds(dir.path(), id, &json!({}));
        stands_in(&store, dir.path(), (session, address), id, &json!({}));
    }
    let lines = dir.path().join("comes-back");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&lines)
        .expect("the folder its lines are kept in");
    fs::write(lines.join("7ee00001.tree"), rows.to_string()).expect("its tree is kept");
    fs::write(lines.join("7ee00002.tree"), oars.to_string()).expect("its tree is kept");
    fs::write(held.join("7ee00002.stood"), "").expect("it is marked");
    looks(&skiff);

    let kept = |id: &str| line(dir.path(), id).expect("its line is kept");
    let (cut, stood, plain) = (kept("7ee00001"), kept("7ee00002"), kept("7ee00003"));
    assert_eq!(
        (&cut["tree"], cut.get("treeless")),
        (&rows, None),
        "the tree its node kept with its lines: {cut}"
    );
    assert_eq!(
        (&stood["tree"], &stood["treeless"]),
        (&oars, &json!(true)),
        "and that it began with none, where its hold is marked so: {stood}"
    );
    assert_eq!(
        (plain.get("tree"), plain.get("treeless")),
        (None, None),
        "a hold cut no tree keeps neither word: {plain}"
    );
    fs::remove_file(lines.join("7ee00001.tree")).expect("it goes");
    fs::remove_file(held.join("7ee00002.stood")).expect("it goes");
    stands_in(
        &store,
        dir.path(),
        ("0e61", "LANE01"),
        "7ee00001",
        &json!({"busy": true}),
    );
    looks(&skiff);
    let (cut, stood) = (kept("7ee00001"), kept("7ee00002"));
    assert_eq!(
        cut["tree"], rows,
        "kept while its session stands there: {cut}"
    );
    assert_eq!(stood["treeless"], json!(true), "as the mark is: {stood}");
}

// A fenced command of the node's own account can write the holds
// folder on a machine where a session writes its own files there,
// and until this a line took its tree from a file in it, whoever
// wrote that: a tree laid there for any hold was believed after a
// boot, and its session begun in a tree another had written. The
// node keeps the tree with its lines, where no fenced command
// writes, and reads none from the holds folder.
#[tokio::test]
async fn a_tree_laid_in_the_holds_folder_is_read_into_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "7ee00011", &json!({}));
    stands_in(
        &store,
        dir.path(),
        ("0e71", "LANE11"),
        "7ee00011",
        &json!({}),
    );
    let laid = json!({"name": "sprout-1796900000009-0a1b2c4f", "zone": "areas/oars"});
    fs::write(dir.path().join("held/7ee00011.tree"), laid.to_string()).expect("it is laid");
    looks(&skiff);
    let kept = line(dir.path(), "7ee00011").expect("its line is kept");
    assert_eq!(
        kept.get("tree"),
        None,
        "what lies in the holds folder names no tree to its line: {kept}"
    );
}

// A tree is kept from before its holder starts, so one may be left
// for a hold that never held or whose line was never kept. A look
// takes it away once its hold lies here no longer and it is ten
// minutes old; a younger one may be of a start whose holder has yet
// to hold, and one whose hold lies here is its line's to read.
#[tokio::test]
async fn a_tree_kept_for_a_hold_that_lies_here_no_longer_goes_ten_minutes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    let folder = dir.path().join("comes-back");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    holds(dir.path(), "7ee00021", &json!({}));
    let rows = json!({"name": "sprout-1796900000000-0a1b2c3d", "zone": "areas/rows"});
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(11 * 60);
    for (id, old) in [("7ee00021", true), ("7ee00022", true), ("7ee00023", false)] {
        let tree = folder.join(format!("{id}.tree"));
        fs::write(&tree, rows.to_string()).expect("its tree is kept");
        if old {
            let kept = fs::File::options()
                .write(true)
                .open(&tree)
                .expect("it opens");
            kept.set_modified(long_ago).expect("it is aged");
        }
    }
    looks(&skiff);
    let left = |id: &str| folder.join(format!("{id}.tree")).exists();
    assert_eq!(
        (left("7ee00021"), left("7ee00022"), left("7ee00023")),
        (true, false, true),
        "only the old one whose hold lies here no longer goes"
    );
}
