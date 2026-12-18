//! What a node itself takes of its machine, counted by the node: the
//! processor time it has taken, what it has read and written, the
//! memory it holds, what its links have sent and received and the
//! disk its state takes. On 16 December 2026 a node at rest took a
//! fifth of a core and wrote 15 MB a minute, and only a count made by
//! hand said so.
//!
//! Once a minute the node reads what its kernel counts of its one
//! process, its threads with it: its clock of processor time, and two
//! small files of the kernel's folder, `self/io` and `self/status`,
//! where there is one. It sums what each link's tally in its store
//! says the link has sent and received, which the links keep there
//! each minute already, and counts the sessions on its machine whose
//! presence says busy, from the reading of presences the store
//! shares. As it
//! starts and once an hour it sizes its state folder, one look at
//! each entry, after that minute's count is kept. It keeps the last
//! hour's counts whole beside its socket, where each measure of the
//! machine reads them and says what they come to
//! ([`crate::facts::OwnNode`]).
//!
//! What it counts is what the kernel counts, so a figure made by hand
//! from the same files agrees with it. The kernel's clock of
//! processor time is of the node's process alone; its count of what
//! was read and written takes in each process the node started, from
//! when that one ended and the node took its ending. What a link
//! another machine dialled takes is that link's own process's, and is
//! not counted here but for the bytes it sent and received, which its
//! tally says. The bytes sent and received are each a least: a tally
//! is read once a minute, so what a link took in its last minute is
//! lost where another with the same machine began inside that minute,
//! and a link dialled by a machine the store keeps no record of is
//! not read. Two links with one machine write the one tally in turn,
//! as one that stands and one that began beside it and failed do, so
//! each is held by when it began and counted by what it rose.
//!
//! A link whose end was built before it counted what it received
//! says none of that, and while one such link is up what the node's
//! links received is left unsaid, never said short. Such a link is
//! taken as up where it began or sent anything since it was last
//! read, and where the store's mark of it says it stood within
//! [`STOOD_WITHIN`]: a tally left by a link long down holds nothing
//! out. The log says once which link holds it out.
//!
//! Each minute it reads, too, what building each kind's records for
//! its watches has taken ([`crate::daemon::building`]): what each
//! rose by since its last count is kept with the counts, the last
//! minute's alone, and said to the log in one line where any was
//! built. The builds made for one watch alone are kept and said
//! apart, under `builds_unshared` and in a line of their own: they
//! are the worker's socket's, where every ask is a build. Its first
//! count, made as it starts, spans no minute and only reads where
//! the figures stand; a count that ran late spans more than its
//! minute, and what it keeps and says is what rose since the one
//! before it. That is the node's own to read, for whoever cuts what
//! its watches cost: no measure says it and none of it is on the
//! wire.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::daemon::building::{self, Building};
use crate::facts::{Builds, Count, Counted};
use crate::link::tally::Tally;
use crate::record::State;
use crate::store::Store;

/// How often a node counts itself: the rates are of ten minutes, and
/// a minute is the least that says one.
pub const COUNT_EVERY: Duration = Duration::from_secs(60);

/// How many counts a node keeps: an hour of them and the one the hour
/// is counted from.
const COUNTS_KEPT: usize = 61;

/// How many counts lie between two sizings of its state: an hour,
/// since a folder's size moves slowly and sizing looks at each entry.
const SIZED_EVERY: u32 = 60;

/// How lately a link that counts none of what it receives must have
/// stood to be taken as up, in milliseconds: its mark moves each
/// minute it hears its far end, and stays behind through a link's
/// first minutes and while an act of a share holds its keep, so this
/// is long beside a minute.
const STOOD_WITHIN: i64 = 10 * 60 * 1000;

/// How many links with one machine are held as read: the one that
/// stands and one that began beside it, which write one tally in turn.
const LINKS_HELD: usize = 2;

/// The most entries a sizing looks at; a state folder that holds more
/// has no size said, and is sized no more while the node runs.
const MOST_SIZED: u64 = 2_000_000;

