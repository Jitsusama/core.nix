//! A machine that builds for itself runs `there --changed` and `there
//! --run` here: it evaluates and builds what it would have sent, or runs
//! the command, in a checkout of the commit apart from the tree, as a
//! lent builder's shell does, and the pass is kept as one sent is.
//!
//! A machine in the cloud has cores and memory of its own and nobody
//! sitting at it, so nothing it runs has to leave it. Until 4 December
//! one's gate went nowhere: with no builder lent it, `there --changed`
//! ended 75, and changed-checks ran only with `--here`, which keeps no
//! pass, so `merge-net ready` let none of its changes merge until the
//! machine that lends had run the same gate again.
//!
//! The machine says so itself, with a file, since a machine someone sits
//! at with its lender stopped looks the same from here: on 8 November an
//! evaluation left to run where it was asked built for three hours beside
//! the person's work.
//!
//! What the file grants is the whole of it. The shell runs as whoever
//! asked, with what that account reaches, where a lent builder trusts no
//! account; and on a machine with no keeper (`keep.rs`) that account
//! writes the record of what passed too. So the file outranks
//! `--lent-only`, which exists to keep a commit off a machine that holds
//! a person's things: a machine with the file is the builder, and the
//! file belongs only on one whose every session is trusted with its
//! account. It's read from an absolute folder alone, so no tree can hold
//! one that says so for the machine.
//!
//! Three things a lent builder's shell had are made here: none of the
//! variables that point git at a repository, which a caller run from a
//! hook carries; a folder of the run's own for its checkout, since the
//! sessions of one machine share `/tmp` and each may count its processes
//! from 1; and output read as bytes. Two aren't yet: the run takes no
//! turn at evaluating, so as many evaluate at once as are asked, and
//! only the shell is told when this process ends, so what a `--changed`
//! started runs on to its own end.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::there::{self, Sending};

/// The file under XDG's config folder whose being there says this
/// machine builds for itself.
pub const NAMED: &str = "nix-offload/builds-itself";

/// The shell that runs what a builder's would have been sent.
const SHELL: &str = "sh";

/// The variable naming the folder a checkout is made under, where that
/// isn't `/tmp` (`changed::UNDER`).
pub const CHECKOUTS: &str = "NIX_OFFLOAD_CHECKOUTS";

/// The variables that point git at a repository other than the one its
/// folder is in, as `git rev-parse --local-env-vars` lists them. A lent
/// builder's shell had none; a caller that git ran, a hook or an alias,
/// carries them, and the checkout's git would then read and write the
/// caller's repository rather than its own.
const GITS: [&str; 15] = [
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_CONFIG",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_PARAMETERS",
    "GIT_DIR",
    "GIT_GRAFT_FILE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_OBJECT_DIRECTORY",
    "GIT_PREFIX",
    "GIT_REPLACE_REF_BASE",
    "GIT_SHALLOW_FILE",
    "GIT_WORK_TREE",
];

/// Whether this machine builds for itself, as XDG's config folder,
/// `config`, says. A folder that isn't absolute says nothing: with no
/// home it's read from wherever the run stands, which is a tree a commit
/// can put the file in.
pub fn builds_itself(config: &Path) -> bool {
    config.is_absolute() && config.join(NAMED).exists()
}

/// A folder of one run's own, under the temporary folder, for the
/// checkout its shell makes, gone when this is dropped.
struct Apart(PathBuf);

impl Apart {
    /// Made for this account alone, and never one that's there already:
    /// a process in another session of this machine may have this one's
    /// number.
    fn new() -> io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos());
        let folder =
            std::env::temp_dir().join(format!("nix-offload-here-{}-{nanos}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&folder)?;
        Ok(Self(folder))
    }
}

impl Drop for Apart {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The shell that runs what `sending` would have a builder's shell run,
/// here, its bundle on its standard input, and the folder its checkout
/// goes under. The shell is told to end when this process does; what it
/// started isn't.
fn shell(sending: &Sending) -> io::Result<(Command, Apart)> {
    let apart = Apart::new()?;
    let mut command = Command::new(SHELL);
    command.arg("-c").arg(&sending.command);
    command.env(CHECKOUTS, &apart.0);
    for name in GITS {
        command.env_remove(name);
    }
    match &sending.bundle {
        Some(bundle) => command.stdin(fs::File::open(bundle)?),
        None => command.stdin(Stdio::null()),
    };
    there::dies_with_run(&mut command);
    Ok((command, apart))
}

/// Runs what `sending` would have a builder's shell run, here, what it
/// says going where this process's goes, and gives its status.
pub fn ran(sending: &Sending) -> io::Result<i32> {
    let (mut command, _apart) = shell(sending)?;
    // A shell a signal ended ran nothing it can vouch for.
    Ok(command.status()?.code().unwrap_or(1))
}

/// Runs what `sending` would have a builder's shell run, here, passing on
/// each line it prints as it comes, and gives its status and what it
/// printed. A line is passed on as the bytes it is and kept with what
/// isn't UTF-8 replaced: read as text, one such byte ended the reading
/// with the shell still running.
pub fn run(sending: &Sending) -> io::Result<(i32, String)> {
    let (mut command, _apart) = shell(sending)?;
    let mut running = command.stdout(Stdio::piped()).spawn()?;
    let mut printed = Vec::new();
    if let Some(out) = running.stdout.take() {
        let (mut out, mut here) = (BufReader::new(out), io::stdout());
        let mut line = Vec::new();
        // Read until it ends or can't be read; either way its output is
        // closed after, and the shell waited on below.
        while out.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
            if line.last() != Some(&b'\n') {
                line.push(b'\n');
            }
            let _ = here.write_all(&line).and_then(|()| here.flush());
            printed.append(&mut line);
        }
    }
    // A shell a signal ended built nothing it can vouch for.
    Ok((
        running.wait()?.code().unwrap_or(1),
        String::from_utf8_lossy(&printed).into_owned(),
    ))
}
