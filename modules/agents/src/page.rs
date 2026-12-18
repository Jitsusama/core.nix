//! The rows a served place is laid from, in the one form the contract
//! gives each kind (contract/README.md, "Rows"): a part of a page, a
//! figure under it, an act, a heading, a fold, and what each says at its
//! right. Every place of Networks, Machines, Health and Footprint builds
//! its rows here, so a kind reads alike wherever it stands, and a place
//! hands them over in the order shown, without `order`, with the whole
//! records that go beside them (its headline, its drawers).

use std::fmt::Write as _;

use ready_rows::money::{dollars, maybe_about};
use ready_rows::time::{self, Form};
use serde_json::{Map, Value, json};

use crate::cell_spend;
use crate::ready::{self, Made};
use crate::realm::Realm;
use crate::spend_spans::Book;
use crate::spoken::Spoken;
use crate::survey::{Cell, SpendSeen};

/// The mark of a check, and of Health's part, that isn't well.
pub const CAUTION: &str = "caution";

/// The role of what is unread, which says nothing is wrong and nothing
/// is known well.
pub const MUTED: &str = "muted";

/// The most cells a page's AI Spend names, the costliest first.
const COSTLIEST: usize = 5;

/// The hue of a cell and of what is the agents'.
pub const PROGRAM: &str = "program";
/// The hue of a machine and of what is measured of one.
pub const MACHINE: &str = "machine";

/// The parts of a page, each by its id with the thing of the vocabulary
/// that names and marks it and the hue it wears (the contract's Words
/// and Marks).
const PARTS: [(&str, &str, &str); 7] = [
    ("cells", "agents:cells", PROGRAM),
    ("networks", "agents:networks", PROGRAM),
    ("machines", "agents:machines", MACHINE),
    ("spend", "agents:spend", PROGRAM),
    ("footprint", "agents:footprint", MACHINE),
    ("health", "agents:health", PROGRAM),
    ("landed", "agents:landed", PROGRAM),
];

/// The share of its whole past which a bar warns, as a machine's
/// processors do at 95% busy.
pub const BAR_WARNS_AT: f64 = 0.95;

/// A place's rows with its headline beside them.
#[must_use]
pub fn headed(place: &str, glance: &Glance, rows: Vec<Value>) -> Made {
    Made {
        rows,
        beside: vec![ready::head(place, &glance.head())],
    }
}

/// What says a realm's figures are old while its node doesn't answer:
/// that it doesn't, in the launcher's own words of a realm gone silent,
/// and since when, which the shell words. None while it answers.
#[must_use]
pub fn away(realm: &Realm) -> Option<Vec<Value>> {
    let since = realm.away()?;
    let spoken = &realm.inputs.words.places;
    let silent = spoken.say("receptors/realmSilent", &[("realm", realm.named)]);
    Some(vec![
        hued(silent, "warning", Some(2)),
        time::at(since, Form::Lasted),
    ])
}

/// What was `made`, each headline saying beside its line that the
/// node doesn't answer, while it doesn't. Its line, its graph and every
/// row stay as they last stood: the last figures are still what a place
/// says, and the side says they are old.
#[must_use]
pub fn hushed(realm: &Realm, mut made: Made) -> Made {
    if let Some(side) = away(realm) {
        let heads = made.beside.iter_mut();
        for head in heads.filter(|record| record["kind"] == "head") {
            head["head"]["side"] = json!(side);
        }
    }
    made
}

/// The headline of one thing's page: its name and what its row says of
/// it at its right wherever it is listed, the words of that side on one
/// line, since a time is the shell's to word.
#[must_use]
pub fn named_head(place: &str, name: &str, side: &[Value]) -> Value {
    let said = Glance {
        side: side.to_vec(),
        ..Glance::default()
    }
    .said();
    ready::head(place, &json!({"name": name, "said": said}))
}

