//! What launchd itself says of a label: the one process it runs as
//! that job, in the login of the account this node runs as.
//!
//! The label a process's own memory holds is what was laid in its
//! environment as it began, and whatever has launchd start a
//! process lays what it likes there before the declared program. A
//! job so begun is launchd's own start all the same, and in
//! launchd's book it runs under a label of its own. So that book is
//! read too, by launchd's own tool: `launchctl print` of the label
//! in the login's domain, for the one line that names the process
//! launchd runs as it, beside the one that says it runs it now.
//!
//! What that tool writes holds the login's environment, which names
//! what no log may hold. It is read for those two lines and dropped:
//! nothing else of it is kept, logged or sent.
//!
//! Its shape is no promise of the system's. Where an update moves
//! either line, launchd tells nothing here and no surface is proved
//! until this reads the new shape.

use std::path::Path;

use super::super::{ran, tool};

/// The tool that asks launchd, under the folder a machine's tools
/// are found under.
const LAUNCHCTL: &str = "bin/launchctl";

/// How the line begins that names the process launchd runs as a
/// job. What the job's program was given and what its environment
/// holds are written a tab deeper, so neither begins a line so
/// unless it holds a line break.
const RUNS: &[u8] = b"\tpid = ";

/// How the line begins that says whether launchd runs a job now,
/// written as deep as the one that names its process.
const STATE: &[u8] = b"\tstate = ";

/// What follows [`STATE`] of a job launchd runs now.
const RUNNING: &[u8] = b"running";

/// The process launchd says it runs as the job `label`, asked by
/// the tool under `root`; none where the tool can't be run, ends
/// badly, as it does of a label launchd knows none of, or names no
/// one process ([`named`]).
///
/// The tool is asked as a `ps` is and counted with them ([`ran`]),
/// given the same time and ended at it: it is asked only of an
/// asker the kernel already tells as launchd's own start of the
/// declared program, so it adds few to that count.
///
/// The job is asked for in the domain of this account's login,
/// where launchd keeps the agents it starts as the person logs in,
/// and in no other: a label read wherever it is found would be
/// proved by whoever lays it in a second domain.
pub(in crate::node::asker) fn runs(root: &Path, label: &str) -> Option<i32> {
    let login = rustix::process::getuid().as_raw();
    let mut launchctl = tool(root, LAUNCHCTL)?;
    launchctl.arg("print").arg(format!("gui/{login}/{label}"));
    named(&ran(launchctl)?)
}

/// The process `said`, what `launchctl print` wrote of a job, names
/// as the one launchd runs: the number on its one line that begins
/// as [`RUNS`] does, where its one line of the job's state says
/// launchd runs it now. None where what follows is no number.
///
/// A job launchd holds and doesn't run has no line of launchd's
/// that names a process, so a line break in what its environment
/// holds could begin the only one: the number is taken only of a
/// job whose state launchd says is running, and that line is held
/// to being the one of its kind as the other is ([`the_one`]).
fn named(said: &[u8]) -> Option<i32> {
    if the_one(said, STATE)? != RUNNING {
        return None;
    }
    let number = the_one(said, RUNS)?;
    if !number.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(number).ok()?.parse().ok()
}

/// What follows `begins` on the one line of `said` that begins so;
/// none where no line does, or more than one, since a line break in
/// what the environment holds can begin a second and nothing tells
/// which is launchd's.
fn the_one<'said>(said: &'said [u8], begins: &[u8]) -> Option<&'said [u8]> {
    let mut lines = said
        .split(|byte| *byte == b'\n')
        .filter_map(|line| line.strip_prefix(begins));
    let first = lines.next()?;
    lines.next().is_none().then_some(first)
}
