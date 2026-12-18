//! One making after another: what the node says of its quests and its
//! sessions and what the asks file holds, each taken as it's heard, and
//! the records served made again only by what moved in what they read.
//!
//! The node says each session again whenever its presence is written,
//! and a presence carries what its session spends and how busy it is, so
//! a session reads otherwise at nearly every saying: at rest Joel's
//! laptop heard 46 such answers a minute over 384 sessions, none of them
//! only a time moved (XY9H5C, 2026-12-16). A row reads one thing of the
//! sessions, who holds its quest, so the rows are owed only once a
//! holder moves, or a quest's own record does: 4 of those 46 answers
//! moved a holder. One that does owes that quest's row alone, since who
//! holds a quest moves neither its place nor any other row. The asks and
//! what he looked at are read by What Moved alone, and a date coming due
//! moves nothing else, so each of those owes its record and no row. Made
//! whole at every answer, the 2,948 rows held 7.1% of a core at rest.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use daemon_serve::watch::Held;
use ready_rows::kept::{Kept, Moved};
use serde_json::Value;

use crate::folders;
use crate::holder::{self, Holder, Holding};
use crate::moved::{self, Ask, Looked};
use crate::parts::Parts;
use crate::quest::Quest;
use crate::search::Searched;
use crate::served::{self, Beside, Inputs};
use crate::words::Words;

/// What the node and the asks file last said, and the records made of it.
pub struct Making {
    home: String,
    words: Words,
    open: Held,
    ended: Held,
    sessions: Held,
    /// What each session holds, by its key, for those that hold a quest.
    holding: BTreeMap<String, Holding>,
    /// Who holds each quest, which is all a row reads of the sessions.
    holders: BTreeMap<String, Holder>,
    asks: Vec<Ask>,
    /// Whether a quest's record moved since the rows were made, which
    /// may move every row's place.
    rows_owed: bool,
    /// The quests whose holder moved since their rows were made.
    held_anew: BTreeSet<String>,
    /// Where each quest's record is, by its id, as of the rows last made
    /// whole: whether in the open list, and its key there.
    places: BTreeMap<String, (bool, String)>,
    /// Which quest each is a part of, as of the rows last made whole: a
    /// row reads how many of its parts are held up, so a part's holder
    /// moved owes the row above it too.
    parts: Parts,
    /// Whether an ask moved, he looked or a date came due since What
    /// Moved was made.
    moved_owed: bool,
    /// The open quests' rows as last made, in Quests' order.
    rows: Vec<Value>,
    /// The summary and the folders, as last made with the rows.
    beside: Vec<Value>,
    /// What Moved's record as last made.
    moved: Value,
    /// Whether anything was made yet: the first making makes the rows,
    /// whatever called for it, so the summary is served from the start.
    made_once: bool,
    kept: Kept,
    /// What a search finds among, made anew with the rows.
    searched: Arc<Mutex<Searched>>,
}

impl Making {
    /// Nothing heard yet, for quests whose folders are under `home`, said
    /// in `words`, a search finding among what `searched` holds.
    #[must_use]
    pub fn new(home: String, words: Words, searched: Arc<Mutex<Searched>>) -> Self {
        Self {
            home,
            words,
            open: Held::default(),
            ended: Held::default(),
            sessions: Held::default(),
            holding: BTreeMap::new(),
            holders: BTreeMap::new(),
            asks: Vec::new(),
            rows_owed: false,
            held_anew: BTreeSet::new(),
            places: BTreeMap::new(),
            parts: Parts::default(),
            moved_owed: false,
            rows: Vec::new(),
            beside: Vec::new(),
            moved: Value::Null,
            made_once: false,
            kept: Kept::default(),
            searched,
        }
    }

    /// Takes an answer to the watch of the open quests.
    pub fn open(&mut self, answer: &Value) {
        self.rows_owed |= !self.open.took(answer).is_empty();
    }

    /// Takes an answer to the watch of the ended quests.
    pub fn ended(&mut self, answer: &Value) {
        self.rows_owed |= !self.ended.took(answer).is_empty();
    }