/// What a place says of itself at a glance, as its part's row on Agents'
/// top says it: the items at its right, the graph it draws and, where
/// something in it is wrong, the hue that is said in, or [`MUTED`]
/// where it isn't read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Glance {
    pub side: Vec<Value>,
    pub graph: Option<Value>,
    pub hue: Option<&'static str>,
}

impl Glance {
    /// Its items on one line, as a drawer's fact says them.
    #[must_use]
    pub fn said(&self) -> String {
        let said = self.side.iter().filter_map(|item| item["said"].as_str());
        said.collect::<Vec<_>>().join(" \u{b7} ")
    }

    /// The place's headline: that line and its graph.
    #[must_use]
    pub fn head(&self) -> Value {
        let mut head = json!({"said": self.said()});
        if let Some(graph) = &self.graph {
            head["graph"] = graph.clone();
        }
        head
    }
}

/// Something a row says at its right, plainly.
#[must_use]
pub fn said(words: impl Into<String>) -> Value {
    json!({"said": words.into()})
}

/// Something a row says at its right, with how long it keeps its place
/// on a row short of room, the highest the longest.
#[must_use]
pub fn kept(words: impl Into<String>, keep: u8) -> Value {
    json!({"said": words.into(), "keep": keep})
}

/// Something a row says at its right in a colour, said only of what is
/// wrong (`alert`, `warning`) or at rest (`muted`).
#[must_use]
pub fn hued(words: impl Into<String>, hue: &str, keep: Option<u8>) -> Value {
    let mut item = json!({"said": words.into(), "hue": hue});
    if let Some(keep) = keep {
        item["keep"] = json!(keep);
    }
    item
}

/// A bar of a share from 0 to 1, to a hundredth, warning past
/// [`BAR_WARNS_AT`].
#[must_use]
pub fn bar(share: f64) -> Value {
    let share = share.clamp(0.0, 1.0);
    let hundredths = (share * 100.0).round() / 100.0;
    json!({"shape": "bar", "values": [hundredths], "warn": share >= BAR_WARNS_AT})
}

/// The step in to the rows under a row, by `parent`.
#[must_use]
pub fn step() -> Value {
    json!({"key": "verb:more", "step": "rows"})
}

/// The step in to another place, named as it's watched.
#[must_use]
pub fn step_to(place: &str) -> Value {
    json!({"key": "verb:more", "step": "rows", "to": place})
}

/// Peek, which opens the row's drawer.
#[must_use]
pub fn peek() -> Value {
    json!({"key": "verb:details", "step": "drawer"})
}

/// The row `row` as made, its drawer's first fact saying when after
/// its words, where `at` is a time and it has such a fact: `{time}`
/// where the shell words it, as a moment.
#[must_use]
pub fn timed(mut row: Value, at: Option<i64>) -> Value {
    let fact = row.pointer_mut("/drawer/facts/0");
    if let (Some(at), Some(fact)) = (at, fact) {
        let said = fact["said"].as_str().unwrap_or_default().to_owned();
        fact["said"] = json!(Spoken::dotted(&[said, "{time}".to_owned()]));
        fact["at"] = json!(at);
        fact["as"] = json!("moment");
    }
    row
}

/// A row being laid: its fields, set one at a time.
#[derive(Debug, Clone)]
pub struct Row(Map<String, Value>);

impl Row {
    /// The row `id` of `place`, of a kind, by its name.
    #[must_use]
    pub fn new(place: &str, id: &str, kind: &str, name: &str) -> Self {
        let mut fields = Map::new();
        fields.insert("key".to_owned(), json!(ready::key(place, id)));
        fields.insert("place".to_owned(), json!(place));
        fields.insert("kind".to_owned(), json!(kind));
        fields.insert("name".to_owned(), json!(name));
        fields.insert("depth".to_owned(), json!(0));
        Self(fields)
    }

