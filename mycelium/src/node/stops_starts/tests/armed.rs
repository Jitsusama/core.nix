//! The file that arms a node, in cases: what it must read and whose
//! it must be to be taken, that nothing else is, and what the node's
//! log is told as the arming comes, changes and goes.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::node::stops_starts::armed::{Armed, Arming, May, Outside, armed, armed_as};

/// This test's own user, which stands for root where a case lays a
/// file that is taken: a test can lay nothing as root.
pub(super) fn me() -> u32 {
    rustix::process::getuid().as_raw()
}

/// Sets the mode of `path`.
pub(super) fn mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("its mode");
}

/// A folder under `dir` held as root's would be, and the file in it
/// that would arm a node, not yet laid.
pub(super) fn folder(dir: &Path) -> PathBuf {
    let folder = dir.join("mycelium");
    fs::create_dir(&folder).expect("the folder");
    mode(&folder, 0o755);
    folder.join("stops-and-starts")
}

/// Lays `said` in `file` as root would.
pub(super) fn lay(file: &Path, said: &str) {
    fs::write(file, said).expect("the file");
    mode(file, 0o644);
}

/// The machines `names`, each one the node's book holds.
fn booked<'a>(names: impl IntoIterator<Item = &'a str>) -> May {
    names
        .into_iter()
        .map(|one| (one.to_owned(), None))
        .collect()
}

/// The machines `names` as the file says them.
fn names(names: &[&str]) -> Armed {
    Armed::On(booked(names.iter().copied()))
}

// No file is off, and so is no folder: a node nobody armed acts on
// nothing, and says nothing of it.
#[test]
fn no_file_and_no_folder_arm_no_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = dir.path().join("mycelium").join("stops-and-starts");
    assert_eq!(armed_as(&nowhere, me()), Armed::Off, "no folder");
    let file = folder(dir.path());
    assert_eq!(armed_as(&file, me()), Armed::Off, "no file");
}

// The file says the word on its first line and then the machines the
// node may stop, a name a line: the word alone arms it on no machine.
#[test]
fn the_file_names_the_machines_a_node_may_stop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    for (said, may) in [
        ("armed\nkestrel\nosprey\n", names(&["kestrel", "osprey"])),
        ("armed\nosprey\nkestrel", names(&["kestrel", "osprey"])),
        ("armed\nkestrel\nkestrel\n", names(&["kestrel"])),
        ("armed\n", names(&[])),
        ("armed", names(&[])),
    ] {
        lay(&file, said);
        assert_eq!(armed_as(&file, me()), may, "the file {said:?}");
    }
}

// A machine the node's book doesn't hold is named with what a line
// of the book would say of it: the place its provider knows it by
// and whom it was made for, one blank between each.
#[test]
fn a_line_says_the_place_and_the_asker_of_a_machine_outside_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    lay(&file, "armed\nkestrel\nosprey zone-a/osprey-vm TERN01\n");
    let outside = Outside {
        place: "zone-a/osprey-vm".to_owned(),
        asker: "TERN01".to_owned(),
        maker: None,
    };
    let mut may = booked(["kestrel"]);
    may.insert("osprey".to_owned(), Some(outside));
    assert_eq!(armed_as(&file, me()), Armed::On(may));
    for said in [
        "osprey osprey-vm",
        "osprey  osprey-vm TERN01",
        "osprey osprey-vm  TERN01",
        "osprey osprey-vm TERN01 ",
        "osprey -osprey-vm TERN01",
        "osprey osprey;vm TERN01",
        "osprey osprey-vm person",
        "osprey osprey-vm Person",
        "osprey osprey-vm unknown",
        "osprey osprey-vm TERN-01",
    ] {
        lay(&file, &format!("armed\n{said}\n"));
        assert!(
            matches!(armed_as(&file, me()), Armed::Untaken(_)),
            "the line {said:?} is {:?}",
            armed_as(&file, me())
        );
    }
}

