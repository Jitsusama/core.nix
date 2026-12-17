//! changes-github: what GitHub's changes under review hold now, for the
//! cells that sense them (the library says how).
//!
//! Usage: `changes-github read`
//!
//! sense-reader runs it for the host `github.com`, the wanted units a
//! JSON line each on its input, with a folder to keep its marks in as
//! `STATE_DIRECTORY`. It asks GitHub with a token from the machine's
//! GitHub broker, at its socket in the runtime folder, and ends itself
//! inside the minute the reader gives it (the library's asking.rs). The
//! changes of an owner `CHANGES_GITHUB_THROUGH_GH` names, a comma or a
//! space between each, are asked after with gh's own sign-in instead,
//! as repos asks after the repositories GitHub's App can't see: gh is
//! the one `CHANGES_GITHUB_GH` names, or the `gh` on its path, asked
//! afresh each reading, its token held in memory alone. Where both ask,
//! the broker has half the reading's time, so a slow broker never costs
//! gh's units theirs.
//!
//! The changes of an owner `CHANGES_GITHUB_THROUGH_GATEWAY` names, and
//! gh's list doesn't, are read through the tool gateway
//! `CHANGES_GITHUB_GATEWAY` gives the address of, by https or on this
//! machine, with the token the file `CHANGES_GITHUB_GATEWAY_TOKEN`
//! names holds, read at each ask (the library's gateway.rs): for a
//! machine GitHub's owner lets in by no sign-in, as a cloud machine.
//! Only a change's own unit is read that way. It is asked beside the
//! others, in the reading's whole time, since it waits on neither the
//! broker nor gh.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit.

use std::collections::BTreeSet;
use std::env;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use changes_github::asking::{Asker, LEAST, NO_GH_TOKEN_IN_TIME, TIME};
use changes_github::ending::ending;
use changes_github::gateway::Gateway;
use changes_github::gateway::reading::{self as through_gateway, Time};
use changes_github::open::Open;
use changes_github::read::{Reading, read};
use repos::broker::NoToken;
use repos::{gh, github};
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
            .exit(
                Exit::Unavailable,
                "GitHub, the broker, gh or the tool gateway answered nothing",
            )
            .exit(
                Exit::Config,
                "there's no state folder, runtime folder or gateway named to read through",
            ),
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

