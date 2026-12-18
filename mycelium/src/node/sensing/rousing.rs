//! The node rousing a cell parked here as what it senses moves: once a
//! record of a sense the gathering kept for it moves ([`Rousings::hold`]),
//! the node asks the cell one question from itself, naming each unit
//! that moved and the sense it moved under, and wakes it by its park's
//! own wake file for that question ([`crate::wake::wake`]), as a sender
//! here wakes a parked peer it questions. The question goes to an
//! address the park's own marker says it answers to, never to one only
//! its presence says, so no other cell is asked of what it senses;
//! where the park is one the node kept the presence of, for a session
//! whose marker is in an account of its own, the address that kept
//! presence goes by, which is the node's own word of it.
//!
//! Only a move the node's own reader, the person's own login or, on an
//! agents' machine, the machine that made it said rouses a cell: one a
//! machine's lane said is any lane's word, and a wake is a turn the cell
//! pays for ([`super::super::sensed::Tray::moved_after`]). A lane's move
//! rouses once one of those says what it holds, which then finds nothing
//! moved of its own. Where the lanes alone read a source here, only the
//! machine that made this one can say it, so it is asked of each unit a
//! lane alone moved that a cell held here senses ([`Sensing::parked`]),
//! though a line said here told that unit.
//!
//! A move many parked cells sense, as a main's, must not wake them all
//! in one second, so each wake is put off by a draw of up to
//! [`DRAWN_WITHIN`], and no cell is woken twice within
//! [`WOKEN_APART`]: what moves meanwhile rides its next wake, which
//! names all that moved since the last. A wake that can't be written
//! is said in the log and not tried again, since the question stands
//! for the cell's next start; what moves after it wakes it again.
//! Only a cell the gathering holds as parked, its park standing, is
//! roused, so one whose holder and host are gone is woken by nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::hash::{BuildHasher as _, RandomState};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::super::Shared;
use super::super::sensed::Moved;
use super::Sensing;
use crate::mesh;
use crate::record::Intent;
use crate::store::Store;
use crate::wake::Parked;
use crate::wire::Draft;

/// The longest a wake is put off by its draw.
pub(super) const DRAWN_WITHIN: Duration = Duration::from_secs(30);

/// The least time between two wakes of one cell.
pub(super) const WOKEN_APART: Duration = Duration::from_secs(120);

/// One cell held as parked: its park, the tray's count it was last
/// roused at or held from, and when it is next to be woken, once
/// something moved.
struct Rousing {
    park: Parked,
    after: u64,
    due: Option<Instant>,
}

#[derive(Default)]
struct Held {
    /// Each cell held as parked, by its session.
    cells: BTreeMap<String, Rousing>,
    /// When each cell was last woken here, by its session, kept while
    /// it may not be woken again, whether or not it is still parked.
    woke: BTreeMap<String, Instant>,
}

/// The cells parked here that a record may wake.
#[derive(Default)]
pub(super) struct Rousings(Mutex<Held>);

