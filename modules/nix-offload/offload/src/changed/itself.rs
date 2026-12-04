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

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::there::{self, Sending};

/// The file under XDG's config folder whose being there says this
/// machine builds for itself.
pub const NAMED: &str = "nix-offload/builds-itself";

/// The shell that runs what a builder's would have been sent.
const SHELL: &str = "sh";

/// Whether this machine builds for itself, as XDG's config folder,
/// `config`, says.
pub fn builds_itself(config: &Path) -> bool {
    config.join(NAMED).exists()
}

/// The shell that runs what `sending` would have a builder's shell run,
/// here, its bundle on its standard input. It ends with this process, so
/// the checkout it made goes with it.
fn shell(sending: &Sending) -> io::Result<Command> {
    let mut command = Command::new(SHELL);
    command.arg("-c").arg(&sending.command);
    match &sending.bundle {
        Some(bundle) => command.stdin(fs::File::open(bundle)?),
        None => command.stdin(Stdio::null()),
    };
    there::dies_with_run(&mut command);
    Ok(command)
}

/// Runs what `sending` would have a builder's shell run, here, what it
/// says going where this process's goes, and gives its status.
pub fn ran(sending: &Sending) -> io::Result<i32> {
    // A shell a signal ended ran nothing it can vouch for.
    Ok(shell(sending)?.status()?.code().unwrap_or(1))
}

/// Runs what `sending` would have a builder's shell run, here, passing on
/// each line it prints as it comes, and gives its status and what it
/// printed.
pub fn run(sending: &Sending) -> io::Result<(i32, String)> {
    let mut command = shell(sending)?;
    let mut running = command.stdout(Stdio::piped()).spawn()?;
    let mut printed = String::new();
    if let Some(out) = running.stdout.take() {
        let mut here = io::stdout();
        for line in BufReader::new(out).lines() {
            let line = line?;
            let _ = writeln!(here, "{line}").and_then(|()| here.flush());
            printed.push_str(&line);
            printed.push('\n');
        }
    }
    // A shell a signal ended built nothing it can vouch for.
    Ok((running.wait()?.code().unwrap_or(1), printed))
}
