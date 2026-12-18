//! The placers whose lists an armed node believes, in cases: what
//! root's file must read to be taken, the bounds it is held to,
//! that it names none where the node isn't armed, and that an
//! armed node whose file isn't taken acts on nothing.

use std::path::{Path, PathBuf};

use super::acts::may;
use super::armed::{folder, lay, me, mode};
use crate::node::stops_starts::armed::{Armed, Arming};
use crate::node::stops_starts::listed_by::{
    LISTS_MOST, ListedBy, PLACERS_MOST, Placers, listed_by_as, taken,
};

/// The file under `dir` that would name the placers, in a folder
/// held as root's would be, not yet laid.
fn listed_by_at(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("listed-by")
}

/// The placers' machines `named`, each with how many its list
/// keeps at the most.
pub(super) fn placers(named: &[(&str, usize)]) -> Placers {
    let each = named.iter().map(|(name, most)| ((*name).to_owned(), *most));
    each.collect()
}

// The file says its word on its first line and then a placer's
// machine a line, with how many machines its list keeps at the
// most: the word alone names none, and so does no file. A machine
// named twice is taken as its last line says.
#[test]
fn the_file_names_each_placers_machine_and_how_many_its_list_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = listed_by_at(dir.path());
    assert_eq!(listed_by_as(&file, me()), ListedBy::Off, "no file");
    let most = format!("listed-by\nheron {LISTS_MOST}\n");
    for (said, named) in [
        (
            "listed-by\nheron 12\nskiff 4\n",
            placers(&[("heron", 12), ("skiff", 4)]),
        ),
        ("listed-by\nheron 12", placers(&[("heron", 12)])),
        ("listed-by\nheron 12\nheron 3\n", placers(&[("heron", 3)])),
        ("listed-by\nheron 1\n", placers(&[("heron", 1)])),
        (most.as_str(), placers(&[("heron", LISTS_MOST)])),
        ("listed-by\n", placers(&[])),
        ("listed-by", placers(&[])),
    ] {
        lay(&file, said);
        assert_eq!(
            listed_by_as(&file, me()),
            ListedBy::On(named),
            "the file {said:?}"
        );
    }
}

// Nothing half written or mistyped names a placer: no word or
// another file's, a name with no count, a count of none or of more
// than a list names, a count that is no number, a blank line, a
// name that could be no machine's and more placers than the file
// holds are each a file not taken; and so is one that isn't root's
// alone.
#[test]
fn a_file_of_placers_that_reads_otherwise_or_is_not_roots_alone_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = listed_by_at(dir.path());
    let over = format!("listed-by\nheron {}\n", LISTS_MOST + 1);
    let many: Vec<String> = (0..=PLACERS_MOST)
        .map(|one| format!("heron{one} 2"))
        .collect();
    let many = format!("listed-by\n{}\n", many.join("\n"));
    for (said, why) in [
        ("", "another word"),
        ("heron 12\n", "another word"),
        ("armed\nheron 12\n", "another word"),
        ("LISTED-BY\nheron 12\n", "another word"),
        ("listed-by \nheron 12\n", "another word"),
        ("listed-by\nheron\n", "no placer and a count"),
        ("listed-by\nheron \n", "no placer and a count"),
        ("listed-by\nheron 0\n", "no placer and a count"),
        ("listed-by\nheron twelve\n", "no placer and a count"),
        ("listed-by\nheron 12 4\n", "no placer and a count"),
        ("listed-by\nheron  12\n", "no placer and a count"),
        ("listed-by\nhe/ron 12\n", "no placer and a count"),
        ("listed-by\n\nheron 12\n", "no placer and a count"),
        ("listed-by\nheron 12\n\n", "no placer and a count"),
        (over.as_str(), "more than 256 machines"),
        (
            "listed-by\nheron 99999999999999999999999999\n",
            "more than 256 machines",
        ),
        (many.as_str(), "more than 8 placers"),
    ] {
        lay(&file, said);
        let read = listed_by_as(&file, me());
        assert!(
            matches!(&read, ListedBy::Untaken(said) if said.contains(why)),
            "the file {said:?} is {read:?}"
        );
    }
    lay(&file, "listed-by\nheron 12\n");
    let heron = ListedBy::On(placers(&[("heron", 12)]));
    assert_eq!(listed_by_as(&file, me()), heron, "root's alone");
    assert!(
        matches!(listed_by_as(&file, me() + 1), ListedBy::Untaken(why) if why.contains("owns")),
        "another user's"
    );
    mode(&file, 0o664);
    assert!(
        matches!(listed_by_as(&file, me()), ListedBy::Untaken(why) if why.contains("may write")),
        "one its group may write"
    );
}

// The placers are those root's file names where the arming file
// arms the node, and none where it doesn't: a node that acts on
// nothing believes nothing of them. An armed node whose file of
// placers isn't taken can't tell which machines a placer counts
// on, so it acts on nothing, and its log is told which file isn't
// taken and why, once.
#[test]
fn an_armed_node_whose_file_of_placers_isnt_taken_acts_on_nothing() {
    let armed = || Armed::On(may(&["osprey"]));
    let heron = placers(&[("heron", 12)]);
    assert_eq!(
        taken(armed(), ListedBy::On(heron.clone())),
        (armed(), heron.clone()),
        "armed, and the placers root names"
    );
    assert_eq!(
        taken(armed(), ListedBy::Off),
        (armed(), Placers::new()),
        "armed, and no file of placers: it names none"
    );
    for unarmed in [Armed::Off, Armed::Untaken("it is half written".to_owned())] {
        let read = taken(unarmed, ListedBy::On(heron.clone()));
        assert!(
            !matches!(read.0, Armed::On(_)) && read.1.is_empty(),
            "a node the arming file doesn't arm believes no placer: {read:?}"
        );
    }
    let why = "its group or anyone may write it".to_owned();
    let (read, named) = taken(armed(), ListedBy::Untaken(why));
    assert!(named.is_empty(), "a file not taken names no placer");
    let mut arming = Arming::default();
    let (may, said) = arming.take(read);
    assert_eq!(may, None, "it may stop no machine");
    assert_eq!(
        said.as_deref(),
        Some(
            "acts on nothing by its looks: the file at /etc/mycelium/listed-by isn't taken: \
             its group or anyone may write it"
        ),
        "its log is told which file and why"
    );
    let again = Armed::Unlisted("its group or anyone may write it".to_owned());
    assert_eq!(arming.take(again), (None, None), "and told it once");
    let untaken = Armed::Untaken("its group or anyone may write it".to_owned());
    let (_, said) = arming.take(untaken);
    assert_eq!(
        said.as_deref(),
        Some(
            "acts on nothing by its looks: the file at /etc/mycelium/stops-and-starts isn't \
             taken: its group or anyone may write it"
        ),
        "the arming file not taken for the same reason is another word"
    );
}
