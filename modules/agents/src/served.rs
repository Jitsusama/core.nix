//! What the daemon serves, record by record, in the launcher's one form
//! for every daemon's rows (Y2YBTS's ready-rows.md, as RTOIMQ's Google
//! rows first served it): one kind, `row`, each record keyed
//! `row:agents:<id>` with the row's fields under `row`, placed by a
//! spaced `order` the shell never sorts. A fold holds its members' keys,
//! each member saying the fold it's in, and each session's drawer is a
//! record of its own kind, `drawer`, watched by key while it's shown
//! and made only while a watch names it (`served_drawn.rs`).
//! Each making is held against the last, so a change sends only the
//! records that read differently and the keys gone, and a session whose
//! step alone moved sends nothing.
//!
//! A making is whole, of the rows or light ([`Tier`], floor.rs). A
//! light one makes only the kinds a watch is told of at once
//! ([`LIGHT`]), one of the rows makes the rows beside them, and each
//! is taken in place of the last's records of the kinds it makes
//! alone (`served_part.rs`); the rest, which cost most of a making
//! ([`WHOLE`]), stay as the last whole one served them, and are made
//! as a watch is told of them ([`costly`]). Only sessions already held
//! saying how they do are made light (weighed.rs's `doing`), and only
//! where no row is to come by it ([`Served::lacks`]): a record new to
//! a watch is told at once whatever its pace, so a row that may come
//! is made with the rows, and whatever else may bring a record is made
//! whole. What they say that none of [`LIGHT`] reads makes nothing
//! until a watch's pace asks (weighed.rs's `paced`).

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::figures::Item;
use crate::row::{Row, Shown};

#[path = "served_drawn.rs"]
mod drawn;
#[path = "served_part.rs"]
mod part;
pub use drawn::Drawn;
// The places that space their own rows read it here, beside `PLACE`.
pub use crate::spacing::SPACING;

/// The launcher's place the rows are in.
pub const PLACE: &str = "agents";

/// The kinds every making makes, light or whole: what the shell watches
/// at no pace while the launcher is shut, each acted on at once. A want
/// rings, an answer that reached nobody goes as he clears it, a kept yes
/// that passed a gate raised anew is said as it passes, an ask he
/// answered stays off what waits on him, a window is found by its
/// session, a cell shows on the bar and sessions reopen. What a
/// rehearsal asks no watch of his is told, and a hand answers it.
pub const LIGHT: [&str; 13] = [
    "reopen",
    "restoring",
    "to-reopen",
    "arrangement",
    "kept-places",
    crate::wants::KIND,
    crate::wants::kept::ungiven::KIND,
    crate::wants::kept::PASSED,
    crate::wants::kept::answer_held::KIND,
    crate::wants::rehearsed::KIND,
    crate::windows::KIND,
    crate::cells::KIND,
    crate::starts::KIND,
];

/// The kinds only a whole making makes: the rows, each session's
/// drawer, Recent, Landed with each landing's drawer, and the talks.
pub const WHOLE: [&str; 8] = [
    "row",
    "drawer",
    "recent",
    "try",
    "landed",
    "landed-days",
    crate::landed::DRAWER,
    "talks",
];