/// What a node counts itself by.
#[derive(Debug, Clone)]
pub struct Given<S> {
    /// Its store, whose links' tallies and presences it reads.
    pub store: S,
    /// Its machine's name.
    pub machine: String,
    /// Where it keeps its counts ([`Counted::beside`]).
    pub record: PathBuf,
    /// Its state folder, which it sizes.
    pub state: PathBuf,
    /// Its kernel's folder of what it says, `/proc` or a stand-in.
    pub procs: PathBuf,
    /// What building each kind's records for its watches has taken,
    /// as its process counts it.
    pub building: Arc<Building>,
    /// What the builds made for one watch alone have taken, which
    /// its process counts apart.
    pub unshared: Arc<Building>,
}

/// Counts what the node this runs in takes, now and each
/// [`COUNT_EVERY`] from now, a count that ran late moving those after
/// it and never bunching them, keeping the counts where `given` says,
/// for as long as it is left to run. A count that can't be kept is
/// told to the log once, and again once one has been kept since.
pub async fn keep<S: Store + Send + 'static>(given: Given<S>) {
    let began = jiff::Timestamp::now();
    let mut keeper = Keeper {
        given,
        counted: Counted {
            since: began.as_second(),
            ..Counted::default()
        },
        links: Links::since(began.as_millisecond()),
        built: BTreeMap::new(),
        built_unshared: BTreeMap::new(),
        round: 0,
        unkept: false,
        past_sizing: false,
    };
    let mut every = tokio::time::interval(COUNT_EVERY);
    every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        every.tick().await;
        // What its watches held back since its last count, taken as
        // its first begins and said from then, the minute's own.
        if let Some(line) = crate::daemon::held_back_said().filter(|_| keeper.round > 0) {
            said!("{line}");
        }
        // Away from the node's own threads: a reading of presences
        // another is making is waited on, and a sizing looks at
        // every entry of a folder.
        let Ok(kept) = tokio::task::spawn_blocking(move || keeper.counted()).await else {
            said!("what this node takes of its machine is counted no more: its count broke");
            return;
        };
        keeper = kept;
    }
}

/// A node's counting of itself, from one round to the next.
struct Keeper<S> {
    given: Given<S>,
    counted: Counted,
    links: Links,
    /// What building each kind's records had taken at its last count.
    built: BTreeMap<String, building::Taken>,
    /// What its unshared builds had taken at its last count.
    built_unshared: BTreeMap<String, building::Taken>,
    round: u32,
    /// Whether its last count couldn't be kept, and was said so.
    unkept: bool,
    /// Whether its state folder held more than a sizing looks at.
    past_sizing: bool,
}

impl<S: Store> Keeper<S> {
    /// This with one more count made and kept, and its state folder
    /// sized where its hour has come.
    fn counted(mut self) -> Self {
        let count = self.count();
        self.counted.counts.push(count);
        let spare = self.counted.counts.len().saturating_sub(COUNTS_KEPT);
        self.counted.counts.drain(..spare);
        self.builds();
        self.keep();
        // Sized once the count is kept, so a slow look at a large
        // folder holds no count back: as it starts, and each hour.
        if self.round.is_multiple_of(SIZED_EVERY) && !self.past_sizing {
            self.counted.disk = match sized(&self.given.state) {
                Ok(bytes) => Some(bytes),
                Err(Unsized::Unread) => None,
                Err(Unsized::Past) => {
                    said!(
                        "what this node's state takes on disk is sized no more: it holds more \
                         than {MOST_SIZED} entries"
                    );
                    self.past_sizing = true;
                    None
                }
            };
            self.keep();
        }
        self.round = self.round.wrapping_add(1);
        self
    }

    /// Reads what building each kind's records has taken, the builds
    /// shared and those made for one watch alone, keeps what each
    /// rose by since its last count and says it where any was built.
    /// Its first count spans no minute, and only reads.
    fn builds(&mut self) {
        let shared = rose_since(&mut self.built, &self.given.building);
        let unshared = rose_since(&mut self.built_unshared, &self.given.unshared);
        if self.round == 0 {
            return;
        }
        let lines = [building::said(&shared), building::said_unshared(&unshared)];
        for line in lines.into_iter().flatten() {
            said!("{line}");
        }
        self.counted.builds = kept(shared);
        self.counted.builds_unshared = kept(unshared);
    }

