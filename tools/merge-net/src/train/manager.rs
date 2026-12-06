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
//! is tried where the plain one is refused, however it words that, and
//! the plain one alone where it answers: a fenced shell whose own `systemctl`
//! already goes by the machine answers the plain ask, and is asked no
//! other way. That is what was seen, on one systemd, and not read from
//! systemd's source: the plain ask went to the manager's private socket
//! and the machine's to the user's bus, which the fence left reachable.
//! No check runs a real manager, so that door's working is held by hand.
//! A plain ask stopped at its bound was refused nothing: the asker's
//! own bus is there and slow, so the ask goes on to no other door, and
//! the manager is unheard.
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
use std::fmt;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitStatus, Output, Stdio};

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
const STOPS_WITHIN: [&str; 4] = ["timeout", "-k", "2", "30"];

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

/// How `timeout` ends when its own fork failed, and it ran nothing:
/// GNU timeout 9.12 did on 6 December under a limit of one process,
/// saying "fork system call failed: Resource temporarily
/// unavailable". That passes, so it is a silence, and no program is
/// tried, as none was found. It ends so too given words it won't
/// take, which would stand: those it is given here it takes
/// (`WITHIN`), so no 125 of its own stands.
const UNFORKED: i32 = 125;

/// How `timeout` ends when it found the program and couldn't run it:
/// GNU timeout 9.12 did on 6 December for a program its asker may not
/// run and for one named through a file, which stand, and does for
/// one the machine had no memory to run, which passes. Only its
/// words tell those apart, in whatever language its shell speaks, so
/// merge-net tries the program itself (`found`). A program that
/// isn't there ends it 127, which stands and stays a refusal.
const FOUND_UNRUN: i32 = 126;

/// How each line `timeout` says of itself opens: its name as it was
/// run, which no language changes, and it is run here by this name
/// (`WITHIN`, `STOPS_WITHIN`). One line of GNU's doesn't open so,
/// the hint after words it won't take, "Try 'timeout --help' for
/// more information.", as 9.12 said on 6 December: it ends a 125
/// that stands, which an ask and a stop read as the refusal it
/// should be, a start reading no words, and the words given here
/// it takes. A program may end 125 or 126 itself,
/// as one that wraps another does where it can't invoke what it
/// wraps, and the ending doesn't tell whose it was. An ask's last
/// line does: one that doesn't open so is its program's, which ran,
/// and is that program's refusal as any other ending of it is. That
/// is taken knowingly for a wrapper too, which ends 126 in its own
/// words where its own start of what it wraps failed for no memory,
/// a want that passes. Its asker goes on to the machine's door.
/// Refused there too, it may be told to ask from another shell.
/// Answered there, as an asker no fence keeps from its own bus may
/// be, its train is started through that door and told its
/// temporary folder and git configuration (`CARRIED`), which
/// `reached` keeps from such an asker's unit where the plain door
/// was only slow. A wrapper's other endings for that want always
/// went those two ways, and a hold nothing ends is the worse. An
/// ask that said nothing is held, as nothing shows whose ending it
/// was, and so is one whose program's last line opens as the
/// bound's does, as a wrapper's that bounds what it wraps with
/// `timeout` itself. A start's
/// words go to its asker's own standard error, unread here, so a
/// start is read by its ending alone: systemd 262's manual gives a
/// `systemd-run` that waits on no unit, as none here does, its own
/// failure alone.
const BOUND_SAYS: &str = "timeout: ";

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
/// riders and asks the manager's repository of them. Nothing here
/// stops that, and none was seen: such an asker's riders would be
/// ones the repository asked doesn't hold.
const CARRIED: [&str; 3] = ["NIX_REMOTE", "GIT_CONFIG_GLOBAL", "TMPDIR"];

/// How an ask or a start of the manager that didn't end well ended,
/// with what is said of it. They are kept apart because they mean
/// different things of the unit asked of: a refusal is the manager's
/// or the door's own answer, and silence is no answer at all, after
/// which a start may yet be taken and a unit may well go. A unit
/// still stopping is an answer that passes by itself: no start of it
/// is taken until it has gone, and one is then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failed {
    /// It was refused, or couldn't be made.
    Refused(String),
    /// It gave no answer: stopped at its bound, or never asked at
    /// all, its program kept from running by a want that passes or
    /// may, whether the program is the bound or what the bound runs.
    Silent(String),
    /// The unit was shown still stopping, so no start of it was made
    /// or taken.
    Stopping(String),
}

/// What a silence says of the manager: true of one stopped at its
/// bound and of one whose program never ran, which asked nothing.
pub const UNHEARD: &str = "the user's manager gave no answer or was asked nothing";

