//! A package's guard: what a swap of it waits on, and what reads how the
//! swap went and turns it back.
//!
//! A swap of the harness moves the code every running pi follows, and
//! one that changes the pi hosts' own code restarts them, with every
//! session they hold. Through 17 December 2026 a session armed each such
//! swap on a laptop by hand, a second session said when its person's
//! keys were still, a third read how it went and each session that
//! waited on it was told by a message: 163 waits on one cloud machine
//! that day named the laptop's update, 486 hours of them. So a package
//! may name a guard, and the update asks it in their place:
//!
//! - `restarts` says whether the swap restarts something its person
//!   meets: 0 that it does, 1 that it doesn't. Anything else, a command
//!   that can't start or one that runs past [`ANSWERS_WITHIN`] among
//!   them, reads as that it does. A guard that names none restarts
//!   nothing, unless it asks something only of a swap that restarts:
//!   then every swap reads as one that does, since nothing tells them
//!   apart.
//! - `waitsWhile` is commands that answer as `test` does: 0 while the
//!   swap waits, 1 while it may go, and anything else as a wait it
//!   couldn't tell. Each has its why, said with the last line the
//!   command wrote to stderr, and may be asked only of a swap that
//!   restarts. The first that waits ends the asking.
//! - `after` is run with the word `before` just ahead of the swap, its
//!   words kept in a file, and with `after` once `current` has moved,
//!   given that file: 0 keeps the swap, with the last line it wrote to
//!   stderr kept beside the move, 1 turns it back, and anything else
//!   says the swap went unread and turns nothing, since a reader that
//!   broke says nothing of the version.
//!
//! Each command is given the swap in its environment: `PI_PACKAGES_KEY`,
//! the package as status names it; `PI_PACKAGES_FROM` and
//! `PI_PACKAGES_TO`, the folders of the version `current` names and the
//! one built; `PI_PACKAGES_FROM_COMMIT` and `PI_PACKAGES_TO_COMMIT`;
//! `PI_PACKAGES_MIRROR`, the package's mirror, for a check that asks git
//! of a commit, and `PI_PACKAGES_FETCHED`, yes or no, whether this
//! update fetched it; `PI_PACKAGES_FOLDER`, where the package is a
//! folder of its repository, since its versions are then named by the
//! last commit that moved the folder and not by the head somebody saw;
//! `PI_PACKAGES_RESTARTS`, yes or no, but for `restarts`
//! itself; and for `after`, `PI_PACKAGES_BEFORE`, the file of what
//! `before` said. It keeps the environment the update was started in,
//! since what it reads is the account's own: its runtime folder, its
//! units.
//!
//! Everything fails toward waiting but the reading after, which fails
//! toward leaving `current` where the swap put it and saying so.

use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

/// The longest a command asked before a swap may take to answer. Each is
/// a read of a file or a unit; one that hangs waits.
pub const ANSWERS_WITHIN: Duration = Duration::from_secs(30);

/// How often a running command is looked at.
const LOOK: Duration = Duration::from_millis(50);

/// One command a swap waits on, and why it waits while it answers 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub command: Vec<String>,
    pub why: String,
    /// Asked only of a swap that restarts something its person meets.
    pub restarting: bool,
}

/// The command that reads how a swap went, and how long it may take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct After {
    pub command: Vec<String>,
    pub within: Duration,
}

/// What a package's swap is guarded by.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Guard {
    pub restarts: Option<Vec<String>>,
    pub waits_while: Vec<Check>,
    pub after: Option<After>,
}

/// A command as the settings give one: words, the first a program.
fn command(value: &Value, what: &str) -> Result<Vec<String>, String> {
    let words: Option<Vec<String>> = value.as_array().and_then(|words| {
        words
            .iter()
            .map(|word| word.as_str().map(str::to_owned))
            .collect()
    });
    words
        .filter(|words| words.first().is_some_and(|program| !program.is_empty()))
        .ok_or_else(|| format!("{what} is no command: say its words as a list, the program first"))
}

