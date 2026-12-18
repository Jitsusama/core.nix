//! What a session's drawer says, made ready as the launcher's
//! SessionDrawer.js once made it, so its first screen holds what matters:
//! a glance of six facts at most, in VKCF3Z's order (2b03e43c), and the
//! rest folded under z a. The drawer shows only whole facts, so a long
//! one ahead of the rest left the title and "13 more" alone on every
//! session (Joel, 2026-11-07: "the agents side panel generally just shows
//! its title. i have to ctrl-w h into it and then scroll a ton of lines
//! before i see any more details"), and fourteen of them made a glance
//! no one could take in at once.
//!
//! It's a record of its own, `drawer:agents:<address>`, never part of a
//! row, since its figures move every turn: the shell watches it by key
//! only while it's shown. Its times go out as `{at, as}`, worded by the
//! shell, so a drawer left open doesn't change each minute.
//!
//! Long because its cases are over half of it: each place in the glance
//! and the fold is held to one, and every fact is made in one pass that
//! splitting would leave two files reading the same session.

use serde_json::{Value, json};

use crate::cell_spend;
use crate::clock;
use crate::figures;
use crate::row::Words;
use crate::session::{Session, is_set};
use crate::wants;

/// The longest thing a step is on that's said beside its tool: anything
/// longer is a command or a path the harness has already cut short.
const SHORT: usize = 24;
const ELLIPSIS: char = '\u{2026}';
const DOT: &str = " \u{b7} ";
/// The most letters of a pinned line that are said: what the harness
/// holds a presence's line to.
const LINE: usize = 200;

/// The most lines an ask may be written on and still be said only in
/// the fact above it, where that fact holds its every word: two read
/// on one line as two sentences do. Any break made an ask one at
/// length, so "Done.\nPush?" beside its own fold gave up five places
/// of its glance and folded an unread answer of a talk for the same
/// two sentences as its prose (two readers of a council, 2026-12-11).
/// The count is of lines that draw something, so two paragraphs of
/// one line each are said above too, their blank line dropped. Three
/// lines or more are a list or paragraphs whose shape is part of the
/// ask, and so are two where either opens with an indent or a list's
/// mark (`shaped`).
const SAID_ABOVE: usize = 2;

/// The key a session's drawer goes by.
pub fn key(address: &str) -> String {
    format!("drawer:agents:{address}")
}

/// Its glance, six places at most, each taking the first of its facts
/// that says something, in VKCF3Z's order (2b03e43c, 2026-11-14): what
/// it needs Joel for, else what it's doing, since a waiting session's
/// step would only say so again; what it waits on; what it landed
/// last, else its last turn; what it spent, its councils and fleets on
/// that line; how full its context is; then its sessions, for an
/// orchestration, or its host where it isn't here. One with neither
/// stops at five, nothing moving up.
///
/// Where it stands leads, in its own words (Y2YBTS, 2026-12-10): Joel
/// typed "where are we at?" 453 times in 12,166 lines of his own
/// (TCX6YP's count), while each session's three pinned lines, said into
/// its presence, were read by nothing here. So what it says it does now
/// stands for its step, a tool's name; what it says it waits on has the
/// place after; and what it landed last takes its last turn's place,
/// which is folded then: a turn's seconds and tokens say how the
/// machine ran, not what was done. Six places still. What its quest is
/// about is the drawer's prose under them rather than a fact (VKCF3Z,
/// 2026-11-14, a2101591): it runs to 47 to 282 letters in each of Joel's
/// 202 drawers that day, which as the ruling's second fact wrapped past
/// the first screen of a 288-pixel drawer, hiding every figure after it.
///
/// One asking him at length keeps what it needs him for alone, and
/// the rest lead its fold in this order: its ask is its prose under
/// the glance, and under six facts its first line stood below the
/// drawer's foot, so he opened a session that had asked for him and
/// read everything but what it asked ("You needed me for somtehing?",
/// 2026-12-11; laid on a nested niri, the ask's first line at 444.5
/// under a foot at 426). Where its want says no line, so nothing says
/// what it needs him for, the first place gives way with the rest:
/// kept, it held what the session does, alone over the ask and under
/// a rule that says only what it needs him for stands there (a
/// council, 2026-12-11).
const GLANCE: [&[&str]; 6] = [
    &["wants", "now", "step"],
    &["waits-on"],
    &["last-landing", "last-turn"],
    &["spent"],
    &["context"],
    &["under", "host"],
];

/// Its fold under z a, in order: its figures that move least and its
/// wiring (VKCF3Z, 2b03e43c), then every fact its glance once held, so
/// none is lost, what its quest is about last where what it stands for
/// at the top or what it is for is its prose. What it says it does is in neither where it
/// needs him. Its last turn leads them where its last landing took its
/// place; then the step that gave way, to what it says it does or to
/// what it needs Joel for, which is measured where its words may be
/// hours old, and the landing it recorded where its own words took that
/// place, with when, so its ref is never lost (two councils, 2026-12-10
/// and 2026-12-11). Before them all go the places of its glance that an
/// ask at length took (`GLANCE`), in the glance's order, the landing it
/// recorded straight after its own words of one: both are named Last
/// Landing, and four bits apart in one list nothing said which was
/// which (a council, 2026-12-11). So with the step that was measured,
/// straight after what it says it does where that gave way too: both
/// are named Doing, and with no line of what it needs him for they
/// stood up to eight bits apart (a council, 2026-12-11). And before
/// those, a talk of Joel's with it (`talked`).
const FOLD: [&str; 16] = [
    "last-turn",
    "step-measured",
    "landing-recorded",
    "model",
    "turns",
    "tokens",
    "cache",
    "session",
    "rebuilt",
    "hears",
    "budget",
    "task",
    "own",
    "host",
    "machine",
    "works",
];

/// A fact by the id its name is said by, as the drawer gives it.
type Told = (String, Value);

/// What a drawer is made from beyond the session's own record, each as
/// its source tells of it.
pub struct Known<'a> {
    /// The titles of what a quest waits on Joel for, in the order For You
    /// says them, by the quest's id (the to-do daemon's).
    pub needs: &'a dyn Fn(&str) -> Vec<String>,
    /// Spend-watch's collection, or none before it's written.
    pub spend: Option<&'a Value>,
    /// Spend-watch's budgets, or none before they're written.
    pub budgets: Option<&'a Value>,
    /// Whether the screen is shared, so no amount is said.
    pub sharing: bool,
    /// Today's date where Joel is, as the harness dates a session's usage.
    pub today: &'a str,
    /// Now, in milliseconds since 1970: what a span its own harness
    /// counts is weighed at (`own_cost.rs`).
    pub now_ms: i64,
    /// Whether the session pi calls an id is one the spend watch is
    /// trusted to have left out for having spent nothing
    /// (`cell_spend.rs`'s `quiet`).
    pub quiet: &'a dyn Fn(&str) -> bool,
}

/// What a step is, from the record's `stepDetail`: "thinking", or a tool
/// and what it's on, a file by its name alone.
pub fn step(detail: Option<&Value>) -> String {
    let kind = detail
        .and_then(|detail| detail.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if kind != "tool" {
        return kind.to_owned();
    }
    let said = |field| {
        detail
            .and_then(|detail| detail.get(field))
            .and_then(Value::as_str)
            .unwrap_or("")
    };
    let on = said("detail");
    let whole = !on.is_empty() && !on.ends_with(ELLIPSIS);
    let file = if whole && (on.starts_with('/') || on.starts_with('~')) {
        on.rsplit('/').next().unwrap_or("")
    } else {
        ""
    };
    let what = if !file.is_empty() {
        file
    } else if whole && on.chars().count() <= SHORT {
        on
    } else {
        ""
    };
    joined(&[said("name"), what], " ")
}

/// What its quest is about, from the record's `worksOn`, which leads with
/// the quest's title, the drawer's own title already, then its summary.
pub fn about<'a>(works: &'a str, titles: &[&str]) -> &'a str {
    titles
        .iter()
        .filter(|title| !title.is_empty())
        .find_map(|title| works.strip_prefix(&format!("{title}: ")))
        .unwrap_or(works)
}

/// Parts said one after another, those saying nothing left out.
fn joined(parts: &[&str], between: &str) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(between)
}

/// A field of a record as words, or none.
fn text<'a>(record: Option<&'a Value>, path: &str) -> &'a str {
    record
        .and_then(|record| record.pointer(path))
        .and_then(Value::as_str)
        .unwrap_or("")
}

/// What it needs Joel for, as one line: its want's line, then as many
/// of its quest's to-dos that say anything, in their order and a dot
/// between them, as leave the whole line within `LINE` letters, the
/// count of the rest included: "2 more", or "3 to-dos" where none of
/// them was said. What leads, its want or else its first to-do, is
/// said whatever its length, cut to `LINE` as it is already, so a line
/// that names no to-do after it runs past `LINE` by its count's words
/// and no further. Each to-do was held to a line and their number to
/// nothing, so the glance's first fact ran as long as its quest had
/// to-dos; then the to-dos said were held to `LINE` and the count was
/// put after them, past it (councils, 2026-12-11).
///
/// The most to-dos that fit are named, sought from the most down,
/// since naming the last drops the count's words: every one can fit
/// where one fewer with its count doesn't. The most that can ever fit
/// is where the seeking starts, each to-do named after what leads
/// adding a dot and a letter at least, so the lines tried are held to
/// that many however many to-dos a quest has. Only that trying is
/// bounded: it grew with the square of their number, and each to-do is
/// still put on one line and read once for every drawer (councils,
/// 2026-12-11).
fn needed(want: &str, to_dos: &[String], words: &Words) -> String {
    sought(want, to_dos, words).0
}

/// What `needed` says and how many lines it tried for it, the count
/// apart so a case can hold it: a bound set higher, or none, says the
/// same words and only tries more lines, and a case that held the
/// bound's arithmetic alone passed with the seeking unbounded again
/// (a council, 2026-12-11).
fn sought(want: &str, to_dos: &[String], words: &Words) -> (String, usize) {
    let to_dos: Vec<&str> = to_dos
        .iter()
        .map(String::as_str)
        .filter(|to_do| !to_do.is_empty())
        .collect();
    let asked: Vec<&str> = [want].into_iter().filter(|want| !want.is_empty()).collect();
    // The fewest to-dos it names: the first, where no want leads.
    let least = usize::from(asked.is_empty()).min(to_dos.len());
    let naming = |named: usize| {
        let said: Vec<&str> = asked
            .iter()
            .chain(to_dos.iter().take(named))
            .copied()
            .collect();
        let more = match (to_dos.len() - named, named) {
            (0, _) => String::new(),
            (count, 0) => {
                let word = if count == 1 { "toDo" } else { "toDos" };
                words.agents.fill(word, &[("count", &count.to_string())])
            }
            (count, _) => words
                .agents
                .fill("moreToDos", &[("count", &count.to_string())]),
        };
        joined(&[&joined(&said, DOT), &more], DOT)
    };
    let mut tried = 0;
    let said = (least..=most_named(to_dos.len(), least))
        .rev()
        .map(|named| {
            tried += 1;
            (named, naming(named))
        })
        .find(|(named, said)| *named == least || said.chars().count() <= LINE)
        .map_or_else(String::new, |(_, said)| said);
    (said, tried)
}

/// The most to-dos one line could ever name, of `count` and after
/// `least` that are named whatever their length: each one more adds a
/// dot and a letter at least. It is the bound on the lines `sought`
/// tries.
fn most_named(count: usize, least: usize) -> usize {
    count.min(least + LINE / (DOT.chars().count() + 1))
}

/// The budget a session drew on last and how it stands, as its Budget
/// says it: "Your AI proxy token · $24,349 of $40,000". None when the
/// budgets don't name the session or the budget it names.
fn budget(budgets: Option<&Value>, session: &str) -> String {
    let Some(budgets) = budgets else {
        return String::new();
    };
    let name = text(budgets.get("sessions"), &format!("/{session}"));
    if name.is_empty() {
        return String::new();
    }
    budgets
        .get("budgets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|budget| budget.get("name").and_then(Value::as_str) == Some(name))
        .map(|budget| {
            joined(
                &[
                    text(Some(budget), "/label"),
                    text(Some(budget), "/standing"),
                ],
                DOT,
            )
        })
        .unwrap_or_default()
}

/// What it landed last, newest by when of those that say anything:
/// what and its ref, each an item the drawer keeps whole on its line,
/// and when. Each is put on one line and cut as a pinned line is,
/// since the same presence says them. One recorded with no words has
/// nothing to say, so it is never the one read: read as the newest, it
/// hid a landing with words under it, and an older line of the
/// session's own led over that one (a council, 2026-12-11).
///
/// Newest is by the time each reads as (`clock::ms_of`), the one the
/// drawer then says and weighs its own line by, and never by its `at`
/// as text: one with an offset, or with words no time reads from,
/// sorted over a later landing and hid it (a council, 2026-12-11).
/// One that reads as no time gives way to any that reads as one, and
/// of those at one time, or all at none, the one listed first is it,
/// since the harness keeps a session's landings newest first (its
/// landings.ts puts each new one ahead of the rest, and reads them
/// back sorted so): the last listed was taken, the oldest of them (a
/// council, 2026-12-11). That order is the harness's source as read on
/// 2026-12-11 and no check here holds it, the harness being no input
/// of this tree: were it to list oldest first, landings at one time,
/// or all at none, would say the oldest and nothing would fail.
fn landed(presence: Option<&Value>) -> Option<(Vec<String>, Option<i64>)> {
    let landings = presence?.get("landings")?.as_array()?;
    let items = |one: &Value| -> Vec<String> {
        [text(Some(one), "/what"), text(Some(one), "/ref")]
            .into_iter()
            .map(one_line)
            .filter(|item| !item.is_empty())
            .collect()
    };
    landings
        .iter()
        .map(|one| (one.get("at").and_then(clock::ms_of), items(one)))
        .filter(|(_, items)| !items.is_empty())
        // From the last listed, since of equals the last met is kept.
        .rev()
        .max_by_key(|(at, _)| *at)
        .map(|(at, items)| (items, at))
}

/// One of the three lines it keeps pinned above its input, as the
/// harness says them into its presence (`strip`: `landed`, `now` and
/// `waitingOn`, each `{text, at}`: its words on one line of `LINE`
/// letters at most, and when it said them, a time as text), or none
/// where it says no such line. Its words are put on one line and cut
/// again here, since a presence says whatever its writer does, and a
/// line with a break in it or of any length took the glance from the
/// figures after it (a council, 2026-12-10).
pub(crate) fn line(presence: Option<&Value>, part: &str) -> Option<(String, Option<i64>)> {
    let line = presence?.get("strip")?.get(part)?;
    let said = one_line(text(Some(line), "/text"));
    (!said.is_empty()).then(|| (said, line.get("at").and_then(clock::ms_of)))
}

/// `said` on one line as the kit holds words from outside to one: each
/// run of spaces and breaks one space, and nothing in it that the kit
/// keeps from a terminal, a control, a mark that turns text round or a
/// letter that draws nothing; then cut to `LINE` letters with the mark
/// of a cut. A line of unseen letters alone was said and drew nothing,
/// and one that turns text round bent what the drawer drew after it (a
/// council, 2026-12-11).
pub(crate) fn one_line(said: &str) -> String {
    let whole = terminal_kit::layout::spaced(said);
    if whole.chars().count() <= LINE {
        return whole;
    }
    let kept: String = whole.chars().take(LINE).collect();
    format!("{}{ELLIPSIS}", kept.trim_end())
}

/// What a want asks as a drawer and its row say it, on one line: its
/// line as every reader here is served it (`wants::line`), and where
/// that line is held back, the launcher's words that it asks
/// something they can't show. A held line was said as none, so the
/// drawer named only its quest's to-dos and the row what its session
/// works on, where the ask stands on every other row that needs him
/// (a council, 2026-12-11).
///
/// The row asks here too, so its note is held to one line as the
/// drawer's is: it took the line's letters as written, and a mark
/// in one that turns text round bent the daemon's own words beside
/// it on the row, which machine and under whom (the same council).
///
/// Those words are said only where nothing of the ask is served. A
/// want whose line is held but whose whole ask is words has that ask
/// in its record and in the drawer's prose, and the row and the
/// drawer's first fact said over it that it can't be shown (three
/// readers of a later council, 2026-12-11). So its whole ask is said
/// then, on one line as a line is; never a secret ask's, whose whole
/// ask no reader here draws (`asked`). With what is said comes
/// whether it is the launcher's words and none of the session's, so
/// a reader that serves the ask apart serves none then (`row.rs`).
///
/// A row has nothing `under` it, where a drawer has the whole ask as
/// its prose, so a row says the whole ask wherever the line draws
/// nothing, held or not: a want that said no line, or one of unseen
/// letters, beside an ask in words noted what its session works on,
/// the yes read as asked about that work (two readers of a council,
/// 2026-12-11). The same where nothing of an ask is served and no
/// line was held, a payload as the whole ask of a want with no line:
/// the launcher's words, not the work. A drawer whose want says no
/// line keeps no place of its glance for an ask in words, which is
/// its prose. Where nothing of that ask is served it has no prose to
/// be, so the drawer says the launcher's words as its row does: the
/// row said an ask couldn't be shown over a drawer that said nothing
/// of any ask, its prose what its quest is about (four readers of a
/// council, 2026-12-11). So for a secret asked for with no line,
/// whatever its ask is written as and where none is written at all:
/// none of it is ever drawn, so it is withheld by its kind where a
/// payload is by its shape. A secret's ask in words left the drawer
/// saying nothing of any ask (four readers of the council after),
/// and so did one with no ask written, the drawer being the one
/// place that says such a session waits (two readers of the next).
///
/// A drawer says these words of any want, with no sorting by whose it
/// is, where a row is asked only of a want that is Joel's: a secret
/// asked for, an action he can't do yet and a look that only shows
/// have a row that notes the work over a drawer that says an ask
/// can't be shown. The drawer is the one place that says what such a
/// session waits for (`joels::asks_joel`).
///
/// Which fall is taken is asked of the texts as they are drawn, each
/// put on one line first: an ask of unseen letters is not blank as
/// it is written, and beside a held line it was the launcher's words
/// only because of that order, which no case held (the same council).
pub(crate) fn wanted(wants: &Value, words: &Words, under: Under) -> (String, bool) {
    let read = wants::weighed(wants);
    let line = one_line(read.line);
    if !line.is_empty() {
        return (line, false);
    }
    let secret = crate::joels::asks_a_secret(wants);
    let whole = one_line(read.whole);
    if !whole.is_empty() && !secret {
        let above = read.held || under == Under::Nothing;
        (if above { whole } else { String::new() }, false)
    } else if read.withheld || secret {
        (words.agents.word("askHeld").to_owned(), true)
    } else {
        (String::new(), false)
    }
}

/// What a reader of `wanted` draws under what it is told: a drawer
/// the whole ask as its prose, a row nothing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Under {
    Prose,
    Nothing,
}

