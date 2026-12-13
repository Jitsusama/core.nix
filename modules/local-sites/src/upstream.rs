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
//! A page that joins meanwhile is told the reason as it then stands.
//!
//! A daemon that takes the connection and gives the watch no answer ends
//! no try, as a socket systemd holds does while the unit behind it fails
//! or hangs. So a clock beside each try that connects tells the pages
//! `broken`, in words of its own, once the daemon has been silent for
//! [`SILENT`] or the time its feed names; the try goes on waiting, and
//! the answer that comes at last brings `live`. A daemon that fails over
//! and over ends its tries in turn for reasons that differ only by when
//! each met it, so a reason that changes again within [`RESTATED`] of the
//! last change told is held back, and told once that has passed if a try
//! still ends for it.
//!
//! A page is told three things, each a JSON line carrying its watch's id:
//! the daemon's own `records`, `changed` and `gone`, trimmed to what the
//! page asked; and `state`, `connecting`, `live` or `broken` (with
//! `reason` and `since`, milliseconds since the epoch), which the daemon
//! interface has no word for because a daemon's own client is never told
//! of a daemon that isn't there.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use daemon_serve::watch::{Held, Watch};
use serde_json::{Map, Value, json};

use crate::config::{Feed, Kind};

/// How long to wait before watching a daemon again once it has gone, as
/// daemon-serve's `watch` waits.
const AGAIN: Duration = Duration::from_secs(2);

/// How long a daemon may hold a watch's connection unanswered before its
/// pages are told so, where its feed names no time of its own. A daemon
/// started is held to a second and one a switch restarts to five to be
/// ready again (docs/design.md), and a try connects [`AGAIN`] after the
/// daemon went, so one that keeps to either answers inside this and is
/// never said silent, while a person looking at the page still learns
/// within seconds.
const SILENT: Duration = Duration::from_secs(5);

/// What a page is told of a daemon silent for that long.
const UNANSWERED: &str = "the daemon took the connection and hasn't answered";

/// How often, at the most, a watch that stays broken tells its pages a
/// reason that changed: five tries, long enough to read a line before it
/// moves and short enough that the reason an outage settles on is told
/// within seconds. The first change is told at once.
const RESTATED: Duration = Duration::from_secs(10);

/// How a daemon's watch stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Connecting,
    Live,
    Broken {
        reason: String,
        since: u128,
        /// When its reason last changed, which no page is told: the next
        /// change waits [`RESTATED`] from it.
        restated: Option<u128>,
    },
}

impl State {
    /// The line a page is told it in, under its watch's `id`.
    fn told(&self, id: &Value) -> Value {
        match self {
            Self::Connecting => json!({"id": id, "state": "connecting"}),
            Self::Live => json!({"id": id, "state": "live"}),
            Self::Broken { reason, since, .. } => {
                json!({"id": id, "state": "broken", "reason": reason, "since": since})
            }
        }
    }

    /// How a watch standing so stands once a try has ended for `reason` at
    /// `at`, or none where its pages are to be told nothing: broken since
    /// it first broke, whatever the reason has become. A reason is weighed
    /// by its words, which are what a page shows of it, and never with its
    /// time, since each try has its own and every page would be told every
    /// two seconds what it already reads. One that changed within
    /// [`RESTATED`] of the last change is held back, the clock read either
    /// way in case it was set back, so a daemon failing two ways in turn
    /// moves a page's line at most that often; the try after weighs its
    /// own reason afresh, so what an outage settles on is told.
    fn broken_for(&self, reason: String, at: u128) -> Option<Self> {
        let (since, restated) = match self {
            Self::Broken { reason: told, .. } if *told == reason => return None,
            Self::Broken {
                restated: Some(last),
                ..
            } if at.abs_diff(*last) < RESTATED.as_millis() => return None,
            Self::Broken { since, .. } => (*since, Some(at)),
            Self::Connecting | Self::Live => (at, None),
        };
        Some(Self::Broken {
            reason,
            since,
            restated,
        })
    }

    /// Whether it stands broken for `reason`.
    fn says(&self, reason: &str) -> bool {
        matches!(self, Self::Broken { reason: told, .. } if told == reason)
    }
}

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