impl Guard {
    /// The guard a package's settings hold.
    ///
    /// # Errors
    ///
    /// Names the part that is no command, has no why or no seconds: a
    /// guard half read would let through what it was put there to hold.
    pub fn from_json(value: &Value) -> Result<Self, String> {
        let Some(fields) = value.as_object() else {
            return Err("a guard is no set of fields".to_owned());
        };
        if let Some(stray) = fields
            .keys()
            .find(|key| !["restarts", "waitsWhile", "after"].contains(&key.as_str()))
        {
            return Err(format!(
                "a guard has no {stray}: it holds restarts, waitsWhile and after"
            ));
        }
        let restarts = match &value["restarts"] {
            Value::Null => None,
            words => Some(command(words, "a guard's restarts")?),
        };
        let waits_while = match &value["waitsWhile"] {
            Value::Null => Vec::new(),
            Value::Array(checks) => checks
                .iter()
                .map(|check| {
                    let why = check["why"]
                        .as_str()
                        .filter(|why| !why.trim().is_empty())
                        .ok_or("a guard's waitsWhile has a command with no why")?;
                    let restarting = match &check["restarting"] {
                        Value::Null => false,
                        Value::Bool(restarting) => *restarting,
                        other => {
                            return Err(format!(
                                "{other} doesn't say whether {why} is asked only of a swap \
                                 that restarts: say true or false"
                            ));
                        }
                    };
                    Ok(Check {
                        command: command(&check["command"], "a guard's waitsWhile command")?,
                        why: why.trim().to_owned(),
                        restarting,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?,
            _ => return Err("a guard's waitsWhile is no list".to_owned()),
        };
        let after = match &value["after"] {
            Value::Null => None,
            after => Some(After {
                command: command(&after["command"], "a guard's after")?,
                within: after["seconds"]
                    .as_u64()
                    .filter(|seconds| *seconds > 0)
                    .map(Duration::from_secs)
                    .ok_or("a guard's after says no seconds it may take")?,
            }),
        };
        Ok(Self {
            restarts,
            waits_while,
            after,
        })
    }
}

/// One swap, as each command of its guard is told it.
#[derive(Debug, Clone, Copy)]
pub struct Swap<'a> {
    /// The package, as status names it.
    pub key: &'a Path,
    /// The folder of the version `current` names.
    pub from: &'a Path,
    /// The folder of the version built.
    pub to: &'a Path,
    pub from_commit: &'a str,
    pub to_commit: &'a str,
    /// The package's mirror, and whether this update fetched it.
    pub mirror: &'a Path,
    pub fetched: bool,
    /// The folder of its repository the package is, where it is one.
    pub folder: Option<&'a str>,
    /// A folder of the package's for what the commands say.
    pub scratch: &'a Path,
}

/// What a guard said of a swap before it was made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Nothing waits.
    Goes { restarts: bool },
    /// It waits, and why.
    Waits { restarts: bool, why: String },
}

impl Asked {
    /// Whether the swap restarts something its person meets.
    #[must_use]
    pub fn restarts(&self) -> bool {
        match self {
            Self::Goes { restarts } | Self::Waits { restarts, .. } => *restarts,
        }
    }
}

/// How a command ended: its exit, where it made one, and the last line
/// it wrote to stderr, or why it made no exit.
struct Ran {
    code: Option<i32>,
    last: Option<String>,
}

/// What a command is given beside the swap.
#[derive(Clone, Copy, Default)]
struct Given<'a> {
    word: Option<&'a str>,
    restarts: Option<bool>,
    before: Option<&'a Path>,
    /// Where what it prints is kept; nowhere, it is dropped.
    says: Option<&'a Path>,
}

/// Run one command of a guard, stopped with all it started once `within`
/// has passed.
fn ran(words: &[String], swap: &Swap, given: Given, within: Duration) -> Ran {
    let unread = |why: String| Ran {
        code: None,
        last: Some(why),
    };
    let Some((program, args)) = words.split_first() else {
        return unread("it names no program".to_owned());
    };
    if let Err(error) = fs::create_dir_all(swap.scratch) {
        return unread(format!("{}: {error}", swap.scratch.display()));
    }
    let errors = swap.scratch.join("stderr");
    let opened = |path: &Path| File::create(path).map_err(|error| (path.to_owned(), error));
    let files = opened(&errors).and_then(|stderr| {
        let stdout = match given.says {
            Some(says) => Stdio::from(opened(says)?),
            None => Stdio::null(),
        };
        Ok((stdout, stderr))
    });
    let (stdout, stderr) = match files {
        Ok(files) => files,
        Err((path, error)) => return unread(format!("{}: {error}", path.display())),
    };
    let mut command = Command::new(program);
    command
        .args(args)
        .args(given.word)
        .env("PI_PACKAGES_KEY", swap.key)
        .env("PI_PACKAGES_FROM", swap.from)
        .env("PI_PACKAGES_TO", swap.to)
        .env("PI_PACKAGES_FROM_COMMIT", swap.from_commit)
        .env("PI_PACKAGES_TO_COMMIT", swap.to_commit)
        .env("PI_PACKAGES_MIRROR", swap.mirror)
        .env(
            "PI_PACKAGES_FETCHED",
            if swap.fetched { "yes" } else { "no" },
        )
        .env_remove("PI_PACKAGES_FOLDER")
        .env_remove("PI_PACKAGES_RESTARTS")
        .env_remove("PI_PACKAGES_BEFORE")
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .process_group(0);
    if let Some(folder) = swap.folder {
        command.env("PI_PACKAGES_FOLDER", folder);
    }
    if let Some(restarts) = given.restarts {
        command.env("PI_PACKAGES_RESTARTS", if restarts { "yes" } else { "no" });
    }
    if let Some(before) = given.before {
        command.env("PI_PACKAGES_BEFORE", before);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return unread(format!("{program} couldn't be started: {error}")),
    };
    let started = Instant::now();
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status.code()),
            Ok(None) if started.elapsed() > within => {
                break Err(format!(
                    "{program} ran past {} s and was stopped",
                    within.as_secs()
                ));
            }
            Ok(None) => thread::sleep(LOOK),
            Err(error) => break Err(format!("{program} couldn't be waited for: {error}")),
        }
    };
    stop_group(child.id());
    // Reaps it where it was stopped; where it ended, it was reaped already.
    let _ = child.wait();
    match ended {
        Ok(Some(code)) => Ran {
            code: Some(code),
            last: last_line(&errors),
        },
        Ok(None) => unread(format!("{program} was ended by a signal")),
        Err(why) => unread(why),
    }
}

