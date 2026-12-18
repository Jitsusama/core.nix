//! The asks the mycelium's places answer of their own, beside the
//! daemon's: Favourite and its taking back, the shell saying he went to
//! a cell, the shell saying which place and drawer the launcher shows
//! (`in_view.rs`), Earlier on a cell's turns (`cell_turns.rs`), and
//! Cells' search. With them it keeps the desk (desk.rs): a
//! star as it's given, and whom he was with as he speaks to a cell,
//! answers one, goes to one or has a portal show one, each written to
//! its file as it changes so a daemon started again says them as they
//! were.
//!
//! An ask comes on its connection's own thread, and a search reads the
//! realm, which is made from what the daemon's loop holds. The loop
//! shares that for reading (`watching.rs`'s `holding`), so a search is
//! answered on the thread that asks it, from a realm made for it there,
//! and waits on no turn of the loop: handed to the loop, one asked
//! while the rows were being made waited for that making, half a second
//! at five thousand cells (measured 2026-12-15). No list of every cell
//! is kept ready for a search nobody types, and typing changes no row,
//! so a search wakes nothing, where a star or a going wakes the loop as
//! his.
//! Whether a name is a network's (named.rs) is asked of the realm too,
//! so it goes the same road.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use daemon_serve::asks::Domain;
use daemon_serve::serve::{Own, Shared};
use serde_json::{Value, json};

use crate::address;
use crate::cell_turns;
use crate::desk::{self, Desk};
use crate::in_view::{self, InView};
use crate::measured::Told;
use crate::named;
use crate::peered::Answers;
use crate::sources::Heard;
use crate::uses_far::Said;

/// What answers a search or a name from the realm: the ask, the desk as
/// it stands and the realm's name; none where what a realm is made from
/// couldn't be read inside the wait it is handed. Run on the thread
/// that asks.
type Finder = Box<dyn Fn(&Value, &Desk, &str, Duration) -> Option<Value> + Send + Sync>;

/// How long a search waits for what answers it: for a daemon still
/// starting to hold what it finds in, and then for the loop to be done
/// taking in what it heard. Past either it says it wasn't answered, as
/// one the loop hadn't answered in this long did, and its asker asks
/// again.
pub const SEARCH_WAITS: Duration = Duration::from_secs(2);

/// What the places' own asks keep: the desk and where it's written, the
/// cells the portals showed when last looked, and what answers a
/// search.
pub struct Asks {
    desk: Mutex<Desk>,
    path: PathBuf,
    /// None until the portals were first looked at since the start.
    shown: Mutex<Option<Vec<String>>>,
    /// None until the loop holds what a realm is made from.
    finder: OnceLock<Finder>,
    /// Told as the finder is said, to a search that came ahead of it.
    finding: (Mutex<()>, Condvar),
    /// Whether something the places read of this moved since the loop
    /// last made them.
    moved: AtomicBool,
    /// Whether a star was given or taken since the loop last weighed
    /// what it heard.
    starred: AtomicBool,
    /// Wakes the loop for something of his doing.
    wake: Box<dyn Fn() + Send + Sync>,
    /// The realm's name, which nothing but its node's socket says here.
    realm: String,
    /// What the launcher shows, as the shell says it, said on to the
    /// node. No kin of `shown`, the cells the portals show.
    in_view: InView,
}

impl Asks {
    /// The asks of the realm `realm`, with the desk as `path` keeps it,
    /// `wake` waking the loop to make what an ask moved, which is his
    /// doing, and what the launcher shows kept and said on by `in_view`.
    pub fn kept(
        path: PathBuf,
        realm: String,
        wake: impl Fn() + Send + Sync + 'static,
        in_view: InView,
    ) -> Arc<Self> {
        Arc::new(Self {
            desk: Mutex::new(Desk::read(&path)),
            path,
            shown: Mutex::default(),
            finder: OnceLock::new(),
            finding: (Mutex::new(()), Condvar::new()),
            moved: AtomicBool::new(false),
            starred: AtomicBool::new(false),
            wake: Box::new(wake),
            realm,
            in_view,
        })
    }