impl Failed {
    /// What it says of the manager, for an asker that then knows
    /// nothing of a unit: silence is the manager's or the machine's,
    /// and may pass, as a unit's stopping does, where a refusal by
    /// every door is the asker's shell's, and stands for as long as
    /// that shell is the one asking. Which silence it was is in its
    /// own words, said beside this wherever an asker is told.
    pub fn of_the_manager(&self) -> &'static str {
        match self {
            Self::Refused(_) => "no door reached the user's manager from this shell",
            Self::Silent(_) => UNHEARD,
            Self::Stopping(_) => "the user's manager showed the unit still stopping",
        }
    }

    /// What its asker does about it: asking again ends a silence and
    /// finds a unit that was stopping gone, and never ends a refusal.
    pub fn step(&self) -> &'static str {
        match self {
            Self::Refused(_) => "ask merge-net ready from a shell that reaches the user's manager",
            Self::Silent(_) | Self::Stopping(_) => "ask merge-net ready again",
        }
    }
}

impl fmt::Display for Failed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Refused(said) | Self::Silent(said) | Self::Stopping(said)) = self;
        f.write_str(said)
    }
}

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
    /// Where no door answers, with how the last one asked failed.
    pub fn reached(&self, arguments: &[&str]) -> Result<(Door, String), Failed> {
        let machines = self.user.clone().map(Door::Machine);
        let mut failed = Failed::Refused("no door was asked".to_owned());
        // The plain door first, and the machine's only where it is
        // refused: a fenced shell whose own `systemctl` goes by the
        // machine already answers the plain ask, and would be sent
        // there twice. Any refusal sends the ask on, not only the one
        // seen, so the wording of another systemd's keeps no asker off
        // the train.
        for door in [Some(Door::Plain), machines].into_iter().flatten() {
            match door.asked_with(self.within, self.systemctl, arguments) {
                Ok(said) => return Ok((door, said)),
                // A door that gave no answer in time is there, and
                // slow: the machine's is for an asker fenced off from
                // its own bus, and what is started through it is told
                // its asker's temporary folder and git configuration,
                // which an unfenced asker's unit must not be. That
                // holds of a silence alone, a slow door's or an ask
                // never made: an unfenced asker whose plain ask was
                // refused goes on to the machine's door like any
                // other (`BOUND_SAYS`).
                Err(silent @ Failed::Silent(_)) => return Err(silent),
                Err(refused) => failed = refused,
            }
        }
        Err(failed)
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
        door.asked_with(self.stops_within, self.systemctl, &["stop", unit])
            .map(|_| ())
            .map_err(|failed| failed.to_string())
    }

    /// Start a unit through `door`, `systemd-run` given `words`, its
    /// options and then the command, after what the unit is told of its
    /// asker's, whose state folder is `state`. What systemd says of a
    /// start it refuses goes to the asker's own standard error.
    ///
    /// # Errors
    ///
    /// Where systemd didn't take it: refused, or stopped at its bound
    /// with no answer, after which the manager may take it yet.
    pub fn started(&self, door: &Door, state: &Path, words: &[String]) -> Result<(), Failed> {
        let asked = [self.within, self.systemd_run].concat().join(" ");
        let Some(mut start) = run_as(self.within, self.systemd_run) else {
            return Err(Failed::Refused(
                "no program was named to start it".to_owned(),
            ));
        };
        let ended = start
            .args(door.words())
            .args(door.told(state, self.named))
            .args(words)
            .status();
        match ended {
            Ok(status) if status.success() => Ok(()),
            Ok(status) if cut_off(status) => Err(Failed::Silent(format!(
                "{asked} gave no answer in time and was stopped"
            ))),
            Ok(status) => Err(found(
                self.systemd_run,
                status,
                never_run(&asked, status).map_or_else(
                    || Failed::Refused(format!("{asked} was refused")),
                    Failed::Silent,
                ),
            )),
            Err(why) => Err(unrun(&asked, &why)),
        }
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
    /// Where the ask is refused, fails or gives no answer in time,
    /// with what it said.
    fn asked_with(
        &self,
        within: &[&str],
        systemctl: &[&str],
        arguments: &[&str],
    ) -> Result<String, Failed> {
        let asked = [within, systemctl].concat().join(" ");
        let said = run_as(within, systemctl)
            .ok_or_else(|| Failed::Refused("no program was named to ask it".to_owned()))?
            .args(self.words())
            .args(arguments)
            .output()
            .map_err(|why| unrun(&asked, &why))?;
        if said.status.success() {
            Ok(String::from_utf8_lossy(&said.stdout).into_owned())
        } else {
            Err(found(systemctl, said.status, refusal(&asked, &said)))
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
/// That line is `timeout`'s own where it ran nothing, and is then a
/// silence's and no refusal's, said after how the ask ended, so what
/// another program said follows merge-net's own words. An ask that
/// ended as `timeout` does when it ran nothing, in a last line that
/// isn't `timeout`'s, ended so itself (`BOUND_SAYS`).
fn refusal(asked: &str, said: &Output) -> Failed {
    if cut_off(said.status) {
        return Failed::Silent(format!("{asked} gave no answer in time and was stopped"));
    }
    let stderr = String::from_utf8_lossy(&said.stderr);
    let last = stderr.lines().rev().find(|line| !line.trim().is_empty());
    let its_own = last.is_some_and(|last| !last.starts_with(BOUND_SAYS));
    match never_run(asked, said.status).filter(|_| !its_own) {
        Some(unsaid) => Failed::Silent(match last {
            Some(last) => format!("{unsaid}: {}", said_on(last)),
            None => unsaid,
        }),
        None => Failed::Refused(
            last.map_or_else(|| format!("{asked} ended badly and said nothing"), said_on),
        ),
    }
}

/// What is said of `asked` where it ended as `timeout` does when it
/// ran nothing, and nothing where it ended any other way.
fn never_run(asked: &str, status: ExitStatus) -> Option<String> {
    let code = status.code()?;
    matches!(code, UNFORKED | FOUND_UNRUN)
        .then(|| format!("{asked} ended {code}, its program never run"))
}

/// How an ask or a start of `program` failed that ended as `ended`
/// under its bound, which read from that ending alone is `failed`.
/// Where the bound found the program and couldn't run it, merge-net
/// tries it itself, under no bound: one it doesn't find or may not
/// run stands for as long as this shell is the one asking, and is
/// the refusal `unrun` makes of it, so its asker is told the step
/// that ends it and runs its own as it always has. Any other want,
/// and a program that does start, leaves what the bound's ending
/// said, a silence: the want that kept it from running has passed,
/// or may. An ask already read as its program's own refusal ran, and
/// is tried for nothing.
fn found(program: &[&str], ended: ExitStatus, failed: Failed) -> Failed {
    if ended.code() != Some(FOUND_UNRUN) || matches!(failed, Failed::Refused(_)) {
        return failed;
    }
    match tried(program).map_err(|why| unrun(&program.join(" "), &why)) {
        Err(refused @ Failed::Refused(_)) => refused,
        _ => failed,
    }
}

/// What a try of `program` runs: the program under no bound, asked
/// only its version, none of a door's words, so it asks no manager
/// anything, and given nothing to read or to write on.
fn trial(program: &[&str]) -> Option<Command> {
    let mut asked = run_as(&[], program)?;
    asked
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Some(asked)
}

/// Start `program` as a try of it, and end it at once, giving how
/// it ended where that was heard. Whether it can be started is all
/// that is wanted, and the start alone says so: what it does is
/// never waited on, so a program that hangs when asked its version
/// holds no asker here. The start itself is waited on, under no
/// bound: its bound's start of the same file failed at once a
/// moment before.
///
/// # Errors
///
/// Where it couldn't be started, with why.
fn tried(program: &[&str]) -> io::Result<Option<ExitStatus>> {
    let Some(mut asked) = trial(program) else {
        return Ok(None);
    };
    let mut started = asked.spawn()?;
    // It started, which is the answer. The kill fails only where
    // merge-net may not signal what it started, as a program that
    // became another user: the wait after it, which leaves no child
    // of merge-net's own behind, is then as long as that program
    // runs. The kill reaches the program started alone, so what
    // that started itself runs on, waited on by nobody here.
    let _ = started.kill();
    Ok(started.wait().ok())
}

/// How an ask or a start failed whose program, `asked`, couldn't be
/// run, for `why`. Nothing was asked of any door, so it is no door's
/// refusal. A program that isn't there, or that the asker may not
/// run, stands for as long as that shell is the one asking, and is
/// told as its refusal. Any other want passes, as a fork that fails
/// on a loaded machine does: told as the shell's standing state, it
/// sent a head behind main to rebase and a rider to another shell,
/// where asking again would have ended it. That is a silence.
fn unrun(asked: &str, why: &io::Error) -> Failed {
    let said = format!("{asked} couldn't be run: {why}");
    match why.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied => Failed::Refused(said),
        _ => Failed::Silent(said),
    }
}

/// Whether what ended so was stopped by `timeout` at its bound.
pub(super) fn cut_off(status: ExitStatus) -> bool {
    status.code() == Some(STOPPED) || status.signal() == Some(KILLED)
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
    let bus = Path::new(&runtime.filter(|named| !named.is_empty())?).join("bus");
    user.filter(|_| bus.exists())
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