    /// The same, saying `value` as its `field`.
    #[must_use]
    pub fn with(mut self, field: &str, value: impl Into<Value>) -> Self {
        self.0.insert(field.to_owned(), value.into());
        self
    }

    /// The same, saying `value` as its `field` only where there is one.
    #[must_use]
    pub fn with_some(self, field: &str, value: Option<Value>) -> Self {
        match value {
            Some(value) => self.with(field, value),
            None => self,
        }
    }

    /// The same, wearing a mark in a hue.
    #[must_use]
    pub fn marked(self, glyph: &str, hue: &str) -> Self {
        self.with("glyph", glyph).with("hue", hue)
    }

    /// The same, saying `items` at its right.
    #[must_use]
    pub fn side(self, items: Vec<Value>) -> Self {
        self.with("side", items)
    }

    /// The same, with its acts, the first Return's.
    #[must_use]
    pub fn acts(self, acts: Vec<Value>) -> Self {
        self.with("acts", acts)
    }

    /// The same, a step under the row keyed `parent`.
    #[must_use]
    pub fn under(self, parent: &str) -> Self {
        self.with("parent", parent).with("depth", 1)
    }

    /// The same, after a gap, as a group's first row stands.
    #[must_use]
    pub fn after_a_gap(self) -> Self {
        self.with("gap", true)
    }

    /// The same, with `why` it says no figure in a drawer under its
    /// own name, a peek away after its other acts: the unread mark
    /// alone says a figure exists, and never what it waits on.
    #[must_use]
    pub fn caused(self, why: &str) -> Self {
        let name = self.0["name"].clone();
        let acts = self.0.get("acts").and_then(Value::as_array);
        let mut acts = acts.cloned().unwrap_or_default();
        acts.push(peek());
        let facts = json!([{"name": name, "said": why}]);
        self.acts(acts)
            .with("drawer", json!({"title": name, "facts": facts}))
    }

    /// Its key.
    #[must_use]
    pub fn key(&self) -> &str {
        self.0["key"].as_str().unwrap_or_default()
    }

    /// The row as served.
    #[must_use]
    pub fn made(self) -> Value {
        Value::Object(self.0)
    }
}

/// One of a page's parts, named and marked as the vocabulary's thing
/// `thing` is, which steps in to the rows under it unless `acts` says
/// where else.
#[must_use]
pub fn marked_part(spoken: &Spoken, place: &str, id: &str, (thing, hue): (&str, &str)) -> Row {
    Row::new(place, id, "part", &spoken.name(thing))
        .marked(spoken.glyph(thing).unwrap_or_default(), hue)
        .acts(vec![step()])
}

/// One of the seven parts every page has, by its id.
#[must_use]
pub fn part(spoken: &Spoken, place: &str, id: &str) -> Row {
    let known = PARTS.iter().find(|(part, _, _)| *part == id);
    let (_, thing, hue) = known.copied().unwrap_or((id, id, PROGRAM));
    marked_part(spoken, place, id, (thing, hue))
}

/// A value, which Return copies.
#[must_use]
pub fn figure(place: &str, id: &str, name: &str, value: &str) -> Row {
    Row::new(place, id, "figure", name)
        .side(vec![said(value)])
        .acts(vec![json!({"key": "verb:copy", "copy": value})])
}

/// A figure that exists and isn't read: the unread mark, which copies
/// nothing, and `why` in its drawer (`Row::caused`).
#[must_use]
pub fn waiting(spoken: &Spoken, place: &str, id: &str, name: &str, why: &str) -> Row {
    Row::new(place, id, "figure", name)
        .side(vec![said(spoken.unread())])
        .caused(why)
}

/// A time, which Return copies: the time itself, since the shell words
/// every clock and the daemon none.
#[must_use]
pub fn moment(place: &str, id: &str, name: &str, time: &Value) -> Row {
    Row::new(place, id, "figure", name)
        .side(vec![time.clone()])
        .acts(vec![json!({"key": "verb:copy", "copy": time})])
}

