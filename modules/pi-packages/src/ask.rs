//! What the command line asks for, read from its words.
//!
//! On 12 November `pi-packages hold --help` held every swap with "--help"
//! as its reason, since a hold took any words after it as why. The terminal
//! kit now answers `--help` and `-h` wherever they stand, before a word is
//! read here; `help` as the command, or as a hold's first word, asks for it
//! too. Any other word opening with a dash is refused, never held, unless
//! it comes after `--`. A turn back's reason is read as a hold's is.

use std::path::Path;
use std::time::Duration;

use terminal_kit::{Exit, Failure, flags};

use crate::hold;
use crate::run::Pace;

/// What it does, by the first word; a bare line is `status`.
pub const COMMANDS: [&str; 6] = ["status", "update", "sweep", "hold", "release", "back"];

/// The options it reads itself; the kit takes the shared ones first.
const OPTIONS: [&str; 5] = ["--config", "--now", "--for", "--at", "--to"];

/// One package's commit, named whole, that an update takes in place of its
/// branch's head: `--at KEY=COMMIT`, KEY as status names the package.
///
/// On 11 December the harness's main moved four times in an hour, and two
/// releases a reader had cleared for one commit were called off because
/// the head had moved on inside their wait. Named, the commit a reader
/// cleared is the one swapped in, whatever lands meanwhile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Named<'a> {
    pub key: &'a Path,
    pub commit: &'a str,
}

/// One package's version, by the name of its folder among the versions,
/// that `back` turns the package back to: `--to KEY=VERSION`, KEY as
/// status names the package. The name is a commit whole, or a rebuild
/// of one, the seconds it was made at after a `+` (lib.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept<'a> {
    pub key: &'a Path,
    pub version: &'a str,
}

/// One thing the command line asks for, naming the settings file it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked<'a> {
    Help,
    Update {
        file: &'a Path,
        pace: Pace,
        at: Option<Named<'a>>,
    },
    Sweep(&'a Path),
    Status(&'a Path),
    Hold {
        file: &'a Path,
        why: String,
        length: Option<Duration>,
    },
    Release(&'a Path),
    Back {
        file: &'a Path,
        to: Kept<'a>,
        why: String,
    },
}

/// A line asked wrongly, saying how.
pub fn usage(what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this("pi-packages --help")
}

/// The options a line gave, and the words left once they're out.
#[derive(Default)]
struct Given<'a> {
    config: Option<&'a str>,
    now: bool,
    length: Option<Duration>,
    at: Option<Named<'a>>,
    to: Option<Kept<'a>>,
    words: Vec<&'a str>,
}

fn given<'a>(words: &[&'a str]) -> Result<Given<'a>, Failure> {
    let mut given = Given::default();
    let mut words = words.iter().copied();
    while let Some(word) = words.next() {
        let (flag, attached) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value)),
            _ => (word, None),
        };
        let mut value = || {
            attached
                .or_else(|| words.next())
                .ok_or_else(|| usage(format!("{flag} needs a value")))
        };
        match flag {
            "--" => given.words.extend(words.by_ref()),
            "--config" => given.config = Some(value()?),
            "--now" => given.now = true,
            "--for" => {
                let said = value()?;
                let length = hold::lasting(said).ok_or_else(|| {
                    usage(format!("{said} is no length")).because("a hold lasts as 90m or 2h")
                })?;
                given.length = Some(length);
            }
            "--at" => given.at = Some(named(value()?)?),
            "--to" => given.to = Some(kept(value()?)?),
            flag if flag.len() > 1 && flag.starts_with('-') => {
                return Err(flags::unknown("option", flag, &OPTIONS));
            }
            _ => given.words.push(word),
        }
    }
    Ok(given)
}

/// Whether `commit` is one as git names it whole, in lower-case hex.
fn whole(commit: &str) -> bool {
    matches!(commit.len(), 40 | 64)
        && commit
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// What `option` names of a package, KEY=WHAT, and the package's key.
fn of_package<'a>(option: &str, what: &str, said: &'a str) -> Result<(&'a str, &'a str), Failure> {
    said.rsplit_once('=')
        .filter(|(key, _)| !key.is_empty())
        .ok_or_else(|| {
            usage(format!("{said} names no package")).because(format!(
                "{option} takes KEY={what}, KEY as status names the package"
            ))
        })
}

