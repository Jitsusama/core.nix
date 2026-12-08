//! Quests as `mycelium hyphae` reads them: the quests a node holds, one
//! quest's record, and one document of it, each asked of a node and
//! given as the node answered.
//!
//! Long because each way the command reads a quest is drawn here: the
//! index a page at a time, one quest, one document of it, and what a
//! quest leaves open.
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
//! JSON reads one shape, the node's: each field as the node gave it,
//! though not each byte, since an answer is read and written again
//! and its keys come out in the order of their letters.
//!
//! One thing a machine's list can't say that a room's does: the
//! daemon interface lists what the node holds and not how it read its
//! store, so a node whose first look is still under way after the
//! five seconds it waits on one lists no quest, and one whose store
//! can't be read lists what it last found, where a room's is refused
//! and told to ask again. That closes in the node, where its list
//! says which, and this reads it through unchanged.

use std::fmt::Write as _;
use std::io;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::declared::controls_escaped;
use crate::forage::is_quest_id;
use crate::wire::{NO_SUCH_ASK, Request, View};

/// The kind of a quest's record in the daemon interface.
pub const KIND: &str = "hypha";

/// How long a node has to answer: past the five seconds it waits on a
/// look at its store, the ten it waits for a turn at a document and
/// the ten more it gives that read, after which it says to ask again.
/// A machine's list is the daemon interface's and is read as every
/// read of it is, each piece within this and as long as its index
/// runs, which no page bounds.
pub const WITHIN: Duration = Duration::from_secs(30);

/// How long a room's node has to answer for one quest, or for a
/// document of one. A quest its own index doesn't hold it asks of the
/// machine it hangs from: past the five seconds it waits on a look at
/// its store, the ten it waits for a turn to ask and the ninety it
/// waits on that machine's answer, after which it says what came of
/// asking, and five more for that to be written and read. A reader
/// that gave up sooner would leave its node asking for nobody, and
/// its turn taken until that ask ended.
pub const FAR_WITHIN: Duration = Duration::from_secs(110);

/// How long the node asked `through` has to answer, for the index
/// or, where `quest`, for one quest or a document of it: [`WITHIN`],
/// and [`FAR_WITHIN`] where a room's node may ask another machine,
/// which no command can tell beforehand that it will.
const fn waits(through: Through<'_>, quest: bool) -> Duration {
    match through {
        Through::Worker(_) if quest => FAR_WITHIN,
        _ => WITHIN,
    }
}

/// The most bytes of one answer that are read: past a first page of
/// a room's index, 1 MiB of the records it holds and about 1 MiB
/// more of the 64 it may have read from other machines, 16 KiB
/// each, and past a document of 256 KiB with each byte of it
/// escaped as JSON escapes a control, six for one. A node that
/// remembers more quests read elsewhere, or longer ones, must have
/// this raised with it.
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
/// it, and `more` how many it holds past the page; a room's first
/// page says with them `elsewhere` where its node read any, each
/// quest it read from another machine as `{"from", "record"}`. A machine's node
/// lists every record it holds in one answer, so its page is whole,
/// `more` is nought, and those after `after` are picked out of it
/// here, by the rule a room's node picks them: from after a quest's
/// id and nothing else, in the order of their ids.
///
/// # Errors
///
/// When no node answers, or not in time, or it refuses, in its words,
/// and when `after` is no quest's id.
pub fn list(through: Through<'_>, after: Option<&str>) -> io::Result<Value> {
    match through {
        Through::Node(socket) => {
            if after.is_some_and(|after| !is_quest_id(after)) {
                // A room's node refuses it in these words.
                let no_id = "the index is listed from after a quest's id";
                return Err(io::Error::other(no_id));
            }
            let within = waits(through, false);
            let mut records = crate::swarm::records(socket, KIND, within)
                .map_err(|error| unlisted(socket, error, within))?;
            records.retain(|record| {
                let id = record["id"].as_str();
                after.is_none_or(|after| id.is_some_and(|id| id > after))
            });
            records.sort_by(|one, other| one["id"].as_str().cmp(&other["id"].as_str()));
            Ok(json!({"records": records, "more": 0}))
        }
        Through::Worker(socket) => {
            let (ask, within) = page(socket, after);
            answered(socket, &ask, "Hyphae", within).map_err(|error| older(through, error))
        }
    }
}

/// What the room's node at `socket` is asked for a page of its
/// index, from after `after`, and how long it has to answer.
fn page(socket: &Path, after: Option<&str>) -> (Value, Duration) {
    let named = after.map_or_else(|| json!({}), |after| json!({"after": after}));
    let within = waits(Through::Worker(socket), false);
    (json!({"Hyphae": named}), within)
}