/// What a page's AI Spend says with no figure to say: none where
/// spend-watch read a day and says none, unread where it read none
/// (`SpendSeen::Unread`), as the top's AI Spend says it of a file
/// that isn't there or a hold's, and nothing
/// while the screen is shared, whatever was read, where the row keeps
/// its place with an empty side.
#[must_use]
pub fn unspent(spoken: &Spoken, seen: SpendSeen) -> Vec<Value> {
    match seen {
        SpendSeen::Read => vec![said(spoken.word("agents/none"))],
        SpendSeen::Unread => vec![said(spoken.unread())],
        SpendSeen::Hidden => Vec::new(),
    }
}

/// AI Spend's figures on the page at `place`: the costliest of `spent`
/// (`Survey::costliest`), each cell by what it spent today, a floor
/// where `book` says its today is short of its address's, or says no
/// figure of it, the amount being what its own harness counts, as its
/// own page does.
#[must_use]
pub fn spenders(place: &str, spent: &[(&Cell, f64, bool)], book: &Book) -> Vec<Row> {
    let parent = ready::key(place, "spend");
    let rows = spent.iter().take(COSTLIEST).map(|(cell, cost, estimated)| {
        let mut cost = maybe_about(dollars(*cost), *estimated);
        let own = book.unread(cell.session, "today");
        if own || book.short(cell.session, "today") {
            cost = cell_spend::floored(&cost);
        }
        let id = format!("spend:cell:{}", cell.address);
        figure(place, &id, cell.name, &cost).under(&parent)
    });
    rows.collect()
}

/// Something done to the page's thing: the act the vocabulary's thing
/// `thing` names and marks, sent by that thing's id with what `does`
/// it, an `ask` or what to `open` or `copy`, since only a step is
/// served bare.
#[must_use]
pub fn act(spoken: &Spoken, place: &str, id: &str, (thing, does): (&str, Value)) -> Row {
    let mut act = json!({"key": thing});
    if let (Some(act), Value::Object(does)) = (act.as_object_mut(), does) {
        act.extend(does);
    }
    Row::new(place, &format!("act:{id}"), "act", &spoken.name(thing))
        .marked(spoken.glyph(thing).unwrap_or_default(), "action")
        .acts(vec![act])
}

/// The act that opens a thing's place on the realm's map at `map`: the
/// map's address, then the thing's kind and its name as an address
/// writes one, every byte but a letter, a digit and `-_.!~*'()` escaped
/// (as a browser's `encodeURIComponent` does, which the map reads by).
#[must_use]
pub fn on_map(map: &str, kind: &str, name: &str) -> Value {
    let mut open = format!("{map}#{kind}=");
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            open.push(char::from(byte));
        } else {
            // Writing to a string can't fail.
            let _ = write!(open, "%{byte:02X}");
        }
    }
    json!({"key": "verb:agent:map", "open": open})
}

/// A group's name, which does nothing.
#[must_use]
pub fn heading(place: &str, id: &str, name: &str) -> Row {
    Row::new(place, &format!("heading:{id}"), "heading", name).acts(Vec::new())
}

/// The rest of a list, which steps in to a place of its own, so its rows
/// ride no answer but that place's.
#[must_use]
pub fn fold(place: &str, id: &str, name: &str, glyph: &str, to: &str) -> Row {
    Row::new(place, id, "fold", name)
        .marked(glyph, "muted")
        .acts(vec![step_to(to)])
}

/// What stands between the things one fact of a drawer says.
const DOT: &str = " \u{b7} ";

