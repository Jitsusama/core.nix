//! calls-senses read WORD SOCKET: what cells sense of Joel's calls, as
//! the program the calls' reader runs each round (../../../senses.nix;
//! ../../../../mycelium/sense-reader). It is handed the units the
//! realm's cells want on its input, a JSON line each as
//! `{"unit", "fields"}`, asks call-transcripts' daemon at SOCKET for the
//! calls it already holds, and says what each unit of the calls the
//! machine calls WORD holds now on its output, a JSON line each as
//! `{"unit", "fields"}` (sense.rs says which units, and that only times,
//! a count, fixed words and stamps leave). So no cell reads the calls'
//! folder to learn that one ended, and a transcript's words stay where
//! they were written: a cell told reads them itself, on this machine.
//!
//! It keeps nothing between rounds and needs no account: every call the
//! daemon holds is Joel's, heard on this machine. Where the daemon
//! doesn't answer it ends 69, which the reader takes as none read and
//! says of the source; a round later reads again. A socket named from
//! the runtime folder with no runtime folder said ends 69 too: it is
//! never looked for under whatever folder the program was started in,
//! where anything could have made one.
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit. Its lines are the reader's to parse, so
//! they stay as they are in every form, and `--format` says only how a
//! failure is told. No failure names anything a call holds.

mod sense;
#[cfg(test)]
mod tests;

use std::io::{BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{Value, json};
use terminal_kit::{Exit, Failure, Help, flags};

use sense::{Call, lines};

/// How long the daemon has to take the ask, and to answer it: a word
/// over its socket, answered in milliseconds, well inside the minute
/// the reader gives a program.
const PATIENCE: Duration = Duration::from_secs(20);

/// The most of the daemon's answer that is read: far past years of
/// calls, each with its summary, and short of what a daemon gone wrong
/// could say.
const MOST: u64 = 256 * 1024 * 1024;

fn help() -> Help {
    Help::new(
        "calls-senses",
        "what cells sense of the calls, for its reader",
    )
    .group()
    .subcommand(
        Help::new(
            "read",
            "says what each unit on its input of the calls holds",
        )
        .argument("<word>", "what the machine calls its calls")
        .argument("<socket>", "where call-transcripts' daemon answers")
        .example(
            "calls-senses read desk daemons/calls.sock",
            "a line a unit, the socket in the runtime folder",
        )
        .exit(Exit::Done, "every unit read here was said")
        .exit(Exit::Unavailable, "call-transcripts' daemon didn't answer"),
    )
    .example(
        "calls-senses read desk daemons/calls.sock",
        "a line a unit, the socket in the runtime folder",
    )
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        match context.args.split_first() {
            Some((command, [word, socket])) if command == "read" => {
                said(word, &rooted(Path::new(socket))?)
            }
            Some((command, _)) if command == "read" => Err(Failure::new(
                Exit::Usage,
                "calls-senses read takes WORD and SOCKET",
            )
            .try_this("calls-senses read --help")),
            Some((command, _)) => Err(flags::unknown("command", command, &["read"])),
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
            Failure::new(Exit::Unavailable, "call-transcripts' daemon didn't answer")
                .because("its socket is named from a runtime folder, and none is said")
        })
}

/// Says each wanted unit of the calls `word`, read from the daemon at
/// `socket`.
fn said(word: &str, socket: &Path) -> Result<(), Failure> {
    let units = units()?;
    let unavailable = |why: String| {
        Failure::new(Exit::Unavailable, "call-transcripts' daemon didn't answer").because(why)
    };
    let answer = asked(socket).map_err(|error| unavailable(error.to_string()))?;
    let records = answer
        .get("records")
        .and_then(Value::as_array)
        .ok_or_else(|| unavailable("it answered with no list of calls".to_owned()))?;
    let calls: Vec<Call> = records.iter().filter_map(Call::read).collect();
    let mut out = std::io::stdout().lock();
    for line in lines(&calls, &units, word) {
        writeln!(out, "{line}").map_err(|error| {
            Failure::new(Exit::Failed, "the lines couldn't be written").because(error.to_string())
        })?;
    }
    Ok(())
}

/// The units wanted, a line each on the input.
fn units() -> Result<Vec<String>, Failure> {
    let unread = |why: String| {
        Failure::new(Exit::BadInput, "what was wanted isn't a unit a line").because(why)
    };
    serde_json::Deserializer::from_reader(std::io::stdin().lock())
        .into_iter::<Value>()
        .map(|wanted| {
            let wanted = wanted.map_err(|error| unread(error.to_string()))?;
            match wanted.get("unit").and_then(Value::as_str) {
                Some(unit) => Ok(unit.to_owned()),
                None => Err(unread("a line names no unit".to_owned())),
            }
        })
        .collect()
}

/// What the daemon at `socket` answers, asked for its calls.
fn asked(socket: &Path) -> std::io::Result<Value> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    put(&mut stream)?;
    // Whatever else the daemon says first is passed over.
    let answers = BufReader::new(stream.take(MOST));
    for said in serde_json::Deserializer::from_reader(answers).into_iter::<Value>() {
        let said = said?;
        if said["id"] == "senses" {
            return Ok(said);
        }
    }
    Err(std::io::Error::other("it hung up before it answered"))
}

/// Writes the ask for the daemon's calls to `daemon`, its line whole in
/// one write. Written a piece at a time, as formatting it straight to a
/// socket does, the daemon could answer at the closing brace and hang up
/// before the line's end was sent, and that last write then fails the
/// round as though no daemon were there.
fn put(daemon: &mut impl Write) -> std::io::Result<()> {
    let ask = json!({"id": "senses", "ask": "list", "kind": "call"});
    daemon.write_all(format!("{ask}\n").as_bytes())
}
