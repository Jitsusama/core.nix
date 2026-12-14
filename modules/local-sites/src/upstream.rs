//! One watch on a daemon, however many pages read it. The first page to
//! watch a feed's kind opens a watch on the daemon's socket, asking the
//! fields, depth and latest count the feed declares; every later page, in any tab, is
//! told what that watch holds and then each change it hears, so a second
//! tab costs the daemon nothing (the node's whole `session` watch at ten
//! thousand cells is about 19 MB). The watch follows the daemon as
//! daemon-serve's `watch` does: when the daemon goes, as on a switch, each
//! page is told `broken` with why, the watch opens again after a pause,
//! and the records the daemon then sends whole stand for all it holds.
//! While it stays broken, a try that ends for another reason than the one
//! told tells each page `broken` again with that reason, still since the
//! watch first broke, and one that ends for the same reason tells nobody.
//! A page that joins meanwhile is told the reason as it then stands, and
//! before it what the watch holds only where the daemon has answered:
//! records whole stand for all a daemon holds, so none are told of one
//! that never said.
//!
//! A daemon can hold a try for ever and end none, as a socket systemd
//! holds does while the unit behind it fails or hangs: one whose backlog
//! is full takes no connection, and one that takes it may give the watch
//! no answer. So each watch keeps a timer on the server's one clock
//! (clock.rs), set as a try begins and again as it connects, and stopped
//! as it is answered or ends. A try that has waited [`SILENT`], or the
//! time its feed names, for either tells the pages `broken`, in words of
//! its own for each; the try goes on waiting, and the answer that comes
//! at last brings `live`. A daemon that fails over and over ends its
//! tries in turn for reasons that differ only by when each met it, so a
//! reason that changes again within ten seconds of the last change told
//! is held back, and told once they have passed if a try still ends for
//! it. One that answers and then fails, try after try, is told live and
//! broken in turn, which is what it is, each break since the first: a
//! break within ten seconds of the watch coming live is the same outage
//! (state.rs holds both rules).
//!
//! A watch is followed on a thread of its own, made as its first page
//! asks. Where the machine gives none, its pages are told `broken` in
//! words of that, and the clock asks again every two seconds for as long
//! as a page reads it, so the watch is followed once there is a thread
//! for it and nothing ends meanwhile.
//!
//! An ask asked once waits for its daemon on a thread of its own too
//! (page.rs), which a socket that takes no connection holds for as long
//! as it takes none: so only [`ASKS`] of them wait on one feed's daemon
//! at a time, and the next is told so at once. An act a page asks (act.rs)
//! waits the same way and counts among them. While one waits for its
//! daemon's answer, a second for the same session is refused, so a press
//! made twice steers once; and each is given a millisecond of its own to
//! name a talk by.
//!
//! A page is told three things, each a JSON line carrying its watch's id:
//! the daemon's own `records`, `changed` and `gone`, trimmed to what the
//! page asked; and `state`, `connecting`, `live` or `broken` (with
//! `reason` and `since`, milliseconds since the epoch), which the daemon
//! interface has no word for because a daemon's own client is never told
//! of a daemon that isn't there.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use daemon_serve::watch::{Held, Watch};
use serde_json::{Map, Value, json};

use crate::clock::Clock;
use crate::config::{Feed, Kind};
use crate::state::State;

/// How long to wait before watching a daemon again once it has gone, as
/// daemon-serve's `watch` waits.
const AGAIN: Duration = Duration::from_secs(2);

/// How long a daemon may keep a try waiting, for its socket to take the
/// connection and then again for the watch's first answer, before its
/// pages are told so, where its feed names no time of its own. A daemon
/// started is held to a second and one a switch restarts to five to be
/// ready again (docs/design.md), and a try connects [`AGAIN`] after the
/// daemon went, so one that keeps to either answers inside this and is
/// never said silent, while a person looking at the page still learns
/// within seconds.
const SILENT: Duration = Duration::from_secs(5);

