//! A wait's pause, ended as a ledger the wait reads moves.
//!
//! A wait reads, at each look, the ledger of its hypha and of each
//! hypha above it, and the word it waits for is written there by
//! this machine's node, a process of its own. Looking at its pace
//! alone, it read that word up to a pause after the word was
//! written. So a wait watches the folder of ledgers: a pause ends
//! as a file of one of its ledgers moves, as the node's journal
//! gains a line of one, and as something moves there that can't
//! be told from one. What moved while the wait looked is kept, so
//! the pause after that look ends at once.
//!
//! A pause runs [`LOOK_EVERY`] at the longest all the same.
//! Whether a link reaches the machine waited on is the node's to
//! say, and nothing tells of that moving; and a watch that can't
//! be made, hears nothing or was told more than it keeps leaves
//! the wait looking at that pace.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use super::super::exchange::Places;
use super::super::ledger::since::{Heard, is_journal};
use super::super::moved::{LEDGERS, What, placed};
use super::super::watch::alters;
use super::Node;

/// How long a wait lets pass between looks at the longest.
const LOOK_EVERY: Duration = Duration::from_millis(250);

/// The most that moved in the folder of ledgers that is kept for a
/// pause to weigh. What moves past it is dropped, and found at the
/// wait's pace.
const HEARD_MOST: usize = 4096;

/// What a watch of the folder of ledgers tells a wait: the file
/// that moved, or none where it can't say which.
type Told = Option<PathBuf>;

/// What ends a wait's pause ahead of its pace.
pub(super) struct Woken {
    /// The state folder, as this machine's places name it and as
    /// the disk does, either of which a watch may name it by.
    state: [PathBuf; 2],
    /// The hyphae whose ledgers the wait reads.
    hyphae: BTreeSet<String>,
    /// How far into the node's journal this has heard.
    journal: Heard,
    /// What moved in the folder of ledgers, as its watch tells it.
    heard: Receiver<Told>,
    /// The watch, which lasts as long as this does: none where
    /// nothing is watched.
    _watch: Option<RecommendedWatcher>,
}

impl Woken {
    /// What ends no pause: nothing is watched.
    pub(super) fn by_nothing() -> Self {
        let (_, heard) = mpsc::sync_channel(0);
        Self {
            state: [PathBuf::new(), PathBuf::new()],
            hyphae: BTreeSet::new(),
            journal: Heard::default(),
            heard,
            _watch: None,
        }
    }

    /// What ends the pauses of a wait for `to` to hold `quest`: the
    /// ledger of that hypha and of each above it that the wait
    /// counts, as the folder of ledgers under `places` is heard
    /// to move from now on. The watch is asked first, so what
    /// moves while the hyphae above are read is heard too.
    pub(super) fn of(places: &Places, quest: &str, to: &str) -> Self {
        let (tell, heard) = mpsc::sync_channel(HEARD_MOST);
        let watch = watching(&places.state.join(LEDGERS), tell);
        Self::hearing(places, (quest, to), heard, watch)
    }

    /// What ends the pauses of a wait for `to` to hold `quest`,
    /// which reads the ledger of that hypha and of each above it
    /// that the wait counts, kept under `places`, as `heard` is
    /// told that a file there moved.
    fn hearing(
        places: &Places,
        (quest, to): (&str, &str),
        heard: Receiver<Told>,
        watch: Option<RecommendedWatcher>,
    ) -> Self {
        let state = &places.state;
        let named = state.canonicalize().unwrap_or_else(|_| state.clone());
        let above = super::above_for(places, quest, to);
        let mut hyphae: BTreeSet<String> = above.into_iter().collect();
        hyphae.insert(quest.to_owned());
        Self {
            state: [state.clone(), named],
            hyphae,
            journal: Heard::default(),
            heard,
            _watch: watch,
        }
    }

    /// What ends the pauses of a wait as [`Self::of`] says, told
    /// by hand through what is answered with it, for a test that
    /// waits on no watch.
    #[cfg(test)]
    pub(super) fn told_by_hand(places: &Places, quest: &str, to: &str) -> (Self, SyncSender<Told>) {
        let (tell, heard) = mpsc::sync_channel(HEARD_MOST);
        (Self::hearing(places, (quest, to), heard, None), tell)
    }

    /// Whether what moved, the file at `path` or something that
    /// can't be told, may be a ledger this wait reads: a file of
    /// one of its hyphae's, a line the journal gained of one, or
    /// lines the journal can't say the hyphae of, as the first it
    /// is heard to gain are.
    fn stirs(&mut self, path: Option<&Path>) -> bool {
        let Some(path) = path else {
            return true;
        };
        if is_journal(path) {
            let named = self.journal.named(path);
            return named.is_none_or(|named| !named.is_disjoint(&self.hyphae));
        }
        let placed = placed(&self.state, path);
        matches!(placed, Some((What::Ledger(id), _)) if self.hyphae.contains(&id))
    }

    /// Waits until a ledger this wait reads moves, or `most` has
    /// passed, and answers whether one moved. What moved before
    /// this was asked is weighed first, and all that was told by
    /// the time one is found is taken with it, since the look that
    /// follows reads what each of them left.
    pub(super) fn wait(&mut self, most: Duration) -> bool {
        let until = Instant::now() + most;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.heard.recv_timeout(left) {
                Ok(told) if self.stirs(told.as_deref()) => {
                    while let Ok(more) = self.heard.try_recv() {
                        // Weighed only so the journal is heard as
                        // far as the look that follows reads it.
                        let _ = self.stirs(more.as_deref());
                    }
                    return true;
                }
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => return false,
                Err(RecvTimeoutError::Disconnected) => {
                    thread::sleep(left);
                    return false;
                }
            }
        }
    }

    /// Lets a wait rest between two looks: until a ledger it reads
    /// moves, and [`LOOK_EVERY`] at the longest.
    pub(super) fn pause(&mut self) {
        let _ = self.wait(LOOK_EVERY);
    }
}

/// A watch of the folder `ledgers` that tells `tell` each file
/// that moves in it, and that something moved where it can't say
/// what: none where the watch can't be made or the folder can't be
/// watched, which leaves a wait looking at its pace.
fn watching(ledgers: &Path, tell: SyncSender<Told>) -> Option<RecommendedWatcher> {
    let hears = move |event: notify::Result<notify::Event>| {
        // One more than is kept is dropped, and nothing hears one
        // told once the wait has ended: either is found at the
        // wait's pace, or not looked for.
        let told = |what: Told| {
            let _ = tell.try_send(what);
        };
        match event {
            Ok(event) if event.need_rescan() => told(None),
            // A file opened or read holds nothing new.
            Ok(event) if !alters(event.kind) => {}
            Ok(event) => event.paths.into_iter().map(Some).for_each(told),
            Err(_) => told(None),
        }
    };
    let mut watch = crate::watching::watcher(hears).ok()?;
    watch.watch(ledgers, RecursiveMode::NonRecursive).ok()?;
    Some(watch)
}

impl Node {
    /// Watching through the node at `socket` as [`Node::new`]
    /// does, each pause of a wait for `to` to hold `quest` ended
    /// as a ledger that wait reads moves under `places`.
    #[must_use]
    pub fn woken_by(socket: PathBuf, places: &Places, quest: &str, to: &str) -> Self {
        Self {
            woken: Woken::of(places, quest, to),
            ..Self::new(socket)
        }
    }
}