/// Whether a watch of `kind` in `place`, or in every place where it
/// names none, is told of what only a whole making makes, so that its
/// telling says when one is made (daemon-serve's `told_in`). The
/// mycelium's places serve rows and drawers of their own in theirs,
/// which no making here makes. A landing's drawer and a day of Landed
/// say nothing of when either, though a whole making makes them: the
/// shell watches a landing's drawer by its key with no pace and keeps
/// that watch once the launcher is shut (Agents.qml's
/// `landingDrawersAhead`), where nothing shows it, and a day in the
/// place of its date; and while either shows, the launcher is open
/// and its watch of the rows has no pace. Nor do the talks: they read
/// his talks and the inboxes alone (inputs.rs's `talks_served`), and
/// either moving is made whole as soon as the floor lets it
/// (weighed.rs's `Moved::More`), so no making between tells a watch of
/// them anything. The map's page watches them alone, in no place and
/// at no pace, for as long as it is open (local-sites' feed `agents`),
/// and while that set the pace every making at rest was whole.
pub fn costly(kind: &str, place: Option<&str>) -> bool {
    let here = place.is_none_or(|place| place == PLACE);
    let apart = [crate::landed::DRAWER, crate::inboxes::KIND];
    here && !apart.contains(&kind) && WHOLE.contains(&kind)
}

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
    /// again leaves served without reading them (`take`), each shared
    /// with its making, so one kept is not read (landed/apart.rs).
    landed: Arc<Vec<Arc<Value>>>,
    /// Where each of Landed's records is in `landed`, by key: an index
    /// rather than a copy, which held 24 MB more than the daemon had
    /// before (2026-11-16).
    landed_at: BTreeMap<String, usize>,
    /// The sessions whose drawers are made for it, and those drawn as
    /// a watch first named them (`served_drawn.rs`).
    drawing: drawn::Drawing,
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

    /// Whether a record of `kind` is among them: one that reads
    /// otherwise, or one gone, whose key its kind begins.
    pub fn holds(&self, kind: &str) -> bool {
        let gone = |key: &String| key.split(':').next() == Some(kind);
        self.changed.iter().any(|one| one["kind"] == kind) || self.gone.iter().any(gone)
    }
}

/// One making: every row's record in the order they're shown, not yet
/// given its `order`.
#[derive(Debug, Default)]
pub struct Made {
    rows: Vec<Value>,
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
    landed: Arc<Vec<Arc<Value>>>,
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
    /// How much of what is served it holds.
    tier: Tier,
}

/// How much a making makes: every record, the rows with what a watch
/// is told of at once, or that alone ([`LIGHT`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
    #[default]
    Whole,
    Rows,
    /// What is told at once alone, made in place of the rows where
    /// each one laid is served and each one served is laid
    /// (`served_part.rs`'s `differs`): no making says it of itself,
    /// only the floor of the one it let run.
    Laid,
    Light,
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
    pub fn with_landed(self, landed: Arc<Vec<Arc<Value>>>) -> Self {
        Self { landed, ..self }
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

    /// The same, as a making of the rows: its rows and the kinds every
    /// making makes, taken in place of those alone.
    #[must_use]
    pub fn of_rows(self) -> Self {
        let tier = Tier::Rows;
        Self { tier, ..self }
    }
}

fn key_of(id: &str) -> String {
    format!("row:{PLACE}:{id}")
}

