//! Which lines of its own links file a node follows, in cases:
//! that a way stays only under a note that names a machine root's
//! arming file names beside the book, at the place that file says;
//! that no arming file bears out none; and that another links file
//! is read as it says.

use std::collections::BTreeSet;
use std::fs;

use super::acts::{may, outside};
use crate::node::stops_starts::armed::{Armed, May};
use crate::node::stops_starts::borne::{borne_by, read_borne};

/// Root's arming file naming osprey beside the book, at the place
/// `osprey-vm`, and kestrel as a make of the book.
fn armed() -> Armed {
    let mut names: May = may(&["kestrel"]);
    names.insert("osprey".to_owned(), Some(outside()));
    Armed::On(names)
}

/// `places`, each its own.
fn places(places: &[&str]) -> BTreeSet<String> {
    places.iter().map(|one| (*one).to_owned()).collect()
}

// A node follows a way of its own links file only where root's
// arming file bears it out: the note above it names a machine that
// file names beside the book, and the way leads to the place that
// file says. The file lies where a session of the node's own user
// can write, and a line of it names a program the node runs, so a
// way to another place, a way under another machine's note, a way
// under no note and a way for a make of the book are each no line
// of the file as discovery follows it, whether root's file names a
// mark or none. A note and a blank line stay as they are.
#[test]
fn a_way_of_its_own_links_file_is_followed_only_where_roots_file_bears_it_out() {
    let said = "# osprey 100\np:osprey-vm\n";
    assert_eq!(
        borne_by(said, &armed(), false),
        (said.to_owned(), places(&[])),
        "the way the node laid for the machine root names, at the place root says"
    );
    for (said, borne, unborne) in [
        ("# osprey 100\np:elsewhere\n", "# osprey 100\n", "elsewhere"),
        ("# gull 100\np:osprey-vm\n", "# gull 100\n", "osprey-vm"),
        ("# gull 100\np:gull-vm\n", "# gull 100\n", "gull-vm"),
        ("p:osprey-vm\n", "", "osprey-vm"),
        ("  p:osprey-vm\n", "", "osprey-vm"),
        (
            "# kestrel 100\np:kestrel-vm\n",
            "# kestrel 100\n",
            "kestrel-vm",
        ),
        (
            "# osprey 100\n\np:osprey-vm\np:osprey-vm",
            "# osprey 100\n\np:osprey-vm\n",
            "osprey-vm",
        ),
    ] {
        assert_eq!(
            borne_by(said, &armed(), false),
            (borne.to_owned(), places(&[unborne])),
            "the file {said:?}"
        );
    }
    for (said, borne, unborne) in [
        ("# osprey 100\np:elsewhere\n", "# osprey 100\n", "elsewhere"),
        ("p:gull-vm\n", "", "gull-vm"),
        (
            "# kestrel 100\np:kestrel-vm\n",
            "# kestrel 100\n",
            "kestrel-vm",
        ),
    ] {
        assert_eq!(
            borne_by(said, &armed(), true),
            (borne.to_owned(), places(&[unborne])),
            "the file {said:?}, root's file naming a mark"
        );
    }
    let both = "# gull 100\nevil:gull-vm\n# osprey 100\np:osprey-vm\n";
    assert_eq!(
        borne_by(both, &armed(), false),
        (
            "# gull 100\n# osprey 100\np:osprey-vm\n".to_owned(),
            places(&["gull-vm"])
        ),
        "the one way root's file bears out stays, each line ended as it was"
    );
    for unarmed in [Armed::Off, Armed::Untaken("it is half written".to_owned())] {
        assert_eq!(
            borne_by(said, &unarmed, false),
            ("# osprey 100\n".to_owned(), places(&["osprey-vm"])),
            "{unarmed:?} bears out none"
        );
    }
}

// A machine the node started by a mark is one root's file doesn't
// name, and its line stays in the node's own links file for as
// long as a line of root's file names a mark, so its way is
// followed for as long: under a note that names a machine, to
// whatever place it leads, beside a way root's file bears out.
#[test]
fn a_way_to_a_machine_roots_file_doesnt_name_is_followed_while_it_names_a_mark() {
    let said = "# gull 100\np:gull-vm\n# osprey 100\np:osprey-vm\n";
    assert_eq!(
        borne_by(said, &armed(), true),
        (said.to_owned(), places(&[])),
        "gull is named by no line of root's file, which names a mark"
    );
}

// Discovery reads the node's own file through that: the file
// named `started` in a folder named `stops-and-starts`. A test
// can lay no arming file root owns, so none of its ways is
// followed there, and a links file by any other name is read as
// it says.
#[test]
fn only_the_nodes_own_links_file_is_held_to_roots_file() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("stops-and-starts");
    fs::create_dir(&folder).expect("the folder");
    let said = "# osprey 100\np:osprey-vm\n";
    for file in [
        folder.join("started"),
        folder.join("vias"),
        dir.path().join("started"),
    ] {
        fs::write(&file, said).expect("the file is laid");
    }
    assert_eq!(
        read_borne(&folder.join("started")).as_deref(),
        Ok("# osprey 100\n"),
        "the node's own, with no arming file of root's that names osprey there"
    );
    assert_eq!(
        read_borne(&folder.join("vias")).as_deref(),
        Ok(said),
        "another file of that folder"
    );
    assert_eq!(
        read_borne(&dir.path().join("started")).as_deref(),
        Ok(said),
        "a file of that name in another folder"
    );
}