    /// What this node has taken in all, as of now.
    fn count(&mut self) -> Count {
        let given = &self.given;
        let io = io(&given.procs);
        self.counted.memory = memory(&given.procs);
        let store = &given.store;
        // Each machine it links with itself, and each it keeps a
        // record of, whose link's far end may have dialled.
        let linked = (store.claimed_here().into_iter())
            .chain(store.machines().into_iter().map(|one| one.name))
            .filter(|name| *name != given.machine);
        let links = self.links.taken(
            jiff::Timestamp::now().as_millisecond(),
            linked,
            |machine| store.tally(machine),
            |machine| store.linked_until(machine),
        );
        // A reading short of a presence says nothing of how many are
        // busy; of one that is whole, only this machine's own are read
        // for what they say.
        let reading = store.reading_away();
        let busy = reading.whole.then(|| {
            (reading.presences.iter())
                .filter(|presence| presence.elsewhere.is_none())
                .filter_map(|presence| crate::mesh::session(presence, &given.machine))
                .filter(|session| session.state == State::Busy)
                .count()
        });
        Count {
            at: jiff::Timestamp::now().as_second(),
            processor: processor(),
            read: io.read,
            written: io.written,
            read_calls: io.read_calls,
            read_calls_bytes: io.read_calls_bytes,
            sent: Some(links.sent),
            received: links.received,
            busy_sessions: busy.and_then(|busy| u32::try_from(busy).ok()),
        }
    }

    /// Keeps its counts where it was given to, saying once where it
    /// can't, and again only once it could since.
    fn keep(&mut self) {
        match self.counted.keep(&self.given.record) {
            Ok(()) => self.unkept = false,
            Err(error) if !self.unkept => {
                said!("what this node takes of its machine can't be kept: {error}");
                self.unkept = true;
            }
            Err(_) => {}
        }
    }
}

/// What each kind rose by in `building` since `last`, the reading
/// before this one, which this one takes the place of.
fn rose_since(
    last: &mut BTreeMap<String, building::Taken>,
    building: &Building,
) -> BTreeMap<String, building::Taken> {
    let now = building.taken();
    let rose = building::rose(last, &now);
    *last = now;
    rose
}

/// What each kind `rose` by, as the node's file keeps it: its time in
/// whole milliseconds, the rest of one dropped.
fn kept(rose: BTreeMap<String, building::Taken>) -> BTreeMap<String, Builds> {
    let kept = rose.into_iter().map(|(kind, taken)| {
        let builds = Builds {
            asks: taken.asks,
            made: taken.made,
            milliseconds: taken.nanoseconds / 1_000_000,
            rests_ms: taken.rests_ms(),
        };
        (kind, builds)
    });
    kept.collect()
}

/// The processor time this process has taken, its threads' with it,
/// in nanoseconds, as its kernel's clock of it says.
fn processor() -> Option<u64> {
    let taken = rustix::time::clock_gettime(rustix::time::ClockId::ProcessCPUTime);
    let seconds = u64::try_from(taken.tv_sec).ok()?;
    let nanoseconds = u64::try_from(taken.tv_nsec).ok()?;
    seconds.checked_mul(1_000_000_000)?.checked_add(nanoseconds)
}

/// What a kernel counts of what a process read and wrote.
#[derive(Debug, Default, PartialEq, Eq)]
struct Io {
    /// The bytes it read that reached storage.
    read: Option<u64>,
    /// The bytes it wrote that reached storage.
    written: Option<u64>,
    /// The read calls it made.
    read_calls: Option<u64>,
    /// The bytes those calls gave back.
    read_calls_bytes: Option<u64>,
}

