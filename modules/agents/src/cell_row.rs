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

use crate::cell_ask;
use crate::cell_spend;
use crate::clock;
use crate::drawer::{self, Under};
use crate::figures;
use crate::ready;
use crate::realm::{Cell, Realm};
use crate::row::{self, Place, Row};
use crate::session::{self, Session};
use crate::spoken::Spoken;
use crate::standing::{self, Standing, Stands, Stuck};
use crate::wants::relayed;

/// Every act a cell's row may offer, in the order every kind keeps: its
/// ask, then what leaves it as it is, what marks it, what holds it, and
/// what ends it last.
const IN_ORDER: [&str; 14] = [
    "answer",
    "switch",
    "talk",
    "details",
    "more",
    "favourite",
    "map",
    "pause",
    "resume",
    "park",
    "wake",
    "carry",
    "stop",
    "close",
];

/// The acts that must reach a cell's machine, which one out of reach
/// isn't offered.
const REACH: [&str; 9] = [
    "answer", "switch", "talk", "pause", "resume", "park", "wake", "carry", "stop",
];

/// The most letters of a quest's id that is taken for one: an id is a
/// kind, a date and a short name, a third of this.
const QUEST_MOST: usize = 64;

/// The id of the quest `session` says it has loaded, where it has an
/// id's shape: letters, digits and dashes (as `kept_titles.rs` reads a
/// quest's folder by), `QUEST_MOST` at the most. A session writes its
/// own presence, and this id goes out as written: to his clipboard, as
/// a place's name and as what a reopening is told, so one of any other
/// shape is no quest's.
pub fn quest(session: Session<'_>) -> &str {
    let said = session.quest();
    let shaped = (1..=QUEST_MOST).contains(&said.len())
        && said
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == b'-');
    if shaped { said } else { "" }
}

/// The key of a cell's drawer, by its address.
pub fn drawer_key(address: &str) -> String {
    format!("drawer:cell:{address}")
}

/// The place of a cell's own page.
pub fn page(address: &str) -> String {
    ready::named(&["cell", address])
}

/// When a cell came to stand as it does, in milliseconds: when it asked,
/// when it stuck, when its turn began, when it went out of reach, when
/// it ended, else
/// when it last went from a turn to none or back. None where its record
/// says no such time, and never one ahead of the realm's moment, which
/// a machine out of reach may say for a day.
pub fn since(cell: &Cell, realm: &Realm) -> Option<i64> {
    let session = cell.session;
    let presence = session.presence();
    let said = |path: &str| presence?.pointer(path).and_then(clock::ms_of);
    let changed = || said("/changed");
    let at = match cell.stands {
        Standing::Needs => cell_ask::since(session),
        Standing::Stuck => realm.stuck(cell).and_then(|stuck| stuck.since()),
        Standing::Moving => said("/since").or_else(changed),
        Standing::Unreachable => session
            .0
            .get("unreachable_since")
            .and_then(clock::ms_of)
            .or_else(|| said("/unreachableSince")),
        // When its machine last wrote of it, as Recent read it: near
        // enough to when it closed for one closed cleanly, and all the
        // record says of one that only went. Else when the node last
        // heard it change.
        Standing::Ended => (session.0.get("at").and_then(clock::ms_of))
            .or_else(|| i64::try_from(session.changed()).ok().filter(|at| *at > 0))
            .or_else(changed),
        Standing::Paused | Standing::Quiet | Standing::Dormant => changed(),
    };
    at.map(|at| at.min(realm.now_ms))
}

/// Whether `cell`'s record holds something where `since` reads when it
/// came to stand as it does: where `since` then finds no time, one is
/// written that can't be read, which its page says as unread and not
/// as a time its record never said.
pub fn says_since(cell: &Cell, realm: &Realm) -> bool {
    let session = cell.session;
    let held = |value: Option<&Value>| value.is_some_and(|value| !value.is_null());
    let said = |path: &str| {
        held(
            session
                .presence()
                .and_then(|presence| presence.pointer(path)),
        )
    };
    match cell.stands {
        Standing::Needs => cell_ask::says_since(session),
        Standing::Stuck => match realm.stuck(cell) {
            Some(Stuck::Said(stuck)) => held(stuck.get("since")),
            Some(Stuck::Carry(carry)) => held(carry.get("at")),
            Some(Stuck::Late(..)) => true,
            None => false,
        },
        Standing::Moving => said("/since") || said("/changed"),
        Standing::Unreachable => {
            held(session.0.get("unreachable_since")) || said("/unreachableSince")
        }
        Standing::Ended => held(session.0.get("at")) || said("/changed"),
        Standing::Paused | Standing::Quiet | Standing::Dormant => said("/changed"),
    }
}

