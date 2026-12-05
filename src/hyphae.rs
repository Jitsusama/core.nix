//! Quests as `mycelium hyphae` reads them: the quests a node holds, one
//! quest's record, and one document of it, each asked of a node and
//! given as the node answered.
//!
//! Nothing here reads a quest store. On a machine the quests listed are
//! the node's records of the kind [`KIND`], as the daemon interface
//! lists them, and a quest or a document of it is the node's answer to
//! [`Request::Hypha`]. A session on a room has no node's socket, so
//! each is asked of the worker socket its node named to it, as a
//! connection's first and only ask (`Hyphae`), which answers the index
//! a page at a time. What a node refuses is said in its words. What it
//! bounds (a page's records and bytes, a document's length, a quest
//! that keeps its documents home, a document shaped like a token's
//! holder) is bounded there and nowhere here, so whoever reads the
//! JSON reads one shape, the node's.

use std::fmt::Write as _;
use std::io;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::declared::controls_escaped;
use crate::wire::{NO_SUCH_ASK, Request};

/// The kind of a quest's record in the daemon interface.
pub const KIND: &str = "hypha";

/// How long a node has to answer: past the ten seconds it waits for a
/// turn at a document and the five it waits on a look at its store.
pub const WITHIN: Duration = Duration::from_secs(20);

/// The most bytes of one answer that are read: past a page of the
/// index, 1 MiB of records, and past a document of 256 KiB with each
/// byte of it escaped as JSON escapes a control, six for one.
const LONGEST: u64 = 4 * 1024 * 1024;