/// What a page is told of a daemon whose socket has kept a try waiting
/// that long to connect, and of one silent that long once connected.
const UNTAKEN: &str = "the daemon's socket hasn't taken the connection";
const UNANSWERED: &str = "the daemon took the connection and hasn't answered";

/// What a page is told of a watch the machine gave no thread to follow
/// its daemon on.
const UNTHREADED: &str = "the sites' server has no thread to follow the daemon on";

/// How many asks asked once may wait on one feed's daemon at a time: more
/// than the tabs of one page ask together, and few enough that a daemon
/// whose socket takes no connection, which holds each ask's thread for as
/// long as it takes none, costs the server no more threads than a
/// browser's tabs do.
const ASKS: usize = 16;

/// One page's watch: where its lines go, under which id, narrowed to
/// which keys and fields.
#[derive(Debug, Clone)]
pub struct Reader {
    pub id: Value,
    pub keys: Option<BTreeSet<String>>,
    pub fields: Option<Vec<String>>,
    pub to: Sender<Value>,
}

impl Reader {
    /// The answer `answer` as this reader is told it, or none where
    /// nothing in it is the reader's.
    fn told(&self, answer: &Value) -> Option<Value> {
        let mut told = Map::new();
        for part in ["records", "changed"] {
            if let Some(records) = answer.get(part).and_then(Value::as_array) {
                let records: Vec<Value> = records
                    .iter()
                    .filter(|record| self.reads(record.get("key").and_then(Value::as_str)))
                    .map(|record| daemon_serve::asks::trimmed(record, self.fields.as_deref()))
                    .filter(|record| {
                        part == "records" || record.as_object().is_some_and(|r| r.len() > 1)
                    })
                    .collect();
                // Records whole stand for every record held, so they're
                // told even when none are this reader's.
                if part == "records" || !records.is_empty() {
                    told.insert(part.to_owned(), Value::Array(records));
                }
            }
        }
        if let Some(gone) = answer.get("gone").and_then(Value::as_array) {
            let gone: Vec<Value> = gone
                .iter()
                .filter(|key| self.reads(key.as_str()))
                .cloned()
                .collect();
            if !gone.is_empty() {
                told.insert("gone".to_owned(), Value::Array(gone));
            }
        }
        if told.is_empty() {
            return None;
        }
        told.insert("id".to_owned(), self.id.clone());
        Some(Value::Object(told))
    }

    fn reads(&self, key: Option<&str>) -> bool {
        match (&self.keys, key) {
            (_, None) => false,
            (None, Some(_)) => true,
            (Some(keys), Some(key)) => keys.contains(key),
        }
    }

    fn tell(&self, line: Value) -> bool {
        self.to.send(line).is_ok()
    }
}

/// What a try waits for that its daemon may keep from it for ever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waits {
    /// For its socket to take the connection.
    ToConnect,
    /// For the watch's first answer, once connected.
    ToBeAnswered,
}

impl Waits {
    /// What a page is told of a try that has waited its time out for it.
    fn said(self) -> &'static str {
        match self {
            Self::ToConnect => UNTAKEN,
            Self::ToBeAnswered => UNANSWERED,
        }
    }
}

/// What one daemon watch holds, and who reads it.
#[derive(Debug)]
struct Followed {
    held: Held,
    /// Whether the daemon has answered the watch, so what it holds is the
    /// daemon's word: held with none, it says the daemon has none.
    answered: bool,
    state: State,
    readers: BTreeMap<u64, Reader>,
    /// The try that waits, by its number, and what for, so a timer set
    /// for an earlier try, or for what this one waited for before, says
    /// nothing of it.
    waiting: Option<(u64, Waits)>,
}

impl Followed {
    /// Takes in that the watch is broken for `reason` now, telling every
    /// reader where [`State::broken_for`] says they are to be told.
    fn broke(&mut self, reason: String) {
        if let Some(broken) = self.state.broken_for(reason, now()) {
            self.state = broken;
            let state = self.state.clone();
            self.readers
                .retain(|_, reader| reader.tell(state.told(&reader.id)));
        }
    }
}

