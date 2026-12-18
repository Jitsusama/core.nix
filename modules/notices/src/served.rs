//! What the daemon serves of the notices it holds, and what each making
//! moved of it: a record for each recent notice (notice.rs's recent),
//! the one in front (front.rs), and the rows of every one, a page of
//! them served in each paged place.
//!
//! A making answers only the records that read differently and the keys
//! that went, which the daemon's loop mends its watches with, and mends
//! in place the rows no watch is served, which a search or a `rows` ask
//! answers with. It gave every record again, and every row no watch is
//! served, at each change: with a thousand kept that was every row
//! copied three times over, 71 to 110 ms of each notice Joel let go,
//! before any watch was told (the daemon alone, 2026-12-18).

use std::collections::{BTreeMap, BTreeSet};

use ready_rows::kept::Moved;
use ready_rows::order::spaced;
use serde_json::{Value, json};

use crate::front;
use crate::held::Holding;
use crate::notice::Notice;
use crate::row::{self, Lent, Rows};
use crate::sender::Signs;

/// One place's records as last served, by key: each row's as
/// `{ "key", "kind": "row", "row" }`, its `order` in the row, and those
/// beside them as they were made. It's ready-rows' `Kept` for rows that
/// are lent and say whether they were made anew: one that wasn't, and
/// keeps its order, is neither copied nor weighed against what was
/// served, where `Kept` copied and weighed a page of each place at
/// every change, 17 ms of each notice Joel let go (2026-12-18).
#[derive(Default)]
struct Place {
    records: BTreeMap<String, Value>,
}

impl Place {
    /// Whether the place serves a record of this key.
    fn serves(&self, key: &str) -> bool {
        self.records.contains_key(key)
    }

    /// Takes a making: its rows in the order shown and the records
    /// beside them. Each row keeps the order it had where it can (see
    /// [`spaced`]), and `moved` is given what a watch must be told: the
    /// records that read differently, and the keys that went.
    fn take(&mut self, rows: &[Lent], beside: Vec<Value>, moved: &mut Moved) {
        let order = |key: &str| self.records.get(key)?.get("row")?.get("order")?.as_i64();
        let was: Vec<Option<i64>> = rows.iter().map(|row| order(key_of(row))).collect();
        let orders = spaced(&was);
        let mut records = BTreeMap::new();
        // A record made now is one to tell where it reads differently
        // from the one served under its key, or none was.
        let mut made = |records: &mut BTreeMap<String, Value>, served: &Self, record: Value| {
            let key = key_of(&record);
            if served.records.get(key) != Some(&record) {
                moved.changed.push(record.clone());
            }
            records.insert(key.to_owned(), record);
        };
        for ((lent, was), order) in rows.iter().zip(was).zip(orders) {
            let key = key_of(lent);
            let same = !lent.fresh && was == Some(order);
            if let Some((key, served)) = same.then(|| self.records.remove_entry(key)).flatten() {
                records.insert(key, served);
                continue;
            }
            let mut row = lent.row.clone();
            row["order"] = json!(order);
            let record = json!({ "key": key, "kind": "row", "row": row });
            made(&mut records, self, record);
        }
        for record in beside {
            made(&mut records, self, record);
        }
        // What's still held from before wasn't kept as it was: it was
        // made anew, above, or its key went.
        let went = self
            .records
            .keys()
            .filter(|key| !records.contains_key(*key));
        moved.gone.extend(went.cloned());
        self.records = records;
    }
}

/// A row's or a record's key, or "" where it has none.
fn key_of(record: &Value) -> &str {
    record["key"].as_str().unwrap_or("")
}

/// The records as served: one place's kept, so each row keeps its order.
#[derive(Default)]
pub struct Served {
    /// The machine it runs on, by its host name, which each notice's cell
    /// is stamped with when its sender named none (notice.rs's Cell).
    host: String,
    rows: Rows,
    places: [Place; 3],
    /// The notices Desktop showed when its rows were last made, kept there
    /// once read for as long as it's watched.
    looked: BTreeSet<u32>,
    /// The notices served as records when last made.
    recent: BTreeSet<u32>,
    /// The front's record as last made.
    front: Value,
}

impl Served {
    /// What's served on the machine named `host`, nothing made yet.
    pub fn on(host: String) -> Served {
        Served {
            host,
            ..Served::default()
        }
    }

    /// Lets every row made go, as when the desktop entries change, which
    /// may sign any notice anew: the next making makes each again, and
    /// answers those that then read differently.
    pub fn forget(&mut self) {
        self.rows.forget();
    }

