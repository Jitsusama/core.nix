//! The asks the mycelium's places answer of their own, beside the
//! daemon's: Favourite and its taking back, the shell saying he went to
//! a cell, and Cells' search. With them it keeps the desk (desk.rs): a
//! star as it's given, and whom he was with as he speaks to a cell,
//! answers one, goes to one or has a portal show one, each written to
//! its file as it changes so a daemon started again says them as they
//! were.
//!
//! An ask comes on its connection's own thread, and a search reads the
//! realm, which only the daemon's loop holds. So a search is handed to
//! the loop, which answers it at its next turn, ahead of anything it
//! makes, and the connection waits for that, a moment at the most: no
//! list of every cell is kept ready for a search nobody types. Typing
//! changes no row, so a search wakes the loop as nobody's doing, where
//! a star or a going wakes it as his.
//! Whether a name is a network's (named.rs) is asked of the realm too,
//! so it goes the same road.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{Own, Shared};
use serde_json::{Value, json};

use crate::address;
use crate::desk::{self, Desk};
use crate::named;
use crate::peered::Answers;
use crate::sources::Heard;

/// How long a search waits for the loop to answer it. The loop makes
/// the rows in well under this, and a search answered later would land
/// under words he has typed past.
const SEARCH_WAITS: Duration = Duration::from_secs(2);

/// The searches asked and not yet answered, those still waited on, and
/// the answers not yet taken, by the number each was given.
#[derive(Default)]
struct Searching {
    next: u64,
    asked: Vec<(u64, Value)>,
    waited: BTreeSet<u64>,
    answered: BTreeMap<u64, Value>,
}

/// What the places' own asks keep: the desk and where it's written, the
/// cells the portals showed when last looked, and the searches under
/// way.
pub struct Asks {
    desk: Mutex<Desk>,
    path: PathBuf,
    /// None until the portals were first looked at since the start.
    shown: Mutex<Option<Vec<String>>>,
    searching: Mutex<Searching>,
    found: Condvar,
    /// Whether something the places read of this moved since the loop
    /// last made them.
    moved: AtomicBool,
    /// Whether a star was given or taken since the loop last weighed
    /// what it heard.
    starred: AtomicBool,
    /// Wakes the loop, told whether what wakes it is his doing.
    wake: Box<dyn Fn(bool) + Send + Sync>,
    /// The realm's name, which nothing but its node's socket says here.
    realm: String,
}