/// The key of a row named as the rows name themselves (row.rs's
/// `laid`).
fn key_as_laid(row: &str) -> String {
    let id = row
        .strip_prefix("agent:")
        .or_else(|| row.strip_prefix("agents:"));
    key_of(id.unwrap_or(row))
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

/// A making of every row shown.
pub fn made(shown: &[Shown]) -> Made {
    let mut rows = Vec::new();
    laid(shown, None, &mut rows);
    Made {
        rows,
        drawers: Vec::new(),
        reopens: Vec::new(),
        recent: Vec::new(),
        landed: Arc::default(),
        windows: Vec::new(),
        cells: Vec::new(),
        wants: Vec::new(),
        talks: Vec::new(),
        starts: Vec::new(),
        tier: Tier::Whole,
    }
}

/// A light making, with none of its records yet: those of the kinds
/// every making makes ([`LIGHT`]) are given it as a whole one's are.
pub fn light() -> Made {
    Made {
        tier: Tier::Light,
        ..Made::default()
    }
}

impl Served {
    /// A record as last served.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.records
            .get(key)
            .or_else(|| Some(&*self.landed[*self.landed_at.get(key)?]))
    }

    /// Every record as last served, Landed's last, as a case reads them:
    /// the daemon's own readers want none of Landed's (`but_landed`).
    #[cfg(test)]
    pub fn all(&self) -> impl Iterator<Item = &Value> {
        let landed = self.landed_at.values().map(|at| &*self.landed[*at]);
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
    pub fn landed(&self) -> &Arc<Vec<Arc<Value>>> {
        &self.landed
    }

    /// Whether a row a whole making would lay, named as the rows name
    /// themselves (row.rs's `laid`), is not served: one to come, which
    /// a watch is told of at once whatever its pace, so a light making
    /// that finds one gives way to one of the rows.
    pub fn lacks(&self, rows: &[String]) -> bool {
        let held = |row: &String| self.records.contains_key(&key_as_laid(row));
        !rows.iter().all(held)
    }

    /// Takes a making in place of the last, each row given its `order`
    /// against what it had before, answering what moved. Landed's records
    /// the last making served too stay as they are, unread and unmoved:
    /// there were 4,997 of them on Joel's laptop, 2.9 MB, and reading each
    /// against itself about once a second, as sessions moved, was a
    /// quarter of the daemon's work while it kept 49% of a core busy
    /// (perf, 2026-11-16). Of Landed's records made anew, one shared
    /// with the last served is the same record and is not read either:
    /// the records of five thousand landings read against themselves
    /// took 20 ms here (`cargo test --release`, 2026-12-18).
    pub fn take(&mut self, made: Made) -> Moved {
        if made.tier != Tier::Whole {
            return self.take_part(made);
        }
        let mut records = self.ordered(made.rows);
        let wholes = made
            .drawers
            .into_iter()
            .chain(made.reopens)
            .chain(made.recent)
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
        if !Arc::ptr_eq(&made.landed, &self.landed) {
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
                    .map(|(_, at)| Value::clone(&made.landed[*at])),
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

    // The shut launcher watches a landing's drawer by its key at no
    // pace, the map's page watches the talks alone at none, and the
    // places serve rows of their own.
    #[test]
    fn only_a_watch_of_what_a_whole_making_makes_here_sets_its_pace() {
        let asked = [
            ("row", Some(PLACE)),
            ("drawer", Some(PLACE)),
            ("recent", None),
            ("talks", None),
            ("talks", Some(PLACE)),
            ("row", Some("cell")),
            ("want", Some(PLACE)),
            ("landed-drawer", Some(PLACE)),
            ("landed", Some("2026-12-15")),
            ("summary", None),
        ];
        assert_eq!(
            asked.map(|(kind, place)| costly(kind, place)),
            [
                true, true, true, false, false, false, false, false, false, false
            ],
            "the rows, a drawer and Recent in every place do; the talks in any, a \
             place's own row, a want, a landing's drawer, a day of Landed and a \
             summary don't"
        );
        assert_eq!(LIGHT.iter().find(|kind| WHOLE.contains(kind)), None);
    }

    #[test]
    fn a_row_is_served_in_the_launchers_form() {
        let mut served = Served::default();
        served.take(made(&[row("P", "working")]));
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
        other.take(made(&[waiting]));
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
        later.take(made(&[put_off]));
        assert_eq!(
            later.get("row:agents:X").expect("its row")["row"]["held"]["rank"].as_u64(),
            Some(1),
            "put off, it ranks with those working, not those needing him"
        );
    }

    #[test]
    fn landings_made_once_stay_served_until_made_anew() {
        let landing = |at: &str| Arc::new(json!({"key": format!("landed:{at}"), "kind": "landed"}));
        let once = Arc::new(vec![landing("o#1"), landing("o#2")]);
        let mut served = Served::default();
        let first = served.take(made(&[]).with_landed(Arc::clone(&once)));
        assert_eq!(first.changed.len(), 2, "both landings");
        let again = served.take(made(&[row("P", "working")]).with_landed(Arc::clone(&once)));
        assert_eq!(
            (again.changed.len(), again.gone.len()),
            (1, 0),
            "only the new row moved; the landings stay served"
        );
        assert!(served.get("landed:o#2").is_some(), "a landing kept over");
        let anew =
            served.take(made(&[row("P", "working")]).with_landed(Arc::new(vec![landing("o#1")])));
        assert_eq!(
            (anew.changed.len(), anew.gone),
            (0, vec!["landed:o#2".to_owned()]),
            "made anew, the one no longer landed goes and the same one moves nothing"
        );
        let reworded = json!({"key": "landed:o#1", "kind": "landed", "what": "Reworded"});
        let changed = served.take(
            made(&[row("P", "working")]).with_landed(Arc::new(vec![Arc::new(reworded.clone())])),
        );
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
            ..made(&[row("P", "working")]).with_landed(Arc::new(vec![Arc::new(landing)]))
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
                vec!["agent-window".to_owned(), "row".to_owned()],
                vec![
                    "agent-window".to_owned(),
                    "landed".to_owned(),
                    "row".to_owned()
                ]
            ),
            "but Landed's, then all"
        );
    }

    #[test]
    fn a_fold_holds_its_members_keys_and_each_says_its_fold() {
        let mut served = Served::default();
        served.take(made(&[
            row("O", "working"),
            fold(vec![row("A", ""), row("B", "")]),
        ]));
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
        let first = served.take(made(&[row("O", "working"), row("P", "")]));
        assert_eq!(first.changed.len(), 2, "both rows, the first time");
        assert!(
            served
                .take(made(&[row("O", "working"), row("P", "")]))
                .is_empty(),
            "a making that reads the same sends nothing"
        );
        let moved = served.take(made(&[row("O", "listening")]));
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(keys, [json!("row:agents:O")]);
        assert_eq!(moved.gone, ["row:agents:P"]);
    }

    #[test]
    fn one_row_moving_sends_that_row_alone() {
        let mut served = Served::default();
        served.take(made(&[row("A", ""), row("B", ""), row("C", "")]));
        let moved = served.take(made(&[row("C", ""), row("A", ""), row("B", "")]));
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        assert_eq!(
            keys,
            [json!("row:agents:C")],
            "C moved to the front, A and B kept theirs"
        );
        assert_eq!(orders(&served, &["C", "A", "B"]), [0, 1024, 2048]);
        served.take(made(&[
            row("C", ""),
            row("D", ""),
            row("A", ""),
            row("B", ""),
        ]));
        assert_eq!(
            orders(&served, &["C", "D", "A", "B"]),
            [0, 512, 1024, 2048],
            "D between"
        );
    }

    // A row to come is told at once, and what a whole making makes
    // beside the rows is most of its cost.
    #[test]
    fn a_making_of_the_rows_takes_them_and_leaves_the_rest_as_served() {
        let mut served = Served::default();
        let whole =
            |kind: &str, of: &str| json!({"key": format!("{kind}:agents:{of}"), "kind": kind});
        let first = made(&[row("A", ""), row("B", "")])
            .with_drawers(vec![whole("drawer", "A"), whole("drawer", "B")])
            .with_recent(vec![whole("recent", "Z")])
            .with_wants(vec![whole("want", "A")]);
        served.take(first);
        let rows = made(&[row("C", ""), row("A", "")]).of_rows();
        let moved = served.take(rows.with_wants(vec![whole("want", "C")]));
        let keys: Vec<_> = moved.changed.iter().map(|one| one["key"].clone()).collect();
        let kept = ["drawer:agents:B", "recent:agents:Z"].map(|key| served.get(key).is_some());
        assert_eq!(
            (keys, moved.gone, kept, orders(&served, &["C", "A"])),
            (
                vec![json!("row:agents:C"), json!("want:agents:C")],
                vec!["row:agents:B".to_owned(), "want:agents:A".to_owned()],
                [true, true],
                vec![0, 1024]
            ),
            "the row to come and the want told with it, C placed ahead of A as a whole \
             making places it; the row and the want gone; and the gone row's drawer \
             and Recent as served, until a whole making takes them"
        );
    }
}
