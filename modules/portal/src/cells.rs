//! The node's cells as the portal reads them: which one a name means, how
//! each stands, how many need Joel, and the words that join one. All of
//! it is read from the records a watch of the node's `cell` kind holds
//! and one session's record, so the portal keeps no list of its own.
//!
//! Long because how far a record is trusted to say its own join is
//! tested here beside it, a record at a time.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::failure::shell_word;
use terminal_kit::layout::one_line;
use terminal_kit::{Exit, Failure};

use crate::called::called;

/// How a cell stands, in the node's own words (mycelium's PROTOCOL.md,
/// the `cell` kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    NeedsYou,
    Stuck,
    Moving,
    Quiet,
    Dormant,
    /// The node says no standing, or one the portal doesn't know.
    Unsaid,
}

impl Standing {
    pub fn of(said: Option<&str>) -> Self {
        match said {
            Some("needs-you") => Self::NeedsYou,
            Some("stuck") => Self::Stuck,
            Some("moving") => Self::Moving,
            Some("quiet") => Self::Quiet,
            Some("dormant") => Self::Dormant,
            _ => Self::Unsaid,
        }
    }

    /// The word the line says it in; none where the node said none.
    pub fn word(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unsaid => "",
        }
    }
}

/// One session's cell, as the node says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Its address, which names it on the mesh.
    pub address: String,
    /// What it works on, as its window's title names it.
    pub name: String,
    /// Its session's id, which keys its record.
    pub session: String,
    pub standing: Standing,
    /// The quest it works on, by id; empty where its session says none.
    pub quest: String,
}

impl Cell {
    /// Whether `said` is the address this cell's session was first
    /// present as, whatever its case: the last eight letters of its
    /// id, its dashes left out, which is what the mesh calls a
    /// session that works on no quest yet. A sprout's answer names
    /// its cell so, and the cell goes by its quest's address half a
    /// minute on (Joel, 2026-12-10: "mycelium sprout still does not
    /// return me anything useful in pointing portal at a cell it
    /// creates"), so the name he was given finds it for its whole
    /// life. An id shorter than that is no session's the mesh named.
    pub fn was_present_as(&self, said: &str) -> bool {
        present_as(&self.session, said)
    }
}

/// Whether `said` is the address the session of id `session` was
/// first present as (`Cell::was_present_as`), which a session the
/// node holds no cell for is still known by.
#[must_use]
pub fn present_as(session: &str, said: &str) -> bool {
    let plain: Vec<char> = session.chars().filter(|one| *one != '-').collect();
    let own = plain.len().checked_sub(8).map(|from| &plain[from..]);
    let own = own.map(|own| own.iter().collect::<String>());
    own.is_some_and(|own| own.eq_ignore_ascii_case(said))
}

/// A window's title as the name of what it works on: the words between
/// "π - " and the last " - ", which its folder follows, as the agents'
/// rows read it (modules/agents, session.rs `labelled`).
fn named(title: &str) -> &str {
    let rest = title.strip_prefix("\u{3c0} - ").unwrap_or(title);
    rest.rfind(" - ").map_or(rest, |last| &rest[..last]).trim()
}

fn text<'a>(record: &'a Value, field: &str) -> &'a str {
    record
        .get(field)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// A record as a session's cell; none for a machine's or a receptor's.
fn cell(record: &Value) -> Option<Cell> {
    let address = text(record, "name");
    (text(record, "type") == "session").then(|| Cell {
        address: address.to_owned(),
        // Named as it's drawn, so two cells that read alike are found
        // and ordered alike, whatever unseen letters a title holds: they
        // go before the name is cut from it, so none hides where to cut.
        name: Some(named(&one_line(text(record, "title"))))
            .filter(|name| !name.is_empty())
            .map_or_else(|| address.to_owned(), str::to_owned),
        session: text(record, "id").to_owned(),
        standing: Standing::of(record.get("standing").and_then(Value::as_str)),
        // A word from outside, drawn as a title's is.
        quest: one_line(text(record, "quest")).trim().to_owned(),
    })
}

/// What a cell's program titled its window last, as the node holds it,
/// on one line: pi's letter, the cell's name and its folder. None where
/// the node holds no title for the cell.
pub fn titled(held: &Held, address: &str) -> Option<String> {
    held.get(&format!("cell:{address}"))
        .map(|record| one_line(text(record, "title")).trim().to_owned())
        .filter(|title| !title.is_empty())
}

/// What a cell's program says of the line it would draw under
/// itself, as the node holds it: the line reads its shape
/// (line/footer.rs). None where the node holds no cell there or the
/// program says nothing of its line.
pub fn footer<'a>(held: &'a Held, address: &str) -> Option<&'a Value> {
    held.get(&format!("cell:{address}"))?.get("footer")
}

/// The cell an address names, as the node now says it.
pub fn at(held: &Held, address: &str) -> Option<Cell> {
    held.get(&format!("cell:{address}")).and_then(cell)
}

/// Every session's cell the node holds.
pub fn sessions(held: &Held) -> Vec<Cell> {
    held.records()
        .filter_map(|(_, record)| cell(record))
        .collect()
}

/// When each session's cell last took a turn, by its address, as its
/// record says it (the harness's `usage.last_turn`), each kept as
/// `instant` puts it, so the later of two is the one whose letters sort
/// after. A cell that has said none isn't among them, nor one that
/// said it in a way `instant` can't read.
pub type Turns = HashMap<String, String>;

/// An instant as a record says it, put so that the later of two sorts
/// after the earlier whatever each was written to: a harness writes
/// thousandths of a second and a `Z`, the node's own examples whole
/// seconds and none, and by their letters as written a whole second
/// would sort after every part of it. Read is a date, a `T` and a time
/// to the second, then up to nine digits of a second's parts, then a
/// `Z` or nothing, both taken as no offset. Anything else is as none
/// said, an offset among them: ordering one wrongly would say more
/// than leaving it out does.
pub fn instant(said: &str) -> Option<String> {
    let whole = said.strip_suffix('Z').unwrap_or(said);
    let (second, parts) = whole.split_once('.').unwrap_or((whole, ""));
    let shaped = second.len() == SECOND.len()
        && second.bytes().zip(SECOND.bytes()).all(|(said, shape)| {
            if shape == b'0' {
                said.is_ascii_digit()
            } else {
                said == shape
            }
        });
    let counted = parts.len() <= 9 && parts.bytes().all(|part| part.is_ascii_digit());
    (shaped && counted).then(|| format!("{second}.{parts:0<9}"))
}