/// The last line with words in it that a command wrote to stderr.
fn last_line(errors: &Path) -> Option<String> {
    // A file that can't be read gives no line and nothing more: the
    // line only adds a detail to what the command's exit already said.
    let said = fs::read(errors).ok()?;
    String::from_utf8_lossy(&said)
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Kill every process left in the group `leader` leads, as a warm's is
/// (warm.rs): with none left, the kill finds nothing.
fn stop_group(leader: u32) {
    if let Ok(leader) = libc::pid_t::try_from(leader) {
        // SAFETY: kill takes no pointers; a group already gone is ESRCH,
        // which is nothing to do.
        unsafe {
            libc::kill(-leader, libc::SIGKILL);
        }
    }
}

/// A why with what its command said last, where it said anything.
fn told(why: &str, last: Option<String>) -> String {
    match last {
        Some(last) => format!("{why}: {last}"),
        None => why.to_owned(),
    }
}

/// Ask `guard` of `swap` before it is made: whether it restarts, and the
/// first thing it waits on, if anything.
#[must_use]
pub fn asked(guard: &Guard, swap: &Swap) -> Asked {
    let restarts = match &guard.restarts {
        // Only a plain no is one: what can't be told restarts.
        Some(words) => ran(words, swap, Given::default(), ANSWERS_WITHIN).code != Some(1),
        // With no way to tell, a wait asked only of a swap that
        // restarts is asked of every swap, never of none.
        None => guard.waits_while.iter().any(|check| check.restarting),
    };
    let given = Given {
        restarts: Some(restarts),
        ..Given::default()
    };
    for check in &guard.waits_while {
        if check.restarting && !restarts {
            continue;
        }
        let ran = ran(&check.command, swap, given, ANSWERS_WITHIN);
        let why = match ran.code {
            Some(1) => continue,
            Some(0) => told(&check.why, ran.last),
            Some(code) => told(
                &format!("{}, which couldn't be told (it ended {code})", check.why),
                ran.last,
            ),
            None => told(&format!("{}, which couldn't be told", check.why), ran.last),
        };
        return Asked::Waits { restarts, why };
    }
    Asked::Goes { restarts }
}

/// Where what `before` said of a swap is kept until `after` has read it.
fn before_file(swap: &Swap) -> PathBuf {
    swap.scratch.join("before")
}

/// Run `after`'s command with the word `before`, ahead of the swap, and
/// say the file its words are kept in.
///
/// # Errors
///
/// Says why the reading before couldn't be made, which the swap waits
/// on: a reading after with nothing to set itself against tells nothing.
pub fn before(after: &After, swap: &Swap, restarts: bool) -> Result<PathBuf, String> {
    let says = before_file(swap);
    let given = Given {
        word: Some("before"),
        restarts: Some(restarts),
        before: None,
        says: Some(&says),
    };
    let ran = ran(&after.command, swap, given, ANSWERS_WITHIN);
    match ran.code {
        Some(0) => Ok(says),
        Some(code) => Err(told(&format!("it ended {code}"), ran.last)),
        None => Err(ran.last.unwrap_or_else(|| "it made no exit".to_owned())),
    }
}

/// What the reading after a swap said of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Read {
    /// The swap stands, with what the reading said of it as it ended,
    /// where it said anything: that it saw less than it was to.
    Kept(Option<String>),
    /// The swap is to be turned back, and why.
    TurnBack(String),
    /// The reading couldn't tell, and why: the swap stands, unread.
    Unread(String),
}

