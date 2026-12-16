//! google-senses read WORD SOCKET: what cells sense of the calendar, as
//! the program the calendar's reader runs each round (senses.nix;
//! ../../../mycelium/sense-reader). It is handed the units the realm's
//! cells want on its input, a JSON line each as `{"unit", "fields"}`,
//! asks google's daemon at SOCKET for the meetings it already holds,
//! and says what each unit of the calendar the machine calls WORD holds
//! now on its output, a JSON line each as `{"unit", "fields"}`
//! (src/sense.rs says which units, and that only times, counts, fixed
//! words and ids leave). So Google is asked nothing for a cell, and the
//! sign-in stays the daemon's.
//!
//! Only the account the machine declares for its realm is read, in
//! `MYCELIUM_ACCOUNT`, as the receptors say only that one
//! (src/receptor.rs): the daemon's own word for who is signed in must
//! be it, so a personal account signed in here is never told to the
//! work realm's cells. With another signed in, or none, or before the
//! daemon has heard Google since it started, nothing is said and it
//! ends 75, which the reader takes as none read and says of the source;
//! a round later reads again. Its marks, what moved since the round
//! before, are kept in `$STATE_DIRECTORY`, the folder the reader hands
//! it, written whole or not at all.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit. Its lines are the reader's to parse, so
//! they stay as they are in every form, and `--format` says only how a
//! failure is told. No failure names the account or anything a meeting
//! holds.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use google::sense::{Event, Marks, lines};
use serde_json::{Value, json};
use terminal_kit::flags;
use terminal_kit::{Exit, Failure, Help};

/// How long the daemon has to take the ask, and to answer it: a word
/// over its socket, answered in milliseconds, well inside the minute
/// the reader gives a program.
const PATIENCE: Duration = Duration::from_secs(20);

/// The most of the daemon's answer that is read: far past a month of
/// meetings, and short of what a daemon gone wrong could say.
const MOST: u64 = 64 * 1024 * 1024;

/// The marks' file, in the folder the reader hands the program.
const MARKS: &str = "calendar.json";

fn help() -> Help {
    Help::new(
        "google-senses",
        "what cells sense of the calendar, for its reader",
    )
    .group()
    .subcommand(
        Help::new(
            "read",
            "says what each unit on its input of the calendar holds",
        )
        .argument("<word>", "what the machine calls the calendar")
        .argument("<socket>", "where google's daemon answers")
        .example(
            "google-senses read work daemons/google.sock",
            "a line a unit, the socket in the runtime folder",
        )
        .exit(Exit::Done, "every unit read here was said")
        .exit(Exit::Unavailable, "google's daemon didn't answer")
        .exit(
            Exit::TryAgain,
            "nothing is said yet: Google unheard, or not the account declared",
        )
        .exit(
            Exit::Config,
            "no account is declared, or no folder for marks",
        ),
    )
    .example(
        "google-senses read work daemons/google.sock",
        "a line a unit, the socket in the runtime folder",
    )
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        match context.args.split_first() {
            Some((command, [word, socket])) if command == "read" => {
                said(word, &rooted(Path::new(socket)))
            }
            Some((command, _)) if command == "read" => Err(Failure::new(
                Exit::Usage,
                "google-senses read takes WORD and SOCKET",
            )
            .try_this("google-senses read --help")),
            Some((command, _)) => Err(flags::unknown("command", command, &["read"])),
            // Typed bare it is a group, which the kit answers with its
            // help before this runs.
            None => Ok(()),
        }
    })
}

/// `socket` from the runtime folder where it is named from there, as a
/// unit's words can't say where that is.
fn rooted(socket: &Path) -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(runtime) if socket.is_relative() => Path::new(&runtime).join(socket),
        _ => socket.to_owned(),
    }
}

