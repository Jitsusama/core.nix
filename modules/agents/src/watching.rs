//! Which of the mycelium's places are watched, so each is made when its
//! watch begins and let go when it ends (ready.rs). A page is asked for
//! by watching its place, and daemon-serve can say whether a place is
//! watched only once it's told the place's name, so the names come from
//! the watches as they begin.
//!
//! A watch beginning is heard on its connection's thread before it is
//! answered. What it names is noted as arriving, the daemon's loop is
//! woken to make it, and the connection waits a moment for the making,
//! so the first answer holds the rows rather than an empty place that
//! fills a moment later. A name arriving is made whether or not a watch
//! holds it yet; it stops arriving once its watch is held, and after a
//! few seconds if the connection hung up before it was.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use daemon_serve::serve::{Shared, Wanted};
use serde_json::json;

use crate::asks::Asks;
use crate::inputs::Inputs;
use crate::measured::Paced;
use crate::ready::{MAKERS, Makers, Ready, Watched};
use crate::realm::Realm;
use crate::session::Session;
use crate::sources::Heard;
use crate::typed::Typed;
use crate::{cells_search, clock, portals};

/// How long a watch beginning waits for what it names to be made. The
/// loop makes a place in a few milliseconds; past this the watch is
/// answered with what is held and told the rest as it's made.
const WAITS: Duration = Duration::from_millis(250);

/// How long a name stays arriving with no watch holding it, which is
/// only as long as a connection takes to hold the watch it asked for.
const ARRIVES_WITHIN: Duration = Duration::from_secs(5);

/// The kinds a place's rows and headline are served as, which a watch
/// names with the place.
const OF_A_PLACE: [&str; 2] = ["row", "head"];

#[derive(Default)]
struct Held {
    /// Each kind and place a watch named that these makers make, kept
    /// while a watch still holds it.
    named: BTreeSet<(String, String)>,
    /// The places and keys asked for whose watch isn't held yet, each
    /// with when it stops counting.
    arriving: BTreeMap<String, Instant>,
    /// The places and keys the loop last made.
    made: BTreeSet<String>,
}

/// What the watches name of the mycelium's places, shared between the
/// connections that ask and the loop that makes.
pub struct Watching {
    makers: Makers,
    held: Mutex<Held>,
    made: Condvar,
    /// Whether a watch began or ended, or something else moved that only
    /// the places read, since the loop last looked.
    moved: AtomicBool,
}

impl Default for Watching {
    fn default() -> Self {
        Self::of(MAKERS)
    }
}

/// The name a kind and place are made under: the place for its rows and
/// headline, else the one key of that kind there (`summary:mycelium`).
fn name_of(kind: &str, place: &str) -> String {
    if OF_A_PLACE.contains(&kind) {
        place.to_owned()
    } else {
        format!("{kind}:{place}")
    }
}

