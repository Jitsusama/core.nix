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
use std::path::Path;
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

/// The programs the user's manager is reached by, whose manager it is
/// and what the asker's environment names: the machine's own outside a
/// case, and stand-ins in one, so what `ready` does with a door is run
/// by its cases and not only what a door is.
pub struct Manager<'a> {
    /// What asks the manager of a unit, as a program and its first words.
    pub systemctl: &'a [&'a str],
    /// What starts a unit, likewise.
    pub systemd_run: &'a [&'a str],
    /// The user whose manager the machine's door is asked for.
    pub user: Option<String>,
    /// What the asker's environment names.
    pub named: fn(&str) -> Option<String>,
}

impl Manager<'static> {
    /// The manager of the user merge-net runs as.
    pub fn of_the_user() -> Self {
        Self {
            systemctl: &[SYSTEMCTL],
            systemd_run: &[SYSTEMD_RUN],
            user: user(),
            named: |name| std::env::var(name).ok(),
        }
    }
}

impl Manager<'_> {
    /// The door that answers `systemctl` asked `arguments`, and what it
    /// said. An ask that shows a unit ends well whether or not the unit
    /// is there, so one that fails reached no manager.
    ///
    /// # Errors
    ///
    /// Where no door answers, with what the last one asked said.
    pub fn reached(&self, arguments: &[&str]) -> Result<(Door, String), String> {
        reached_with(self.systemctl, self.user.as_deref(), arguments).ok_or_else(String::new)
    }

    /// What `systemctl` says through `door`, asked `arguments`; nothing
    /// where the ask is refused or fails.
    pub fn asked(&self, door: &Door, arguments: &[&str]) -> Option<String> {
        door.asked_with(self.systemctl, arguments)
    }

    /// Start a unit through `door`, `systemd-run` given `words`, its
    /// options and then the command, after what the unit is told of its
    /// asker's, whose state folder is `state`: whether systemd took it.
    pub fn started(&self, door: &Door, state: &Path, words: &[String]) -> bool {
        let _ = state;
        door.started_with(self.systemd_run, self.named, words)
    }
}

/// A program run as `words` name it.
fn bounded(words: &[&str]) -> Option<Command> {
    let (program, read_by) = words.split_first()?;
    let mut bounded = Command::new(program);
    bounded.args(read_by);
    Some(bounded)
}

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

    /// What the program `systemctl` names says through this door, asked
    /// `arguments`; nothing where the ask is refused or fails.
    fn asked_with(&self, systemctl: &[&str], arguments: &[&str]) -> Option<String> {
        let said = bounded(systemctl)?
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

    /// Start a unit through this door by the program `systemd_run`
    /// names, given `words`, its options and then the command, after
    /// what the unit is told of its asker's environment, read by
    /// `named`: whether systemd took it.
    fn started_with(
        &self,
        systemd_run: &[&str],
        named: impl Fn(&str) -> Option<String>,
        words: &[String],
    ) -> bool {
        let Some(mut start) = bounded(systemd_run) else {
            return false;
        };
        start
            .args(self.words())
            .args(self.told(named))
            .args(words)
            .status()
            .is_ok_and(|status| status.success())
    }
}

/// The door that answers the program `systemctl` names, asked
/// `arguments`, and what it said, the machine's door asked for the
/// manager of `user` where one is known; nothing where no door does.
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
pub mod stand_ins;
#[cfg(test)]
mod tests;
