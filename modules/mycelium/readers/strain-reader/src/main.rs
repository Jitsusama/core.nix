//! strain-reader: one round of reading the mycelium's own state for
//! strain (the library says how).
//!
//! Usage: `strain-reader --messages FOLDER --mycelium PROGRAM --realm
//! REALM [--machine NAME] [--door PROGRAM] [--floor COUNT] [--times
//! COUNT]`, a round of one realm.
//!
//!
//! Its unit starts it on a timer (../readers/strain.nix), with the folder
//! it keeps what it found in as `STATE_DIRECTORY`. It answers nothing on
//! its output: what it finds goes to its record and through the door,
//! and what it met on the way to the journal.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit.

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use strain_reader::overloaded::Bars;
use strain_reader::round::{Patience, Round, Short};
use terminal_kit::{Exit, Failure, Help, flags};

/// The named flags it reads, every one taking a value.
const FLAGS: [&str; 7] = [
    "--messages",
    "--mycelium",
    "--realm",
    "--machine",
    "--door",
    "--floor",
    "--times",
];

fn help() -> Help {
    Help::new(
        "strain-reader",
        "reads the mycelium's own state for strain, and puts each to the network as a need",
    )
    .option(
        "--messages FOLDER",
        "the folder the realm's mesh keeps its messages in",
    )
    .option(
        "--mycelium PROGRAM",
        "the mycelium to ask which cells run here, by its path",
    )
    .option("--realm REALM", "the realm whose node is asked")
    .option(
        "--machine NAME",
        "this machine's name as its sessions say it (default the system's own)",
    )
    .option(
        "--door PROGRAM",
        "the program a need is put through, by its path; without it a strain is recorded \
         and no need is put",
    )
    .option(
        "--floor COUNT",
        "the fewest messages an overloaded cell was sent in the hour (default 60)",
    )
    .option(
        "--times COUNT",
        "how many times the median cell's messages it was sent, at least (default 4)",
    )
    .example(
        "strain-reader --messages ~/mesh/messages --mycelium /bin/mycelium --realm home",
        "one round for the home realm's cells on this machine",
    )
    .exit(
        Exit::Failed,
        "the messages couldn't be listed, or what was found couldn't be kept",
    )
    .exit(
        Exit::Unavailable,
        "the realm's node didn't list its sessions, so nothing was judged",
    )
    .exit(Exit::Config, "no state folder, or no name for this machine")
}

/// What the line asks.
struct Asked {
    messages: PathBuf,
    mycelium: PathBuf,
    realm: String,
    machine: Option<String>,
    door: Option<PathBuf>,
    bars: Bars,
}

/// A usage failure saying `what` was wrong with the line.
fn wrongly(what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this("strain-reader --help")
}

/// Whether `name` could be a machine's: letters, digits, `.` and `-`,
/// 64 at most, which is all a need's asker is said with.
fn is_machine(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || matches!(each, b'.' | b'-'))
}

fn asked(args: &[String]) -> Result<Asked, Failure> {
    let (mut messages, mut mycelium, mut realm) = (None, None, None);
    let (mut machine, mut door, mut bars) = (None, None, Bars::default());
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if !FLAGS.contains(&arg.as_str()) {
            return Err(flags::unknown("flag", arg, &FLAGS));
        }
        let value = args
            .next()
            .ok_or_else(|| wrongly(format!("{arg} needs a value")))?;
        let count = || {
            let count = value.parse().ok().filter(|&count: &u32| count > 0);
            count.ok_or_else(|| wrongly(format!("{arg} is a count of at least 1")))
        };
        match arg.as_str() {
            "--messages" => messages = Some(PathBuf::from(value)),
            "--mycelium" => mycelium = Some(PathBuf::from(value)),
            "--machine" => machine = Some(value.clone()),
            "--door" => door = Some(PathBuf::from(value)),
            "--floor" => bars.floor = count()?,
            "--times" => bars.times = count()?,
            _ => realm = Some(value.clone()),
        }
    }
    let messages = messages.ok_or_else(|| wrongly("strain-reader needs --messages"))?;
    let mycelium = mycelium.ok_or_else(|| wrongly("strain-reader needs --mycelium"))?;
    let named = [Some(&mycelium), door.as_ref()];
    if named
        .into_iter()
        .flatten()
        .any(|program| !program.is_absolute())
    {
        return Err(wrongly("a program is named by its absolute path"));
    }
    let realm = realm.ok_or_else(|| wrongly("strain-reader needs a --realm to ask"))?;
    if machine.as_deref().is_some_and(|name| !is_machine(name)) {
        return Err(wrongly(
            "--machine is a machine's name: letters, digits, '.' and '-'",
        ));
    }
    Ok(Asked {
        messages,
        mycelium,
        realm,
        machine,
        door,
        bars,
    })
}

/// The name the system gives this machine, where it is a machine's.
fn own_name() -> Option<String> {
    // A system that says no name, as one with no /proc does, leaves the
    // round with none, which its caller says as a fault of its setting.
    let name = fs::read_to_string("/proc/sys/kernel/hostname").ok()?;
    Some(name.trim().to_owned()).filter(|name| is_machine(name))
}

/// The folder the unit gives the reader to keep what it finds in, the
/// first where systemd gives several.
fn state() -> Option<PathBuf> {
    let named = env::var_os("STATE_DIRECTORY")?;
    env::split_paths(&named).find(|folder| !folder.as_os_str().is_empty())
}

fn round(asked: &Asked) -> Result<(), Failure> {
    let state = state().ok_or_else(|| {
        Failure::new(Exit::Config, "there's nowhere to keep what is found")
            .because("STATE_DIRECTORY isn't set, which its unit sets")
    })?;
    let machine = asked.machine.clone().or_else(own_name).ok_or_else(|| {
        Failure::new(
            Exit::Config,
            "this machine has no name to judge its cells by",
        )
        .try_this("strain-reader --machine NAME ...")
    })?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        });
    let made = Round {
        messages: &asked.messages,
        mycelium: &asked.mycelium,
        realm: &asked.realm,
        machine: &machine,
        state: &state,
        door: asked.door.as_deref(),
        bars: asked.bars,
        now_ms,
        patience: Patience::default(),
    }
    .make(&mut io::stderr().lock());
    match made {
        Ok(_) => Ok(()),
        Err(Short::NoNode(why)) => Err(Failure::new(
            Exit::Unavailable,
            "the realm's node didn't list its sessions, so nothing was judged",
        )
        .because(why)
        .try_this("systemctl --user status mycelium")),
        Err(Short::NoMessages(why)) => {
            Err(Failure::new(Exit::Failed, "the messages couldn't be listed").because(why))
        }
        Err(Short::Unkept(why)) => {
            Err(Failure::new(Exit::Failed, "what was found couldn't be kept").because(why))
        }
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        round(&asked(&context.args)?)
    })
}