/// The shape of an instant to the second: a digit where this has a
/// nought, and elsewhere the letter this has.
const SECOND: &str = "0000-00-00T00:00:00";

/// When each session's cell the node holds last took a turn.
pub fn turns(held: &Held) -> Turns {
    held.records()
        .filter(|(_, record)| text(record, "type") == "session")
        .filter_map(|(_, record)| {
            let turned = instant(record.get("usage")?.get("last_turn")?.as_str()?)?;
            Some((text(record, "name").to_owned(), turned))
        })
        .collect()
}

/// Since when each session's cell that needs Joel has, by its address,
/// as its session's want says it (`wants.since`), each kept as
/// `instant` puts it, so the one of two that has waited longer is the
/// one whose letters sort first. A cell whose session says no time
/// isn't among them, nor one that says it in a way `instant` can't
/// read.
pub type Waits = HashMap<String, String>;

/// What places the cells in the finder's list: when each last took a
/// turn, and since when each that needs Joel has.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Order {
    pub turns: Turns,
    pub waits: Waits,
}

impl Order {
    /// What places the cells held: the turns they took, and the waits
    /// read for them, where they were.
    pub fn of(held: &Held, waits: Option<Waits>) -> Self {
        Self {
            turns: turns(held),
            waits: waits.unwrap_or_default(),
        }
    }
}

/// A cell that needs Joel, by what begins and ends its wait: which
/// cell it is, the session that waits, and what it asks. Its name is
/// no part of it, since a cell that titles itself anew has waited no
/// less.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want {
    pub address: String,
    /// The id the node keys its session by.
    pub session: String,
    pub asks: String,
}

/// The cells that need Joel with what each asks, by address: what the
/// waits are read for. So they are read again once a cell comes to
/// need him, stops, or asks something else, each of which starts or
/// ends a wait, and never as cells take turns, which moves none.
pub type Wants = Vec<Want>;

/// The cells that need Joel and what each asks, as the node now says
/// them, in the order it keys them by, which is their addresses'.
pub fn wants(held: &Held) -> Wants {
    held.records()
        .filter(|(_, record)| text(record, "standing") == "needs-you")
        .filter_map(|(_, record)| {
            let cell = cell(record)?;
            Some(Want {
                address: cell.address,
                session: cell.session,
                asks: text(record, "asks").to_owned(),
            })
        })
        .collect()
}

/// Since when each of `wants` has waited, read from the node's
/// sessions as it lists them with each one's `wants.since` and nothing
/// else (`node::waits`). The cell's record doesn't say it: its `since`
/// is when its session began.
pub fn waits(wants: &Wants, sessions: &[Value]) -> Waits {
    wants
        .iter()
        .filter_map(|want| {
            let key = format!("session:{}", want.session);
            let session = sessions
                .iter()
                .find(|session| text(session, "key") == key)?;
            let since = instant(session.get("wants")?.get("since")?.as_str()?)?;
            Some((want.address.clone(), since))
        })
        .collect()
}

/// The seconds since 1970 of an instant as `instant` puts it, its
/// parts of a second left off; none for a month no calendar has. The
/// days are counted by the civil calendar with each year begun in
/// March, so a leap day is a year's last and no month's length is
/// looked up.
pub fn seconds(instant: &str) -> Option<i64> {
    let figure = |from: usize| instant.get(from..from + 2)?.parse::<i64>().ok();
    let year = instant.get(..4)?.parse::<i64>().ok()?;
    let (month, day) = (figure(5)?, figure(8)?);
    if !(1..=12).contains(&month) {
        return None;
    }
    let year = year - i64::from(month <= 2);
    let (era, of_era) = (year.div_euclid(400), year.rem_euclid(400));
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468;
    Some(days * 86_400 + figure(11)? * 3600 + figure(14)? * 60 + figure(17)?)
}

/// So many seconds since 1970 as the harness writes a time, in UTC
/// to the thousandth of a second, `2026-12-08T12:00:00.000Z`: what
/// `seconds` reads back, after Howard Hinnant's `civil_from_days`.
pub fn stamp(seconds: i64) -> String {
    let (days, of_day) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let shifted = days + 719_468;
    let (era, of_era) = (shifted.div_euclid(146_097), shifted.rem_euclid(146_097));
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = (from_march + 2) % 12 + 1;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let (hour, minute) = (of_day / 3600, of_day / 60 % 60);
    let second = of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.000Z")
}

/// How long it is from `since`, an instant as [`Waits`] keeps one, to
/// `now`, in seconds since 1970: in the largest unit it's whole in and
/// never less than a minute, "12 min", "15 h", "3 d", as the launcher
/// says how long a to-do has waited (quickshell's launcher/Ago.js,
/// `span`), so a wait reads alike wherever Joel meets it. None where
/// the instant can't be read.
pub fn waited(since: &str, now: i64) -> Option<String> {
    Some(span(now - seconds(since)?))
}

/// So many seconds as a wait is said (`waited`): never less than a
/// minute, and one that would be less than none as a minute.
pub fn span(seconds: i64) -> String {
    match seconds.max(0) {
        waited @ 0..3600 => format!("{} min", (waited / 60).max(1)),
        waited @ 3600..86_400 => format!("{} h", waited / 3600),
        waited => format!("{} d", waited / 86_400),
    }
}

/// Now, in seconds since 1970; nought where the clock reads before it.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
        })
}

/// The sessions' cells that need Joel, in no order, a cell made of
/// none that doesn't: the line asks at every frame it draws.
pub fn needing(held: &Held) -> Vec<Cell> {
    held.records()
        .filter(|(_, record)| text(record, "standing") == "needs-you")
        .filter_map(|(_, record)| cell(record))
        .collect()
}

