//! How an armed node starts machines between its looks, the second
//! need rises. A look starts a machine only once its watch holds
//! one more, which is eight of ten readings a minute apart, and a
//! run that waits is the dearer: so a node that is the one to act
//! reads the realm's balance each [`READ_EVERY`] between its looks
//! too, and where [`NEED_SAID`] readings together say one more it
//! asks stopped machines started at once, as many as the reading
//! says the realm is short ([`Need`]). A placer's word counts once
//! toward them: its figures are one pass of its own, read many
//! times over, so a reading that sums a word the last counted one
//! held, said at the same time, adds nothing ([`words`]), and one
//! wrong pass starts no machine.
//!
//! The machines are those a look would start ([`to_start`],
//! [`left::before`]), the last the node stopped first, so a
//! machine stopped a minute ago is the first back and a wrong stop
//! costs a start, not a new machine. Starts so asked are several at a time and apart from
//! the askings to stop ([`Asks`]): a stop that ended holds back no
//! start of its machine, and only one still under way does. Each
//! is out, counted against what the next reading wants, until its
//! machine is weighed and says it lacks nothing ([`settled`]), and
//! for [`SETTLES_WITHIN`] at the most where it never says so.
//!
//! Where a reading asks at once for what the placers' lists lack
//! ([`Lists`]), a started machine is out until a list names it, a
//! look's start that ended well counts as one machine out and
//! holds back no other, and the starts are braked by how many the
//! node started that no list names ([`Lists::spare`]).
//!
//! Where the machines root's file names give fewer than a reading
//! wants and a line of it names a mark, the stopped machines that
//! bear the mark are asked started for the rest
//! ([`super::marked`]).
//!
//! Nothing here stops a machine: every guard of a stop stands as it
//! was. What it costs is a start on two readings that a third would
//! have taken back, five seconds apart where no placer's word is
//! summed and two words of a placer apart where one is, which the
//! twenty quiet minutes of a stop then pay for; and a start that
//! waits for a placer's next word.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use super::super::{Shared, rests};
use super::acts::{ASKED_AGAIN_AFTER, Acting};
use super::armed::{self, May};
use super::left;
use super::listing::Lists;
use super::starts::{By, SETTLES_WITHIN, Starting, to_start};
use crate::balance::{self, Pack, Reading, Verdict};
use crate::facts;
use crate::store::Store;

/// How often an armed node that is the one to act reads the realm's
/// balance between its looks: five seconds, a twelfth of a look,
/// so need is read within ten of its rising.
pub(super) const READ_EVERY: Duration = Duration::from_secs(5);

/// How many such readings together must say one more before a
/// start is asked: two, so one reading of a record caught half
/// written starts nothing.
pub(super) const NEED_SAID: u32 = 2;

/// How long a machine started for the placers' lists that no list
/// names is held against them ([`Asks::unlisted`]): an hour, past
/// which what stands up still is up for something else.
pub(super) const FORGOTTEN_AFTER: Duration = Duration::from_secs(60 * 60);

/// How many readings together said one more, and the placers'
/// words the last of them counted summed, in memory alone.
#[derive(Debug, Default)]
pub(super) struct Need {
    said: u32,
    counted: Vec<(String, String)>,
}

impl Need {
    /// Takes one reading's `pack` that sums no placer's word, as
    /// the cases ask it ([`Self::read_said`]).
    #[cfg(test)]
    pub(super) fn read(&mut self, pack: Option<&Pack>) -> usize {
        self.read_said(pack, &[])
    }

    /// Takes one reading's `pack` and the placers' `words` it sums
    /// ([`words`]), answering how many machines it wants started
    /// or starting now: none until [`NEED_SAID`] together said one
    /// more, then as many as the reading says the realm is short,
    /// one where it says no count. A reading is counted toward
    /// them unless it sums a word the last one counted held, said
    /// at the same time: that is the same pass of a placer read
    /// again, which says nothing a second time, though the need
    /// two said stands while it is read. One that sums no word is
    /// counted each time. Any other verdict, or none, begins the
    /// count again and forgets the words.
    pub(super) fn read_said(&mut self, pack: Option<&Pack>, words: &[(String, String)]) -> usize {
        let Some(short) = pack.filter(|pack| pack.verdict == Some(Verdict::OneMore)) else {
            self.said = 0;
            self.counted.clear();
            return 0;
        };
        let again = self.said > 0 && words.iter().any(|word| self.counted.contains(word));
        if !again {
            self.said = self.said.saturating_add(1);
            self.counted = words.to_vec();
        }
        if self.said < NEED_SAID {
            return 0;
        }
        short.more.unwrap_or(1).max(1)
    }