    /// What the launcher shows, for the loop to say what it reads the
    /// sessions shown from and when a making told a watch something.
    pub fn in_view(&self) -> &InView {
        &self.in_view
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
        (self.wake)();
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

    /// Has `finder` answer each search and each name asked from here
    /// on, on the thread that asks it. Said once, as the loop comes to
    /// hold what a realm is made from; said again it changes nothing.
    pub fn finds_by(
        &self,
        finder: impl Fn(&Value, &Desk, &str, Duration) -> Option<Value> + Send + Sync + 'static,
    ) {
        let _ = self.finder.set(Box::new(finder));
        // Held as it's told, so a search between finding none and
        // waiting for one isn't told too soon to hear it.
        let (lock, said) = &self.finding;
        let _held = lock.lock().unwrap_or_else(PoisonError::into_inner);
        said.notify_all();
    }

    /// What answers a search, waited for `waits` at the most where none
    /// is said yet: the daemon listens before it has read what it
    /// keeps, and the shell asks a search that stood as soon as a
    /// daemon says hello, so one refused then would leave the place
    /// unsearched for the minute the shell leaves a daemon that can't.
    fn finder(&self, waits: Duration) -> Option<&Finder> {
        if self.finder.get().is_none() {
            let (lock, said) = &self.finding;
            let held = lock.lock().unwrap_or_else(PoisonError::into_inner);
            let unsaid = |(): &mut ()| self.finder.get().is_none();
            drop(said.wait_timeout_while(held, waits, unsaid));
        }
        self.finder.get()
    }

    /// The answer to the search or the name `said`, found here and now
    /// on the thread that asks: no turn of the loop is waited for, so
    /// one asked while the rows are being made is answered as soon as
    /// one asked while nothing is. Typing moves no row, so nothing is
    /// woken either: woken as his, each letter lifted the floor under
    /// the makings (floor.rs) and had every row made again at once
    /// (ZE2DMZ, 2026-12-14). It waits `waits` at the most for a daemon
    /// still starting to hold anything to find in, and as long again
    /// for the loop to be done taking in what it heard; past either it
    /// says it wasn't answered, by what it asked, so its asker can tell
    /// which of its asks to make again, and the journal says why.
    fn search(&self, said: &Value, waits: Duration) -> Value {
        let why = match self.finder(waits) {
            Some(finder) => match finder(said, &self.desk(), &self.realm, waits) {
                Some(answer) => return answer,
                None => "the daemon was still taking in what it heard",
            },
            None => "this daemon is still starting",
        };
        let (by, what) = if said["ask"] == named::ASK {
            ("network", "name")
        } else {
            ("words", "search")
        };
        let message = format!("the {what} wasn't answered: {why}");
        eprintln!("agents: {message}");
        json!({by: said[by], "error": {"code": "unanswered", "message": message}})
    }

    /// The answer to one of the places' own asks; none for any other.
    fn answer(&self, said: &Value, now_ms: i64) -> Option<Value> {
        let ask = said["ask"].as_str()?;
        // An ask by no name is no network's, which needs no realm to
        // say.
        if ask == named::ASK && named::asked(said).is_none() {
            return Some(json!({ "network": null }));
        }
        // Both are answered from a realm made for them, on this thread.
        if ask == "search" || ask == named::ASK {
            return Some(self.search(said, SEARCH_WAITS));
        }
        // What the launcher shows is no doing of his that a row reads,
        // so it wakes no loop: only what says it on to the node.
        if ask == in_view::ASK {
            return Some(self.in_view.asked(said));
        }
        // Earlier on a cell's turns is asked of the spend watch on a
        // thread of its own, and its rows come by the place's watch:
        // this answers only that it was taken.
        if ask == cell_turns::ASK {
            return Some(self.earlier(said));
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

    /// Takes Earlier pressed on a cell's turns, `said` naming the cell
    /// by its `address` and the turn its page ends on by `before`, that
    /// turn's moment as the whole number the watch gave: refused where
    /// either is missing or of another shape, since asked without one
    /// the watch would answer the newest page again.
    fn earlier(&self, said: &Value) -> Value {
        let address = said["address"].as_str().filter(|one| address::shaped(one));
        let (Some(address), Some(before)) = (address, said["before"].as_i64()) else {
            return json!({"error": {"code": "not-an-ask", "message":
                "a turns names a cell's `address` and `before`, a turn's moment in whole \
                 milliseconds"}});
        };
        self.in_view.earlier(address, before);
        json!({cell_turns::ASK: address})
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
/// wakes it, since each that wakes it is his doing; a search wakes
/// nothing. The realm goes by the name its node's socket has at `node`,
/// `tide.sock` being tide's.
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
    // What another machine's node says its sessions use is heard as
    // this machine's is, by the loop.
    let hears = to.clone();
    let tell = move |said| {
        let told = match said {
            Said::Asked(shown, at, pace) => Told::UsesAsked(shown, at, pace),
            Said::Answered(answer) => Told::Uses(answer),
        };
        hears.send(Heard::Measured(told)).is_ok()
    };
    let in_view = node.map_or_else(InView::untold, |node| {
        InView::told(node.to_owned()).asking(node.to_owned(), tell)
    });
    let wake = move || {
        let _ = to.send(Heard::Asked);
    };
    let asks = Asks::kept(kept.with_file_name(desk::FILE), realm, wake, in_view);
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
        let wake = move || {
            count.fetch_add(1, Ordering::SeqCst);
        };
        let asks = Asks::kept(path.clone(), "tide".to_owned(), wake, InView::untold());
        (asks, path, woken)
    }

    #[test]
    fn a_search_wakes_no_loop_and_a_star_wakes_it() {
        let (asks, path, woken) = asks("whose");
        asks.finds_by(|said, _, _, _| Some(json!({"words": said["words"], "found": 0})));
        let _ = asks.answer(
            &json!({"ask": "search", "place": "cells", "words": "reef"}),
            0,
        );
        assert!(
            !asks.moved(),
            "a search moves nothing the places are made from"
        );
        assert_eq!(
            woken.load(Ordering::SeqCst),
            0,
            "typing wakes no loop, so it lifts no floor under the makings"
        );
        let _ = asks.answer(&json!({"ask": "favourite", "address": "REEF02"}), 0);
        assert_eq!(
            woken.load(Ordering::SeqCst),
            1,
            "a star, his doing, wakes it"
        );
        std::fs::remove_dir_all(path.parent().expect("the file has a folder"))
            .expect("the folder goes");
    }

    #[test]
    fn what_the_shell_says_the_launcher_shows_is_taken_and_wakes_no_loop() {
        let (asks, path, woken) = asks("shown");
        let taken = asks.answer(
            &json!({"ask": "shown", "place": "cells", "drawer": "drawer:cell:TIDE01"}),
            0,
        );
        assert_eq!(
            taken,
            Some(json!({"shown": {"place": "cells", "drawer": "drawer:cell:TIDE01"}})),
            "the line is one of the places' own asks, answered as it was taken"
        );
        assert!(
            !asks.moved() && !asks.starred(),
            "it moves nothing the places are made from"
        );
        assert_eq!(
            woken.load(Ordering::SeqCst),
            0,
            "and wakes no loop: an opening's line makes no row and lifts no floor"
        );
        std::fs::remove_dir_all(path.parent().expect("the file has a folder"))
            .expect_err("it keeps nothing in the desk's folder, which was never made");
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
    fn a_search_is_answered_on_its_own_thread_or_says_it_was_not() {
        let (asks, _, woken) = asks("search");
        let said = json!({"ask": "search", "place": "cells", "words": "reef"});
        let brief = Duration::from_millis(20);
        let unanswered = asks.search(&said, brief);
        assert_eq!(
            (&unanswered["words"], &unanswered["error"]["code"]),
            (&json!("reef"), &json!("unanswered")),
            "a search the loop holds nothing for by the end of its wait says so, by its words"
        );
        let name = json!({"ask": "named", "network": "repo.kelp"});
        let unnamed = asks.search(&name, brief);
        assert_eq!(
            (&unnamed["network"], &unnamed["error"]["code"]),
            (&json!("repo.kelp"), &json!("unanswered")),
            "a name asked on the same road says so by its name"
        );
        assert_eq!(
            unnamed["error"]["message"], "the name wasn't answered: this daemon is still starting",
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
            "and none of them wakes the loop"
        );
        // The finder is handed the ask, the desk as it stands and the
        // realm's name, and runs on the thread that asks.
        let _ = asks.answer(&json!({"ask": "favourite", "address": "REEF02"}), 0);
        let asking = thread::current().id();
        asks.finds_by(move |said, desk, realm, waits| {
            // One that couldn't read what it finds in inside its wait.
            (said["words"] != "late").then(|| {
                json!({"words": said["words"], "starred": desk.favourites(), "realm": realm,
                "here": thread::current().id() == asking, "waits": waits == SEARCH_WAITS})
            })
        });
        asks.finds_by(|_, _, _, _| Some(json!({"a second finder": true})));
        let woke = woken.load(Ordering::SeqCst);
        assert_eq!(
            asks.answer(&said, 0),
            Some(
                json!({"words": "reef", "starred": ["REEF02"], "realm": "tide", "here": true,
                "waits": true})
            ),
            "a search is found by the first finder said, where it is asked, and handed how \
             long it may wait"
        );
        assert_eq!(woken.load(Ordering::SeqCst), woke, "and it wakes no loop");
        let late = asks.search(&json!({"ask": "search", "words": "late"}), brief);
        assert_eq!(
            (
                &late["words"],
                &late["error"]["code"],
                &late["error"]["message"]
            ),
            (
                &json!("late"),
                &json!("unanswered"),
                &json!("the search wasn't answered: the daemon was still taking in what it heard")
            ),
            "one whose finder couldn't read in time says so, and why"
        );
    }

    /// The daemon listens before it holds anything to find in, and the
    /// shell asks a standing search as soon as the daemon says hello.
    #[test]
    fn a_search_asked_as_the_daemon_starts_waits_for_what_answers_it() {
        let (asks, _, _) = asks("starting");
        let asked = Arc::clone(&asks);
        let (answers, answered) = std::sync::mpsc::channel();
        let (asking, begun) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let _ = asking.send(());
            let said = json!({"ask": "search", "place": "cells", "words": "reef"});
            let _ = answers.send(asked.search(&said, Duration::from_secs(30)));
        });
        begun.recv().expect("the search is asked");
        assert!(
            answered.recv_timeout(Duration::from_millis(50)).is_err(),
            "with nothing to answer it yet, it is not refused at once"
        );
        asks.finds_by(|said, _, _, _| Some(json!({"words": said["words"], "found": 1})));
        let found = answered
            .recv_timeout(Duration::from_secs(20))
            .expect("it is answered once the loop holds what it finds in");
        assert_eq!(
            found,
            json!({"words": "reef", "found": 1}),
            "by the finder said after it was asked"
        );
    }
}
