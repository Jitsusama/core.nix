//! sense-reader: one round of reading an outside source for the cells
//! that sense it (the library says how).
//!
//! Usage: `sense-reader SOURCE --hosts FILE --mycelium PROGRAM --realm
//! REALM [--every SECONDS]`
//!
//! Its unit starts it on a timer (../readers.nix), with the folder it
//! keeps its marks in as `STATE_DIRECTORY` and the credentials systemd
//! loaded for it under `CREDENTIALS_DIRECTORY`. It answers nothing on its
//! output: what it reads goes to mycelium, and what it met on the way to
//! the journal.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit.

use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use sense_reader::hosts::Told;
use sense_reader::round::{Patience, Round};
use sense_reader::stand::Kept;
use sense_reader::unit::is_source;
use terminal_kit::{Exit, Failure, Help, flags};

/// The named flags it reads, every one taking a value.
const FLAGS: [&str; 4] = ["--hosts", "--mycelium", "--realm", "--every"];

fn help() -> Help {
    Help::new(
        "sense-reader",
        "reads an outside source for the cells that sense it",
    )
    .argument(
        "SOURCE",
        "the source to read, as its units open, such as changes",
    )
    .option("--hosts FILE", "what reads each host, as JSON")
    .option(
        "--mycelium PROGRAM",
        "the mycelium to ask and to tell, by its path",
    )
    .option(
        "--realm REALM",
        "a realm whose node is asked, given once for each",
    )
    .option(
        "--every SECONDS",
        "how often its rounds are made, which it then says itself the source's receptor by",
    )
    .example(
        "sense-reader changes --hosts hosts.json --mycelium /bin/mycelium --realm home",
        "one round for the home realm's cells",
    )
    .exit(
        Exit::Failed,
        "a host was read nothing of, or a node didn't answer or take what was found",
    )
    .exit(
        Exit::Unavailable,
        "no realm's node said what its cells sense",
    )
    .exit(
        Exit::Config,
        "no state folder, or the hosts file can't be read",
    )
}

/// What the line asks: the source, the hosts' file, mycelium, the
/// realms, and how often its rounds are made, where it was told.
struct Asked {
    source: String,
    hosts: PathBuf,
    mycelium: PathBuf,
    realms: Vec<String>,
    every: Option<u64>,
}

/// A usage failure saying `what` was wrong with the line.
fn wrongly(what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this("sense-reader --help")
}

fn asked(args: &[String]) -> Result<Asked, Failure> {
    let (mut source, mut hosts, mut mycelium, mut realms) = (None, None, None, Vec::new());
    let mut every = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') {
            if source.replace(arg.clone()).is_some() {
                return Err(wrongly("sense-reader reads one source a round"));
            }
            continue;
        }
        if !FLAGS.contains(&arg.as_str()) {
            return Err(flags::unknown("flag", arg, &FLAGS));
        }
        let value = args
            .next()
            .ok_or_else(|| wrongly(format!("{arg} needs a value")))?;
        match arg.as_str() {
            "--hosts" => hosts = Some(PathBuf::from(value)),
            "--mycelium" => mycelium = Some(PathBuf::from(value)),
            "--every" => {
                let seconds = value.parse().ok().filter(|&seconds: &u64| seconds > 0);
                every = Some(seconds.ok_or_else(|| wrongly("--every is a count of seconds"))?);
            }
            _ => realms.push(value.clone()),
        }
    }
    let source = source.ok_or_else(|| wrongly("sense-reader needs the source to read"))?;
    if !is_source(&source) {
        return Err(wrongly("a source is 1 to 16 lowercase letters"));
    }
    let mycelium = mycelium.ok_or_else(|| wrongly("sense-reader needs --mycelium"))?;
    if !mycelium.is_absolute() {
        return Err(wrongly("--mycelium names the program by its absolute path"));
    }
    if realms.is_empty() {
        return Err(wrongly("sense-reader needs a --realm to ask"));
    }
    Ok(Asked {
        source,
        hosts: hosts.ok_or_else(|| wrongly("sense-reader needs --hosts"))?,
        mycelium,
        realms,
        every,
    })
}

/// The folder a variable of the unit's names, the first where systemd
/// gives several, or none where it's unset.
fn folder(variable: &str) -> Option<PathBuf> {
    let named = env::var_os(variable)?;
    env::split_paths(&named).find(|folder| !folder.as_os_str().is_empty())
}

fn round(asked: &Asked) -> Result<(), Failure> {
    let state = folder("STATE_DIRECTORY").ok_or_else(|| {
        Failure::new(
            Exit::Config,
            "there's nowhere to keep when each host was read",
        )
        .because("STATE_DIRECTORY isn't set, which its unit sets")
    })?;
    let told = Told::read(&asked.hosts).map_err(|why| {
        Failure::new(Exit::Config, "it wasn't told what reads each host")
            .because(format!("{}: {why}", asked.hosts.display()))
    })?;
    let credentials = folder("CREDENTIALS_DIRECTORY");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let outcome = Round {
        source: &asked.source,
        mycelium: &asked.mycelium,
        realms: &asked.realms,
        told: &told,
        state: &state,
        credentials: credentials.as_deref().map(Path::new),
        now,
        patience: Patience::default(),
        // A round's own process ends with it, so the one that keeps the
        // rounds coming is its parent, the manager whose timer starts it.
        kept: asked.every.map(|every| Kept {
            every,
            keeper: std::os::unix::process::parent_id(),
        }),
    }
    .make(&mut io::stderr().lock());
    if outcome.answered.is_empty() {
        return Err(
            Failure::new(Exit::Unavailable, "no node said what its cells sense")
                .because(format!("asked of {}", asked.realms.join(", ")))
                .try_this("systemctl --user status mycelium"),
        );
    }
    match outcome.short() {
        Some(short) => Err(Failure::new(Exit::Failed, "the round fell short").because(short)),
        None => Ok(()),
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        round(&asked(&context.args)?)
    })
}