/// A fact before it's named: the id its place is known by, the thing
/// whose name it's said under, what it says, when that was said where
/// it's told, and whether it's a sentence, set as words under its name.
struct Fact {
    id: &'static str,
    named: &'static str,
    value: String,
    at: Option<i64>,
    words: bool,
}

impl Fact {
    /// A value with no time of its own, named by its own id.
    fn plain(id: &'static str, value: String) -> Self {
        Self {
            id,
            named: id,
            value,
            at: None,
            words: false,
        }
    }

    /// One of its own lines, a sentence said at a time, under `named`.
    fn said(id: &'static str, named: &'static str, line: Option<(String, Option<i64>)>) -> Self {
        let (value, at) = line.unwrap_or_default();
        Self {
            id,
            named,
            value,
            at,
            words: true,
        }
    }
}

/// What it landed last: in its own words, where it has said them no
/// earlier than the newest landing it recorded, since the line it pins
/// names the change and what it's for; else that landing, its title and
/// its ref, so a line left naming the change before never hides one
/// landed since. A line with no time it can be placed by gives way to a
/// landing that has one, and is said where none does or none was
/// recorded. A landing recorded with no words has nothing to say in its
/// place and is passed over (`landed`), so where every one is so its
/// own words are said, however old. Beside it, the landing it recorded
/// where its own words took the place, with when, for the fold, or
/// nothing to say there.
fn landed_last(presence: Option<&Value>) -> [Fact; 2] {
    let (items, at) = landed(presence).unwrap_or_default();
    let recorded = |id| Fact {
        named: "last-landing",
        at,
        ..Fact::plain(id, items.join(DOT))
    };
    match line(presence, "landed") {
        Some(said) if said.1 >= at => [
            Fact::said("last-landing", "last-landing", Some(said)),
            recorded("landing-recorded"),
        ],
        _ => [
            recorded("last-landing"),
            Fact::plain("landing-recorded", String::new()),
        ],
    }
}

/// What it landed last and when, as its drawer's first such fact says
/// it (`landed_last`), for a cell's row to note; none where it has
/// landed nothing it can say.
pub(crate) fn last_landed(presence: Option<&Value>) -> Option<(String, Option<i64>)> {
    let [last, _] = landed_last(presence);
    (!last.value.is_empty()).then_some((last.value, last.at))
}

/// Its address, where it works and since when it's run are the eyebrow
/// over its title, "8IDU4E · core.nix · since 21:52" (VKCF3Z,
/// 2026-11-06), given way by whole items from its end, as the held foot
/// gives its position way whole: when it started goes first, then where
/// it works, and its address never (VKCF3Z, 2026-11-07: "since 0…" tells
/// nothing). How it stands is its row's, on the same line, so none is
/// said again. Then its facts, each as a name and a value, its glance's
/// (`GLANCE`) and the rest folded (`FOLD`). Nothing it hasn't said is
/// guessed, and no amount is said while the screen is shared.
///
/// Under them its prose. Where it needs him and says more than its one
/// line, that is the whole of what it asks (`asked`), since any surface
/// he is in answers a question in full (Joel, 2026-11-24), where its
/// drawer said only the line, 120 letters at most of a reply that may
/// run to paragraphs; he has opened a session that asked for him and
/// had to ask it what for ("You needed me for somtehing?",
/// 2026-12-11). Five lines at rest and
/// the rest under z a, as any prose not one line by contract; what its
/// quest is about is folded then, and what it is for and what one at
/// the top stands for wait unsaid until it has been answered. With no
/// ask at length, what it is for is its prose where its record says a
/// mission, but for one at the top, whose sentence of what it stands
/// for keeps its place and has no fold to go to: its row alone says
/// what that one is for.
pub fn drawer(session: Session, orchestrates: bool, words: &Words, known: &Known) -> Value {
    let presence = session.presence();
    let (title, folder) = session.named();
    let usage = presence.and_then(|presence| presence.get("usage"));
    let mut told = first(session, orchestrates, words, known);
    for figure in figures::figures(usage, known.today, &words.agents, &|id| id.to_owned()) {
        let mut said = json!({"label": words.names.word(&figure.label), "value": figure.value});
        if let Some(stroke) = figure.stroke {
            said["figure"] = json!({"shape": "stroke", "values": [stroke.value],
                "warn": stroke.warn});
        }
        told.push((figure.label, said));
    }
    told.extend(last(session, &title, words, known));
    told.extend(hears(session, words));
    let asks = asked(presence);
    // What its glance holds, and what gave way to an ask at length,
    // which leads its fold so none is lost: every place but what it
    // needs him for, and that one too where it says no such thing.
    let kept = if asks.is_empty() {
        GLANCE.len()
    } else {
        usize::from(told.iter().any(|(id, _)| id == "wants"))
    };
    let (glance, under) = GLANCE.split_at(kept);
    let mut placed = |places: &[&[&str]]| -> Vec<Value> {
        places
            .iter()
            .filter_map(|place| place.iter().find_map(|id| taken(&mut told, id)))
            .collect()
    };
    let facts = placed(glance);
    let gave_way = placed(&given_way(under));
    // Its prose: the whole of what it asks him where it asks more than
    // its line, cut by the shell to its lines at rest; else what it
    // stands for at the top; else what it is for (`mission::purpose`),
    // its own line where its quest's is every session's of it, what
    // the quest is about folded then; else what its quest is about.
    // What it is for and what its quest is about are drawn whole,
    // since z a opens the fold rather than reading on (VKCF3Z,
    // e3bb38e5); what runs past the card is its more line's.
    let stands_for = session.stands_for();
    let purpose = crate::mission::purpose(session);
    let for_itself = asks.is_empty() && stands_for.is_empty() && !purpose.is_empty();
    let prose = if asks.is_empty() && stands_for.is_empty() && !for_itself {
        taken(&mut told, "works")
    } else {
        None
    };
    let body = match &prose {
        _ if !asks.is_empty() => asks.as_str(),
        _ if for_itself => purpose.as_str(),
        Some(about) => text(Some(about), "/value"),
        None => stands_for,
    };
    let nerd: Vec<Value> = gave_way
        .into_iter()
        .chain(FOLD.iter().filter_map(|id| taken(&mut told, id)))
        .map(folded)
        .collect();
    let address = session.address();
    let mut drawn = json!({
        "key": key(address),
        "kind": "drawer",
        "drawer": {
            "title": title,
            "eyebrow": eyebrow(session, &folder),
            "facts": facts,
            "body": body
        }
    });
    if prose.is_some() || for_itself {
        drawn["drawer"]["prose"] = json!(true);
        drawn["drawer"]["whole"] = json!(true);
    } else if !asks.is_empty() {
        // Its ask is cut to its lines at rest, so it isn't `whole`.
        drawn["drawer"]["prose"] = json!(true);
    }
    // Its title is whole for as long as its presence carries a want,
    // whatever is under it and whoever the want is for: its name is how
    // Joel tells which session it is, and the fact under it says any
    // want's line with no sorting by whose it is, so an action he can't
    // do yet, or a want that says no line, keeps its name whole too.
    // Only one asking at length had it, so one asking in a line with
    // nothing said of its quest, or standing at the top, lost its
    // name's end to a mark (councils, 2026-12-11).
    if presence
        .and_then(|presence| presence.get("wants"))
        .is_some_and(is_set)
    {
        drawn["drawer"]["wholeTitle"] = json!(true);
    }
    if !nerd.is_empty() {
        drawn["drawer"]["nerd"] = Value::Array(nerd);
    }
    drawn
}

/// Whether a drawer's card is of one asking him at length: its prose
/// is its ask, cut to its lines at rest, so it alone is prose that
/// isn't whole (`drawer`).
pub(crate) fn at_length(card: &Value) -> bool {
    card["prose"] == json!(true) && card["whole"] != json!(true)
}

/// The places of its glance that gave way to an ask at length, as
/// they lead its fold: the landing it recorded has a place straight
/// after the one its own words of a landing hold, and the step that
/// was measured one straight after what it says it does.
fn given_way(under: &[&'static [&'static str]]) -> Vec<&'static [&'static str]> {
    const RECORDED: &[&str] = &["landing-recorded"];
    const MEASURED: &[&str] = &["step-measured"];
    under
        .iter()
        .flat_map(|place| {
            let after = if place.contains(&"last-landing") {
                Some(RECORDED)
            } else if place.contains(&"now") {
                Some(MEASURED)
            } else {
                None
            };
            std::iter::once(*place).chain(after)
        })
        .collect()
}

/// A talk of Joel's with it put on its drawer, what he asked and what
/// it answered or how that goes: ahead of its glance, where he reads
/// them first. Where it asks him at length they lead its fold as bits
/// instead, ahead of what gave way: put over its glance all the same,
/// two sentences as long as the session made them stood between what
/// it needs him for and its ask, which is what the glance gave way to
/// end. An answer has Talks to be read in as well; the whole of what a
/// session asks has only this drawer (a council, 2026-12-11). A talk
/// still on its way is folded the same: its row says how it went, and
/// what he asked is his own sentence at any length.
///
/// Which it is, the drawer says: one asking at length is the one whose
/// prose isn't whole (`drawer`), so the glance that gave way and the
/// talk that leads its fold can't come apart, where this worked the
/// ask out again from a session it was handed. And each bit is put on
/// one line as every other word of a session's in the fold is: the
/// shell lays a folded bit as an identifier and counts its lines
/// without its breaks, and opens the fold by its first bit's height,
/// so a talk as it came could take every line of the ask at rest
/// (a council, 2026-12-11).
///
/// A glance that leads with an answer he hasn't read says which
/// (`reads`, the talk of `unread`), and a fold that takes it says
/// none: the shell counts a drawer kept on its row as his reading only
/// of what the drawer names, so one whose answer is under its fold is
/// no reading of it, and one that comes to lead with it under a
/// cursor that never left is read from then. The daemon worked that
/// out for itself from the session, apart from what was drawn, and
/// refused the Talk's reading with the stay's (a second council,
/// 2026-12-11).
pub fn talked(drawn: &mut Value, talk: Vec<Value>, unread: Option<&str>) {
    if talk.is_empty() {
        return;
    }
    let card = &mut drawn["drawer"];
    if !at_length(card) {
        if let Some(facts) = card["facts"].as_array_mut() {
            facts.splice(0..0, talk);
            if let Some(unread) = unread {
                card["reads"] = json!(unread);
            }
        }
        return;
    }
    let bits = talk.into_iter().map(|mut fact| {
        if let Some(said) = fact["value"].as_str().map(one_line) {
            fact["value"] = json!(said);
        }
        folded(fact)
    });
    if let Some(nerd) = card["nerd"].as_array_mut() {
        nerd.splice(0..0, bits);
    } else {
        card["nerd"] = Value::Array(bits.collect());
    }
}