/// What a cell goes by on its row: the short name its session is
/// listed under, else `title`, the name today's row of it has.
fn name_of(realm: &Realm, address: &str, title: &str) -> String {
    (realm.known.listed)(address)
        .map(|(short, _)| short)
        .filter(|short| !short.is_empty())
        .unwrap_or_else(|| title.to_owned())
}

/// What `cell`'s row goes by, for a row that names it elsewhere, as a
/// carry's does.
pub fn name(realm: &Realm, cell: &Cell) -> String {
    let title = session_row(realm, cell).name;
    name_of(realm, cell.session.address(), &title)
}

/// Who carried `carry`, named as a cell's row names them; none where
/// the realm holds no such cell.
pub fn carrier(realm: &Realm, carry: &Value) -> Option<String> {
    let by = carry["by"].as_str().and_then(|by| realm.cell(by))?;
    Some(name(realm, by))
}

/// What a carry's own row notes of `carry` (carries.rs), whoever
/// carried it named as a cell's row names them.
fn carried(realm: &Realm, carry: &Value) -> String {
    let called = |name: &str| realm.called(name).to_owned();
    let worded = (&realm.inputs.words, &called as &dyn Fn(&str) -> String);
    crate::carries::noted(carry, carrier(realm, carry), worded)
}

/// The reasons a cell is said stuck for, each with the key of the words
/// Cells says it in: the three a node says of a session (mycelium's
/// `record/stuck.rs`), then the six a session says of itself (the
/// harness's `presence-stuck.ts`).
const WHYS: [(&str, &str); 9] = [
    ("gone", "stuckGone"),
    ("carry-stuck", "stuckCarry"),
    ("not-presenting", "stuckNotPresenting"),
    ("turn-failed", "stuckTurnFailed"),
    ("calls-refused", "stuckCallsRefused"),
    ("call-held", "stuckCallHeld"),
    ("peer-silent", "stuckPeerSilent"),
    ("job-late", "stuckJobLate"),
    ("step-silent", "stuckStepSilent"),
];

/// The words Cells keeps under `key` for why a cell is stuck.
fn stuck_word(spoken: &Spoken, key: &str) -> String {
    spoken.word(&format!("agents:cells/{key}"))
}

/// Why `stuck`, a node's or a session's word that a cell is, holds it:
/// its `why` in the place's words, then the one line it says of what it
/// is stuck on (`of`) where it says one. A reason not read here is said
/// so in plain words and its key never drawn, since the set grows with
/// the nodes and harnesses that say it; one that says no reason is said
/// to say none, since a cell said stuck with nothing beside it reads as
/// a row that lost its words (B3QV1X, 2026-12-17).
fn why_said(spoken: &Spoken, stuck: &Value) -> String {
    let why = stuck.get("why").and_then(Value::as_str).unwrap_or_default();
    let key = match WHYS.iter().find(|(said, _)| *said == why) {
        Some((_, key)) => *key,
        None if why.is_empty() => "stuckUnsaid",
        None => "stuckUnread",
    };
    let of = stuck.get("of").and_then(Value::as_str);
    let of = of.map(drawer::one_line).unwrap_or_default();
    Spoken::dotted(&[stuck_word(spoken, key), of])
}

/// What holds a stuck cell, in words alone, as its page and its drawer
/// say what it waits on: the node's or its session's reason in the
/// place's words (`why_said`), the job that is past its time by the
/// label its session gave it, or what its carry's own row notes. Where
/// the job has no label or the carry no note, the words Cells keeps for
/// that rule, so a cell said stuck always says what holds it. None
/// only where `cell` isn't stuck.
pub fn held_on(realm: &Realm, cell: &Cell) -> Option<String> {
    let places = &realm.inputs.words.places;
    let or_word = |said: String, key: &str| {
        if said.is_empty() {
            stuck_word(places, key)
        } else {
            said
        }
    };
    Some(
        match realm
            .stuck(cell)
            .filter(|_| cell.stands == Standing::Stuck)?
        {
            Stuck::Said(stuck) => why_said(places, stuck),
            Stuck::Late(wait, _) => {
                let label = wait.get("label").and_then(Value::as_str);
                or_word(
                    label.map(drawer::one_line).unwrap_or_default(),
                    "stuckJobLate",
                )
            }
            Stuck::Carry(carry) => or_word(carried(realm, carry), "stuckCarry"),
        },
    )
}

/// What a stuck cell waits on, as its page's Waiting On and its drawer
/// say it: what holds it first (`held_on`), the sentence its row notes,
/// then after a dot the line its own strip says it waits on, where
/// that says something else. One that isn't stuck says its strip's
/// line alone, and none where it says none.
pub fn waits_on(realm: &Realm, cell: &Cell) -> Option<String> {
    let strip = drawer::line(cell.session.presence(), "waitingOn").map(|(said, _)| said);
    match (held_on(realm, cell), strip) {
        (Some(held), Some(strip)) if held != strip => Some(Spoken::dotted(&[held, strip])),
        (held, strip) => held.or(strip),
    }
}

