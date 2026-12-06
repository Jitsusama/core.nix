//! The user's manager, which starts the train's unit and a run again's
//! (`rerun.rs`) and says how they go, asked through whichever door
//! answers.
//!
//! `systemctl --user` and `systemd-run --user` reach the manager by the
//! asker's own session bus. A command run inside a fence that hides that
//! bus is refused there: on 6 December, with systemd 262, each said
//! "Failed to connect to user scope bus via local transport: No data
//! available" and ended 1, so a change that had passed could board no
//! train from inside such a fence and ran everything again alone. The
//! same asks given `--machine=<user>@.host` were answered, so that door
//! is tried where the plain one fails, however it fails, and the plain
//! one alone where it answers: a fenced shell whose own `systemctl`
//! already goes by the machine answers the plain ask, and is asked no
//! other way. That is what was seen, on one systemd, and not read from
//! systemd's source: the plain ask went to the manager's private socket
//! and the machine's to the user's bus, which the fence left reachable.
//! No check runs a real manager, so that door's working is held by hand.
//! The machine's door is tried only from a shell that names a runtime
//! folder holding the user's bus, the one case it was seen in
//! (`by_its_own_bus`).
//!
//! A unit holds its manager's environment, not its asker's, and keeps
//! it for as long as it goes. Its state folder is the one thing a unit
//! must share with its asker, since a train reads its riders there and
//! a run again writes its log there, so a unit is told it through
//! either door, named whole. What else is told goes through the
//! machine's door alone, where the asker is fenced and its shell names
//! where its work is: the store, the git configuration and the
//! temporary folder. Through the plain door those stay the manager's
//! own, as they always were: an unfenced asker's temporary folder may
//! be one session's, gone with it while the train goes on, and its git
//! configuration may sign by an agent the unit is denied. Nothing else
//! is told, as systemd keeps what a unit is told in the unit's record.
//!
//! A unit started so runs under the user's manager and outside its
//! asker's fence, as one started by the plain door outside a fence
//! always has: what the fence kept from the asker it doesn't keep from
//! the train. The user asked for and the folders told are as the asker
//! sees them, and the manager reads them outside the fence, so the
//! door relies on a fence that keeps the user's number and those paths
//! as the machine has them, as the one it was seen through did: there
//! a unit started so ran in the folder it was given and wrote its log.
//! It also takes a fenced asker to be as trusted as its user: the git
//! configuration it names is read outside its fence by a unit that
//! signs and pushes, which is no more than such an asker can do with
//! `systemd-run` through that door itself.

use std::ffi::OsString;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Output};

/// What each ask and each start of the manager runs under: stopped
/// after five seconds and killed two later, as a send's start is
/// (`told.rs`). `ready` waits on each, and a manager that never answers
/// would hold it and every gate behind it. One for a case and for the
/// machine's own, so the words a case holds are the words that ship.
const WITHIN: [&str; 4] = ["timeout", "-k", "2", "5"];

/// What a unit's stop runs under. A stop is the one ask that waits on
/// the unit's own processes and not on the manager: a run again's gate
/// leaves an ender that ignores the signal and gives its shell ten
/// seconds before it kills it and removes its checkout, and the unit
/// is there until that ends. Cut at an ask's five, the start after it
/// met a unit still stopping and was refused.
const STOPS_WITHIN: [&str; 4] = ["timeout", "-k", "2", "5"];

/// What asks the manager of a unit. None in a test, so no case reaches
/// a manager and starts or stops a unit of the machine's.
#[cfg(not(test))]
const SYSTEMCTL: [&str; 1] = ["systemctl"];
#[cfg(test)]
const SYSTEMCTL: [&str; 1] = ["/nonexistent/systemctl"];

/// What starts a unit: none in a test, as above.
#[cfg(not(test))]
const SYSTEMD_RUN: [&str; 1] = ["systemd-run"];
#[cfg(test)]
const SYSTEMD_RUN: [&str; 1] = ["/nonexistent/systemd-run"];

/// How `timeout` ends when it stopped what it ran. Where it had to
/// kill it, it kills itself beside it, and ends by that signal with no
/// code at all: GNU timeout 9 did on 6 December, asked to run a
/// program that ignored its first signal.
const STOPPED: i32 = 124;
const KILLED: i32 = 9;

/// How much of a refusal is said on.
const SAID_AT_MOST: usize = 300;

/// What of its asker's environment a unit started through the machine's
/// door is told, where the asker names it: the store Nix builds in, the
/// git configuration that signs and pushes, and where trees are checked
/// out and sockets made, which the manager's own temporary folder may
/// have no room for. The repository asked of and where the mesh keeps
/// its state are left to the manager's own on purpose: no fenced shell
/// seen names either, so what the train has always read stands. An
/// asker that names a repository of its own beside its state folder, as
/// a shell proving the net may, gets a train that reads its folder's
/// riders and asks the manager's repository of them: such a shell
/// starts its train by hand, as `ready` can't start one for it.
const CARRIED: [&str; 3] = ["NIX_REMOTE", "GIT_CONFIG_GLOBAL", "TMPDIR"];