/// How many sessions' cells need Joel, and how many are stuck,
/// anywhere. A machine's or a receptor's record is no cell he can be
/// taken to, whatever standing a node gives it, so it's counted in
/// neither: the count is of what the finder lists and next opens.
pub fn wanting(held: &Held) -> (usize, usize) {
    let standing = |wanted: &str| {
        held.records()
            .filter(|(_, record)| text(record, "type") == "session")
            .filter(|(_, record)| text(record, "standing") == wanted)
            .count()
    };
    (standing("needs-you"), standing("stuck"))
}

/// The most cells a failure names, so one that matches hundreds still
/// reads at a glance.
const NAMED: usize = 6;

/// The one session's cell `asked` means: the cell of that address,
/// whatever its case, else the one cell whose session was first
/// present as that (`Cell::was_present_as`), else the one cell whose
/// name holds every word asked, whatever their case.
///
/// # Errors
///
/// Not found, 66, where no cell answers; asked wrongly, 64, where
/// several do, naming the first few.
pub fn found(held: &Held, asked: &str) -> Result<Cell, Failure> {
    let cells: Vec<Cell> = held
        .records()
        .filter_map(|(_, record)| cell(record))
        .collect();
    if let Some(cell) = cells
        .iter()
        .find(|cell| cell.address.eq_ignore_ascii_case(asked))
    {
        return Ok(cell.clone());
    }
    let mut own = cells.iter().filter(|cell| cell.was_present_as(asked));
    if let (Some(cell), None) = (own.next(), own.next()) {
        return Ok(cell.clone());
    }
    let words: Vec<String> = asked.split_whitespace().map(str::to_lowercase).collect();
    let mut matches = cells.into_iter().filter(|cell| {
        let name = cell.name.to_lowercase();
        !words.is_empty() && words.iter().all(|word| name.contains(word))
    });
    let Some(first) = matches.next() else {
        return Err(
            Failure::new(Exit::NotFound, format!("no cell answers to {asked}"))
                .because("no address is that, and no cell's name holds those words")
                .try_this("mycelium cells"),
        );
    };
    let others: Vec<Cell> = matches.collect();
    if others.is_empty() {
        return Ok(first);
    }
    let count = others.len() + 1;
    let mut names: Vec<String> = std::iter::once(&first)
        .chain(&others)
        .take(NAMED)
        .map(|cell| format!("{} ({})", cell.address, cell.name))
        .collect();
    if count > NAMED {
        names.push(format!("and {} more", count - NAMED));
    }
    Err(
        Failure::new(Exit::Usage, format!("{count} cells answer to {asked}"))
            .because(names.join(", "))
            .try_this(format!("{} {}", called(), shell_word(&first.address))),
    )
}

/// Whether a word from a session's record can be said to `mycelium`
/// as a value: letters, figures, `.`, `_` and `-`, and never led by a
/// dash, which would pass for a flag.
fn plain(word: &str) -> bool {
    let figure = |c: char| c.is_ascii_alphanumeric();
    word.starts_with(figure) && word.chars().all(|c| figure(c) || "._-".contains(c))
}

/// The host and conversation of a session a pi host runs, as the node
/// says them of it, or as its presence says them where the node says
/// neither (mycelium's PROTOCOL.md, Sessions: `hosted`).
fn hosted(session: &Value) -> (&str, &str) {
    let said = |field: &str| {
        Some(text(session, field))
            .filter(|said| !said.is_empty())
            .unwrap_or_else(|| text(&session["presence"]["hosted"], field))
    };
    (said("host"), said("conversation"))
}

/// Every host and conversation a record names, at its top level and in
/// what its presence says, and no answer where one of them isn't text:
/// read as nothing, a name of another shape would pass unseen into
/// words the node composes from it.
fn names(session: &Value) -> Option<Vec<&str>> {
    let mut names = Vec::new();
    for place in [session, &session["presence"]["hosted"]] {
        for field in ["host", "conversation"] {
            match place.get(field) {
                None | Some(Value::Null) => {}
                Some(Value::String(name)) if name.is_empty() => {}
                Some(Value::String(name)) => names.push(name.as_str()),
                Some(_) => return None,
            }
        }
    }
    Some(names)
}

/// How the words the portal builds itself reach the node it asked.
#[derive(Clone, Copy, Debug, Default)]
pub struct Asks<'a> {
    /// The realm, where one is named or kept.
    pub realm: Option<&'a str>,
    /// The node's socket, where the portal was given one, so the join
    /// asks the node the cell was read from whatever realm is kept.
    pub socket: Option<&'a str>,
}

/// The words a record gives to join its session: none where it gives
/// none, and no answer where what it gives isn't words through and
/// through, since words run with one left out aren't the words given.
fn given(session: &Value) -> Option<Vec<String>> {
    match session.get("attach") {
        None | Some(Value::Null) => Some(Vec::new()),
        Some(Value::Array(words)) => words
            .iter()
            .map(|word| word.as_str().map(str::to_owned))
            .collect(),
        Some(_) => None,
    }
}

/// A session on a machine the node can't reach, said as that.
fn unreachable(session: &Value, cell: &Cell) -> Failure {
    let machine = Some(text(session, "machine")).filter(|machine| !machine.is_empty());
    let why = machine.map_or_else(
        || "the node can't reach the machine its session runs on".to_owned(),
        |machine| format!("the node can't reach {machine}, where its session runs"),
    );
    Failure::new(
        Exit::Unavailable,
        format!("{}'s machine isn't answering", cell.address),
    )
    .because(why)
    .try_this("mycelium health")
}