    /// Whether [`NEED_SAID`] readings together have said one more.
    pub(super) fn together(&self) -> bool {
        self.said >= NEED_SAID
    }
}

/// The placers' words `pack` sums that ask for something, each by
/// its machine and when its placer said it, as `machines` hold
/// them: those of the machines the pack says made its sum (its
/// `said_by`) that hold a run unplaced or whose list is short of a
/// machine. A word that asks nothing
/// raises no need, so it holds no reading back. When a word was
/// said is its placer's to say, and a placer that says one pass
/// under two times is counted twice.
pub(super) fn words(pack: Option<&Pack>, machines: &[facts::Machine]) -> Vec<(String, String)> {
    let held = pack.and_then(|pack| pack.unplaced.as_ref());
    let said_by = held.map_or(&[][..], |held| held.said_by.as_slice());
    let asks = |one: &facts::Machine| {
        let word = one.unplaced.as_deref()?;
        let asks = word.runs > 0 || word.machines_short.is_some_and(|short| short > 0);
        asks.then(|| (one.name.clone(), word.said_at.clone()))
    };
    let summed = |one: &&facts::Machine| said_by.contains(&one.name);
    machines.iter().filter(summed).filter_map(asks).collect()
}

/// The starts an armed node asked at need, in memory alone: a node
/// that starts again holds none out.
#[derive(Debug, Default, Clone)]
pub(super) struct Asks(Arc<Mutex<Asked>>);

/// Those under way, when each that its provider didn't start ended,
/// and when each that ended well did; and of those asked for what
/// the placers' lists lack, those under way and when each that
/// ended well did.
#[derive(Debug, Default)]
struct Asked {
    asking: BTreeSet<String>,
    refused: BTreeMap<String, Instant>,
    started: BTreeMap<String, Instant>,
    for_lists: BTreeSet<String>,
    unlisted: BTreeMap<String, Instant>,
    standing: BTreeMap<String, Instant>,
}

impl Asks {
    /// Begins an asking to start `machine` at `now`, answering
    /// whether it may: none of this machine is under way, none of
    /// it ended otherwise than well inside [`ASKED_AGAIN_AFTER`],
    /// and it isn't one started that is out still.
    pub(super) fn begin(&self, machine: &str, now: Instant) -> bool {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (asked.refused)
            .retain(|_, ended| now.saturating_duration_since(*ended) < ASKED_AGAIN_AFTER);
        if asked.refused.contains_key(machine) || asked.started.contains_key(machine) {
            return false;
        }
        asked.asking.insert(machine.to_owned())
    }

    /// Ends the asking of `machine` at `now`, `well` where its
    /// provider started it.
    pub(super) fn end(&self, machine: &str, now: Instant, well: bool) {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.asking.remove(machine);
        if asked.for_lists.remove(machine) && well {
            asked.unlisted.insert(machine.to_owned(), now);
            asked.standing.insert(machine.to_owned(), now);
        }
        let ended = if well {
            &mut asked.started
        } else {
            &mut asked.refused
        };
        ended.insert(machine.to_owned(), now);
    }

    /// How many starts are out at `now`: those under way, and those
    /// that ended well inside [`SETTLES_WITHIN`] whose machine isn't
    /// `settled` yet. One settled, or older, is let go.
    pub(super) fn out(&self, now: Instant, settled: impl Fn(&str) -> bool) -> usize {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.started.retain(|machine, ended| {
            now.saturating_duration_since(*ended) < SETTLES_WITHIN && !settled(machine)
        });
        asked.asking.len().saturating_add(asked.started.len())
    }
}

impl Asks {
    /// Keeps that the asking of `machine` under way is for what the
    /// placers' lists lack.
    pub(super) fn for_lists(&self, machine: &str) {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.for_lists.insert(machine.to_owned());
    }

