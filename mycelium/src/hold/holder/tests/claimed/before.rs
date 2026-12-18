//! The claim's code as main holds it: none. The calls and the wait the
//! cases beside this are held to, each answering as code that knows
//! of no claim does, so the cases are built and run on the code the
//! claim is added to, and fail there for what it adds. The commit that
//! points the cases at the claim's own code takes this file away.

#![expect(
    clippy::unnecessary_wraps,
    clippy::unused_self,
    reason = "each call is shaped as the claim's own is, and says nothing"
)]

use std::path::Path;
use std::time::Duration;

use tokio::sync::watch;

use crate::hold::holder::record::Record;
use crate::hold::holder::{Shown, Terminal};

/// The wait of a parked hold, given what the claim's wait is given.
#[expect(dead_code, reason = "a wait that knows of no claim reads none of them")]
pub(in crate::hold::holder::tests) struct Wait<'a> {
    pub(super) record: &'a Record,
    pub(super) shown: &'a Shown,
    pub(super) terminal: &'a Terminal,
    pub(super) waking: &'a Path,
    pub(super) steering: &'a Path,
    pub(super) look: Duration,
}

impl Wait<'_> {
    /// Waits while the program is `parked`, looking for no mark and
    /// answering none.
    pub(super) async fn woken(
        &self,
        mut parked: watch::Receiver<bool>,
        _after: Option<Duration>,
    ) -> Option<()> {
        let _ = parked.wait_for(|parked| !*parked).await;
        None
    }
}

/// The claim's calls, each saying what code with no claim in it says.
pub(super) mod claimed {
    use std::io;
    use std::path::{Path, PathBuf};

    /// A claim as its mark names it.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Claim {
        pub carry: String,
        pub run: String,
        pub pid: u32,
        pub pid_started: u64,
    }

    impl Claim {
        /// A claim of this process, which nothing says when it started.
        pub fn of_this_process(carry: &str, run: &str) -> io::Result<Self> {
            Ok(Self {
                carry: carry.to_owned(),
                run: run.to_owned(),
                pid: std::process::id(),
                pid_started: 0,
            })
        }

        /// No claimer is read as running.
        pub fn lives(&self) -> bool {
            false
        }
    }

    /// What a record says of a claim.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Answer {
        Run(String),
        Waits,
        Never,
    }

    /// No mark has a place of its own beside the record.
    pub fn mark(dir: &Path, id: &str) -> PathBuf {
        dir.join(id)
    }

    /// No mark stands.
    pub fn stands(_dir: &Path, _id: &str) -> bool {
        false
    }

    /// No mark is read.
    pub fn laid(_dir: &Path, _id: &str) -> Option<Claim> {
        None
    }

    /// No mark is laid.
    pub fn lay(_dir: &Path, _id: &str, _claim: &Claim) -> io::Result<()> {
        Ok(())
    }

    /// No mark is there to take away.
    pub fn lift(_dir: &Path, _id: &str) -> io::Result<bool> {
        Ok(false)
    }

    /// No holder says it goes by a mark.
    pub fn honoured(_dir: &Path, _id: &str) -> bool {
        false
    }

    /// No record answers a claim.
    pub fn answered(_dir: &Path, _id: &str) -> Answer {
        Answer::Never
    }
}
