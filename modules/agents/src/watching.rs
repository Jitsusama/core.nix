//! Which of the mycelium's places are watched, so each is made when its
//! watch begins and let go when it ends (ready.rs). A page is asked for
//! by watching its place, and daemon-serve can say whether a place is
//! watched only once it's told the place's name, so the names come from
//! the watches as they begin.
//!
//! A watch beginning is heard on its connection's thread before it is
//! answered. What it names is noted as arriving and the daemon's loop
//! is woken, and each place it names is made there and then, on that
//! thread, from the loop's inputs read beside it, so the first answer
//! holds the rows and waits on no turn of the loop's: a turn makes
//! every place watched, and the old rows first where they are owed,
//! where the first answer makes one place (`Beside`). What that thread
//! can't make, a record watched by its key, or anything while the loop
//! weighs what it heard for longer than a watch waits, is left to the
//! loop, and the connection waits a moment for its making. A name
//! arriving is made whether or not a watch holds it yet; it stops
//! arriving once its watch is held, and after a few seconds if the
//! connection hung up before it was.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{
    Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError, RwLock, RwLockReadGuard,
    RwLockWriteGuard, TryLockError, Weak,
};
use std::time::{Duration, Instant};

use daemon_serve::serve::{Shared, Wanted};
use serde_json::json;

use crate::arrangement::Still;
use crate::asks::Asks;
use crate::desk::Desk;
use crate::floor::Floor;
use crate::inputs::Inputs;
use crate::measured::Paced;
use crate::ready::{MAKERS, Makers, Ready, Watched};
use crate::realm::Realm;
use crate::rested::Rested;
use crate::session::Session;
use crate::sources::{Heard, Paths};
use crate::typed::Typed;
use crate::{cells_search, clock, in_view, named, portals};

/// How long a watch beginning waits for what it names to be made,
/// whoever makes it. A place is made in a few milliseconds; past this
/// the watch is answered with what is held and told the rest as it's
/// made.
const WAITS: Duration = Duration::from_millis(250);

/// How long a name stays arriving with no watch holding it, which is
/// only as long as a connection takes to hold the watch it asked for.
const ARRIVES_WITHIN: Duration = Duration::from_secs(5);

/// The kinds a place's rows and headline are served as, which a watch
/// names with the place.
pub(crate) const OF_A_PLACE: [&str; 2] = ["row", "head"];

#[derive(Default)]
struct Held {
    /// Each kind and place a watch named that these makers make, kept
    /// while a watch still holds it.
    named: BTreeSet<(String, String)>,
    /// The places and keys asked for whose watch isn't held yet, each
    /// with when it stops counting and how many watches asked for it,
    /// so one of them being held leaves another's claim standing.
    arriving: BTreeMap<String, (Instant, usize)>,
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
    /// What makes the places a watch beginning names on that watch's
    /// thread, once the loop holds its inputs shared.
    first: OnceLock<First>,
}