/// Says each wanted unit of the calendar `word`, read from the daemon
/// at `socket`, and keeps the marks.
fn said(word: &str, socket: &Path) -> Result<(), Failure> {
    let declared = std::env::var("MYCELIUM_ACCOUNT")
        .ok()
        .filter(|account| !account.is_empty())
        .ok_or_else(|| {
            Failure::new(Exit::Config, "no account is declared to read for cells")
                .because("MYCELIUM_ACCOUNT is unset")
        })?;
    let folder = std::env::var_os("STATE_DIRECTORY")
        .map(PathBuf::from)
        .ok_or_else(|| {
            Failure::new(Exit::Config, "there is no folder to keep marks in")
                .because("STATE_DIRECTORY is unset")
        })?;
    let units = units()?;
    let answer = asked(socket).map_err(|error| {
        Failure::new(Exit::Unavailable, "google's daemon didn't answer").because(error.to_string())
    })?;
    let (events, heard) = held(&answer, &declared)?;
    let file = folder.join(MARKS);
    // Marks not there are a first round's, which has said nothing yet,
    // and marks torn are begun anew rather than end every round after:
    // either costs one round that says the calendar moved, and leaves
    // unsaid a meeting cancelled since the marks were last whole.
    let mut marks = std::fs::read(&file)
        .ok()
        .and_then(|kept| serde_json::from_slice::<Marks>(&kept).ok())
        .unwrap_or_default();
    let now = jiff::Timestamp::now().as_millisecond();
    let lines = lines(&events, &units, word, now, heard, &mut marks);
    let mut out = std::io::stdout().lock();
    for line in &lines {
        writeln!(out, "{line}").map_err(|error| {
            Failure::new(Exit::Failed, "the lines couldn't be written").because(error.to_string())
        })?;
    }
    keep(&file, &marks).map_err(|error| {
        Failure::new(Exit::Failed, "the marks couldn't be kept").because(error.to_string())
    })
}

/// The units wanted, a line each on the input.
fn units() -> Result<Vec<String>, Failure> {
    let unread = |why: String| {
        Failure::new(Exit::BadInput, "what was wanted isn't a unit a line").because(why)
    };
    let mut units = Vec::new();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|error| unread(error.to_string()))?;
        if line.trim().is_empty() {
            continue;
        }
        let wanted: Value =
            serde_json::from_str(&line).map_err(|error| unread(error.to_string()))?;
        let unit = wanted
            .get("unit")
            .and_then(Value::as_str)
            .ok_or_else(|| unread("a line names no unit".to_owned()))?;
        units.push(unit.to_owned());
    }
    Ok(units)
}

/// What the daemon at `socket` answers, asked for its meetings, those
/// held lately and how the account stands.
fn asked(socket: &Path) -> std::io::Result<Value> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let ask = json!({"id": "senses", "ask": "list", "kind": ["meeting", "held", "account"]});
    writeln!(stream, "{ask}")?;
    // Whatever else the daemon says first is passed over.
    for line in BufReader::new(stream.take(MOST)).lines() {
        let said: Value = serde_json::from_str(&line?)?;
        if said.get("id").and_then(Value::as_str) == Some("senses") {
            return Ok(said);
        }
    }
    Err(std::io::Error::other("it hung up before it answered"))
}

/// The meetings `answer` holds and when Google was heard, where the
/// account signed in is the one `declared`.
fn held(answer: &Value, declared: &str) -> Result<(Vec<Event>, i64), Failure> {
    let wait = |what: &str| Failure::new(Exit::TryAgain, what.to_owned());
    if answer.get("error").is_some() {
        return Err(Failure::new(
            Exit::Unavailable,
            "google's daemon refused the ask",
        ));
    }
    let records: &[Value] = answer
        .get("records")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);
    let heard = answer
        .get("read")
        .and_then(Value::as_i64)
        .ok_or_else(|| wait("google's daemon hasn't heard Google since it started"))?;
    let account = records
        .iter()
        .find_map(|record| record.get("account"))
        .ok_or_else(|| wait("google's daemon says nothing of the account"))?;
    let standing = account.get("standing").and_then(Value::as_str);
    if !matches!(standing, Some("ready" | "unreachable")) {
        return Err(wait("no account is signed in to Google"));
    }
    let signed_in = account.get("address").and_then(Value::as_str);
    if !signed_in.is_some_and(|address| address.eq_ignore_ascii_case(declared)) {
        return Err(wait(
            "the account signed in isn't the one declared for cells",
        ));
    }
    let events = records
        .iter()
        .filter_map(|record| record.get("meeting").or_else(|| record.get("held")))
        .filter_map(|meeting| serde_json::from_value(meeting.clone()).ok())
        .collect();
    Ok((events, heard))
}

/// Keeps `marks` at `file`, whole or not at all. The file written
/// first is made new, never opened where one lies: a fenced command may
/// write in the folder, and a link it left there would have the marks
/// written through it onto a file the command couldn't write itself.
fn keep(file: &Path, marks: &Marks) -> std::io::Result<()> {
    let partial = file.with_extension("partial");
    match std::fs::remove_file(&partial) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    std::fs::File::options()
        .write(true)
        .create_new(true)
        .open(&partial)?
        .write_all(&serde_json::to_vec(marks)?)?;
    std::fs::rename(&partial, file)
}