    /// How many machines asked started for the placers' lists are
    /// held against them at `now`: those under way, and those that
    /// ended well inside [`FORGOTTEN_AFTER`] that aren't `done`
    /// with, by a list that names one. One done with, or older, is
    /// let go; one that reads stopped again is not.
    pub(super) fn unlisted(&self, now: Instant, done: impl Fn(&str) -> bool) -> usize {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.unlisted.retain(|machine, ended| {
            now.saturating_duration_since(*ended) < FORGOTTEN_AFTER && !done(machine)
        });
        asked.for_lists.len().saturating_add(asked.unlisted.len())
    }

    /// How many machines asked started for the placers' lists stand
    /// started at `now`, listed or not: those under way, and those
    /// that ended well and don't read `stopped` again. One that
    /// reads stopped is let go once [`SETTLES_WITHIN`] is past, the
    /// record of a machine just started saying its last stop until
    /// it links; one this node holds no record of, where `stopped`
    /// says nothing, once [`FORGOTTEN_AFTER`] is.
    pub(super) fn standing(&self, now: Instant, stopped: impl Fn(&str) -> Option<bool>) -> usize {
        let mut asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        asked.standing.retain(|machine, ended| {
            let since = now.saturating_duration_since(*ended);
            match stopped(machine) {
                Some(stopped) => !stopped || since < SETTLES_WITHIN,
                None => since < FORGOTTEN_AFTER,
            }
        });
        asked.for_lists.len().saturating_add(asked.standing.len())
    }
}

/// The starts asked at need as a look reads them, by machine.
#[derive(Debug, Default)]
pub(super) struct Out {
    /// Those under way.
    pub(super) asking: Vec<String>,
    /// Those that ended well inside [`SETTLES_WITHIN`].
    pub(super) started: Vec<String>,
    /// Those their provider didn't start, inside
    /// [`ASKED_AGAIN_AFTER`] of that end.
    pub(super) refused: Vec<String>,
}

impl Asks {
    /// The starts asked at need as they stand at `now`, by machine,
    /// letting none go: what a look reads to say what holds a start
    /// ([`super::unstarted`]).
    pub(super) fn held(&self, now: Instant) -> Out {
        let asked = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let inside = |ended: &BTreeMap<String, Instant>, within: Duration| {
            let lately = |at: &Instant| now.saturating_duration_since(*at) < within;
            let kept = ended.iter().filter(|(_, at)| lately(at));
            kept.map(|(machine, _)| machine.clone()).collect()
        };
        Out {
            asking: asked.asking.iter().cloned().collect(),
            started: inside(&asked.started, SETTLES_WITHIN),
            refused: inside(&asked.refused, ASKED_AGAIN_AFTER),
        }
    }
}

/// Whether `machine`, started, counts in what a reading says: its
/// `pack` weighs it among those that say their figures, and its own
/// record among `others` says a session there would lack nothing.
/// Where the reading asks at once for what the placers' lists lack
/// it counts only once a list among `others` names it ([`Lists`]),
/// weighed or not: its placer's word is as short until then.
pub(super) fn settled(machine: &str, pack: Option<&Pack>, others: &[facts::Machine]) -> bool {
    if let Some(lists) = Lists::of(pack, others) {
        return lists.name(machine);
    }
    let weighed = pack.is_some_and(|pack| pack.saying().iter().any(|one| one == machine));
    let fed = |one: &facts::Machine| one.name == machine && rests::lacks_nothing(one);
    weighed && others.iter().any(fed)
}

/// The machines a reading has an armed node ask started, `wanted`
/// at the most: of `all` it may ask ([`to_start`]), the last first,
/// each another than its `own` that the arming file names, isn't
/// among those `up` and may be asked now (`begins`).
pub(super) fn due_at_need(
    own: &str,
    may: &May,
    all: &[String],
    up: &[String],
    wanted: usize,
    mut begins: impl FnMut(&str) -> bool,
) -> Vec<String> {
    let mut due = Vec::new();
    let ours = |one: &&String| one.as_str() != own && may.contains_key(*one) && !up.contains(one);
    for one in all.iter().rev().filter(ours) {
        if due.len() >= wanted {
            break;
        }
        if begins(one) {
            due.push(one.clone());
        }
    }
    due
}

