//! A cell's row, the same in every place of the mycelium's that shows
//! one: Cells, a lens, a network's or a machine's cells, the cells a
//! cell talks with. One making, so a cell reads alike wherever Joel
//! meets it and every row of it is the one thing, `cell:<ADDRESS>`.
//!
//! The row says how the cell stands by the one rule (standing.rs) and
//! for how long, and notes the one thing worth reading of it now: what
//! it asks while it asks, why it's stuck, what it's doing while it
//! moves, else what it last landed or the line it tells its peers. Its
//! acts are the session's own (row.rs), each with the ask that does it,
//! in the order every kind keeps, with its drawer, its page and its star
//! among them.

use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::clock;
use crate::drawer::{self, Under};
use crate::figures;
use crate::ready;
use crate::realm::{Cell, Realm};
use crate::row::{self, Place, Row};
use crate::session::Session;
use crate::standing::{self, Standing, Stands};

/// Every act a cell's row may offer, in the order every kind keeps: its
/// ask, then what leaves it as it is, what marks it, what holds it, and
/// what ends it last.
const IN_ORDER: [&str; 13] = [
    "answer",
    "switch",
    "talk",
    "details",
    "more",
    "favourite",
    "map",
    "pause",
    "resume",
    "wake",
    "carry",
    "stop",
    "close",
];

/// The acts that must reach a cell's machine, which one out of reach
/// isn't offered.
const REACH: [&str; 8] = [
    "answer", "switch", "talk", "pause", "resume", "wake", "carry", "stop",
];

/// The key of a cell's drawer, by its address.
pub fn drawer_key(address: &str) -> String {
    format!("drawer:cell:{address}")
}

/// The place of a cell's own page.
pub fn page(address: &str) -> String {
    ready::named(&["cell", address])
}

/// When a cell came to stand as it does, in milliseconds: when it asked,
/// when it stuck, when its turn began, when it went out of reach, else
/// when it last went from a turn to none or back. None where its record
/// says no such time, and never one ahead of `now_ms`, which a machine
/// out of reach may say for a day.
pub fn since(cell: &Cell, now_ms: i64) -> Option<i64> {
    let session = cell.session;
    let presence = session.presence();
    let said = |path: &str| presence?.pointer(path).and_then(clock::ms_of);
    let changed = || said("/changed");
    let at = match cell.stands {
        Standing::Needs => said("/wants/since"),
        Standing::Stuck => standing::stuck(session)
            .and_then(|stuck| stuck.get("since"))
            .and_then(clock::ms_of),
        Standing::Moving => said("/since").or_else(changed),
        Standing::Unreachable => session
            .0
            .get("unreachable_since")
            .and_then(clock::ms_of)
            .or_else(|| said("/unreachableSince")),
        Standing::Ended => i64::try_from(session.changed())
            .ok()
            .filter(|at| *at > 0)
            .or_else(changed),
        Standing::Paused | Standing::Quiet | Standing::Dormant => changed(),
    };
    at.map(|at| at.min(now_ms))
}

