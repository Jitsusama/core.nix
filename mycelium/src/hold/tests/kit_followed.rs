//! The realm's kit, as a holder is told it. A node checks its kit
//! once, as it starts, and each run it starts is given the folder
//! checked. A session it holds outlives what its machine is laid
//! with, so its holder is told the kit by the path the node was given
//! it by: a link there is read as each program starts, and what a
//! declarer lays behind it later is what a session held finds. Where
//! that path can't be read as a hold starts, the hold is told the
//! folder checked and the node's log says so, once until it reads
//! again.
//!
//! Each case starts a hold through a node's starter whose holder is
//! a stand-in that keeps the words it was started with.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use crate::hold::start::{Kit, Scope, Starter};

/// A kit of one tool under `folder` by `name`, as it resolves.
fn kit_in(folder: &Path, name: &str) -> PathBuf {
    let bin = folder.join(name).join("bin");
    fs::create_dir_all(&bin).expect("its bin");
    fs::write(bin.join("gh"), "").expect("a tool");
    fs::set_permissions(bin.join("gh"), fs::Permissions::from_mode(0o755))
        .expect("a tool only its owner writes");
    fs::canonicalize(folder.join(name)).expect("the kit resolves")
}

/// A link at `folder`'s `profile` that leads to its kit `name`, in
/// place of any there before.
fn linked(folder: &Path, name: &str) -> PathBuf {
    let link = folder.join("profile");
    if link.is_symlink() {
        fs::remove_file(&link).expect("the link before goes");
    }
    symlink(folder.join(name), &link).expect("a link to the kit");
    link
}

/// The kit as a node given it by `given` carries it: checked as the
/// node starts, against the accounts a test's folder is sealed to.
fn as_its_node_carries(given: &Path) -> Kit {
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    crate::hold::kit::as_a_node_starts(given, &declarers)
}

/// A node's starter of holds that carries `kit`, its holder a
/// stand-in at `program` that keeps the words it was started with.
fn starter(program: &Path, kit: Kit) -> Starter {
    let keeps = "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$0.words\"\necho held\n";
    crate::stand_in::program(program, keeps);
    Starter {
        program: program.to_owned(),
        scope: Scope::None,
        kit: Some(kit),
        worker_socket: None,
    }
}

/// The kit the holder of a hold `starter` starts now in `folder` is
/// told, or in words that it was told none or never started.
fn kit_told(starter: &Starter, folder: &Path) -> String {
    let command = ["true".to_owned()];
    let held = starter.start("harbour", folder, (&[][..], &command[..]), true, false);
    if let Err(error) = held {
        return format!("no hold started: {error}");
    }
    let words = fs::read_to_string(starter.program.with_extension("words")).unwrap_or_default();
    let mut words = words.lines().skip_while(|word| *word != "--kit");
    words
        .nth(1)
        .map_or_else(|| "no kit named".to_owned(), str::to_owned)
}

/// What the node's log says where `link` can't be read as a hold
/// starts and the hold is told `folder`; asked while it can't be.
fn says_lost(link: &Path, folder: &Path) -> String {
    let read = fs::canonicalize(link);
    let why = read.map_or_else(|error| error.to_string(), |_| "it reads".to_owned());
    format!(
        "holds are told the realm's kit as the folder checked, {:?}, since {:?}, the path \
         this node was given it by, can't be read ({why}); each hold started once it reads \
         follows it again",
        folder.display(),
        link.display()
    )
}

/// Each line the log said on this thread of a kit's path that can't
/// be read.
fn said_lost() -> Vec<String> {
    crate::lines::said_holding("can't be read")
}

// A session held through an update of its machine is the case: its
// path named the kit as it resolved when its node started, so it ran
// the tools from before for as long as it was held, the program it
// asks its node through among them.
#[test]
fn a_hold_is_told_its_kit_by_the_path_its_node_was_given() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kit_in(dir.path(), "first");
    let link = linked(dir.path(), "first");
    let starter = starter(&dir.path().join("holder"), as_its_node_carries(&link));
    assert_eq!(
        kit_told(&starter, dir.path()),
        link.display().to_string(),
        "a hold's kit is the link its node was given, so what is laid behind the link \
         later is what its session finds"
    );
    kit_in(dir.path(), "second");
    linked(dir.path(), "second");
    assert_eq!(
        kit_told(&starter, dir.path()),
        link.display().to_string(),
        "and a hold started once the link leads to another kit is told the link still"
    );
    assert_eq!(
        said_lost(),
        Vec::<String>::new(),
        "with nothing said of a path that reads"
    );
}