impl Watching {
    /// Nothing watched yet, of what `makers` make.
    pub fn of(makers: Makers) -> Self {
        Self {
            makers,
            held: Mutex::default(),
            made: Condvar::new(),
            moved: AtomicBool::new(false),
        }
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Each kind and place a watch beginning names that these make.
    fn pairs(&self, wanted: &Wanted<'_>) -> Vec<(String, String)> {
        let (true, None, Some(places)) = (wanted.watching, wanted.keys, wanted.places) else {
            return Vec::new();
        };
        let pairs = wanted.kinds.iter().flat_map(|kind| {
            places
                .iter()
                .filter(move |place| self.makers.makes(&name_of(kind, place)))
                .map(move |place| (kind.clone(), place.clone()))
        });
        pairs.collect()
    }

    /// The keys a watch beginning names one by one that these make.
    fn keyed(&self, wanted: &Wanted<'_>) -> Vec<String> {
        let keys = wanted.keys.filter(|_| wanted.watching).unwrap_or_default();
        let ours = keys.iter().filter(|key| self.makers.makes(key));
        ours.cloned().collect()
    }

    /// What a watch beginning names that these make: each kind and
    /// place, and every name they're made under, its keys among them.
    fn asks(&self, wanted: &Wanted<'_>) -> (Vec<(String, String)>, Vec<String>) {
        let pairs = self.pairs(wanted);
        let mut names: Vec<String> = pairs
            .iter()
            .map(|(kind, place)| name_of(kind, place))
            .chain(self.keyed(wanted))
            .collect();
        names.sort();
        names.dedup();
        (pairs, names)
    }

    /// Notes what a watch beginning at `now` names as arriving, and
    /// answers the names the loop is to make before it's answered.
    pub fn asked(&self, wanted: &Wanted<'_>, now: Instant) -> Vec<String> {
        let (pairs, names) = self.asks(wanted);
        if names.is_empty() {
            return names;
        }
        let mut held = self.held();
        held.named.extend(pairs);
        for name in &names {
            held.arriving.insert(name.clone(), now + ARRIVES_WITHIN);
        }
        drop(held);
        self.moved.store(true, Ordering::Release);
        names
    }

    /// Waits until the loop has made `names`, or `at_most` passes.
    pub fn wait(&self, names: &[String], at_most: Duration) {
        let unmade = |held: &mut Held| !names.iter().all(|name| held.made.contains(name));
        let waited = self.made.wait_timeout_while(self.held(), at_most, unmade);
        drop(waited.unwrap_or_else(PoisonError::into_inner));
    }

    /// A watch asked for is held now, so what it names is the watch's to
    /// keep and goes once it ends.
    pub fn begun(&self, wanted: &Wanted<'_>) {
        let (_, names) = self.asks(wanted);
        let mut held = self.held();
        for name in names {
            held.arriving.remove(&name);
        }
    }

    /// Whether a watch names the rows or the headline of any place, so
    /// one is on screen. What moves by itself, as a machine's measures
    /// do, is made for it as it moves, and seldom otherwise.
    pub fn shows(&self) -> bool {
        let held = self.held();
        let mut kinds = held.named.iter().map(|(kind, _)| kind.as_str());
        kinds.any(|kind| OF_A_PLACE.contains(&kind))
    }

    /// Says something only the places read has moved: a watch began or
    /// ended, or Joel changed what one of them keeps.
    pub fn moves(&self) {
        self.moved.store(true, Ordering::Release);
    }

    /// Whether anything has, since this was last asked.
    pub fn moved(&self) -> bool {
        self.moved.swap(false, Ordering::AcqRel)
    }

    /// What is watched at `now`: each place named whose rows or headline
    /// `holds` says a watch holds, each key of `keys` these make, and
    /// what is still arriving. A place named that nothing holds any more
    /// is forgotten. `holds` is asked with nothing here locked, since
    /// daemon-serve tells of a watch ending under the lock it answers
    /// that by.
    pub fn watched_by(
        &self,
        holds: impl Fn(&str, &str) -> bool,
        keys: &BTreeSet<String>,
        now: Instant,
    ) -> Watched {
        let (named, arriving) = {
            let mut held = self.held();
            held.arriving.retain(|_, until| *until > now);
            let arriving: BTreeSet<String> = held.arriving.keys().cloned().collect();
            (held.named.clone(), arriving)
        };
        let mut watched = Watched::default();
        let mut unheld = Vec::new();
        for (kind, place) in named {
            let name = name_of(&kind, &place);
            if holds(&kind, &place) || arriving.contains(&name) {
                watched.add(name);
            } else {
                unheld.push((kind, place, name));
            }
        }
        let ours = keys.iter().filter(|key| self.makers.makes(key));
        for name in ours.chain(&arriving) {
            watched.add(name.clone());
        }
        let mut held = self.held();
        for (kind, place, name) in unheld {
            // One asked for again meanwhile is arriving, and kept.
            if !held.arriving.contains_key(&name) {
                held.named.remove(&(kind, place));
            }
        }
        watched
    }

    /// Says the loop has made `watched`, to each watch waiting on it.
    pub fn made(&self, watched: &Watched) {
        self.held().made = watched.names().cloned().collect();
        self.made.notify_all();
    }
}

/// The mycelium's places as the daemon's loop holds them: what the
/// watches name of them, each as last told, and what their own asks
/// keep.
pub struct Places {
    watching: Arc<Watching>,
    ready: Ready,
    asks: Arc<Asks>,
    typed: Typed,
    /// What of the machines' measures the places were last made from.
    measures: Paced,
}

/// When Joel last wrote in each session that says so, by its address:
/// a presence's `spoken_at`, which a harness that knows it says.
fn spoken(inputs: &Inputs) -> Vec<(String, i64)> {
    let sessions = inputs.sessions.records();
    sessions
        .filter_map(|(_, one)| {
            let session = Session(one);
            let at = clock::ms_of(session.presence()?.get("spoken_at")?)?;
            Some((session.address().to_owned(), at))
        })
        .collect()
}

impl Places {
    /// Makes what is watched of the places from `inputs` and tells
    /// `shared`'s watches what moved, letting go what nothing watches
    /// now. The loop's, at each making of the rows. A search asked of a
    /// place is answered here too, from the same realm, and a portal
    /// turned to a cell is kept as his being with it, as is each cell
    /// he wrote in: by the harness's record of his lines here, and by
    /// what a presence says of when he last spoke.
    pub fn serve(&mut self, shared: &Shared, inputs: &Inputs) {
        // Whatever moved is made here.
        self.watching.moved();
        self.asks.moved();
        self.measures
            .made(inputs.measured.tellings(), Instant::now());
        let now = clock::now_ms();
        let ms = i64::try_from(now).unwrap_or(i64::MAX);
        let shown = portals::open(&inputs.portals_open, &inputs.processes);
        self.asks.shows(
            shown
                .into_iter()
                .map(|portal| portal.cell)
                .filter(|cell| !cell.is_empty())
                .collect(),
            ms,
        );
        let mut wrote = self.typed.said(ms);
        wrote.extend(spoken(inputs));
        self.asks.wrote(&wrote, ms);
        let searched = self.asks.searched();
        let holds = |kind: &str, place: &str| shared.watches(kind, place);
        let keys = shared.keys_watched();
        let watched = self.watching.watched_by(holds, &keys, Instant::now());
        if !(watched.is_empty() && self.ready.is_empty() && searched.is_empty()) {
            let desk = self.asks.desk();
            let moved = inputs.knowing(now, |known| {
                let realm = Realm::of(inputs, known, ms)
                    .at(&desk)
                    .named(self.asks.realm());
                for (number, said) in searched {
                    self.asks.found(number, cells_search::answer(&realm, &said));
                }
                self.ready.take(&realm, &watched)
            });
            if !moved.is_empty() {
                shared.mend(moved.changed, &moved.gone, json!({}));
            }
        }
        // Said once the watches are told, so one waiting is answered
        // with the rows.
        self.watching.made(&watched);
    }

