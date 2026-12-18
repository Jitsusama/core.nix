//! A thing's own landings, under the Landed of its page: a cell's, and a
//! network's and a machine's by the cells each holds. Landed said how
//! many of them landed today and led to every landing of every cell, or
//! nowhere, so what this one landed was found only by reading them all.
//!
//! Each is a landing Landed lists (landed.rs), the newest first, and its
//! row is a door to that landing's own row in Landed (`landing/<key>`),
//! where its acts are: the launcher lends the row it holds for it, which
//! is one of the last day or of the day he is in, and the row of an older
//! one stands as a line that still opens its change. Twelve are listed,
//! and the rest fold to Landed whole, which lists every one by its day.
//! A thing that landed nothing has no row under its Landed, which then
//! steps nowhere: a door is offered only where it leads.

use std::collections::HashSet;

use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::clock;
use crate::delivered;
use crate::page::{self, Row};
use crate::ready;
use crate::spoken::Spoken;
use crate::survey::Cell;

/// How many of its landings a page lists, the newest first.
pub const LISTED_MOST: usize = 12;

/// The launcher's own Landed, which lists every landing.
pub const LANDED: &str = "landed";

/// The first part of the name of a landing's own row in Landed, its key
/// after it.
pub const LANDING: &str = "landing";

/// The kind of a landing's row on a page: no value to copy, as a figure
/// is, but a thing of its own found outside its place.
const KIND: &str = "landing";

/// The act that opens the change a landing merged, by the words Landed's
/// own row says it in.
const CHANGE: &str = "verb:agents:landed:change";

/// The landings of one thing, the newest first, and how many of them
/// landed today.
pub struct Its<'r> {
    landings: Vec<&'r Value>,
    today: usize,
}

impl<'r> Its<'r> {
    /// Those of Landed's `records` whose session goes by an address
    /// `theirs` says is the thing's, with `today` the date where he is.
    #[must_use]
    pub fn of(records: &'r [Value], today: &str, theirs: impl Fn(&str) -> bool) -> Self {
        let landings: Vec<&Value> = records
            .iter()
            .filter(|record| record["kind"] == "landed")
            .map(|record| &record["landed"])
            .filter(|landed| landed["session"]["address"].as_str().is_some_and(&theirs))
            .collect();
        let today = landings
            .iter()
            .filter(|landed| landed["day"] == today)
            .count();
        Self { landings, today }
    }

    /// Those of `cells`, a network's or a machine's, with today the day
    /// `now_ms` is in.
    #[must_use]
    pub fn of_cells(records: &'r [Value], now_ms: i64, cells: &[&Cell]) -> Self {
        // In capitals once, so each of Landed's thousands of records is
        // looked up rather than held against every cell.
        let cells = cells.iter().map(|cell| cell.address.to_ascii_uppercase());
        let cells: HashSet<String> = cells.collect();
        let theirs = |by: &str| cells.contains(by) || cells.contains(&by.to_ascii_uppercase());
        Self::of(records, &clock::date_of(now_ms), theirs)
    }

    /// How many landed today.
    #[must_use]
    pub fn today(&self) -> usize {
        self.today
    }

    /// How many landed today as a page's Landed says it at its right;
    /// none where none did, which each page says in its own word.
    #[must_use]
    pub fn today_said(&self, spoken: &Spoken) -> Option<String> {
        let count = spoken.whole(self.today);
        (self.today > 0).then(|| spoken.say("agents/todayCount", &[("count", &count)]))
    }

    /// Their rows in `place` under the row keyed `parent`: the newest
    /// `LISTED_MOST`, then one row counting the rest, a step in to
    /// Landed.
    #[must_use]
    pub fn rows(&self, spoken: &Spoken, place: &str, parent: &str) -> Vec<Row> {
        let listed = self.landings.iter().take(LISTED_MOST);
        let mut rows: Vec<Row> = listed
            .filter_map(|landed| row(place, parent, landed))
            .collect();
        if self.landings.len() > LISTED_MOST {
            let count = spoken.whole(self.landings.len() - LISTED_MOST);
            let name = spoken.say("agents/moreCount", &[("count", &count)]);
            let mark = spoken.glyph("agents:landed").unwrap_or_default();
            let fold = page::fold(place, "landed:rest", &name, mark, LANDED).under(parent);
            rows.push(fold);
        }
        rows
    }

    /// A page's Landed, `part`, with their rows under it: it steps in to
    /// them, or nowhere where there are none.
    #[must_use]
    pub fn under(&self, spoken: &Spoken, place: &str, part: Row) -> Vec<Row> {
        let rows = self.rows(spoken, place, part.key());
        let part = if rows.is_empty() {
            part.acts(Vec::new())
        } else {
            part.acts(vec![page::step()])
        };
        std::iter::once(part).chain(rows).collect()
    }
}