    /// Takes an answer to the watch of the sessions, which owes a row
    /// only where it moves who holds that row's quest. Only the sessions
    /// it moved are read for what they hold, and the holders worked out
    /// again only once one of those holds otherwise. The first to say a
    /// session owes the first making, as any first word of the node does.
    pub fn sessions(&mut self, answer: &Value) {
        let moved = self.sessions.took(answer);
        self.rows_owed |= !(self.made_once || moved.is_empty());
        let mut any = false;
        for key in &moved.gone {
            any |= self.holding.remove(key).is_some();
        }
        for key in moved.changed {
            let now = self.sessions.get(&key).and_then(holder::holding);
            if self.holding.get(&key) == now.as_ref() {
                continue;
            }
            any = true;
            match now {
                Some(now) => self.holding.insert(key, now),
                None => self.holding.remove(&key),
            };
        }
        if !any {
            return;
        }
        let holders = holder::of(self.holding.values());
        let anew = |from: &BTreeMap<String, Holder>, to: &BTreeMap<String, Holder>| {
            let other = from
                .iter()
                .filter(|(quest, holder)| to.get(*quest) != Some(*holder));
            other.map(|(quest, _)| quest.clone()).collect::<Vec<_>>()
        };
        let mut moved = anew(&holders, &self.holders);
        moved.extend(anew(&self.holders, &holders));
        let above = moved.iter().filter_map(|quest| self.parts.above(quest));
        let above: Vec<String> = above.map(str::to_owned).collect();
        self.held_anew.extend(moved.into_iter().chain(above));
        self.holders = holders;
    }

    /// The asks standing, as last taken.
    #[must_use]
    pub fn asks(&self) -> &[Ask] {
        &self.asks
    }

    /// Takes the asks the file now holds.
    pub fn asked(&mut self, asks: Vec<Ask>) {
        if asks != self.asks {
            self.asks = asks;
            self.moved_owed = true;
        }
    }

    /// He looked, or a date What Moved shows came due: its record may
    /// read otherwise, and no row does.
    pub fn owes_what_moved(&mut self) {
        self.moved_owed = true;
    }

    /// Whether nothing is owed, so nothing need be made.
    #[must_use]
    pub fn rests(&self) -> bool {
        !(self.rows_owed || self.moved_owed || !self.held_anew.is_empty())
    }

    /// The soonest date a record made at `now` shows as still owed.
    #[must_use]
    pub fn next_due(&self, now: i64) -> Option<i64> {
        moved::next_due(&self.asks, now)
    }

    /// Makes what's owed, by what he `looked` at and the moment `now`,
    /// and answers what a watch must be told: the records that read
    /// otherwise than they were last told, and the keys that went.
    pub fn made(&mut self, looked: &Looked, now: i64) -> Moved {
        let whole = std::mem::take(&mut self.rows_owed) || !self.made_once;
        let held_anew = std::mem::take(&mut self.held_anew);
        self.moved_owed = false;
        self.made_once = true;
        let rows_moved = if whole {
            self.rows_whole();
            true
        } else {
            // Each is made, whatever the one before it moved.
            let moved: Vec<bool> = held_anew
                .iter()
                .map(|quest| self.row_alone(quest))
                .collect();
            moved.contains(&true)
        };
        let quests: Vec<Quest> = self.open.records().map(|(_, one)| Quest(one)).collect();
        let moved = moved::record(&self.asks, looked, &quests, &self.words, now);
        if !rows_moved && moved == self.moved {
            return Moved::default();
        }
        self.moved = moved;
        let beside = self.beside.iter().chain([&self.moved]).cloned().collect();
        self.kept.take(self.rows.clone(), beside)
    }

