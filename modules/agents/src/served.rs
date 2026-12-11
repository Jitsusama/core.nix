//! What the daemon serves, record by record, in the launcher's one form
//! for every daemon's rows (Y2YBTS's ready-rows.md, as RTOIMQ's Google
//! rows first served it): one kind, `row`, each record keyed
//! `row:agents:<id>` with the row's fields under `row`, placed by a
//! spaced `order` the shell never sorts. A fold holds its members' keys,
//! each member saying the fold it's in, and how the sessions stand
//! together is a record of its own kind, `summary`, read by its key, as
//! each session's drawer is, `drawer`, watched by key while it's shown.
//! Each making is held against the last, so a change sends only the
//! records that read differently and the keys gone, and a session whose
//! step alone moved sends nothing.

use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::{Map, Value, json};

use crate::figures::Item;
use crate::row::{Row, Shown};
use crate::spacing::spaced;
// The places that space their own rows read it here, beside `PLACE`.
pub use crate::spacing::SPACING;

/// The launcher's place the rows are in.
pub const PLACE: &str = "agents";
/// The key of the record saying how the sessions stand together, its
/// kind's own, since it's no row and is read where Agents' row is, home
/// included.
pub const SUMMARY: &str = "summary:agents";

/// What moved from `was` to `now`: the records that read differently,
/// whole, and the keys gone.
fn between(was: &BTreeMap<String, Value>, now: &BTreeMap<String, Value>) -> Moved {
    Moved {
        changed: now
            .iter()
            .filter(|(key, record)| was.get(*key) != Some(record))
            .map(|(_, record)| record.clone())
            .collect(),
        gone: was
            .keys()
            .filter(|key| !now.contains_key(*key))
            .cloned()
            .collect(),
    }
}

/// The records as last served, by key.
#[derive(Debug, Default)]
pub struct Served {
    /// Every record but Landed's.
    records: BTreeMap<String, Value>,
    /// Landed's records as last taken, which a making serving the same
    /// again leaves served without reading them (`take`).
    landed: Rc<Vec<Value>>,
    /// Where each of Landed's records is in `landed`, by key: an index
    /// rather than a copy, which held 24 MB more than the daemon had
    /// before (2026-11-16).
    landed_at: BTreeMap<String, usize>,
}

/// What a making moved: the records that read differently, whole, and
/// the keys gone.
#[derive(Debug, Default, PartialEq)]
pub struct Moved {
    pub changed: Vec<Value>,
    pub gone: Vec<String>,
}

impl Moved {
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.gone.is_empty()
    }
}

/// One making: every row's record in the order they're shown, not yet
/// given its `order`, and the summary's.
#[derive(Debug, Default)]
pub struct Made {
    rows: Vec<Value>,
    summary: Value,
    /// Each session's drawer, a whole record, sent only to a watch that
    /// names its key (drawer.rs).
    drawers: Vec<Value>,
    /// Each session there is to reopen, a whole record (reopen.rs).
    reopens: Vec<Value>,
    /// Each session Recent lists, a whole record (recent.rs).
    recent: Vec<Value>,
    /// Each landing Landed lists, and how many landed each day, whole
    /// records (landed.rs), shared with the making they were made in, so
    /// one that made none afresh serves the same (inputs.rs's landed).
    landed: Rc<Vec<Value>>,
    /// Each closed orchestrator, a whole record (closed.rs).
    closed: Vec<Value>,
    /// Which window each session here is in, a whole record (windows.rs).
    windows: Vec<Value>,
    /// Which live session each cell is now, a whole record (cells.rs).
    cells: Vec<Value>,
    /// What each session asks Joel, a whole record (wants.rs).
    wants: Vec<Value>,
    /// Each session's talks as the launcher shows them, a whole record
    /// (inboxes.rs).
    talks: Vec<Value>,
    /// Each start that ended and isn't told, a whole record (starts.rs).
    starts: Vec<Value>,
}

impl Made {
    /// The same, with each session's drawer beside its rows.
    #[must_use]
    pub fn with_drawers(self, drawers: Vec<Value>) -> Self {
        Self { drawers, ..self }
    }

    /// The same, with every session there is to reopen beside its rows.
    #[must_use]
    pub fn with_reopens(self, reopens: Vec<Value>) -> Self {
        Self { reopens, ..self }
    }

    /// The same, with every session Recent lists beside its rows.
    #[must_use]
    pub fn with_recent(self, recent: Vec<Value>) -> Self {
        Self { recent, ..self }
    }

