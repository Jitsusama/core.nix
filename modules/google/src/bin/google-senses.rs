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
//! google-senses read-mail WORD SOCKET is the same for the mail, as the
//! mail's reader runs it: the daemon is asked for the mail it holds
//! (src/sense/mail.rs says which units). It keeps nothing between
//! rounds, so it needs no folder for marks. In a round a cell wants
//! one sort of the mail, it asks the daemon to hold the rest of the
//! unread inbox too, the mail not marked important (src/rest.rs), and
//! reads that once the daemon says it holds it; the daemon lets it go
//! once rounds stop asking, so Gmail is asked for it only while a
//! cell wants it.
//!
//! Only the account the machine declares for its realm is read, in
//! `MYCELIUM_ACCOUNT`, as the receptors say only that one
//! (src/receptor.rs): the daemon's own word for who is signed in must
//! be it, so a personal account signed in here is never told to the
//! work realm's cells. With another signed in, or none, or before the
//! daemon has heard Google since it started, nothing is said and it
//! ends 75, which the reader takes as none read and says of the source;
//! a round later reads again. The one round that still speaks then is
//! one asked only whether a meeting is near, once what the round
//! before read is fifteen minutes old or there was none: it says that
//! is unknown and ends 0, since the cell it is said to is on another
//! machine and would else go on reading the last `no` (src/sense.rs).
//! Sooner it ends as any other round does, so the last word stands
//! through a daemon's start. The calendar's marks, what moved since
//! the round before and when Google was heard, are kept in
//! `$STATE_DIRECTORY`, the folder the
//! reader hands it, written whole or not at all. A socket named from
//! the runtime folder with no runtime folder said ends 69: it is never
//! looked for under whatever folder the program was started in, where
//! anything could have made one.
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

use google::sense::mail::Letter;
use google::sense::{Event, Marks, lines, mail, untold};
use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help, flags};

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
        "what cells sense of the calendar and the mail, for their readers",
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
        .exit(
            Exit::Done,
            "every unit read here was said, or only whether one is near, unknown",
        )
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
    .subcommand(
        Help::new(
            "read-mail",
            "says what each unit on its input of the mail holds",
        )
        .argument("<word>", "what the machine calls the mail")
        .argument("<socket>", "where google's daemon answers")
        .example(
            "google-senses read-mail work daemons/google.sock",
            "a line a unit, the socket in the runtime folder",
        )
        .exit(Exit::Done, "every unit read here was said")
        .exit(Exit::Unavailable, "google's daemon didn't answer")
        .exit(
            Exit::TryAgain,
            "nothing is said yet: Google unheard, or not the account declared",
        )
        .exit(Exit::Config, "no account is declared"),
    )
    .example(
        "google-senses read work daemons/google.sock",
        "a line a unit, the socket in the runtime folder",
    )
}

/// The commands it answers to, to put a wrong one right by.
const COMMANDS: [&str; 2] = ["read", "read-mail"];

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        match context.args.split_first() {
            Some((command, [word, socket])) if command == "read" => said(word, Path::new(socket)),
            Some((command, [word, socket])) if command == "read-mail" => {
                said_mail(word, Path::new(socket))
            }
            Some((command, _)) if COMMANDS.contains(&command.as_str()) => Err(Failure::new(
                Exit::Usage,
                format!("google-senses {command} takes WORD and SOCKET"),
            )
            .try_this(format!("google-senses {command} --help"))),
            Some((command, _)) => Err(flags::unknown("command", command, &COMMANDS)),
            // Typed bare it is a group, which the kit answers with its
            // help before this runs.
            None => Ok(()),
        }
    })
}

/// `socket` from the runtime folder where it is named from there, as a
/// unit's words can't say where that is. One named from there with no
/// runtime folder said is no socket to ask: the folder the program
/// runs in is never searched for it.
fn rooted(socket: &Path) -> Result<PathBuf, Failure> {
    if socket.is_absolute() {
        return Ok(socket.to_owned());
    }
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|runtime| Path::new(runtime).is_absolute())
        .map(|runtime| Path::new(&runtime).join(socket))
        .ok_or_else(|| {
            Failure::new(Exit::Unavailable, "google's daemon didn't answer")
                .because("its socket is named from a runtime folder, and none is said")
        })
}

/// The account the machine declares for its realm, the only one read.
fn declared() -> Result<String, Failure> {
    std::env::var("MYCELIUM_ACCOUNT")
        .ok()
        .filter(|account| !account.is_empty())
        .ok_or_else(|| {
            Failure::new(Exit::Config, "no account is declared to read for cells")
                .because("MYCELIUM_ACCOUNT is unset")
        })
}

/// The addresses the machine names as sending a meeting's notes, in
/// `MYCELIUM_SUMMARY_SENDERS` with a comma between each, or none: mail
/// from one is sensed as a summary, whatever its headers say.
fn summaries() -> Vec<String> {
    std::env::var("MYCELIUM_SUMMARY_SENDERS")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|address| !address.is_empty())
        .map(str::to_owned)
        .collect()
}

/// What the daemon at `socket` answers of `kinds` and the account.
fn answered(socket: &Path, kinds: &[&str]) -> Result<Value, Failure> {
    asked(&rooted(socket)?, kinds).map_err(|error| {
        Failure::new(Exit::Unavailable, "google's daemon didn't answer").because(error.to_string())
    })
}