// A line of a machine outside the book may say a fourth word, the
// machine whose node made it, where that isn't this node: three
// words say none. A fourth word that could be no machine's name,
// and a word after it, leave the file untaken, in words of the
// maker.
#[test]
fn a_line_may_say_the_maker_of_a_machine_outside_the_book_as_its_fourth_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    lay(&file, "armed\nosprey zone-a/osprey-vm TERN01 kestrel\n");
    let outside = Outside {
        place: "zone-a/osprey-vm".to_owned(),
        asker: "TERN01".to_owned(),
        maker: Some("kestrel".to_owned()),
    };
    let may = May::from([("osprey".to_owned(), Some(outside))]);
    assert_eq!(armed_as(&file, me()), Armed::On(may));
    for said in [
        "osprey osprey-vm TERN01 kes/trel",
        "osprey osprey-vm TERN01  kestrel",
        "osprey osprey-vm TERN01 kestrel ",
        "osprey osprey-vm TERN01 kestrel harbour",
    ] {
        lay(&file, &format!("armed\n{said}\n"));
        let read = armed_as(&file, me());
        assert!(
            matches!(&read, Armed::Untaken(why) if why.contains("a maker that could be none")),
            "the line {said:?} is {read:?}"
        );
    }
}

// Nothing half written or mistyped arms a node: another word, no
// word, a blank line, a line that could be no machine's name, a file
// that isn't text and one too long are each a file not taken.
#[test]
fn only_the_word_and_names_read_whole_are_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    for said in [
        "",
        "\n",
        "dry\nkestrel\n",
        "kestrel\n",
        "ARMED\nkestrel\n",
        " armed\nkestrel\n",
        "armed \nkestrel\n",
        "armed\n\nkestrel\n",
        "armed\nkestrel\n\n",
        "armed\nkes trel\n",
        "armed\nkestrel osprey\n",
        "armed\n../kestrel\n",
    ] {
        lay(&file, said);
        assert!(
            matches!(armed_as(&file, me()), Armed::Untaken(_)),
            "the file {said:?} is {:?}",
            armed_as(&file, me())
        );
    }
    fs::write(&file, [0xff, 0xfe]).expect("a file that isn't text");
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(_)),
        "a file that isn't text"
    );
    let long = format!("armed\n{}", "kestrel\n".repeat(10_000));
    lay(&file, &long);
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(why) if why.contains("more than")),
        "a file too long to read whole"
    );
    let crowd: Vec<String> = (0..600).map(|nth| format!("tern-{nth}")).collect();
    lay(&file, &format!("armed\n{}\n", crowd.join("\n")));
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(why) if why.contains("more than")),
        "a file that names more machines than a node is armed for"
    );
}

// Only root's file arms a node: the node's own user, whom every
// session of it runs as, lays nothing that is taken, in root's
// folder or its own; nor does a file or a folder its group may
// write, where another could lay or swap the file.
#[test]
fn a_file_or_a_folder_another_owns_or_may_write_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    lay(&file, "armed\nkestrel\n");
    assert_eq!(armed_as(&file, me()), names(&["kestrel"]), "its owner's");
    assert!(
        matches!(armed_as(&file, me() + 1), Armed::Untaken(why) if why.contains("owns")),
        "a file another than the one it is taken from owns"
    );
    if me() != 0 {
        assert!(
            matches!(armed(&file), Armed::Untaken(why) if why.contains("than root owns")),
            "a file the node's own user laid, read as a node reads it"
        );
    } else {
        // Past what a test's run holds back of a case that passes,
        // so the log of a run as root shows what was not held.
        let said = concat!(
            "a_file_or_a_folder_another_owns_or_may_write_is_not_taken judged nothing: ",
            "run as root, whose own file is root's, so none the node's user laid is read\n"
        );
        io::stderr().write_all(said.as_bytes()).expect("said aloud");
    }
    mode(&file, 0o664);
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(why) if why.contains("may write it")),
        "a file its group may write"
    );
    mode(&file, 0o644);
    mode(file.parent().expect("its folder"), 0o775);
    assert!(
        matches!(
            armed_as(&file, me()),
            Armed::Untaken(why) if why.contains("may write its folder")
        ),
        "a file in a folder its group may write"
    );
}

