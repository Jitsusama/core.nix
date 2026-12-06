//! The user's manager, which starts the train's unit and a run again's
//! (`rerun.rs`) and says how they go, asked through whichever door
//! answers.
//!
//! `systemctl --user` and `systemd-run --user` reach the manager by the
//! asker's own session bus. A command run inside a fence that hides that
//! bus is refused there: on 6 December, with systemd 262, each said
//! "Failed to connect to user scope bus via local transport: No data
//! available" and ended 1, so a change that had passed could board no
//! train from such a lane and ran everything again alone. The same asks
//! given `--machine=<user>@.host` go by the machine's own manager to the
//! user's and were answered, so that door is tried where the plain one is
//! refused, and the plain one alone where it answers: a lane whose own
//! `systemctl` already goes by the machine answers the plain ask, and is
//! asked no other way.
//!
//! A unit holds its manager's environment, not its asker's. Outside a
//! fence the two are one session's and a unit is told nothing more than
//! it was. Inside one the lane's shell names where its work is, so a unit
//! started through the machine's door is told the state folder, the
//! store, the git configuration and the temporary folder its asker names,
//! beside the path it is already given: without the first a train rides
//! another folder than the one its asker boarded in and finds no rider.
//! Nothing else is told, as systemd keeps what a unit is told in the
//! unit's record.

use std::os::unix::fs::MetadataExt;
use std::process::Command;

/// What asks the manager of a unit: none in a test, so no case reaches
/// a manager and starts or stops a unit of the machine's.
#[cfg(not(test))]
const SYSTEMCTL: &str = "systemctl";
#[cfg(test)]
const SYSTEMCTL: &str = "/nonexistent/systemctl";

/// What starts a unit: none in a test, as above.
#[cfg(not(test))]
const SYSTEMD_RUN: &str = "systemd-run";
#[cfg(test)]
const SYSTEMD_RUN: &str = "/nonexistent/systemd-run";

/// What of its asker's environment a unit started through the machine's
/// door is told, where the asker names it: where merge-net keeps its
/// state, the store Nix builds in, the git configuration that signs and
/// pushes, and where trees are checked out and sockets made, which the
/// manager's own temporary folder may have no room for.
const CARRIED: [&str; 4] = [
    "MERGE_NET_STATE",
    "NIX_REMOTE",
    "GIT_CONFIG_GLOBAL",
    "TMPDIR",
];

/// A way to the user's manager.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Door {
    /// The asker's own session bus.
    Plain,
    /// The machine's manager, asked for the manager of the user named.
    Machine(String),
}

impl Door {
    /// The words that send an ask through this door.
    fn words(&self) -> Vec<String> {
        match self {
            Self::Plain => vec!["--user".to_owned()],
            Self::Machine(user) => vec!["--user".to_owned(), format!("--machine={user}@.host")],
        }
    }

    /// What `systemctl` says through this door, asked `arguments`;
    /// nothing where the ask is refused or fails.
    pub fn asked(&self, arguments: &[&str]) -> Option<String> {
        self.asked_with(&[SYSTEMCTL], arguments)
    }

    /// As `asked`, of the program `systemctl` names.
    fn asked_with(&self, systemctl: &[&str], arguments: &[&str]) -> Option<String> {
        let (program, read_by) = systemctl.split_first()?;
        let said = Command::new(program)
            .args(read_by)
            .args(self.words())
            .args(arguments)
            .output()
            .ok()?;
        said.status
            .success()
            .then(|| String::from_utf8_lossy(&said.stdout).into_owned())
    }

    /// What a unit started through this door is told of its asker's
    /// environment, which `named` reads, as words for `systemd-run`.
    fn told(&self, named: impl Fn(&str) -> Option<String>) -> Vec<String> {
        match self {
            Self::Plain => Vec::new(),
            Self::Machine(_) => CARRIED
                .iter()
                .filter_map(|name| {
                    let value = named(name).filter(|value| !value.is_empty())?;
                    Some(format!("--setenv={name}={value}"))
                })
                .collect(),
        }
    }

    /// Start a unit through this door, `systemd-run` given `words`, its
    /// options and then the command, after what the unit is told of its
    /// asker's: whether systemd took it.
    pub fn started(&self, words: &[String]) -> bool {
        self.started_with(&[SYSTEMD_RUN], |name| std::env::var(name).ok(), words)
    }

    /// As `started`, by the program `systemd_run` names, the asker's
    /// environment read by `named`.
    fn started_with(
        &self,
        systemd_run: &[&str],
        named: impl Fn(&str) -> Option<String>,
        words: &[String],
    ) -> bool {
        let Some((program, read_by)) = systemd_run.split_first() else {
            return false;
        };
        Command::new(program)
            .args(read_by)
            .args(self.words())
            .args(self.told(named))
            .args(words)
            .status()
            .is_ok_and(|status| status.success())
    }
}

/// The door that answers `systemctl` asked `arguments`, and what it
/// said; nothing where no door does. An ask that shows a unit ends well
/// whether or not the unit is there, so one that fails reached no
/// manager.
pub fn reached(arguments: &[&str]) -> Option<(Door, String)> {
    reached_with(&[SYSTEMCTL], user().as_deref(), arguments)
}

/// As `reached`, of the program `systemctl` names, the machine's door
/// asked for the manager of `user` where one is known.
fn reached_with(
    systemctl: &[&str],
    user: Option<&str>,
    arguments: &[&str],
) -> Option<(Door, String)> {
    let machines = user.map(|user| Door::Machine(user.to_owned()));
    // The plain door first, and the machine's only where it is refused:
    // a lane whose own `systemctl` goes by the machine already answers
    // the plain ask, and would be sent there twice.
    [Some(Door::Plain), machines]
        .into_iter()
        .flatten()
        .find_map(|door| {
            let said = door.asked_with(systemctl, arguments)?;
            Some((door, said))
        })
}

/// The user merge-net runs as, by number, which the machine's door takes
/// as it takes a name: the owner of the process's own entry in `/proc`.
fn user() -> Option<String> {
    let entry = std::fs::metadata("/proc/self").ok()?;
    Some(entry.uid().to_string())
}

#[cfg(test)]
mod tests;