/// The programs the user's manager is reached by, whose manager it is
/// and what the asker's environment names: the machine's own outside a
/// case, and stand-ins in one, so what `ready` does with a door is run
/// by its cases and not only what a door is.
pub struct Manager<'a> {
    /// What each ask and each start runs under, as a program and its
    /// first words; nothing for no bound.
    pub within: &'a [&'a str],
    /// What a unit's stop runs under, likewise.
    pub stops_within: &'a [&'a str],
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
            within: &WITHIN,
            stops_within: &STOPS_WITHIN,
            systemctl: &SYSTEMCTL,
            systemd_run: &SYSTEMD_RUN,
            user: by_its_own_bus(user(), std::env::var_os("XDG_RUNTIME_DIR")),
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
        let machines = self.user.clone().map(Door::Machine);
        let mut refused = String::new();
        // The plain door first, and the machine's only where it fails:
        // a fenced shell whose own `systemctl` goes by the machine
        // already answers the plain ask, and would be sent there twice.
        // Any failure sends the ask on, not only the refusal seen, so
        // the wording of another systemd's keeps no asker off the train.
        for door in [Some(Door::Plain), machines].into_iter().flatten() {
            match door.asked_with(self.within, self.systemctl, arguments) {
                Ok(said) => return Ok((door, said)),
                Err(why) => refused = why,
            }
        }
        Err(refused)
    }

    /// What `systemctl` says through `door`, asked `arguments`; nothing
    /// where the ask is refused or fails.
    pub fn asked(&self, door: &Door, arguments: &[&str]) -> Option<String> {
        door.asked_with(self.within, self.systemctl, arguments).ok()
    }

    /// Stop `unit` through `door`, waited on for as long as a stop is
    /// given, which is longer than an ask.
    ///
    /// # Errors
    ///
    /// Where the stop is refused, fails or isn't done in time, with
    /// what it said.
    pub fn stopped(&self, door: &Door, unit: &str) -> Result<(), String> {
        // A stand-in for the red: a stop is cut off as an ask is.
        let _ = self.stops_within;
        door.asked_with(self.within, self.systemctl, &["stop", unit])
            .map(|_| ())
    }

    /// Start a unit through `door`, `systemd-run` given `words`, its
    /// options and then the command, after what the unit is told of its
    /// asker's, whose state folder is `state`: whether systemd took it.
    /// What systemd says of a start it refuses goes to the asker's own
    /// standard error.
    pub fn started(&self, door: &Door, state: &Path, words: &[String]) -> bool {
        let Some(mut start) = run_as(self.within, self.systemd_run) else {
            return false;
        };
        start
            .args(door.words())
            .args(door.told(state, self.named))
            .args(words)
            .status()
            .is_ok_and(|status| status.success())
    }
}

/// The program `words` name, to be run with the words after its name,
/// under what `within` names before it.
fn run_as(within: &[&str], words: &[&str]) -> Option<Command> {
    let words: Vec<&str> = within.iter().chain(words).copied().collect();
    let (program, read_by) = words.split_first()?;
    let mut run = Command::new(program);
    run.args(read_by);
    Some(run)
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
    /// `arguments` under what `within` names.
    ///
    /// # Errors
    ///
    /// Where the ask is refused or fails, with what it said.
    fn asked_with(
        &self,
        within: &[&str],
        systemctl: &[&str],
        arguments: &[&str],
    ) -> Result<String, String> {
        let asked = [within, systemctl].concat().join(" ");
        let said = run_as(within, systemctl)
            .ok_or_else(|| "no program was named to ask it".to_owned())?
            .args(self.words())
            .args(arguments)
            .output()
            .map_err(|why| format!("{asked} couldn't be run: {why}"))?;
        if said.status.success() {
            Ok(String::from_utf8_lossy(&said.stdout).into_owned())
        } else {
            Err(refusal(&asked, &said))
        }
    }

    /// What a unit started through this door is told, as words for
    /// `systemd-run`: its asker's state folder `state`, named whole,
    /// and through the machine's door what else of its asker's
    /// environment `named` reads. A state folder that can't be named
    /// whole isn't told, and the unit reads its own as it did.
    fn told(&self, state: &Path, named: impl Fn(&str) -> Option<String>) -> Vec<String> {
        let state = std::path::absolute(state)
            .ok()
            .map(|whole| format!("--setenv=MERGE_NET_STATE={}", whole.display()));
        let carried = CARRIED
            .iter()
            .filter(|_| matches!(self, Self::Machine(_)))
            .filter_map(|name| {
                let value = named(name).filter(|value| !value.is_empty())?;
                Some(format!("--setenv={name}={value}"))
            });
        state.into_iter().chain(carried).collect()
    }
}

/// What an ask that ended badly said, for the asker to read: that it
/// gave no answer where `timeout` stopped it, else the last line of its
/// standard error, without control characters and cut short, as words
/// from another program are wherever a session told to act reads them.
fn refusal(asked: &str, said: &Output) -> String {
    // A stand-in for the red: only a code is read.
    let _ = (KILLED, said.status.signal());
    if said.status.code() == Some(STOPPED) || said.status.code() == Some(137) {
        return format!("{asked} gave no answer in time and was stopped");
    }
    let stderr = String::from_utf8_lossy(&said.stderr);
    let last = stderr.lines().rev().find(|line| !line.trim().is_empty());
    last.map_or_else(|| format!("{asked} ended badly and said nothing"), said_on)
}

/// Words from another program as they are said on to the asker:
/// without control characters and cut short.
pub fn said_on(words: &str) -> String {
    words
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(SAID_AT_MOST)
        .collect()
}

/// The user the machine's door is asked for, `user`, only where the
/// asker's shell names a runtime folder, `runtime`, that holds the
/// user's own bus. Asked for its own user's manager from such a shell,
/// systemd goes straight to that bus, as its debug lines showed on 6
/// December, and the system's manager is never asked. From a shell
/// that names none it was not seen, and may go by the system's
/// manager, which on a machine whose policy puts an agent's start of a
/// unit to its person would ask them at every `ready`: there the
/// machine's door is left untried, and the asker runs alone as it did.
fn by_its_own_bus(user: Option<String>, runtime: Option<OsString>) -> Option<String> {
    // A stand-in for the red: the door is tried whatever is named.
    let _ = runtime;
    user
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