impl Rousings {
    fn lock(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds `parks`, each a cell parked here whose senses the
    /// gathering kept, with the tray's count it is roused after where
    /// it is newly held: what its cell was never shown before the
    /// park was held, and what moves after, so a move made between
    /// its last read and the gathering that first holds its park, or
    /// while its park went unheld, still wakes it
    /// ([`super::super::sensed::Tray::unshown_after`]). One held
    /// before goes on from where it was, and one no longer among
    /// them is let go.
    pub(super) fn hold(&self, parks: Vec<(Parked, u64)>) {
        let mut held = self.lock();
        let mut cells = BTreeMap::new();
        for (park, after) in parks {
            let was = held.cells.remove(&park.session);
            let (after, due) = was.map_or((after, None), |was| (was.after, was.due));
            cells.insert(park.session.clone(), Rousing { park, after, due });
        }
        held.cells = cells;
    }

    /// The session of each cell held as parked.
    fn sessions(&self) -> BTreeSet<String> {
        self.lock().cells.keys().cloned().collect()
    }
}

impl Sensing {
    /// The session of each cell held as parked here, which a move of
    /// what it senses may wake.
    pub(in crate::node) fn parked(&self) -> BTreeSet<String> {
        self.rousings.sessions()
    }
}

/// A draw of up to [`DRAWN_WITHIN`].
fn drawn() -> Duration {
    // Each `RandomState` is seeded afresh, so its hash of nothing is a
    // fresh draw.
    let most = u64::try_from(DRAWN_WITHIN.as_millis()).unwrap_or(u64::MAX);
    Duration::from_millis(RandomState::new().hash_one(()) % (most + 1))
}

/// The question that wakes the cell `moved` is all of: each unit that
/// moved, by the sense it moved under.
fn words(moved: &[Moved]) -> String {
    let each: Vec<String> = (moved.iter())
        .map(|one| match &one.units[..] {
            [] => one.want.clone(),
            units => format!("{} ({})", units.join(", "), one.want),
        })
        .collect();
    format!(
        "What you sense moved while you were parked, so the node woke you: {}. \
         mesh_sense read shows what moved.",
        each.join("; ")
    )
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Rouses each cell held as parked as a record of its own moves,
    /// for as long as the tray stands.
    pub(super) async fn wake_for_moves(self) {
        let mut moves = self.sensing.tray.moves();
        loop {
            let next = self.wakes_due(Instant::now());
            tokio::select! {
                heard = moves.changed() => {
                    if heard.is_err() {
                        return;
                    }
                }
                () = until(next) => {}
            }
        }
    }

    /// Wakes each cell held as parked whose wake is due by `now`,
    /// setting one whose record moved a wake; when the next is due.
    fn wakes_due(&self, now: Instant) -> Option<Instant> {
        let tray = &self.sensing.tray;
        let mut due_now = Vec::new();
        let mut next: Option<Instant> = None;
        {
            let mut held = self.sensing.rousings.lock();
            let Held { cells, woke } = &mut *held;
            woke.retain(|_, at| *at + WOKEN_APART > now);
            let seq = tray.seq();
            for (session, cell) in cells.iter_mut() {
                let moved = tray.moved_after(session, cell.after);
                if moved.is_empty() {
                    cell.due = None;
                    continue;
                }
                let due = *cell.due.get_or_insert_with(|| {
                    let drawn = now + drawn();
                    woke.get(session)
                        .map_or(drawn, |at| drawn.max(*at + WOKEN_APART))
                });
                if due > now {
                    next = Some(next.map_or(due, |next| next.min(due)));
                    continue;
                }
                (cell.after, cell.due) = (seq, None);
                woke.insert(session.clone(), now);
                due_now.push((cell.park.clone(), moved));
            }
        }
        for (park, moved) in due_now {
            self.wake_one_for_moves(&park, &moved);
        }
        next
    }

    /// Asks the cell `park` marks of what `moved`, from the node
    /// itself, and wakes it for that question, saying in the log
    /// which way it went.
    fn wake_one_for_moves(&self, park: &Parked, moved: &[Moved]) {
        let Some(cell) = moved.first().and_then(|one| asked_at(park, &one.cell)) else {
            return;
        };
        let Some(group) = mesh::group_for(&format!("@{cell}")) else {
            return;
        };
        let draft = Draft {
            from: self.speaker(),
            groups: vec![group],
            intent: Some(Intent::Question),
            text: words(moved),
            re: None,
            realm: None,
            proposes: false,
        };
        let units = moved.iter().map(|one| one.units.len()).sum::<usize>();
        let at = jiff::Timestamp::now().as_millisecond();
        match self.say(&draft) {
            Ok(said) => match crate::wake::wake(park, &said.id, at) {
                Ok(()) => said!("mycelium: woke parked cell {cell}, {units} of its units moved"),
                Err(why) => said!(
                    "mycelium: parked cell {cell} was asked of {units} moved units and \
                     couldn't be woken: {why}"
                ),
            },
            Err(why) => said!("mycelium: couldn't ask parked cell {cell} of moved units: {why}"),
        }
    }
}

/// The address `park`'s cell is asked at: the one of those its marker,
/// or the presence the node kept of it, says it answers to that its
/// records' `cell` names, ignoring case, or else the first; none where
/// that isn't letters and digits alone.
fn asked_at<'a>(park: &'a Parked, cell: &str) -> Option<&'a str> {
    let named = |address: &&String| address.eq_ignore_ascii_case(cell);
    let address = (park.addresses.iter().find(named)).or(park.addresses.first())?;
    let plain = !address.is_empty() && address.bytes().all(|byte| byte.is_ascii_alphanumeric());
    plain.then_some(address.as_str())
}

/// Waits until `at`, or for ever where there is none.
async fn until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}