/// What the kernel whose folder is `procs` counts of what this process
/// read and wrote, in its `self/io`, each process it started and has
/// taken the ending of with it: each count none where the file or its
/// line isn't read, as on a Mac, which has no such folder.
fn io(procs: &Path) -> Io {
    // A file not read holds no line, so each count is none and is
    // left out of what the machine says, never said as nought.
    let said = std::fs::read_to_string(procs.join("self").join("io")).unwrap_or_default();
    let count = |name: &str| {
        let line = said.lines().find_map(|line| line.strip_prefix(name))?;
        line.strip_prefix(':')?.trim().parse::<u64>().ok()
    };
    Io {
        read: count("read_bytes"),
        written: count("write_bytes"),
        read_calls: count("syscr"),
        read_calls_bytes: count("rchar"),
    }
}

/// The bytes of memory resident for this process, as the kernel whose
/// folder is `procs` says in its `self/status`, in kibibytes; none
/// where it isn't read.
fn memory(procs: &Path) -> Option<u64> {
    // A file not read is memory not read: none, and left out of what
    // the machine says, never said as nought.
    let said = std::fs::read_to_string(procs.join("self").join("status")).ok()?;
    let resident = said.lines().find_map(|line| line.strip_prefix("VmRSS:"))?;
    let kibibytes = resident
        .trim()
        .strip_suffix("kB")?
        .trim()
        .parse::<u64>()
        .ok()?;
    kibibytes.checked_mul(1024)
}

/// What a node's links have sent and received since it started,
/// summed from the tally each keeps of itself: a tally counts from
/// its link's beginning, so each is held against what it said a round
/// before.
#[derive(Debug)]
struct Links {
    /// When the node started, in milliseconds since the epoch.
    began: i64,
    /// Each link's tally as last read, by the machine at its other
    /// end: the [`LINKS_HELD`] with it that began last.
    read: BTreeMap<String, Vec<Read>>,
    /// The bytes sent in all.
    sent: u64,
    /// The bytes received in all, by the links that count them.
    received: u64,
}

/// One link's tally as last read.
#[derive(Debug, Clone, Copy)]
struct Read {
    /// When that link began, as its tally says.
    since: i64,
    /// The bytes it had sent.
    sent: u64,
    /// The bytes it had received, where it counts them.
    received: Option<u64>,
    /// Whether the log was told it holds out what all received.
    told: bool,
}

/// What a node's links have taken in all, as of one reading of their
/// tallies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Taken {
    /// The bytes they sent.
    sent: u64,
    /// The bytes they received; none while a link that is up counts
    /// none of what it receives, since the sum would say too little.
    received: Option<u64>,
}

impl Links {
    /// None read yet, by a node that started at `began`.
    const fn since(began: i64) -> Self {
        Self {
            began,
            read: BTreeMap::new(),
            sent: 0,
            received: 0,
        }
    }

    /// The bytes sent and received in all as of `now`, once the tally
    /// of each of `machines` is read, each once. A link first read
    /// that began since the node started took all its tally says; one
    /// from before the node started is counted from where it is first
    /// read; one read before, by what it rose. Where a link that is
    /// up counts nothing received, what all received is unsaid at
    /// this reading: one that began or sent anything since it was
    /// last read, or that `stood`, its store's mark of it, says stood
    /// within [`STOOD_WITHIN`], which is asked of such a link alone.
    fn taken(
        &mut self,
        now: i64,
        machines: impl Iterator<Item = String>,
        tally: impl Fn(&str) -> Option<Tally>,
        stood: impl Fn(&str) -> Option<i64>,
    ) -> Taken {
        let mut uncounted = false;
        for machine in machines.collect::<BTreeSet<_>>() {
            let Some(tally) = tally(&machine) else {
                continue;
            };
            let (since, sent, received) = (tally.since, tally.whole().bytes, tally.received);
            let held = self.read.entry(machine.clone()).or_default();
            let before = held.iter().position(|read| read.since == since);
            let began_since = before.is_none() && since >= self.began;
            let from = match before {
                Some(before) => held.remove(before),
                // From nought for a link begun since the node started,
                // and from where it is first read for one older.
                None => Read {
                    since,
                    sent: if began_since { 0 } else { sent },
                    received: if began_since { Some(0) } else { received },
                    told: false,
                },
            };
            let rose = sent.saturating_sub(from.sent);
            self.sent = self.sent.saturating_add(rose);
            let mut told = from.told;
            match (received, from.received) {
                (Some(received), Some(from)) => {
                    self.received = self.received.saturating_add(received.saturating_sub(from));
                }
                (None, _) => {
                    let stands = || {
                        let stood = stood(&machine);
                        stood.is_some_and(|stood| now.saturating_sub(stood) <= STOOD_WITHIN)
                    };
                    if began_since || rose > 0 || stands() {
                        uncounted = true;
                        if !told {
                            said!(
                                "what this node's links received is left unsaid while its link \
                                 with {machine} is up: that link's end was built before a link \
                                 counted it, and counts it once the link is made again"
                            );
                        }
                        told = true;
                    }
                }
                (Some(_), None) => {}
            }
            held.push(Read {
                since,
                sent,
                received,
                told,
            });
            // The links that began last, kept in the order they began.
            held.sort_by_key(|read| read.since);
            let spare = held.len().saturating_sub(LINKS_HELD);
            held.drain(..spare);
        }
        Taken {
            sent: self.sent,
            received: (!uncounted).then_some(self.received),
        }
    }
}

