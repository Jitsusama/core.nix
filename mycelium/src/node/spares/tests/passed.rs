//! A run asked in a folder the node's account may pass through and
//! may not read, as a worker machine's home is to its node, or may
//! not enter, or that isn't there, and the words each is refused in.

use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tokio::sync::mpsc;

use super::*;
use crate::run;
use crate::wire::{By, Ran};

/// How long a run is waited on for what it says next.
const PATIENCE: Duration = Duration::from_secs(10);

/// A folder closed to its own account in some way, opened to it
/// again as it is dropped, so the temporary folder that holds it is
/// taken away whatever the test met.
struct Closed(PathBuf);

impl Closed {
    /// A folder `name` beside `machine`'s trees, in none, with `mode`.
    fn of(machine: &Machine, name: &str, mode: u32) -> Self {
        let folder = machine.outside.join(name);
        fs::create_dir(&folder).expect("made");
        fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect("its mode set");
        Self(folder)
    }

    /// What fails a read of the folder's entries by the test's
    /// account: none where it reads them.
    fn unread(&self) -> Option<io::ErrorKind> {
        fs::read_dir(&self.0).err().map(|error| error.kind())
    }
}

impl Drop for Closed {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

/// What refuses a run tern asks of skiff in `folder`, `which` isn't
/// judged for the fault the kernel numbers `fault`.
fn unjudged(folder: &Path, which: &str, fault: rustix::io::Errno) -> String {
    format!(
        "tern asked to run in {}, which {which}: {}. Asked again it is opened anew; a run \
         that may name its folder may name one skiff's node can enter, and --folder \
         /var/empty names one. Where neither mends it, {}",
        folder.display(),
        io::Error::from(fault),
        crate::acts::TELLS
    )
}

// A worker machine's node may pass through its worker's home and may
// not read it, so every run an agent asked from another machine that
// named no folder, and so began in that home, was refused there as
// one whose folder couldn't be opened. Judging reads the opened
// folder's path and nothing in it.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_folder_the_node_may_pass_and_not_read_is_judged() {
    let machine = Machine::new();
    let passed = Closed::of(&machine, "passed", 0o100);
    assert_eq!(
        passed.unread(),
        Some(io::ErrorKind::PermissionDenied),
        "the test's account may not read it, as a node may not read its worker's home"
    );
    assert_eq!(
        machine.ground(&passed.0, "tern"),
        Ok(Ground::Plain(passed.0.clone())),
        "it is judged all the same, as standing in no tree"
    );
}

#[cfg(not(target_os = "macos"))]
#[tokio::test]
async fn a_run_enters_the_folder_judged_though_the_node_may_not_read_it() {
    let machine = Machine::new();
    let passed = Closed::of(&machine, "entered", 0o100);
    let (unread, denied) = (passed.unread(), Some(io::ErrorKind::PermissionDenied));
    assert_eq!(unread, denied, "the test's account may not read it");
    let footing = machine.footing(&passed.0, "tern");
    let (folder, _) = footing.expect("judged").entered();
    let (ran, mut said) = mpsc::channel(run::BACKLOG);
    let words = ["sh", "-c", "pwd -P"].map(str::to_owned).to_vec();
    tokio::spawn(run::here(words, folder, None, By::Person, ran));
    let mut out = Vec::new();
    loop {
        let heard = tokio::time::timeout(PATIENCE, said.recv()).await;
        match heard.expect("the run says more").expect("it ends") {
            Ran::Out(piece) => out.extend(run::bytes(&piece).expect("base64")),
            Ran::Exited(0) => break,
            other => panic!("it ran amiss: {other:?}"),
        }
    }
    assert_eq!(
        String::from_utf8_lossy(&out),
        format!("{}\n", passed.0.display()),
        "the run began in the folder judged, entered as it was opened"
    );
}

// A folder that opened and may not be entered was opened, so it is
// refused in a line of its own. One that may be read and not passed
// opens however it is opened; one that may be neither opens by its
// path alone, and not to read, as a Mac opens it.
#[test]
fn a_folder_the_node_may_not_enter_is_refused_as_that() {
    let machine = Machine::new();
    let modes: &[u32] = if cfg!(target_os = "macos") {
        &[0o400]
    } else {
        &[0o400, 0o000]
    };
    for mode in modes {
        let closed = Closed::of(&machine, &format!("closed-{mode:o}"), *mode);
        let which = "skiff's node may not enter";
        assert_eq!(
            machine.ground(&closed.0, "tern"),
            Err(unjudged(&closed.0, which, rustix::io::Errno::ACCESS)),
            "a folder of mode {mode:o} opened, and no run enters it, so none is judged there"
        );
    }
}

#[test]
fn a_folder_that_isnt_there_is_refused_in_words_that_end_on_what_mends_it() {
    let machine = Machine::new();
    let missing = machine.outside.join("missing");
    let which = "can't be opened to be judged";
    assert_eq!(
        machine.ground(&missing, "tern"),
        Err(unjudged(&missing, which, rustix::io::Errno::NOENT)),
        "the refusal says what its asker does next, and who is told where that fails"
    );
}