/// Run `after`'s command with the word `after`, once the swap is made,
/// given the file `before` wrote.
#[must_use]
pub fn after(after: &After, swap: &Swap, restarts: bool, before: &Path) -> Read {
    let given = Given {
        word: Some("after"),
        restarts: Some(restarts),
        before: Some(before),
        says: None,
    };
    let ran = ran(&after.command, swap, given, after.within);
    let read = match ran.code {
        Some(0) => Read::Kept(ran.last),
        Some(1) => Read::TurnBack(
            ran.last
                .unwrap_or_else(|| "its reading after said so, and no more".to_owned()),
        ),
        Some(code) => Read::Unread(told(&format!("its reading after ended {code}"), ran.last)),
        None => Read::Unread(
            ran.last
                .unwrap_or_else(|| "its reading after made no exit".to_owned()),
        ),
    };
    // Read, or never to be: the next swap writes its own.
    let _ = fs::remove_file(before);
    read
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_guard_reads_back_each_part_it_was_given() {
        let guard = Guard::from_json(&json!({
            "restarts": ["/bin/restarts", "--hosts"],
            "waitsWhile": [
                { "command": ["/bin/held"], "why": "a hold stands" },
                { "command": ["/bin/here"], "why": "someone is here", "restarting": true },
            ],
            "after": { "command": ["/bin/read"], "seconds": 240 },
        }))
        .expect("a guard");

        assert_eq!(
            guard,
            Guard {
                restarts: Some(vec!["/bin/restarts".to_owned(), "--hosts".to_owned()]),
                waits_while: vec![
                    Check {
                        command: vec!["/bin/held".to_owned()],
                        why: "a hold stands".to_owned(),
                        restarting: false,
                    },
                    Check {
                        command: vec!["/bin/here".to_owned()],
                        why: "someone is here".to_owned(),
                        restarting: true,
                    },
                ],
                after: Some(After {
                    command: vec!["/bin/read".to_owned()],
                    within: Duration::from_secs(240),
                }),
            }
        );
    }

    #[test]
    fn a_command_that_runs_past_its_time_is_stopped_with_all_it_started() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let folder = scratch.path();
        let swap = Swap {
            key: Path::new("example.org/package"),
            from: folder,
            to: folder,
            from_commit: "0123",
            to_commit: "4567",
            mirror: folder,
            fetched: true,
            folder: None,
            scratch: &folder.join("guard"),
        };
        let mark = folder.join("outlived");
        // A child of the command's own, which would write its mark were
        // it left running once the command was stopped.
        let words = [
            "sh".to_owned(),
            "-c".to_owned(),
            format!("(sleep 1; touch {}) & sleep 30", mark.display()),
        ];

        let ran = ran(&words, &swap, Given::default(), Duration::from_millis(200));
        thread::sleep(Duration::from_millis(1500));

        assert_eq!(ran.code, None, "a command stopped made an exit");
        assert_eq!(
            ran.last.as_deref(),
            Some("sh ran past 0 s and was stopped"),
            "why it made no exit is said some other way"
        );
        assert!(!mark.exists(), "what the command started outlived it");
    }

    #[test]
    fn a_guard_half_said_is_refused_whole() {
        for (wrong, names) in [
            (json!([]), "no set of fields"),
            (json!({ "restart": ["/bin/x"] }), "has no restart"),
            (json!({ "restarts": "/bin/x" }), "restarts is no command"),
            (json!({ "restarts": [] }), "restarts is no command"),
            (
                json!({ "waitsWhile": [{ "command": ["/bin/x"] }] }),
                "no why",
            ),
            (
                json!({ "waitsWhile": [{ "command": [3], "why": "so" }] }),
                "waitsWhile command is no command",
            ),
            (
                json!({ "waitsWhile": [{ "command": ["/bin/x"], "why": "so", "restarting": 1 }] }),
                "say true or false",
            ),
            (json!({ "waitsWhile": {} }), "waitsWhile is no list"),
            (json!({ "after": { "command": ["/bin/x"] } }), "no seconds"),
            (
                json!({ "after": { "command": ["/bin/x"], "seconds": 0 } }),
                "no seconds",
            ),
        ] {
            let refused = Guard::from_json(&wrong).expect_err("a refusal");
            assert!(refused.contains(names), "{wrong} was refused as: {refused}");
        }
    }
}