/// Why a folder has no size.
#[derive(Debug, PartialEq, Eq)]
enum Unsized {
    /// It couldn't be read.
    Unread,
    /// It holds more than [`MOST_SIZED`] entries.
    Past,
}

/// The bytes the folder `state` takes on its disk: each entry under it
/// once, by the blocks it holds, no link followed and nothing on
/// another disk counted. A folder under it that can't be read is
/// counted as empty.
fn sized(state: &Path) -> Result<u64, Unsized> {
    use std::os::unix::fs::MetadataExt as _;
    let top = std::fs::symlink_metadata(state).map_err(|_| Unsized::Unread)?;
    let (disk, mut bytes, mut seen) = (top.dev(), top.blocks().saturating_mul(512), 1_u64);
    let mut folders = vec![state.to_owned()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(entry_is) = entry.metadata() else {
                continue;
            };
            seen += 1;
            if seen > MOST_SIZED {
                return Err(Unsized::Past);
            }
            if entry_is.dev() != disk {
                continue;
            }
            bytes = bytes.saturating_add(entry_is.blocks().saturating_mul(512));
            if entry_is.is_dir() {
                folders.push(entry.path());
            }
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::store::Claim;
    use crate::store::memory::Memory;

    /// Now, in milliseconds since the epoch, less `ago` seconds.
    fn ago(ago: i64) -> i64 {
        jiff::Timestamp::now().as_millisecond() - ago * 1000
    }

    /// Skiff's node as it counts itself over `store`, started `began`
    /// seconds ago and linked with kestrel for as long as the claim
    /// given with it is held. Nothing of a kernel or a folder is there
    /// for it to read, so it counts its links alone.
    fn skiff(store: &Memory, began: i64) -> (Keeper<Memory>, Claim) {
        let nowhere = PathBuf::from("/nowhere/a-node-counts-its-links");
        let given = Given {
            store: store.clone(),
            machine: "skiff".to_owned(),
            record: nowhere.join("work.node.json"),
            state: nowhere.join("state"),
            procs: nowhere,
            building: Arc::default(),
            unshared: Arc::default(),
        };
        let keeper = Keeper {
            given,
            counted: Counted::default(),
            links: Links::since(ago(began)),
            built: BTreeMap::new(),
            built_unshared: BTreeMap::new(),
            round: 0,
            unkept: false,
            past_sizing: false,
        };
        let claim = store.claim("kestrel").expect("a memory store claims");
        (keeper, claim.expect("none holds kestrel's claim"))
    }

    /// What `keeper` counts its links to have sent and received in
    /// all, once the link with kestrel has kept `tally`.
    fn counts(keeper: &mut Keeper<Memory>, tally: Value) -> (Option<u64>, Option<u64>) {
        let tally = serde_json::from_value::<Tally>(tally).expect("a tally reads");
        let store = &keeper.given.store;
        store.put_tally("kestrel", &tally).expect("a tally is kept");
        let count = keeper.count();
        (count.sent, count.received)
    }

    /// A tally of a link begun `since` that has sent `sent` bytes
    /// and, where its end counts them, received `received`.
    fn tally(since: i64, sent: u64, received: Option<u64>) -> Value {
        let mut tally = json!({"since": since, "kinds": {"Have": {"frames": 1, "bytes": sent}}});
        if let Some(received) = received {
            tally["received"] = json!(received);
        }
        tally
    }

    // A tally counts from its link's beginning, and the node reads it
    // each minute: a link begun since the node started took all its
    // tally says, and from then on what it rose by, nothing twice.
    #[test]
    fn a_link_begun_since_the_node_started_is_counted_whole_and_then_by_its_rise() {
        let store = Memory::default();
        let (mut keeper, _linked) = skiff(&store, 600);
        let began = ago(300);
        assert_eq!(
            counts(&mut keeper, tally(began, 100, Some(40))),
            (Some(100), Some(40)),
            "all it took since it began"
        );
        assert_eq!(
            counts(&mut keeper, tally(began, 150, Some(90))),
            (Some(150), Some(90)),
            "and what it rose by"
        );
        assert_eq!(
            counts(&mut keeper, tally(began, 150, Some(90))),
            (Some(150), Some(90)),
            "nothing for a minute it took nothing in"
        );
    }

    // What a link took before the node started is not the node's of
    // this run: such a link is counted from where it is first read.
    #[test]
    fn a_link_older_than_the_node_is_counted_from_where_it_is_first_read() {
        let store = Memory::default();
        let (mut keeper, _linked) = skiff(&store, 60);
        let began = ago(3600);
        assert_eq!(
            counts(&mut keeper, tally(began, 1000, Some(2000))),
            (Some(0), Some(0)),
            "nothing of what it took before the node started"
        );
        assert_eq!(
            counts(&mut keeper, tally(began, 1100, Some(2300))),
            (Some(100), Some(300)),
            "what it rose by since"
        );
    }

    // Two links with one machine write the one tally in turn: a link
    // made again is counted whole beside the one before it, and the
    // one before it, saying its last after, adds only what it rose by,
    // never its whole a second time.
    #[test]
    fn a_link_made_again_is_counted_whole_and_the_one_before_it_only_by_its_rise() {
        let store = Memory::default();
        let (mut keeper, _linked) = skiff(&store, 600);
        let (first, again) = (ago(300), ago(100));
        assert_eq!(
            counts(&mut keeper, tally(first, 100, Some(40))),
            (Some(100), Some(40)),
            "the first link"
        );
        assert_eq!(
            counts(&mut keeper, tally(again, 30, Some(20))),
            (Some(130), Some(60)),
            "the link made again, whole, beside it"
        );
        assert_eq!(
            counts(&mut keeper, tally(first, 110, Some(45))),
            (Some(140), Some(65)),
            "the first's last word adds what it rose by alone"
        );
        assert_eq!(
            counts(&mut keeper, tally(again, 50, Some(25))),
            (Some(160), Some(70)),
            "and the one made again goes on from where it was read"
        );
    }

    // A link whose end was built before a link counted what it
    // receives keeps a tally that says none. While it is up the sum
    // would say too little, so the node says none received: as it
    // begins, and while its mark says it stands though its tally
    // doesn't move. Once that link is made again by an end that
    // counts, what the node's links received is said again.
    #[test]
    fn a_link_that_counts_none_received_holds_it_out_until_it_is_made_again() {
        let store = Memory::default();
        let (mut keeper, _linked) = skiff(&store, 600);
        let began = ago(300);
        assert_eq!(
            counts(&mut keeper, tally(began, 100, None)),
            (Some(100), None),
            "a link just begun that counts none"
        );
        store.mark_linked("kestrel", ago(60)).expect("marked");
        assert_eq!(
            counts(&mut keeper, tally(began, 100, None)),
            (Some(100), None),
            "one that stands, though it sent nothing this minute"
        );
        assert_eq!(
            counts(&mut keeper, tally(ago(50), 10, Some(7))),
            (Some(110), Some(7)),
            "made again by an end that counts"
        );
    }

    // A tally a link left behind says nothing of a link that is up: one
    // that counts none received, older than the node and last marked
    // as standing an hour ago, holds nothing out. The same tally with
    // a mark of a minute ago is a link that stands, and does.
    #[test]
    fn a_tally_left_by_a_link_long_down_holds_nothing_out() {
        let store = Memory::default();
        let (mut keeper, _linked) = skiff(&store, 60);
        let began = ago(7200);
        store.mark_linked("kestrel", ago(3600)).expect("marked");
        for reading in ["first", "second"] {
            assert_eq!(
                counts(&mut keeper, tally(began, 1000, None)),
                (Some(0), Some(0)),
                "the {reading} reading of a tally whose link is long down"
            );
        }
        store.mark_linked("kestrel", ago(60)).expect("marked");
        assert_eq!(
            counts(&mut keeper, tally(began, 1000, None)),
            (Some(0), None),
            "the same tally, of a link marked as standing a minute ago"
        );
    }

    /// What `keeper` keeps of what building took in its last minute,
    /// shared and unshared, as its file beside the socket says each,
    /// which reads back as the counts it was written from.
    fn builds_kept(keeper: &Keeper<Memory>) -> (Value, Value) {
        let mut kept = serde_json::to_value(&keeper.counted).expect("its counts write");
        let read = serde_json::from_value::<Counted>(kept.clone()).expect("and read back");
        assert_eq!(read, keeper.counted, "what it keeps reads back whole");
        (kept["builds"].take(), kept["builds_unshared"].take())
    }

    /// The lines `keeper`'s counts have said of its watches' builds.
    fn builds_said() -> Vec<String> {
        crate::lines::said_holding("watches' records built")
    }

    // What a node's watches cost it is read where the node counts
    // itself: each minute's count keeps what building each kind's
    // records rose by in that minute and says it in a line, the
    // builds made for one watch alone apart from those shared, and
    // the first, made as the node starts, only reads where the
    // figures stand. A kind's time is summed before it is said in
    // milliseconds, so two builds of 0.6 ms are 1 ms and not none.
    #[test]
    fn what_building_each_kind_s_records_took_in_a_minute_is_kept_and_said_by_kind() {
        let (mut keeper, _linked) = skiff(&Memory::default(), 0);
        let building = Arc::clone(&keeper.given.building);
        let unshared = Arc::clone(&keeper.given.unshared);
        building.made("session", Duration::from_millis(3));
        unshared.made("session", Duration::from_millis(9));
        keeper = keeper.counted();
        assert_eq!(
            (builds_kept(&keeper), builds_said()),
            ((Value::Null, Value::Null), Vec::new()),
            "no minute has passed as it starts"
        );
        for _ in 0..3 {
            building.asked("session");
        }
        building.made("session", Duration::from_millis(40));
        building.rests("session", Duration::from_secs(3));
        building.asked("machine");
        for _ in 0..2 {
            building.made("cell", Duration::from_micros(600));
        }
        unshared.made("session", Duration::from_millis(80));
        keeper = keeper.counted();
        assert_eq!(
            builds_kept(&keeper),
            (
                json!({
                    "cell": {"asks": 2, "made": 2, "milliseconds": 1},
                    "machine": {"asks": 1, "made": 0, "milliseconds": 0},
                    "session": {"asks": 4, "made": 1, "milliseconds": 40, "rests_ms": 3000},
                }),
                json!({"session": {"asks": 1, "made": 1, "milliseconds": 80}}),
            ),
            "what each kind rose by in the minute, and nothing of before it"
        );
        let said = [
            "watches' records built in the last minute: session 1 of 4 asks in 40 ms \
             with rests of 3 s, cell 2 of 2 in 1 ms",
            "watches' records built unshared in the last minute: session 1 in 80 ms",
        ];
        assert_eq!(builds_said(), said, "a line for each, said the once");
        keeper = keeper.counted();
        assert_eq!(
            (builds_kept(&keeper), builds_said().len()),
            ((Value::Null, Value::Null), 2),
            "a minute in which nothing was asked for keeps none and says no line"
        );
    }
}
