//! sense-reader: one round of reading an outside source for the cells
//! that sense it (the library says how).
//!
//! Usage: `sense-reader SOURCE --hosts FILE --mycelium PROGRAM --realm
//! REALM [--every SECONDS | --apart SECONDS]`, or `sense-reader SOURCE --off --mycelium
//! PROGRAM --realm REALM --every SECONDS` to say that no round follows.
//!
//! Its unit starts it on a timer (../readers/default.nix), with the folder it
//! keeps its marks in as `STATE_DIRECTORY` and the credentials systemd
//! loaded for it under `CREDENTIALS_DIRECTORY`. It answers nothing on its
//! output: what it reads goes to mycelium, and what it met on the way to
//! the journal.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit.

use std::collections::BTreeMap;
use std::env;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use sense_reader::hosts::Told;
use sense_reader::round::{Patience, Round};
use sense_reader::stand::Kept;
use sense_reader::unit::is_source;
use terminal_kit::{Exit, Failure, Help, flags};

/// The named flags it reads, every one taking a value.
const FLAGS: [&str; 5] = ["--hosts", "--mycelium", "--realm", "--every", "--apart"];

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
        "how often its rounds are made, which it then says itself the source's receptor by \
         and judges by whether a node that gave no answer may be starting",
    )
    .option(
        "--apart SECONDS",
        "how far apart its rounds come, for a reader that says nothing of itself: what \
         a node or a host's daemon that may be starting is judged by",
    )
    .option(
        "--off",
        "make no round: say to each realm that the reader is off, as it is taken away",
    )
    .example(
        "sense-reader changes --hosts hosts.json --mycelium /bin/mycelium --realm home",
        "one round for the home realm's cells",
    )
    .exit(
        Exit::Failed,
        "a host was read nothing of and its daemon isn't one that may be starting, a node \
         didn't take what was found, or one didn't answer and isn't one that may be starting",
    )
    .exit(
        Exit::Unavailable,
        "no realm's node said what its cells sense, and not every one may be starting",
    )
    .exit(
        Exit::Config,
        "no state folder, or the hosts file can't be read",
    )
}

/// What the line asks: the source, the hosts' file, mycelium, the
/// realms, how often its rounds are made, where it was told, and
/// whether it is leaving.
struct Asked {
    source: String,
    /// None only of a reader that is leaving, which reads no host.
    hosts: Option<PathBuf>,
    mycelium: PathBuf,
    realms: Vec<String>,
    every: Option<u64>,
    /// How far apart its rounds come, told a reader that says nothing
    /// of itself.
    apart: Option<u64>,
    off: bool,
}

/// A usage failure saying `what` was wrong with the line.
fn wrongly(what: impl Into<String>) -> Failure {
    Failure::new(Exit::Usage, what).try_this("sense-reader --help")
}

fn asked(args: &[String]) -> Result<Asked, Failure> {
    let (mut source, mut hosts, mut mycelium, mut realms) = (None, None, None, Vec::new());
    let (mut every, mut apart, mut off) = (None, None, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') {
            if source.replace(arg.clone()).is_some() {
                return Err(wrongly("sense-reader reads one source a round"));
            }
            continue;
        }
        if arg == "--off" {
            off = true;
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
            "--apart" => {
                let seconds = value.parse().ok().filter(|&seconds: &u64| seconds > 0);
                apart = Some(seconds.ok_or_else(|| wrongly("--apart is a count of seconds"))?);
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
    if off && every.is_none() {
        return Err(wrongly("--off needs --every, which a receptor is said by"));
    }
    if every.is_some() && apart.is_some() {
        return Err(wrongly(
            "--apart is for a reader that says nothing of itself, and --every says it",
        ));
    }
    Ok(Asked {
        source,
        hosts,
        mycelium,
        realms,
        every,
        apart,
        off,
    })
}

/// Says the reader off to every realm, by this process, which is gone
/// the moment it has spoken, so a node reads it off whatever it took.
/// A node that wasn't told is noted and fails nothing: the reader is
/// leaving either way, and its unit's stop is no place to fail.
fn leave(asked: &Asked, every: u64) {
    let told = Told {
        hosts: BTreeMap::new(),
    };
    Round {
        source: &asked.source,
        mycelium: &asked.mycelium,
        realms: &asked.realms,
        told: &told,
        state: Path::new("/"),
        credentials: None,
        now: 0,
        patience: Patience::default(),
        kept: None,
        apart: None,
        clock: Instant::now,
    }
    .leave(
        Kept {
            every,
            keeper: std::process::id(),
        },
        &mut io::stderr().lock(),
    );
}

/// The folder a variable of the unit's names, the first where systemd
/// gives several, or none where it's unset.
fn folder(variable: &str) -> Option<PathBuf> {
    let named = env::var_os(variable)?;
    env::split_paths(&named).find(|folder| !folder.as_os_str().is_empty())
}

fn round(asked: &Asked) -> Result<(), Failure> {
    let hosts = asked
        .hosts
        .as_ref()
        .ok_or_else(|| wrongly("sense-reader needs --hosts"))?;
    let state = folder("STATE_DIRECTORY").ok_or_else(|| {
        Failure::new(
            Exit::Config,
            "there's nowhere to keep when each host was read",
        )
        .because("STATE_DIRECTORY isn't set, which its unit sets")
    })?;
    let told = Told::read(hosts).map_err(|why| {
        Failure::new(Exit::Config, "it wasn't told what reads each host")
            .because(format!("{}: {why}", hosts.display()))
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
        apart: asked.apart,
        clock: Instant::now,
    }
    .make(&mut io::stderr().lock());
    // A node newly silent may be one starting, which is no failure of
    // the reader's: where that is all the round met, it ends well,
    // having said so. One node past a start's time among them is
    // nobody to ask, as before.
    if outcome.answered.is_empty() && outcome.short().is_some() {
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
        let asked = asked(&context.args)?;
        match asked.every {
            Some(every) if asked.off => {
                leave(&asked, every);
                Ok(())
            }
            _ => round(&asked),
        }
    })
}