    /// What every row is made from, as it's now held.
    fn inputs(&self) -> Inputs<'_> {
        Inputs {
            open: &self.open,
            ended: &self.ended,
            holders: &self.holders,
            home: &self.home,
            words: &self.words,
        }
    }

    /// Makes every row, what's served beside them and what a search
    /// finds among, and notes where each quest's record is.
    fn rows_whole(&mut self) {
        let made = served::made(&self.inputs());
        *self.searched.lock().unwrap_or_else(PoisonError::into_inner) = Searched::of(&made);
        self.beside = vec![
            served::summary_record(&made.said),
            folders::record(&made.open, &self.home),
        ];
        self.rows = made.open;
        self.parts = made.parts;
        // The open list's record where a quest is in both, as the rows
        // take it (served.rs).
        self.places.clear();
        let open = self.open.records().map(|one| (true, one));
        let ended = self.ended.records().map(|one| (false, one));
        for (open, (key, one)) in open.chain(ended) {
            self.places
                .entry(Quest(one).id().to_owned())
                .or_insert_with(|| (open, key.to_owned()));
        }
    }

    /// A quest's record by its id, as the rows last made whole took it.
    fn quest(&self, id: &str) -> Option<Quest<'_>> {
        let (open, key) = self.places.get(id)?;
        let held = if *open { &self.open } else { &self.ended };
        held.get(key).map(Quest)
    }

    /// Makes one quest's row again, its holder having moved, and puts it
    /// where its row is: among the rows served where it's open, saying
    /// whether it reads otherwise there, and else among what a search
    /// finds. A quest the node lists nowhere has no row.
    fn row_alone(&mut self, id: &str) -> bool {
        let Some(quest) = self.quest(id) else {
            return false;
        };
        let beside = Beside {
            parts: &self.parts,
            find: &|id| self.quest(id),
        };
        let row = served::row_alone(quest, &beside, &self.inputs());
        let was = self.rows.iter_mut().find(|was| was["key"] == row["key"]);
        let Some(was) = was else {
            let mut searched = self.searched.lock().unwrap_or_else(PoisonError::into_inner);
            searched.mend(&row);
            return false;
        };
        let moved = *was != row;
        *was = row;
        moved
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const NOW: i64 = 1_797_400_000_000;

    fn making() -> Making {
        let words = Words::from_vocabulary(include_str!("../../quickshell/launcher/words.json"))
            .expect("core's vocabulary reads");
        Making::new("/home/joel".to_owned(), words, Arc::default())
    }

    fn quest(id: &str, status: &str) -> Value {
        json!({"key": format!("quest:{id}"), "kind": "quest", "heard": 1, "id": id,
            "title": format!("Title {id}"), "status": status, "priority": "queued"})
    }

    /// A session at `address` with `quest` loaded, having spent `turns`.
    fn session(address: &str, quest: &str, turns: u32) -> Value {
        json!({"key": format!("session:{address}"), "standing": "running", "heard": turns,
            "at": turns, "presence": {"at": turns, "addresses": [address], "quest": quest,
                "usage": {"turns": turns}, "load": {"now": turns}}})
    }

    /// Two open quests, A held by S and B a subquest of it, and one
    /// ended, all told.
    fn told() -> Making {
        let mut making = making();
        let mut sub = quest("B", "active");
        sub["parent"] = json!("A");
        sub["quest.kind"] = json!("subquest");
        making.open(&json!({"records": [quest("A", "active"), sub]}));
        let ended = json!({"key": "ended-quest:E", "kind": "ended-quest", "id": "E",
            "title": "Title E", "status": "concluded"});
        making.ended(&json!({"records": [ended]}));
        making.sessions(&json!({"records": [session("S", "A", 1)]}));
        assert_eq!(making.made(&Looked::new(), NOW).changed.len(), 5);
        assert!(making.rests(), "all of it made");
        making
    }

    fn keys(told: &Moved) -> Vec<&str> {
        let key = |record| key_of(record);
        told.changed.iter().map(key).collect()
    }

    fn key_of(record: &Value) -> &str {
        record["key"].as_str().unwrap_or("")
    }

    /// The rows served and what a search of every quest answers, with
    /// what a making afresh of all that's held would make of them.
    fn against_afresh(making: &Making) -> [(Vec<Value>, Value); 2] {
        let search = json!({"words": "title", "place": "quests"});
        let found = |searched: &Mutex<Searched>| {
            let searched = searched.lock().expect("what's searched");
            searched.answer(&search)
        };
        let all = holder::holders(making.sessions.records().map(|(_, one)| one));
        let inputs = Inputs {
            holders: &all,
            ..making.inputs()
        };
        let afresh = served::made(&inputs);
        let searched = Mutex::new(Searched::of(&afresh));
        [
            (making.rows.clone(), found(&making.searched)),
            (afresh.open, found(&searched)),
        ]
    }

    #[test]
    fn a_session_said_again_spending_more_owes_nothing() {
        let mut making = told();
        making.sessions(&json!({"changed": [session("S", "A", 2)]}));
        assert!(making.rests(), "what it spends is no row's to read");
        // Another session on A, which S still holds, having changed last.
        let mut other = session("R", "A", 1);
        other["changed"] = json!(-1);
        making.sessions(&json!({"changed": [other]}));
        assert!(making.rests(), "A's holder is who it was");
    }

    #[test]
    fn a_holder_saying_where_it_stands_otherwise_tells_its_quests_row_alone() {
        let mut making = told();
        let mut waits = session("S", "A", 2);
        waits["presence"]["strip"] =
            json!({"waitingOn": {"text": "the gate", "at": "2026-12-18T05:10:00Z"}});
        making.sessions(&json!({"changed": [waits.clone()]}));
        assert!(!making.rows_owed, "which owes A's row and no other");
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A"], "{told:?}");
        assert_eq!(
            told.changed[0]["row"]["reads"], "Waiting on: the gate. Parts: 1 open.",
            "where it stands, then its parts: B is under it"
        );
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
        // Said again, spending more and standing where it stood.
        waits["presence"]["usage"] = json!({"turns": 9});
        making.sessions(&json!({"changed": [waits]}));
        assert!(making.rests(), "a line said again as it stood owes nothing");
    }

    #[test]
    fn a_parts_holder_moved_tells_its_row_and_the_row_of_the_quest_above_it() {
        let mut making = told();
        let mut parked = session("T", "B", 1);
        parked["standing"] = json!("parked");
        making.sessions(&json!({"changed": [parked]}));
        assert!(!making.rows_owed, "no quest's record moved");
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A", "row:quests:B"], "{told:?}");
        assert_eq!(
            told.changed[0]["row"]["reads"], "Parts: 1 open, 1 held up.",
            "A reads that the cell on its part is parked"
        );
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
    }

    #[test]
    fn a_holder_moved_tells_only_the_rows_of_the_quests_it_held_and_holds() {
        let mut making = told();
        making.sessions(&json!({"changed": [session("S", "B", 2)]}));
        assert!(!making.rests(), "B is held and A no longer");
        assert!(!making.rows_owed, "which owes those two rows and no other");
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A", "row:quests:B"], "{told:?}");
        assert_eq!(told.changed[0]["row"]["held"]["session"], Value::Null);
        let held = &told.changed[1]["row"]["held"];
        assert_eq!(held["session"]["address"], "S");
        assert_eq!(held["parent"]["name"], "Title A", "a subquest's parent");
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
    }

    #[test]
    fn a_holder_closed_or_gone_leaves_its_quest_to_the_next_or_to_none() {
        let mut making = told();
        // Another session on A, which S holds, having changed last.
        let mut other = session("R", "A", 1);
        other["changed"] = json!(-1);
        making.sessions(&json!({"changed": [other]}));
        assert!(making.rests(), "A's holder is who it was");
        // S closes, its record kept, as the node keeps an ended session's.
        making.sessions(&json!({"changed": [{"key": "session:S", "standing": "closed"}]}));
        assert!(!making.rows_owed, "which owes A's row and no other");
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A"], "{told:?}");
        assert_eq!(told.changed[0]["row"]["held"]["session"]["address"], "R");
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
        making.sessions(&json!({"gone": ["session:R"]}));
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A"], "{told:?}");
        assert_eq!(told.changed[0]["row"]["held"]["session"], Value::Null);
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
    }

    #[test]
    fn a_quest_in_both_lists_held_anew_is_made_from_its_open_record() {
        let mut making = told();
        let ended = json!({"key": "ended-quest:A", "kind": "ended-quest", "id": "A",
            "title": "Title A", "status": "concluded"});
        making.ended(&json!({"changed": [ended]}));
        making.made(&Looked::new(), NOW);
        making.sessions(&json!({"gone": ["session:S"]}));
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A"], "{told:?}");
        assert_eq!(told.changed[0]["row"]["held"]["status"], "active");
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
    }

    #[test]
    fn an_ended_quests_holder_moved_is_found_by_a_search_and_tells_no_watch() {
        let mut making = told();
        making.sessions(&json!({"changed": [session("S", "E", 2), session("N", "NOWHERE", 1)]}));
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A"], "only A, held no longer");
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
        let found = &now.1["rows"]["row:quests:E"]["held"]["session"];
        assert_eq!(found["address"], "S", "E's row, found, says who holds it");
    }

    #[test]
    fn a_quest_moved_makes_every_row_with_the_holders_as_they_now_are() {
        let mut making = told();
        making.sessions(&json!({"changed": [session("S", "B", 2)]}));
        let mut renamed = quest("B", "concluded");
        renamed["title"] = json!("Title Z");
        making.open(&json!({"changed": [renamed]}));
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["row:quests:A", "summary:quests"], "{told:?}");
        assert_eq!(told.gone, ["row:quests:B"], "B ended");
        let [now, afresh] = against_afresh(&making);
        assert_eq!(now, afresh, "as a making of every row reads");
    }

    #[test]
    fn an_ask_moved_or_a_date_come_due_makes_what_moved_and_no_row() {
        let mut making = told();
        // Owed a day after the rows were made.
        let due = "2026-12-17T05:46:40+00:00";
        let line = json!({"at": "2026-11-20T10:00:00-05:00", "owner": "A", "words": "fix",
            "expected": due});
        let asks = moved::asks(&line.to_string());
        making.asked(asks.clone());
        assert!(!making.rows_owed, "an ask owes no row");
        let told = making.made(&Looked::new(), NOW);
        assert_eq!(keys(&told), ["moved:quests"], "what moved alone: {told:?}");
        let side = |told: &Moved| told.changed[0]["moved"][0]["side"].clone();
        let due = crate::quest::moment(due).expect("a moment");
        assert_eq!(side(&told)[0]["at"], due, "the date A still owes");
        making.asked(asks);
        assert!(making.rests(), "the same asks read again owe nothing");
        making.owes_what_moved();
        assert!(
            !making.rests(),
            "a date that may have come due owes what moved"
        );
        assert!(!making.rows_owed, "and owes no row");
        assert!(
            making.made(&Looked::new(), NOW).is_empty(),
            "which reads as it did before the date, so no watch is told"
        );
        assert!(making.rests(), "and once made, nothing is owed");
        assert_eq!(making.next_due(NOW), Some(due));
        assert_eq!(
            making.next_due(due),
            Some(due),
            "a record made in the date's own millisecond still waits for it"
        );
        assert!(
            making.made(&Looked::new(), due).is_empty(),
            "which still shows it, as before"
        );
        assert_eq!(
            making.next_due(due + 1),
            None,
            "passed, it's waited for no more"
        );
        let told = making.made(&Looked::new(), due + 1);
        assert_eq!(keys(&told), ["moved:quests"], "what moved alone: {told:?}");
        assert_eq!(side(&told), json!([]), "a date passed is no longer owed");
    }

    #[test]
    fn the_first_word_of_the_node_makes_the_summary_though_no_quest_is_held() {
        let mut making = making();
        assert!(making.rests(), "nothing heard owes nothing");
        making.sessions(&json!({"records": [session("S", "", 1)]}));
        assert!(
            !making.rests(),
            "the first session said owes the first making"
        );
        let told = making.made(&Looked::new(), NOW);
        let first = ["folders:quests", "moved:quests", "summary:quests"];
        assert_eq!(keys(&told), first);
        // The asks file read before the node says anything.
        let mut making = self::making();
        making.asked(moved::asks(
            &json!({"at": "2026-11-20T10:00:00-05:00", "owner": "A", "words": "fix"}).to_string(),
        ));
        assert!(!making.rests(), "the first asks read owe the first making");
        assert_eq!(keys(&making.made(&Looked::new(), NOW)), first);
    }
}