    /// The same, with every landing Landed lists beside its rows.
    #[must_use]
    pub fn with_landed(self, landed: Rc<Vec<Value>>) -> Self {
        Self { landed, ..self }
    }

    /// The same, with every closed orchestrator beside its rows.
    #[must_use]
    pub fn with_closed(self, closed: Vec<Value>) -> Self {
        Self { closed, ..self }
    }

    /// The same, with which window each session here is in.
    #[must_use]
    pub fn with_windows(self, windows: Vec<Value>) -> Self {
        Self { windows, ..self }
    }

    /// The same, with which live session each cell is now.
    #[must_use]
    pub fn with_cells(self, cells: Vec<Value>) -> Self {
        Self { cells, ..self }
    }

    /// The same, with what each session asks Joel.
    #[must_use]
    pub fn with_wants(self, wants: Vec<Value>) -> Self {
        Self { wants, ..self }
    }

    /// The same, with each session's talks as the launcher shows them.
    #[must_use]
    pub fn with_talks(self, talks: Vec<Value>) -> Self {
        Self { talks, ..self }
    }

    /// The same, with each start that ended and isn't told.
    #[must_use]
    pub fn with_starts(self, starts: Vec<Value>) -> Self {
        Self { starts, ..self }
    }

    /// The same, with the top level's rows after Agents' own (top.rs),
    /// each given its `order` as theirs are.
    #[must_use]
    pub fn with_top(mut self, top: Vec<Value>) -> Self {
        self.rows.extend(top);
        self
    }
}

fn key_of(id: &str) -> String {
    format!("row:{PLACE}:{id}")
}

fn items(items: &[Item]) -> Value {
    json!(
        items
            .iter()
            .map(|item| json!({"said": item.said, "keep": item.keep}))
            .collect::<Vec<_>>()
    )
}

/// A session's row in the launcher's form: its acts by their verbs' keys,
/// each with the ask that does it, the line the shell sends back (with
/// its own id) as it is; and what
/// only Agents reads, how it's found, its note, what it asks him where
/// that can be shown (`asked`), how it stands and where
/// that comes in the one order (`rank`), what Return does and itself
/// ranked flat, held.
fn session(row: &Row, fold: Option<&str>) -> Value {
    let address = row.key.trim_start_matches("agent:");
    let acts: Vec<Value> = row.acts.iter().map(|id| row.act(id)).collect();
    let mut held = json!({
        "also": row.also, "note": row.note, "asked": row.asked,
        "state": row.state, "doing": row.doing,
        "mark": row.mark, "markHue": row.mark_hue, "waitsOnJoel": row.waits_on_joel,
        "rank": crate::standing::rank(if row.waits_on_joel { "needs" } else { row.counts_as() }),
        "gone": row.gone,
        "orchestrates": row.orchestrates,
        "returns": format!("verb:agent:{}", row.returns),
        "ranked": {"note": row.ranked.note, "side": items(&row.ranked.side_items),
            "belongs": row.ranked.belongs},
    });
    if let Some(fold) = fold {
        held["fold"] = json!(fold);
    }
    let mut record = json!({
        "key": key_of(address), "row": row.key, "place": PLACE, "kind": "session",
        "name": row.name, "glyph": row.glyph, "hue": row.hue, "depth": row.depth,
        "side": items(&row.side_items), "acts": acts, "held": held,
    });
    if let Some(talk) = &row.talk {
        record["talk"] = talk.clone();
    }
    record
}

/// Every row of `shown`, a fold's members after it, in the order shown.
fn laid(shown: &[Shown], fold: Option<&str>, rows: &mut Vec<Value>) {
    for one in shown {
        match one {
            Shown::Session(row) => rows.push(session(row, fold)),
            Shown::Fold(folded) => {
                let key = key_of(folded.key.trim_start_matches("agents:"));
                let members: Vec<String> = folded
                    .held
                    .iter()
                    .map(|member| key_of(member.key().trim_start_matches("agent:")))
                    .collect();
                rows.push(json!({
                    "key": key, "row": folded.key, "place": PLACE, "kind": "fold",
                    "name": folded.name, "glyph": folded.glyph, "hue": folded.hue,
                    "depth": folded.depth, "side": [], "acts": [],
                    "held": {"members": members},
                }));
                laid(&folded.held, Some(&key), rows);
            }
        }
    }
}