/// What a stuck cell's row notes: why it's stuck. The node's reason, or
/// its session's, in the place's words; for a job past its time that it
/// is, in Asked For's own words for it, and since when, an instant the
/// shell words (its label is the drawer's); for a carry what Carried's
/// own row notes, so the fact reads the same in both places. None only
/// where `cell` isn't stuck.
fn held_by(realm: &Realm, cell: &Cell) -> Option<Vec<Value>> {
    match realm
        .stuck(cell)
        .filter(|_| cell.stands == Standing::Stuck)?
    {
        Stuck::Late(_, until) => Some(vec![
            json!({"said": realm.inputs.words.places.word("asked:row/past")}),
            time::at(until, Form::Lasted),
        ]),
        _ => held_on(realm, cell).map(|said| vec![json!({ "said": said })]),
    }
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

/// What a cell's row notes, but for why a stuck one is (`held_by`).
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
    // A put-off has no undo, so one that stands as it does only for it
    // keeps its ask on its row: typing its name still finds what it
    // asks, though it shouts no longer.
    let reached = !matches!(cell.stands, Standing::Unreachable | Standing::Ended);
    if reached
        && realm.put_off(cell)
        && let Some(asked) = asked()
    {
        return asked;
    }
    match cell.stands {
        Standing::Needs => asked().unwrap_or_else(rests),
        // What it asked can't be answered there, so it's said as what it
        // last asked and counts for nothing.
        Standing::Unreachable => asked().map_or_else(rests, |asked| {
            words.cells.fill("lastAsked", &[("ask", &asked)])
        }),
        Standing::Moving => drawer::line(presence, "now")
            .map(|(now, _)| now)
            .or_else(|| {
                let detail = presence.and_then(|presence| presence.get("stepDetail"));
                Some(drawer::one_line(&drawer::step(detail))).filter(|step| !step.is_empty())
            })
            .unwrap_or_else(rests),
        // Where it ran, as Recent's row of it said: nothing of what it
        // did is his to act on, and where is what a reopening is of.
        Standing::Ended => {
            let called = |name: &str| realm.called(name).to_owned();
            let ran = crate::recent::note(session, title, &session.named().1, &called);
            Some(ran)
        }
        .filter(|ran| !ran.is_empty())
        .unwrap_or_else(rests),
        _ => rests(),
    }
}

/// How a cell's row says it stands, on its side after how full it is
/// and what it answered: its standing's
/// word, in the standing's role where that says something is wrong. One
/// waiting its turn in the machine's queue says its place in line where
/// another says it is moving, as today's row of it does: how long it
/// waits reads from where it stands, and its page isn't always open.
fn stood(realm: &Realm, cell: &Cell) -> Value {
    let (session, words) = (cell.session, &realm.inputs.words.agents);
    let jobs = realm.known.jobs;
    // Only of one that stands moving for it: one that needs him, or is
    // stuck, says that.
    let waits =
        cell.stands == Standing::Moving && session.stands_wanting_nothing(jobs) == Stands::InLine;
    let queued = (session::place_in_line(jobs, session.id()))
        .filter(|_| waits)
        .map(|place| words.fill("inLine", &[("place", &session::ordinal(place))]));
    let said = queued.unwrap_or_else(|| words.word(cell.stands.id()).to_owned());
    let mut stands = json!({"said": said, "keep": 2});
    if let Some(wrong) = cell.stands.hue().filter(|hue| *hue != "muted") {
        stands["hue"] = json!(wrong);
    }
    stands
}

/// How full a cell's context is, for its row's side to lead with: only
/// at or past four-fifths, where its row may wear the warning for it, since
/// ink with no word can't be read. Said at the highest keep, so it is
/// the last to go from a narrow row. Not of one ended, whose context
/// is gone, nor of one out of reach, whose record is from before.
fn full(realm: &Realm, cell: &Cell) -> Option<Value> {
    if matches!(cell.stands, Standing::Ended | Standing::Unreachable) {
        return None;
    }
    let usage = (cell.session.presence()).and_then(|presence| presence.get("usage"));
    Some(figures::full(usage, &realm.inputs.words.agents))
        .filter(|full| !full.is_empty())
        .map(|full| json!({"said": full, "keep": 4, "hue": "warning"}))
}

