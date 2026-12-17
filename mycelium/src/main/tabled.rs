//! What a read that prints a line of JSON draws for a person instead. At
//! a terminal, where the line typed asks for no JSON, `mycelium sessions`
//! and `mycelium health` are each set as a table and `mycelium messages`
//! as a list, by the terminal kit, to the terminal's width. Into a pipe,
//! and wherever `-o json` or `--json` is typed, each prints the line it
//! always has, byte for byte, since a program reads it: a line of
//! 540,000 characters is an answer to a program and none to a person.
//! The cases are `tests/tabled.rs`'s, which run the command at a
//! terminal and through a pipe.
//!
//! Two reads draw nothing for a person and print their line whoever
//! reads it, each the answer of a node asked one thing, or the reason
//! none of it can be told whole: what a node has on its links, and
//! the hyphae it took up from workers.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use mycelium::client::Client;
use mycelium::wire::{Request, Response};
use serde_json::Value;
use terminal_kit::layout::{hung, joined, paragraph, table_in, width};
use terminal_kit::{Align, Colour, Environment, Ink, Pen, Room};

/// Whether the line typed asked for JSON, with `-o json`, `--output json`
/// or `--json`. It is kept here rather than in [`super::Lines`], which
/// keeps nothing and is matched as it stands by every read that takes
/// it, so that a read drawn for a person learns it without each of those
/// matches changing.
static JSON_ASKED: AtomicBool = AtomicBool::new(false);

/// Notes whether `asked`, the words of a read that prints JSON lines,
/// ask for JSON by name.
pub(super) fn note_asked(asked: &clap::ArgMatches) {
    let by_name = asked.get_one::<String>("output").is_some() || asked.get_flag("json");
    if by_name {
        JSON_ASKED.store(true, Ordering::Relaxed);
    }
}

/// The pen and the room an answer is drawn with for a person, where it
/// is: stdout is a terminal, and the line typed asked for no JSON.
fn for_a_person() -> Option<(Pen, Room)> {
    let environment = Environment::here();
    if !environment.stdout || JSON_ASKED.load(Ordering::Relaxed) {
        return None;
    }
    let pen = Pen::new(
        Ink::decide(environment.stdout, Colour::Auto, &environment),
        terminal_kit::ink::theme(&environment).as_ref(),
    );
    Some((pen, Room::of_stdout(&environment)))
}

/// `rows` under `columns` as a table for a person, to the width of
/// their terminal, its columns going in the order `gives_way` names
/// them where it is too narrow; and none where no person reads it,
/// as [`for_a_person`] judges. A list of several parts reads its
/// [`Person`] once and draws each by them.
pub(super) fn table(
    columns: &[(&str, Align)],
    rows: &[Vec<String>],
    gives_way: &[usize],
) -> Option<Vec<String>> {
    Some(Person::reading()?.table(columns, rows, gives_way))
}

/// How many cells wide stdout is, where it is a terminal.
pub(super) fn cells() -> Option<usize> {
    let environment = Environment::here();
    Room::of_stdout(&environment).cells()
}

pub(super) fn print_line(value: &impl serde::Serialize) -> io::Result<()> {
    write_line(&mut io::stdout().lock(), value)
}

/// Writes `value` to `out` as a JSON line. A failed write keeps its own
/// kind, so a reader that left reads as a broken pipe.
pub(super) fn write_line(out: &mut impl Write, value: &impl serde::Serialize) -> io::Result<()> {
    serde_json::to_writer(&mut *out, value).map_err(io::Error::from)?;
    writeln!(out)
}

/// Prints the node's answer to `request`, a read of the realm, as
/// [`super::read_reply`] takes it: for a person as [`drawn`] sets it,
/// and otherwise, or where the answer is none it draws, the line of JSON.
pub(super) fn read(socket: &Path, request: &Request) -> io::Result<()> {
    let reply = super::read_reply(Client::connect(socket)?.ask(request)?)?;
    let Some((pen, room)) = for_a_person() else {
        return print_line(&reply);
    };
    // The line a pipe would get, read back, so what is drawn says what
    // it says and nothing a program isn't told.
    let line = serde_json::to_value(&reply).map_err(io::Error::from)?;
    match drawn(&line, &pen, room, &jiff::Zoned::now()) {
        Some(blocks) => io::stdout().lock().write_all(joined(blocks).as_bytes()),
        None => print_line(&reply),
    }
}