/// The quest `quest` as its node answers for it: `{"record"}`, and
/// with a `document` named, by the name the record lists it under,
/// `{"record", "document"}`, the document said whole or kept and why.
/// A room's node that had it of another machine says `from` with
/// either, that machine's name ([`read_from`]).
///
/// # Errors
///
/// When no node answers, or not in time, or it refuses, in its words,
/// as it does a quest it doesn't hold and a document the record
/// doesn't name.
pub fn show(through: Through<'_>, quest: &str, document: Option<&str>) -> io::Result<Value> {
    let (socket, ask, within) = one(through, quest, document)?;
    answered(socket, &ask, "Hypha", within).map_err(|error| older(through, error))
}

/// The socket `through` names, what its node is asked for the quest
/// `quest` or for its `document`, and how long it has to answer.
fn one<'a>(
    through: Through<'a>,
    quest: &str,
    document: Option<&str>,
) -> io::Result<(&'a Path, Value, Duration)> {
    let (socket, ask) = match through {
        Through::Node(socket) => {
            let ask = Request::Hypha {
                quest: quest.to_owned(),
                document: document.map(str::to_owned),
                asked_by: None,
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
    Ok((socket, ask, waits(through, true)))
}

/// The refusal `error` of a node asked `through`, said as an older
/// node's where it is one: a node from before it answered quests
/// there reads the ask as none it knows, each socket in its own
/// words.
fn older(through: Through<'_>, error: io::Error) -> io::Error {
    let why = error.to_string();
    match through {
        Through::Worker(_) if why.starts_with(NO_SUCH_ASK) => io::Error::other(format!(
            "the node here was started before it answered a read of its quests through its \
             worker socket: restart it on this build ({why})"
        )),
        Through::Node(socket) if why.starts_with("not a request") => io::Error::other(format!(
            "the node at {} was started before it answered this read of its quests: restart \
             it on this build ({why})",
            socket.display()
        )),
        _ => error,
    }
}

/// Why the node at `socket` listed no quests, from the `error` a read
/// of the daemon interface gave: named as the node's, so nothing of
/// it reads as this command's own output failing. That no node is
/// there is said as every command says it. Each piece of the list
/// had `within` that long.
fn unlisted(socket: &Path, error: io::Error, within: Duration) -> io::Error {
    match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => unheard(socket, &error, within),
        _ if error.to_string().starts_with("no node answers at") => error,
        _ => io::Error::other(format!(
            "the node at {} didn't list its quests: {error}",
            socket.display()
        )),
    }
}

/// What the node at `socket` answers `ask`, a line each way, taken
/// from under `said` as it gave it, each way `within` that long; or
/// its refusal, in its words.
fn answered(socket: &Path, ask: &Value, said: &str, within: Duration) -> io::Result<Value> {
    use crate::client::{line_within, written_within};
    let stream = UnixStream::connect(socket).map_err(|error| {
        let nowhere = format!("no node answers at {}: {error}", socket.display());
        io::Error::new(error.kind(), nowhere)
    })?;
    let asked = format!("{ask}\n");
    let mut reading = io::BufReader::new(&stream);
    let mut heard = || line_within(&stream, &mut reading, LONGEST, within);
    let answer = match written_within(&stream, asked.as_bytes(), within) {
        Ok(()) => heard(),
        // A node that refused the ask unread and hung up left its
        // refusal to read behind the write that broke.
        Err(broke) => match heard() {
            Ok(left) if !left.is_empty() => Ok(left),
            _ => Err(broke),
        },
    };
    let answer = answer.map_err(|error| unheard(socket, &error, within))?;
    if answer.is_empty() {
        let hung = format!(
            "the node at {} hung up before it answered",
            socket.display()
        );
        return Err(io::Error::other(hung));
    }
    if answer.last() != Some(&b'\n') {
        // A line with no end is one its node never finished.
        let cut = format!(
            "the node at {} hung up part way through its answer",
            socket.display()
        );
        return Err(io::Error::other(cut));
    }
    let mut answer: Value = serde_json::from_slice(&answer).map_err(|error| {
        let unread = format!("the node at {} answered no JSON: {error}", socket.display());
        io::Error::other(unread)
    })?;
    if let Some(why) = answer.get("Err").and_then(Value::as_str) {
        return Err(io::Error::other(why.to_owned()));
    }
    // An answer that is JSON and no object holds nothing under any
    // name, and is asked for none.
    let given = answer.get_mut("Ok").and_then(|ok| ok.get_mut(said));
    given.map(Value::take).ok_or_else(|| {
        let other = format!(
            "the node at {} answered a read of its quests as none is answered",
            socket.display()
        );
        io::Error::other(other)
    })
}

/// Why no answer of the node at `socket` was read `within` the time
/// it had, from the `error` its socket gave.
fn unheard(socket: &Path, error: &io::Error, within: Duration) -> io::Error {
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
            format!("the node at {at} didn't answer within {within:?}"),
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

/// The machine `answer` says a quest was read from ([`show`]), where
/// a room's node had it of another machine and not of its own
/// index: that machine's name as the node knows it, which is another
/// machine's word still and is escaped by whoever prints it.
#[must_use]
pub fn read_from(answer: &Value) -> Option<&str> {
    answer["from"].as_str()
}

/// The words quests are listed by, in the order of a row.
const LISTED: [&str; 4] = ["id", "status", "priority", "title"];

/// The most characters drawn of each of those words where a quest
/// was read from another machine: the id and the title at what a
/// node's own index holds each to, and the status and priority at
/// this command's own, tighter 32, where an index says a word of up
/// to 64 whole. Such a record is that machine's, bounded only in
/// all, and a row is as wide as the widest word of any, so one long
/// word would bury every row beside it. The machine's name is not
/// cut.
const FAR_LISTED: [usize; 4] = [64, 32, 32, 120];

/// Writes `rows` to `drawn` a line each, every word but a row's last
/// as wide as the widest in its column, measured once.
fn columns<const N: usize>(drawn: &mut String, rows: &[[String; N]]) {
    let mut widest = [0; N];
    for row in rows {
        for (wide, word) in widest.iter_mut().zip(row) {
            *wide = (*wide).max(word.chars().count());
        }
    }
    for row in rows {
        for (column, (word, wide)) in row.iter().zip(widest).enumerate() {
            let _ = if column + 1 < N {
                write!(drawn, "{word:wide$}  ")
            } else {
                writeln!(drawn, "{word}")
            };
        }
    }
}

/// A `page` of quests ([`list`]) from after the quest `after`, as a
/// person reads it: a row a quest, its id, status, priority and
/// title, and where the node holds more, how many and how to ask on,
/// which is said only from an id that is one. Under them come the
/// quests a room's node read from other machines, where its page
/// says any: a row each, opening with the machine it was last read
/// from. Those are another machine's words, as its name is to this
/// command, so each is escaped as a record's are, and each word of
/// the record is cut where it runs long ([`FAR_LISTED`]); one the
/// page says in no such shape is a row of `-`.
#[must_use]
pub fn listed(page: &Value, after: Option<&str>) -> String {
    let records = page["records"].as_array().map_or(&[][..], Vec::as_slice);
    let rows: Vec<[String; 4]> = records
        .iter()
        .map(|record| LISTED.map(|field| word(&record[field])))
        .collect();
    let elsewhere = page["elsewhere"].as_array();
    let read: Vec<[String; 5]> = elsewhere
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .map(|read| {
            let mut most = FAR_LISTED.into_iter();
            let [id, status, priority, title] = LISTED.map(|field| {
                let (said, most) = (word(&read["record"][field]), most.next().unwrap_or(0));
                match said.char_indices().nth(most) {
                    Some((cut, _)) => format!("{}...", &said[..cut]),
                    None => said,
                }
            });
            [word(&read["from"]), id, status, priority, title]
        })
        .collect();
    if rows.is_empty() && read.is_empty() {
        return after.map_or_else(
            || "The node lists no quest.\n".to_owned(),
            |after| {
                format!(
                    "The node lists no quest after {}.\n",
                    controls_escaped(after)
                )
            },
        );
    }
    let mut drawn = String::new();
    columns(&mut drawn, &rows);
    if let Some(more) = page["more"].as_u64().filter(|more| *more > 0) {
        let last = records.last().and_then(|record| record["id"].as_str());
        let _ = match last.filter(|id| is_quest_id(id)) {
            Some(id) => writeln!(drawn, "{more} more: mycelium hyphae list --after {id}"),
            None => writeln!(drawn, "{more} more"),
        };
    }
    if !read.is_empty() {
        drawn.push_str("Read from other machines, each as it was last read:\n");
        columns(&mut drawn, &read);
    }
    drawn
}

/// A quest as its node answered for it ([`show`]), as a person reads
/// it: with no `document` named, its id and title, its status,
/// priority and parent where it says them, and each document its
/// record names with its size; with one named, that document as it
/// was said, whole and nothing else; and with a view's word where a
/// document's name would stand ([`crate::wire::OPEN`]), what the
/// quest leaves open ([`opened`]). Where a room's node had it of
/// another machine ([`read_from`]), the first line says so, before
/// any word of the record, which is that machine's and could say the
/// same of another.
///
/// # Errors
///
/// When the document named stays on the machine that holds it, saying
/// which and why, and which machine where it was read from another.
pub fn shown(answer: &Value, document: Option<&str>) -> Result<String, String> {
    match document.and_then(View::named) {
        Some(View::Open) => return opened(answer),
        Some(View::Cell | View::Cells) => return celled(answer),
        None => {}
    }
    let record = &answer["record"];
    let quest = word(&record["id"]);
    let from = read_from(answer).map(controls_escaped);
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
            None => {
                let read = from.map_or_else(String::new, |from| format!(" as read from {from}"));
                return Err(format!(
                    "the node answered {quest}{read} and nothing of {name}"
                ));
            }
        };
        let holder = from.map_or_else(
            || "the machine that holds it".to_owned(),
            |from| format!("{from}, the machine it was read from"),
        );
        return Err(format!("{name} of {quest} stays on {holder}: {why}"));
    }
    let mut drawn = from.map_or_else(String::new, |from| format!("read from {from}\n"));
    let _ = writeln!(drawn, "{quest}  {}", word(&record["title"]));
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

/// How cells stand as a node answered it ([`show`], asked with
/// [`crate::wire::CELL`] or [`crate::wire::CELLS`] where a document's
/// name would stand), as a person reads it: whose node says so, then
/// a line a cell, its id, its addresses, its machine, how it stands
/// and since when, when its last turn ended, whether it still holds
/// a process and how much memory that holds resident, and its title.
/// What a node couldn't say is left out, never said as nought. Every
/// word is another machine's, so each is escaped; where a room's node
/// had it of another machine ([`read_from`]) the first line says so.
///
/// # Errors
///
/// When the answer holds no such view.
fn celled(answer: &Value) -> Result<String, String> {
    let from = read_from(answer).map(controls_escaped);
    let view = &answer["document"]["Cells"];
    if !view.is_object() {
        let read = (from.as_ref()).map_or_else(String::new, |from| format!(" as read from {from}"));
        return Err(format!("the node answered no view of a cell{read}"));
    }
    let mut drawn = from.map_or_else(String::new, |from| format!("read from {from}\n"));
    let _ = writeln!(
        drawn,
        "cells as {}'s node says them",
        word(&view["machine"])
    );
    for cell in view["cells"].as_array().into_iter().flatten() {
        let addresses: Vec<String> = (cell["addresses"].as_array().into_iter().flatten())
            .map(word)
            .collect();
        let timed = |field: &str, said: &str| {
            let at = cell[field].as_str().map(controls_escaped);
            at.map_or_else(String::new, |at| format!("  {said} {at}"))
        };
        let process = match cell["process"].as_bool() {
            Some(true) => "  holds a process",
            Some(false) => "  holds no process",
            None => "",
        };
        let memory = cell["memory"].as_u64().map_or_else(String::new, |bytes| {
            let tenths = bytes.saturating_mul(10) / (1024 * 1024);
            format!("  {}.{} MiB resident", tenths / 10, tenths % 10)
        });
        let title = cell["title"].as_str().map(controls_escaped);
        let title = title.map_or_else(String::new, |title| format!("  {title}"));
        let _ = writeln!(
            drawn,
            "  {}  {}  on {}, {}{}{}{process}{memory}{title}",
            word(&cell["id"]),
            addresses.join(","),
            word(&cell["machine"]),
            word(&cell["state"]),
            timed("since", "since"),
            timed("last_turn", "last turn"),
        );
    }
    if view["more"].as_bool() == Some(true) {
        let _ = writeln!(drawn, "that node holds more cells than one answer says");
    }
    Ok(drawn)
}

/// A quest's open view as its node answered it ([`show`], asked with
/// [`crate::wire::OPEN`]), as a person reads it: the quest, its
/// Summary, each document with its stage and each item it leaves
/// unticked by its line and heading, and who works on it. Every word
/// is another machine's or a document's, so each is escaped; where a
/// room's node had it of another machine ([`read_from`]) the first
/// line says so, since what follows is that machine's word and none
/// of this quest's own.
///
/// # Errors
///
/// When the answer holds no open view, saying why where the node did.
fn opened(answer: &Value) -> Result<String, String> {
    let record = &answer["record"];
    let quest = word(&record["id"]);
    let from = read_from(answer).map(controls_escaped);
    let view = &answer["document"]["Open"];
    if !view.is_object() {
        let read = (from.as_ref()).map_or_else(String::new, |from| format!(" as read from {from}"));
        return Err(match answer["document"]["Kept"].as_str() {
            Some("Long") => {
                format!("{quest}'s open view{read} is longer than an answer may be")
            }
            _ => format!("the node answered {quest}{read} and nothing of its open view"),
        });
    }
    let mut drawn = match (from, answer["asked"].as_str()) {
        // A copy, read of the one machine that keeps them where the
        // machine the room hangs from said nothing: said first, so
        // nobody reads it as the quest whole and as it stands now.
        (Some(from), Some(asked)) => {
            let as_of = answer["asOf"].as_str().unwrap_or("unknown");
            format!(
                "read from {from}'s copy of it (newest change there: {}), since {} gave no \
                 answer; who works on it is said only as {from} knows\n",
                controls_escaped(as_of),
                controls_escaped(asked)
            )
        }
        (Some(from), None) => format!("read from {from}\n"),
        (None, _) => String::new(),
    };
    let _ = writeln!(drawn, "{quest}  {}", word(&record["title"]));
    let said = |field: &&str| {
        Some(format!(
            "{field} {}",
            controls_escaped(record[*field].as_str()?)
        ))
    };
    let said: Vec<String> = ["status", "priority", "parent"]
        .iter()
        .filter_map(said)
        .collect();
    if !said.is_empty() {
        let _ = writeln!(drawn, "{}", said.join("  "));
    }
    if let Some(summary) = view["summary"].as_str() {
        let _ = writeln!(drawn, "summary: {}", controls_escaped(summary));
    }
    if view["home"].as_bool() == Some(true) {
        let _ = writeln!(
            drawn,
            "it keeps its documents home, so none of them is said"
        );
    }
    let each = |field: &str| view[field].as_array().map_or(&[][..], Vec::as_slice);
    for document in each("documents") {
        open_document(&mut drawn, document);
    }
    let holders = each("holders");
    if !holders.is_empty() {
        let _ = writeln!(drawn, "worked on by");
    }
    for holder in holders {
        let timed = |field: &str, said: &str| {
            let at = holder[field].as_str().map(controls_escaped);
            at.map_or_else(String::new, |at| format!("  {said} {at}"))
        };
        let _ = writeln!(
            drawn,
            "  {} on {}, {}{}{}",
            word(&holder["address"]),
            word(&holder["machine"]),
            word(&holder["state"]),
            timed("since", "since"),
            timed("last_turn", "last turn"),
        );
    }
    if view["more"].as_bool() == Some(true) {
        let _ = writeln!(drawn, "more stands open than one answer says");
    }
    Ok(drawn)
}

/// Writes to `drawn` what one `document` of an open view leaves open
/// ([`opened`]): its name and stage, why nothing of it is said where
/// nothing is, each item by its line and heading, and how many more
/// aren't said.
fn open_document(drawn: &mut String, document: &Value) {
    let stage = document["stage"].as_str().map(controls_escaped);
    let stage = stage.map_or_else(String::new, |stage| format!("  ({stage})"));
    let _ = writeln!(drawn, "{}{stage}", word(&document["name"]));
    match document["kept"].as_str() {
        Some("Token") => {
            let _ = writeln!(drawn, "  kept: it holds something shaped like a token");
        }
        Some("Long") => {
            let _ = writeln!(drawn, "  kept: it is longer than an answer may be");
        }
        Some(other) => {
            let other = controls_escaped(other);
            let _ = writeln!(drawn, "  kept: its node says {other}");
        }
        None => {}
    }
    for item in document["items"].as_array().into_iter().flatten() {
        let line = item["line"].as_u64().unwrap_or_default();
        let under = item["heading"].as_str().map(controls_escaped);
        let under = under.map_or_else(String::new, |under| format!("{under}: "));
        let cut = if item["cut"].as_bool() == Some(true) {
            " (cut)"
        } else {
            ""
        };
        let _ = writeln!(drawn, "  {line:>5}  {under}{}{cut}", word(&item["text"]));
    }
    if let Some(dropped) = document["dropped"].as_u64().filter(|dropped| *dropped > 0) {
        let _ = writeln!(drawn, "  and {dropped} more unticked that aren't said");
    }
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
    use std::os::unix::net::UnixListener;
    use std::time::Instant;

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

    // KP0L6A 42c233e0: "say in `hyphae list` on a room which machine
    // each quest it doesn't hold was heard of from." A room that held
    // nothing was told its node lists no quest while its page carried
    // those it read elsewhere (our council 000065), and their rows
    // stand in columns of their own, a machine's name the first.
    #[test]
    fn a_room_that_holds_no_quest_lists_those_it_read_elsewhere() {
        let of = |id: &str, status: &str| json!({"id": id, "status": status, "title": "Dives"});
        let read = json!([
            {"from": "tern", "record": of("QEST-A", "active")},
            {"from": "osprey", "record": of("QEST-B", "paused")},
        ]);
        let only = json!({"records": [], "more": 0, "elsewhere": read});
        assert_eq!(
            listed(&only, None),
            "Read from other machines, each as it was last read:\n\
             tern    QEST-A  active  -  Dives\n\
             osprey  QEST-B  paused  -  Dives\n",
            "only what it read elsewhere, each column as wide as its widest word"
        );
        let none = json!({"records": [], "more": 0});
        assert_eq!(listed(&none, None), "The node lists no quest.\n");
        // One its own index answered names no machine.
        let own = json!({"record": of("QEST-A", "active")});
        let shown = shown(&own, None).expect("a quest shown");
        assert_eq!(shown, "QEST-A  Dives\nstatus active\n", "and says none");
    }

    // Our council 000069: the rows read elsewhere and the node's own
    // were held in columns by a fixture ragged in one column alone,
    // where they stand against the line that says how to ask on was
    // held by nothing, and a record another machine wrote, bounded
    // only in all, padded every row beside it to its longest word.
    #[test]
    fn rows_stand_in_columns_those_read_elsewhere_last_and_each_word_of_them_cut() {
        let page = json!({
            "records": [
                {"id": "QEST-A", "status": "active", "priority": "driving", "title": "Hovers"},
                {"id": "QEST-BB", "status": "done", "title": "Dives low"},
            ],
            "more": 3,
            "elsewhere": [
                {"from": "tern", "record": {"id": "QEST-C", "status": "paused", "title": "Glides"}},
                {"from": "osprey\nQEST-Z", "record": {"id": "QEST-DD", "priority": "queued"}},
                7,
            ],
        });
        assert_eq!(
            listed(&page, None),
            "QEST-A   active  driving  Hovers\n\
             QEST-BB  done    -        Dives low\n\
             3 more: mycelium hyphae list --after QEST-BB\n\
             Read from other machines, each as it was last read:\n\
             tern            QEST-C   paused  -       Glides\n\
             osprey\\nQEST-Z  QEST-DD  -       queued  -\n\
             -               -        -       -       -\n",
            "each column as wide as its widest word, no title padded, no line forged"
        );
        // Each bound by its own word and in characters of what is
        // drawn (our council 000072): an id a letter past its 64, a
        // status of exactly its 32, a priority a letter past it, and
        // a title whose escape and two-byte letters make its bytes,
        // its characters and what is drawn of it three numbers. The
        // row beside it is padded to the cut words and no further.
        let id = format!("QEST-{}", "D".repeat(60));
        let (status, priority) = ("s".repeat(32), "p".repeat(33));
        let title = format!("\u{1b}{}", "é".repeat(130));
        let far = json!({"id": id, "status": status, "priority": priority, "title": title});
        let near = json!({"id": "QEST-C", "status": "paused", "title": "Glides"});
        let page = json!({"records": [], "more": 0, "elsewhere": [
            {"from": "tern", "record": far}, {"from": "tern", "record": near}]});
        let drawn = listed(&page, None);
        let rows: Vec<&str> = drawn.lines().skip(1).collect();
        assert_eq!(
            rows,
            [
                format!(
                    "tern  {}...  {status}  {}...  \\u{{1b}}{}...",
                    &id[..64],
                    &priority[..32],
                    "é".repeat(114)
                ),
                format!("tern  {:67}  {:32}  {:35}  Glides", "QEST-C", "paused", "-"),
            ],
            "a word of another machine's is escaped, then cut past its own most"
        );
    }

    // Our council 000069: the line saying whose copy a quest is stood
    // under words the same machine wrote, a document's name among
    // them, so the copy could say it was another's; and a document
    // that machine kept was refused with no machine named.
    #[test]
    fn a_quest_read_elsewhere_says_so_first_and_in_what_is_refused_of_it() {
        let record = json!({"id": "QEST-A", "title": "Dives",
            "documents": [{"name": "read from kestrel"}]});
        let answer = json!({"record": record, "from": "tern"});
        assert_eq!(
            shown(&answer, None).expect("a quest shown"),
            "read from tern\nQEST-A  Dives\nread from kestrel\n",
            "the node's word of the machine comes before any word of the record"
        );
        let kept = json!({"record": record, "document": {"Kept": "Home"}, "from": "tern\u{1b}"});
        assert_eq!(
            shown(&kept, Some("plans/a.md")).expect_err("a document kept"),
            "plans/a.md of QEST-A stays on tern\\u{1b}, the machine it was read from: \
             its quest is marked to keep its documents home"
        );
        assert_eq!(
            shown(&answer, Some("plans/a.md")).expect_err("a document unsaid"),
            "the node answered QEST-A as read from tern and nothing of plans/a.md"
        );
        // What the node holds itself is refused in the words it was
        // before, with no machine named (our council 000072).
        let own = json!({"record": record, "document": {"Kept": "Home"}});
        assert_eq!(
            shown(&own, Some("plans/a.md")).expect_err("a document kept"),
            "plans/a.md of QEST-A stays on the machine that holds it: \
             its quest is marked to keep its documents home"
        );
        assert_eq!(
            shown(&json!({"record": record}), Some("plans/a.md")).expect_err("a document unsaid"),
            "the node answered QEST-A and nothing of plans/a.md"
        );
    }

    // KP0L6A's de799426, 7 December 2026: how far cells stand, for a
    // person or a program on a room. Each word is another machine's,
    // and what its node couldn't say is left out, never a nought.
    #[test]
    fn a_cells_view_is_drawn_a_line_a_cell_with_only_what_its_node_could_say() {
        let cells = json!({"machine": "kestrel", "more": true, "cells": [
            {"id": "01a1", "addresses": ["7WRKR1", "4UHC5Q"], "machine": "kestrel",
             "state": "busy", "since": "2026-12-07T00:59:00Z",
             "last_turn": "2026-12-07T00:58:30Z", "title": "Teach\u{1b} kestrel",
             "process": true, "memory": 1_572_864},
            {"id": "01b2", "addresses": ["OTHER1"], "machine": "tern", "state": "ended",
             "since": null, "last_turn": null, "title": null, "process": false,
             "memory": null},
            {"id": "01c3", "addresses": ["FAR001"], "machine": "tern", "state": "idle",
             "since": null, "last_turn": null, "title": null, "process": null,
             "memory": null},
        ]});
        let answer = json!({"record": null, "document": {"Cells": cells}, "from": "kestrel"});
        assert_eq!(
            shown(&answer, Some("cells")).expect("cells drawn"),
            "read from kestrel\ncells as kestrel's node says them\n  01a1  7WRKR1,4UHC5Q  on \
             kestrel, busy  since 2026-12-07T00:59:00Z  last turn 2026-12-07T00:58:30Z  holds \
             a process  1.5 MiB resident  Teach\\u{1b} kestrel\n  01b2  OTHER1  on tern, \
             ended  holds no process\n  01c3  FAR001  on tern, idle\nthat node holds more \
             cells than one answer says\n"
        );
        let own = json!({"record": null, "document": {"Cells": {"machine": "skiff"}}});
        assert_eq!(
            shown(&own, Some("cell")).expect("cells drawn"),
            "cells as skiff's node says them\n"
        );
        let none = json!({"record": null, "document": "Otherwise", "from": "tern"});
        assert_eq!(
            shown(&none, Some("cell")).expect_err("no view"),
            "the node answered no view of a cell as read from tern"
        );
    }

    // A view is another machine's words and a document's, so none of
    // it steers a terminal, and whose copy it is comes first.
    #[test]
    fn an_open_view_is_drawn_by_document_with_each_item_and_who_works_on_it() {
        let record = json!({"id": "QEST-A", "title": "Dives", "status": "active"});
        let view = json!({
            "summary": "Dive\u{1b} deep.",
            "documents": [
                {"name": "README.md", "stage": null, "kept": null, "dropped": 2, "items": [
                    {"line": 12, "heading": "Steps", "text": "- [ ] dive", "cut": true},
                    {"line": 14, "heading": null, "text": "- [ ] rise", "cut": false},
                ]},
                {"name": "plans/a.md", "stage": "build", "kept": "Token", "dropped": 0,
                 "items": []},
            ],
            "holders": [{"address": "7WRKR1", "machine": "tern", "state": "busy",
                         "since": "2026-12-07T00:59:00Z", "last_turn": null}],
            "home": false, "more": true,
        });
        let answer = json!({"record": record, "document": {"Open": view}, "from": "kestrel"});
        assert_eq!(
            shown(&answer, Some("open")).expect("a view drawn"),
            "read from kestrel\nQEST-A  Dives\nstatus active\nsummary: Dive\\u{1b} deep.\n\
             README.md\n     12  Steps: - [ ] dive (cut)\n     14  - [ ] rise\n  and 2 more \
             unticked that aren't said\nplans/a.md  (build)\n  kept: it holds something shaped \
             like a token\nworked on by\n  7WRKR1 on tern, busy  since 2026-12-07T00:59:00Z\n\
             more stands open than one answer says\n"
        );
        let home = json!({"record": record, "document": {"Open": {"home": true}}});
        assert_eq!(
            shown(&home, Some("open")).expect("a view drawn"),
            "QEST-A  Dives\nstatus active\nit keeps its documents home, so none of them is \
             said\n"
        );
        let long = json!({"record": record, "document": {"Kept": "Long"}, "from": "tern"});
        assert_eq!(
            shown(&long, Some("open")).expect_err("no view"),
            "QEST-A's open view as read from tern is longer than an answer may be"
        );
        assert_eq!(
            shown(&json!({"record": record}), Some("open")).expect_err("no view"),
            "the node answered QEST-A and nothing of its open view"
        );
    }

    // The person, 8 December 2026: "we should not be relying on my
    // laptop". A view read of a copy, the machine its room hangs
    // from having said nothing, was drawn as any read from another
    // machine, so nobody saw it was a copy nor how old it might be
    // (HBZALA's ruling e3d9f27b, its seventh term).
    #[test]
    fn a_view_read_of_a_copy_says_whose_it_is_who_gave_no_answer_and_as_of_when() {
        let record = json!({"id": "QEST-A", "title": "Dives"});
        let copy = |as_of: Value| {
            json!({
                "record": record, "document": {"Open": {}}, "from": "tern",
                "asked": "osprey\u{1b}", "asOf": as_of,
            })
        };
        assert_eq!(
            shown(&copy(json!("2026-11-30T00:53:20Z")), Some("open")).expect("a view drawn"),
            "read from tern's copy of it (newest change there: 2026-11-30T00:53:20Z), since \
             osprey\\u{1b} gave no answer; who works on it is said only as tern knows\n\
             QEST-A  Dives\n"
        );
        assert_eq!(
            shown(&copy(Value::Null), Some("open")).expect("a view drawn"),
            "read from tern's copy of it (newest change there: unknown), since osprey\\u{1b} \
             gave no answer; who works on it is said only as tern knows\nQEST-A  Dives\n",
            "a copy that says no time is drawn as of none"
        );
    }

    // PROTOCOL.md, The Worker Socket: "A reader waits on such an ask
    // longer than on one its own node answers: past the ten seconds
    // and the ninety the node waits." The command gave every read
    // thirty, so a room's read of a quest only the machine it hangs
    // from holds gave up while its node still asked, and an answer
    // that took longer was never read (KP0L6A d3065311).
    #[test]
    fn a_rooms_read_of_one_quest_waits_out_what_its_node_waits_on_the_machine_it_hangs_from() {
        let socket = Path::new("worker.sock");
        // A look at its own store, a turn to ask, and the answer.
        let node = Duration::from_secs(5 + 10 + 90);
        for document in [None, Some("README.md")] {
            let (at, ask, far) = one(Through::Worker(socket), "QEST-A", document).expect("an ask");
            assert_eq!(at, socket, "asked where the room's session was told");
            assert_eq!(ask["Hyphae"]["quest"], json!("QEST-A"), "{ask}");
            assert!(far > node, "longer than its node may take: {far:?}");
            let late = io::Error::from(io::ErrorKind::TimedOut);
            assert_eq!(
                unheard(socket, &late, far).to_string(),
                "the node at worker.sock didn't answer within 110s",
                "and a node that took longer still is said to have had that long"
            );
        }
        // Every other read is answered by the node asked alone:
        // what the step each is made in hands back, and for a
        // machine's list, which is made in none, what it asks.
        let (_, _, machines) =
            one(Through::Node(socket), "QEST-A", Some("README.md")).expect("a machine's ask");
        for (read, within) in [
            ("a machine's read of one quest", machines),
            (
                "the wait for a machine's index",
                waits(Through::Node(socket), false),
            ),
            ("a page of a room's index", page(socket, None).1),
        ] {
            assert_eq!(within, WITHIN, "{read}");
        }
        // The wait a read is handed is the one it keeps and names,
        // shown on a wait short enough to run out here (our councils
        // 000049 and 000051): nothing takes this socket's connection
        // up. A read that kept the wait every read had before would
        // name this one and end six hundred times later.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let silent = dir.path().join("node.sock");
        let _listening = UnixListener::bind(&silent).expect("a socket nobody answers at");
        let (at, ask, _) = one(Through::Worker(&silent), "QEST-A", None).expect("an ask");
        let began = Instant::now();
        let unanswered = answered(at, &ask, "Hypha", Duration::from_millis(50))
            .expect_err("an answer nobody gave");
        let took = began.elapsed();
        assert!(took < WITHIN, "ended by the wait it was handed: {took:?}");
        assert!(
            matches!(
                unanswered.kind(),
                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
            ),
            "a wait that ran out keeps its kind: {unanswered:?}"
        );
        assert_eq!(
            unanswered.to_string(),
            format!("the node at {} didn't answer within 50ms", silent.display()),
            "named by the wait it was handed"
        );
    }
}