/// Now, in milliseconds since the epoch, as a page is told a `since`.
pub fn now() -> u128 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0, |now| now.as_millis())
}

/// A daemon watch's name: its feed and its kind.
type Named = (String, String);

/// Leave to ask a feed's daemon once, held for as long as the ask waits.
pub type Leave = Arc<()>;

/// Every daemon watch the server holds, by feed and kind, the one clock
/// their tries are timed by, the leave each feed gives its asks, the acts
/// that wait on a daemon, by its socket and the session's address, and
/// the last millisecond an act was given.
#[derive(Debug)]
pub struct Upstreams {
    followed: Mutex<BTreeMap<Named, Arc<Mutex<Followed>>>>,
    next: Mutex<u64>,
    clock: Arc<Clock>,
    asks: Mutex<BTreeMap<String, Leave>>,
    acts: Mutex<BTreeMap<(PathBuf, String), Leave>>,
    acted: Mutex<u128>,
}

impl Upstreams {
    /// No watch yet, and the clock started, as the server starts.
    ///
    /// # Errors
    ///
    /// The machine gave the clock no thread.
    pub fn start() -> io::Result<Self> {
        Ok(Self {
            followed: Mutex::default(),
            next: Mutex::default(),
            clock: Clock::start()?,
            asks: Mutex::default(),
            acts: Mutex::default(),
            acted: Mutex::default(),
        })
    }

    /// Leave to ask the daemon of `feed` once, or none where [`ASKS`]
    /// asks already wait on it.
    pub fn leave_to_ask(&self, feed: &str) -> Option<Leave> {
        let mut asks = self.asks.lock().unwrap_or_else(PoisonError::into_inner);
        let leave = asks.entry(feed.to_owned()).or_default();
        // The feed's own hold on it is one more than the asks waiting.
        (Arc::strong_count(leave) <= ASKS).then(|| Arc::clone(leave))
    }

    /// Leave to ask the daemon at `socket` to act on the session at
    /// `address`, held until that act is answered, or none while another
    /// act for the same session still waits on its answer.
    pub fn leave_to_act(&self, socket: &Path, address: &str) -> Option<Leave> {
        let mut acts = self.acts.lock().unwrap_or_else(PoisonError::into_inner);
        // An act answered has let its leave go, and is forgotten here.
        acts.retain(|_, leave| Arc::strong_count(leave) > 1);
        let named = (socket.to_owned(), address.to_owned());
        if acts.contains_key(&named) {
            return None;
        }
        Some(Arc::clone(acts.entry(named).or_default()))
    }

    /// The millisecond an act asked at `now`, milliseconds since the
    /// epoch, is given: `now`, or the first after the last given, so no
    /// two talks this server opens go under one id.
    pub fn acted_at(&self, now: u128) -> u128 {
        let mut last = self.acted.lock().unwrap_or_else(PoisonError::into_inner);
        *last = now.max(last.saturating_add(1));
        *last
    }

    /// A number no reader or watch of this server has been given.
    fn number(&self) -> u64 {
        let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
        *next += 1;
        *next
    }

    /// Adds `reader` to the watch of `kind` on the feed named `feed`, as
    /// `declared` says it, opening that watch where none is open, and
    /// tells the reader what it holds now, where its daemon has answered,
    /// and how it stands; answers the number that takes it off.
    pub fn watch(
        self: &Arc<Self>,
        feed: &str,
        declared: &Feed,
        kind: (&str, &Kind),
        reader: Reader,
    ) -> u64 {
        let number = self.number();
        let name = (feed.to_owned(), kind.0.to_owned());
        let mut all = self.followed.lock().unwrap_or_else(PoisonError::into_inner);
        let followed = all.entry(name.clone()).or_insert_with(|| {
            let followed = Arc::new(Mutex::new(Followed {
                held: Held::default(),
                answered: false,
                state: State::Connecting,
                readers: BTreeMap::new(),
                waiting: None,
            }));
            let following = Following {
                upstreams: Arc::clone(self),
                name,
                number: self.number(),
                socket: declared.socket.clone(),
                silent: declared.silent.unwrap_or(SILENT),
                asked: asked(kind.0, kind.1),
                followed: Arc::clone(&followed),
            };
            following.start();
            followed
        });
        let mut followed = followed.lock().unwrap_or_else(PoisonError::into_inner);
        let records: Vec<Value> = followed
            .held
            .records()
            .map(|(_, record)| record.clone())
            .collect();
        // A watch its daemon never answered holds nothing of the daemon's:
        // told whole, and none, that would say the daemon has none.
        if followed.answered
            && let Some(now) = reader.told(&json!({"records": records}))
        {
            reader.tell(now);
        }
        reader.tell(followed.state.told(&reader.id));
        followed.readers.insert(number, reader);
        number
    }