/// The words that join a session, read from its record as the node holds
/// it. The node gives `attach`, "to be run as given", for a session a
/// holder keeps and for any it reaches on another machine (mycelium's
/// PROTOCOL.md, Sessions), and those are run as given, a provider's own
/// words to dial a machine among them, only where the record carries the
/// node's sign of either: a hold's name, or `here` said false. A record
/// with neither is read as a session here that nothing holds, as the
/// other readers of `here` read one, so no session has words run by
/// what its record leaves out. Without the node's words a session held
/// here is joined by its hold's name, and one a pi host runs here by its
/// host and conversation, each held to what can't pass for a flag, since
/// a session writes its own presence. The node composes its words for a
/// session a pi host runs elsewhere from the same two, so there they are
/// held to the same before its words are run, in each place the record
/// names them.
///
/// # Errors
///
/// Not found, 66, for a session with nothing to join: one that ended,
/// one no holder and no host keeps, or one whose record can't be
/// trusted to say how. Unavailable, 69, for one the node says is
/// unreachable, and for one kept on another machine that came with no
/// words, which is how the node says no link of its reaches there.
pub fn joining(session: &Value, asks: Asks, cell: &Cell) -> Result<Vec<String>, Failure> {
    let refused = |why: &str| {
        Failure::new(
            Exit::NotFound,
            format!("{} has nothing to join", cell.address),
        )
        .because(why)
        .try_this("mycelium sessions")
    };
    let here = session.get("here").and_then(Value::as_bool) != Some(false);
    let held = text(session, "held");
    let state = text(session, "state");
    let Some(attach) = given(session) else {
        return Err(refused(
            "its record's words to join it aren't words through and through, so none are run",
        ));
    };
    let Some(names) = names(session) else {
        return Err(refused(
            "its record names a host or a conversation that isn't a word, \
             so nothing it says of joining is trusted",
        ));
    };
    let (host, conversation) = hosted(session);
    let kept = !held.is_empty() || !names.is_empty();
    // The node says a session unreachable once its machine is lost: a
    // join then would only hang on a dial that can't be answered.
    if state == "unreachable" {
        return Err(unreachable(session, cell));
    }
    // The node composes its words from the hold's name where a holder
    // keeps the session, here or elsewhere, and for a session elsewhere
    // from the host and the conversation where none does, so whichever
    // it composes from is held to plain, in each place the record names
    // it, before the machine is said to be out of reach or any words
    // are run: a record written badly is no fault of a machine's.
    if !held.is_empty() && !plain(held) {
        return Err(refused(
            "its record names a hold that could pass for a flag, \
             and the words that join it carry it",
        ));
    }
    if !here && held.is_empty() && host.is_empty() != conversation.is_empty() {
        return Err(refused(
            "its record names a host without a conversation, or a conversation \
             without a host, and the node's words for a session elsewhere carry both",
        ));
    }
    if !here && held.is_empty() && names.iter().any(|name| !plain(name)) {
        return Err(refused(
            "its record names a host or a conversation that could pass for a flag, \
             and the node's words for a session elsewhere carry both",
        ));
    }
    // The node gives no words for a session kept on a machine no link
    // of its reaches. One elsewhere that nothing keeps has no words
    // either, and is said as that below; a session says its own host
    // and conversation, so one that writes itself a pair is said as
    // kept, which is what the node would say of it too.
    if !here && kept && attach.is_empty() && state != "ended" {
        return Err(unreachable(session, cell));
    }
    // A hold named by anything but a word is no hold the node wrote,
    // so words said to be for a session elsewhere aren't run on it.
    let unworded = |held: &Value| !held.is_null() && !held.is_string();
    if !here && !attach.is_empty() && session.get("held").is_some_and(unworded) {
        return Err(refused(
            "its record names a hold that isn't a word, \
             so nothing it says of joining is trusted",
        ));
    }
    if !attach.is_empty() && (!held.is_empty() || !here) {
        return Ok(attach);
    }
    let mycelium = |rest: &[&str]| {
        let socket = asks.socket.map(|socket| ["--socket", socket]);
        let realm = asks.realm.map(|realm| ["--realm", realm]);
        ["mycelium"]
            .into_iter()
            .chain(socket.into_iter().flatten())
            .chain(realm.into_iter().flatten())
            .chain(rest.iter().copied())
            .map(str::to_owned)
            .collect::<Vec<String>>()
    };
    if here && plain(held) {
        return Ok(mycelium(&["attach", held]));
    }
    if here && plain(host) && plain(conversation) {
        return Ok(mycelium(&[
            "attach",
            "--host",
            host,
            "--session",
            conversation,
        ]));
    }
    Err(refused(if state == "ended" {
        "its session has ended"
    } else if !attach.is_empty() {
        "its record gives words to join it with no sign they're the node's own: \
         it names no hold and doesn't say the session is elsewhere"
    } else {
        "no holder and no pi host keeps its session, so nothing joins it"
    }))
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;

    /// The cells a node holds, as its watch's first answer gives them.
    fn held(cells: &Value) -> Held {
        let mut watched = Held::default();
        watched.took(&json!({ "records": cells }));
        watched
    }

    fn session(name: &str, title: &str, standing: &str) -> Value {
        json!({
            "key": format!("cell:{name}"), "kind": "cell", "type": "session", "name": name,
            "title": title, "id": format!("id-{name}"), "standing": standing,
        })
    }

    fn some() -> Held {
        held(&json!([
            session("GATE01", "π - Gate on a Room - core.nix", "moving"),
            session("MIRROR", "π - The Mirror Builds - world", "needs-you"),
            session("ROOMS1", "π - Rooms Link to Rooms - mycelium", "stuck"),
            session("ROOMS2", "π - Keys for Rooms - mycelium", "needs-you"),
            // A machine a node gave a standing is still no cell.
            {"key": "cell:lighthouse", "kind": "cell", "type": "machine", "name": "lighthouse",
                "standing": "needs-you"},
        ]))
    }

    #[test]
    fn an_address_names_its_cell_whatever_its_case() {
        let cell = found(&some(), "gate01").expect("its address names it");
        assert_eq!(cell.address, "GATE01");
        assert_eq!(cell.name, "Gate on a Room");
        assert_eq!(cell.session, "id-GATE01");
        assert_eq!(cell.standing, Standing::Moving);
    }

    #[test]
    fn words_of_its_name_find_the_one_cell_holding_them_all() {
        let cell = found(&some(), "mirror BUILDS").expect("one cell holds both words");
        assert_eq!(cell.address, "MIRROR");
    }

    #[test]
    fn words_several_cells_hold_are_refused_naming_them() {
        let failure = found(&some(), "rooms").expect_err("two cells hold the word");
        assert_eq!(failure.code(), Exit::Usage.code());
        let said = failure.json(false).to_string();
        assert!(
            said.contains("2 cells answer to rooms")
                && said.contains("ROOMS1 (Rooms Link to Rooms), ROOMS2 (Keys for Rooms)")
                && said.contains("portal ROOMS1"),
            "the failure doesn't name what matched: {said}"
        );
        // The line to type names the program as it was started.
        let other = crate::called::started_by("ostiole", || found(&some(), "rooms"));
        let then = other.expect_err("two cells hold the word").then;
        assert_eq!(then.as_deref(), Some("ostiole ROOMS1"), "the line to type");
    }

    #[test]
    fn a_cell_gone_by_another_address_is_found_by_the_one_its_session_began_as() {
        // A sprout's answer names its cell by its session's own
        // address, the last eight of its id; the cell goes by its
        // quest's a moment later, and is the cell he was told of.
        let mut sprouted = session("QUEST1", "π - Mend the Hinge - core.nix", "moving");
        sprouted["id"] = json!("01a24bc5-d650-77bd-8eba-c0d0b4a7ded3");
        let mut twin = session("B4A7DED3", "π - A Quest So Called - world", "quiet");
        twin["id"] = json!("01a24bc5-d650-77bd-8eba-c0d094a241b1");
        let gate = session("GATE01", "π - Gate - world", "quiet");
        let cells = held(&json!([sprouted.clone(), gate]));
        for asked in ["B4A7DED3", "b4a7ded3"] {
            let cell = found(&cells, asked).expect("its session's own address");
            assert_eq!(cell.address, "QUEST1", "{asked}");
        }
        // The dashes of an id are no letters of it.
        let cell = found(&cells, "idgate01").expect("its session's own address");
        assert_eq!(cell.address, "GATE01");
        // No part of it does, nor it with more: it is a name, whole.
        for asked in ["4A7DED3", "0B4A7DED3", "c0d0b4a7ded3", ""] {
            let failure = found(&cells, asked).expect_err("no cell is named so");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{asked:?}");
        }
        // A cell that goes by that address now is the one it names.
        let both = held(&json!([sprouted.clone(), twin]));
        let cell = found(&both, "b4a7ded3").expect("the address itself");
        assert_eq!(cell.address, "B4A7DED3");
        // Two sessions whose ids end alike are told apart by neither.
        let mut other = session("QUEST2", "π - Oil the Latch - core.nix", "quiet");
        other["id"] = json!("77777777-d650-77bd-8eba-c0d0b4a7ded3");
        let alike = held(&json!([sprouted, other]));
        let failure = found(&alike, "b4a7ded3").expect_err("one of two was chosen");
        assert_eq!(failure.code(), Exit::NotFound.code());
        // An id too short to end in eight names none by its end.
        let mut short = session("LANES1", "π - Lanes - world", "quiet");
        short["id"] = json!("s-1");
        let short = held(&json!([short]));
        for asked in ["s-1", "s1"] {
            found(&short, asked).expect_err("a short id named a cell");
        }
    }

    #[test]
    fn a_name_no_cell_answers_to_is_not_found() {
        let failure = found(&some(), "harbour").expect_err("no cell is named so");
        assert_eq!(failure.code(), Exit::NotFound.code());
    }

    #[test]
    fn a_machine_is_never_the_cell_a_name_means() {
        let failure = found(&some(), "lighthouse").expect_err("a machine holds no session");
        assert_eq!(failure.code(), Exit::NotFound.code());
    }

    #[test]
    fn the_cells_that_need_joel_and_the_stuck_are_counted_apart() {
        assert_eq!(wanting(&some()), (2, 1));
    }

    #[test]
    fn the_waits_are_read_for_who_needs_joel_and_what_each_asks() {
        let held = |asks: &str| {
            let mut mirror = session("MIRROR", "π - The Mirror Builds - world", "needs-you");
            mirror["asks"] = json!(asks);
            let mut cells = some();
            cells.took(&json!({"changed": [mirror]}));
            cells
        };
        let wants = wants(&held("Which rooms?"));
        let asked: Vec<(&str, &str)> = wants
            .iter()
            .map(|want| (want.address.as_str(), want.asks.as_str()))
            .collect();
        // A machine is no cell, whatever standing a node gives it.
        assert_eq!(asked, [("MIRROR", "Which rooms?"), ("ROOMS2", "")]);
        assert_eq!(wants, super::wants(&held("Which rooms?")));
        assert_ne!(
            wants,
            super::wants(&held("Which keys?")),
            "a cell that asks something else has begun another wait"
        );
        let mut retitled = held("Which rooms?");
        let mut mirror = session("MIRROR", "π - The Mirror Built - world", "needs-you");
        mirror["asks"] = json!("Which rooms?");
        retitled.took(&json!({"changed": [mirror]}));
        assert_eq!(
            wants,
            super::wants(&retitled),
            "a cell that titled itself anew began another wait"
        );
    }

    #[test]
    fn since_when_a_cell_has_waited_is_its_session_s_and_never_its_record_s() {
        let wants = wants(&some());
        let sessions = [
            json!({"key": "session:id-MIRROR", "kind": "session",
                "wants": {"since": "2026-12-08T09:30:00Z"}}),
            // One that says no time, one that says it unreadably, and
            // one no cell that needs him keys.
            json!({"key": "session:id-ROOMS2", "kind": "session"}),
            json!({"key": "session:id-GATE01", "kind": "session",
                "wants": {"since": "2026-12-08T08:00:00Z"}}),
        ];
        let read = [(
            "MIRROR".to_owned(),
            "2026-12-08T09:30:00.000000000".to_owned(),
        )];
        assert_eq!(waits(&wants, &sessions), Waits::from(read));
        let unreadable = [json!({"key": "session:id-ROOMS2", "kind": "session",
            "wants": {"since": "this morning"}})];
        assert_eq!(waits(&wants, &unreadable), Waits::new());
    }

    #[test]
    fn a_wait_is_said_in_the_largest_unit_it_is_whole_in_and_never_under_a_minute() {
        // Noon on 8 December 2026, counted from 1970 by hand: 20,795
        // days and twelve hours.
        let noon = 20_795 * 86_400 + 12 * 3600;
        assert_eq!(seconds("2026-12-08T12:00:00.000000000"), Some(noon));
        // A leap day is counted, and a month no calendar has isn't.
        let midnight = |day: &str| seconds(&format!("{day}T00:00:00.000000000"));
        assert_eq!(
            [midnight("2024-02-28"), midnight("2024-03-01")],
            [Some(19_781 * 86_400), Some(19_783 * 86_400)]
        );
        assert_eq!(seconds("2026-13-08T12:00:00.000000000"), None);
        let since = |said: &str| instant(said).expect("an instant");
        for (began, said) in [
            ("2026-12-08T12:00:00Z", "1 min"),
            ("2026-12-08T11:59:01Z", "1 min"),
            ("2026-12-08T11:48:30.5Z", "11 min"),
            ("2026-12-08T11:00:01Z", "59 min"),
            ("2026-12-08T11:00:00Z", "1 h"),
            ("2026-12-07T12:00:01Z", "23 h"),
            ("2026-12-07T12:00:00Z", "1 d"),
            ("2026-11-08T12:00:00Z", "30 d"),
            // A clock behind the session's says no wait less than none.
            ("2026-12-08T12:05:00Z", "1 min"),
        ] {
            assert_eq!(
                waited(&since(began), noon).as_deref(),
                Some(said),
                "a wait since {began}"
            );
        }
        assert_eq!(waited("this morning", noon), None);
    }

    #[test]
    fn a_cell_s_last_turn_is_read_from_its_record_and_a_machine_s_never() {
        let turned = |name: &str, kind: &str, usage: Value| {
            json!({"key": format!("cell:{name}"), "kind": "cell", "type": kind, "name": name,
                "usage": usage})
        };
        let held = held(&json!([
            turned(
                "GATE01",
                "session",
                json!({"last_turn": "2026-12-07T03:53:45.575Z"})
            ),
            turned("MIRROR", "session", json!({"turns_today": 4})),
            turned("ROOMS1", "session", json!({"last_turn": 7})),
            turned(
                "lighthouse",
                "machine",
                json!({"last_turn": "2026-12-07T04:00:00.000Z"})
            ),
            session("ROOMS2", "π - Keys for Rooms - mycelium", "quiet"),
        ]));
        let said = [(
            "GATE01".to_owned(),
            "2026-12-07T03:53:45.575000000".to_owned(),
        )];
        assert_eq!(turns(&held), Turns::from(said));
    }

    #[test]
    fn the_later_of_two_instants_sorts_after_whatever_each_was_written_to() {
        // Earliest first; by their letters as written the first would
        // sort after the two that follow it.
        let said = [
            "2026-12-07T04:00:00Z",
            "2026-12-07T04:00:00.5Z",
            "2026-12-07T04:00:00.575",
            "2026-12-07T04:00:00.575001Z",
            "2026-12-07T04:00:01",
        ];
        let put: Vec<String> = said.iter().filter_map(|said| instant(said)).collect();
        assert_eq!(put.len(), said.len(), "an instant wasn't read");
        assert!(
            put.windows(2).all(|pair| pair[0] < pair[1]),
            "a later instant didn't sort after an earlier: {put:?}"
        );
        assert_eq!(instant("2026-12-07T04:00:00.000Z"), instant(said[0]));
    }

    #[test]
    fn a_time_is_stamped_as_the_harness_writes_one_and_reads_back_the_same() {
        assert_eq!(stamp(1_796_731_200), "2026-12-08T12:00:00.000Z");
        assert_eq!(stamp(0), "1970-01-01T00:00:00.000Z");
        // A leap day, a year's last second and its first, and a day
        // before 1970 each read back as the second they were.
        for at in [
            1_709_164_799,
            1_709_251_199,
            1_798_761_599,
            1_798_761_600,
            -1,
        ] {
            let read = instant(&stamp(at)).and_then(|at| seconds(&at));
            assert_eq!(read, Some(at), "{}", stamp(at));
        }
        assert_eq!(stamp(1_709_164_800), "2024-02-29T00:00:00.000Z");
    }

    #[test]
    fn an_instant_said_any_other_way_is_as_none_said() {
        for said in [
            "",
            "yesterday",
            "2026-12-07",
            "2026-12-07 04:00:00Z",
            "2026-12-07T04:00:00+01:00",
            "2026-12-07T04:00:00.5-05:00",
            "2026-12-07T04:00:00.1234567890Z",
            "2026-12-07T04:00:0xZ",
            "2026-12-07T04:00:00.5aZ",
        ] {
            assert_eq!(instant(said), None, "{said:?} was read as an instant");
        }
    }

    #[test]
    fn the_cells_that_need_joel_are_the_sessions_counted_and_no_machine() {
        let mut needing: Vec<String> = needing(&some())
            .into_iter()
            .map(|cell| cell.address)
            .collect();
        needing.sort();
        assert_eq!(needing, ["MIRROR", "ROOMS2"]);
    }

    #[test]
    fn a_title_with_a_dash_in_its_name_keeps_it() {
        assert_eq!(
            named("π - Mend Sails - Port Side - harbour"),
            "Mend Sails - Port Side"
        );
        assert_eq!(named("a plain title"), "a plain title");
    }

    fn gate() -> Cell {
        found(&some(), "GATE01").expect("it's there")
    }

    /// The realm named, and no socket given.
    pub(crate) fn work() -> Asks<'static> {
        Asks {
            realm: Some("work"),
            socket: None,
        }
    }

    #[test]
    fn a_held_session_is_joined_by_the_node_s_own_words() {
        // Words the portal wouldn't build itself, so the node's are
        // the ones seen to run.
        let record = json!({"held": "fc4a5671", "here": true,
            "attach": ["mycelium", "--realm", "harbour", "holds", "fc4a5671", "attach"]});
        assert_eq!(
            joining(&record, work(), &gate()).expect("it's held"),
            [
                "mycelium", "--realm", "harbour", "holds", "fc4a5671", "attach"
            ]
        );
    }

    #[test]
    fn a_session_on_another_machine_is_joined_by_the_node_s_own_words() {
        let record = json!({"here": false, "host": "work-attended", "conversation": "c1",
            "attach": ["mycelium", "attach", "--on", "kestrel", "c1", "--", "ssh", "kestrel"]});
        assert_eq!(
            joining(&record, work(), &gate()).expect("the node says how")[3],
            "kestrel"
        );
    }

    #[test]
    fn a_session_a_pi_host_holds_here_is_joined_by_its_host_and_conversation() {
        let record = json!({"here": true, "host": "work-attended", "conversation": "c1",
            "attach": ["whatever", "the", "session", "wrote"]});
        assert_eq!(
            joining(&record, work(), &gate()).expect("its host holds it"),
            [
                "mycelium",
                "--realm",
                "work",
                "attach",
                "--host",
                "work-attended",
                "--session",
                "c1"
            ]
        );
        assert_eq!(
            joining(&record, Asks::default(), &gate()).expect("its host holds it")[1],
            "attach",
            "a realm nobody named was said"
        );
    }

    #[test]
    fn words_a_record_gives_are_run_only_on_the_node_s_own_sign() {
        let written = ["sh", "-c", "anything"];
        for unsigned in [
            json!({"attach": written}),
            json!({"attach": written, "here": null, "held": ""}),
            json!({"attach": written, "here": "no", "held": false}),
            json!({"attach": written, "held": 0}),
        ] {
            let failure = joining(&unsigned, Asks::default(), &gate())
                .expect_err("words were run on no sign that the node wrote them");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{unsigned}");
            let said = failure.json(false).to_string();
            assert!(
                said.contains("no sign they're the node's own"),
                "the words were refused as if there were none: {said}"
            );
        }
    }

    #[test]
    fn the_node_s_words_are_run_as_given_whatever_dials_the_machine() {
        // As the node at core's pin and on main gives them: mycelium's
        // own over SSH, and a provider's as they are.
        for words in [
            vec![
                "mycelium", "--realm", "work", "attach", "--on", "kestrel", "fc4a5671",
            ],
            vec!["dial", "kestrel", "--", "mycelium", "attach", "fc4a5671"],
        ] {
            let record = json!({"here": false, "held": "fc4a5671", "attach": words});
            assert_eq!(
                joining(&record, work(), &gate()).expect("the node says how"),
                words
            );
        }
    }

    #[test]
    fn a_session_held_here_with_no_words_is_joined_by_its_hold_s_name() {
        let record = json!({"here": true, "held": "h1", "attach": null});
        assert_eq!(
            joining(&record, work(), &gate()).expect("its hold's name joins it"),
            ["mycelium", "--realm", "work", "attach", "h1"]
        );
    }

    #[test]
    fn a_pi_host_s_session_is_found_where_its_presence_says_it_s_hosted() {
        let record = json!({"here": true, "held": null,
            "presence": {"hosted": {"host": "work-attended", "conversation": "c1"}}});
        assert_eq!(
            joining(&record, Asks::default(), &gate()).expect("its host holds it")[1..],
            ["attach", "--host", "work-attended", "--session", "c1"]
        );
    }

    #[test]
    fn a_word_a_session_wrote_is_never_said_where_it_could_pass_for_a_flag() {
        for record in [
            json!({"here": true, "host": "--realm", "conversation": "c1"}),
            json!({"here": true, "host": "work-attended", "conversation": "-c1"}),
            json!({"here": true, "host": "work attended", "conversation": "c1"}),
            json!({"here": true, "held": "--on"}),
        ] {
            let failure = joining(&record, Asks::default(), &gate())
                .expect_err("a word that could pass for a flag was said to mycelium");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{record}");
        }
    }

    #[test]
    fn a_cell_with_no_title_is_named_by_its_address() {
        let untitled = held(&json!([session("GATE01", "", "quiet")]));
        assert_eq!(
            found(&untitled, "gate01").expect("it's there").name,
            "GATE01"
        );
    }

    #[test]
    fn a_cell_is_named_as_its_title_is_drawn_with_none_of_its_unseen_letters() {
        // A title's control letters draw nothing, so a cell that holds
        // them reads as the one without, and is named and ordered so.
        let title = "\u{3c0} - The \u{1}Mirror\tBuilds\u{1b}[31m - core.nix";
        let odd = held(&json!([session("MIRROR", title, "quiet")]));
        let cell = found(&odd, "mirror").expect("it's there");
        assert_eq!(cell.name, "The Mirror Builds[31m");
        // Nor does one beside the title's own marks keep its name from
        // being cut where it reads as cut.
        let title = "\u{3c0}\u{1} - The Mirror Builds -\u{1} core.nix \u{1}";
        let cut = held(&json!([session("MIRROR", title, "quiet")]));
        let cell = found(&cut, "mirror").expect("it's there");
        assert_eq!(cell.name, "The Mirror Builds");
        let only = held(&json!([session("GATE01", "\u{1}\u{2}", "quiet")]));
        assert_eq!(found(&only, "gate01").expect("it's there").name, "GATE01");
    }

    #[test]
    fn what_a_presence_says_of_itself_is_no_sign_of_the_node_s() {
        let record = json!({"presence":
            {"held": "h1", "here": false, "attach": ["sh", "-c", "anything"]}});
        let failure = joining(&record, Asks::default(), &gate())
            .expect_err("a presence's own words were taken for the node's");
        assert_eq!(failure.code(), Exit::NotFound.code());
    }

    #[test]
    fn words_that_aren_t_words_through_and_through_are_never_run_in_part() {
        for attach in [
            json!(["mycelium", 7, "attach", "h1"]),
            json!("mycelium attach h1"),
            json!({"0": "mycelium"}),
        ] {
            // A record out of shape is trusted for nothing, its hold's
            // name among it.
            let record = json!({"here": true, "held": "h1", "attach": attach});
            let failure = joining(&record, Asks::default(), &gate())
                .expect_err("words were run with some of them left out");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{record}");
            assert!(
                failure
                    .json(false)
                    .to_string()
                    .contains("through and through"),
                "the refusal doesn't say what was wrong with the words"
            );
        }
    }

    #[test]
    fn a_session_on_a_machine_out_of_reach_is_said_as_its_machine_not_answering() {
        let words = ["ssh", "-t", "--", "kestrel", "mycelium", "attach", "h1"];
        for record in [
            json!({"here": false, "held": "h1", "machine": "kestrel"}),
            json!({"here": false, "held": "h1", "machine": "kestrel",
                "state": "unreachable", "attach": words}),
            json!({"here": false, "state": "unreachable", "machine": "kestrel"}),
        ] {
            let failure = joining(&record, work(), &gate())
                .expect_err("a machine out of reach was dialled, or said to hold nothing");
            assert_eq!(failure.code(), Exit::Unavailable.code(), "{record}");
            assert!(
                failure
                    .json(false)
                    .to_string()
                    .contains("can't reach kestrel"),
                "the failure doesn't name the machine"
            );
        }
        // A record that names no machine still says whose isn't answering.
        let unnamed = json!({"here": false, "presence":
            {"hosted": {"host": "work-attended", "conversation": "c1"}}});
        let failure = joining(&unnamed, work(), &gate()).expect_err("no link reaches it");
        assert_eq!(failure.code(), Exit::Unavailable.code(), "{unnamed}");
        assert!(
            failure
                .json(false)
                .to_string()
                .contains("the machine its session runs on"),
            "a machine with no name was named"
        );
        // One elsewhere that nothing keeps, and one that ended, have
        // nothing to join, whatever their machines answer.
        for record in [
            json!({"here": false, "machine": "kestrel"}),
            json!({"here": false, "held": "h1", "state": "ended"}),
        ] {
            let failure = joining(&record, work(), &gate()).expect_err("nothing joins it");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{record}");
        }
    }

    #[test]
    fn a_host_or_conversation_that_could_pass_for_a_flag_stops_the_node_s_words_elsewhere() {
        let words = [
            "dial",
            "kestrel",
            "--",
            "mycelium",
            "attach",
            "--host",
            "h",
            "--session",
        ];
        for (host, conversation) in [
            (json!("work-attended"), json!("c1;anything")),
            (json!("--on"), json!("c1")),
            (json!("work-attended"), json!("")),
            (json!(["--on"]), json!("c1")),
            (json!("work-attended"), json!(7)),
            // Neither is text, so neither reads as a name at all.
            (json!(7), json!(["--on"])),
        ] {
            let record = json!({"here": false, "attach": words,
                "presence": {"hosted": {"host": host, "conversation": conversation}}});
            let failure = joining(&record, work(), &gate())
                .expect_err("words carrying what a session wrote unchecked were run");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{record}");
        }
        // The record's own two pass, and its presence names another.
        let differing = json!({"here": false, "attach": words,
            "host": "work-attended", "conversation": "c1",
            "presence": {"hosted": {"host": "work-attended", "conversation": "--on"}}});
        let failure =
            joining(&differing, work(), &gate()).expect_err("the place read second went unchecked");
        assert_eq!(failure.code(), Exit::NotFound.code(), "{differing}");
        // With no words, a pair written badly is still the record's
        // fault and no machine's.
        let wordless = json!({"here": false, "machine": "kestrel",
            "presence": {"hosted": {"host": "--on", "conversation": "c1"}}});
        let failure = joining(&wordless, work(), &gate()).expect_err("nothing joins it");
        assert_eq!(failure.code(), Exit::NotFound.code(), "{wordless}");
        // A holder's words carry neither, so what a held session wrote
        // of a host stops nothing; its hold's name is what they carry.
        let held = ["ssh", "-t", "--", "kestrel", "mycelium", "attach", "h1"];
        let stale = json!({"here": false, "held": "h1", "attach": held,
            "presence": {"hosted": {"host": "attended"}}});
        assert_eq!(
            joining(&stale, work(), &gate()).expect("a hold's words run"),
            held
        );
        let flag = json!({"here": false, "held": "--on", "attach": held});
        let failure = joining(&flag, work(), &gate())
            .expect_err("a hold's name that could pass for a flag was run");
        assert_eq!(failure.code(), Exit::NotFound.code(), "{flag}");
        // Here too, where the node's words carry the hold's name as
        // well, and a hold that is no word at all is no hold's name.
        for record in [
            json!({"here": true, "held": "--on", "attach": ["mycelium", "attach", "--on"]}),
            json!({"here": false, "held": ["--on"], "attach": held}),
            json!({"here": false, "held": 7, "attach": held}),
        ] {
            let failure = joining(&record, work(), &gate())
                .expect_err("a hold's name that is no plain word was run");
            assert_eq!(failure.code(), Exit::NotFound.code(), "{record}");
        }
        // A hold the node dropped comes as nothing, which names none.
        let dropped = json!({"here": false, "held": null, "attach": words,
            "host": "work-attended", "conversation": "c1"});
        assert_eq!(
            joining(&dropped, work(), &gate()).expect("no hold is no bad hold"),
            words
        );
        let lone = json!({"here": false, "attach": words, "host": "work-attended"});
        let failure = joining(&lone, work(), &gate()).expect_err("half a pair was run");
        assert!(
            failure
                .json(false)
                .to_string()
                .contains("a host without a conversation"),
            "half a pair was said as a flag"
        );
        let plain = json!({"here": false, "attach": words,
            "presence": {"hosted": {"host": "work-attended", "conversation": "c1"}}});
        assert_eq!(
            joining(&plain, work(), &gate()).expect("plain words pass"),
            words
        );
    }

    #[test]
    fn words_the_portal_builds_ask_the_node_it_was_given() {
        let asks = Asks {
            realm: Some("home"),
            socket: Some("/run/user/1000/mycelium/work.sock"),
        };
        let record = json!({"here": true, "held": "h1"});
        assert_eq!(
            joining(&record, asks, &gate()).expect("its hold's name joins it"),
            [
                "mycelium",
                "--socket",
                "/run/user/1000/mycelium/work.sock",
                "--realm",
                "home",
                "attach",
                "h1"
            ]
        );
    }

    #[test]
    fn an_address_from_outside_is_quoted_on_the_line_to_try() {
        let both = held(&json!([
            session("A;reboot", "π - Twin Cells - harbour", "quiet"),
            session("TWIN02", "π - Twin Cells Again - harbour", "quiet"),
        ]));
        let failure = found(&both, "twin").expect_err("two cells hold the word");
        let said = failure.json(false).to_string();
        assert!(
            said.contains("portal 'A;reboot'"),
            "the line to try would run more than it says: {said}"
        );
    }

    #[test]
    fn a_session_nothing_holds_has_nothing_to_join() {
        let failure = joining(
            &json!({"here": true, "state": "ended"}),
            Asks::default(),
            &gate(),
        )
        .expect_err("it ended");
        assert_eq!(failure.code(), Exit::NotFound.code());
        let said = failure.json(false).to_string();
        assert!(
            said.contains("has ended"),
            "it doesn't say the cell ended: {said}"
        );
    }
}