/// The line a cell tells its peers of what it works on, without its
/// quest's title before it, on one line.
fn works(session: Session, title: &str) -> String {
    let presence = session.presence();
    let said = |path: &str| {
        presence
            .and_then(|presence| presence.pointer(path))
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let works = crate::kept_titles::works(said("/worksOn"), said("/questInfo/id"));
    drawer::one_line(&row::about(works, &[title, said("/questInfo/title")]))
}

/// What a cell's row notes.
fn noted(realm: &Realm, cell: &Cell, title: &str) -> String {
    let session = cell.session;
    let presence = session.presence();
    let words = &realm.inputs.words;
    let asked = || {
        presence
            .and_then(|presence| presence.get("wants"))
            .map(|wants| drawer::wanted(wants, words, Under::Nothing).0)
            .filter(|asked| !asked.is_empty())
    };
    let rests = || {
        drawer::last_landed(presence)
            .map(|(landed, _)| landed)
            .or_else(|| Some(session.stands_for().to_owned()).filter(|what| !what.is_empty()))
            .unwrap_or_else(|| works(session, title))
    };
    match cell.stands {
        Standing::Needs => asked().unwrap_or_else(rests),
        // What it asked can't be answered there, so it's said as what it
        // last asked and counts for nothing.
        Standing::Unreachable => asked().map_or_else(rests, |asked| {
            words.cells.fill("lastAsked", &[("ask", &asked)])
        }),
        Standing::Stuck => standing::stuck(session)
            .and_then(|stuck| stuck.get("why"))
            .and_then(Value::as_str)
            .map(drawer::one_line)
            .filter(|why| !why.is_empty())
            .unwrap_or_else(rests),
        Standing::Moving => drawer::line(presence, "now")
            .map(|(now, _)| now)
            .or_else(|| {
                let detail = presence.and_then(|presence| presence.get("stepDetail"));
                Some(drawer::one_line(&drawer::step(detail))).filter(|step| !step.is_empty())
            })
            .unwrap_or_else(rests),
        _ => rests(),
    }
}

/// The role a cell's row wears: its standing's where that says something
/// is wrong or it isn't live, the warning's for a live one whose context
/// is four-fifths full, and else a program's.
pub fn hue(cell: &Cell, realm: &Realm) -> &'static str {
    let usage = cell
        .session
        .presence()
        .and_then(|presence| presence.get("usage"));
    let full = !figures::full(usage, &realm.inputs.words.agents).is_empty();
    cell.stands
        .hue()
        .unwrap_or(if full { "warning" } else { "program" })
}

/// The act `id` of a cell as its row serves it.
fn act(id: &str, old: &Row, address: &str, starred: bool) -> Value {
    match id {
        "answer" => json!({"key": "verb:agent:answer", "step": "rows"}),
        "details" => json!({"key": "verb:details", "step": "drawer"}),
        "more" => json!({"key": "verb:more", "step": "rows", "to": page(address)}),
        "favourite" if starred => json!({"key": "verb:agent:favourite", "wordState": "favourite",
            "ask": {"ask": "unfavourite", "address": address}}),
        "favourite" => json!({"key": "verb:agent:favourite",
            "ask": {"ask": "favourite", "address": address}}),
        // Go To among them, which the shell does itself wherever the cell
        // runs, reading whom from the ask it never sends: its kit drops
        // an act that carries nothing.
        _ => old.act(id),
    }
}

/// The acts a cell's row offers, in the one order. One that hasn't ended
/// can be gone to, peeked at, stepped in to and starred, beside what its
/// session offers as it stands; one out of reach offers nothing that
/// must reach it, so its Return is Peek; one standing at the top leads
/// the favourites always, so it has no star to give or take; and one
/// ended is only read. One standing at the top is there to be spoken
/// to, so its Talk comes ahead of its Go To and Return on it talks
/// (B3QV1X's ruling, 2026-12-14).
fn acts(cell: &Cell, old: &Row, starred: bool) -> Vec<Value> {
    let address = cell.session.address();
    let offered = |id: &str| match (cell.stands, id) {
        (Standing::Ended, _) => matches!(id, "details" | "more"),
        (Standing::Unreachable, _) if REACH.contains(&id) => false,
        (_, "favourite") => cell.session.at_top().is_none(),
        (Standing::Needs, "answer") | (_, "switch" | "details" | "more") => true,
        _ => old.acts.contains(&id),
    };
    let mut ids: Vec<&str> = IN_ORDER.into_iter().filter(|id| offered(id)).collect();
    let at = |id: &str| ids.iter().position(|one| *one == id);
    if let (Some(_), Some(switch), Some(talk)) = (cell.session.at_top(), at("switch"), at("talk"))
        && switch < talk
    {
        ids.swap(switch, talk);
    }
    ids.into_iter()
        .map(|id| act(id, old, address, starred))
        .collect()
}