/// A package's version as `--to` names it, KEY=VERSION, by the name of
/// its folder: a commit whole, or a rebuild of one.
fn kept(said: &str) -> Result<Kept<'_>, Failure> {
    let (key, version) = of_package("--to", "VERSION", said)?;
    let (commit, rebuilt) = match version.split_once('+') {
        Some((commit, seconds)) => (commit, Some(seconds)),
        None => (version, None),
    };
    let stamped = rebuilt.is_none_or(|seconds| {
        !seconds.is_empty() && seconds.bytes().all(|byte| byte.is_ascii_digit())
    });
    if !(whole(commit) && stamped) {
        return Err(usage(format!("{version} is no version's name")).because(
            "--to takes the name of a version's folder: a commit whole, in lower-case hex, \
             or a rebuild of one, the seconds it was made at after a +",
        ));
    }
    Ok(Kept {
        key: Path::new(key),
        version,
    })
}

/// A package's commit as `--at` names it, KEY=COMMIT, the commit whole.
fn named(said: &str) -> Result<Named<'_>, Failure> {
    let (key, commit) = of_package("--at", "COMMIT", said)?;
    if !whole(commit) {
        return Err(usage(format!("{commit} is no whole commit"))
            .because("--at takes the commit as git names it whole, in lower-case hex"));
    }
    Ok(Named {
        key: Path::new(key),
        commit,
    })
}

/// What `words`, the arguments after the program's name and the kit's own
/// flags, ask for.
///
/// # Errors
///
/// Words that ask for nothing known, a length that is none, an option
/// another command owns, a hold or a turn back with no reason, or a
/// turn back that names no version, saying which, each a usage failure.
pub fn asked<'a>(words: &[&'a str]) -> Result<Asked<'a>, Failure> {
    let given = given(words)?;
    match given.words[..] {
        ["help", ..] | ["hold", "help", ..] => return Ok(Asked::Help),
        _ => {}
    }
    let command = given.words.first().copied().unwrap_or("status");
    if given.now && command != "update" {
        return Err(usage("--now is for update alone"));
    }
    if given.length.is_some() && command != "hold" {
        return Err(usage("--for is for hold alone"));
    }
    if given.at.is_some() && command != "update" {
        return Err(usage("--at is for update alone"));
    }
    if given.to.is_some() && command != "back" {
        return Err(usage("--to is for back alone"));
    }
    if !COMMANDS.contains(&command) {
        return Err(flags::unknown("command", command, &COMMANDS));
    }
    let file = Path::new(given.config.ok_or_else(|| {
        usage("no settings were named")
            .because("the account's pi-packages names them with --config FILE")
    })?);
    let rest = given.words.get(1..).unwrap_or_default();
    match (command, rest) {
        ("hold", []) => {
            Err(usage("a hold needs a reason").try_this("pi-packages hold a demo at 2"))
        }
        ("hold", why) => Ok(Asked::Hold {
            file,
            why: why.join(" "),
            length: given.length,
        }),
        ("back", why) => match (given.to, why) {
            (None, _) => Err(usage("back needs the version to turn back to")
                .because("--to takes KEY=VERSION, KEY as status names the package")),
            (Some(_), []) => Err(usage("a turn back needs a reason")),
            (Some(to), why) => Ok(Asked::Back {
                file,
                to,
                why: why.join(" "),
            }),
        },
        (_, [_, ..]) => Err(usage(format!("{command} takes no words"))),
        ("update", []) => Ok(Asked::Update {
            file,
            pace: if given.now { Pace::Now } else { Pace::Spaced },
            at: given.at,
        }),
        ("sweep", []) => Ok(Asked::Sweep(file)),
        ("release", []) => Ok(Asked::Release(file)),
        _ => Ok(Asked::Status(file)),
    }
}
