//! The archive of a quest's scratch that a carry's done file names
//! beside it, as a worker given the quest is sent it: by its name
//! alone, where it lies beside the done file, and only of a carry
//! going to that worker; and what a done file that says its scratch
//! in another shape still names.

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