/// Writes each of `lines` on the output.
fn wrote(lines: &[Value]) -> Result<(), Failure> {
    let mut out = std::io::stdout().lock();
    for line in lines {
        writeln!(out, "{line}").map_err(|error| {
            Failure::new(Exit::Failed, "the lines couldn't be written").because(error.to_string())
        })?;
    }
    Ok(())
}

/// Says each wanted unit of the mail `word`, read from the daemon at
/// `socket`.
fn said_mail(word: &str, socket: &Path) -> Result<(), Failure> {
    let declared = declared()?;
    let units = units()?;
    let answer = answered(socket, &["mail", "lately"])?;
    let (records, _) = held(&answer, &declared)?;
    let rest = if mail::wants_rest(&units, word) {
        rest(socket, records)?
    } else {
        None
    };
    let summaries = summaries();
    let letters: Vec<Letter> = records
        .iter()
        .chain(rest.iter().flatten())
        .filter_map(|record| Letter::read(record, &summaries))
        .collect();
    wrote(&mail::lines(&letters, &units, word, rest.is_some()))
}

/// The rest of the unread inbox as the daemon at `socket` holds it,
/// or none where it doesn't yet, having asked the daemon to hold it:
/// asked each round a part is wanted, which is what keeps it held.
/// Whether it is held is read from the account's record among
/// `records`, as the daemon said it before this round's ask, so a
/// daemon that has only just been asked is read a round later, once
/// it has heard Gmail.
fn rest(socket: &Path, records: &[Value]) -> Result<Option<Vec<Value>>, Failure> {
    let unanswered = |error: std::io::Error| {
        Failure::new(Exit::Unavailable, "google's daemon didn't answer").because(error.to_string())
    };
    let socket = rooted(socket)?;
    told(
        &socket,
        &json!({"id": "senses", "ask": "act", "act": {"rest": {}}}),
    )
    .map_err(unanswered)?;
    let holds = records
        .iter()
        .find_map(|record| record.get("account"))
        .and_then(|account| account.get("rest"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !holds {
        return Ok(None);
    }
    let answer = told(
        &socket,
        &json!({"id": "senses", "ask": "list", "kind": ["rest"]}),
    )
    .map_err(unanswered)?;
    Ok(answer.get("records").and_then(Value::as_array).cloned())
}

/// Says each wanted unit of the calendar `word`, read from the daemon
/// at `socket`, and keeps the marks.
fn said(word: &str, socket: &Path) -> Result<(), Failure> {
    let declared = declared()?;
    let folder = std::env::var_os("STATE_DIRECTORY")
        .map(PathBuf::from)
        .ok_or_else(|| {
            Failure::new(Exit::Config, "there is no folder to keep marks in")
                .because("STATE_DIRECTORY is unset")
        })?;
    let units = units()?;
    let file = folder.join(MARKS);
    // Marks not there are a first round's, which has said nothing yet,
    // and marks torn are begun anew rather than end every round after:
    // either costs one round that says the calendar moved, and leaves
    // unsaid a meeting cancelled since the marks were last whole.
    let mut marks = std::fs::read(&file)
        .ok()
        .and_then(|kept| serde_json::from_slice::<Marks>(&kept).ok())
        .unwrap_or_default();
    let read = calendar(socket, &declared);
    let now = jiff::Timestamp::now().as_millisecond();
    let (events, heard) = match read {
        Ok(read) => read,
        // Asked only whether a meeting is near, a round that can't read
        // says so rather than nothing, once what was last said is old:
        // no mark is kept of it.
        Err(unread) => {
            return untold(&units, word, &marks, now).map_or(Err(unread), |lines| wrote(&lines));
        }
    };
    wrote(&lines(&events, &units, word, now, heard, &mut marks))?;
    keep(&file, &marks).map_err(|error| {
        Failure::new(Exit::Failed, "the marks couldn't be kept").because(error.to_string())
    })
}

/// The meetings the daemon at `socket` holds, to come and held lately,
/// and when it last heard Google, where the account is `declared`.
fn calendar(socket: &Path, declared: &str) -> Result<(Vec<Event>, i64), Failure> {
    let answer = answered(socket, &["meeting", "held"])?;
    let (records, heard) = held(&answer, declared)?;
    let events = records
        .iter()
        .filter_map(|record| record.get("meeting").or_else(|| record.get("held")))
        .filter_map(|meeting| serde_json::from_value(meeting.clone()).ok())
        .collect();
    Ok((events, heard))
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

/// What the daemon at `socket` answers, asked for what it holds of
/// `kinds` and how the account stands.
fn asked(socket: &Path, kinds: &[&str]) -> std::io::Result<Value> {
    let kinds: Vec<&str> = kinds.iter().copied().chain(["account"]).collect();
    told(
        socket,
        &json!({"id": "senses", "ask": "list", "kind": kinds}),
    )
}

/// What the daemon at `socket` answers `ask`, which goes under the id
/// `senses`.
fn told(socket: &Path, ask: &Value) -> std::io::Result<Value> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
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

/// The records `answer` holds and when Google was heard, where the
/// account signed in is the one `declared`.
fn held<'a>(answer: &'a Value, declared: &str) -> Result<(&'a [Value], i64), Failure> {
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
    Ok((records, heard))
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
