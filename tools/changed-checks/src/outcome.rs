//! How a comparison ended, and what its run ends on.

use terminal_kit::{Exit, Failure};

use crate::building::{Built, Unbuilt};
use crate::runs::Run;

/// How a comparison ended.
pub enum Compared {
    /// Every check it named evaluates, and each built passed.
    Passed,
    /// A check no longer evaluates, so nothing was built.
    Broken,
    /// A check it built failed.
    Failed,
    /// A build never began, so nothing is known of its checks: what the
    /// run ends on says so (`building/nix.rs`).
    Unbegun(Failure),
}

impl Compared {
    /// How a comparison ended by its `build`, if it made one, which is
    /// noted in `run`: one whose checks all evaluate, where `whole`, and
    /// otherwise one that built nothing. Or why the build broke. A
    /// check that no longer evaluates is broken whatever a build begun
    /// beside the evaluation came to, one that never began too: asking
    /// again mends none of it.
    pub fn by(
        build: Result<Option<Built>, Unbuilt>,
        whole: bool,
        run: &mut Run,
    ) -> Result<Self, String> {
        let build = match build {
            Ok(build) => build,
            Err(unbuilt) => {
                let never = unbuilt.noted(run)?;
                return Ok(if whole {
                    Self::Unbegun(never)
                } else {
                    Self::Broken
                });
            }
        };
        if let Some(build) = &build {
            run.built(build.checks, build.took, build.sent.passed);
            if build.sent.there {
                run.lent(build.sent.bytes);
            }
        }
        Ok(if !whole {
            Self::Broken
        } else if build.as_ref().is_none_or(|build| build.sent.passed) {
            Self::Passed
        } else {
            Self::Failed
        })
    }

    /// What the run ends on: nothing where it passed, and otherwise the
    /// failure it is told by.
    pub fn ended(self) -> Result<(), Failure> {
        match self {
            Self::Passed => Ok(()),
            Self::Broken => Err(Failure::new(
                Exit::Failed,
                "a check the change touched no longer evaluates",
            )),
            Self::Failed => Err(Failure::new(
                Exit::Failed,
                "a check the change touched failed",
            )),
            Self::Unbegun(why) => Err(why),
        }
    }
}

#[cfg(test)]
mod tests;