    /// Makes what's served of `holding` at `now`, and answers what that
    /// moved: each notice's record with its card's sender and words
    /// beside it, of those still recent (notice.rs's recent), the front,
    /// and the rows of every one. One passing a day done with goes at the
    /// next change, as one comes or is read, rather than on a clock of
    /// its own. The rows of the paged places that no watch is served are
    /// mended into `unserved`, by key: those read past each page, the
    /// mixed place's and History's.
    pub fn make(
        &mut self,
        holding: &Holding,
        signs: &Signs,
        desktop_watched: bool,
        now: i64,
        unserved: &mut BTreeMap<String, Value>,
    ) -> Moved {
        let looked = if desktop_watched {
            std::mem::take(&mut self.looked)
        } else {
            BTreeSet::new()
        };
        let made = self.rows.make(holding.notices().iter(), signs, &looked);
        self.looked = row::shown(&made[1]);
        let mut moved = Moved::default();
        for (place, (rows, beside)) in self.places.iter_mut().zip(row::served(&made)) {
            place.take(&rows, beside, &mut moved);
        }
        let recent = holding.notices().iter().filter(|one| one.recent(now));
        let mut served = BTreeSet::new();
        for notice in recent {
            served.insert(notice.id);
            // One whose rows weren't made anew reads as it did, and its
            // record with it.
            if self.rows.fresh(notice.id) || !self.recent.contains(&notice.id) {
                moved.changed.push(self.record(notice));
            }
        }
        let went = self.recent.difference(&served);
        moved.gone.extend(went.copied().map(Notice::key_of));
        self.recent = served;
        let front = front::record(holding.notices());
        if front != self.front {
            moved.changed.push(front.clone());
            self.front = front;
        }
        self.unserve(unserved);
        moved
    }

    /// A notice's record, its card's sender and words beside it.
    fn record(&self, notice: &Notice) -> Value {
        let mut record = notice.record(&self.host);
        if let Some(card) = self.rows.card(notice.id).and_then(Value::as_object) {
            for (field, value) in card {
                record[field] = value.clone();
            }
        }
        record
    }