/// Makes what it can of the names it is handed, waiting no longer than
/// it is told to read the inputs, and answers the names left unmade.
type First = Box<dyn Fn(&[String], Duration) -> Vec<String> + Send + Sync>;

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
            first: OnceLock::new(),
        }
    }

    /// Makes what can be made of `names` on the thread that asks, in
    /// `waits` at the most, and answers the names left to the loop:
    /// every one, until the loop holds its inputs shared.
    fn first(&self, names: &[String], waits: Duration) -> Vec<String> {
        match self.first.get() {
            Some(first) => first(names, waits),
            None => names.to_vec(),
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
            let claim = held.arriving.entry(name.clone()).or_insert((now, 0));
            *claim = (now + ARRIVES_WITHIN, claim.1 + 1);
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
            let asked = held.arriving.get_mut(&name).map_or(0, |claim| {
                claim.1 = claim.1.saturating_sub(1);
                claim.1
            });
            if asked == 0 {
                held.arriving.remove(&name);
            }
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
            held.arriving.retain(|_, (until, _)| *until > now);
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
    /// Each place as last told, kept by the loop and by the thread of a
    /// watch beginning alike, each telling the watches what it kept
    /// before it lets this go, so neither tells over the other.
    ready: Arc<Mutex<Ready>>,
    asks: Arc<Asks>,
    typed: Typed,
    /// What of the machines' measures the places were last made from.
    measures: Paced,
    /// When what is watched while the launcher is shut was last made.
    rested: Rested,
    /// How many of the node's answers had moved a network (inputs.rs's
    /// `networks_moved`) as the places were last made or left to rest.
    networks: u64,
    /// The watches, for a watch's thread to tell: held weakly, since
    /// they hold what hears a watch begin, which holds this.
    told: Weak<Shared>,
}

/// What a place is made from on the thread of the watch that names it,
/// beside the loop.
struct Beside {
    inputs: Arc<RwLock<Inputs>>,
    ready: Arc<Mutex<Ready>>,
    asks: Arc<Asks>,
    told: Weak<Shared>,
}

/// Each place as last told, held to be kept anew.
fn kept(ready: &Mutex<Ready>) -> MutexGuard<'_, Ready> {
    ready.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads the realm `name` of `inputs` as they stand, at `desk`.
fn in_realm<T>(inputs: &Inputs, desk: &Desk, name: &str, read: impl FnOnce(&Realm) -> T) -> T {
    let now = clock::now_ms();
    let ms = i64::try_from(now).unwrap_or(i64::MAX);
    inputs.knowing(now, |known| {
        read(&Realm::of(inputs, known, ms).at(desk).named(name))
    })
}

impl Beside {
    /// Makes each place of `names` that nothing holds yet and tells the
    /// watches its records, so the watch asking is answered with them:
    /// one realm and the places named, where a turn of the loop's makes
    /// every place watched. Answers the names left to the loop: each
    /// key, every name where the loop held the inputs to be written
    /// through `waits`, and each place not reached before `waits` ran
    /// out.
    fn made(&self, names: &[String], waits: Duration) -> Vec<String> {
        let (keys, places): (Vec<&String>, Vec<&String>) =
            names.iter().partition(|name| name.contains(':'));
        if places.is_empty() {
            return names.to_vec();
        }
        let (Some(inputs), Some(told)) = (read_within(&self.inputs, waits), self.told.upgrade())
        else {
            return names.to_vec();
        };
        let until = Instant::now() + waits;
        let makers = kept(&self.ready).makers();
        let mut left: Vec<String> = keys.into_iter().cloned().collect();
        in_realm(&inputs, &self.asks.desk(), self.asks.realm(), |realm| {
            for name in places {
                // Past its moment the rest is the loop's, so a watch of
                // many places holds the inputs read no longer than a
                // watch waits, and the loop's weighing waits no more.
                if Instant::now() >= until {
                    left.push(name.clone());
                    continue;
                }
                // Claimed either way, so a turn of the loop's that
                // began before this watch doesn't let the place go.
                if kept(&self.ready).claimed(name) {
                    continue;
                }
                let made = makers.made(realm, name);
                // Told before the keeping is let go, so the loop finds
                // the place held only once its watch can read it.
                let mut ready = kept(&self.ready);
                if let Some(moved) = ready.first(name, made) {
                    told.mend(moved.changed, &moved.gone, json!({}));
                }
            }
        });
        left
    }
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

/// What a search or a name asked is answered from `inputs` as they stand,
/// at `desk` in the realm `name`: a realm made for the one ask, on the
/// thread that asked it, a search reading what the searches before it
/// kept of each cell (`readied`).
fn found(
    inputs: &Inputs,
    said: &serde_json::Value,
    (desk, name): (&Desk, &str),
    readied: &Mutex<cells_search::Readied>,
) -> serde_json::Value {
    in_realm(inputs, desk, name, |realm| {
        if said["ask"] == named::ASK {
            named::answer(realm, said)
        } else {
            cells_search::answer_keeping(realm, said, readied)
        }
    })
}

/// Reads `held`, the loop's inputs, as a search does and as the loop
/// does to make: beside each other, and behind the loop only while it
/// weighs what it heard.
pub fn read(held: &RwLock<Inputs>) -> RwLockReadGuard<'_, Inputs> {
    held.read().unwrap_or_else(PoisonError::into_inner)
}

/// How often a search kept from the inputs looks again.
const LOOKS_EVERY: Duration = Duration::from_millis(1);

/// Reads `held` as [`read`] does, waiting `waits` at the most while
/// the loop holds them to be written; none where it still does then.
/// The weighing takes in what was heard, which reads and writes the
/// daemon's own files and may ask git what a switch carried, so nothing
/// bounds it but this.
fn read_within(held: &RwLock<Inputs>, waits: Duration) -> Option<RwLockReadGuard<'_, Inputs>> {
    let until = Instant::now() + waits;
    loop {
        match held.try_read() {
            Ok(inputs) => return Some(inputs),
            Err(TryLockError::Poisoned(left)) => return Some(left.into_inner()),
            Err(TryLockError::WouldBlock) if Instant::now() >= until => return None,
            Err(TryLockError::WouldBlock) => std::thread::sleep(LOOKS_EVERY),
        }
    }
}