    /// The same, only where a watch began or ended, a place's own
    /// keeping moved, or the machines' measures owe a making
    /// (measured.rs): the loop's where nothing the rows read did, since
    /// a place's rows are owed, or let go, all the same. Answers whether
    /// it served.
    pub fn serve_moved(&mut self, shared: &Shared, inputs: &Inputs) -> bool {
        let heard = inputs.measured.tellings();
        let measured = self
            .measures
            .owes(heard, self.watching.shows(), Instant::now());
        // Each asked, so none is left saying it moved.
        let moved = self.watching.moved() | self.asks.moved() | measured;
        if moved {
            self.serve(shared, inputs);
        }
        moved
    }
}

/// Has `shared` say each watch of the mycelium's places as it begins or
/// ends, and wakes the loop that hears `to`, as an ask of Joel's own
/// does, to make or let go what it names: stepping in to a place is his
/// doing, so what's heard just after is made at once too (floor.rs).
/// `asks` is what the places' own asks keep (asks.rs), and the record
/// of the lines he typed is read from beside `steer` (typed.rs).
pub fn follow(shared: &Shared, to: Sender<Heard>, asks: Arc<Asks>, steer: &Path) -> Places {
    let watching = Arc::new(Watching::default());
    heard_by(shared, &watching, move || {
        let _ = to.send(Heard::Asked);
    });
    Places {
        watching,
        ready: Ready::default(),
        asks,
        typed: Typed::beside(steer),
        measures: Paced::default(),
    }
}

/// Has `shared` say each watch beginning or ending to `watching`, and
/// `wake` the loop.
fn heard_by(
    shared: &Shared,
    watching: &Arc<Watching>,
    wake: impl Fn() + Clone + Send + Sync + 'static,
) {
    let (this, woken) = (Arc::clone(watching), wake.clone());
    shared.fresh(Box::new(move |wanted| {
        let names = this.asked(wanted, Instant::now());
        if !names.is_empty() {
            woken();
            this.wait(&names, WAITS);
        }
    }));
    let this = Arc::clone(watching);
    shared.begun(Box::new(move |wanted| this.begun(wanted)));
    let this = Arc::clone(watching);
    // Told under the lock that holds the watches, so it only wakes.
    shared.on_watches(Box::new(move || {
        this.moves();
        wake();
    }));
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::sync::mpsc;
    use std::thread;

    use daemon_serve::asks::Domain;
    use daemon_serve::serve;
    use serde_json::Value;

    use super::*;
    use crate::ready::{self, Made};

    fn tides(_: &Realm, rest: &[String]) -> Option<Made> {
        rest.is_empty().then(|| Made {
            rows: vec![json!({"key": ready::key("tides", "high"), "name": "High"})],
            beside: vec![ready::head("tides", &json!({"said": "1 tide"}))],
        })
    }

    fn no_record(_: &Realm, _: &str) -> Option<serde_json::Value> {
        None
    }

    const TIDES: Makers = Makers {
        places: &[("tides", tides)],
        keyed: &[("drawer:tide:", no_record), ("summary:tides", no_record)],
    };

    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    /// A watch beginning on these kinds in these places.
    fn asking(watching: &Watching, kinds: &[&str], places: &[&str], now: Instant) -> Vec<String> {
        let (kinds, places) = (owned(kinds), owned(places));
        let wanted = Wanted {
            kinds: &kinds,
            keys: None,
            places: Some(&places),
            watching: true,
        };
        watching.asked(&wanted, now)
    }

    /// The same watch held.
    fn holding(watching: &Watching, kinds: &[&str], places: &[&str]) {
        let (kinds, places) = (owned(kinds), owned(places));
        watching.begun(&Wanted {
            kinds: &kinds,
            keys: None,
            places: Some(&places),
            watching: true,
        });
    }

    /// What is watched at `now`, daemon-serve holding watches of these
    /// kinds and places and of these keys.
    fn watched(
        watching: &Watching,
        held: &[(&str, &str)],
        keys: &[&str],
        now: Instant,
    ) -> (Vec<String>, Vec<String>) {
        let keys = owned(keys).into_iter().collect();
        let holds = |kind: &str, place: &str| held.contains(&(kind, place));
        let watched = watching.watched_by(holds, &keys, now);
        (
            watched.places.into_iter().collect(),
            watched.keys.into_iter().collect(),
        )
    }

    #[test]
    fn a_place_shows_only_while_a_watch_names_its_rows_or_its_headline() {
        let watching = Watching::of(TIDES);
        let now = Instant::now();
        assert!(!watching.shows(), "nothing is watched yet");
        asking(&watching, &["summary"], &["tides"], now);
        assert!(
            !watching.shows(),
            "a summary is watched while the launcher is shut, so it shows no place"
        );
        asking(&watching, &["head"], &["tides"], now);
        assert!(watching.shows(), "a place's headline does");
        watched(
            &watching,
            &[("summary", "tides")],
            &[],
            now + ARRIVES_WITHIN,
        );
        assert!(
            !watching.shows(),
            "and no longer once its watch has ended and the loop let it go"
        );
    }

    #[test]
    fn a_place_asked_for_is_made_before_its_watch_is_held_and_while_it_is() {
        let watching = Watching::of(TIDES);
        let now = Instant::now();
        let names = asking(&watching, &["row", "head"], &["tides/dory", "agents"], now);
        assert_eq!(
            names,
            ["tides/dory"],
            "only a place these make is asked of the loop, once for its rows and headline"
        );
        assert!(watching.moved(), "and the loop has something to make");
        assert!(!watching.moved(), "which it's told once");
        assert_eq!(
            watched(&watching, &[], &[], now),
            (owned(&["tides/dory"]), vec![]),
            "it's made while arriving, though no watch holds it yet"
        );
        holding(&watching, &["row", "head"], &["tides/dory"]);
        assert_eq!(
            watched(&watching, &[("row", "tides/dory")], &[], now),
            (owned(&["tides/dory"]), vec![]),
            "and while its watch holds it"
        );
        assert_eq!(
            watched(&watching, &[], &[], now),
            (vec![], vec![]),
            "and not once its watch has ended"
        );
        assert_eq!(
            watched(&watching, &[("row", "tides/dory")], &[], now),
            (vec![], vec![]),
            "a place let go is forgotten until a watch names it again"
        );
    }

    /// The loop's part, on a thread of its own: at each wake it serves
    /// what moved and says whether any place is still held.
    fn looping(shared: &Arc<Shared>, watching: &Arc<Watching>) -> mpsc::Receiver<bool> {
        let (wake, woken) = mpsc::channel();
        heard_by(shared, watching, move || {
            let _ = wake.send(());
        });
        let mut places = Places {
            watching: Arc::clone(watching),
            ready: Ready::of(TIDES),
            asks: crate::asks::tests::asks("watching").0,
            typed: Typed::beside(Path::new("")),
            measures: Paced::default(),
        };
        let (holds, held) = mpsc::channel();
        let serving = Arc::clone(shared);
        thread::spawn(move || {
            let inputs = Inputs::default();
            for () in woken {
                places.serve_moved(&serving, &inputs);
                if holds.send(!places.ready.is_empty()).is_err() {
                    return;
                }
            }
        });
        held
    }

    #[test]
    fn a_watch_of_a_place_is_first_answered_with_its_rows_and_its_end_lets_them_go() {
        const DOMAIN: Domain = Domain {
            name: "tides",
            kinds: &["row", "head"],
            sole: &[],
            named_only: &[],
        };
        let folder = std::env::temp_dir().join(format!("agents-watching-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let shared = Shared::new(DOMAIN, Box::new(|_| None));
        let held = looping(&shared, &Arc::new(Watching::of(TIDES)));
        let socket = folder.join("tides.sock");
        let listener = serve::listen(&socket).expect("the daemon's socket");
        serve::accept(Arc::clone(&shared), listener);
        let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
        let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
        let watch = json!({"id": "page", "ask": "watch", "kind": ["row", "head"],
            "place": "tides"});
        writeln!(asking, "{watch}").expect("the watch is asked");
        let mut line = String::new();
        reading.read_line(&mut line).expect("an answer");
        let answer: Value = serde_json::from_str(&line).expect("an answer in JSON");
        let keys: Vec<&str> = answer["records"]
            .as_array()
            .map(|records| {
                records
                    .iter()
                    .filter_map(|one| one["key"].as_str())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(
            keys,
            ["row:tides:high", "head:tides"],
            "the place is made as its watch begins, so its first answer holds it: {line}"
        );
        drop((asking, reading));
        let let_go = std::iter::from_fn(|| held.recv_timeout(Duration::from_secs(10)).ok())
            .any(|holds| !holds);
        assert!(let_go, "the place is let go once its watch ends");
        assert!(
            !shared.watches("row", "tides"),
            "and nothing watches it any more"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn machines_told_while_no_place_is_on_screen_are_made_from_once_and_then_rest() {
        const DOMAIN: Domain = Domain {
            name: "tides",
            kinds: &["row", "head", "summary"],
            sole: &[],
            named_only: &[],
        };
        let shared = Shared::new(DOMAIN, Box::new(|_| None));
        let watching = Arc::new(Watching::of(TIDES));
        let mut places = Places {
            watching: Arc::clone(&watching),
            ready: Ready::of(TIDES),
            asks: crate::asks::tests::asks("watching-rests").0,
            typed: Typed::beside(Path::new("")),
            measures: Paced::default(),
        };
        let mut inputs = Inputs::default();
        let tell = |inputs: &mut Inputs| {
            let told = crate::measured::Told::Machines(json!({"records": []}));
            inputs.measured.hear(told, Instant::now());
        };
        assert!(
            !places.serve_moved(&shared, &inputs),
            "nothing told and nothing watched makes nothing"
        );
        tell(&mut inputs);
        assert!(
            places.serve_moved(&shared, &inputs),
            "the node's first word of its machines is made from at once"
        );
        asking(&watching, &["summary"], &["tides"], Instant::now());
        assert!(
            places.serve_moved(&shared, &inputs),
            "as a watch beginning is"
        );
        tell(&mut inputs);
        assert!(
            !places.serve_moved(&shared, &inputs),
            "a second word a moment on rests while only the summary is watched"
        );
        asking(&watching, &["head"], &["tides"], Instant::now());
        assert!(
            places.serve_moved(&shared, &inputs),
            "a place opening is made"
        );
        tell(&mut inputs);
        assert!(
            places.serve_moved(&shared, &inputs),
            "and each word is made from while a place is on screen"
        );
    }

    #[test]
    fn a_presence_says_when_he_last_wrote_in_its_session() {
        let inputs = crate::realm::tests::holding(&[
            (
                "s-tide01",
                json!({"presence": {"addresses": ["TIDE01"],
                    "spoken_at": "2026-12-14T00:59:00Z"}}),
            ),
            ("s-reef02", json!({"presence": {"addresses": ["REEF02"]}})),
        ]);
        assert_eq!(
            spoken(&inputs),
            [("TIDE01".to_owned(), 1_797_209_940_000)],
            "only of a session whose presence says so"
        );
    }

    #[test]
    fn a_star_and_a_search_asked_on_the_socket_are_answered_from_the_loops_realm() {
        const DOMAIN: Domain = Domain {
            name: "agents",
            kinds: &["row", "head"],
            sole: &[],
            named_only: &[],
        };
        let folder = std::env::temp_dir().join(format!("agents-asked-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let (to, heard) = mpsc::channel();
        let kept = folder.join("reopen.json");
        let (shared, asks) = crate::asks::shared(DOMAIN, Box::new(|_| None), (&kept, None), &to);
        let mut places = follow(&shared, to, asks, &folder.join("steer"));
        let serving = Arc::clone(&shared);
        thread::spawn(move || {
            let inputs = crate::contract::inputs();
            for _ in heard {
                places.serve_moved(&serving, &inputs);
            }
        });
        let socket = folder.join("agents.sock");
        let listener = serve::listen(&socket).expect("the daemon's socket");
        serve::accept(Arc::clone(&shared), listener);
        let mut asking = UnixStream::connect(&socket).expect("the daemon takes a connection");
        let mut reading = BufReader::new(asking.try_clone().expect("the connection read too"));
        let mut asked = |ask: Value| -> Value {
            writeln!(asking, "{ask}").expect("the ask is sent");
            let mut line = String::new();
            reading.read_line(&mut line).expect("an answer");
            serde_json::from_str(&line).expect("an answer in JSON")
        };
        let starred = asked(json!({"id": "star", "ask": "favourite", "address": "REEF02"}));
        assert_eq!(
            starred["favourite"], "REEF02",
            "the star is taken: {starred}"
        );
        let found = asked(json!({"id": "find", "ask": "search", "place": "cells",
            "words": "survey"}));
        assert_eq!(
            found["keys"],
            json!(["row:cells:cell:REEF02"]),
            "the loop answers the search from its realm: {found}"
        );
        assert_eq!(
            found["rows"]["row:cells:cell:REEF02"]["held"]["favourite"], true,
            "and the row it finds says the star just given: {found}"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_watch_that_never_came_to_be_held_stops_counting() {
        let watching = Watching::of(TIDES);
        let now = Instant::now();
        asking(&watching, &["row"], &["tides"], now);
        assert_eq!(
            watched(&watching, &[], &[], now + ARRIVES_WITHIN).0,
            Vec::<String>::new(),
            "a connection that hung up before its watch was held keeps nothing made"
        );
    }

    #[test]
    fn keys_and_a_kind_of_one_record_are_watched_as_keys() {
        let watching = Watching::of(TIDES);
        let now = Instant::now();
        let names = asking(&watching, &["summary", "recent"], &["tides"], now);
        assert_eq!(
            names,
            ["summary:tides"],
            "a kind with one record in a place is made as that key"
        );
        let keys = owned(&["drawer:tide:dory", "drawer:agent:X"]);
        let by_key = Wanted {
            kinds: &[],
            keys: Some(&keys),
            places: None,
            watching: true,
        };
        assert_eq!(
            watching.asked(&by_key, now),
            ["drawer:tide:dory"],
            "a key watched is asked of the loop where these make it"
        );
        watching.begun(&by_key);
        holding(&watching, &["summary", "recent"], &["tides"]);
        assert_eq!(
            watched(
                &watching,
                &[("summary", "tides")],
                &["drawer:tide:dory", "drawer:agent:X"],
                now
            ),
            (vec![], owned(&["drawer:tide:dory", "summary:tides"])),
            "each is made while daemon-serve says it's watched"
        );
        let got = Wanted {
            kinds: &[],
            keys: Some(&keys),
            places: None,
            watching: false,
        };
        assert!(
            watching.asked(&got, now).is_empty(),
            "a get watches nothing, so nothing is made for it"
        );
    }

    #[test]
    fn a_watch_beginning_waits_for_the_loop_to_make_what_it_names() {
        let watching = Arc::new(Watching::of(TIDES));
        let names = asking(&watching, &["row"], &["tides"], Instant::now());
        let began = Instant::now();
        watching.wait(&names, Duration::from_millis(20));
        assert!(
            began.elapsed() >= Duration::from_millis(20),
            "unmade, it waits its whole moment and no longer"
        );
        let loops = Arc::clone(&watching);
        let making = thread::spawn(move || {
            let watched = loops.watched_by(|_, _| false, &BTreeSet::new(), Instant::now());
            loops.made(&watched);
        });
        watching.wait(&names, Duration::from_secs(30));
        making.join().expect("the making ends");
        let began = Instant::now();
        watching.wait(&names, Duration::from_secs(30));
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "once made, a watch of it is answered at once"
        );
    }
}