/// The owners `variable` names, as GitHub matches owners, case aside:
/// those of `CHANGES_GITHUB_THROUGH_GH` are asked after with gh's own
/// sign-in, and those of `CHANGES_GITHUB_THROUGH_GATEWAY` through a
/// tool gateway.
fn owners(variable: &str) -> BTreeSet<String> {
    env::var(variable)
        .unwrap_or_default()
        .split(|each: char| each == ',' || each.is_whitespace())
        .filter(|owner| !owner.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// The gateway the machine names, and the file of its token, or a
/// failure saying which of the two isn't named, or that the address is
/// one a token would cross a network to in the clear.
fn gateway() -> Result<Gateway, Failure> {
    let named = |variable: &str| {
        env::var_os(variable)
            .filter(|named| !named.is_empty())
            .ok_or_else(|| {
                Failure::new(
                    Exit::Config,
                    "there's no tool gateway to read its owners' changes through",
                )
                .because(format!("{variable} isn't set"))
            })
    };
    let origin = named("CHANGES_GITHUB_GATEWAY")?;
    let token = named("CHANGES_GITHUB_GATEWAY_TOKEN")?;
    Gateway::new(origin.to_string_lossy(), PathBuf::from(token)).ok_or_else(|| {
        Failure::new(
            Exit::Config,
            "the tool gateway's address would carry its token in the clear",
        )
        .because("CHANGES_GITHUB_GATEWAY names neither an https address nor this machine")
    })
}

/// Whether `unit` is of a repository one of `owners` holds.
fn owned(unit: &Unit, owners: &BTreeSet<String>) -> bool {
    unit.as_str()
        .split('/')
        .nth(2)
        .is_some_and(|owner| owners.contains(&owner.to_ascii_lowercase()))
}

/// What `asker` reads of `units`, with the marks kept in `kept`, which
/// are left as this reading keeps them.
fn reading_of(units: Vec<Unit>, kept: &Path, asker: &mut Asker) -> Reading {
    let mut open = Open::read(kept);
    let reading = read(units, &mut open, &mut |query| asker.ask(query));
    // Marks that can't be kept cost a change's last line, said here, and
    // never the reading.
    if let Err(why) = open.keep(kept) {
        eprintln!("changes-github: {} couldn't be kept: {why}", kept.display());
    }
    reading
}

fn reading() -> Result<(), Failure> {
    let began = Instant::now();
    let (units, unread) = wanted()?;
    let state = folder(
        "STATE_DIRECTORY",
        "there's nowhere to keep which changes were open",
    )?;
    let socket =
        folder("XDG_RUNTIME_DIR", "there's no GitHub broker to ask")?.join("github-broker.sock");
    let (through_gh, by_gateway) = (
        owners("CHANGES_GITHUB_THROUGH_GH"),
        owners("CHANGES_GITHUB_THROUGH_GATEWAY"),
    );
    // An owner both lists name is gh's, which reads all of a change.
    let (by_gh, others): (Vec<Unit>, Vec<Unit>) =
        units.into_iter().partition(|unit| owned(unit, &through_gh));
    let (by_gateway, by_app): (Vec<Unit>, Vec<Unit>) = others
        .into_iter()
        .partition(|unit| owned(unit, &by_gateway));
    let gateway = if by_gateway.is_empty() {
        None
    } else {
        Some(gateway()?)
    };
    let asked_app = !by_app.is_empty() || (by_gh.is_empty() && by_gateway.is_empty());
    // Where gh asks too, the broker's asking leaves it half the time.
    let app_time = if by_gh.is_empty() { TIME } else { TIME / 2 };
    let mut app = Asker::new(socket, app_time, LEAST);
    let mut reading = Reading::default();
    // Which change the gateway is asked after first turns with the
    // minute, the least there is between two readings, so where there
    // are more changes than a reading's time reads, each has its turn.
    let turn = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() / 60);
    let turn = usize::try_from(turn).unwrap_or_default();
    // The gateway is asked on a thread of its own while the broker and
    // gh are, and its lines follow theirs.
    let through = gateway.map(|gateway| {
        thread::spawn(move || {
            let ask = |pull: &_, read: &_, within| gateway.ask(pull, read, within);
            through_gateway::read(by_gateway, &ask, Time::new(TIME, LEAST), turn)
        })
    });
    if asked_app {
        reading = reading_of(by_app, &Open::file(&state), &mut app);
    }
    if !by_gh.is_empty() {
        let gh = env::var_os("CHANGES_GITHUB_GH").unwrap_or_else(|| "gh".into());
        // The broker's asking may have spent up to half the reading's time.
        let mut signed_in = Asker::through(
            move || gh::token(gh::command(&gh)).map_err(NoToken::elsewhere),
            |token, query| github::post(github::GRAPHQL, token, query),
            TIME.saturating_sub(began.elapsed()),
            LEAST,
        )
        .untokened(NO_GH_TOKEN_IN_TIME);
        let kept = state.join("open-through-gh.json");
        reading = reading.and(reading_of(by_gh, &kept, &mut signed_in));
    }
    if let Some(through) = through {
        let read = through.join().map_err(|_| {
            Failure::new(Exit::Failed, "the reading through the tool gateway stopped")
        })?;
        reading = reading.and(read);
    }
    let mut out = io::stdout().lock();
    for line in &reading.lines {
        writeln!(out, "{line}").map_err(|why| {
            Failure::new(Exit::Failed, "its lines couldn't be written").because(why.to_string())
        })?;
    }
    // Nobody is sent to a broker that wasn't asked.
    ending(&reading, unread, app.reached() || !asked_app)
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