    /// Takes the reader `number` off the watch of `kind` on `feed`.
    pub fn unwatch(&self, feed: &str, kind: &str, number: u64) {
        let all = self.followed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(followed) = all.get(&(feed.to_owned(), kind.to_owned())) {
            followed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .readers
                .remove(&number);
        }
    }

    /// Drops the watch `name` once nobody reads it, answering whether it
    /// did, so its thread ends rather than holding a socket for nobody.
    fn let_go(&self, name: &(String, String), followed: &Mutex<Followed>) -> bool {
        let mut all = self.followed.lock().unwrap_or_else(PoisonError::into_inner);
        let empty = followed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .readers
            .is_empty();
        if empty {
            all.remove(name);
        }
        empty
    }
}

/// What the server asks the daemon for a kind: its declared fields, depth
/// and how many of the latest, so every page shares one watch.
fn asked(kind: &str, declared: &Kind) -> Value {
    let mut asked = json!({"kind": kind});
    if let Some(fields) = &declared.fields {
        asked["fields"] = json!(fields);
    }
    if let Some(deep) = &declared.deep {
        asked["deep"] = json!(deep);
    }
    // docs/daemons.md says a daemon that doesn't know `latest` passes over it
    // and tells every record, and daemon-serve's asks.rs takes a watch's
    // fields by name, so a daemon-serve daemon that doesn't know it sends
    // every record, as before. The node lives in the mycelium repository, and
    // nothing here checks that it passes over `latest` too: that is for its
    // own tests to say.
    if let Some(latest) = declared.latest {
        asked["latest"] = json!(latest);
    }
    asked
}

/// What following a watch takes: its `name`, its timer's `number` on the
/// clock, what is `asked` of the daemon at `socket`, which may keep a try
/// waiting `silent` to connect, and as long again for its first answer,
/// before its pages are told, and the watch itself. Kept whole, so a
/// watch the machine gave no thread can be started again.
#[derive(Clone)]
struct Following {
    upstreams: Arc<Upstreams>,
    name: Named,
    number: u64,
    socket: PathBuf,
    silent: Duration,
    asked: Value,
    followed: Arc<Mutex<Followed>>,
}

impl Following {
    /// What the watch is, in the words the clock says its timer by.
    fn of(&self) -> String {
        format!("the watch of {} on the feed {}", self.name.1, self.name.0)
    }

    /// Starts following the watch on a thread of its own. Where the
    /// machine gives none, the watch's pages are told so, as of any
    /// break, and the clock starts it again [`AGAIN`] on, unless nobody
    /// reads it by then: no page is left on a watch nothing follows.
    fn start(self) {
        let follower = self.clone();
        if thread::Builder::new()
            .spawn(move || follower.follows())
            .is_ok()
        {
            return;
        }
        let mut now = self.followed.lock().unwrap_or_else(PoisonError::into_inner);
        now.broke(UNTHREADED.to_owned());
        drop(now);
        let clock = Arc::clone(&self.upstreams.clock);
        let (number, of) = (self.number, self.of());
        let mut waiting = Some(self);
        clock.set(number, &of, AGAIN, move || {
            let following = waiting.take()?;
            if !following
                .upstreams
                .let_go(&following.name, &following.followed)
            {
                following.start();
            }
            None
        });
    }