/// Holds `held` to be written, as only the loop's weighing does, once
/// each search reading them is answered.
fn written(held: &RwLock<Inputs>) -> RwLockWriteGuard<'_, Inputs> {
    held.write().unwrap_or_else(PoisonError::into_inner)
}

impl Places {
    /// Takes `inputs` to be held as the loop holds them, shared, and has
    /// every search and every name asked of the places answered from
    /// them on the thread that asks: read
    /// beside the loop as it makes, since a search answered by the loop
    /// waited out whatever making it arrived in, 6 to 8 ms of the rows at
    /// home's 161 cells and 465 ms at five thousand, where the search
    /// itself takes 3 and 42 (measured 2026-12-15). It waits only while
    /// the loop weighs what it heard, which makes none of the rows, and
    /// no longer than it is handed (asks.rs's `SEARCH_WAITS`): past
    /// that it finds nothing and says so.
    pub fn holding(&self, inputs: Inputs) -> Arc<RwLock<Inputs>> {
        let held = Arc::new(RwLock::new(inputs));
        let read_by = Arc::clone(&held);
        let readied = Mutex::new(cells_search::Readied::default());
        self.asks.finds_by(move |said, desk, name, waits| {
            let inputs = read_within(&read_by, waits)?;
            Some(found(&inputs, said, (desk, name), &readied))
        });
        let beside = Beside {
            inputs: Arc::clone(&held),
            ready: Arc::clone(&self.ready),
            asks: Arc::clone(&self.asks),
            told: Weak::clone(&self.told),
        };
        let first: First = Box::new(move |names, waits| beside.made(names, waits));
        let _ = self.watching.first.set(first);
        self.asks.in_view().reads(in_view::Reads {
            inputs: Arc::clone(&held),
            ready: Arc::clone(&self.ready),
            told: Weak::clone(&self.told),
        });
        held
    }