/// Prints what the node at `socket` has on each machine it links
/// ([`Request::Business`]), a line of JSON, or nothing where it
/// answers none, which fails saying why. A node started before it
/// took the word refuses it as no request, and this is run first on
/// such a node, right after a build is taken: so that refusal says to
/// restart the node, and ends as a failure a pipe can't read as an
/// answer. A node of a later build may weigh what this one reads
/// none of: printed through this build's words its rows would lose
/// that, beside a `weighs` that still named it, so a machine with
/// something on it would read as weighed and empty. That fails too,
/// naming the words this build reads none of, as does an answer that
/// names nothing it weighed, of which no row can be told whole.
pub(super) fn business(socket: &Path) -> io::Result<()> {
    use mycelium::wire::Linked;
    let unread = |said: &mycelium::wire::Business| -> Vec<String> {
        let unknown = |one: &&String| !Linked::WEIGHS.contains(&one.as_str());
        said.weighs.iter().filter(unknown).cloned().collect()
    };
    match Client::connect(socket)?.ask(&Request::Business)? {
        Ok(Response::Business(said)) if said.weighs.is_empty() => Err(io::Error::other(
            "the node here names nothing it weighed, so no row of its answer can be told \
             whole: ask it with the build it runs",
        )),
        Ok(Response::Business(said)) if !unread(&said).is_empty() => {
            Err(io::Error::other(format!(
                "the node here weighs {}, more than this build of mycelium reads: it reads \
                 none of {}, so ask the node with the build it runs",
                said.weighs.join(", "),
                unread(&said).join(", ")
            )))
        }
        answer @ Ok(Response::Business(_)) => print_line(&answer),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than what it has on its links",
        )),
        Err(why) if why.starts_with(BEFORE_THE_WORD) => Err(io::Error::other(format!(
            "the node here was started before it said what it has on its links: restart it on \
             this build ({why})"
        ))),
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Prints the hyphae the node behind `socket` took up from the
/// workers that began them ([`Request::TakenUp`]), the answer's own
/// object as one line of JSON and no wrapping of a reply: the program
/// that draws a list of hyphae and tells one left behind on a worker
/// from live work reads `made` and `quests` and nothing else, and a
/// line it can't read as those is no reading to it. A node from
/// before the word refuses it as no request, which fails saying that
/// nothing was read and when the node answers, so a reader takes no
/// line of that as an empty answer. It names no restart: whoever
/// reads it in a session can restart no node.
pub(super) fn taken_up(socket: &Path) -> io::Result<()> {
    match Client::connect(socket)?.ask(&Request::TakenUp {})? {
        Ok(Response::TakenUp(said)) => print_line(&said),
        Ok(_) => Err(io::Error::other(
            "the node answered something other than the hyphae it took up",
        )),
        Err(why) if why.starts_with(BEFORE_THE_WORD) => Err(io::Error::other(format!(
            "the node here is from before it said which hyphae it took up, so nothing was \
             read; it answers once a build of mycelium that holds the word runs here ({why})"
        ))),
        Err(why) => Err(io::Error::other(why)),
    }
}

/// How a node's refusal begins where it is from before it took the
/// word asked of it, and so reads the ask as no request.
const BEFORE_THE_WORD: &str = "not a request: unknown variant";

/// Prints `line`, how the realm's network stands, for a person as
/// [`health`] sets it, and otherwise the line of JSON.
pub(super) fn print_health(line: &Value) -> io::Result<()> {
    let Some((pen, room)) = for_a_person() else {
        return print_line(line);
    };
    let blocks = health(line, &pen, room);
    io::stdout().lock().write_all(joined(blocks).as_bytes())
}

/// The answer `line` holds, set for a person at `now`: the sessions or
/// the messages a node answered, as one block. None where it holds
/// neither, as a refusal doesn't, so that is printed as it came.
fn drawn(line: &Value, pen: &Pen, room: Room, now: &jiff::Zoned) -> Option<Vec<Vec<String>>> {
    let answer = &line["Ok"];
    if let Some(sessions) = answer["Sessions"].as_array() {
        return Some(vec![sessions_set(sessions, pen, room)]);
    }
    let messages = answer["Messages"].as_array()?;
    Some(vec![messages_set(messages, pen, room, now)])
}

/// A record's `field` as words, empty where it has none.
fn words(record: &Value, field: &str) -> String {
    record[field].as_str().unwrap_or_default().to_owned()
}

/// A record's `field` as a count, set as a figure, 0 where it has none.
fn count(record: &Value, field: &str) -> String {
    record[field].as_u64().unwrap_or(0).to_string()
}