/// A cell's session as today's rows make it, placed nowhere in a tree:
/// what its acts and its name are read from, so the two never differ.
fn session_row(realm: &Realm, cell: &Cell) -> Row {
    let unplaced = Place {
        depth: 0,
        orchestrates: false,
    };
    row::row(cell.session, unplaced, realm.known, &realm.inputs.words)
}

/// Whether `cell` leads the favourites: he starred it, or it stands at
/// the top, which leads them always.
fn starred(realm: &Realm, cell: &Cell) -> bool {
    cell.session.at_top().is_some() || realm.desk.is_favourite(cell.session.address())
}

/// The acts `cell`'s row serves, for a row that stands for it elsewhere,
/// as an orchestration's does for its lead.
pub fn acts_of(realm: &Realm, cell: &Cell) -> Vec<Value> {
    acts(cell, &session_row(realm, cell), starred(realm, cell))
}

/// The row of `cell` in `place`, under the row at `parent` where it has
/// one. Whoever lists it gives it its place in the order.
pub fn row(realm: &Realm, cell: &Cell, place: &str, parent: Option<&str>) -> Value {
    let session = cell.session;
    let words = &realm.inputs.words;
    let old = session_row(realm, cell);
    let address = session.address();
    let name = (realm.known.listed)(address)
        .map(|(short, _)| short)
        .filter(|short| !short.is_empty())
        .unwrap_or_else(|| old.name.clone());
    let mut stands = json!({"said": words.agents.word(cell.stands.id()), "keep": 2});
    if let Some(wrong) = cell.stands.hue().filter(|hue| *hue != "muted") {
        stands["hue"] = json!(wrong);
    }
    let lasted = since(cell, realm.now_ms).map(|at| time::at(at, Form::Lasted));
    let side: Vec<Value> = std::iter::once(stands).chain(lasted).collect();
    let needs = cell.stands == Standing::Needs;
    let wears = if needs {
        Stands::Needs
    } else {
        Stands::Listening
    };
    let starred = starred(realm, cell);
    let mut row = json!({
        "key": ready::key(place, &format!("cell:{address}")),
        "place": place,
        "kind": "cell",
        "name": name,
        "depth": 0,
        "thing": format!("cell:{address}"),
        "note": [{"said": noted(realm, cell, &old.name)}],
        "side": side,
        "glyph": standing::glyph(wears, None),
        "hue": hue(cell, realm),
        "drawer": drawer_key(address),
        "acts": acts(cell, &old, starred),
        "held": {
            "address": address,
            "session": session.id(),
            "machine": session.machine(),
            "standing": cell.stands.id(),
            "favourite": starred,
        },
    });
    if let Some(parent) = parent {
        row["parent"] = json!(parent);
    }
    // Copying a cell takes what today's row of its session does: its
    // quest's id, and for one on no quest every address it answers to.
    let copied = match session.quest() {
        "" => session.addresses().collect::<Vec<_>>().join(", "),
        quest => quest.to_owned(),
    };
    if let Some(acts) = row["acts"].as_array_mut() {
        acts.push(json!({"key": "verb:copy", "copy": copied}));
    }
    // Reopening opens a window, which is the shell's to do, so an ended
    // cell says where it ran and on what: all a reopening needs beside
    // its session.
    if cell.stands == Standing::Ended {
        row["held"]["folder"] = json!(session.folder());
        row["held"]["quest"] = json!(session.quest());
    }
    row
}

/// `cells` in the one order every list of cells keeps: by standing, then
/// those that need Joel or are stuck the longest so first, and the rest
/// the newest so first, a cell that says no time last of its standing.
pub fn in_order(cells: &mut [&Cell<'_>], now_ms: i64) {
    cells.sort_by_cached_key(|cell| {
        let at = since(cell, now_ms);
        let waits = matches!(cell.stands, Standing::Needs | Standing::Stuck);
        let ranked = at.map_or(i64::MAX, |at| if waits { at } else { -at });
        (cell.stands, ranked)
    });
}