// A link taken away as a machine is laid anew reads for a moment as
// nothing: a hold started then still has its tools, the ones checked.
#[test]
fn a_hold_started_while_its_kits_path_cant_be_read_is_told_the_folder_checked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = kit_in(dir.path(), "first");
    let link = linked(dir.path(), "first");
    let starter = starter(&dir.path().join("holder"), as_its_node_carries(&link));
    fs::remove_file(&link).expect("the link goes");
    let lost = [says_lost(&link, &first)];
    assert_eq!(
        kit_told(&starter, dir.path()),
        first.display().to_string(),
        "a hold started while the link can't be read is told the folder the node checked"
    );
    assert_eq!(said_lost(), lost, "and the node's log says so, whole");
    assert_eq!(
        kit_told(&starter, dir.path()),
        first.display().to_string(),
        "the next hold started so is told that folder too"
    );
    assert_eq!(
        said_lost(),
        lost,
        "and the log says it once, not for each hold"
    );
}

// The log's one line stands for one stretch the path couldn't be
// read in: a second stretch is said too.
#[test]
fn a_kits_path_that_reads_again_is_followed_again_and_its_next_loss_is_said_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = kit_in(dir.path(), "first");
    let link = linked(dir.path(), "first");
    let starter = starter(&dir.path().join("holder"), as_its_node_carries(&link));
    fs::remove_file(&link).expect("the link goes");
    let lost = says_lost(&link, &first);
    assert_eq!(
        kit_told(&starter, dir.path()),
        first.display().to_string(),
        "a hold started while the link can't be read is told the folder checked"
    );
    linked(dir.path(), "first");
    assert_eq!(
        kit_told(&starter, dir.path()),
        link.display().to_string(),
        "a hold started once the link reads again is told the link"
    );
    fs::remove_file(&link).expect("the link goes again");
    assert_eq!(
        kit_told(&starter, dir.path()),
        first.display().to_string(),
        "and one started as it can't be read again is told the folder checked"
    );
    assert_eq!(
        said_lost(),
        [lost.clone(), lost],
        "the log says each stretch the link couldn't be read in, once"
    );
}

// Each copy of a node's starter starts holds of the one node, so the
// log's one line is for them all.
#[test]
fn a_kits_path_that_cant_be_read_is_said_once_between_the_copies_of_a_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = kit_in(dir.path(), "first");
    let link = linked(dir.path(), "first");
    let starter = starter(&dir.path().join("holder"), as_its_node_carries(&link));
    let copy = starter.clone();
    fs::remove_file(&link).expect("the link goes");
    let lost = [says_lost(&link, &first)];
    assert_eq!(
        kit_told(&starter, dir.path()),
        first.display().to_string(),
        "a hold the starter starts while the link can't be read is told the folder checked"
    );
    assert_eq!(
        kit_told(&copy, dir.path()),
        first.display().to_string(),
        "as is one a copy of it starts"
    );
    assert_eq!(said_lost(), lost, "and the log says it once between them");
}

// What a run is given stays what was checked: a run is short, and a
// fenced one has on its path only what its node read.
#[test]
fn a_run_is_given_a_linked_kit_as_the_folder_checked_wherever_its_link_leads_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = kit_in(dir.path(), "first");
    let kit = as_its_node_carries(&linked(dir.path(), "first"));
    assert_eq!(
        kit.carried(),
        Some(first.as_path()),
        "a run's kit is the folder the node checked: {kit:?}"
    );
    kit_in(dir.path(), "second");
    linked(dir.path(), "second");
    assert_eq!(
        kit.carried(),
        Some(first.as_path()),
        "and stays that folder once the link leads to another: {kit:?}"
    );
    assert_eq!(
        kit.said().map(|said| said.path),
        Some(first.display().to_string()),
        "as the machine's record of the kit names that folder still: {kit:?}"
    );
}

// A kit an agent could point elsewhere is on no path, a hold's among
// them, whatever it was given by.
#[test]
fn a_kit_refused_is_told_to_no_hold_though_a_link_gave_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kit_in(dir.path(), "first");
    let open = dir.path().join("open");
    fs::create_dir(&open).expect("a folder anyone writes");
    fs::set_permissions(&open, fs::Permissions::from_mode(0o777)).expect("open to all");
    let link = open.join("profile");
    symlink(dir.path().join("first"), &link).expect("a link there to the kit");
    let kit = as_its_node_carries(&link);
    assert!(
        matches!(kit, Kit::Refused { .. }),
        "a link anyone may repoint is refused: {kit:?}"
    );
    let starter = starter(&dir.path().join("holder"), kit);
    assert_eq!(
        kit_told(&starter, dir.path()),
        "no kit named",
        "and its holder is told no kit"
    );
}
