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
    crate::declared::kit_checked(given, &declarers)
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