/// What a cell spent today, for its row's side to end with: how much,
/// and spend-watch's own figure as the cell's page says its Today, at
/// the lowest keep, so the money is the first to give way on a narrow
/// row and how it stands the last. Where the watch says nothing of the
/// cell, as of one on a machine whose logs it isn't brought, that is
/// the floor its own harness counts of its own calls, "about $6.42+",
/// as its page's Today says it, which the costliest lens orders among
/// the watch's figures by what it is a floor of. A row has no place
/// kept for money: it says an amount only where its page's Today says
/// one, read by the one function (`cell_spend.rs`'s `today`), and ends
/// with nothing wherever that says none, unread or nothing at all, and
/// of a cell that ended.
/// A session only the day's book names is said with no amount to order
/// by, so the costliest lens lists it after every cell with one, and
/// ahead of those of whom nothing is read. The cell's drawer says its
/// Spent Today by the same function, of an ended cell too.
pub fn spent(realm: &Realm, cell: &Cell) -> Option<(f64, Value)> {
    if cell.stands == Standing::Ended {
        return None;
    }
    let inputs = realm.inputs;
    let spend = inputs.spend.as_ref();
    let short = cell_spend::short(spend, cell.session, realm.now_ms, "today");
    let who = cell_spend::Who::of(cell.session);
    let own = cell_spend::Harness::of(cell.session, realm.now_ms);
    let quiet = || realm.quiet(cell.session.id());
    let (said, dollars) = cell_spend::today(spend, inputs.sharing, (who, short), own, quiet)?;
    Some((dollars, json!({"said": said, "keep": 1})))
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
/// (B3QV1X's ruling, 2026-12-14). One this machine only hears of
/// (wants/relayed.rs) is offered no Answer and no Park, as its session's
/// row offers no act that steers it (`standing::acts_afar`): its
/// Answer opened a field for words the node passes on to nobody, and
/// what it asks is picked from on its row in For You.
fn acts(cell: &Cell, old: &Row, starred: bool) -> Vec<Value> {
    let address = cell.session.address();
    let afar = relayed::on(cell.session.presence()).is_some();
    let offered = |id: &str| match (cell.stands, id) {
        (Standing::Ended, _) => matches!(id, "details" | "more"),
        (Standing::Unreachable, _) if REACH.contains(&id) => false,
        (_, "answer" | "park") if afar => false,
        (_, "favourite") => cell.session.at_top().is_none(),
        // Offered only where it would park now and nothing in sight
        // refuses it: one busy parks only once its turn ends, one
        // paused or parked has no turn to end, and one with a want
        // open, whoever it is put to, may be held awake by it
        // (park-workflow's rule of an open prompt), so its Park could
        // only be refused in its own window.
        (_, "park") => cell.stands == Standing::Quiet && cell.session.wants().is_none(),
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
    let name = name_of(realm, address, &old.name);
    let note = held_by(realm, cell)
        .or_else(|| cell_ask::note(realm, cell))
        .unwrap_or_else(|| vec![json!({"said": noted(realm, cell, &old.name)})]);
    let stands = stood(realm, cell);
    // One ended says when it ended, a moment the shell words as Recent
    // did; any other how long it has stood as it does.
    let form = if cell.stands == Standing::Ended {
        Form::Moment
    } else {
        Form::Lasted
    };
    let lasted = since(cell, realm).map(|at| time::at(at, form));
    // An answer he hasn't read comes ahead of how the cell stands, as
    // today's row of it says, wherever the cell is listed: it is his to
    // read. Else how far a
    // talk of his has come, so what he said is seen to have landed.
    // Only of a live cell: one ended that went by the same address
    // answered nothing.
    let waits = Some(()).filter(|()| cell.stands.lives());
    let waits = waits.filter(|()| realm.unread(address).is_none());
    let waits = waits.and_then(|()| realm.waiting(address));
    let answered = (realm.unread(address))
        .filter(|_| cell.stands.lives())
        .map(|_| words.agents.word("answered"))
        .or_else(|| waits.map(|talk| words.talk_stages.word(&talk.stage)))
        .map(|said| json!({"said": said, "keep": 3}));
    let side: Vec<Value> = (full(realm, cell).into_iter())
        .chain(answered)
        .chain(std::iter::once(stands))
        .chain(lasted)
        .chain(spent(realm, cell).map(|(_, said)| said))
        .collect();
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
        "note": note,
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
    let copied = match quest(session) {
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
        row["held"]["quest"] = json!(quest(session));
    }
    row
}

/// `cells` in the one order every list of cells keeps: by standing, then
/// those that need Joel or are stuck the longest so first, and the rest
/// the newest so first, a cell that says no time last of its standing.
pub fn in_order(cells: &mut [&Cell<'_>], realm: &Realm) {
    cells.sort_by_cached_key(|cell| {
        let at = since(cell, realm);
        let waits = matches!(cell.stands, Standing::Needs | Standing::Stuck);
        let ranked = at.map_or(i64::MAX, |at| if waits { at } else { -at });
        (cell.stands, ranked)
    });
}