    /// Follows the watch until nobody reads it.
    fn follows(self) {
        let Self {
            upstreams,
            name,
            number,
            socket,
            silent,
            asked,
            followed,
        } = &self;
        let clock = &upstreams.clock;
        let of = self.of();
        let waits = |waiting| timed(clock, (*number, &of), followed, waiting, *silent);
        for tried in 0_u64.. {
            // The client connects and asks in one step that says nothing
            // until both are done, so the try is timed from before it.
            waits((tried, Waits::ToConnect));
            let asking = Watch::asking(socket, asked);
            if asking.is_ok() {
                waits((tried, Waits::ToBeAnswered));
            }
            let reason = match asking {
                Err(why) => format!("{} doesn't answer: {why}", socket.display()),
                Ok(mut watch) => loop {
                    match watch.answer() {
                        Ok(answer) => {
                            let mut now = followed.lock().unwrap_or_else(PoisonError::into_inner);
                            if now.waiting.take().is_some() {
                                clock.stop(*number);
                            }
                            now.held.took(&answer);
                            now.answered = true;
                            if let Some(live) = now.state.answered(self::now()) {
                                now.state = live;
                                let state = now.state.clone();
                                now.readers
                                    .retain(|_, reader| reader.tell(state.told(&reader.id)));
                            }
                            now.readers.retain(|_, reader| {
                                reader.told(&answer).is_none_or(|line| reader.tell(line))
                            });
                        }
                        Err(why) => break why.to_string(),
                    }
                    if upstreams.let_go(name, followed) {
                        return;
                    }
                },
            };
            {
                let mut now = followed.lock().unwrap_or_else(PoisonError::into_inner);
                now.waiting = None;
                clock.stop(*number);
                now.broke(reason);
            }
            if upstreams.let_go(name, followed) {
                return;
            }
            thread::sleep(AGAIN);
        }
    }
}