// The file is taken past no link and under one name: a link where
// it or its folder goes, a folder in its place and a file with a
// second name are each a file not taken, so no file laid elsewhere
// for another end is read as the one that arms a node.
#[test]
fn a_file_is_taken_past_no_link_and_under_one_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = folder(dir.path());
    let elsewhere = dir.path().join("elsewhere");
    lay(&elsewhere, "armed\nkestrel\n");
    std::os::unix::fs::symlink(&elsewhere, &file).expect("a link where the file goes");
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(_)),
        "a file read through a link: {:?}",
        armed_as(&file, me())
    );
    fs::remove_file(&file).expect("the link taken away");
    fs::hard_link(&elsewhere, &file).expect("a second name for a file");
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(why) if why.contains("another name")),
        "a file with a second name"
    );
    fs::remove_file(&elsewhere).expect("the other name taken away");
    assert_eq!(
        armed_as(&file, me()),
        names(&["kestrel"]),
        "a file under one name"
    );
    let linked = dir.path().join("linked");
    let within = file.parent().expect("its folder");
    std::os::unix::fs::symlink(within, &linked).expect("a link where the folder goes");
    assert!(
        matches!(
            armed_as(&linked.join("stops-and-starts"), me()),
            Armed::Untaken(_)
        ),
        "a file in a folder a link stands for"
    );
    fs::remove_file(&file).expect("the file taken away");
    fs::create_dir(&file).expect("a folder in its place");
    assert!(
        matches!(armed_as(&file, me()), Armed::Untaken(_)),
        "a folder where the file goes"
    );
}

// The log is told of the arming once as it changes and at no look
// between: that root armed the node and for which machines, that
// the file isn't taken and why, and that no file arms it any more.
// A node never armed is told nothing.
#[test]
fn its_log_is_told_of_the_arming_only_as_it_changes() {
    let mut arming = Arming::default();
    assert_eq!(arming.take(Armed::Off), (None, None), "a node nobody armed");
    let two = booked(["kestrel", "osprey"]);
    let (may, said) = arming.take(Armed::On(two.clone()));
    assert_eq!(may, Some(two.clone()), "the machines it may stop");
    let said = said.expect("its log is told as it is armed");
    assert!(
        said.contains("root armed it") && said.contains("kestrel, osprey"),
        "it says who armed it and for which machines: {said}"
    );
    assert_eq!(
        arming.take(Armed::On(two.clone())),
        (Some(two), None),
        "the same at the next look is said no more"
    );
    let (may, said) = arming.take(Armed::Untaken(
        "its group or anyone may write it".to_owned(),
    ));
    assert_eq!(may, None, "a file not taken arms it for nothing");
    assert!(
        said.is_some_and(|said| said.contains("isn't taken") && said.contains("may write it")),
        "it says the file isn't taken and why"
    );
    let one = booked(["kestrel"]);
    let (_, said) = arming.take(Armed::On(one));
    assert!(
        said.is_some_and(|said| said.contains("kestrel") && !said.contains("osprey")),
        "a name taken out is said"
    );
    let (may, said) = arming.take(Armed::Off);
    assert_eq!(may, None, "no file arms it for nothing");
    assert!(
        said.is_some_and(|said| said.contains("any more")),
        "it says no file arms it any more"
    );
    let dozen: Vec<String> = (0..12).map(|nth| format!("tern-{nth:02}")).collect();
    let (_, said) = arming.take(Armed::On(booked(dozen.iter().map(String::as_str))));
    let said = said.expect("its log is told");
    assert!(
        said.contains("tern-07") && !said.contains("tern-08") && said.contains("4 more"),
        "it names eight and counts the rest: {said}"
    );
}