/// The sessions a node knows of, a line each, sorted by address: its
/// address, how it stands, its machine and what it works on. The machine
/// goes first where the terminal is too narrow, and what it works on is
/// cut at a word.
fn sessions_set(sessions: &[Value], pen: &Pen, room: Room) -> Vec<String> {
    if sessions.is_empty() {
        return vec![pen.voice("No sessions")];
    }
    let mut rows: Vec<Vec<String>> = sessions
        .iter()
        .map(|session| {
            ["address", "state", "machine", "working_on"]
                .map(|field| words(session, field))
                .to_vec()
        })
        .collect();
    rows.sort();
    let columns = ["address", "state", "machine", "working on"].map(|label| (label, Align::Left));
    table_in(&columns, &rows, pen, room, &[2])
}

/// The messages a node answered, as a list in the order it gave them,
/// oldest first, so the newest is the last on the screen: each as
/// [`message_set`] sets one, with no line between them, as
/// `mycelium unanswered` lists what waits. Each is said after the
/// widest of their moments, so who said each stands in one column
/// though one was said today and another last week.
fn messages_set(messages: &[Value], pen: &Pen, room: Room, now: &jiff::Zoned) -> Vec<String> {
    if messages.is_empty() {
        return vec![pen.voice("No messages")];
    }
    let said_at: Vec<String> = messages
        .iter()
        .map(|message| moment(&words(message, "at"), now))
        .collect();
    let widest = said_at.iter().map(|when| width(when)).max().unwrap_or(0);
    messages
        .iter()
        .zip(&said_at)
        .flat_map(|(message, when)| message_set(message, when, widest, pen, room))
        .collect()
}

/// The most groups a message's line names before it counts the rest.
const GROUPS_NAMED: usize = 3;

/// The most lines of a message's words a list shows: its opening.
const OPENING: usize = 3;