/// A making of every row shown, and how the sessions stand together.
pub fn made(shown: &[Shown], summary: &str) -> Made {
    let mut rows = Vec::new();
    laid(shown, None, &mut rows);
    let summary = json!({"place": PLACE, "said": summary});
    Made {
        rows,
        summary,
        drawers: Vec::new(),
        reopens: Vec::new(),
        recent: Vec::new(),
        landed: Rc::default(),
        closed: Vec::new(),
        windows: Vec::new(),
        cells: Vec::new(),
        wants: Vec::new(),
        talks: Vec::new(),
        starts: Vec::new(),
    }
}

impl Served {
    /// A record as last served.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.records
            .get(key)
            .or_else(|| Some(&self.landed[*self.landed_at.get(key)?]))
    }

    /// Every record as last served, Landed's last, as a case reads them:
    /// the daemon's own readers want none of Landed's (`but_landed`).
    #[cfg(test)]
    pub fn all(&self) -> impl Iterator<Item = &Value> {
        let landed = self.landed_at.values().map(|at| &self.landed[*at]);
        self.records.values().chain(landed)
    }

    /// Every record as last served but Landed's, for a reader that wants
    /// none of those: there are thousands of them, and the two readers
    /// that passed over each at every move to find their few took 8% of
    /// the daemon's work with them in (perf, 2026-12-07).
    pub fn but_landed(&self) -> impl Iterator<Item = &Value> {
        self.records.values()
    }

    /// Landed's records as last served.
    pub fn landed(&self) -> &Rc<Vec<Value>> {
        &self.landed
    }

    /// Takes a making in place of the last, each row given its `order`
    /// against what it had before, answering what moved. Landed's records
    /// the last making served too stay as they are, unread and unmoved:
    /// there were 4,997 of them on Joel's laptop, 2.9 MB, and reading each
    /// against itself about once a second, as sessions moved, was a
    /// quarter of the daemon's work while it kept 49% of a core busy
    /// (perf, 2026-11-16).
    pub fn take(&mut self, made: Made) -> Moved {
        let was: Vec<Option<i64>> = made
            .rows
            .iter()
            .map(|row| {
                let key = row["key"].as_str().unwrap_or("");
                self.records
                    .get(key)
                    .and_then(|was| was["row"]["order"].as_i64())
            })
            .collect();
        let mut records = BTreeMap::new();
        for (mut row, order) in made.rows.into_iter().zip(spaced(&was)) {
            row["order"] = json!(order);
            let key = row["key"].as_str().unwrap_or("").to_owned();
            // Built by hand, since `json!` would write the row out anew
            // rather than move it: 7% of the daemon's work (perf,
            // 2026-11-16).
            let record = Map::from_iter([
                ("key".to_owned(), json!(key)),
                ("kind".to_owned(), json!("row")),
                ("row".to_owned(), row),
            ]);
            records.insert(key, Value::Object(record));
        }
        records.insert(
            SUMMARY.to_owned(),
            json!({"key": SUMMARY, "kind": "summary", "summary": made.summary}),
        );
        let wholes = made
            .drawers
            .into_iter()
            .chain(made.reopens)
            .chain(made.recent)
            .chain(made.closed)
            .chain(made.windows)
            .chain(made.cells)
            .chain(made.wants)
            .chain(made.talks)
            .chain(made.starts);
        for whole in wholes {
            if let Some(key) = whole["key"].as_str() {
                records.insert(key.to_owned(), whole);
            }
        }
        let mut moved = between(&self.records, &records);
        self.records = records;
        if !Rc::ptr_eq(&made.landed, &self.landed) {
            let landed_at: BTreeMap<String, usize> = made
                .landed
                .iter()
                .enumerate()
                .filter_map(|(at, whole)| Some((whole["key"].as_str()?.to_owned(), at)))
                .collect();
            let was = |key: &str| Some(&self.landed[*self.landed_at.get(key)?]);
            moved.changed.extend(
                landed_at
                    .iter()
                    .filter(|(key, at)| was(key) != Some(&made.landed[**at]))
                    .map(|(_, at)| made.landed[*at].clone()),
            );
            moved.gone.extend(
                self.landed_at
                    .keys()
                    .filter(|key| !landed_at.contains_key(*key))
                    .cloned(),
            );
            self.landed_at = landed_at;
            self.landed = made.landed;
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row::{Fold, Ranked};

    fn row(address: &str, side: &str) -> Shown {
        Shown::Session(Box::new(Row {
            key: format!("agent:{address}"),
            name: address.to_owned(),
            also: String::new(),
            glyph: "agent",
            mark: "agent",
            mark_hue: "program",
            hue: "program",
            side: side.to_owned(),
            side_items: vec![Item {
                said: side.to_owned(),
                keep: 3,
            }],
            note: String::new(),
            asked: String::new(),
            depth: 0,
            orchestrates: false,
            gone: false,
            waits_on_joel: false,
            unwanted: None,
            wants: None,
            state: "working",
            doing: "working".to_owned(),
            returns: "switch",
            acts: vec!["switch", "talk"],
            leaves: String::new(),
            talk: None,
            on_map: None,
            carries_home: None,
            ranked: Ranked {
                note: String::new(),
                side: side.to_owned(),
                side_items: Vec::new(),
                belongs: String::new(),
            },
        }))
    }

    fn fold(held: Vec<Shown>) -> Shown {
        Shown::Fold(Fold {
            key: "agents:fold:O".into(),
            name: "2 listening".into(),
            glyph: "agent",
            hue: "program",
            depth: 1,
            held,
        })
    }

    fn orders(served: &Served, keys: &[&str]) -> Vec<i64> {
        keys.iter()
            .map(|key| {
                served
                    .get(&key_of(key))
                    .and_then(|one| one["row"]["order"].as_i64())
                    .unwrap_or(-1)
            })
            .collect()
    }

    #[test]
    fn a_row_is_served_in_the_launchers_form() {
        let mut served = Served::default();
        served.take(made(&[row("P", "working")], "1 working"));
        let record = served.get("row:agents:P").expect("its row");
        assert_eq!(record["kind"], "row");
        let row = &record["row"];
        assert_eq!(
            (row["row"].as_str(), row["place"].as_str()),
            (Some("agent:P"), Some("agents"))
        );
        assert_eq!(row["side"], json!([{"said": "working", "keep": 3}]));
        assert_eq!(
            row["acts"][1],
            json!({"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "P"}})
        );
        assert_eq!(row["held"]["returns"], "verb:agent:switch");
        assert_eq!(
            (row["held"]["state"].as_str(), row["held"]["rank"].as_u64()),
            (Some("working"), Some(1)),
            "it says how it stands and where that comes, second after needing Joel"
        );
        assert_eq!(row["order"], SPACING);
        // One waiting on Joel wears his mark, and holds its own for For You (Now.qml);
        // parked with his want open, it ranks first all the same.
        let mut waiting = self::row("W", "parked");
        if let Shown::Session(one) = &mut waiting {
            (one.waits_on_joel, one.state) = (true, "parked");
            (one.glyph, one.hue) = ("waitsOnJoel", "alert");
            (one.mark, one.mark_hue) = ("shapeSquare", "warning");
        }
        let mut other = Served::default();
        other.take(made(&[waiting], "1 needs you"));
        let worn = &other.get("row:agents:W").expect("its row")["row"];
        assert_eq!(
            [
                &worn["glyph"],
                &worn["hue"],
                &worn["held"]["mark"],
                &worn["held"]["markHue"]
            ],
            ["waitsOnJoel", "alert", "shapeSquare", "warning"],
            "Agents draws Joel's mark; For You reads its own from held"
        );
        assert_eq!(
            (
                worn["held"]["state"].as_str(),
                worn["held"]["rank"].as_u64()
            ),
            (Some("parked"), Some(0)),
            "parked with his want open, it ranks with those needing him"
        );
        // Its want put off, it ranks as it would stand wanting nothing.
        let mut put_off = self::row("X", "needs");
        if let Shown::Session(one) = &mut put_off {
            (one.state, one.unwanted) = ("needs", Some(crate::standing::Stands::Working));
        }
        let mut later = Served::default();
        later.take(made(&[put_off], "1 working"));
        assert_eq!(
            later.get("row:agents:X").expect("its row")["row"]["held"]["rank"].as_u64(),
            Some(1),
            "put off, it ranks with those working, not those needing him"
        );
        assert_eq!(
            served
                .get(SUMMARY)
                .map(|one| one["summary"]["said"].clone()),
            Some(json!("1 working"))
        );
    }

    #[test]
    fn landings_made_once_stay_served_until_made_anew() {
        let landing = |at: &str| json!({"key": format!("landed:{at}"), "kind": "landed"});
        let once = Rc::new(vec![landing("o#1"), landing("o#2")]);
        let mut served = Served::default();
        let first = served.take(made(&[], "").with_landed(Rc::clone(&once)));
        assert_eq!(first.changed.len(), 3, "both landings and the summary");
        let again = served.take(made(&[row("P", "working")], "").with_landed(Rc::clone(&once)));
        assert_eq!(
            (again.changed.len(), again.gone.len()),
            (1, 0),
            "only the new row moved; the landings stay served"
        );
        assert!(served.get("landed:o#2").is_some(), "a landing kept over");
        let anew = served
            .take(made(&[row("P", "working")], "").with_landed(Rc::new(vec![landing("o#1")])));
        assert_eq!(
            (anew.changed.len(), anew.gone),
            (0, vec!["landed:o#2".to_owned()]),
            "made anew, the one no longer landed goes and the same one moves nothing"
        );
        let reworded = json!({"key": "landed:o#1", "kind": "landed", "what": "Reworded"});
        let changed = served
            .take(made(&[row("P", "working")], "").with_landed(Rc::new(vec![reworded.clone()])));
        assert_eq!(
            (changed.changed, changed.gone.len()),
            (vec![reworded], 0),
            "a landing made anew under the key it had, saying more, is told"
        );
    }

    // Who may hear a line and what's wanted of Joel were read from every
    // record served at each move, Landed's thousands among them, none of
    // which is a window's or a want.
    #[test]
    fn every_record_but_landeds_holds_each_row_and_whole_and_no_landing() {
        let landing = json!({"key": "landed:o#1", "kind": "landed"});
        let window = json!({"key": "agent-window:agents:P", "kind": "agent-window"});
        let mut served = Served::default();
        let made = Made {
            windows: vec![window],
            ..made(&[row("P", "working")], "").with_landed(Rc::new(vec![landing]))
        };
        served.take(made);
        let kinds = |records: Vec<&Value>| -> Vec<String> {
            let mut kinds: Vec<_> = records
                .iter()
                .filter_map(|one| one["kind"].as_str().map(str::to_owned))
                .collect();
            kinds.sort();
            kinds
        };
        assert_eq!(
            (
                kinds(served.but_landed().collect()),
                kinds(served.all().collect())
            ),
            (
                vec![
                    "agent-window".to_owned(),
                    "row".to_owned(),
                    "summary".to_owned()
                ],
                vec![
                    "agent-window".to_owned(),
                    "landed".to_owned(),
                    "row".to_owned(),
                    "summary".to_owned()
                ]
            ),
            "but Landed's, then all"
        );
    }

    #[test]
    fn a_fold_holds_its_members_keys_and_each_says_its_fold() {
        let mut served = Served::default();
        served.take(made(
            &[row("O", "working"), fold(vec![row("A", ""), row("B", "")])],
            "",
        ));
        let folded = &served.get("row:agents:fold:O").expect("the fold")["row"];
        assert_eq!(
            folded["held"]["members"],
            json!(["row:agents:A", "row:agents:B"])
        );
        assert_eq!(
            served
                .get("row:agents:A")
                .map(|a| a["row"]["held"]["fold"].clone()),
            Some(json!("row:agents:fold:O"))
        );
        assert_eq!(
            orders(&served, &["O", "fold:O", "A", "B"]),
            [1024, 2048, 3072, 4096]
        );
    }

    #[test]
    fn only_what_reads_differently_is_sent_again() {
        let mut served = Served::default();
        let first = served.take(made(&[row("O", "working"), row("P", "")], ""));
        assert_eq!(
            first.changed.len(),
            3,
            "both rows and the summary, the first time"
        );
        assert!(
            served
                .take(made(&[row("O", "working"), row("P", "")], ""))
                .is_empty(),
            "a making that reads the same sends nothing"
        );
        let moved = served.take(made(&[row("O", "listening")], ""));
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(keys, [json!("row:agents:O")]);
        assert_eq!(moved.gone, ["row:agents:P"]);
    }

    #[test]
    fn one_row_moving_sends_that_row_alone() {
        let mut served = Served::default();
        served.take(made(&[row("A", ""), row("B", ""), row("C", "")], ""));
        let moved = served.take(made(&[row("C", ""), row("A", ""), row("B", "")], ""));
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(
            keys,
            [json!("row:agents:C")],
            "C moved to the front, A and B kept theirs"
        );
        assert_eq!(orders(&served, &["C", "A", "B"]), [0, 1024, 2048]);
        served.take(made(
            &[row("C", ""), row("D", ""), row("A", ""), row("B", "")],
            "",
        ));
        assert_eq!(
            orders(&served, &["C", "D", "A", "B"]),
            [0, 512, 1024, 2048],
            "D between"
        );
    }
}