/// The socket quests are asked of.
#[derive(Debug, Clone, Copy)]
pub enum Through<'a> {
    /// A machine's node, at its own socket.
    Node(&'a Path),
    /// The node that holds a room's session, at the worker socket it
    /// named to it.
    Worker(&'a Path),
}

/// A page of the quests a node holds, from the first or from after the
/// quest `after`: `{"records", "more"}`, each record as the node holds
/// it, and `more` how many it holds past the page. A machine's node
/// lists every record it holds in one answer, so its page is whole and
/// `more` is nought.
///
/// # Errors
///
/// When no node answers, or not in time, or it refuses, in its words.
pub fn list(through: Through<'_>, after: Option<&str>) -> io::Result<Value> {
    match through {
        Through::Node(socket) => {
            let mut records = crate::swarm::records(socket, KIND, WITHIN)?;
            records.retain(|record| {
                let id = record["id"].as_str();
                after.is_none_or(|after| id.is_some_and(|id| id > after))
            });
            records.sort_by(|one, other| one["id"].as_str().cmp(&other["id"].as_str()));
            Ok(json!({"records": records, "more": 0}))
        }
        Through::Worker(socket) => {
            let named = after.map_or_else(|| json!({}), |after| json!({"after": after}));
            answered(socket, &json!({"Hyphae": named}), "Hyphae")
        }
    }
}

/// The quest `quest` as its node answers for it: `{"record"}`, and
/// with a `document` named, by the name the record lists it under,
/// `{"record", "document"}`, the document said whole or kept and why.
///
/// # Errors
///
/// When no node answers, or not in time, or it refuses, in its words,
/// as it does a quest it doesn't hold and a document the record
/// doesn't name.
pub fn show(through: Through<'_>, quest: &str, document: Option<&str>) -> io::Result<Value> {
    let (socket, ask) = match through {
        Through::Node(socket) => {
            let ask = Request::Hypha {
                quest: quest.to_owned(),
                document: document.map(str::to_owned),
            };
            (socket, serde_json::to_value(ask).map_err(io::Error::other)?)
        }
        Through::Worker(socket) => {
            let mut named = json!({"quest": quest});
            if let Some(document) = document {
                named["document"] = json!(document);
            }
            (socket, json!({"Hyphae": named}))
        }
    };
    answered(socket, &ask, "Hypha")
}

/// What the node at `socket` answers `ask`, a line each way, taken
/// from under `said` as it gave it; or its refusal, in its words.
fn answered(socket: &Path, ask: &Value, said: &str) -> io::Result<Value> {
    use crate::client::{line_within, written_within};
    let stream = UnixStream::connect(socket).map_err(|error| {
        let nowhere = format!("no node answers at {}: {error}", socket.display());
        io::Error::new(error.kind(), nowhere)
    })?;
    let asked = format!("{ask}\n");
    let mut reading = io::BufReader::new(&stream);
    let mut heard = || line_within(&stream, &mut reading, LONGEST, WITHIN);
    let answer = match written_within(&stream, asked.as_bytes(), WITHIN) {
        Ok(()) => heard(),
        // A node that refused the ask unread and hung up left its
        // refusal to read behind the write that broke.
        Err(broke) => match heard() {
            Ok(left) if !left.is_empty() => Ok(left),
            _ => Err(broke),
        },
    };
    let answer = answer.map_err(|error| unheard(socket, &error))?;
    if answer.is_empty() {
        let hung = format!(
            "the node at {} hung up before it answered",
            socket.display()
        );
        return Err(io::Error::other(hung));
    }
    let mut answer: Value = serde_json::from_slice(&answer).map_err(|error| {
        let unread = format!("the node at {} answered no JSON: {error}", socket.display());
        io::Error::other(unread)
    })?;
    if let Some(why) = answer["Err"].as_str() {
        // A node from before it answered quests there reads the ask as
        // none it knows.
        let why = if why.starts_with(NO_SUCH_ASK) {
            format!(
                "the node here was started before it answered a read of its quests through \
                 its worker socket: restart it on this build ({why})"
            )
        } else {
            why.to_owned()
        };
        return Err(io::Error::other(why));
    }
    answer["Ok"].get_mut(said).map(Value::take).ok_or_else(|| {
        let other = format!(
            "the node at {} answered a read of its quests as none is answered",
            socket.display()
        );
        io::Error::other(other)
    })
}

/// Why no answer of the node at `socket` was read, from the `error`
/// its socket gave.
fn unheard(socket: &Path, error: &io::Error) -> io::Error {
    let at = socket.display();
    match error.kind() {
        io::ErrorKind::InvalidData => io::Error::other(format!(
            "the node at {at} said more than {LONGEST} bytes in one line, which is more than \
             any page or document of its quests runs to, so it was read no further"
        )),
        // A read that ran out of time says only what the system calls
        // it, which names neither the node nor the wait.
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => io::Error::new(
            error.kind(),
            format!("the node at {at} didn't answer within {WITHIN:?}"),
        ),
        // The node's socket failing is never this command's output
        // failing, so it keeps no kind that reads as that.
        _ => io::Error::other(format!("the node at {at} wasn't asked: {error}")),
    }
}

/// A word of a record as a person reads it: escaped, so nothing in it
/// steers a terminal, and `-` where the record says none.
fn word(said: &Value) -> String {
    said.as_str()
        .map_or_else(|| "-".to_owned(), controls_escaped)
}

/// A `page` of quests ([`list`]) as a person reads it: a row a quest,
/// its id, status, priority and title, and where the node holds more,
/// how many and how to ask on.
#[must_use]
pub fn listed(page: &Value) -> String {
    let records = page["records"].as_array().map_or(&[][..], Vec::as_slice);
    let rows: Vec<[String; 4]> = records
        .iter()
        .map(|record| ["id", "status", "priority", "title"].map(|field| word(&record[field])))
        .collect();
    let Some(last) = rows.last() else {
        return "The node lists no quest.\n".to_owned();
    };
    let wide = |column: usize| {
        let widths = rows.iter().map(|row| row[column].chars().count());
        widths.max().unwrap_or(0)
    };
    let (ids, statuses, priorities) = (wide(0), wide(1), wide(2));
    let mut drawn = String::new();
    for [id, status, priority, title] in &rows {
        let _ = writeln!(
            drawn,
            "{id:ids$}  {status:statuses$}  {priority:priorities$}  {title}"
        );
    }
    if let Some(more) = page["more"].as_u64().filter(|more| *more > 0) {
        let _ = writeln!(
            drawn,
            "{more} more: mycelium hyphae list --after {}",
            last[0]
        );
    }
    drawn
}

/// A quest as its node answered for it ([`show`]), as a person reads
/// it: with no `document` named, its id and title, its status,
/// priority and parent where it says them, and each document its
/// record names with its size; with one named, that document as it
/// was said, whole.
///
/// # Errors
///
/// When the document named stays on the machine that holds it, saying
/// which and why.
pub fn shown(answer: &Value, document: Option<&str>) -> Result<String, String> {
    let record = &answer["record"];
    let quest = word(&record["id"]);
    if let Some(name) = document {
        let name = controls_escaped(name);
        let said = &answer["document"];
        if let Some(text) = said["Said"].as_str() {
            return Ok(text.to_owned());
        }
        let why = match said["Kept"].as_str() {
            Some("Home") => "its quest is marked to keep its documents home".to_owned(),
            Some("Token") => "it holds something shaped like a token".to_owned(),
            Some("Long") => "it is longer than an answer may be".to_owned(),
            Some(other) => format!(
                "its node says {}, a reason this build doesn't know",
                controls_escaped(other)
            ),
            None => return Err(format!("the node answered {quest} and nothing of {name}")),
        };
        return Err(format!(
            "{name} of {quest} stays on the machine that holds it: {why}"
        ));
    }
    let mut drawn = format!("{quest}  {}\n", word(&record["title"]));
    let said: Vec<String> = ["status", "priority", "parent"]
        .iter()
        .filter_map(|field| {
            let value = record[*field].as_str()?;
            Some(format!("{field} {}", controls_escaped(value)))
        })
        .collect();
    if !said.is_empty() {
        let _ = writeln!(drawn, "{}", said.join("  "));
    }
    let documents = record["documents"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let names: Vec<String> = documents.iter().map(|named| word(&named["name"])).collect();
    let wide = names.iter().map(|name| name.chars().count()).max();
    let wide = wide.unwrap_or(0);
    for (name, named) in names.iter().zip(documents) {
        let _ = match named["size"].as_u64() {
            Some(size) => writeln!(drawn, "{name:wide$}  {size} bytes"),
            None => writeln!(drawn, "{name}"),
        };
    }
    if let Some(more) = record["more"].as_u64().filter(|more| *more > 0) {
        let _ = writeln!(drawn, "and {more} more documents");
    }
    Ok(drawn)
}

/// `text`, a document, as a terminal is shown it: each line and tab as
/// written, and each other control character, line or paragraph
/// separator and format character escaped, since a document is
/// another's words and a terminal would follow them.
#[must_use]
pub fn for_a_terminal(text: &str) -> String {
    text.chars()
        .map(|c| {
            if matches!(c, '\n' | '\t') || !crate::declared::escaped(c) {
                c.to_string()
            } else {
                c.escape_debug().to_string()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // A document is another's words, a worker's among them, read from
    // another machine's store: what a terminal would follow in it is
    // shown, never followed.
    #[test]
    fn a_document_shown_on_a_terminal_steers_nothing() {
        let shown = for_a_terminal("# Dives\n\tfast\u{1b}[2J\u{202e}\rand low\n");
        assert_eq!(
            shown, "# Dives\n\tfast\\u{1b}[2J\\u{202e}\\rand low\n",
            "each line and tab as written, each control and format character escaped"
        );
    }
}