impl<S: Store> Shared<S> {
    /// Reads the realm's balance between two looks and starts what
    /// it says is wanted now ([`Self::starts_as_read`]), for a node
    /// whose last look was armed and the one to act. The machines
    /// are measured and read once, for the reading and the words
    /// of it alike.
    pub(super) async fn reads_need(
        &self,
        may: &May,
        held: (&Acting, &mut Starting),
        folder: &Path,
    ) {
        let machines = self.as_heard(self.machines());
        let machines = held.1.believes.read(machines, Instant::now());
        let machines = armed::read_by(machines, held.1.lists);
        let sessions = self.lock().state.sessions();
        let reading = balance::read(&machines, &sessions, Timestamp::now());
        self.starts_as_read((&reading, &machines), may, held, folder)
            .await;
    }

    /// [`Self::starts_as_read`] for a `reading` made by hand, of
    /// the machines the node holds, as the cases ask it.
    #[cfg(test)]
    pub(super) async fn starts_at_need(
        &self,
        reading: &Reading,
        may: &May,
        held: (&Acting, &mut Starting),
        folder: &Path,
    ) {
        let machines = self.machines();
        self.starts_as_read((reading, &machines), may, held, folder)
            .await;
    }

    /// The starts one `reading` between two looks begins, of
    /// machines the node `may` act on: where [`NEED_SAID`] together
    /// said one more and no look's start ended well inside
    /// [`SETTLES_WITHIN`], as many stopped machines as the reading
    /// is short, less those out ([`Asks::out`]), are asked started,
    /// the last the node stopped first, none whose stop is under
    /// way (`stopping`). Where the reading asks at once for what
    /// the placers' lists lack, a look's start so ended is one
    /// machine out and holds back no other, and no more are asked
    /// than may stand named by no list or root's file lets stand
    /// started for the lists ([`Lists::spare`]). The placers'
    /// words the reading sums are those the `machines` it weighed
    /// hold ([`words`]). Each
    /// asking is begun here and ends by itself, its line kept in
    /// `folder`. Where those machines give fewer than are wanted
    /// and root's file names a mark, the rest are asked of the
    /// machines that bear it ([`Self::starts_by_mark`]).
    pub(super) async fn starts_as_read(
        &self,
        (reading, machines): (&Reading, &[facts::Machine]),
        may: &May,
        (stopping, starting): (&Acting, &mut Starting),
        folder: &Path,
    ) {
        let pack = reading.pack.as_deref();
        let said = words(pack, machines);
        let wanted = starting.need.read_said(pack, &said);
        if wanted == 0 {
            return;
        }
        let now = Instant::now();
        let others = self.others();
        let said = starting.believes.of(self.machines(), now);
        let lists = Lists::of(pack, &said);
        let settling = !starting.started.settled(now);
        if settling && lists.is_none() {
            return;
        }
        let out = (starting.asks).out(now, |one| settled(one, pack, &said));
        let wanted = wanted.saturating_sub(out.saturating_add(usize::from(settling)));
        let most = starting.lists.unwrap_or(0);
        let spare = |lists: &Lists| lists.spare(&starting.asks, now, settling, most).least();
        let wanted = lists
            .as_ref()
            .map_or(wanted, |lists| wanted.min(spare(lists)));
        if wanted == 0 {
            return;
        }
        let said_at = Timestamp::now();
        let heard = (others.as_slice(), said_at);
        let Some((names, up)) = self.stopped_and_up(starting, folder, heard).await else {
            return;
        };
        let all = to_start(may, &others, &names, said_at);
        let tainted = self.demand.tainted();
        let gone = starting.leaving.due(now);
        let all = left::before(gone, (&others, &tainted), all);
        let asks = starting.asks.clone();
        let begins = |one: &str| !stopping.asks(one) && asks.begin(one, now);
        let due = due_at_need(&self.machine, may, &all, &up, wanted, begins);
        let short = wanted.saturating_sub(due.len());
        if let Some(mark) = starting.mark.as_ref().filter(|_| short > 0) {
            let held = (&starting.asks, &starting.marking);
            self.starts_by_mark((mark, short), may, held, lists.is_some(), folder);
        }
        for machine in due {
            let by = By::of(&machine, &names, &others);
            said!(
                "asks to start {machine} at need: {NEED_SAID} readings together said one \
                 more machine is needed, it is stopped and root armed the node for it"
            );
            let asked = (machine.clone(), may.get(&machine).cloned().flatten(), by);
            let asks = starting.asks.clone();
            if lists.is_some() {
                asks.for_lists(&machine);
            }
            tokio::spawn((self.clone()).asks_start_at_need(asked, asks, folder.to_owned()));
        }
    }
}
