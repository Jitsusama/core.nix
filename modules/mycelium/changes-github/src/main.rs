//! changes-github: what GitHub's changes under review hold now, for the
//! cells that sense them (the library says how).
//!
//! Usage: `changes-github read`
//!
//! sense-reader runs it for the host `github.com`, the wanted units a
//! JSON line each on its input, with a folder to keep its marks in as
//! `STATE_DIRECTORY`. It asks GitHub with a token from the machine's
//! GitHub broker, at its socket in the runtime folder, and ends itself
//! inside the minute the reader gives it (the library's asking.rs).
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit.

use std::env;
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use changes_github::asking::{Asker, LEAST, TIME};
use changes_github::open::Open;
use changes_github::read::{Ended, read};
use sense_reader::line::Line;
use sense_reader::unit::Unit;
use terminal_kit::{Exit, Failure, Help, flags};

/// The most input read: far past what a machine's cells could want.
const MOST_INPUT: u64 = 8 * 1024 * 1024;

fn help() -> Help {
    Help::new(
        "changes-github",
        "says what GitHub's changes under review hold now, for sense-reader",
    )
    .group()
    .subcommand(
        Help::new("read", "reads the units on its input, a JSON line each")
            .example(
                "changes-github read < wanted.jsonl",
                "a line for each change of the units wanted.jsonl names",
            )
            .exit(
                Exit::Failed,
                "some units weren't read, each refused on a line, or the reading was cut short",
            )
            .exit(Exit::Unavailable, "GitHub or the broker answered nothing")
            .exit(Exit::Config, "there's no state folder or runtime folder"),
    )
    .example(
        "changes-github read < wanted.jsonl",
        "a line for each change of the units wanted.jsonl names",
    )
}

/// The folder a variable names, the first where there are several, or a
/// failure saying it isn't set.
fn folder(variable: &str, lacking: &str) -> Result<PathBuf, Failure> {
    env::var_os(variable)
        .and_then(|named| env::split_paths(&named).find(|folder| !folder.as_os_str().is_empty()))
        .ok_or_else(|| Failure::new(Exit::Config, lacking).because(format!("{variable} isn't set")))
}

/// The units the input names, and how many of its lines named none.
fn wanted() -> Result<(Vec<Unit>, usize), Failure> {
    let mut input = String::new();
    io::stdin()
        .lock()
        .take(MOST_INPUT)
        .read_to_string(&mut input)
        .map_err(|why| {
            Failure::new(Exit::BadInput, "the wanted units couldn't be read")
                .because(why.to_string())
        })?;
    let lines = input.lines().filter(|line| !line.trim().is_empty());
    let (mut units, mut unread) = (Vec::new(), 0);
    for line in lines {
        match Line::parse(line) {
            Some(Line::Holds { unit, .. }) => units.push(unit),
            _ => unread += 1,
        }
    }
    Ok((units, unread))
}

fn reading() -> Result<(), Failure> {
    let (units, unread) = wanted()?;
    let state = folder(
        "STATE_DIRECTORY",
        "there's nowhere to keep which changes were open",
    )?;
    let socket =
        folder("XDG_RUNTIME_DIR", "there's no GitHub broker to ask")?.join("github-broker.sock");
    let kept = Open::file(&state);
    let mut open = Open::read(&kept);
    let mut asker = Asker::new(socket, TIME, LEAST);
    let reading = read(units, &mut open, &mut |query| asker.ask(query));
    let mut out = io::stdout().lock();
    for line in &reading.lines {
        writeln!(out, "{line}").map_err(|why| {
            Failure::new(Exit::Failed, "its lines couldn't be written").because(why.to_string())
        })?;
    }
    // Marks that can't be kept cost a change's last line, said here, and
    // never the reading.
    if let Err(why) = open.keep(&kept) {
        eprintln!("changes-github: {} couldn't be kept: {why}", kept.display());
    }
    let refused = reading.refused;
    let short = format!("{refused} refused, {unread} lines naming no unit");
    match (reading.ended(unread), reading.unasked) {
        (Ended::Whole, _) => Ok(()),
        (Ended::Short, None) => {
            Err(Failure::new(Exit::Failed, "some units weren't read").because(short))
        }
        // Why the reading was cut short is said wherever it was, since
        // each line says only that GitHub couldn't be asked.
        (Ended::Short, Some(why)) => Err(Failure::new(Exit::Failed, "some units weren't read")
            .because(format!("{short}, since {why}"))),
        (Ended::Unasked, why) => {
            let failure = Failure::new(Exit::Unavailable, "GitHub couldn't be asked")
                .because(why.unwrap_or_default());
            // A broker that gave its token isn't what failed.
            Err(if asker.reached() {
                failure
            } else {
                failure.try_this("systemctl --user status github-broker.socket")
            })
        }
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| match context
        .args
        .split_first()
    {
        Some((command, [])) if command == "read" => reading(),
        Some((command, [more, ..])) if command == "read" => {
            Err(flags::unknown("argument", more, &[]))
        }
        Some((command, _)) => Err(flags::unknown("command", command, &["read"])),
        // Typed bare it is a group, which the kit answers with its help
        // before this runs.
        None => Ok(()),
    })
}
