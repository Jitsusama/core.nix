//! A run asked in a folder the node's account may pass through and
//! may not read, as a worker machine's home is to its node, or may
//! not enter, or can't reach, or that isn't there, or of which
//! whether it may enter couldn't be asked, and the words each is
//! refused in.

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

/// What the node's account must be able to do of a folder a run
/// names, as the refusals say it where a folder is opened by its
/// path alone.
const CAN: &str = "enter";

/// What refuses a run tern asks of skiff in `folder`, which didn't
/// open for the fault the kernel numbers `fault`.
fn shut(folder: &Path, fault: rustix::io::Errno) -> String {
    format!(
        "tern asked to run in {}, which can't be opened to be judged: {}. Asked again it \
         is opened anew; a run that may name its folder may name one skiff's node can \
         {CAN}, and --folder /var/empty names one. Where neither mends it, {}",
        folder.display(),
        io::Error::from(fault),
        crate::acts::TELLS
    )
}

/// What refuses a run tern asks of skiff in `folder`, which its node
/// may not enter.
fn barred(folder: &Path) -> String {
    let folder = folder.display();
    format!(
        "tern asked to run in {folder}, which skiff's node may not enter: {}. A run that \
         may name its folder may name one skiff's node can {CAN}, and --folder /var/empty \
         names one; asked again as it was, it is refused so until that node's account may \
         enter {folder}, which is for whoever keeps skiff to bring about: {}",
        io::Error::from(rustix::io::Errno::ACCESS),
        crate::acts::TELLS
    )
}

/// What refuses a run tern asks of skiff in `folder`, where whether
/// its node may enter it couldn't be asked for the fault the kernel
/// numbers `fault`.
fn unasked(folder: &Path, fault: rustix::io::Errno) -> String {
    format!(
        "tern asked to run in {}, and whether skiff's node may enter it couldn't be asked: \
         {}. Asked again it is opened and asked anew; a run that may name its folder may \
         name one skiff's node can {CAN}, and --folder /var/empty names one. Where neither \
         mends it, {}",
        folder.display(),
        io::Error::from(fault),
        crate::acts::TELLS
    )
}

/// What skiff answers a run tern asked in `folder`, which opens,
/// where asking whether its node may enter it fails as `fault`.
fn asked_amiss(folder: &Path, fault: rustix::io::Errno) -> String {
    // No fault of the asking is taken apart from another yet, and no
    // folder made here fails it but as one its account may not enter:
    // each is said as that, in the words a folder that didn't open is.
    let (opened, entered) = ("can't be opened to be judged", "skiff's node may not enter");
    shut(folder, fault).replace(opened, entered)
}

/// What skiff answers a run tern asked in `folder`, which doesn't
/// open for the kernel's may-not, opened by its path alone or to
/// read, as `by_path_alone` says.
fn unopened(folder: &Path, by_path_alone: bool) -> String {
    // The two openings aren't taken apart yet: whichever it is, the
    // folder is said as one that can't be opened.
    let _ = by_path_alone;
    shut(folder, rustix::io::Errno::ACCESS)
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
        assert_eq!(
            machine.ground(&closed.0, "tern"),
            Err(barred(&closed.0)),
            "a folder of mode {mode:o} opened, and no run enters it, so none is judged there"
        );
    }
}

#[test]
fn a_folder_that_isnt_there_is_refused_in_words_that_end_on_what_mends_it() {
    let machine = Machine::new();
    let missing = machine.outside.join("missing");
    assert_eq!(
        machine.ground(&missing, "tern"),
        Err(shut(&missing, rustix::io::Errno::NOENT)),
        "the refusal says what its asker does next, and who is told where that fails"
    );
}

// Every fault of the asking was said as the node's account being
// barred, and asking again was taught first, which mends nothing for
// an account the folder is closed to. The kernel's own may-not alone
// is said so, and ends on whose it is to open the folder; any other
// fault says the asking failed, which asking again may mend.
#[test]
fn a_fault_of_asking_whether_the_node_may_enter_is_said_as_what_it_is() {
    let machine = Machine::new();
    let folder = machine.outside.as_path();
    let fault = rustix::io::Errno::IO;
    assert_eq!(
        asked_amiss(folder, fault),
        unasked(folder, fault),
        "a fault that isn't the kernel's may-not says nothing of who may enter"
    );
    assert_eq!(
        asked_amiss(folder, rustix::io::Errno::ACCESS),
        barred(folder),
        "and the kernel's may-not is said as that"
    );
}

// The kernel's may-not at the opening says the node's account was
// stopped on its way only where the folder is opened by its path
// alone, which asks nothing of the folder itself. A Mac opens it to
// read, and is refused so at a folder its account may enter and may
// not read: said as barred there, the refusal would name a folder
// the account may enter as one it may not.
#[test]
fn a_may_not_of_the_opening_is_said_as_barred_only_of_one_by_path_alone() {
    let folder = Path::new("/srv/under");
    assert_eq!(
        unopened(folder, true),
        barred(folder),
        "by its path alone, the account was stopped on its way there"
    );
    assert_eq!(
        unopened(folder, false),
        shut(folder, rustix::io::Errno::ACCESS),
        "opened to read, the may-not may be of the reading alone"
    );
    let needs = if cfg!(target_os = "macos") {
        "enter and read"
    } else {
        "enter"
    };
    assert_eq!(CAN, needs, "and the folder named instead is one it opens");
}

// A folder under one the node's account may not search doesn't open
// at all where it is opened by its path alone, and the kernel says
// why: that account may not. It was said as a folder that can't be
// opened, which asking again opens anew, and asking again mends it
// no more than it does once a folder is open.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_folder_the_node_cant_reach_is_refused_as_one_it_may_not_enter() {
    let machine = Machine::new();
    let above = machine.outside.join("above");
    let under = above.join("under");
    fs::create_dir_all(&under).expect("made");
    fs::set_permissions(&above, fs::Permissions::from_mode(0o600)).expect("its mode set");
    let _above = Closed(above);
    assert_eq!(
        machine.ground(&under, "tern"),
        Err(barred(&under)),
        "the kernel's may-not is said as that, whichever call it answered"
    );
}

// A refusal says the folder its asker named as it was asked, a line
// break, a quote or a backslash in the name among it, and escapes
// none of it: the node's log escapes what breaks a line, and a
// command that prints the answer what it writes, so one escaped
// here is written as another folder there. A file stands at the
// name, so what is asked in it is refused whatever account asks.
#[test]
fn a_refusal_says_a_folder_named_with_a_line_break_as_it_was_asked() {
    let machine = Machine::new();
    let named = machine.outside.join("two\nlines \"so\" \\n");
    fs::write(&named, "").expect("a file");
    let refusal = machine.ground(&named, "tern");
    let refusal = refusal.expect_err("a file is no folder");
    assert_eq!(
        refusal,
        shut(&named, rustix::io::Errno::NOTDIR),
        "the folder is said as asked, each break, quote and backslash as it is"
    );
    assert!(
        refusal.contains("two\nlines \"so\" \\n,"),
        "and that is the name itself, its break a break: {refusal}"
    );
}