    /// Weighs what was `said` (`weighed`) with `held` taken to be
    /// written, the one time the loop does, and hands them back read
    /// for the rest of its turn beside whether the rows are made now.
    pub fn weighed_in<'a>(
        &self,
        held: &'a RwLock<Inputs>,
        said: Vec<Heard>,
        heard: (&mut Still, &mut Floor),
        paths: &Paths,
        at: (Instant, i64),
    ) -> (Option<bool>, RwLockReadGuard<'a, Inputs>) {
        let made = self.weighed(&mut written(held), said, heard, paths, at);
        (made, read(held))
    }

    /// Takes what was `said` in to `inputs` as the loop weighs it
    /// (sources.rs's `weighed`), saying whether the rows are made now.
    /// The loop's one weighing, and the one time it writes the inputs.
    fn weighed(
        &self,
        inputs: &mut Inputs,
        said: Vec<Heard>,
        heard: (&mut Still, &mut Floor),
        paths: &Paths,
        at: (Instant, i64),
    ) -> Option<bool> {
        let made = inputs.weighed(said, heard, paths, at);
        // A star is kept on the desk, so nothing heard says that the
        // row of the cell it was given to reads otherwise now.
        if self.asks.starred() {
            inputs.stamp(at.1);
        }
        made
    }

    /// Makes what is watched of the places from `inputs` and tells
    /// `shared`'s watches what moved, letting go what nothing watches
    /// now. The loop's, at each making of the rows. A portal
    /// turned to a cell is kept as his being with it, as is each cell
    /// he wrote in: by the harness's record of his lines here, and by
    /// what a presence says of when he last spoke. Answers whether it
    /// told a watch anything, which the minute's line counts (turns.rs).
    ///
    /// Where all that is watched is watched at a pace, as Home's row is
    /// while the launcher is shut, the making rests that pace apart
    /// (rested.rs), unless something only the places read has moved.
    pub fn serve(&mut self, shared: &Shared, inputs: &Inputs) -> bool {
        self.serve_at(shared, inputs, Instant::now())
    }

    /// The same at `at`, the loop's moment.
    fn serve_at(&mut self, shared: &Shared, inputs: &Inputs, at: Instant) -> bool {
        // Whatever moved is made here, a cell's turns as the spend
        // watch answered them among it (`cell_turns.rs`).
        let moved = self.watching.moved() | self.asks.moved() | inputs.turns.moved();
        self.made_at(shared, inputs, moved, at)
    }

    /// Makes what is watched at `at` and tells the watches, resting
    /// only where nothing is `owed` a making now. Answers whether it
    /// told a watch anything, which a making that rests never does.
    fn made_at(&mut self, shared: &Shared, inputs: &Inputs, owed: bool, at: Instant) -> bool {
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
        let holds = |kind: &str, place: &str| shared.watches(kind, place);
        let keys = shared.keys_watched();
        let watched = self.watching.watched_by(holds, &keys, at);
        // A record a watch names by its key is told at once, whatever
        // pace a watch of its kind says.
        let pace = |key: &str| {
            let (kind, place) = key.split_once(':')?;
            let paced = shared.told_every(kind, place);
            paced.filter(|_| !keys.contains(key))
        };
        // Made here or owed at the rest's end, each network that moved
        // by now is answered.
        self.networks = inputs.networks_moved;
        if !owed && self.rested.rests(&watched, pace, at) {
            return false;
        }
        self.measures.made(inputs.measured.tellings(), at);
        self.rested.made(at);
        let makers = kept(&self.ready).makers();
        let mut told = false;
        if !(watched.is_empty() && kept(&self.ready).is_empty()) {
            let desk = self.asks.desk();
            // Made with nothing kept held, so a watch beginning keeps
            // what its own thread made without waiting this out.
            let (places, keyed) = inputs.knowing(now, |known| {
                let realm = Realm::of(inputs, known, ms)
                    .at(&desk)
                    .named(self.asks.realm());
                let places = watched.places.iter();
                let places = places.map(|name| (name.clone(), makers.made(&realm, name)));
                let places: Vec<_> = places.collect();
                (places, makers.records(&realm, &watched.keys))
            });
            // Told before the keeping is let go, as a watch's thread
            // tells, so what is told last is what was kept last.
            let mut ready = kept(&self.ready);
            let moved = ready.taken(&watched, places, keyed);
            told = !moved.is_empty();
            if told {
                shared.mend(moved.changed, &moved.gone, json!({}));
                self.asks.in_view().moved();
            }
        }
        // Said once the watches are told, so one waiting is answered
        // with the rows.
        self.watching.made(&watched);
        told
    }

    /// The same, only where a watch began or ended, a place's own
    /// keeping moved, or the machines' measures owe a making
    /// (measured.rs), or a making that rested is due (rested.rs): the
    /// loop's where nothing the rows read did, since a place's rows are
    /// owed, or let go, all the same. A network that moved is made for
    /// here too, since no row reads one (sources.rs), and rests as a
    /// making after the rows does. Answers whether it served.
    pub fn serve_moved(&mut self, shared: &Shared, inputs: &Inputs) -> bool {
        self.serve_moved_at(shared, inputs, Instant::now())
    }

    /// The same at `at`, the loop's moment.
    fn serve_moved_at(&mut self, shared: &Shared, inputs: &Inputs, at: Instant) -> bool {
        let heard = inputs.measured.tellings();
        let measured = self.measures.owes(heard, self.watching.shows(), at);
        let rested = self.rested.due(at) == Some(Duration::ZERO);
        // Each asked, so none is left saying it moved.
        let turns = inputs.turns.moved();
        let moved = self.watching.moved() | self.asks.moved() | measured | rested | turns;
        let networks = inputs.networks_moved != self.networks;
        if moved || networks {
            self.made_at(shared, inputs, moved, at);
        }
        // A making that rested is owed, and has served nothing yet.
        moved || (networks && self.rested.due(at).is_none())
    }

    /// How long from `now` until machines' measures the places were
    /// held back from owe them a making, or a making that rested is
    /// due, and none where neither is: the loop waits no longer, since
    /// nothing more may be heard by then.
    #[must_use]
    pub fn due(&self, inputs: &Inputs, now: Instant) -> Option<Duration> {
        let heard = inputs.measured.tellings();
        let measures = self.measures.due(heard, self.watching.shows(), now);
        let both = [measures, self.rested.due(now)];
        both.into_iter().flatten().min()
    }
}