/// The whole of what it asks Joel, where its want says more than its one
/// line (`wants::Weighed::whole`), its paragraphs kept: each line as the kit
/// draws words from outside, nothing in it that redraws a screen or
/// turns text round, no blank at a line's end, no blank line at either
/// end of it all and never two together, so its first line keeps its
/// indent as For You's reading does and a run of blank lines can't
/// stand for its five lines at rest. "" where it asks nothing more
/// than what is said above it (`wanted`), its line or, that held
/// back, the ask itself on one line: only an ask of one line or two
/// that the fact above holds whole (`SAID_ABOVE`), the two read as
/// the drawer puts words on one line, so one that differs from it by
/// a space or a letter unseen is said once (a council, 2026-12-11).
/// What is above is
/// read as it is said there, cut where it is past a line's letters:
/// read uncut, a line past them beside the same words on two lines
/// was said to its cut and its tail drawn nowhere (the same
/// council's later round).
///
/// One written on three lines or more keeps them here, whichever is
/// said above: with every break read as a space, a short ask's list
/// and paragraphs were folded into the fact above and drawn nowhere.
/// That was mended first only where the line is held (three readers
/// of that round), and the same list beside its own fold as a line,
/// which is what the harness writes, still lost them (two readers
/// of the round after). Its words are then said twice, on one line
/// above and as written here: the shape of an ask is part of it, and
/// the fold above is the glance. One of two lines that the fact
/// above holds whole is said there alone (`SAID_ABOVE`), unless
/// either line opens with an indent or a list's mark: two items of a
/// list, or a command set under its question, ran into one line and
/// then into the quest's to-dos after it (two readers of a council,
/// 2026-12-11).
///
/// A line past a line's letters is drawn here whole, since the fact
/// above says it only to its cut. Where it is all its want asks, the
/// same words as line and ask or no ask beside it, it is its own
/// whole ask (a reader of that round); so where the ask beside it
/// draws nothing or is held back, which is asked of the ask as it is
/// drawn: asked of it as written, an ask of unseen letters kept the
/// line's tail from being drawn anywhere (two readers of the round
/// after). Beside an ask in other words it stands after that ask, a
/// blank line between: the ask alone left the line's tail in no part
/// of the drawer (a reader of the same round), and the line ahead of
/// the ask took the prose's five lines at rest with words the fact
/// above had said, the ask itself under the fold (four readers of
/// the council after). Where the ask holds the line's words itself
/// it stands alone, the line read less a cut's mark at its end: a
/// line that is its ask's own start, cut with a mark, was laid
/// beside the ask it was cut from (three readers of that council).
///
/// Nothing of a secret asked for: its whole ask is no words of its
/// session's but what the node reads to release it, the item it
/// names and the command it's for, which was this drawer's prose, a
/// shared screen included, where one led a presence (a council,
/// 2026-12-11). Its line stays at its cut in the fact above. Drawn
/// whole here for the sake of its tail, a line that led with words
/// and named the item past the cut put the item in the prose, and
/// nothing but a payload's shape kept it out (three readers of a
/// later council); its tail is drawn nowhere, which a line the
/// harness writes never has. A whole ask that is a payload under any
/// other kind is none already (`wants::Weighed::whole`).
///
/// A line that draws nothing, braille's blank or a filler alone on it
/// or among its spaces, is a blank line as one of spaces is, or five
/// of them stood for its five lines at rest. So is one of soft
/// hyphens, which draw only where a line breaks at one: the kit's
/// `spaced` keeps no word that takes no cell.
fn asked(presence: Option<&Value>) -> String {
    use terminal_kit::layout::spaced;
    let Some(wants) = presence.and_then(|presence| presence.get("wants")) else {
        return String::new();
    };
    if crate::joels::asks_a_secret(wants) {
        return String::new();
    }
    let read = wants::weighed(wants);
    let above = one_line(if read.held { read.whole } else { read.line });
    // The fact above says a line only to its cut. A held line is read
    // as none (`wants::weighed`), so there is none of it to lay here.
    let cut = above != spaced(read.line);
    let line = if cut { laid(read.line) } else { String::new() };
    let ask = laid(read.whole);
    if ask.is_empty() {
        return line;
    }
    let folded = spaced(&ask);
    if line.is_empty() {
        let said_above = folded == above && sentences(&ask);
        return if said_above { String::new() } else { ask };
    }
    let uncut = spaced(read.line);
    if folded.contains(uncut.trim_end_matches([ELLIPSIS, '.', ' '])) {
        ask
    } else {
        format!("{ask}\n\n{line}")
    }
}

/// Whether an ask as laid reads as sentences do on one line: on no
/// more lines than are said above, and where on two, neither opening
/// with an indent or a list's mark.
fn sentences(ask: &str) -> bool {
    let lines: Vec<&str> = ask.lines().filter(|line| !line.is_empty()).collect();
    lines.len() <= 1 || (lines.len() <= SAID_ABOVE && !lines.iter().any(|line| shaped(line)))
}

/// Whether a line opens as part of a shape: with an indent, a bullet
/// or a number and its stop, a space after either.
fn shaped(line: &str) -> bool {
    let open = line.trim_start();
    let numbered = open.trim_start_matches(|letter: char| letter.is_ascii_digit());
    let marked = |rest: &str, marks: &[char]| {
        rest.strip_prefix(marks)
            .is_some_and(|after| after.starts_with(' '))
    };
    open.len() != line.len()
        || marked(open, &['-', '*', '+', '\u{2022}'])
        || (numbered.len() != open.len() && marked(numbered, &['.', ')']))
}

/// A text of a want's as the drawer's prose lays it: each line as the
/// kit draws words from outside, one that draws nothing blank, no
/// blank at a line's end, no blank line at either end of it all and
/// never two together.
fn laid(text: &str) -> String {
    let drawn = terminal_kit::layout::drawn(text);
    let mut lines: Vec<&str> = drawn
        .lines()
        .map(|line| {
            if terminal_kit::layout::spaced(line).is_empty() {
                ""
            } else {
                line.trim_end()
            }
        })
        .collect();
    lines.dedup_by(|next, last| next.is_empty() && last.is_empty());
    lines.join("\n").trim_matches('\n').to_owned()
}

/// The fact `id` names, taken from those told, or none where none said it.
fn taken(told: &mut Vec<Told>, id: &str) -> Option<Value> {
    let at = told.iter().position(|(one, _)| one == id)?;
    Some(told.remove(at).1)
}

/// A fact as the fold says it: its name and its value, since a folded
/// bit draws nothing beside its value and runs as long as it is, and
/// when, where it says so: the landing it recorded, whose record alone
/// knows it, a place of its glance that gave way and a talk's answer.
/// The shell sets a folded bit's time in its value.
fn folded(mut fact: Value) -> Value {
    if let Some(fact) = fact.as_object_mut() {
        fact.retain(|field, _| matches!(field.as_str(), "label" | "value" | "at"));
    }
    fact
}

