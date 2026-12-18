//! What Home tells the journal of each act made on a device in the house:
//! the act, the device, who asked it and how it ended. Any program his
//! account runs can set the heat, press the TV's keys, wake it or forget
//! a pairing, through `home` or through net's daemon, so a change nobody
//! remembers making is traced by these lines to what asked it. A pi
//! session's command is said as one and not refused, since agents drive
//! the house as he does.
//!
//! An act a launcher row, or anything else on the daemon's socket, asks of
//! the daemon is a line on the daemon's own stderr, which its unit's
//! journal keeps, naming the process the kernel says asked (../who-asked).
//! An act typed, as `home devices 'thermostat 1' heat 21`, is an entry of
//! its own under the name `home`, so `journalctl -t home` reads them,
//! naming the process that started `home`. A line that only reads tells
//! nothing.

use std::env;
use std::fmt::Write as _;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};

use serde_json::Value;
use terminal_kit::Failure;
use terminal_kit::failure::shell_word;
use who_asked::{A_SESSION_S, Asker, PROCESSES, Refused};

/// Where systemd's journal takes entries in its own form.
const SOCKET: &str = "/run/systemd/journal/socket";

/// The variable that names another socket to send typed acts' entries to,
/// for a login whose journal listens elsewhere.
pub const ELSEWHERE: &str = "HOME_JOURNAL";

/// The most characters kept of any one word an asker gave.
const MOST: usize = 256;

/// The words after a device's name that change it rather than read it;
/// `apps` changes it only with an app's act after it.
const ACTS: [&str; 11] = [
    "mode", "heat", "cool", "press", "wake", "power", "pair", "forget", "lock", "unlock", "set",
];

/// Who started this `home`: the process above it, its program where it can
/// be read, and the mark a pi session's command carries, where it does.
#[derive(Debug, PartialEq, Eq)]
pub struct Typist {
    pub parent: u32,
    pub program: Option<String>,
    pub mark: Option<&'static str>,
}

impl Typist {
    /// Who started this process, as the kernel and its environment say.
    #[must_use]
    pub fn now() -> Self {
        let parent = std::os::unix::process::parent_id();
        Self {
            parent,
            program: who_asked::program(Path::new(PROCESSES), parent),
            mark: A_SESSION_S
                .into_iter()
                .find(|mark| env::var_os(mark).is_some()),
        }
    }
}

/// The daemon's line for an act `ask` of it by `asker`, which came to
/// `answer`.
#[must_use]
pub fn asked(ask: &Value, asker: &Asker, answer: &Value) -> String {
    let field = |name: &str| kept(ask[name].as_str().unwrap_or(""));
    let act = match ask["do"].as_str() {
        Some("set") => format!("set {} to {}", field("control"), field("to")),
        Some("press") => format!("press {}", field("key")),
        Some(act @ ("open" | "close")) => format!("{act} the app {}", field("app")),
        _ => "an act net doesn't know".to_owned(),
    };
    let by = match &asker.caller {
        Some(caller) => by(caller.program.as_deref(), caller.process),
        None => "a process the kernel doesn't name".to_owned(),
    };
    let whose = match &asker.refused {
        None => ", the person's own".to_owned(),
        Some(Refused::ASessionS { mark, carrier, .. }) => {
            format!(", a pi session's command ({mark} on process {carrier})")
        }
        Some(Refused::Unread(_)) => ", whose starters couldn't be read".to_owned(),
        Some(Refused::Unnamed) => String::new(),
    };
    let ended = if answer["done"] == true {
        "done".to_owned()
    } else {
        let said = answer["error"]["message"]
            .as_str()
            .unwrap_or("no reason given");
        format!("refused: {}", kept(said))
    };
    format!(
        "net: home: {act} asked of {} by {by}{whose}: {ended}",
        field("device")
    )
}

/// The daemon's line for what a TV's power step came to on `device`, by
/// its id, `line` as the command says it at a terminal, ending in a
/// newline or not.
#[must_use]
pub fn came(device: &str, line: &str) -> String {
    format!("net: home: {device}: {}", line.trim_end())
}

/// The daemon's block for an act of `device` that failed, the kit's
/// whole `text`, its try line with it: each line that says anything
/// opening as Home's and the device's, so a reader finds every line of
/// one failure under the device it was of, each ending in a newline, so
/// the block is written whole in one call; none where nothing is said.
#[must_use]
pub fn failed(device: &str, text: &str) -> String {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .fold(String::new(), |mut block, line| {
            // Writing to a String can't fail.
            let _ = writeln!(block, "net: home: {device}: {line}");
            block
        })
}

/// Tells the journal of an act typed to `home`, as `words` name it, and
/// how it `ended`; a line that only reads is left untold.
pub fn typed(words: &[&str], ended: &Result<(), Failure>) {
    if let Some(entry) = entry(words, ended, &Typist::now()) {
        let to = env::var_os(ELSEWHERE).map_or_else(|| PathBuf::from(SOCKET), PathBuf::from);
        sent(&entry, &to);
    }
}

/// The journal's entry for `words` typed by `typist`, in its own form, a
/// field a line, or none where the words only read.
#[must_use]
pub fn entry(words: &[&str], ended: &Result<(), Failure>, typist: &Typist) -> Option<String> {
    let device = match words {
        ["devices" | "device", name, act, ..] if ACTS.contains(act) => *name,
        ["devices" | "device", name, "apps", _, ..] => *name,
        _ => return None,
    };
    let line: Vec<String> = words
        .iter()
        .map(|word| shell_word(word).into_owned())
        .collect();
    let line = kept(&line.join(" "));
    let by = by(typist.program.as_deref(), typist.parent);
    let whose = typist
        .mark
        .map(|mark| format!(", a pi session's command ({mark})"))
        .unwrap_or_default();
    let (how, said) = match ended {
        Ok(()) => ("done", "done".to_owned()),
        Err(failure) => ("refused", format!("refused: {}", kept(&failure.what))),
    };
    Some(format!(
        "MESSAGE=home {line} typed by {by}{whose}: {said}\nPRIORITY=5\nSYSLOG_IDENTIFIER=home\n\
         HOME_DEVICE={}\nHOME_PROCESS={}\nHOME_SESSION={}\nHOME_ENDED={how}\n",
        kept(device),
        typist.parent,
        typist.mark.unwrap_or("")
    ))
}

/// Sends `entry` to the journal at `to`, without waiting.
fn sent(entry: &str, to: &Path) {
    let Ok(socket) = UnixDatagram::unbound() else {
        // Unsaid with no socket to say it by: the act was made, or
        // refused, on his screen already, and nothing waits on its line.
        return;
    };
    // A socket that would block is still tried; the send alone is what
    // could wait, and a journal that won't take it leaves it unsaid.
    let _ = socket.set_nonblocking(true);
    let _ = socket.send_to(entry.as_bytes(), to);
}

/// A program and its process, as a line names who asked.
fn by(program: Option<&str>, process: u32) -> String {
    format!(
        "{} (process {process})",
        program.unwrap_or("a program that can't be read")
    )
}

/// A word as a line keeps it: its first [`MOST`] characters, each that
/// draws nothing or ends a line written out, so none ends the line or the
/// entry's field and starts another.
fn kept(word: &str) -> String {
    word.chars()
        .take(MOST)
        .map(|character| {
            if character.is_control() {
                character.escape_unicode().to_string()
            } else {
                character.to_string()
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "told_tests.rs"]
mod tests;