/// Notes that a try of `followed` now waits, as `waiting` says by the
/// try's number and what it waits for, and sets the watch's timer on
/// `clock`, by its `number` and what the watch is `of`, for it: once
/// `silent` has passed with the try still waiting for the same, the
/// watch's pages are told so. The try itself is never ended, since the
/// daemon may take it or answer yet, and only what its pages are told
/// changes.
fn timed(
    clock: &Clock,
    (number, of): (u64, &str),
    followed: &Arc<Mutex<Followed>>,
    waiting: (u64, Waits),
    silent: Duration,
) {
    followed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .waiting = Some(waiting);
    let followed = Arc::clone(followed);
    clock.set(number, of, silent, move || {
        let mut now = followed.lock().unwrap_or_else(PoisonError::into_inner);
        if now.waiting != Some(waiting) {
            return None;
        }
        let said = waiting.1.said();
        now.broke(said.to_owned());
        // Where another reason changed too lately for this one to be told
        // yet, it is weighed again at the pace a try would be.
        (!now.state.says(said)).then_some(AGAIN)
    });
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    fn reader(keys: Option<&[&str]>, fields: Option<&[&str]>) -> (Reader, mpsc::Receiver<Value>) {
        let (to, heard) = mpsc::channel();
        let reader = Reader {
            id: json!(7),
            keys: keys.map(|keys| keys.iter().map(|key| (*key).to_owned()).collect()),
            fields: fields.map(|fields| fields.iter().map(|field| (*field).to_owned()).collect()),
            to,
        };
        (reader, heard)
    }

    #[test]
    fn a_reader_is_told_an_answer_under_its_own_id() {
        let (reader, _) = reader(None, None);
        let told = reader.told(&json!({"id": 2, "changed": [{"key": "session:a", "step": null}]}));
        assert_eq!(
            told,
            Some(json!({"id": 7, "changed": [{"key": "session:a", "step": null}]})),
            "a dropped field stays null, so the page drops it too"
        );
    }

    #[test]
    fn a_reader_narrowed_to_keys_hears_only_those() {
        let (reader, _) = reader(Some(&["session:a"]), None);
        let answer =
            json!({"changed": [{"key": "session:b", "title": "B"}], "gone": ["session:b"]});
        assert_eq!(reader.told(&answer), None, "nothing of its");
        let whole = json!({"records": [{"key": "session:a"}, {"key": "session:b"}]});
        assert_eq!(
            reader.told(&whole),
            Some(json!({"id": 7, "records": [{"key": "session:a"}]}))
        );
    }

    #[test]
    fn a_reader_narrowed_to_fields_hears_no_change_without_one() {
        let (reader, _) = reader(None, Some(&["title"]));
        let answer = json!({"changed": [{"key": "session:a", "step": "edit"}]});
        assert_eq!(reader.told(&answer), None);
        let empty = json!({"records": []});
        assert_eq!(
            reader.told(&empty),
            Some(json!({"id": 7, "records": []})),
            "records whole, even none, stand for all"
        );
    }

    #[test]
    fn a_timer_says_nothing_of_a_try_that_has_moved_on() {
        let clock = Clock::start().expect("a thread for the clock");
        let (reader, heard) = reader(None, None);
        let followed = Arc::new(Mutex::new(Followed {
            held: Held::default(),
            answered: false,
            state: State::Connecting,
            readers: BTreeMap::from([(1, reader)]),
            waiting: None,
        }));
        // The clock is held in a ring due first, so however the machine
        // stalls, the try's timer rings only once the try has moved on.
        let (go, held) = mpsc::channel::<()>();
        clock.set(0, "the case's hold", Duration::ZERO, move || {
            let _ = held.recv();
            None
        });
        // A try connects just as its time to connect runs out, too late
        // for its timer to be set anew before it rings: the follower has
        // noted what the try waits for now, and the timer for what it
        // waited for before finds that it speaks for nothing.
        let soon = Duration::from_millis(100);
        let of = (1, "the case's watch");
        timed(&clock, of, &followed, (0, Waits::ToConnect), soon);
        let mut now = followed.lock().expect("the watch");
        now.waiting = Some((0, Waits::ToBeAnswered));
        drop(now);
        // One more timer, due after the try's: by its ring that has rung.
        let (after, passed) = mpsc::channel();
        clock.set(2, "the case's last", 2 * soon, move || {
            let _ = after.send(());
            None
        });
        go.send(()).expect("the clock is held in its first ring");
        let waited = passed.recv_timeout(Duration::from_secs(10));
        waited.expect("the timer due last rings");
        assert_eq!(
            heard.try_recv().ok(),
            None,
            "a try that had connected was said not to have, by the timer set before it did"
        );
    }

    #[test]
    fn a_second_act_for_a_session_waits_for_the_first_to_be_answered() {
        let upstreams = Upstreams::start().expect("a thread for the clock");
        let node = Path::new("/run/node.sock");
        let first = upstreams.leave_to_act(node, "SKIFF7");
        assert!(first.is_some(), "the first act for a session was refused");
        assert!(
            upstreams.leave_to_act(node, "SKIFF7").is_none(),
            "a second act was let through while the first waits"
        );
        assert!(
            upstreams.leave_to_act(node, "TERN42").is_some(),
            "an act for another session was held back"
        );
        assert!(
            upstreams
                .leave_to_act(Path::new("/run/other.sock"), "SKIFF7")
                .is_some(),
            "an act asked of another daemon was held back"
        );
        drop(first);
        assert!(
            upstreams.leave_to_act(node, "SKIFF7").is_some(),
            "an act made once the first was answered was refused"
        );
    }

    #[test]
    fn no_two_acts_are_given_the_same_millisecond() {
        let upstreams = Upstreams::start().expect("a thread for the clock");
        let given = [7, 7, 5, 9, 9].map(|now| upstreams.acted_at(now));
        assert_eq!(given, [7, 8, 9, 10, 11]);
    }
}