/// Has `shared` say each watch of the mycelium's places as it begins or
/// ends, and wakes the loop that hears `to` to make or let go what it
/// names. A watch that begins on one of these places wakes it as an ask
/// of Joel's own does: stepping in to a place is his doing, so what's
/// heard just after is made at once too (floor.rs). Any other watch
/// beginning, and every one ending, is a drawer coming ahead, a list
/// scrolling or another daemon hanging up, so the loop is only woken,
/// by word that no file landed, which is nobody's doing and lifts
/// nothing. `asks` is what the places' own asks keep (asks.rs), and the
/// record of the lines he typed is read from beside `steer` (typed.rs).
pub fn follow(shared: &Arc<Shared>, to: Sender<Heard>, asks: Arc<Asks>, steer: &Path) -> Places {
    let watching = Arc::new(Watching::default());
    let stirred = to.clone();
    let his = move |names: &[String]| {
        let _ = to.send(Heard::Stepped(names.to_vec()));
    };
    let view = Arc::clone(&asks);
    let stir = move || {
        let _ = stirred.send(Heard::Files(Vec::new()));
        // What the shell says the launcher shows is believed while a
        // watch holds it, so a watch held or ended may move it.
        view.in_view().moved();
    };
    heard_by(shared, &watching, WAITS, his, stir);
    Places {
        watching,
        ready: Arc::default(),
        asks,
        typed: Typed::beside(steer),
        measures: Paced::default(),
        rested: Rested::default(),
        networks: 0,
        told: Arc::downgrade(shared),
    }
}

/// Has `shared` say each watch beginning or ending to `watching`: one
/// beginning on what these make wakes the loop by `his`, makes what it
/// can on its own thread and waits for the rest to be made, `waits` at
/// the most in all, and any beginning or ending wakes the loop by
/// `stir`.
fn heard_by(
    shared: &Shared,
    watching: &Arc<Watching>,
    waits: Duration,
    his: impl Fn(&[String]) + Send + Sync + 'static,
    stir: impl Fn() + Send + Sync + 'static,
) {
    let this = Arc::clone(watching);
    shared.fresh(Box::new(move |wanted| {
        let names = this.asked(wanted, Instant::now());
        if !names.is_empty() {
            let until = Instant::now() + waits;
            his(&names);
            let left = this.first(&names, waits);
            if !left.is_empty() {
                this.wait(&left, until.saturating_duration_since(Instant::now()));
            }
        }
    }));
    let this = Arc::clone(watching);
    shared.begun(Box::new(move |wanted| this.begun(wanted)));
    let this = Arc::clone(watching);
    // Told under the lock that holds the watches, so it only wakes.
    shared.on_watches(Box::new(move || {
        this.moves();
        stir();
    }));
}

#[cfg(test)]
#[path = "watching_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "watching_first_tests.rs"]
mod first_tests;

#[cfg(test)]
#[path = "watching_rest_tests.rs"]
mod rest_tests;

#[cfg(test)]
#[path = "watching_view_tests.rs"]
mod view_tests;

#[cfg(test)]
#[path = "watching_turns_tests.rs"]
mod turns_tests;
