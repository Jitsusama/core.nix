//! The archive of a quest's scratch that a carry's done file names
//! beside it, as a worker given the quest is sent it: by its name
//! alone, where it lies beside the done file, and only of a carry
//! going to that worker; what a done file that says its scratch
//! in another shape still names; and the log its session's file was
//! rolled from, named the same way.

use super::*;

/// The folder of skiff's own carries in the handover of the quest it
/// shares, made.
fn carries_of(skiff: &Machine) -> PathBuf {
    let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
    let folder = handover.join("skiff");
    fs::create_dir_all(&folder).expect("made");
    folder
}

/// Lays an empty file of `len` bytes at `path`.
fn sized(path: &Path, len: u64) {
    let file = fs::File::create(path).expect("made");
    file.set_len(len).expect("sized");
}

/// Lays in `folder` the done file of `session`, which names one
/// tree's bundle and says `scratch` of its quest's scratch, and the
/// mark of its carry going to `machine`.
fn carry_going(folder: &Path, session: &str, scratch: &str, machine: &str) {
    let trees = format!(r#"[{{"bundle":"{session}.bundle"}}]"#);
    let says = format!(r#"{{"session":"{session}","trees":{trees},"scratch":{scratch}}}"#);
    fs::write(folder.join(format!("{session}.done.json")), &says).expect("written");
    let going = format!("{session}\n{machine}\n{}\n", content(says.as_bytes()).hash);
    fs::write(folder.join(format!("{session}.going")), going).expect("marked");
}

/// What skiff says of the quest's files to tern, a worker given it
/// to write, at its link's first look.
fn said_to_tern(skiff: &Machine) -> BTreeSet<String> {
    let tern = Machine::new("tern");
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
    skiff.places.give_to_write("tern", QUEST).expect("given");
    let mut near = skiff.exchange(&tern).for_worker();
    holds_said(&mut near)
}

/// The key of the file `name` among skiff's carries.
fn key(name: &str) -> String {
    format!("scratch/{HANDOVER}/skiff/{name}")
}

#[test]
fn a_done_file_that_says_its_scratch_in_another_shape_still_names_its_trees() {
    const SHAPES: [&str; 6] = [
        "null",
        "7",
        "[]",
        r#""an archive""#,
        r#"{"file":7}"#,
        r#"{"files":3}"#,
    ];
    let skiff = Machine::new("skiff");
    shared(&skiff, QUEST, "# Given\n");
    let folder = carries_of(&skiff);
    for (at, scratch) in SHAPES.iter().enumerate() {
        let session = format!("shape-{at}");
        sized(
            &folder.join(format!("{session}.bundle")),
            WORKER_LARGEST + 1,
        );
        carry_going(&folder, &session, scratch, "tern");
    }

    let said = said_to_tern(&skiff);
    for (at, scratch) in SHAPES.iter().enumerate() {
        let bundle = key(&format!("shape-{at}.bundle"));
        assert!(
            said.contains(&bundle),
            "a done file whose scratch reads {scratch} names its tree's bundle: {said:?}"
        );
    }
}

#[test]
fn a_scratch_archive_is_named_by_its_name_alone_and_never_by_a_path() {
    const PATHS: [(&str, &str); 3] = [
        ("beside", "./beside.scratch.tar"),
        ("around", "../skiff/around.scratch.tar"),
        ("under", "out/../under.scratch.tar"),
    ];
    let skiff = Machine::new("skiff");
    shared(&skiff, QUEST, "# Given\n");
    let folder = carries_of(&skiff);
    for (session, path) in PATHS {
        sized(
            &folder.join(format!("{session}.scratch.tar")),
            WORKER_LARGEST + 1,
        );
        let scratch = format!(r#"{{"file":"{path}"}}"#);
        carry_going(&folder, session, &scratch, "tern");
    }

    let said = said_to_tern(&skiff);
    for (session, path) in PATHS {
        let archive = key(&format!("{session}.scratch.tar"));
        assert!(
            !said.contains(&archive),
            "a done file that says {path} names no file to send: {said:?}"
        );
    }
}

#[test]
fn a_worker_is_sent_the_scratch_archive_a_carry_going_to_it_names() {
    // One past what a worker is sent of any scratch file, and one past
    // what it is sent of a handover's file that no done file names.
    const GOING: [(&str, u64); 2] = [("large", WORKER_LARGEST + 1), ("small", HANDED_LARGEST + 1)];
    let skiff = Machine::new("skiff");
    shared(&skiff, QUEST, "# Given\n");
    let folder = carries_of(&skiff);
    for (session, len) in GOING.into_iter().chain([("away", WORKER_LARGEST + 1)]) {
        let archive = format!("{session}.scratch.tar");
        sized(&folder.join(&archive), len);
        let scratch = format!(r#"{{"file":"{archive}","files":3,"bytes":{len},"stayed":[]}}"#);
        let machine = if session == "away" { "gull" } else { "tern" };
        carry_going(&folder, session, &scratch, machine);
    }

    let said = said_to_tern(&skiff);
    for (session, _) in GOING {
        let archive = key(&format!("{session}.scratch.tar"));
        assert!(
            said.contains(&archive),
            "the archive of a carry going to the worker is said to it: {said:?}"
        );
    }
    assert!(
        !said.contains(&key("away.scratch.tar")),
        "and not that of a carry going to another machine: {said:?}"
    );
}

// A session leaves with its log rolled, so little crosses before it
// starts where it goes, and the log that one was rolled from follows.
// It is as long as a session is old, so a worker is sent it only as
// the done file names it.
#[test]
fn a_worker_is_sent_the_log_a_carry_going_to_it_says_its_sessions_file_was_rolled_from() {
    // Each session, what its done file says of its session's parent,
    // and whether that names the log beside it.
    const SAID: [(&str, &str, bool); 5] = [
        (
            "rolled",
            r#"{"file":"rolled.parent.jsonl.gz","bytes":7}"#,
            true,
        ),
        ("unsized", r#"{"file":"unsized.parent.jsonl.gz"}"#, true),
        (
            "around",
            r#"{"file":"../skiff/around.parent.jsonl.gz"}"#,
            false,
        ),
        ("bare", r#""bare.parent.jsonl.gz""#, false),
        ("whole", "null", false),
    ];
    let skiff = Machine::new("skiff");
    shared(&skiff, QUEST, "# Given\n");
    let folder = carries_of(&skiff);
    for (session, parent, _) in SAID {
        let log = format!("{session}.parent.jsonl.gz");
        sized(&folder.join(log), WORKER_LARGEST + 1);
        // A done file says its scratch before its session's parent.
        let scratch = format!(r#"null,"sessionParent":{parent}"#);
        carry_going(&folder, session, &scratch, "tern");
    }

    let said = said_to_tern(&skiff);
    for (session, parent, named) in SAID {
        let log = key(&format!("{session}.parent.jsonl.gz"));
        assert_eq!(
            said.contains(&log),
            named,
            "a done file whose sessionParent reads {parent} names the log: {said:?}"
        );
    }
}

// A carried session's arrival unpacks the archive of its scratch and
// unlinks the copy, so the scratch stands where it landed once and
// not twice. Were the share to lay the archive there again, or to
// take the removal to the machine left, the arrival could do neither.
#[test]
fn a_scratch_archive_unlinked_where_it_landed_is_not_laid_again_and_stays_where_it_was_left() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&skiff, QUEST, "# Given\n");
    let folder = carries_of(&skiff);
    let archive = "moved.scratch.tar";
    fs::write(folder.join(archive), "an archive\n").expect("written");
    let scratch = format!(r#"{{"file":"{archive}","files":1,"bytes":11,"stayed":[]}}"#);
    carry_going(&folder, "moved", &scratch, "tern");
    skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
    skiff.places.give_to_write("tern", QUEST).expect("given");
    let ends = || (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
    let (mut near, mut far) = ends();
    talked_out(&mut near, &mut far);
    let landed = scratch_of(&tern, &format!("{HANDOVER}/skiff/{archive}"));
    fs::remove_file(&landed).expect("the archive landed, and is unlinked there");
    talked_out(&mut near, &mut far);
    drop((near, far));
    // Their link begun again finds what the one before left.
    let (mut near, mut far) = ends();
    talked_out(&mut near, &mut far);
    let left = fs::read_to_string(folder.join(archive)).ok();
    assert_eq!(
        (landed.exists(), left.as_deref()),
        (false, Some("an archive\n")),
        "an archive unlinked where it landed was laid there again, or went from where \
         it was left"
    );
    // A carry of the session made again writes its archive anew.
    fs::write(folder.join(archive), "an archive made again\n").expect("written again");
    talked_out(&mut near, &mut far);
    assert_eq!(
        fs::read_to_string(&landed).ok().as_deref(),
        Some("an archive made again\n"),
        "an archive written anew where it was left lands again"
    );
}