/// What one daemon watch holds, and who reads it.
#[derive(Debug)]
struct Followed {
    held: Held,
    state: State,
    readers: BTreeMap<u64, Reader>,
    /// The try that has connected and waits for its first answer, by its
    /// number, so a clock started beside an earlier one says nothing of it.
    waiting: Option<u64>,
}

impl Followed {
    /// Takes in that the watch is broken for `reason` now, telling every
    /// reader where [`State::broken_for`] says they are to be told.
    fn broke(&mut self, reason: String) {
        let at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |at| at.as_millis());
        if let Some(broken) = self.state.broken_for(reason, at) {
            self.state = broken;
            let state = self.state.clone();
            self.readers
                .retain(|_, reader| reader.tell(state.told(&reader.id)));
        }
    }
}

/// A daemon watch's name: its feed and its kind.
type Named = (String, String);

/// Every daemon watch the server holds, by feed and kind.
#[derive(Debug, Default)]
pub struct Upstreams {
    followed: Mutex<BTreeMap<Named, Arc<Mutex<Followed>>>>,
    next: Mutex<u64>,
}

impl Upstreams {
    /// Adds `reader` to the watch of `kind` on the feed named `feed`, as
    /// `declared` says it, opening that watch where none is open, and
    /// tells the reader what it holds now; answers the number that takes
    /// it off.
    pub fn watch(
        self: &Arc<Self>,
        feed: &str,
        declared: &Feed,
        kind: (&str, &Kind),
        reader: Reader,
    ) -> u64 {
        let number = {
            let mut next = self.next.lock().unwrap_or_else(PoisonError::into_inner);
            *next += 1;
            *next
        };
        let name = (feed.to_owned(), kind.0.to_owned());
        let mut all = self.followed.lock().unwrap_or_else(PoisonError::into_inner);
        let followed = all.entry(name.clone()).or_insert_with(|| {
            let followed = Arc::new(Mutex::new(Followed {
                held: Held::default(),
                state: State::Connecting,
                readers: BTreeMap::new(),
                waiting: None,
            }));
            follow(
                Arc::clone(self),
                name,
                (declared.socket.clone(), declared.silent.unwrap_or(SILENT)),
                asked(kind.0, kind.1),
                Arc::clone(&followed),
            );
            followed
        });
        let mut followed = followed.lock().unwrap_or_else(PoisonError::into_inner);
        let records: Vec<Value> = followed
            .held
            .records()
            .map(|(_, record)| record.clone())
            .collect();
        if followed.state != State::Connecting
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

/// Follows the watch `name` asking `asked` of the daemon at `socket`,
/// which may hold a connection unanswered for `silent` before its pages
/// are told, until nobody reads it.
fn follow(
    upstreams: Arc<Upstreams>,
    name: (String, String),
    (socket, silent): (PathBuf, Duration),
    asked: Value,
    followed: Arc<Mutex<Followed>>,
) {
    thread::spawn(move || {
        for tried in 0_u64.. {
            let asking = Watch::asking(&socket, &asked);
            if asking.is_ok() {
                unanswered(&followed, tried, silent);
            }
            let reason = match asking {
                Err(why) => format!("{} doesn't answer: {why}", socket.display()),
                Ok(mut watch) => loop {
                    match watch.answer() {
                        Ok(answer) => {
                            let mut now = followed.lock().unwrap_or_else(PoisonError::into_inner);
                            now.waiting = None;
                            now.held.took(&answer);
                            if now.state != State::Live {
                                now.state = State::Live;
                                let state = State::Live;
                                now.readers
                                    .retain(|_, reader| reader.tell(state.told(&reader.id)));
                            }
                            now.readers.retain(|_, reader| {
                                reader.told(&answer).is_none_or(|line| reader.tell(line))
                            });
                        }
                        Err(why) => break why.to_string(),
                    }
                    if upstreams.let_go(&name, &followed) {
                        return;
                    }
                },
            };
            {
                let mut now = followed.lock().unwrap_or_else(PoisonError::into_inner);
                now.waiting = None;
                now.broke(reason);
            }
            if upstreams.let_go(&name, &followed) {
                return;
            }
            thread::sleep(AGAIN);
        }
    });
}

/// Starts the clock beside try `tried` of `followed`, which has connected
/// and waits for its first answer: once `silent` has passed with it still
/// waiting, the watch's pages are told the daemon took the connection and
/// hasn't answered. The try itself is never ended, since the daemon may
/// answer yet, and only what its pages are told changes.
fn unanswered(followed: &Arc<Mutex<Followed>>, tried: u64, silent: Duration) {
    let waits = Some(tried);
    followed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .waiting = waits;
    let followed = Arc::clone(followed);
    thread::spawn(move || {
        let mut wait = silent;
        loop {
            thread::sleep(wait);
            let mut now = followed.lock().unwrap_or_else(PoisonError::into_inner);
            if now.waiting != waits {
                return;
            }
            now.broke(UNANSWERED.to_owned());
            if now.state.says(UNANSWERED) {
                return;
            }
            // Another reason changed too lately for this one to be told
            // yet, so it is weighed again at the pace a try would be.
            wait = AGAIN;
        }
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
    fn a_broken_state_says_why_and_since_when() {
        let broken = State::Broken {
            reason: "gone".to_owned(),
            since: 5,
            restated: Some(9),
        };
        assert_eq!(
            broken.told(&json!(3)),
            json!({"id": 3, "state": "broken", "reason": "gone", "since": 5})
        );
    }

    /// Each time a watch's pages are told it is broken through `tries`, as
    /// when, why and since when: each try ends at a time for a reason, or
    /// with an answer, which brings the watch live.
    fn said(tries: &[(u128, Option<&str>)]) -> Vec<String> {
        let mut state = State::Live;
        let mut said = Vec::new();
        for (at, reason) in tries {
            let Some(reason) = reason else {
                state = State::Live;
                continue;
            };
            if let Some(broken) = state.broken_for((*reason).to_owned(), *at) {
                state = broken;
                said.push(format!(
                    "{at}: {reason} since {}",
                    state.told(&json!(1))["since"]
                ));
            }
        }
        said
    }

    #[test]
    fn a_try_ending_for_the_reason_told_tells_nobody() {
        let hung_up = Some("hung up");
        assert_eq!(
            said(&[(5, hung_up), (2005, hung_up), (60_005, hung_up)]),
            ["5: hung up since 5"]
        );
    }

    #[test]
    fn a_try_ending_for_another_reason_says_it_since_the_first_break() {
        assert_eq!(
            said(&[(5, Some("hung up")), (2005, Some("refused"))]),
            ["5: hung up since 5", "2005: refused since 5"]
        );
    }

    #[test]
    fn a_reason_that_comes_back_is_told_only_once_the_last_change_has_stood() {
        let turned = [(0, Some("hung up")), (2000, Some("refused"))];
        let told = ["0: hung up since 0", "2000: refused since 0"];
        assert_eq!(
            said(&[turned[0], turned[1], (4000, Some("hung up"))]),
            told,
            "a reason back two seconds after the last change moved the line again"
        );
        assert_eq!(
            said(&[turned[0], turned[1], (11_999, Some("hung up"))]),
            told,
            "a reason back inside ten seconds of the last change moved the line again"
        );
        assert_eq!(
            said(&[turned[0], turned[1], (12_000, Some("hung up"))]),
            [told[0], told[1], "12000: hung up since 0"],
            "a reason back ten seconds after the last change was never told"
        );
    }

    #[test]
    fn two_reasons_in_turn_move_the_line_once_in_ten_seconds() {
        // A daemon failing over and over: hung up on, then refused, every
        // two seconds for twenty-four.
        let ways = ["hung up", "refused"];
        let tries: Vec<(u128, Option<&str>)> = (0_u8..=12)
            .map(|tried| (u128::from(tried) * 2000, Some(ways[usize::from(tried % 2)])))
            .collect();
        assert_eq!(
            said(&tries),
            [
                "0: hung up since 0",
                "2000: refused since 0",
                "12000: hung up since 0",
                "22000: refused since 0"
            ],
            "the first change is told at once, and each after it ten seconds on"
        );
    }

    #[test]
    fn a_second_outage_is_since_its_own_break_and_its_first_change_told_at_once() {
        let first = [(5, Some("hung up")), (2005, Some("refused")), (3000, None)];
        let second = [(9000, Some("refused")), (9500, Some("hung up"))];
        assert_eq!(
            said(&[first[0], first[1], first[2], second[0], second[1]]),
            [
                "5: hung up since 5",
                "2005: refused since 5",
                "9000: refused since 9000",
                "9500: hung up since 9000"
            ],
            "an outage after a live one kept the last one's time or its last change"
        );
    }
}