/// The drawer at `key` of the thing `page` shows, what Details opens on
/// its row anywhere: its page at a glance. Each part of the page is a
/// fact saying what the part's row says, and what names the thing folds
/// behind them, so a drawer never says other than the page it leads to.
#[must_use]
pub fn drawer(key: &str, title: &str, eyebrow: &str, page: &Made) -> Value {
    let said = |kind: &str| -> Vec<Value> {
        let top = page.rows.iter().filter(|row| row["depth"] == 0);
        top.filter(|row| row["kind"] == kind)
            .filter_map(fact)
            .collect()
    };
    let mut drawer = json!({"title": title, "facts": said("part")});
    if !eyebrow.is_empty() {
        drawer["eyebrow"] = json!(eyebrow);
    }
    let names = said("figure");
    if !names.is_empty() {
        drawer["nerd"] = json!(names);
    }
    json!({"key": key, "kind": "drawer", "drawer": drawer})
}

/// A row as a drawer's fact: its name and what its right says, as one
/// line, in the worst hue any of it wears; a time stays a time, for the
/// shell to word. None where the row says nothing.
fn fact(row: &Value) -> Option<Value> {
    let name = row["name"].as_str()?;
    let side = row["side"].as_array()?;
    if let Some(time) = side.iter().find(|item| !item["at"].is_null()) {
        return Some(json!({"name": name, "as": time["as"], "at": time["at"]}));
    }
    let said: Vec<&str> = side
        .iter()
        .filter_map(|item| item["said"].as_str())
        .collect();
    if said.is_empty() {
        return None;
    }
    let mut fact = json!({"name": name, "said": said.join(DOT)});
    let wears = |hue: &&str| side.iter().any(|item| item["hue"] == **hue);
    if let Some(hue) = ["alert", "warning"].iter().find(|hue| wears(hue)) {
        fact["hue"] = json!(hue);
    }
    Some(fact)
}

/// The most rows one answer holds, a fold's own place's too.
pub const MOST_FOLDED: usize = 50;