/// Its wiring, folded under z a rather than in the glance (VKCF3Z,
/// 2026-11-13): the groups it hears beside its own address, as the node
/// says them.
fn hears(session: Session, words: &Words) -> Option<Told> {
    let hears: Vec<&str> = session
        .presence()
        .and_then(|presence| presence.get("groups"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if hears.is_empty() {
        return None;
    }
    let said = json!({"label": words.names.word("hears"), "value": hears.join(", ")});
    Some(("hears".to_owned(), said))
}

/// What it's doing, in its own words and its step; what it waits on;
/// what it needs Joel for, its want then its quest's to-dos; what it
/// landed last, with when; what it's spent
/// today (an orchestrator's whole orchestration, then its own and its
/// sessions'), its own carrying its hours as Graph's spark; and the
/// budget it drew on last.
fn first(session: Session, orchestrates: bool, words: &Words, known: &Known) -> Vec<Told> {
    let presence = session.presence();
    let said = |path| text(presence, path);
    let id = said("/session");
    // The quest it has loaded, read as everything else reads it.
    let quest = session.quest();
    let needs = if quest.is_empty() {
        Vec::new()
    } else {
        (known.needs)(quest)
    };
    let collection = known.spend.filter(|_| !known.sharing);
    // Its runs are said by its id alone, its own amount by its quest
    // where the watch's book by quest names that (`cell_spend.rs`).
    let runs_short = cell_spend::began_today(session, known.today);
    let short = cell_spend::short_today(known.spend, session, known.today);
    let family = collection
        .and_then(|collection| collection.get("families"))
        .and_then(|families| families.get(quest))
        .filter(|_| orchestrates && !quest.is_empty());
    let who = cell_spend::Who::of(session);
    let spent = family.map_or_else(
        // Its own, only where its page's Today says an amount, by the
        // one function that reads a cell's spend (`cell_spend.rs`): of
        // a day nothing read it says no fact, where the page a step in
        // says so.
        || {
            let own = cell_spend::amount(known.spend, known.sharing, who, short);
            own.map_or_else(String::new, |(said, _)| said.into_owned())
        },
        |family| {
            words
                .agents
                .fill("allOf", &[("spent", text(Some(family), "/all"))])
        },
    );
    // The watch says nothing of its day: the floor its own harness
    // counts, as its page's Today says it, and no run beside it,
    // which its harness counts none of.
    let floor = (spent.is_empty() && family.is_none()).then(|| {
        let own = cell_spend::Harness::of(session, known.now_ms);
        let quiet = || (known.quiet)(session.id());
        cell_spend::own_today(known.spend, known.sharing, who, own, quiet)
    });
    let floor = floor.flatten().map(|(said, _)| said);
    let spent = if let Some(floor) = &floor {
        floor.clone()
    } else if spent.is_empty() {
        spent
    } else {
        // What went on its councils and fleets is a part of what it
        // spent, so it shares that line rather than taking its own
        // (VKCF3Z, 2026-11-13).
        joined(
            &[
                &spent,
                &helpers(collection, id, runs_short, !session.here()),
            ],
            DOT,
        )
    };
    let budget = if known.sharing {
        String::new()
    } else {
        budget(known.budgets, id)
    };
    let hours_on = if text(family, "/own").is_empty() {
        "spent"
    } else {
        "own"
    };
    // The spark is the watch's drawing of the day, so a floor, which is
    // said where the watch read no day, wears none, as on its page.
    let hours = hours(known.spend, id).filter(|_| floor.is_none());
    // Its quest's to-dos are words from outside as its want is, so each
    // is put on one line the same way: joined as written, a title that
    // turned text round bent the rest of the line (a council,
    // 2026-12-11).
    let needs: Vec<String> = needs.iter().map(|need| one_line(need)).collect();
    // Its want's line as every reader here is served it, a payload
    // written as one said held and never drawn (`wanted`).
    let want = presence
        .and_then(|presence| presence.get("wants"))
        .map_or_else(String::new, |wants| wanted(wants, words, Under::Prose).0);
    let wants = needed(&want, &needs, words);
    let now = line(presence, "now");
    // Its step is folded where what it says it does, or what it needs
    // Joel for, took its place: it is what was measured, and was said
    // nowhere while it asked him (a council, 2026-12-11).
    let measured = if now.is_some() || !wants.is_empty() {
        "step-measured"
    } else {
        "step"
    };
    let step = one_line(&step(presence.and_then(|p| p.get("stepDetail"))));
    let [landing, recorded] = landed_last(presence);
    [
        Fact {
            named: "step",
            ..Fact::plain(measured, step)
        },
        // Named as its step is: both say what it's doing, this in its
        // own words, so the drawer keeps one name for it.
        Fact::said("now", "step", now),
        Fact::said("waits-on", "waits-on", line(presence, "waitingOn")),
        Fact::plain("wants", wants),
        landing,
        recorded,
        Fact::plain("spent", spent),
        Fact::plain("own", text(family, "/own").to_owned()),
        Fact::plain("under", text(family, "/under").to_owned()),
        Fact::plain("budget", budget),
    ]
    .into_iter()
    // One with nothing to say takes no place: a landing with a time and
    // no words had its last turn's, saying nothing there.
    .filter(|fact| !fact.value.is_empty())
    .map(|fact| {
        let mut said = json!({"label": words.names.word(fact.named), "value": fact.value});
        if fact.id == hours_on
            && let Some(hours) = &hours
        {
            said["figure"] = hours.clone();
        }
        if let Some(at) = fact.at {
            said["at"] = json!({"at": at, "as": "clock"});
        }
        if fact.words {
            said["words"] = json!(true);
        }
        (fact.id.to_owned(), said)
    })
    .collect()
}

/// What of session `id`'s spend today went on its councils and fleets,
/// each named by what it went on as spend-watch says it ("councils
/// $4.00"), dotted, each a floor where `short`: the id began today
/// after an earlier one held its address (`cell_spend.rs`). Where the
/// watch serves its runs as figures these are their kinds, as its
/// page's Its Runs says them (`day_figures.rs`), so the two never say
/// different things of one reading: floors too where `carried`, the
/// cell running on another machine than the watch's, and none of a
/// far cell the watch serves no runs of.
pub(crate) fn helpers(collection: Option<&Value>, id: &str, short: bool, carried: bool) -> String {
    if let Some(kinds) = crate::day_figures::kinds(collection, id, short || carried) {
        return kinds.join(DOT);
    }
    let said: Vec<String> = collection
        .and_then(|collection| collection.get("helpers"))
        .and_then(|helpers| helpers.get(id))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|helper| {
            let on = helper.get("on")?.as_str()?;
            let spent = helper.get("spent")?.as_str()?;
            let floor = if short { "+" } else { "" };
            Some(format!("{on} {spent}{floor}"))
        })
        .collect();
    said.join(DOT)
}

/// Its hours today as Graph's spark, as spend-watch draws them. They
/// carry no dollars, and its busiest hour nears no limit, so the spark
/// never wears the warning (VKCF3Z, 2026-11-07).
fn hours(spend: Option<&Value>, id: &str) -> Option<Value> {
    let graph = spend?.get("sessionsToday")?.get(id)?.get("graph")?;
    graph.is_object().then(|| {
        let mut graph = graph.clone();
        graph["warn"] = json!(false);
        graph
    })
}

/// Where it belongs: what rebuilding its context cost; its session by
/// pi's id; its quest, how that stands said only where it isn't active;
/// its machine, its host where that isn't here; and what its quest is
/// about, as words, since it runs long.
fn last(session: Session, title: &str, words: &Words, known: &Known) -> Vec<Told> {
    let presence = session.presence();
    let said = |path| text(presence, path);
    let stands = said("/questInfo/status");
    let stands = if stands == "active" { "" } else { stands };
    let task = if said("/questInfo/id").is_empty() {
        String::new()
    } else {
        joined(&[said("/questInfo/id"), stands], DOT)
    };
    // By the function the cell's page says its Context Rebuilt with,
    // and a fact only where that says an amount.
    let rebuilt = match cell_spend::rebuilt(known.spend, known.sharing, said("/session")) {
        cell_spend::Span::Said(cost, _) => cost,
        _ => "",
    };
    let machine = if session.here() { "machine" } else { "host" };
    let mut facts: Vec<Told> = [
        ("rebuilt", rebuilt),
        ("session", said("/session")),
        ("task", task.as_str()),
        (machine, session.machine()),
    ]
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .map(|(fact, value)| {
        // Where it isn't here its machine takes the glance's sixth place,
        // still named Machine: Host is pi's host, said only on a session
        // given back (VKCF3Z, 2026-11-14, b6631488).
        let named = if fact == "host" { "machine" } else { fact };
        let said = json!({"label": words.names.word(named), "value": value});
        (fact.to_owned(), said)
    })
    .collect();
    let doing = crate::kept_titles::works(said("/worksOn"), said("/questInfo/id"));
    let summary = about(doing, &[title, said("/questInfo/title")]);
    if !summary.is_empty() {
        let said = json!({"label": words.names.word("works"), "value": summary, "words": true});
        facts.push(("works".to_owned(), said));
    }
    facts
}

/// Its address, where it works (its repository as its record names it,
/// else its folder) and since when it's run, each kept as long as it
/// matters.
fn eyebrow(session: Session, folder: &str) -> Vec<Value> {
    let presence = session.presence();
    let repo = text(presence, "/repo");
    let place = if repo.is_empty() { folder } else { repo };
    let mut eyebrow = vec![
        json!({"said": session.address(), "keep": 3}),
        json!({"said": place, "keep": 2}),
    ];
    if let Some(at) = presence
        .and_then(|presence| presence.pointer("/owner/startedAt"))
        .and_then(clock::ms_of)
    {
        eyebrow.push(json!({"at": {"at": at, "as": "since"}, "keep": 1}));
    }
    eyebrow
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn words() -> Words {
        Words::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
    }

    fn no_needs(_: &str) -> Vec<String> {
        Vec::new()
    }

    fn known<'a>(spend: Option<&'a Value>, budgets: Option<&'a Value>) -> Known<'a> {
        Known {
            needs: &no_needs,
            spend,
            budgets,
            sharing: false,
            today: "2026-11-10",
            now_ms: 0,
            quiet: &loud,
        }
    }

    /// No session is trusted to have spent nothing.
    fn loud(_: &str) -> bool {
        false
    }

    fn record(presence: &Value) -> Value {
        json!({"key": "session:s-1", "kind": "session", "machine": "skiff",
            "presence": presence})
    }

    /// The drawer of the session `presence` says, with nothing known
    /// beyond its own record.
    fn alone(presence: &Value) -> Value {
        drawer(
            Session(&record(presence)),
            false,
            &words(),
            &known(None, None),
        )
    }

    /// Each fact of its glance as `label=value`, a figure's shape after a
    /// colon, a time's form after an at, words marked so.
    fn facts(drawn: &Value) -> String {
        listed(&drawn["drawer"]["facts"])
    }

    /// Each bit folded under z a, as `facts` says a fact.
    fn folded(drawn: &Value) -> String {
        listed(&drawn["drawer"]["nerd"])
    }

    fn listed(list: &Value) -> String {
        list.as_array()
            .into_iter()
            .flatten()
            .map(|fact| {
                let mut said = format!(
                    "{}={}",
                    fact["label"].as_str().unwrap_or(""),
                    fact["value"].as_str().unwrap_or("")
                );
                if let Some(shape) = fact["figure"]["shape"].as_str() {
                    said = format!("{said}:{shape}");
                }
                if let Some(form) = fact["at"]["as"].as_str() {
                    said = format!("{said}@{form}");
                }
                if fact["words"] == json!(true) {
                    said = format!("{said}:words");
                }
                said
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// A session with everything to say, as one working all day says it.
    fn busy() -> Value {
        json!({
            "addresses": ["8IDU4E"], "session": "s-1", "quest": "QEST-1",
            "worksOn": "A Quest: what it's for, at length",
            "stepDetail": {"kind": "tool", "name": "edit", "detail": "/src/core.nix/Drawer.qml"},
            "questInfo": {"id": "QEST-1", "title": "A Quest", "status": "active"},
            "groups": ["#desk"],
            "landings": [
                {"what": "Serve rows", "ref": "core.nix#1", "at": "2026-11-10T20:44:00Z"},
                {"what": "older", "ref": "core.nix#0", "at": "2026-11-10T20:00:00Z"}],
            "usage": {
                "day": "2026-11-10",
                "gen_ai.request.model": "claude-opus-5-5",
                "last": {"gen_ai.usage.output_tokens": 4100},
                "today": {"gen_ai.usage.input_tokens": 786,
                    "gen_ai.usage.output_tokens": 272_470,
                    "gen_ai.usage.cache_read.input_tokens": 124_620_036,
                    "gen_ai.usage.cache_creation.input_tokens": 1_194_960},
                "context": {"used": 84_000, "limit": 200_000},
                "turns": {"today": 359,
                    "last": {"duration_ms": 38000, "first_token_ms": 900}}
            }
        })
    }

    /// Its glance holds six facts at most, in VKCF3Z's order (2b03e43c):
    /// what it's doing, what it landed last, where its last turn stood,
    /// what it spent with its councils on that line, how full its
    /// context is, then its host where that isn't here. A session here
    /// that waits on nothing stops at four, nothing moving up. The rest
    /// is folded under z a, its last turn first, then its wiring and
    /// every other fact it had, so none is lost.
    #[test]
    fn its_glance_holds_six_facts_in_order_and_folds_the_rest() {
        let spend = json!({"sessions": {"s-1": "$4.20"}, "sessionsOver": {},
            "helpers": {"s-1": [{"on": "councils", "spent": "$4.00"}]},
            "sessionsToday": {"s-1": {"graph": {"shape": "spark", "values": [0, 1]},
                "rebuilt": "$1.20"}}});
        let budgets = json!({"sessions": {"s-1": "proxy"}, "budgets": [
            {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000"}]});
        let glance = "Doing=edit Drawer.qml; \
                      Last Landing=Serve rows \u{b7} core.nix#1@clock; \
                      Spent Today=$4.20 \u{b7} councils $4.00:spark; Context=84k of 200k:stroke";
        let fold = "Last Turn=38 s \u{b7} 4.1k out \u{b7} 0.9 s first token; \
                    Model=claude-opus-5-5; Turns Today=359; Tokens=126M in \u{b7} 272k out; \
                    Cache=99.0% read; Session=s-1; Context Rebuilt=$1.20; Hears=#desk; \
                    Budget=Your AI proxy token \u{b7} $24,349 of $40,000; Hypha=QEST-1";
        for (here, sixth, last) in [
            (false, "; Machine=skiff", ""),
            (true, "", "; Machine=skiff"),
        ] {
            let mut record = record(&busy());
            record["here"] = json!(here);
            let drawn = drawer(
                Session(&record),
                false,
                &words(),
                &known(Some(&spend), Some(&budgets)),
            );
            assert_eq!(facts(&drawn), format!("{glance}{sixth}"), "here: {here}");
            assert_eq!(
                drawn["drawer"]["body"], "what it's for, at length",
                "its prose"
            );
            assert_eq!(drawn["drawer"]["prose"], json!(true), "set as prose");
            assert_eq!(drawn["drawer"]["whole"], json!(true), "never cut");
            assert_eq!(folded(&drawn), format!("{fold}{last}"), "here: {here}");
            assert_eq!(
                drawn["drawer"]["facts"][2]["figure"]["warn"],
                json!(false),
                "the spark never warns"
            );
            assert_eq!(drawn["key"], "drawer:agents:8IDU4E");
            assert_eq!(drawn["kind"], "drawer");
            assert_eq!(drawn["drawer"]["title"], "A Quest");
        }
    }

    /// What it needs Joel for takes Doing's place rather than a seventh,
    /// since a waiting session's step would only say so again (VKCF3Z,
    /// 2026-11-14).
    #[test]
    fn what_it_needs_joel_for_takes_doings_place() {
        let mut presence = busy();
        presence["wants"] = json!({"said": "which way?"});
        let needs = |quest: &str| {
            assert_eq!(quest, "QEST-1", "asked for its own quest's needs");
            // A title with a break and no space by it, and a mark that
            // turns text round; one of nothing seen, which is no to-do
            // to say; and one more, so what stands between two shows.
            ["Sign\nIn\u{202e}", "\u{200b} ", "Pay up"]
                .map(str::to_owned)
                .to_vec()
        };
        let known = Known {
            needs: &needs,
            ..known(None, None)
        };
        let drawn = drawer(Session(&record(&presence)), false, &words(), &known);
        let facts = facts(&drawn);
        assert!(
            facts.starts_with(
                "Needs You For=which way? \u{b7} Sign In \u{b7} Pay up; Last Landing="
            ),
            "its want, then each to-do on one line, a break a space and nothing unseen in \
             it, a dot between them: {facts}"
        );
        let fold = folded(&drawn);
        assert!(
            !facts.contains("Doing") && fold.contains("; Doing=edit Drawer.qml; "),
            "its step is folded and not in its glance: {facts}, folding {fold}"
        );
    }

    /// Its to-dos are said whole, in their order, as far as the line
    /// holds them with the count of the rest, in letters and not bytes,
    /// and the rest counted: "2 more" after any said, "3 to-dos" where
    /// none was. What leads is said whatever its length, a to-do past
    /// the most cut as a line is. One of nothing seen is neither said
    /// nor counted, and a quest with only such to-dos needs him for
    /// nothing.
    #[test]
    fn its_to_dos_are_said_while_they_fit_and_the_rest_counted() {
        // A want that leaves room for a dot, seven letters and "2 more"
        // after another, in letters of two bytes so a count of bytes
        // shows; one that leaves a letter less; one that leaves room
        // for a dot and six letters; and one between.
        let room = "\u{e9}".repeat(LINE - 19);
        let tight = "\u{e9}".repeat(LINE - 18);
        let over = "w".repeat(LINE - 9);
        let mid = "w".repeat(LINE - 15);
        let long = "\u{e9}".repeat(LINE + 1);
        // One that every to-do fits after, to the letter.
        let last = "w".repeat(LINE - 14);
        let cut = format!("{}\u{2026}", "\u{e9}".repeat(LINE));
        let fits = format!("{room} \u{b7} Sign I\u{f1} \u{b7} 2 more");
        assert_eq!(
            fits.chars().count(),
            LINE,
            "the row that fits to the letter is no longer the line's most"
        );
        for (want, to_dos, said, what) in [
            (
                room.as_str(),
                &["Sign I\u{f1}", "Pay up", "x"][..],
                fits,
                "a to-do that fits to the letter with the count after it",
            ),
            (
                tight.as_str(),
                &["Sign I\u{f1}", "Pay up", "x"][..],
                format!("{tight} \u{b7} 3 to-dos"),
                "a first to-do whose count is one letter past the line",
            ),
            (
                tight.as_str(),
                &["Sign I\u{f1}"][..],
                format!("{tight} \u{b7} Sign I\u{f1}"),
                "the same to-do with none after it to count",
            ),
            (
                over.as_str(),
                &["Sign In"][..],
                format!("{over} \u{b7} 1 to-do"),
                "one to-do that doesn't fit",
            ),
            (
                over.as_str(),
                &["Sign In", "\u{200b}"][..],
                format!("{over} \u{b7} 1 to-do"),
                "one of nothing seen after one that doesn't fit, not counted",
            ),
            (
                mid.as_str(),
                &["Sign In!!", "x"][..],
                format!("{mid} \u{b7} 2 to-dos"),
                "a short to-do after one that doesn't fit, kept in its order",
            ),
            (
                "",
                &[long.as_str(), "x"][..],
                format!("{cut} \u{b7} 1 more"),
                "a to-do past the most leading, cut, and one after it",
            ),
            (
                "",
                &["a", "\u{200b}", "b"][..],
                "a \u{b7} b".to_owned(),
                "one of nothing seen between two, not counted",
            ),
            (
                last.as_str(),
                &["Sign In", "x"][..],
                format!("{last} \u{b7} Sign In \u{b7} x"),
                "every to-do fitting where one fewer and its count doesn't",
            ),
        ] {
            assert_eq!(
                first_fact(want, to_dos),
                format!("Needs You For={said}"),
                "{what}"
            );
        }
        assert_eq!(
            first_fact("", &["\u{200b}", " "]),
            "Doing=edit Drawer.qml",
            "a quest whose only to-dos draw nothing needs him for nothing"
        );
    }

    /// The first fact of a busy session's drawer, as "label=value", where
    /// it says `want` (nothing where that's empty) and its quest holds
    /// `to_dos`.
    fn first_fact(want: &str, to_dos: &[&str]) -> String {
        let mut presence = busy();
        if !want.is_empty() {
            presence["wants"] = json!({"said": want});
        }
        let needs = |_: &str| -> Vec<String> { to_dos.iter().map(|&one| one.to_owned()).collect() };
        let known = Known {
            needs: &needs,
            ..known(None, None)
        };
        let drawn = drawer(Session(&record(&presence)), false, &words(), &known);
        let fact = &drawn["drawer"]["facts"][0];
        format!(
            "{}={}",
            fact["label"].as_str().unwrap_or(""),
            fact["value"].as_str().unwrap_or("")
        )
    }

    /// The most to-dos that can ever fit are all named, which is where
    /// the seeking starts: fifty of a letter each take 197 letters, as
    /// to-dos alone and as forty-nine after a want of a letter. One more
    /// and the count's words leave room for forty-eight. A start set
    /// lower named fewer than fit and counted the rest, and no case said
    /// so (a council, 2026-12-11). And the start is no higher however
    /// many to-dos a quest has, so the lines tried stay as few: five
    /// for ten thousand of a letter, with a want ahead of them or none,
    /// and one where all of three fit.
    #[test]
    fn the_most_to_dos_that_can_fit_are_all_named() {
        let letters = ["a"; 51];
        let named = |count: usize| ["a"; 51][..count].join(" \u{b7} ");
        for (want, to_dos, said, what) in [
            ("", &letters[..50], named(50), "fifty to-dos of a letter"),
            ("a", &letters[..49], named(50), "forty-nine after a want"),
            (
                "",
                &letters[..],
                format!("{} \u{b7} 3 more", named(48)),
                "fifty-one, the count taking the room of two",
            ),
        ] {
            assert_eq!(
                first_fact(want, to_dos),
                format!("Needs You For={said}"),
                "{what}: the most to-dos that fit aren't the ones named"
            );
        }
        let many = vec!["a".to_owned(); 10_000];
        let words = words();
        let tried = |want: &str, to_dos: &[String]| sought(want, to_dos, &words).1;
        assert_eq!(
            (tried("", &many), tried("a", &many), tried("a", &many[..3])),
            (5, 5, 1),
            "the lines tried for a quest's to-dos aren't held to the most a line names"
        );
    }

    /// A secret a session asks for is no want of Joel's (joels.rs), so its
    /// row and For You say nothing of it, and a session on another machine
    /// has the ask put to him nowhere yet: its drawer is then the one place
    /// that says what it waits for.
    #[test]
    fn a_secret_it_asks_for_is_still_said_in_its_drawer() {
        let mut presence = busy();
        presence["wants"] = json!({"kind": "secret-ask", "said": "a secret for gh"});
        assert!(
            !crate::joels::asks_joel(Some(&presence), &crate::joels::JoelCan::default()),
            "the want this case draws is one of Joel's, so it shows nothing of a secret ask"
        );
        let drawn = alone(&presence);
        let facts = facts(&drawn);
        assert!(
            facts.starts_with("Needs You For=a secret for gh; "),
            "the drawer no longer says the secret it waits for: {facts}"
        );
    }

    /// A want's line that is a payload is said nowhere in its drawer:
    /// the harness takes any words as any kind's line, so a secret's
    /// ask another writer raises under a kind spelt another way comes
    /// as its line (`wants::line`). In the line's place the drawer
    /// says it asks something that can't be shown, so a held ask
    /// isn't read as none.
    #[test]
    fn a_line_that_is_a_payload_is_said_nowhere_in_its_drawer() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let mut presence = busy();
        presence["wants"] = json!({"kind": "secret_ask", "said": payload});
        let drawer = alone(&presence);
        let drawn = drawer.to_string();
        assert!(
            !drawn.contains("op://") && !drawn.contains("argv"),
            "a payload written as a want's line is in its drawer: {drawn}"
        );
        let facts = facts(&drawer);
        assert!(
            facts.starts_with("Needs You For=what it asks can't be shown here; "),
            "the drawer doesn't say a line was held back: {facts}"
        );
    }

    /// The first fact and the prose of the drawer of a busy session
    /// that wants `wants`, a drawer that holds no letter of a secret's
    /// item or its command wherever in the want one was written.
    fn first_and_prose(wants: Value) -> (String, String) {
        let mut presence = busy();
        presence["wants"] = wants;
        let drawn = alone(&presence);
        let said = drawn.to_string();
        assert!(
            !said.contains("op://") && !said.contains("argv"),
            "a secret's item or its command, written in a want, is in its drawer: {said}"
        );
        let first = facts(&drawn).split("; ").next().unwrap_or("").to_owned();
        let body = drawn["drawer"]["body"].as_str().unwrap_or("");
        (first, body.to_owned())
    }

    /// A held line beside a whole ask that is words is said as that
    /// ask: the drawer's first fact said it couldn't be shown, over
    /// the very ask in its prose. One that is one line the fact holds
    /// is said once, on that line, as is one of two short lines; one
    /// past the line is cut there and stands whole as the prose, and
    /// one written on three lines or more keeps them as the prose
    /// under the fact that folds them. A
    /// secret ask's is never said, whatever it holds, nor a payload,
    /// the line the start of it cut to a line among them, nor an ask
    /// that draws nothing.
    #[test]
    fn a_held_line_beside_words_is_said_as_those_words() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let about = "what it's for, at length";
        let drawn = first_and_prose;
        let said =
            |kind: &str, asked: &str| drawn(json!({"kind": kind, "said": payload, "asked": asked}));
        let long = "Which tide? ".repeat(30);
        let cut: String = long.chars().take(LINE).collect();
        let list = "Pick one:\n- rebase onto main\n- merge main in\n\nWhich way?";
        let folded = "Needs You For=Pick one: - rebase onto main - merge main in Which way?";
        let start = format!("{}{ELLIPSIS}", &payload[..40]);
        let unshown = (
            "Needs You For=what it asks can't be shown here".to_owned(),
            about.to_owned(),
        );
        assert_eq!(
            [
                said("question", "Which  tide?\n"),
                said("question", "Which\n\u{202e}tide?"),
                said("question", list),
                said("question", &long),
                said("secret-ask", "Which tide?"),
                said("question", payload),
                drawn(json!({"kind": "question", "said": start, "asked": payload})),
                said("question", "\u{200b}\n"),
            ],
            [
                ("Needs You For=Which tide?".to_owned(), about.to_owned()),
                ("Needs You For=Which tide?".to_owned(), about.to_owned()),
                (folded.to_owned(), list.to_owned()),
                (
                    format!("Needs You For={}{ELLIPSIS}", cut.trim_end()),
                    long.trim_end().to_owned()
                ),
                unshown.clone(),
                unshown.clone(),
                unshown.clone(),
                unshown,
            ],
            "the drawer's first fact and its body for a held line beside an ask of one line, \
             one of two lines, a list with a paragraph under it, one past the line, a secret \
             ask's words, a payload, a payload's cut start beside the whole of it, and an ask \
             that draws nothing"
        );
    }

    /// A want that says no line, or one that draws nothing, beside an
    /// ask served nowhere is said as one that can't be shown, as its
    /// row says it: the drawer said nothing of any ask, its prose
    /// what its quest is about. A payload, a secret's among them, and
    /// an ask past the most read are each served nowhere, and no
    /// letter of one is drawn. So is a secret's ask in words, which
    /// its kind withholds where no shape does, one with no ask
    /// written at all or one that draws nothing among them, and an
    /// action's payload, a want its row leaves out as none of Joel's.
    /// Under any other kind an ask that only draws nothing is no ask
    /// held back, so nothing is said of it.
    #[test]
    fn an_ask_served_nowhere_beside_no_line_is_said_as_one_that_cant_be_shown() {
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let past = "Which tide?\n".repeat(400);
        let about = "what it's for, at length";
        let drawn = first_and_prose;
        let unshown = (
            "Needs You For=what it asks can't be shown here".to_owned(),
            about.to_owned(),
        );
        assert_eq!(
            [
                drawn(json!({"kind": "question", "asked": payload})),
                drawn(json!({"kind": "approval", "said": "\u{200b}\n", "asked": payload})),
                drawn(json!({"kind": "question", "asked": past})),
                drawn(json!({"kind": "secret-ask", "asked": payload})),
                drawn(json!({"kind": "secret-ask", "asked": "op://v/i/f for gh"})),
                drawn(json!({"kind": "secret-ask", "said": "\u{200b}",
                    "asked": "op://v/i/f for gh"})),
                drawn(json!({"kind": "secret-ask"})),
                drawn(json!({"kind": "secret-ask", "asked": "\u{200d}\n"})),
                drawn(json!({"kind": "action", "asked": payload})),
            ],
            std::array::from_fn::<_, 9, _>(|_| unshown.clone()),
            "the drawer's first fact and its body for no line beside a payload, a line that \
             draws nothing beside one, no line beside an ask past the most read, a secret \
             asked for with no line beside a payload, beside words, beside words under a \
             line that draws nothing, beside no ask and beside one that draws nothing, \
             and an action with no line beside a payload"
        );
        let (first, body) = drawn(json!({"kind": "question", "asked": "\u{200d}\n"}));
        assert_eq!(
            (first.starts_with("Needs You For="), body.as_str()),
            (false, about),
            "no line beside an ask that only draws nothing says an ask is held back: {first}"
        );
    }

    /// A line past a line's letters is said to its cut, so the same
    /// words beside it on two lines stand whole as the prose: read
    /// against the line uncut, they were taken as said above already
    /// and what was past the cut was drawn nowhere. The same where the
    /// line is all its want asks, the very words as its ask or no ask
    /// at all: it is then its own whole ask. So where the ask beside
    /// it only draws nothing or is held back, no letter of that one
    /// drawn. Beside an ask in other words the line stands after it,
    /// so the ask leads the lines at rest. Where that ask holds the
    /// line itself it stands alone: at its end or its start, broken
    /// elsewhere than the line is, or with the line its own start cut
    /// with a mark, or with a space and three stops as a session
    /// writes its own.
    #[test]
    fn a_line_past_its_cut_keeps_the_ask_that_holds_its_tail() {
        let line = "Which tide? ".repeat(25);
        let line = line.trim_end();
        let asked = line.replacen("? W", "?\nW", 1);
        let cut: String = line.chars().take(LINE).collect();
        let fact = format!("Needs You For={}{ELLIPSIS}", cut.trim_end());
        let drawn = first_and_prose;
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let holds = format!("Left or right?\n\n{line}");
        let leads = format!("{}\n\nLeft or right?", line.replacen("? W", "?\nW", 2));
        let broken = line.replacen("e? W", "e?\n  W", 1);
        let longer = "Which tide? ".repeat(40);
        let longer = longer.trim_end();
        let marked: String = longer.chars().take(250).chain([ELLIPSIS]).collect();
        let stopped: String = longer.chars().take(250).chain(" ...".chars()).collect();
        assert_eq!(
            [
                drawn(json!({"kind": "question", "said": line, "asked": asked})),
                drawn(json!({"kind": "question", "said": line, "asked": line})),
                drawn(json!({"kind": "question", "said": line})),
                drawn(json!({"kind": "question", "said": line, "asked": "\u{200d}\n"})),
                drawn(json!({"kind": "question", "said": line, "asked": payload})),
                drawn(json!({"kind": "question", "said": line, "asked": "Left or right?"})),
                drawn(json!({"kind": "question", "said": line, "asked": holds})),
                drawn(json!({"kind": "question", "said": broken, "asked": leads})),
                drawn(json!({"kind": "question", "said": marked, "asked": longer})),
                drawn(json!({"kind": "question", "said": stopped, "asked": longer})),
            ],
            [
                (fact.clone(), asked.clone()),
                (fact.clone(), line.to_owned()),
                (fact.clone(), line.to_owned()),
                (fact.clone(), line.to_owned()),
                (fact.clone(), line.to_owned()),
                (fact.clone(), format!("Left or right?\n\n{line}")),
                (fact.clone(), holds.clone()),
                (fact.clone(), leads.clone()),
                (fact.clone(), longer.to_owned()),
                (fact, longer.to_owned()),
            ],
            "the drawer's first fact and its body for a line of 299 letters beside the same \
             words on two lines, beside the very same words, beside no ask, beside an ask \
             that draws nothing, beside a payload, beside an ask in other words, beside \
             an ask that ends with the line, a line broken once beside an ask that leads \
             with its words broken elsewhere, and a line that is its ask's start cut \
             with a mark and cut inside a word with a space and three stops"
        );
    }

    /// A secret asked for keeps its line at its cut, in the fact, and
    /// nothing of its want is its drawer's prose: drawn whole for the
    /// sake of its tail, a line that named its item past the cut put
    /// the item in the prose. So it is no ask at length either, and a
    /// talk of Joel's leads its glance with nothing more folded.
    #[test]
    fn a_secrets_line_past_its_cut_is_drawn_no_further() {
        let said = format!("{}op://v/i/f for gh", "Which tide? ".repeat(17));
        let cut: String = said.chars().take(LINE).collect();
        let fact = format!("Needs You For={}{ELLIPSIS}", cut.trim_end());
        let about = "what it's for, at length";
        let alone = json!({"kind": "secret-ask", "said": said});
        let beside = json!({"kind": "secret-ask", "said": said, "asked": "op://v/i/f"});
        assert_eq!(
            [first_and_prose(alone.clone()), first_and_prose(beside)],
            [
                (fact.clone(), about.to_owned()),
                (fact.clone(), about.to_owned())
            ],
            "the drawer's first fact and its body for a secret asked for whose line names \
             its item past the cut, with no ask beside it and beside what releases it"
        );
        let talk = vec![
            json!({"label": "You Asked", "value": "still lit?", "words": true}),
            json!({"label": "Its Answer", "value": "Yes.", "words": true,
                "at": {"at": 1, "as": "clock"}}),
        ];
        let talked_to = put(alone.clone(), talk);
        let leads = format!("You Asked=still lit?:words; Its Answer=Yes.@clock:words; {fact}; ");
        assert!(
            facts(&talked_to).starts_with(&leads)
                && folded(&talked_to) == folded(&put(alone, Vec::new())),
            "a talk doesn't lead the glance of one asking for a secret in a line past its \
             cut: {}",
            facts(&talked_to)
        );
    }

    /// Where it needs him and its want says more than its one line, the
    /// whole of what it asks is its prose, its paragraphs kept and
    /// nothing in it that turns text round, for the shell to cut to its
    /// lines; what its quest is about is folded then. One that says no
    /// more than its line, or nothing seen, keeps its quest's, whole.
    #[test]
    fn what_it_asks_in_full_is_its_prose_where_it_needs_him() {
        let about = "what it's for, at length";
        let asks = |asked: Value| {
            let mut presence = busy();
            presence["wants"] = json!({"kind": "question", "said": "Which way?", "asked": asked});
            alone(&presence)
        };
        let drawn = asks(json!(
            "\n It's on main. \t\n\nTwo ways\u{202e} on:\r\n  - left\n  - right\n\nWhich way?\n"
        ));
        let drawer = &drawn["drawer"];
        let whole = " It's on main.\n\nTwo ways on:\n  - left\n  - right\n\nWhich way?";
        assert_eq!(
            drawer["body"], whole,
            "the whole ask, each line as the kit draws it and indented as written"
        );
        assert_eq!(
            (&drawer["prose"], &drawer["whole"], &drawer["wholeTitle"]),
            (&json!(true), &Value::Null, &json!(true)),
            "prose the shell cuts to its lines, the rest under the fold, its title whole"
        );
        let fold = folded(&drawn);
        assert!(
            fold.ends_with(&format!("={about}")),
            "what its quest is about is folded under its ask: {fold}"
        );
        for (asked, why) in [
            (
                json!(" Which way? "),
                "an ask that says no more than its line",
            ),
            (Value::Null, "a want with no whole ask"),
            (
                json!("Which\u{200b} way?"),
                "an ask that is its line once drawn",
            ),
            (json!("\u{200b}\n"), "an ask of nothing seen"),
        ] {
            let drawn = asks(asked);
            let drawer = &drawn["drawer"];
            assert_eq!(
                (&drawer["body"], &drawer["whole"], &drawer["wholeTitle"]),
                (&json!(about), &json!(true), &json!(true)),
                "{why} leaves what its quest is about as its prose, whole"
            );
        }
        let top = json!({"addresses": ["V"],
            "standsAtTop": {"name": "The Void", "what": "Tell it a thing once."},
            "wants": {"kind": "question", "said": "Which way?",
                "asked": "Left or right?\nWhich way?"}});
        let top = &alone(&top)["drawer"];
        assert_eq!(
            (&top["body"], &top["prose"], &top["whole"]),
            (
                &json!("Left or right?\nWhich way?"),
                &json!(true),
                &Value::Null
            ),
            "one at the top that asks says its ask as prose, its own sentence waiting"
        );
        assert_eq!(
            top["wholeTitle"],
            json!(true),
            "one at the top that asks has its name cut"
        );
    }

    /// One asking at length has its glance give way to the ask: what it
    /// needs him for alone stands over its prose, and what it waits on,
    /// what it landed and how full its context is lead its fold in the
    /// glance's order, a fact there as any folded bit is. One asking in a
    /// line keeps its glance whole, since its line is all it asks.
    #[test]
    fn what_it_asks_at_length_has_its_glance_give_way_to_it() {
        let asks = |asked: &str| {
            let mut presence = busy();
            presence["strip"] = json!({
                "waitingOn": {"text": "Its gate", "at": "2026-11-10T21:01:00Z"}});
            presence["wants"] = json!({"kind": "question", "said": "Which way?", "asked": asked});
            alone(&presence)
        };
        let rest = "Waiting On=Its gate@clock; \
                    Last Landing=Serve rows \u{b7} core.nix#1@clock; Context=84k of 200k";
        // Its glance says what it waits on as words and its context
        // with a stroke, which no folded bit has.
        let glance = "Needs You For=Which way?; Waiting On=Its gate@clock:words; \
                      Last Landing=Serve rows \u{b7} core.nix#1@clock; Context=84k of 200k:stroke";
        let line = asks("Which way?");
        assert_eq!(
            facts(&line),
            glance,
            "one asking in a line lost a place of its glance"
        );
        let length = asks("Left or right?\n\nWhich way?");
        assert_eq!(
            facts(&length),
            "Needs You For=Which way?",
            "a place of its glance stands between what it needs him for and its ask"
        );
        let fold = folded(&length);
        assert!(
            fold.starts_with(&format!("{rest}; Last Turn=")),
            "what gave way to its ask doesn't lead its fold in the glance's order: {fold}"
        );
        // What its quest is about is folded too, its ask standing where that did.
        assert_eq!(
            fold,
            format!(
                "{rest}; {}; Working On=what it's for, at length",
                folded(&line)
            ),
            "its fold after what gave way isn't the fold it had"
        );
    }

    /// Every place that gives way to an ask at length leads its fold,
    /// once each and in the glance's order: what it waits on, what it
    /// landed in its own words with the landing it recorded straight
    /// after, what its orchestration spent, its context and its
    /// sessions, which the fold has no place of its own for; then its
    /// last turn, once. A secret it asks for gives nothing way, its
    /// whole ask being no words to stand under a glance.
    #[test]
    fn every_place_that_gives_way_to_an_ask_leads_its_fold_once() {
        let spend = json!({"sessions": {"s-1": "$4.20"}, "sessionsOver": {},
            "families": {"QEST-1": {"all": "$9.00", "own": "$4.20", "under": "$4.80"}}});
        let drawn = |wants: Value| {
            let mut presence = busy();
            presence["strip"] = json!({
                "waitingOn": {"text": "Its gate", "at": "2026-11-10T21:01:00Z"},
                "landed": {"text": "Rows are served", "at": "2026-11-10T21:00:00Z"}});
            presence["wants"] = wants;
            let mut record = record(&presence);
            record["here"] = json!(false);
            drawer(Session(&record), true, &words(), &known(Some(&spend), None))
        };
        let length = drawn(json!({"kind": "question", "said": "Which way?",
            "asked": "Left or right?\n\nWhich way?"}));
        assert_eq!(
            facts(&length),
            "Needs You For=Which way?",
            "a place of its glance stands over its ask"
        );
        let fold = folded(&length);
        assert!(
            fold.starts_with(
                "Waiting On=Its gate@clock; Last Landing=Rows are served@clock; \
                 Last Landing=Serve rows \u{b7} core.nix#1@clock; Spent Today=$9.00 in all; \
                 Context=84k of 200k; Its Sessions=$4.80; Last Turn="
            ),
            "a place that gave way is lost from its fold, or out of the glance's order: {fold}"
        );
        for name in [
            "Last Landing=",
            "Last Turn=",
            "Spent Today=",
            "Its Sessions=",
        ] {
            let times = fold.matches(name).count();
            let most = if name == "Last Landing=" { 2 } else { 1 };
            assert_eq!(times, most, "{name} is folded {times} times: {fold}");
        }
        // Words under the secret's kind, which only that kind keeps
        // from being an ask at length: a payload is refused already.
        let secret = drawn(json!({"kind": "secret-ask", "said": "a secret for gh",
            "asked": "op://v/i/f for gh"}));
        assert_eq!(
            facts(&secret),
            "Needs You For=a secret for gh; Waiting On=Its gate@clock:words; \
             Last Landing=Rows are served@clock:words; Spent Today=$9.00 in all; \
             Context=84k of 200k:stroke; Its Sessions=$4.80",
            "a secret it asks for took places from its glance"
        );
    }

    /// An ask at length whose want says no line has nothing saying what
    /// it needs him for, so no place of its glance stands over the ask:
    /// what it does leads its fold with the rest.
    #[test]
    fn an_ask_at_length_with_no_line_keeps_no_place_of_its_glance() {
        let mut presence = busy();
        presence["wants"] = json!({"kind": "question", "asked": "Left or right?\n\nWhich way?"});
        let drawn = alone(&presence);
        assert_eq!(
            (facts(&drawn).as_str(), &drawn["drawer"]["body"]),
            ("", &json!("Left or right?\n\nWhich way?")),
            "a place that isn't what it needs him for stands over its ask"
        );
        let fold = folded(&drawn);
        assert!(
            fold.starts_with("Doing=edit Drawer.qml; Last Landing=Serve rows"),
            "what it does doesn't lead its fold, ahead of what else gave way: {fold}"
        );
        // In its own words too, the step that was measured straight
        // after: both are named Doing.
        presence["strip"] = json!({
            "now": {"text": "Reading the gate's log", "at": "2026-11-10T21:01:00Z"}});
        let fold = folded(&alone(&presence));
        assert!(
            fold.starts_with(
                "Doing=Reading the gate's log@clock; Doing=edit Drawer.qml; \
                 Last Landing=Serve rows"
            ) && fold.matches("Doing=").count() == 2,
            "the step measured isn't straight after what it says it does: {fold}"
        );
        // Its quest's to-dos say what it needs him for where its want
        // says no line, and that keeps its place.
        let needs = |_: &str| vec!["Sign in".to_owned()];
        let known = Known {
            needs: &needs,
            ..known(None, None)
        };
        let drawn = drawer(Session(&record(&presence)), false, &words(), &known);
        assert_eq!(
            facts(&drawn),
            "Needs You For=Sign in",
            "what its to-dos need him for doesn't stand alone over its ask"
        );
    }

    /// A short ask written on two lines, beside its own fold as its
    /// line, keeps its whole glance and its quest's prose, and a talk
    /// leads that glance with its unread answer named: any break
    /// made it an ask at length, which gave up five places and
    /// folded the answer for two sentences the fact above holds.
    /// One of three lines is at length still.
    #[test]
    fn a_short_ask_on_two_lines_keeps_its_glance_and_its_talk() {
        let talk = vec![
            json!({"label": "You Asked", "value": "still lit?", "words": true}),
            json!({"label": "Its Answer", "value": "Yes.", "words": true}),
        ];
        let drawn = |said: &str, asked: Option<&str>| {
            let mut presence = busy();
            presence["wants"] = json!({"kind": "question", "said": said, "asked": asked});
            let mut drawn = alone(&presence);
            talked(&mut drawn, talk.clone(), Some("talk-1"));
            let card = &drawn["drawer"];
            (
                facts(&drawn),
                card["body"].clone(),
                card["whole"].clone(),
                card["reads"].clone(),
            )
        };
        let in_a_line = drawn("Done. Push?", None);
        assert_eq!(
            (&in_a_line.1, &in_a_line.2, &in_a_line.3),
            (
                &json!("what it's for, at length"),
                &json!(true),
                &json!("talk-1")
            ),
            "this case's ask in a line isn't drawn as one: {in_a_line:?}"
        );
        assert_eq!(
            [
                drawn("Done. Push?", Some("Done.\nPush?")),
                drawn("Done. Push?", Some("Done.\n\nPush?\n")),
            ],
            [in_a_line.clone(), in_a_line],
            "an ask of two lines its fact holds whole, and one of two paragraphs, aren't \
             drawn as the same ask in a line is"
        );
        assert_eq!(
            drawn("Done. Green. Push?", Some("Done.\nGreen.\nPush?")),
            (
                "Needs You For=Done. Green. Push?".to_owned(),
                json!("Done.\nGreen.\nPush?"),
                Value::Null,
                Value::Null
            ),
            "an ask of three lines isn't one at length, its talk folded and its answer unread"
        );
    }

    /// An ask of one line in words beside no line, or beside a line
    /// that draws nothing, is the drawer's prose with no fact of what
    /// it needs him for: `wanted` leaves it to `asked` there, and one
    /// reading what is above as the other falls took the ask as said
    /// above already, the drawer then saying nothing of an ask its
    /// row notes (a reader of a council, 2026-12-11).
    #[test]
    fn an_ask_of_one_line_beside_no_line_is_its_prose() {
        for (said, why) in [
            (Value::Null, "no line"),
            (json!("\u{200b}\n"), "a line that draws nothing"),
        ] {
            let mut presence = busy();
            presence["wants"] =
                json!({"kind": "approval", "said": said, "asked": "May I push main?"});
            let drawn = alone(&presence);
            assert_eq!(
                (
                    facts(&drawn).contains("Needs You For="),
                    &drawn["drawer"]["body"]
                ),
                (false, &json!("May I push main?")),
                "an ask of one line beside {why} isn't its drawer's prose alone"
            );
        }
    }

    /// The drawer of a busy session that wants `wants`, a talk of
    /// Joel's with it put on it.
    fn put(wants: Value, talk: Vec<Value>) -> Value {
        let mut presence = busy();
        presence["wants"] = wants;
        let mut drawn = alone(&presence);
        talked(&mut drawn, talk, None);
        drawn
    }

    /// A talk of Joel's with it leads its glance, as sentences, and
    /// where it asks him at length leads its fold instead, as bits
    /// with when it answered, so only what it needs him for stands
    /// over its ask; with nothing else folded the talk is its fold. A
    /// secret it asks for is no ask at length, so its talk leads its
    /// glance. No talk leaves it as drawn.
    #[test]
    fn a_talk_leads_its_glance_or_its_fold_where_it_asks_at_length() {
        let talk = || {
            vec![
                json!({"label": "You Asked", "value": "still lit?", "words": true}),
                json!({"label": "Its Answer", "value": "Yes.", "words": true,
                    "at": {"at": 1, "as": "clock"}}),
            ]
        };
        let said = "You Asked=still lit?; Its Answer=Yes.@clock";
        let line = json!({"kind": "question", "said": "Which way?"});
        let secret = json!({"kind": "secret-ask", "said": "a secret for gh",
            "asked": "op://v/i/f for gh"});
        let for_a_secret = put(secret.clone(), talk());
        assert!(
            facts(&for_a_secret).starts_with(&format!(
                "{}; Needs You For=a secret for gh; ",
                said.replace(';', ":words;") + ":words"
            )) && folded(&for_a_secret) == folded(&put(secret, Vec::new())),
            "a talk doesn't lead the glance of one asking for a secret: {}",
            facts(&for_a_secret)
        );
        let length = json!({"kind": "question", "said": "Which way?",
            "asked": "Left or right?\n\nWhich way?"});
        let in_a_line = put(line.clone(), talk());
        assert!(
            facts(&in_a_line).starts_with(&format!(
                "{}; Needs You For=Which way?; ",
                said.replace(';', ":words;") + ":words"
            )),
            "a talk doesn't lead the glance of one asking in a line: {}",
            facts(&in_a_line)
        );
        assert_eq!(
            folded(&in_a_line),
            folded(&put(line, Vec::new())),
            "a talk moved the fold of one asking in a line"
        );
        let at_length = put(length.clone(), talk());
        assert_eq!(
            facts(&at_length),
            "Needs You For=Which way?",
            "a talk stands between what it needs him for and its ask"
        );
        assert_eq!(
            folded(&at_length),
            format!("{said}; {}", folded(&put(length.clone(), Vec::new()))),
            "a talk doesn't lead the fold of one asking at length, as bits"
        );
        let bare = json!({"key": "session:s-2", "kind": "session", "here": true,
            "presence": {"addresses": ["V"], "wants": length}});
        let mut drawn = drawer(Session(&bare), false, &words(), &known(None, None));
        let before = drawn.clone();
        talked(&mut drawn, Vec::new(), Some("talk-1"));
        assert_eq!(
            (&drawn, folded(&drawn).as_str()),
            (&before, ""),
            "no talk moved its drawer, or this case's bare session folds something"
        );
        talked(&mut drawn, talk(), None);
        assert_eq!(
            folded(&drawn),
            said,
            "a talk isn't the fold of one that folded nothing"
        );
    }

    /// A glance that leads with an answer he hasn't read names its
    /// talk, which is what a drawer kept on its row reads; one whose
    /// answer is read or still on its way names none, nor does one
    /// that folds it, where a stay read an answer never drawn.
    #[test]
    fn a_glance_names_the_unread_answer_it_leads_with_and_a_fold_none() {
        let talk = || {
            vec![
                json!({"label": "You Asked", "value": "still lit?", "words": true}),
                json!({"label": "Its Answer", "value": "Yes.", "words": true}),
            ]
        };
        let line = json!({"kind": "question", "said": "Which way?"});
        let length = json!({"kind": "question", "said": "Which way?",
            "asked": "Left or right?\n\nWhich way?"});
        let names = |wants: &Value, unread: Option<&str>| {
            let mut presence = busy();
            presence["wants"] = wants.clone();
            let mut drawn = alone(&presence);
            talked(&mut drawn, talk(), unread);
            drawn["drawer"]["reads"].clone()
        };
        assert_eq!(
            [
                names(&line, Some("talk-1")),
                names(&line, None),
                names(&length, Some("talk-1")),
                names(&length, None),
            ],
            [json!("talk-1"), Value::Null, Value::Null, Value::Null],
            "the answer its drawer reads: asking in a line with one unread, then with none, \
             and asking at length the same two"
        );
    }

    /// A talk in its fold is put on one line and cut as every word of
    /// a session's there is, his question and its answer both: as they
    /// came, a break in one drew more lines than the shell counted for
    /// it, and one of any length led the fold. Over the glance of one
    /// asking in a line they stay as they came, sentences.
    #[test]
    fn a_talk_in_its_fold_is_put_on_one_line_and_cut() {
        let long = "word ".repeat(60);
        let talk = || {
            vec![
                json!({"label": "You Asked", "value": long, "words": true}),
                json!({"label": "Its Answer", "value": "Yes.\n\nDone\u{202e}.", "words": true}),
            ]
        };
        let length = json!({"kind": "question", "said": "Which way?",
            "asked": "Left or right?\n\nWhich way?"});
        let fold = put(length, talk())["drawer"]["nerd"].clone();
        let cut = format!("{}\u{2026}", "word ".repeat(40).trim_end());
        assert_eq!(
            (&fold[0]["value"], &fold[1]["value"]),
            (&json!(cut), &json!("Yes. Done.")),
            "a talk in its fold isn't on one line, cut as a pinned line is"
        );
        let line = json!({"kind": "question", "said": "Which way?"});
        let glance = put(line, talk())["drawer"]["facts"].clone();
        assert_eq!(
            (&glance[0]["value"], &glance[1]["value"]),
            (&json!(long), &json!("Yes.\n\nDone\u{202e}.")),
            "a talk over its glance isn't as it came"
        );
    }

    /// Its name is whole for as long as its presence carries a want: in
    /// one line or at length, with its quest said or not, at the top
    /// or under it, a secret too, and a want that isn't his to answer
    /// or says no line, an action he can't do yet and one set to a bare
    /// yes. One that wants nothing, by no want, a no or empty words, is
    /// served no such word, so its name is whole only over what its
    /// quest is about or what its record's mission says it is for
    /// (`a_mission_is_its_prose_before_what_its_quest_is_about`), and
    /// cut where it says nothing of either or stands at the top.
    #[test]
    fn its_name_is_whole_for_as_long_as_it_wants_anything() {
        let line = json!({"kind": "question", "said": "Which way?"});
        let secret = json!({"kind": "secret-ask", "said": "a secret for gh"});
        let top = json!({"name": "The Void", "what": "Tell it a thing once."});
        let (yes, no) = (json!(true), Value::Null);
        for (presence, served, what) in [
            (
                json!({"addresses": ["A"], "wants": line}),
                (&no, &no, &yes),
                "one asking in a line, with nothing said of its quest",
            ),
            (
                json!({"addresses": ["A"], "wants": secret}),
                (&no, &no, &yes),
                "one asking for a secret",
            ),
            (
                json!({"addresses": ["V"], "standsAtTop": top, "wants": line}),
                (&no, &no, &yes),
                "one at the top asking in a line",
            ),
            (
                json!({"addresses": ["V"], "standsAtTop": top}),
                (&no, &no, &no),
                "one at the top that wants nothing",
            ),
            (
                json!({"addresses": ["A"]}),
                (&no, &no, &no),
                "one that wants nothing and says nothing of its quest",
            ),
            (
                busy(),
                (&yes, &yes, &no),
                "one that wants nothing, over what its quest is about",
            ),
            (
                json!({"addresses": ["A"], "wants": false}),
                (&no, &no, &no),
                "one whose want is set to nothing",
            ),
            (
                json!({"addresses": ["A"], "wants": ""}),
                (&no, &no, &no),
                "one whose want is empty words",
            ),
            (
                json!({"addresses": ["A"], "wants": {"kind": "action"}}),
                (&no, &no, &yes),
                "one carrying an action that isn't his to do yet",
            ),
            (
                json!({"addresses": ["A"], "wants": true}),
                (&no, &no, &yes),
                "one whose want is a bare yes",
            ),
        ] {
            let drawn = alone(&presence);
            let drawer = &drawn["drawer"];
            assert_eq!(
                (&drawer["prose"], &drawer["whole"], &drawer["wholeTitle"]),
                served,
                "{what}: its prose, its body whole and its name whole"
            );
        }
    }

    /// An ask of two lines keeps its prose where either line opens as
    /// part of a shape, with an indent, a bullet or a number and its
    /// stop: said once above, two items of a list or a command set
    /// under its question ran into one line. One line that opens so
    /// is still said once, and a number with no stop and space after
    /// it is no mark.
    #[test]
    fn an_ask_of_two_lines_that_opens_as_a_shape_keeps_its_prose() {
        let about = "what it's for, at length";
        let prose = |said: &str, asked: &str| {
            first_and_prose(json!({"kind": "question", "said": said, "asked": asked})).1
        };
        let pair = "- rebase onto main\n- merge main in";
        assert_eq!(
            [
                prose("Which way?", "Which\n  way?"),
                prose("- rebase onto main - merge main in", pair),
                prose("Rebase? 2. merge", "Rebase?\n2. merge"),
                prose("Rebase? 2) merge", "Rebase?\n2) merge"),
                prose("- rebase onto main", "- rebase  onto main"),
                prose("1.5 or less? 2.0 or more?", "1.5 or less?\n2.0 or more?"),
            ],
            [
                "Which\n  way?",
                pair,
                "Rebase?\n2. merge",
                "Rebase?\n2) merge",
                about,
                about
            ],
            "the prose under an ask whose second line is set in, a list of two items, \
             and a second line numbered with a stop and with a bracket, each kept, then \
             a list's one item with a space more than its line and two lines that open \
             with a number and no stop and space, each said above alone"
        );
    }

    /// What it asks is its prose only as far as it says more than its
    /// line and is its session's own words: an ask of one line that
    /// is its line but for a space or a letter unseen in either is
    /// said once, as is one of two paragraphs of a line each, where
    /// one written on three lines or more keeps them, a list beside
    /// its own fold as the harness writes the two among them; one
    /// past the most the harness writes is left for the line,
    /// and a secret asked for never has what releases it drawn, in its
    /// prose or anywhere in its drawer, under whatever kind it came.
    /// Its first line keeps its indent, and blank lines never run
    /// together, those of letters unseen among them.
    #[test]
    fn what_it_asks_is_said_once_and_never_a_secrets_item() {
        let about = "what it's for, at length";
        let body = |wants: Value| {
            let mut presence = busy();
            presence["wants"] = wants;
            alone(&presence)["drawer"]["body"].clone()
        };
        let asks = |said: &str, asked: &str| {
            body(json!({"kind": "question", "said": said, "asked": asked}))
        };
        assert_eq!(
            asks("Which way?", "  - left\n  - right\n\n \n\t\nWhich way?\n\n"),
            "  - left\n  - right\n\nWhich way?",
            "its first line's indent kept, and a run of blank lines one"
        );
        let past = "a\n".repeat(2001);
        let list = "Pick one:\n- rebase onto main\n- merge main in";
        assert_eq!(
            [
                asks("Which way? Now?", "Which way?\n\n \nNow?"),
                asks("Pick one: - rebase onto main - merge main in", list),
                asks("Which way? Now? Or not?", "Which way?\nNow?\nOr not?"),
            ],
            [
                json!(about),
                json!(list),
                json!("Which way?\nNow?\nOr not?")
            ],
            "an ask of two paragraphs said whole above, then a list beside its own fold \
             and an ask of three lines, each as its prose"
        );
        // Only a line past its cut is its own whole ask: a short one
        // is whole in the fact above, however it was written.
        assert_eq!(
            body(json!({"kind": "question", "said": "Which\n  way?"})),
            about,
            "a short line written on two lines, with no ask beside it, is drawn as prose"
        );
        for (said, asked, why) in [
            (
                "Which\u{200b}  way?",
                "Which way?",
                "a line with a letter unseen and a space more than its ask",
            ),
            ("Which way?", past.as_str(), "an ask past the most read"),
        ] {
            assert_eq!(asks(said, asked), about, "{why} leaves its quest's prose");
        }
        // The want as mycelium's node reads it (src/node/secret_asks.rs).
        let secret = json!({"kind": "secret-ask", "said": "a secret for gh",
            "asked": r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#});
        let mut presence = busy();
        presence["wants"] = secret.clone();
        let drawn = alone(&presence).to_string();
        assert!(
            !drawn.contains("op://") && !drawn.contains("argv"),
            "a secret asked for has its item or its command somewhere in its drawer: {drawn}"
        );
        assert_eq!(
            body(secret),
            about,
            "a secret asked for draws the item it names and the command it's for"
        );
        // The same payload under a kind spelt as another harness might,
        // behind a letter unseen or in a list, any whole ask that is an
        // object and no words, and a secret's whole ask that is no object.
        let payload = r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#;
        let marked = format!("\u{feff}{payload}\u{200b}");
        let listed = format!("[{payload}]");
        for (kind, asked, why) in [
            (
                "secret_ask",
                marked.as_str(),
                "a secret's payload behind a letter unseen",
            ),
            ("question", listed.as_str(), "a secret's payload in a list"),
            (
                "secret-ask",
                "op://v/i/f for gh",
                "a secret's whole ask that reads as no object",
            ),
            (
                "secret_ask",
                payload,
                "a secret's payload under a kind spelt another way",
            ),
            (
                "question",
                " {\"target\": \"somewhere\"}\n",
                "a question whose whole ask is an object",
            ),
        ] {
            assert_eq!(
                body(json!({"kind": kind, "said": "a secret for gh", "asked": asked})),
                about,
                "{why} is drawn as its prose"
            );
        }
    }

    /// A line that draws nothing is a blank one, whichever way it draws
    /// nothing: a letter unseen, braille's blank, a filler, a joiner
    /// alone or soft hyphens. So none leads an ask, and a run of them
    /// is one blank line. Words that only look like a payload, in
    /// quotes, in brackets or led by a brace, are a session's own and
    /// drawn.
    #[test]
    fn a_line_drawing_nothing_is_blank_and_words_like_a_payload_are_drawn() {
        let asks = |asked: &str| {
            let mut presence = busy();
            presence["wants"] = json!({"kind": "question", "said": "Which way?", "asked": asked});
            alone(&presence)["drawer"]["body"].clone()
        };
        let nothing = [
            "\u{200b}",
            " \u{2800} ",
            "\u{115f}",
            "\u{200d}",
            "\u{ad}\u{ad} ",
        ];
        for (at, blank) in nothing.iter().enumerate() {
            assert_eq!(
                asks(&format!("{blank}\nLeft.\n{blank}\n{blank}\nWhich way?")),
                "Left.\n\nWhich way?",
                "a line that draws nothing, the one at {at}, leads the ask or isn't one blank line"
            );
        }
        assert_eq!(
            asks(&format!("Left.\n{}\nWhich way?", nothing.join("\n"))),
            "Left.\n\nWhich way?",
            "lines that draw nothing, each its own way, aren't one blank line together"
        );
        for asked in [
            "\"Left, or right after the gate?\"",
            "[\"left\", \"right\"]",
            "{ left } or { right }?",
        ] {
            assert_eq!(
                asks(asked),
                asked,
                "an ask in quotes, in brackets or led by a brace isn't drawn"
            );
        }
    }

    /// Its last landing is in its glance whole, its title, its change
    /// and when, as the shell words it, and its last turn has that place
    /// where it has landed nothing, or nothing it has words for.
    #[test]
    fn its_last_landing_is_in_its_glance_with_when() {
        let usage = json!({"last": {"gen_ai.usage.output_tokens": 4100},
            "turns": {"last": {"duration_ms": 38000, "first_token_ms": 900}}});
        let turn = "Last Turn=38 s \u{b7} 4.1k out \u{b7} 0.9 s first token";
        let mut presence = json!({"addresses": ["8IDU4E"], "session": "s-1", "usage": usage,
            "landings": [
                {"what": "Serve rows", "ref": "core.nix#1", "at": "2026-11-10T20:44:00Z"}]});
        let drawn = alone;
        let landed = drawn(&presence);
        assert_eq!(
            facts(&landed),
            "Last Landing=Serve rows \u{b7} core.nix#1@clock",
            "the glance of one that landed a change"
        );
        assert_eq!(
            folded(&landed),
            format!("{turn}; Session=s-1; Machine=skiff"),
            "its last turn, folded where its landing took its place"
        );
        assert_eq!(
            landed["drawer"]["facts"][0],
            json!({"label": "Last Landing", "value": "Serve rows \u{b7} core.nix#1",
                "at": {"at": 1_794_343_440_000_i64, "as": "clock"}}),
            "a landing is its name, its value and when"
        );
        assert_eq!(
            landed["drawer"]["nerd"][0],
            json!({"label": "Last Turn",
                "value": "38 s \u{b7} 4.1k out \u{b7} 0.9 s first token"}),
            "a folded bit is its name and its value, nothing drawn beside it"
        );
        presence["landings"] = json!([]);
        let none = drawn(&presence);
        assert_eq!(
            (facts(&none), folded(&none)),
            (turn.to_owned(), "Session=s-1; Machine=skiff".to_owned()),
            "the glance and the fold of one that landed nothing"
        );
        presence["landings"] = json!([{"at": "2026-11-10T20:44:00Z"}]);
        let wordless = drawn(&presence);
        assert_eq!(
            (facts(&wordless), folded(&wordless)),
            (turn.to_owned(), "Session=s-1; Machine=skiff".to_owned()),
            "the glance and the fold of one whose landing has a time and no words"
        );
    }

    /// Where it stands is its glance's first three places, in its own
    /// words: the three lines it pins above its input, each with when it
    /// said it, set as words. What it says it does stands for its step,
    /// which is folded then, as is the landing it recorded, with when;
    /// where it needs him, what it says it does is said nowhere and its
    /// step stays folded.
    #[test]
    fn its_own_three_lines_lead_its_glance_each_with_when() {
        let mut presence = busy();
        presence["strip"] = json!({
            "now": {"text": "Mending the foot", "at": "2026-11-10T21:00:00Z"},
            "waitingOn": {"text": "Its gate", "at": "2026-11-10T21:01:00Z"},
            "landed": {"text": "Rows are served: merged", "at": "2026-11-10T20:45:00Z"}});
        let drawn = alone;
        let stands = drawn(&presence);
        let said = facts(&stands);
        assert!(
            said.starts_with(
                "Doing=Mending the foot@clock:words; Waiting On=Its gate@clock:words; \
                 Last Landing=Rows are served: merged@clock:words; Context="
            ),
            "the glance of one that says where it stands: {said}"
        );
        assert_eq!(
            stands["drawer"]["facts"][1]["at"],
            json!({"at": 1_794_344_460_000_i64, "as": "clock"}),
            "when it said what it waits on"
        );
        assert_eq!(
            stands["drawer"]["facts"][2]["at"],
            json!({"at": 1_794_343_500_000_i64, "as": "clock"}),
            "when it said what it landed, not when the landing was recorded"
        );
        let fold = folded(&stands);
        assert!(
            !said.contains("edit Drawer.qml"),
            "its step was said beside its own words in its glance: {said}"
        );
        assert!(
            fold.starts_with(
                "Last Turn=38 s \u{b7} 4.1k out \u{b7} 0.9 s first token; \
                 Doing=edit Drawer.qml; Last Landing=Serve rows \u{b7} core.nix#1@clock; Model="
            ),
            "the fold of one that says where it stands: {fold}"
        );
        assert_eq!(
            stands["drawer"]["nerd"][2]["at"],
            json!({"at": 1_794_343_440_000_i64, "as": "clock"}),
            "when the landing was recorded, which its record alone knows"
        );
        // What it needs Joel for still leads, and what it says it does
        // gives way, said nowhere; its step, what was measured, is folded.
        presence["wants"] = json!({"said": "which way?"});
        let asks = drawn(&presence);
        let (asking, under) = (facts(&asks), folded(&asks));
        assert!(
            asking.starts_with("Needs You For=which way?; Waiting On=Its gate@clock:words; "),
            "the glance of one that asks him: {asking}"
        );
        assert!(
            !asking.contains("Mending the foot") && !asking.contains("Doing"),
            "what it does was said beside what it needs him for: {asking}"
        );
        assert!(
            !under.contains("Mending the foot") && under.contains("; Doing=edit Drawer.qml; "),
            "its own words folded where it needs him, or its step not: {under}"
        );
    }

    /// A pinned line is said on one line and no longer than the harness
    /// holds one to, whoever wrote the presence it's read from, with
    /// nothing unseen in it; and so are the landing it recorded, its
    /// step and what it needs him for, which the same presence says.
    #[test]
    fn a_pinned_line_is_put_on_one_line_and_cut() {
        // Letters of two bytes each, so a cut counted in bytes shows.
        let (whole, short) = ("\u{e9}".repeat(LINE), "\u{e9}".repeat(LINE - 1));
        let mut presence = json!({"addresses": ["A"],
            "stepDetail": {"kind": "think\u{200b}ing\n"},
            "landings": [{"what": format!("{short}\n x\u{202e}"), "ref": "core.nix#1\u{7}"}],
            "strip": {
                "now": {"text": " Mending\n\tthe\u{7} fo\u{200b}ot\u{202e}\r\n"},
                "waitingOn": {"text": format!("{whole}\u{e9}")},
                "landed": {"text": format!("{whole} \u{feff}\n")}}});
        let stands = alone(&presence);
        let said = |at: usize| stands["drawer"]["facts"][at]["value"].clone();
        assert_eq!(
            said(0),
            "Mending the foot",
            "a line with breaks, a tab, a bell and unseen letters in it"
        );
        assert_eq!(
            said(1),
            format!("{whole}\u{2026}"),
            "a line one letter past the most, cut there with the mark of a cut"
        );
        assert_eq!(said(2), whole, "a line of the most letters, said whole");
        let fold = folded(&stands);
        assert!(
            fold.starts_with(&format!(
                "Doing=thinking; Last Landing={short}\u{2026} \u{b7} core.nix#1; "
            )),
            "its step and the landing it recorded, each on one line and cut: {fold}"
        );
        // A line of unseen letters alone is no line, and what it needs
        // him for is put on one line as its lines are.
        presence["strip"]["waitingOn"]["text"] = json!("\u{200b}\u{feff} \u{202e}");
        presence["wants"] = json!({"said": " which\n way?\u{2066}"});
        let asks = facts(&alone(&presence));
        assert!(
            asks.starts_with("Needs You For=which way?; Last Landing="),
            "what it needs him for, and no line of nothing seen: {asks}"
        );
    }

    /// With no landing recorded, what it says it landed is said, placed
    /// by a time or not. Beside a landing with no time, its own words
    /// are said, timed or not, and the landing is folded with its ref.
    /// A landing recorded since with no words has nothing to say in its
    /// place, so its own words are said still.
    #[test]
    fn what_it_says_it_landed_is_said_where_no_landing_is_placed_after_it() {
        let drawn = |landings: &Value, strip: &Value| {
            let presence = json!({"addresses": ["A"], "landings": landings, "strip": strip});
            let drawn = alone(&presence);
            (facts(&drawn), folded(&drawn))
        };
        let timed = json!({"landed": {"text": "Rows are served", "at": "2026-11-10T20:44:00Z"}});
        let untimed = json!({"landed": {"text": "Rows are served", "at": "then"}});
        let (none, unplaced, wordless) = (
            json!([]),
            json!([{"what": "Serve rows", "ref": "core.nix#1"}]),
            json!([{"what": " \u{200b}", "at": "2026-11-10T21:00:00Z"}]),
        );
        let recorded = "Last Landing=Serve rows \u{b7} core.nix#1";
        for (landings, strip, want, folds, what) in [
            (&none, &timed, "@clock:words", false, "a timed line alone"),
            (&none, &untimed, ":words", false, "an untimed line alone"),
            (
                &unplaced,
                &timed,
                "@clock:words",
                true,
                "a timed line by a landing",
            ),
            (&unplaced, &untimed, ":words", true, "neither with a time"),
            (
                &wordless,
                &timed,
                "@clock:words",
                false,
                "a line older than a landing with no words",
            ),
        ] {
            let (glance, fold) = drawn(landings, strip);
            assert_eq!(
                glance,
                format!("Last Landing=Rows are served{want}"),
                "the glance of {what}"
            );
            assert_eq!(
                fold.contains(recorded),
                folds,
                "whether the landing it recorded is folded, for {what}: {fold}"
            );
        }
    }

    /// A line left naming the change before never hides one landed
    /// since: the newer of the two is its last landing. A line with no
    /// words, or none, says nothing, and one with no time is still said.
    #[test]
    fn a_landing_newer_than_its_own_line_is_the_one_said() {
        let landing = json!([
            {"what": "Serve rows", "ref": "core.nix#1", "at": "2026-11-10T20:44:00Z"}]);
        let glance = |strip: Value| {
            let presence = json!({"addresses": ["A"], "landings": landing, "strip": strip});
            facts(&alone(&presence))
        };
        let recorded = "Last Landing=Serve rows \u{b7} core.nix#1@clock";
        for (strip, want, what) in [
            (
                json!({"landed": {"text": "The one before", "at": "2026-11-10T20:43:59Z"}}),
                recorded,
                "a line said before its newest landing",
            ),
            (
                json!({"landed": {"text": "Rows are served", "at": "2026-11-10T20:44:00Z"}}),
                "Last Landing=Rows are served@clock:words",
                "a line said as its newest landing landed",
            ),
            (
                json!({"landed": {"text": "No time", "at": "then"}}),
                recorded,
                "a line with no time it can be placed by, beside a landing with one",
            ),
            (
                json!({"landed": {"text": "  ", "at": "2026-11-10T21:00:00Z"},
                    "now": {"text": ""}, "waitingOn": "soon"}),
                recorded,
                "lines with no words, and one that is no line",
            ),
            (
                json!({"now": {"text": " Mending ", "at": "then"}}),
                "Doing=Mending:words; Last Landing=Serve rows \u{b7} core.nix#1@clock",
                "a line with no time, said bare",
            ),
        ] {
            assert_eq!(glance(strip), want, "{what}");
        }
        // A landing recorded since with no words is never the one read:
        // the newest that says anything is, so an older line of its own
        // doesn't lead over it.
        let presence = json!({"addresses": ["A"],
            "landings": [{"what": "\u{200b}", "at": "2026-11-10T21:00:00Z"}, landing[0].clone()],
            "strip": {"landed": {"text": "The one before", "at": "2026-11-10T20:43:59Z"}}});
        assert_eq!(
            facts(&alone(&presence)),
            recorded,
            "a landing with words under a newer one with none, both after its own line"
        );
    }

    /// Its newest landing is the newest by the time each reads as, in
    /// whatever order it lists them and however their times sort as
    /// text: one that reads as no time gives way to one that reads as
    /// any, and of two at one time, or both at none, the one listed
    /// first is it, as the harness lists the newest.
    #[test]
    fn its_newest_landing_is_by_the_time_each_reads_as() {
        let landing = |what: &str, at: &str| json!({"what": what, "at": at});
        for (landings, want, what) in [
            (
                [
                    landing("Newer", "2026-11-10T21:00:00Z"),
                    landing("Older", "2026-11-10T20:00:00Z"),
                ],
                "Last Landing=Newer@clock",
                "the newest listed first",
            ),
            (
                [
                    landing("Later", "2026-11-10T21:00:00Z"),
                    landing("Offset", "2026-11-10T22:30:00+02:00"),
                ],
                "Last Landing=Later@clock",
                "an earlier one whose offset sorts it later as text",
            ),
            (
                [
                    landing("Zulu", "2026-11-10T21:00:00Z"),
                    landing("Offset", "2026-11-10T20:30:00-02:00"),
                ],
                "Last Landing=Offset@clock",
                "a later one whose offset sorts it earlier as text",
            ),
            (
                [
                    landing("Timed", "2026-11-10T20:00:00Z"),
                    landing("Odd", "zzzz"),
                ],
                "Last Landing=Timed@clock",
                "one after it whose words read as no time and sort high",
            ),
            (
                [
                    landing("First", "2026-11-10T20:00:00Z"),
                    landing("Second", "2026-11-10T20:00:00Z"),
                ],
                "Last Landing=First@clock",
                "two at one time",
            ),
            (
                [landing("First", ""), landing("Second", "then")],
                "Last Landing=First",
                "two that read as no time",
            ),
        ] {
            let presence = json!({"addresses": ["A"], "landings": landings});
            assert_eq!(facts(&alone(&presence)), want, "{what}");
        }
    }

    /// A line of its own said between a landing with words and a newer
    /// one with none is weighed by the worded one's time, so it leads,
    /// and that landing is folded beside it with its ref and its own
    /// time, not the wordless one's.
    #[test]
    fn its_own_line_is_weighed_by_the_landing_that_says_anything() {
        let presence = json!({"addresses": ["A"],
            "landings": [
                {"what": "\u{200b}", "at": "2026-11-10T21:00:00Z"},
                {"what": "Serve rows", "ref": "core.nix#1", "at": "2026-11-10T20:44:00Z"}],
            "strip": {"landed": {"text": "Rows are served", "at": "2026-11-10T20:50:00Z"}}});
        let drawn = alone(&presence);
        assert_eq!(
            facts(&drawn),
            "Last Landing=Rows are served@clock:words",
            "its own line, said after the landing with words and before the one with none"
        );
        assert_eq!(
            drawn["drawer"]["nerd"][0],
            json!({"label": "Last Landing", "value": "Serve rows \u{b7} core.nix#1",
                "at": {"at": 1_794_343_440_000_i64, "as": "clock"}}),
            "the landing it recorded, folded with its ref and when it landed"
        );
    }

    #[test]
    fn an_orchestrator_says_its_whole_orchestration_and_its_hours_on_its_own() {
        let presence = json!({"addresses": ["O"], "session": "s-o", "quest": "QEST-O"});
        let spend = json!({"sessions": {"s-o": "$3.10"}, "sessionsOver": {},
            "families": {"QEST-O": {"all": "$14.20", "own": "$3.10", "under": "$11.10"}},
            "sessionsToday": {"s-o": {"graph": {"shape": "spark", "values": [1]}}}});
        let drawn = drawer(
            Session(&record(&presence)),
            true,
            &words(),
            &known(Some(&spend), None),
        );
        assert_eq!(
            facts(&drawn),
            "Spent Today=$14.20 in all; Its Sessions=$11.10"
        );
        assert_eq!(folded(&drawn), "Session=s-o; Its Own=$3.10; Machine=skiff");
        // Elsewhere, its sessions keep the sixth place, and its host is
        // folded where its machine was.
        let mut away = record(&presence);
        away["here"] = json!(false);
        let drawn = drawer(Session(&away), true, &words(), &known(Some(&spend), None));
        assert_eq!(
            facts(&drawn),
            "Spent Today=$14.20 in all; Its Sessions=$11.10"
        );
        assert_eq!(folded(&drawn), "Session=s-o; Its Own=$3.10; Machine=skiff");
    }

    #[test]
    fn it_says_what_its_councils_spent_and_which_groups_it_hears() {
        let presence = json!({"addresses": ["A"], "session": "s-a",
            "groups": ["#desk", "#quest/reef"]});
        let spend = json!({"sessions": {"s-a": "$12.50"}, "sessionsOver": {},
            "helpers": {"s-a": [{"on": "councils", "spent": "$4.00"},
                {"on": "fleets", "spent": "$1.10"}]}});
        let drawn = drawer(
            Session(&record(&presence)),
            false,
            &words(),
            &known(Some(&spend), None),
        );
        assert_eq!(
            facts(&drawn),
            "Spent Today=$12.50 \u{b7} councils $4.00 \u{b7} fleets $1.10",
            "what its helpers spent is a part of its spend"
        );
        assert_eq!(
            folded(&drawn),
            "Session=s-a; Hears=#desk, #quest/reef; Machine=skiff",
            "what it hears is its wiring, folded"
        );
    }

    #[test]
    fn sharing_the_screen_says_no_amount() {
        let presence = json!({"addresses": ["O"], "session": "s-o", "quest": "QEST-O"});
        let spend = json!({"sessions": {"s-o": "$3.10"}, "sessionsOver": {},
            "helpers": {"s-o": [{"on": "councils", "spent": "$4.00"}]},
            "families": {"QEST-O": {"all": "$14.20"}},
            "sessionsToday": {"s-o": {"rebuilt": "$1.20"}}});
        let budgets = json!({"sessions": {"s-o": "proxy"}, "budgets": [
            {"name": "proxy", "label": "Proxy", "standing": "$1 of $2"}]});
        let known = Known {
            sharing: true,
            ..known(Some(&spend), Some(&budgets))
        };
        let drawn = drawer(Session(&record(&presence)), true, &words(), &known);
        assert_eq!(facts(&drawn), "");
        assert_eq!(folded(&drawn), "Session=s-o; Machine=skiff");
    }

    #[test]
    fn a_quest_that_isnt_active_says_how_it_stands() {
        let presence = json!({"addresses": ["A"],
            "questInfo": {"id": "QEST-1", "title": "A Quest", "status": "paused"}});
        let drawn = alone(&presence);
        assert_eq!(folded(&drawn), "Hypha=QEST-1 \u{b7} paused; Machine=skiff");
    }

    #[test]
    fn one_standing_at_the_top_says_what_its_for_in_its_own_sentence() {
        let for_it = "Tell it a thing once; it passes it to whoever owns it.";
        let presence = json!({"addresses": ["V"],
            "standsAtTop": {"name": "The Void", "what": for_it}});
        let drawn = alone(&presence);
        assert_eq!(
            drawn["drawer"]["body"], for_it,
            "its sentence, as its presence says it"
        );
        for presence in [
            json!({"addresses": ["V"], "standsAtTop": {"name": "The Void"}}),
            json!({"addresses": ["A"], "standsAtTop": {"what": for_it}}),
        ] {
            let drawn = alone(&presence);
            assert_eq!(
                drawn["drawer"]["body"], "",
                "none unsaid, nor of one not at the top"
            );
        }
    }

    /// A session whose record says a mission says what it is for as
    /// its prose, whole, before what its quest is about, which is
    /// folded then so it is not lost, and under what it asks him in a
    /// line. What it asks him at length takes the prose, and one at
    /// the top keeps the sentence of what it stands for, which has no
    /// fold to go to. A presence's own mission, unjudged, is never
    /// said.
    #[test]
    fn a_mission_is_its_prose_before_what_its_quest_is_about() {
        let for_it = "Keep the reef whole, reach by reach.";
        let mission = json!({"purpose": for_it, "end": {"standing": "keeper"},
            "by": "cell", "at": "2026-12-12T15:56:00.000Z", "changes": 0});
        let about =
            |drawn: &Value| listed(&drawn["drawer"]["nerd"]).contains("what it's for, at length");
        let mut presence = busy();
        presence["mission"] = mission.clone();
        let mut record = record(&presence);
        let unjudged = drawer(Session(&record), false, &words(), &known(None, None));
        assert_eq!(unjudged["drawer"]["body"], "what it's for, at length");
        assert!(!about(&unjudged), "its prose, so not folded too");
        record["mission"] = mission;
        let drawn = drawer(Session(&record), false, &words(), &known(None, None));
        assert_eq!(drawn["drawer"]["body"], for_it);
        assert_eq!(
            (&drawn["drawer"]["prose"], &drawn["drawer"]["whole"]),
            (&json!(true), &json!(true)),
            "read as prose, never cut"
        );
        assert!(about(&drawn), "what its quest is about is folded");
        let mut top = record.clone();
        top["presence"]["standsAtTop"] = json!({"name": "The Reef", "what": "Stands."});
        let at_top = drawer(Session(&top), false, &words(), &known(None, None));
        assert_eq!(at_top["drawer"]["body"], "Stands.", "its sentence is kept");
        assert_ne!(at_top["drawer"]["whole"], json!(true), "as it was drawn");
        record["presence"]["wants"] = json!({"kind": "question", "said": "Which way?"});
        let in_a_line = drawer(Session(&record), false, &words(), &known(None, None));
        assert_eq!(
            in_a_line["drawer"]["body"], for_it,
            "under an ask in a line"
        );
        assert_eq!(
            facts(&in_a_line).split("; ").next(),
            Some("Needs You For=Which way?"),
            "the ask leads its facts"
        );
        let list = "Pick one:\n- rebase onto main\n- merge main in\n\nWhich way?";
        record["presence"]["wants"] = json!({"kind": "question", "said": "Pick one",
            "asked": list});
        let asking = drawer(Session(&record), false, &words(), &known(None, None));
        assert_eq!(asking["drawer"]["body"], list, "what it asks him leads");
        assert_ne!(
            asking["drawer"]["whole"],
            json!(true),
            "cut to its lines at rest"
        );
    }

    #[test]
    fn its_eyebrow_says_its_address_where_it_works_and_since_when() {
        let presence = json!({"addresses": ["8IDU4E"], "repo": "core.nix",
            "cwd": "/src/elsewhere", "owner": {"startedAt": 1_794_352_932_300_i64}});
        let drawn = alone(&presence);
        assert_eq!(
            drawn["drawer"]["eyebrow"],
            json!([{"said": "8IDU4E", "keep": 3}, {"said": "core.nix", "keep": 2},
                {"at": {"at": 1_794_352_932_300_i64, "as": "since"}, "keep": 1}])
        );
        let bare = json!({"addresses": ["8IDU4E"], "cwd": "/src/reef"});
        let drawn = drawer(Session(&record(&bare)), false, &words(), &known(None, None));
        assert_eq!(
            drawn["drawer"]["eyebrow"],
            json!([{"said": "8IDU4E", "keep": 3}, {"said": "reef", "keep": 2}]),
            "with no repository its folder, and no time it hasn't said"
        );
    }

    #[test]
    fn a_step_says_its_tool_and_what_its_on_never_what_was_cut_short() {
        let steps: Vec<String> = [
            json!({"kind": "thinking"}),
            json!({"kind": "tool", "name": "bash", "detail": "cd ~/a; f\u{2026}"}),
            json!({"kind": "tool", "name": "quest", "detail": "journal"}),
            json!({"kind": "tool", "name": "read", "detail": "~/src/core.nix/flake.nix"}),
            json!({"kind": "tool", "name": "bash", "detail": "a command far past twenty-four"}),
        ]
        .iter()
        .map(|detail| step(Some(detail)))
        .collect();
        assert_eq!(
            steps,
            [
                "thinking",
                "bash",
                "quest journal",
                "read flake.nix",
                "bash"
            ]
        );
        assert_eq!(step(None), "", "no step says nothing");
    }

    #[test]
    fn what_it_works_on_leaves_out_the_title_already_said() {
        assert_eq!(
            about("A Quest: its summary", &["", "A Quest"]),
            "its summary"
        );
        assert_eq!(about("its summary", &["A Quest"]), "its summary");
    }

    #[test]
    fn a_session_on_a_quest_kept_home_says_nothing_of_what_it_works_on() {
        let works = |on: &str| {
            let record = record(&json!({"addresses": ["A"], "worksOn": on,
                "questInfo": {"id": "QEST-HOME", "title": "QEST-HOME"}}));
            last(
                Session(&record),
                "Mend the Reef",
                &words(),
                &known(None, None),
            )
            .into_iter()
            .filter(|(fact, _)| fact == "works")
            .map(|(_, said)| said["value"].as_str().unwrap_or("").to_owned())
            .collect::<Vec<_>>()
        };
        assert_eq!(
            [works("QEST-HOME"), works("mends the reef")],
            [vec![], vec!["mends the reef".to_owned()]],
            "its quest's id alone is nothing it works on; words are said"
        );
    }

    #[test]
    fn todays_figures_are_said_only_on_their_day() {
        let presence = json!({"addresses": ["A"], "usage": {
            "day": "2026-11-09", "turns": {"today": 4}}});
        let drawn = alone(&presence);
        assert_eq!(
            folded(&drawn),
            "Machine=skiff",
            "yesterday's turns are not today's"
        );
    }
}