impl Asks {
    /// The asks of the realm `realm`, with the desk as `path` keeps it,
    /// `wake` waking the loop: to make what an ask moved, which is his
    /// doing and told so, or only to answer a search, which is not.
    pub fn kept(
        path: PathBuf,
        realm: String,
        wake: impl Fn(bool) + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            desk: Mutex::new(Desk::read(&path)),
            path,
            shown: Mutex::default(),
            searching: Mutex::default(),
            found: Condvar::new(),
            moved: AtomicBool::new(false),
            starred: AtomicBool::new(false),
            wake: Box::new(wake),
            realm,
        })
    }

    /// The realm's name, "" on a machine that runs no node.
    pub fn realm(&self) -> &str {
        &self.realm
    }

    /// The desk as it stands, for a making to read.
    pub fn desk(&self) -> Desk {
        self.desk
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Whether an ask moved something since this was last asked, which
    /// the loop makes the places for though nothing else moved.
    pub fn moved(&self) -> bool {
        self.moved.swap(false, Ordering::SeqCst)
    }

    /// Whether a star was given or taken since this was last asked. A
    /// cell's row says its star wherever it is listed or found, and the
    /// desk keeps it, so nothing heard tells that such a row reads
    /// otherwise now: the loop stamps what it holds by this
    /// (`watching.rs`'s `weighed`).
    pub fn starred(&self) -> bool {
        self.starred.swap(false, Ordering::SeqCst)
    }

    /// Says something moved, and wakes the loop to make it.
    fn moves(&self) {
        self.moved.store(true, Ordering::SeqCst);
        (self.wake)(true);
    }

    /// Changes the desk by `change`, writing it where that changed it and
    /// saying so where it can't be written; whether it changed.
    fn keeps(&self, change: impl FnOnce(&mut Desk) -> bool) -> bool {
        let mut desk = self.desk.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = change(&mut desk);
        if changed && let Err(why) = desk.write(&self.path) {
            eprintln!("agents: can't keep {}: {why}", self.path.display());
        }
        changed
    }

    /// The portals show `cells` at `at_ms`: he is with each one that
    /// none showed when this was last said, as a portal turns to it. One
    /// still shown isn't said again, or a portal left open would hold
    /// its cell the newest for as long as it stood. What the first look
    /// since the start finds was shown already, for all this can tell,
    /// so a daemon started again is with none of them anew.
    pub fn shows(&self, cells: Vec<String>, at_ms: i64) {
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        let turned: Vec<&String> = match &*shown {
            Some(before) => cells.iter().filter(|cell| !before.contains(cell)).collect(),
            None => Vec::new(),
        };
        if !turned.is_empty() {
            self.keeps(|desk| {
                // Each of them, so none is skipped once one has moved.
                let moved = turned.iter().filter(|cell| desk.was_with(cell, at_ms));
                moved.count() > 0
            });
        }
        *shown = Some(cells);
    }

    /// He wrote in each of `cells` at the moment beside it, as the
    /// harness's record of his lines and a presence's own word say:
    /// he was with each then. Read again and again, so only a later
    /// moment than the one kept moves anything. A moment yet to come,
    /// as a clock running ahead says one, is passed over until this
    /// machine's clock reaches it, so no cell is held the newest by a
    /// time that hasn't been: a presence says its moment again at every
    /// making, and the record of his lines keeps one stamped ahead for
    /// the look that reaches it (typed.rs). A name with no address's
    /// shape is no cell's, as an ask's is held to.
    pub fn wrote(&self, cells: &[(String, i64)], now_ms: i64) {
        let been: Vec<&(String, i64)> = cells
            .iter()
            .filter(|(cell, at)| *at <= now_ms && address::shaped(cell))
            .collect();
        if been.is_empty() {
            return;
        }
        self.keeps(|desk| {
            // Each of them, so none is skipped once one has moved.
            let moved = been.iter().filter(|(cell, at)| desk.was_with(cell, *at));
            moved.count() > 0
        });
    }

    /// The searches asked since they were last taken, each with the
    /// number its answer goes by. The loop's.
    pub fn searched(&self) -> Vec<(u64, Value)> {
        let mut searching = self
            .searching
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut searching.asked)
    }

    /// The answer to the search numbered `number`, for whoever waits on
    /// it; dropped where its asker gave up since the loop took it, or
    /// nothing would ever take it. The loop's.
    pub fn found(&self, number: u64, answer: Value) {
        let mut searching = self
            .searching
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if searching.waited.contains(&number) {
            searching.answered.insert(number, answer);
        }
        drop(searching);
        self.found.notify_all();
    }

    /// Hands the search `said` to the loop, waking it; the number its
    /// answer goes by. Typing moves no row, so the loop is woken as by
    /// nobody's doing: woken as his, each letter lifted the floor under
    /// the makings (floor.rs) and had every row made again at once,
    /// which the search then waited behind, a third of a second at five
    /// thousand cells (ZE2DMZ, 2026-12-14).
    fn asked(&self, said: &Value) -> u64 {
        let mut searching = self
            .searching
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let number = searching.next;
        searching.next += 1;
        searching.asked.push((number, said.clone()));
        searching.waited.insert(number);
        drop(searching);
        (self.wake)(false);
        number
    }

    /// Hands the search `said` to the loop and waits for its answer,
    /// `at_most`; an error saying so where none came.
    fn search(&self, said: &Value, at_most: Duration) -> Value {
        let number = self.asked(said);
        self.waits(number, said, at_most)
    }

    /// Waits `at_most` for the loop's answer to the search `said`,
    /// handed over as `number`; an error saying so where none came.
    fn waits(&self, number: u64, said: &Value, at_most: Duration) -> Value {
        let until = Instant::now() + at_most;
        let mut searching = self
            .searching
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        loop {
            if let Some(answer) = searching.answered.remove(&number) {
                searching.waited.remove(&number);
                return answer;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                // Never answered now, so it isn't kept to be, nor is an
                // answer the loop finds for it after this.
                searching.asked.retain(|(asked, _)| *asked != number);
                searching.waited.remove(&number);
                // What it asked by rides back, so its asker can tell
                // which of its asks went unanswered.
                let (by, what) = if said["ask"] == named::ASK {
                    ("network", "name")
                } else {
                    ("words", "search")
                };
                return json!({by: said[by], "error": {"code": "unanswered",
                    "message": format!("the {what} wasn't answered in time")}});
            }
            searching = self
                .found
                .wait_timeout(searching, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// The answer to one of the places' own asks; none for any other.
    fn answer(&self, said: &Value, now_ms: i64) -> Option<Value> {
        let ask = said["ask"].as_str()?;
        // An ask by no name is no network's, which needs no realm to
        // say, so it neither wakes the loop nor waits on it.
        if ask == named::ASK && named::asked(said).is_none() {
            return Some(json!({ "network": null }));
        }
        // Both are answered by the loop, from the realm it makes.
        if ask == "search" || ask == named::ASK {
            return Some(self.search(said, SEARCH_WAITS));
        }
        if !matches!(ask, "favourite" | "unfavourite" | "went") {
            return None;
        }
        // Only by an address of an address's shape, as an act is asked.
        let Some(address) = said["address"].as_str().filter(|one| address::shaped(one)) else {
            return Some(json!({"error": {"code": "not-an-ask",
                "message": format!("a {ask} names no `address`")}}));
        };
        let changed = match ask {
            "favourite" => self.keeps(|desk| desk.favourite(address)),
            "unfavourite" => self.keeps(|desk| desk.unfavourite(address)),
            _ => self.keeps(|desk| desk.was_with(address, now_ms)),
        };
        if changed {
            // Where he went is said by no row; a star by its cell's.
            if ask != "went" {
                self.starred.store(true, Ordering::SeqCst);
            }
            self.moves();
        }
        Some(json!({ask: address}))
    }

    /// Keeps that he spoke to a cell or answered one, by the daemon's
    /// own `answer` to his ask: a talk or an answer the node took, and a
    /// line told to whoever hears it, whose sending the answer holds as
    /// `sent`. One refused was with nobody; one the node was sent and
    /// fell silent on may yet have been taken, and he was with that cell
    /// as he wrote it.
    fn spoke(&self, said: &Value, answer: &Value, now_ms: i64) {
        let took = |answer: &Value| {
            let error = answer.get("error");
            error.is_none_or(|error| error["code"] == "unanswered")
        };
        if !took(answer) {
            return;
        }
        let with = match said["ask"].as_str() {
            Some("talk" | "answer") => said["address"].as_str(),
            Some("tell") if answer.get("sent").is_some_and(took) => answer["to"].as_str(),
            _ => None,
        };
        if with.is_some_and(|address| self.keeps(|desk| desk.was_with(address, now_ms))) {
            self.moves();
        }
    }

    /// [`Asks::answering`]'s keeping for a press of a row's, which its
    /// connection answers apart from the daemon's own asks (peered.rs):
    /// what `answers` says of a talk or an answer keeps whom he spoke to
    /// the same.
    #[must_use]
    pub fn pressing(self: &Arc<Self>, answers: Answers) -> Answers {
        let asks = Arc::clone(self);
        Arc::new(move |said, surface| {
            let answer = answers(said, surface)?;
            let now_ms = i64::try_from(crate::clock::now_ms()).unwrap_or(i64::MAX);
            asks.spoke(said, &answer, now_ms);
            Some(answer)
        })
    }

    /// What answers the daemon's own asks with the places' among them:
    /// these first, then `own`, whose answer says whom he spoke to.
    fn answering(self: &Arc<Self>, own: Own) -> Own {
        let asks = Arc::clone(self);
        Box::new(move |said| {
            let now_ms = i64::try_from(crate::clock::now_ms()).unwrap_or(i64::MAX);
            if let Some(answer) = asks.answer(said, now_ms) {
                return Some(answer);
            }
            let answer = own(said)?;
            asks.spoke(said, &answer, now_ms);
            Some(answer)
        })
    }
}

/// What serves `domain`, its own asks answered by the places' and then
/// by `own`, with what the places' asks keep: the desk in a file beside
/// `kept`, and the loop that hears `to` woken as an ask of Joel's own
/// wakes it, since each of these is his doing, but for a search, which
/// wakes it as word that no file landed does. The realm goes by the
/// name its node's socket has at `node`, `tide.sock` being tide's.
pub fn shared(
    domain: Domain,
    own: Own,
    (kept, node): (&Path, Option<&Path>),
    to: &Sender<Heard>,
) -> (Arc<Shared>, Arc<Asks>) {
    let to = to.clone();
    let realm = node
        .and_then(Path::file_stem)
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let asks = Asks::kept(kept.with_file_name(desk::FILE), realm, move |his| {
        let _ = to.send(if his {
            Heard::Asked
        } else {
            Heard::Files(Vec::new())
        });
    });
    (Shared::new(domain, asks.answering(own)), asks)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::thread;

    use super::*;

    /// Asks kept in a folder of this case's own, with where, counting
    /// each waking of the loop.
    pub fn asks(case: &str) -> (Arc<Asks>, PathBuf, Arc<AtomicUsize>) {
        let folder =
            std::env::temp_dir().join(format!("agents-asks-{case}-{}", std::process::id()));
        let path = folder.join(desk::FILE);
        let woken = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&woken);
        let asks = Asks::kept(path.clone(), "tide".to_owned(), move |_| {
            count.fetch_add(1, Ordering::SeqCst);
        });
        (asks, path, woken)
    }

    #[test]
    fn a_search_wakes_the_loop_as_nobodys_doing_and_a_star_as_his() {
        let woken = Arc::new(Mutex::new(Vec::new()));
        let told = Arc::clone(&woken);
        let path = std::env::temp_dir().join(format!("agents-asks-whose-{}", std::process::id()));
        // A star kept by a run that failed would change nothing here.
        let _ = std::fs::remove_dir_all(&path);
        let asks = Asks::kept(path.join(desk::FILE), "tide".to_owned(), move |his| {
            told.lock().expect("nothing holds it").push(his);
        });
        let _ = asks.asked(&json!({"ask": "search", "place": "cells", "words": "reef"}));
        assert!(
            !asks.moved(),
            "a search moves nothing the places are made from"
        );
        let _ = asks.answer(&json!({"ask": "favourite", "address": "REEF02"}), 0);
        assert_eq!(
            *woken.lock().expect("nothing holds it"),
            [false, true],
            "typing lifts no floor under the makings; a star, his doing, does"
        );
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn a_star_and_a_going_to_are_kept_and_wake_the_loop_only_where_they_change() {
        let (asks, path, woken) = asks("star");
        let ask =
            |ask: &str, address: &str| asks.answer(&json!({"ask": ask, "address": address}), 5);
        assert_eq!(
            ask("favourite", "TIDE01"),
            Some(json!({"favourite": "TIDE01"}))
        );
        assert_eq!(
            ask("favourite", "TIDE01"),
            Some(json!({"favourite": "TIDE01"})),
            "a star given twice is answered the same"
        );
        assert_eq!(woken.load(Ordering::SeqCst), 1, "and wakes the loop once");
        assert!(asks.moved(), "the loop is told the desk moved");
        assert!(!asks.moved(), "once");
        assert!(
            asks.starred() && !asks.starred(),
            "and that a star moved, once"
        );
        assert_eq!(ask("went", "REEF02"), Some(json!({"went": "REEF02"})));
        assert!(!asks.starred(), "where he went is no star");
        let kept = Desk::read(&path);
        assert_eq!(kept.favourites(), ["TIDE01"], "the star is written");
        assert_eq!(
            kept.lately(10).collect::<Vec<_>>(),
            [("REEF02", 5)],
            "and so is where he went"
        );
        assert_eq!(
            ask("unfavourite", "TIDE01"),
            Some(json!({"unfavourite": "TIDE01"}))
        );
        assert!(asks.desk().favourites().is_empty(), "a star is taken back");
        let refused = ask("favourite", "not an address").expect("it's the places' ask");
        assert_eq!(refused["error"]["code"], "not-an-ask");
        assert_eq!(ask("pause", "TIDE01"), None, "another ask is another's");
        std::fs::remove_dir_all(path.parent().expect("the file has a folder"))
            .expect("the folder goes");
    }

    #[test]
    fn whom_he_spoke_to_is_read_from_the_daemons_own_answer() {
        let (asks, path, _) = asks("spoke");
        let own: Own = Box::new(|said| match said["ask"].as_str()? {
            "talk" if said["address"] == "SKIF01" => Some(json!({"error": {"code": "unanswered"}})),
            "talk" => Some(json!({"steered": true})),
            "answer" => Some(json!({"error": {"code": "not-an-ask"}})),
            "tell" if said["words"] == "refused" => {
                Some(json!({"to": "KELP01", "sent": {"error": {"code": "unsteered"}}}))
            }
            "tell" => Some(json!({"to": "VOID01", "sent": {"ok": true}})),
            _ => None,
        });
        let answers = asks.answering(own);
        assert_eq!(
            answers(&json!({"ask": "talk", "address": "TIDE01", "text": "hello"})),
            Some(json!({"steered": true})),
            "the daemon's own answer comes back as it was"
        );
        answers(&json!({"ask": "answer", "address": "REEF01"}));
        answers(&json!({"ask": "talk", "address": "SKIF01", "text": "hello"}));
        answers(&json!({"ask": "tell", "quest": "", "words": "hello"}));
        answers(&json!({"ask": "tell", "quest": "", "words": "refused"}));
        assert_eq!(answers(&json!({"ask": "sharing"})), None);
        let now = i64::try_from(crate::clock::now_ms()).unwrap_or(i64::MAX);
        let mut with: Vec<String> = asks
            .desk()
            .lately(now)
            .map(|(address, _)| address.to_owned())
            .collect();
        with.sort();
        assert_eq!(
            with,
            ["SKIF01", "TIDE01", "VOID01"],
            "a talk taken, one the node fell silent on and a line told were with a cell; \
             an answer refused and a line the node never took were with none"
        );
        std::fs::remove_dir_all(path.parent().expect("the file has a folder"))
            .expect("the folder goes");
    }

    #[test]
    fn a_portal_turning_to_a_cell_is_with_it_once() {
        let (asks, path, _) = asks("portal");
        asks.shows(vec!["KELP01".to_owned()], 5);
        assert_eq!(
            asks.desk().lately(50).count(),
            0,
            "one a portal showed as the daemon started was shown already"
        );
        asks.shows(vec!["TIDE01".to_owned()], 10);
        asks.shows(vec!["TIDE01".to_owned(), "REEF02".to_owned()], 20);
        asks.shows(vec!["REEF02".to_owned()], 30);
        asks.shows(vec!["TIDE01".to_owned()], 40);
        assert_eq!(
            asks.desk().lately(50).collect::<Vec<_>>(),
            [("TIDE01", 40), ("REEF02", 20)],
            "each as a portal turned to it, and not while one stayed on it"
        );
        std::fs::remove_dir_all(path.parent().expect("the file has a folder"))
            .expect("the folder goes");
    }

    #[test]
    fn a_cell_he_wrote_in_is_with_him_when_he_did_and_never_after_now() {
        let (asks, path, _) = asks("wrote");
        let wrote = |cell: &str, at: i64| (cell.to_owned(), at);
        let read = [
            wrote("TIDE01", 10),
            wrote("REEF02", 90),
            wrote("no cell", 20),
        ];
        asks.wrote(&read, 50);
        asks.wrote(&read, 60);
        assert_eq!(
            asks.desk().lately(70).collect::<Vec<_>>(),
            [("TIDE01", 10)],
            "when he wrote, read again unmoved; a moment yet to come and a name that is \
             no address are passed over"
        );
        asks.wrote(&read, 95);
        assert_eq!(
            asks.desk().lately(100).collect::<Vec<_>>(),
            [("REEF02", 90), ("TIDE01", 10)],
            "a moment is taken once the clock reaches it, as the moment it says"
        );
        assert!(
            !asks.moved(),
            "reading what he wrote wakes no making of its own"
        );
        std::fs::remove_dir_all(path.parent().expect("the file has a folder"))
            .expect("the folder goes");
    }

    #[test]
    fn a_search_is_answered_by_the_loop_or_says_it_was_not() {
        let (asks, _, woken) = asks("search");
        let said = json!({"ask": "search", "place": "cells", "words": "reef"});
        let unanswered = asks.search(&said, Duration::from_millis(20));
        assert_eq!(unanswered["error"]["code"], "unanswered");
        let name = json!({"ask": "named", "network": "repo.kelp"});
        let unnamed = asks.search(&name, Duration::from_millis(20));
        assert_eq!(
            (&unnamed["network"], &unnamed["error"]["code"]),
            (&json!("repo.kelp"), &json!("unanswered")),
            "a name asked on the same road says so by its name where no loop answers"
        );
        assert_eq!(
            unnamed["error"]["message"], "the name wasn't answered in time",
            "in words of a name, not of a search"
        );
        let before = woken.load(Ordering::SeqCst);
        for none in [
            json!({"ask": "named"}),
            json!({"ask": "named", "network": 7}),
            json!({"ask": "named", "network": ""}),
        ] {
            assert_eq!(
                asks.answer(&none, 0),
                Some(json!({ "network": null })),
                "an ask by no name is no network's, said at once"
            );
        }
        assert_eq!(
            woken.load(Ordering::SeqCst),
            before,
            "and it neither wakes the loop nor waits on it"
        );
        assert!(
            asks.searched().is_empty(),
            "one given up on isn't kept to answer"
        );
        // The loop takes one, its asker gives up, and only then is it
        // answered: each step in turn, so none rests on a thread's luck.
        let number = asks.asked(&said);
        let taken = asks.searched();
        assert_eq!(
            taken.iter().map(|(number, _)| *number).collect::<Vec<_>>(),
            [number],
            "the loop takes the search asked"
        );
        let unanswered = asks.waits(number, &said, Duration::ZERO);
        assert_eq!(unanswered["error"]["code"], "unanswered");
        asks.found(number, json!({"found": 1}));
        let held = asks.searching.lock().expect("nothing holds it");
        assert!(
            held.answered.is_empty() && held.waited.is_empty(),
            "an answer found after its asker gave up is kept for nobody"
        );
        drop(held);
        assert_eq!(woken.load(Ordering::SeqCst), 3, "each woke the loop");
        let looping = Arc::clone(&asks);
        let the_loop = thread::spawn(move || {
            let until = Instant::now() + Duration::from_secs(10);
            while Instant::now() < until {
                let searched = looping.searched();
                if !searched.is_empty() {
                    for (number, said) in searched {
                        looping.found(number, json!({"words": said["words"], "found": 2}));
                    }
                    return;
                }
                thread::yield_now();
            }
        });
        let answer = asks.search(&said, Duration::from_secs(10));
        assert_eq!(answer, json!({"words": "reef", "found": 2}));
        the_loop.join().expect("the loop ends");
    }
}