/// A list's rows as one answer holds them: whole while they fit, else as
/// many as leave room for a last row saying how many more there are and
/// how to reach them.
#[must_use]
pub fn bounded(place: &str, mut rows: Vec<Value>, spoken: &Spoken) -> Vec<Value> {
    if rows.len() <= MOST_FOLDED {
        return rows;
    }
    let unshown = rows.len() - (MOST_FOLDED - 1);
    rows.truncate(MOST_FOLDED - 1);
    let count = spoken.whole(unshown);
    let name = spoken.say("agents:cells/toFind", &[("count", &count)]);
    let more = Row::new(place, "more", "heading", &name)
        .with("hue", "muted")
        .acts(Vec::new());
    rows.push(more.made());
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_that_waits_says_the_mark_and_why_in_its_drawer() {
        let spoken = crate::spoken::spoken();
        let why = "its machine's node is older than this figure";
        let row = waiting(
            &spoken,
            "machine/heron",
            "footprint:holds",
            "What Holds Disk",
            why,
        );
        let row = row.made();
        assert_eq!(row["side"], json!([{"said": "\u{2026}"}]), "the mark alone");
        assert_eq!(
            row["acts"],
            json!([{"key": "verb:details", "step": "drawer"}]),
            "a mark copies nothing, and Return opens why"
        );
        assert_eq!(
            row["drawer"],
            json!({"title": "What Holds Disk",
                "facts": [{"name": "What Holds Disk", "said": why}]}),
            "its drawer says why under its own name"
        );
        let part = Row::new("network/a.b", "footprint", "part", "Footprint")
            .acts(vec![json!({"key": "verb:more", "step": "rows"})])
            .caused(why)
            .made();
        assert_eq!(
            part["acts"],
            json!([{"key": "verb:more", "step": "rows"},
                {"key": "verb:details", "step": "drawer"}]),
            "a part keeps its own acts ahead of the peek"
        );
    }

    #[test]
    fn a_things_drawer_is_its_page_at_a_glance() {
        let page = Made {
            rows: vec![
                json!({"kind": "part", "depth": 0, "name": "Cells", "side": [
                    {"said": "1 stuck", "hue": "warning", "keep": 2},
                    {"said": "1 needs you", "hue": "alert", "keep": 3},
                    {"said": "2 of 4 moving", "keep": 1},
                ]}),
                json!({"kind": "part", "depth": 0, "name": "Landed", "side": [{"said": "none"}]}),
                json!({"kind": "figure", "depth": 1, "name": "Processor",
                    "side": [{"said": "14.0 cores"}]}),
                json!({"kind": "figure", "depth": 0, "name": "Name", "side": [{"said": "a.b"}]}),
                json!({"kind": "figure", "depth": 0, "name": "Last Changed",
                    "side": [{"as": "moment", "at": 5}]}),
                json!({"kind": "act", "depth": 0, "name": "Map"}),
            ],
            beside: Vec::new(),
        };
        assert_eq!(
            drawer(
                "drawer:network:a.b",
                "Reef Survey",
                "working together",
                &page
            ),
            json!({"key": "drawer:network:a.b", "kind": "drawer", "drawer": {
                "eyebrow": "working together",
                "title": "Reef Survey",
                "facts": [
                    {"name": "Cells", "hue": "alert",
                        "said": "1 stuck \u{b7} 1 needs you \u{b7} 2 of 4 moving"},
                    {"name": "Landed", "said": "none"},
                ],
                "nerd": [
                    {"name": "Name", "said": "a.b"},
                    {"name": "Last Changed", "as": "moment", "at": 5},
                ],
            }}),
            "a fact a part in the worst hue it wears, what names it behind the fold, \
             and neither a figure under a part nor an act"
        );
    }

    #[test]
    fn a_things_place_on_the_map_is_its_name_as_an_address_writes_it() {
        let act = on_map(
            "https://tide.example/map",
            "network",
            "tree.kelp:jitsusama/tides é",
        );
        assert_eq!(act["key"], json!("verb:agent:map"));
        assert_eq!(
            act["open"],
            json!("https://tide.example/map#network=tree.kelp%3Ajitsusama%2Ftides%20%C3%A9"),
            "every byte a browser would escape is escaped, as the map reads it"
        );
    }

    #[test]
    fn a_bar_is_said_to_a_hundredth_and_warns_from_95_percent() {
        assert_eq!(
            bar(0.1849),
            json!({"shape": "bar", "values": [0.18], "warn": false})
        );
        assert_eq!(bar(0.949)["warn"], json!(false), "under 95%");
        assert_eq!(bar(0.95)["warn"], json!(true), "at 95%");
        assert_eq!(
            bar(1.7),
            json!({"shape": "bar", "values": [1.0], "warn": true}),
            "a share past the whole is the whole"
        );
    }

    #[test]
    fn a_figure_copies_what_it_says() {
        let row = figure("machine/heron", "name", "Name", "heron").made();
        assert_eq!(
            row,
            json!({
                "key": "row:machine/heron:name", "place": "machine/heron", "kind": "figure",
                "name": "Name", "depth": 0, "side": [{"said": "heron"}],
                "acts": [{"key": "verb:copy", "copy": "heron"}],
            })
        );
    }

    #[test]
    fn a_row_under_another_names_it_and_stands_a_step_in() {
        let spoken = crate::spoken::spoken();
        let parent = part(&spoken, "machine/heron", "footprint");
        let row = figure("machine/heron", "footprint:memory", "Memory", "71.0 GB")
            .under(parent.key())
            .made();
        assert_eq!(row["parent"], json!("row:machine/heron:footprint"));
        assert_eq!(row["depth"], json!(1));
    }

    #[test]
    fn a_fold_steps_in_to_a_place_of_its_own() {
        let row = fold("machines", "fold:idle", "Idle", "computer", "machines/idle").made();
        assert_eq!(
            row["acts"],
            json!([{"key": "verb:more", "step": "rows", "to": "machines/idle"}])
        );
        assert_eq!(row["hue"], json!("muted"));
        assert!(row.get("parent").is_none(), "it holds no row under it");
    }
}