/// One message: a line saying `when` it was said, in `widest` cells,
/// who said it, to which groups, the first [`GROUPS_NAMED`] by name, with what intent where
/// it has one, and its id as the mesh's tools take it; then the opening
/// of what it says under it, two cells in, wrapped at the measure prose
/// is read at, an ellipsis after it where more follows, as
/// `mycelium unanswered` says a question. A list is read to find a
/// message, and the realm's run to thousands of characters each, so one
/// said whole would bury the next. On its first line only who said it
/// is in the colour of text, so the words are what the eye lands on.
fn message_set(message: &Value, when: &str, widest: usize, pen: &Pen, room: Room) -> Vec<String> {
    let from = words(message, "from");
    let groups: Vec<&str> = message["groups"]
        .as_array()
        .map(|groups| groups.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let named = groups
        .iter()
        .take(GROUPS_NAMED)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    let mut said = match groups.len().saturating_sub(GROUPS_NAMED) {
        0 => format!("{from} to {named}"),
        more => format!("{from} to {named} and {more} more"),
    };
    if let Some(intent) = message["intent"].as_str() {
        said.push_str(" · ");
        said.push_str(intent);
    }
    if let Some(id) = message["id"].as_str().and_then(|id| id.rsplit('-').next()) {
        said.push_str("  [");
        said.push_str(id);
        said.push(']');
    }
    let lead = widest + 2;
    let pad = " ".repeat(lead - width(when));
    let mut lines = Vec::new();
    for (at, line) in hung(&said, lead, room).lines().enumerate() {
        let rest = line.trim_start();
        if at > 0 {
            lines.push(format!("{}{}", " ".repeat(lead), pen.role("muted", rest)));
            continue;
        }
        let (name, after) = rest
            .strip_prefix(from.as_str())
            .map_or(("", rest), |after| (from.as_str(), after));
        lines.push(format!(
            "{}{pad}{}{}",
            pen.role("muted", when),
            pen.role("text", name),
            pen.role("muted", after)
        ));
    }
    let text = words(message, "text");
    let said: Vec<String> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .flat_map(|line| paragraph(line, 2, room.for_prose()))
        .collect();
    let opening = opening(&said, room.measure());
    lines.extend(opening.iter().map(|line| pen.role("text", line)));
    lines
}

/// The first [`OPENING`] of `lines`, the last of them closed with an
/// ellipsis where more follow, a word given up for it where the line
/// has no cell left within `measure`.
fn opening(lines: &[String], measure: usize) -> Vec<String> {
    let mut kept = lines[..lines.len().min(OPENING)].to_vec();
    if lines.len() > OPENING
        && let Some(last) = kept.last_mut()
    {
        while width(last) + 1 > measure {
            let Some(space) = last.trim_end().rfind(' ') else {
                break;
            };
            last.truncate(space);
        }
        let closed = last.trim_end().len();
        last.truncate(closed);
        last.push('…');
    }
    kept
}

/// When `at`, an RFC 3339 instant, was, as a person reads it at `now`,
/// in `now`'s zone: the time today, the day and the time within a week,
/// and the date before that, as the swarm's pages say a moment. What is
/// no instant is said as it came.
pub(super) fn moment(at: &str, now: &jiff::Zoned) -> String {
    let Ok(instant) = at.parse::<jiff::Timestamp>() else {
        return at.to_owned();
    };
    let at = instant.to_zoned(now.time_zone().clone());
    let format = match (now.date() - at.date()).get_days() {
        0 => "%H:%M",
        1..=6 => "%a %H:%M",
        _ => "%-d %b",
    };
    at.strftime(format).to_string()
}

/// How the realm's network stands, set for a person from `line`, which
/// [`mycelium::health`] writes: a title of the realm, how many of its
/// links are up and how many presences are dead, then a line for each
/// machine, sorted by name, with how its link stands and how many of
/// its sessions stand each way. The machine asked has no link to
/// itself, so its link is left empty. The machines whose link is down
/// and that hold no session are counted in a closing line and not
/// named: on 16 December they were 54 of 86 lines, each of noughts.
fn health(line: &Value, pen: &Pen, room: Room) -> Vec<Vec<String>> {
    let none = Vec::new();
    let links = line["links"].as_array().unwrap_or(&none);
    let up = links.iter().filter(|link| link["state"] == "up").count();
    let dead = line["deadPresences"].as_u64().unwrap_or(0);
    let title = format!(
        "{} · {up} of {} links up · {dead} dead {}",
        words(line, "realm"),
        links.len(),
        if dead == 1 { "presence" } else { "presences" },
    );
    let mut rows: BTreeMap<String, Vec<String>> = links
        .iter()
        .map(|link| (words(link, "machine"), vec![words(link, "state")]))
        .collect();
    let stands = ["busy", "idle", "parked", "ended", "unreachable"];
    let no_sessions = serde_json::Map::new();
    let sessions = line["sessions"].as_object().unwrap_or(&no_sessions);
    for machine in sessions.keys() {
        rows.entry(machine.clone())
            .or_insert_with(|| vec![String::new()]);
    }
    let (gone, rows): (Vec<Vec<String>>, Vec<Vec<String>>) = rows
        .into_iter()
        .map(|(machine, mut row)| {
            let counted = sessions.get(&machine).unwrap_or(&Value::Null);
            row.insert(0, machine);
            row.extend(stands.map(|stand| count(counted, stand)));
            row
        })
        .partition(|row| row[1] == "down" && row[2..].iter().all(|count| count == "0"));
    let mut columns = vec![("machine", Align::Left), ("link", Align::Left)];
    columns.extend(stands.map(|stand| (stand, Align::Right)));
    let mut blocks = vec![
        vec![pen.title(&title)],
        table_in(&columns, &rows, pen, room, &[5, 6, 4]),
    ];
    if !gone.is_empty() {
        let more = format!("{} more with a link down and no sessions", gone.len());
        blocks.push(vec![pen.voice(&more)]);
    }
    blocks
}

/// The person a list of several parts is set for, by a read that
/// draws more than one table: the pen and the width of their
/// terminal, read once for all of it.
pub(super) struct Person {
    pen: Pen,
    room: Room,
}

impl Person {
    /// The person reading stdout, and none where no person reads it,
    /// as [`for_a_person`] judges.
    pub(super) fn reading() -> Option<Self> {
        for_a_person().map(|(pen, room)| Self { pen, room })
    }

    /// `rows` under `columns` as a table, to the width of their
    /// terminal, its columns going in the order `gives_way` names
    /// them where it is too narrow.
    pub(super) fn table(
        &self,
        columns: &[(&str, Align)],
        rows: &[Vec<String>],
        gives_way: &[usize],
    ) -> Vec<String> {
        table_in(columns, rows, &self.pen, self.room, gives_way)
    }

    /// `words` as a list says them of itself beside its rows: in the
    /// command's voice, wrapped at whole words to the width of their
    /// terminal.
    pub(super) fn voice(&self, words: &str) -> Vec<String> {
        let lines = paragraph(words, 0, self.room.for_prose());
        lines.iter().map(|line| self.pen.voice(line)).collect()
    }
}