/// One landing's row: named as Landed names it, saying when it landed,
/// a step in to its own row in Landed and, where it merged a change,
/// the act that opens it. None of one with no key, which Landed has no
/// row for.
fn row(place: &str, parent: &str, landed: &Value) -> Option<Row> {
    let key = landed["key"].as_str().filter(|key| !key.is_empty())?;
    let name = ["name", "what"]
        .iter()
        .find_map(|field| landed[*field].as_str().filter(|said| !said.is_empty()))
        .unwrap_or(key);
    let when = clock::ms_of(&landed["at"]).map(|at| time::at(at, Form::Came));
    let mut acts = vec![page::step_to(&ready::named(&[LANDING, key]))];
    if let Some(url) = landed["url"]
        .as_str()
        .filter(|url| delivered::is_a_page(url))
    {
        acts.push(json!({"key": CHANGE, "open": url}));
    }
    let row = Row::new(place, &format!("landed:{key}"), KIND, name)
        .under(parent)
        .side(when.into_iter().collect())
        .acts(acts);
    Some(row)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::contract;

    fn record(key: &str, address: &str, day: &str, url: &str) -> Value {
        json!({"key": format!("landed:agents:{key}"), "kind": "landed", "landed": {
            "key": key, "at": format!("{day}T10:00:00Z"), "name": format!("Landed {key}"),
            "url": url, "day": day, "session": {"address": address},
        }})
    }

    #[test]
    fn a_things_landings_are_its_own_each_a_door_to_its_row_in_landed() {
        let inputs = contract::inputs();
        let spoken = &inputs.words.places;
        let records = [
            record("b-2", "TIDE01", "2026-12-14", "https://example.org/2"),
            record("a/1", "TIDE01", "2026-12-13", ""),
            record("c-3", "REEF02", "2026-12-14", "https://example.org/3"),
            json!({"key": "try:agents:b-2", "kind": "try", "try": {"landing": "b-2"}}),
        ];
        let its = Its::of(&records, "2026-12-14", |address| address == "TIDE01");
        assert_eq!(its.today(), 1, "only what it landed today is counted");
        let rows = its.rows(spoken, "cell/TIDE01", "row:cell/TIDE01:landed");
        let rows: Vec<Value> = rows.into_iter().map(Row::made).collect();
        let said: Vec<(&str, Value)> = rows
            .iter()
            .map(|row| (row["key"].as_str().unwrap_or(""), row["acts"].clone()))
            .collect();
        assert_eq!(
            said,
            [
                (
                    "row:cell/TIDE01:landed:b-2",
                    json!([
                        {"key": "verb:more", "step": "rows", "to": "landing/b-2"},
                        {"key": "verb:agents:landed:change", "open": "https://example.org/2"},
                    ]),
                ),
                (
                    "row:cell/TIDE01:landed:a/1",
                    json!([{"key": "verb:more", "step": "rows", "to": "landing/a%2F1"}]),
                ),
            ],
            "another cell's landing and a try's record are no rows of this one's"
        );
        assert_eq!(rows[0]["parent"], "row:cell/TIDE01:landed");
        assert_eq!(
            (&rows[0]["name"], &rows[0]["kind"]),
            (&json!("Landed b-2"), &json!("landing"))
        );
        let nobody = Its::of(&records, "2026-12-14", |_| false);
        let part = page::part(spoken, "machine/heron", "landed");
        let alone = nobody.under(spoken, "machine/heron", part);
        let alone: Vec<Value> = alone.into_iter().map(Row::made).collect();
        assert_eq!(
            (alone.len(), &alone[0]["acts"]),
            (1, &json!([])),
            "a thing that landed nothing has no row under its Landed, which steps nowhere"
        );
    }

    #[test]
    fn past_twelve_a_things_landings_fold_to_landed_whole() {
        let inputs = contract::inputs();
        let spoken = &inputs.words.places;
        let records: Vec<Value> = (0..15)
            .map(|at| record(&format!("k-{at}"), "TIDE01", "2026-12-14", ""))
            .collect();
        let its = Its::of(&records, "2026-12-14", |_| true);
        let part = page::part(spoken, "machine/heron", "landed");
        let rows = its.under(spoken, "machine/heron", part);
        let rows: Vec<Value> = rows.into_iter().map(Row::made).collect();
        assert_eq!(rows.len(), 1 + LISTED_MOST + 1);
        assert_eq!(
            rows[0]["acts"],
            json!([{"key": "verb:more", "step": "rows"}]),
            "the part steps in to those under it"
        );
        let rest = &rows[1 + LISTED_MOST];
        assert_eq!(
            (&rest["kind"], &rest["name"], &rest["acts"][0]["to"]),
            (&json!("fold"), &json!("3 More"), &json!("landed")),
            "the rest are counted on one row that steps to Landed, which lists them all"
        );
    }

    // A network's and a machine's Landed said a count and led nowhere.
    #[test]
    fn a_networks_and_a_machines_landed_list_their_cells_landings_and_none_leads_nowhere() {
        let landed = |place: &str| {
            let made = contract::made(place, &[]);
            let part = made[&format!("row:{place}:landed")]["row"].clone();
            let under = made.values().map(|record| &record["row"]);
            let under = under.filter(|row| row["parent"] == format!("row:{place}:landed"));
            let mut keys: Vec<String> = under
                .filter(|row| row["kind"] == KIND && row["acts"][0]["step"] == "rows")
                .filter_map(|row| row["acts"][0]["to"].as_str().map(str::to_owned))
                .collect();
            keys.sort();
            (part["side"][0]["said"].clone(), part["acts"].clone(), keys)
        };
        let steps = json!([{"key": "verb:more", "step": "rows"}]);
        let herons = vec![
            "landing/s-reef02 kelp#39 2026-12-13T11%3A00%3A00Z".to_owned(),
            "landing/s-tide01 kelp#40 2026-12-13T13%3A00%3A00Z".to_owned(),
            "landing/s-tide01 kelp#41 2026-12-14T11%3A10%3A00Z".to_owned(),
        ];
        assert_eq!(
            landed("machine/heron"),
            (json!("1 today"), steps.clone(), herons.clone()),
            "a machine's Landed steps in to what the cells it holds landed, each a door"
        );
        assert_eq!(
            landed("network/ties.reef02"),
            (json!("1 today"), steps, herons),
            "and a network's to what its cells landed"
        );
        assert_eq!(
            landed("machine/dory"),
            (json!("none"), json!([]), Vec::new()),
            "one whose cells landed nothing says none and leads nowhere"
        );
    }
}
