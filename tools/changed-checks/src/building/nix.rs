//! Having Nix build here, and what its end says of the checks built.
//!
//! Nix ends 0 where every build passed, and 1, or 100 and above, where
//! one didn't. What answers to `nix` on a machine may be a program that
//! stands before Nix, placing each build where there is room for it, and
//! such a one ends 75, `Exit::TryAgain`'s number, where it found none and
//! ran nothing: no check began, so none failed. On 12 December one turned
//! a gate's only build away for an hour. The run took that end for a
//! failed build: it said a check the change touched had failed, naming
//! none, and logged `"passed": false` of 85 checks no build of which
//! began. So that end is told apart from Nix's own, and the run ends
//! saying a build never began, to be asked again, with nothing said of
//! how a check came out.
//!
//! The run itself ends 69, `Exit::Unavailable`'s number, and never 75:
//! a run is most often sent through nix-offload, and there and in
//! `sent.rs` a run that ends 75 is one nowhere took, of which nothing
//! ran, to be run on this machine. This one was taken and evaluated, and
//! 69 is what nix-offload itself ends with where checks were named and
//! no builder took their build.

use std::io;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use terminal_kit::{Exit, Failure};

use super::{SILENT_LONGEST, standing, whole};
use crate::evaluating::PURE;
use crate::quarantine;
use crate::runs::Run;

mod rooted;
mod said;

pub use said::Said;

/// How a build Nix was asked for ended.
pub struct Ended {
    /// Whether every build of it passed.
    pub passed: bool,
    /// The subtests its log says failed.
    pub failed: std::collections::BTreeSet<String>,
    /// Its lines that begin `error:`.
    pub errors: Vec<String>,
    /// What its log said of its derivations (`said`).
    pub said: Said,
    /// What it wrote on its standard output, where it was asked which
    /// derivations it built.
    pub named: Vec<u8>,
}

/// Why nothing is known of the checks a build here was asked for.
#[derive(Debug, PartialEq)]
pub enum Unbuilt {
    /// What stands before Nix turned the build away once it had waited
    /// this long, so none of this many checks began.
    Unbegun { checks: usize, waited: Duration },
    /// The build couldn't be run or read, as said.
    Broke(String),
}

impl From<String> for Unbuilt {
    fn from(why: String) -> Self {
        Self::Broke(why)
    }
}

impl Unbuilt {
    /// A build of one check that was never asked for, since one before
    /// it was turned away.
    pub fn unsent() -> Self {
        Self::Unbegun {
            checks: 1,
            waited: Duration::ZERO,
        }
    }

    /// Note in `run` a build that never began and give the failure the
    /// run ends on, or why the build broke.
    pub fn noted(self, run: &mut Run) -> Result<Failure, String> {
        match self {
            Self::Unbegun { checks, waited } => {
                run.unbegun(checks, waited);
                Ok(unbegun(checks, waited))
            }
            Self::Broke(why) => Err(why),
        }
    }
}

/// The failure a run ends on where a build of `checks` checks was turned
/// away after `waited`.
fn unbegun(checks: usize, waited: Duration) -> Failure {
    let of = match checks {
        1 => "the one check".to_owned(),
        many => format!("{many} checks"),
    };
    Failure::new(
        Exit::Unavailable,
        format!(
            "the build of {of} never began in {} s, so no check of it passed or failed",
            waited.as_secs()
        ),
    )
    .because(
        "what answers to nix on this machine ended 75, which no build Nix runs ends with; \
         what it said of that is above, and the same run asked again builds them",
    )
}

/// Whether a build that ended with `status` passed, or that it never
/// began: what stands before Nix said so by ending [`Exit::TryAgain`]'s
/// number, which no build Nix ran ends with.
fn ended(status: ExitStatus, checks: usize, waited: Duration) -> Result<bool, Unbuilt> {
    if status.code() == Some(i32::from(Exit::TryAgain.code())) {
        return Err(Unbuilt::Unbegun { checks, waited });
    }
    Ok(status.success())
}

/// Have Nix build `words`, a check each, here, its log passed on, and,
/// where `naming`, say which derivations it built (`--json`), which is
/// kept and never passed on. The files among `words` are held against
/// a collection until the build has ended (`rooted`).
pub fn build(words: &[String], naming: bool) -> Result<Ended, Unbuilt> {
    let unrun = |error: io::Error| format!("running nix: {error}");
    let mut command = Command::new("nix");
    command
        .args(["build", "--no-link", "--max-silent-time", SILENT_LONGEST])
        .args(["--keep-going", "-L"])
        .args(naming.then_some("--json"))
        .args(PURE)
        .args(standing())
        .args(words)
        .stderr(Stdio::piped());
    if naming {
        command.stdout(Stdio::piped());
    }
    let held = rooted::Rooted::of(words);
    let began = Instant::now();
    let mut child = command.spawn().map_err(unrun)?;
    // Nix names what it built once every build has ended, its log
    // still open, and a gate's checks make more of that than a pipe
    // holds. Read after the log, it would wait on Nix and Nix on it,
    // so it is read beside the log.
    let named = whole(child.stdout.take());
    let (mut errors, mut said) = (Vec::new(), Said::default());
    let failed = quarantine::passed_on(&mut child, |line| {
        errors.extend(line.starts_with("error:").then(|| line.to_owned()));
        said.read(line);
    });
    let status = child.wait().map_err(unrun)?;
    drop(held);
    Ok(Ended {
        passed: ended(status, words.len(), began.elapsed())?,
        failed,
        errors,
        said,
        named: named.join().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests;
