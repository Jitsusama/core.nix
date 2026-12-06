//! A node given files of SSH links: each machine a file names is
//! dialled, the files read in the order given, so one not there yet
//! holds up no other and a machine two of them name is dialled for the
//! one given first.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to dial.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A node serving in `home` as kestrel, given each of `files` as a
/// file of SSH links in that order, its log kept in `home`'s `log`.
/// First on its search path, in the folder given back, is a stand-in
/// for SSH that makes a file there named for where it was asked to go,
/// `went-DESTINATION`, and reaches nothing.
fn dialling(home: &Path, files: &[&Path]) -> (Running, PathBuf) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    let bin = home.join("bin");
    fs::create_dir(&bin).expect("a folder of programs");
    let ssh = bin.join("ssh");
    let says =
        "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\n: > \"${0%/*}/went-$2\"\nexit 1\n";
    fs::write(&ssh, says).expect("the stand-in is written");
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).expect("it may run");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&path)))
            .expect("a search path");
    let log = fs::File::create(home.join("log")).expect("its log is kept");
    let mut node = mycelium(home, &["node"]);
    node.args(["--machine", "kestrel"]);
    for file in files {
        node.arg("--ssh-file").arg(file);
    }
    let node = node
        .env("PATH", path)
        .current_dir(home)
        .stderr(log)
        .spawn()
        .expect("the node starts");
    (Running(node), bin)
}

/// Writes `said` as the file of SSH links `file`, its owner's alone to
/// write whatever the mask of whoever runs the tests, as the node
/// reads no file its group or anyone may write.
fn links(file: &Path, said: &str) {
    fs::write(file, said).expect("the file of SSH links is written");
    fs::set_permissions(file, fs::Permissions::from_mode(0o644))
        .expect("the file is its owner's alone to write");
}

// What reads a room's ways writes the machines to link in a file of
// its own, beside the one home's list is written to, so each file
// keeps one writer; a node that took one such file linked only what
// one of them named (the owner's ruling on the reader, 6 December
// 2026).
#[test]
fn a_node_dials_each_machine_every_file_of_ssh_links_names() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (homes, ways) = (home.join("homes"), home.join("ways"));
    links(&homes, "mycelium@192.0.2.7\n");
    links(&ways, "mycelium@192.0.2.8\n");

    let (_node, bin) = dialling(home, &[&homes, &ways]);

    made(home, &bin.join("went-mycelium@192.0.2.7"), PATIENCE);
    made(home, &bin.join("went-mycelium@192.0.2.8"), PATIENCE);
}

// The file written from the ways a room holds isn't there when its
// node starts: what writes it starts after. The links of the file
// written from home's list are dialled all the same, whichever of the
// two is given first (the owner's word at the leave, 6 December 2026).
#[test]
fn a_file_of_ssh_links_that_is_not_there_holds_up_no_other() {
    for missing_first in [false, true] {
        let home = tempfile::tempdir().expect("the node's home");
        let home = home.path();
        let (homes, ways) = (home.join("homes"), home.join("ways"));
        links(&homes, "mycelium@192.0.2.7\n");
        let files: [&Path; 2] = if missing_first {
            [&ways, &homes]
        } else {
            [&homes, &ways]
        };

        let (_node, bin) = dialling(home, &files);

        made(home, &bin.join("went-mycelium@192.0.2.7"), PATIENCE);
    }
}

// Home's word is to stand over a way of the same address, so a room
// gives the file written from home's list first: a machine both files
// name is dialled once, and for that file (the owner's word at the
// leave, 6 December 2026).
#[test]
fn a_machine_two_files_of_ssh_links_name_is_dialled_for_the_one_given_first() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (homes, ways) = (home.join("homes"), home.join("ways"));
    links(&homes, "mycelium@192.0.2.7\n");
    // Its own machine named last, so that one dialled says the line
    // before it was read.
    links(&ways, "mycelium@192.0.2.7\nmycelium@192.0.2.8\n");

    let (node, bin) = dialling(home, &[&homes, &ways]);
    made(home, &bin.join("went-mycelium@192.0.2.8"), PATIENCE);
    drop(node);

    let log = fs::read_to_string(home.join("log")).expect("its log is read");
    let dialled: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("names ssh mycelium@192.0.2.7, dialled now"))
        .collect();
    assert_eq!(dialled.len(), 1, "it is dialled other than once: {log}");
    assert!(
        dialled[0].contains(&format!("the links file {} names ssh", homes.display())),
        "it is dialled for another file than the one given first: {log}"
    );
}