    /// Mends `unserved` to the paged places' rows their watches aren't
    /// served, as last made: one made anew, or not held there yet, is
    /// taken, and one served since or gone from the history is let go.
    fn unserve(&self, unserved: &mut BTreeMap<String, Value>) {
        let mixed = self.rows.mixed().map(|row| (row, &self.places[0]));
        let history = self.rows.history().map(|row| (row, &self.places[2]));
        let mut left = BTreeSet::new();
        for ((id, row), place) in mixed.chain(history) {
            let Some(key) = row["key"].as_str().filter(|key| !place.serves(key)) else {
                continue;
            };
            left.insert(key);
            if self.rows.fresh(id) || !unserved.contains_key(key) {
                unserved.insert(key.to_owned(), row.clone());
            }
        }
        unserved.retain(|key, _| left.contains(key.as_str()));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use windows::entries::Entries;

    use super::*;
    use crate::daemon::{Sent, State};
    use crate::judged::Judge;
    use crate::row::PAGE;
    use crate::sender::{Marks, Senders};

    /// A state of the case's own, its folder never made: nothing here
    /// reads Quiet's file but to find none, and no notice has pixels.
    fn state(name: &str) -> State {
        let folder = std::env::temp_dir().join(format!("notices-served-{name}"));
        State::new(
            Holding::default(),
            Judge::default(),
            folder.join("quiet"),
            folder.join("pictures"),
        )
    }

    fn arrives(state: &mut State, summary: &str, now: i64) -> u32 {
        let sent = Sent {
            app: "Slack".into(),
            summary: summary.into(),
            body: "hi there".into(),
            expire: -1,
            ..Sent::default()
        };
        state.notify(sent, now)
    }

    fn asked(state: &mut State, ask: &Value, now: i64) {
        let (answer, changed) = state.ask(ask, now);
        assert_eq!(answer["done"], true, "{ask} was refused");
        assert!(changed, "{ask} changed nothing");
    }

    /// One making of what `state` holds, as the daemon's loop makes it,
    /// answering what moved by its keys, those changed and those gone.
    fn making(served: &mut Served, state: &mut State, now: i64) -> (Vec<String>, Vec<String>) {
        let (senders, marks) = (Senders::default(), Marks::default());
        let (entries, words) = (Entries::from_texts([]), crate::words::tests::core());
        let signs = Signs {
            senders: &senders,
            marks: &marks,
            entries: &entries,
            words: &words,
        };
        let moved = served.make(&state.holding, &signs, false, now, &mut state.unserved);
        let key = |record: &Value| record["key"].as_str().unwrap_or("").to_owned();
        let mut changed: Vec<String> = moved.changed.iter().map(key).collect();
        changed.sort();
        (changed, moved.gone)
    }

    /// A history past both pages: a page and five more read, then three
    /// unread, the newest last, each a minute after the one before.
    fn kept_past_a_page(state: &mut State) -> (Vec<u32>, i64) {
        const MINUTE: i64 = 60_000;
        let read = i64::try_from(PAGE).expect("a page fits") + 5;
        let mut ids = Vec::new();
        for at in 1..=read + 3 {
            ids.push(arrives(state, &format!("Message {at}"), at * MINUTE));
        }
        let old: Vec<u32> = ids.iter().take(PAGE + 5).copied().collect();
        asked(
            state,
            &json!({"ask": "mark", "notices": old}),
            (read + 4) * MINUTE,
        );
        asked(
            state,
            &json!({"ask": "dismiss", "notices": old}),
            (read + 4) * MINUTE,
        );
        (ids, (read + 5) * MINUTE)
    }

    #[test]
    fn one_let_go_among_many_moves_its_own_records_and_no_others() {
        let (mut state, mut served) = (state("let-go"), Served::on("here".into()));
        let (ids, now) = kept_past_a_page(&mut state);
        let (first, gone) = making(&mut served, &mut state, now);
        // Every recent notice's record, the front, and in each place the
        // rows served with what's beside them: every row of Desktop's
        // three, a page and the unread of the mixed place's, and a page
        // of History's, each of those two with its summary.
        let all = ids.len();
        let wanted = all + 1 + 3 + (PAGE + 3 + 1) + (PAGE + 1);
        assert_eq!(first.len(), wanted, "the first making is told whole");
        assert!(gone.is_empty(), "nothing was told before: {gone:?}");
        assert_eq!(state.unserved.len(), 10, "five past each page");

        let newest = ids[all - 1];
        asked(
            &mut state,
            &json!({"ask": "dismiss", "notices": [newest]}),
            now,
        );
        let (changed, gone) = making(&mut served, &mut state, now);
        assert_eq!(
            changed,
            [
                "front:notices".to_owned(),
                format!("notice:{newest}"),
                format!("row:notices-desktop:{newest}"),
                format!("row:notices:{newest}"),
            ],
            "its record and its rows where it stays, and the front, which it left: \
             unread still, it's on Desktop and in no History, and counted as it was"
        );
        assert!(
            gone.is_empty(),
            "let go unread, it leaves no place: {gone:?}"
        );

        // Read, it leaves Desktop for History, whose page lets its
        // oldest go, as the mixed place's does: one row each, by key.
        asked(
            &mut state,
            &json!({"ask": "mark", "notices": [newest]}),
            now,
        );
        let (changed, gone) = making(&mut served, &mut state, now);
        let oldest_paged = ids[5];
        assert_eq!(
            changed,
            [
                format!("notice:{newest}"),
                format!("row:notices-history:{newest}"),
                format!("row:notices:{newest}"),
                "summary:notices".to_owned(),
                "summary:notices-history".to_owned(),
            ],
            "its record, its rows, and the counts that moved"
        );
        assert_eq!(
            gone,
            [
                format!("row:notices:{oldest_paged}"),
                format!("row:notices-desktop:{newest}"),
                format!("row:notices-history:{oldest_paged}"),
            ],
            "its Desktop row, and the row each page let go"
        );
        assert_eq!(state.unserved.len(), 12, "six past each page now");
        let history = format!("row:notices-history:{oldest_paged}");
        assert_eq!(
            state.unserved.get(&history).map(|row| &row["key"]),
            Some(&json!(history)),
            "the row a page let go is one a `rows` ask answers with"
        );
    }

    #[test]
    fn a_making_with_nothing_changed_moves_nothing() {
        let (mut state, mut served) = (state("same"), Served::on("here".into()));
        let (_, now) = kept_past_a_page(&mut state);
        making(&mut served, &mut state, now);
        let (changed, gone) = making(&mut served, &mut state, now);
        assert!(changed.is_empty(), "something was given again: {changed:?}");
        assert!(gone.is_empty(), "nothing went: {gone:?}");
    }

    #[test]
    fn one_done_with_a_day_ago_is_no_record_at_the_next_making() {
        const DAY: i64 = 86_400_000;
        let (mut state, mut served) = (state("day"), Served::on("here".into()));
        let id = arrives(&mut state, "Old", 1_000);
        asked(&mut state, &json!({"ask": "mark", "notices": [id]}), 2_000);
        asked(
            &mut state,
            &json!({"ask": "dismiss", "notices": [id]}),
            2_000,
        );
        let (changed, _) = making(&mut served, &mut state, 3_000);
        assert!(changed.contains(&format!("notice:{id}")), "{changed:?}");
        let (changed, gone) = making(&mut served, &mut state, 3_000 + DAY);
        assert!(
            changed.is_empty(),
            "its rows stay as they were: {changed:?}"
        );
        assert_eq!(gone, [format!("notice:{id}")], "its record goes");
        // Forgotten and made anew, it's given again only where it's served.
        served.forget();
        let (changed, gone) = making(&mut served, &mut state, 3_000 + DAY);
        assert!(!changed.contains(&format!("notice:{id}")), "{changed:?}");
        assert!(gone.is_empty(), "nothing more went: {gone:?}");
    }
}
