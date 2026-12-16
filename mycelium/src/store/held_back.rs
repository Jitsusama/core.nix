//! What was held back from a machine, as the folders keep it between
//! links: the hour's by whichever names the fewer, what is held or
//! what isn't, and what is older in a file of its own.
//!
//! A link keeps what it holds back from its far end each minute
//! ([`super::Store::keep_held_back`]), and a node many machines link
//! holds back from each nearly every message of the hour, the same
//! ones from all of them. Written as a list for each, one laptop's
//! node wrote 23 MB a minute, 380 KB for each of 62 machines
//! (8 December 2026). The store holds those messages anyway, so the
//! hour is kept as when it was listed and which of it are *not* held
//! back: 112 of 10,365 for one room that day. A room's own store
//! holds little but what its far end sent it, where that would name
//! nearly all it holds each minute, so whichever names the fewer is
//! written ([`Hour::of`]).
//!
//! The hour is the one the keep listed, said in the record, and never
//! the reader's own: a link may open hours after the last keep, and
//! what was held back then is held back still.
//!
//! What a link let go stays in the record its week, and one more of
//! it passes out of the hour about each minute. It lies in a file of
//! its own, written as the tens of minutes turn or as one of it goes
//! and not as the week leaves one behind ([`Keeps::moved`]), and
//! those that passed the hour since the ten wait in the hour's
//! record.
//!
//! The keeps of every machine's link fall within one minute, so the
//! listing one makes of the hour serves those of the [`SHARED_FOR`]
//! after it ([`Keeps::hour`]). One that old names fewer as not held
//! and never more. A read shares none: it lists what the store holds
//! as it reads.
//!
//! A record speaks of the messages sent up to its listing and of
//! none sent after, which the next link's reach takes in: a link
//! writes its record only as what it holds moves, so one may stand
//! for days, and would else answer as held back all the store came
//! by in them. One sent before the listing that the store came by
//! after it is answered as held back, to be judged again.
//!
//! The hour kept by what isn't held reads only against the store's
//! own listing, and a listing that fails is no empty one: read as
//! empty, the record answered as held nothing it didn't name, and
//! the next keep wrote that over it. So a record no listing could
//! be made for stands until one is: a keep before then only names
//! beside it what its link holds ([`Hour::naming`]), which needs no
//! listing, and what it held then rides each keep after
//! ([`Keeps::late`]) until a link reads the record whole and holds
//! it itself. A keep whose own listing fails names each it holds,
//! and says so once until a keep lists again.
//!
//! A keep moves little of a record, so it is written as a line of
//! what moved, added to a file beside the record, and whole only
//! where a line can't hold the change ([`since`]).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::time::Instant;

use super::folders::sent_since;

pub(super) mod since;

/// How far back from its listing a record's hour reaches, in
/// milliseconds: as long as a link holds a message back before it
/// sets it aside ([`crate::link`]), so nearly all a link holds back
/// lies within it.
const HOUR: i64 = 60 * 60 * 1000;

/// The step, in milliseconds, by which the line moves between what
/// is kept with the hour and what is kept as older.
const TEN_MINUTES: i64 = 10 * 60 * 1000;

/// How long one keep's listing of the hour serves the keeps after
/// it.
const SHARED_FOR: Duration = Duration::from_secs(10);

/// A record as it reads.
#[derive(Debug)]
pub(super) enum Record {
    /// One a build from before 8 December 2026 wrote: each message
    /// held back, whenever it was sent, and nothing kept beside it.
    Whole(BTreeSet<String>),
    /// The hour's, with what is older kept beside it.
    Hour(Hour),
}

impl Record {
    /// Reads `text` as a record, or says why it is none in the words
    /// of the shape it nearest is, a list's or the hour's: read as
    /// either of the two, one of neither says only that it is
    /// neither.
    pub(super) fn read(text: &[u8]) -> Result<Self, String> {
        let value: Value = serde_json::from_slice(text).map_err(|error| error.to_string())?;
        let read = if value.is_array() {
            serde_json::from_value(value).map(Self::Whole)
        } else {
            serde_json::from_value(value).map(Self::Hour)
        };
        read.map_err(|error| error.to_string())
    }
}

/// The hour of a record: what was held back of the messages sent
/// since ten minutes at most before an hour before it was listed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Hour {
    /// When the hour was listed, in milliseconds since the epoch: it
    /// reaches from an hour before.
    at: i64,
    /// The messages the store held of the hour that weren't held
    /// back, where they were fewer than those that were: every other
    /// the store holds of it, sent no later than `at`, is held back.
    /// None where what was held back was the fewer, and `and` names
    /// all of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    but: Option<Vec<String>>,
    /// The messages held back that the listing lacked or that say
    /// they were sent after `at`, as a clock a little ahead stamps
    /// one, or all held back where `but` says nothing.
    and: Vec<String>,
}

impl Hour {
    /// What to write of `held`, the messages held back, less any
    /// sent before `since`: the hour's record, as of a listing made
    /// at `at` of the messages sent in the hour before, `listed`,
    /// and what is older than that record reaches, each in the order
    /// of its ids.
    pub(super) fn of(
        at: i64,
        listed: &BTreeSet<String>,
        held: &BTreeSet<String>,
        since: i64,
    ) -> (Self, Vec<String>) {
        let turned = at.saturating_sub(HOUR).div_euclid(TEN_MINUTES) * TEN_MINUTES;
        let (hours, older): (Vec<&String>, Vec<&String>) = (held.iter())
            .filter(|id| sent_since(id, since))
            .partition(|id| sent_since(id, turned));
        let unlisted = |id: &&&String| !listed.contains(**id) || sent_after(id, at);
        let and: Vec<String> = (hours.iter()).filter(unlisted).copied().cloned().collect();
        let but: Vec<String> = (listed.iter())
            .filter(|id| !held.contains(*id) && !sent_after(id, at))
            .cloned()
            .collect();
        let hour = if but.len() + and.len() < hours.len() {
            Self {
                at,
                but: Some(but),
                and,
            }
        } else {
            Self {
                at,
                but: None,
                and: hours.into_iter().cloned().collect(),
            }
        };
        (hour, older.into_iter().cloned().collect())
    }

    /// What it says was held back: where it is kept by what wasn't,
    /// the messages sent in its hour, up to when it was listed, as
    /// `listed` answers them now, less those, and in either case
    /// those it names.
    pub(super) fn held(&self, listed: impl FnOnce(i64) -> Vec<String>) -> BTreeSet<String> {
        let mut held: BTreeSet<String> = match &self.but {
            Some(but) => {
                let but: HashSet<&String> = but.iter().collect();
                let listed = listed(self.at.saturating_sub(HOUR));
                (listed.into_iter())
                    .filter(|id| !but.contains(id) && !sent_after(id, self.at))
                    .collect()
            }
            None => BTreeSet::new(),
        };
        held.extend(self.and.iter().cloned());
        held
    }

    /// This record with each of `held` sent since `since` named
    /// beside what it says: what a keep writes while the messages
    /// of its hour can't be listed. It needs no listing and takes
    /// nothing from what the record holds, since one named is held
    /// back whatever the rest of it says.
    pub(super) fn naming(mut self, held: &BTreeSet<String>, since: i64) -> Self {
        let mut and: BTreeSet<String> = self.and.into_iter().collect();
        and.extend(held.iter().filter(|id| sent_since(id, since)).cloned());
        self.and = and.into_iter().collect();
        self
    }
}

/// Whether message `id` says it was sent after `at`.
fn sent_after(id: &str, at: i64) -> bool {
    sent_since(id, at.saturating_add(1))
}

/// What became of a record that no link read whole, a read of it
/// having found the messages of its hour unlisted, its file shut
/// or the file of what is older beside it shut.
#[derive(Debug, Clone)]
pub(super) enum Late {
    /// No keep has read it whole either, so it stands: its hour as
    /// it was written, with what a keep since named beside it.
    Unread,
    /// A keep read it since: what it held, written with what each
    /// keep's link holds until a link reads the record whole.
    Held(BTreeSet<String>),
}

/// What the keeps of what was held back share, by every copy of
/// their store.
#[derive(Debug, Clone, Default)]
pub(super) struct Keeps(Arc<Mutex<Shared>>);

#[derive(Debug, Default)]
struct Shared {
    /// The hour as a keep last listed it: when by the clock that
    /// never turns back, when by the day's, and its messages.
    listed: Option<(Instant, i64, Arc<BTreeSet<String>>)>,
    /// What was last written of each machine's from before its
    /// hour.
    older: HashMap<String, Vec<String>>,
    /// The machines whose record no link has read whole since a
    /// read of it found the messages of its hour unlisted or its
    /// file shut.
    late: HashMap<String, Late>,
    /// Whether the last keep that listed the hour found a folder of
    /// it unlisted, which is said once until one lists.
    faulted: bool,
    /// What the disk was last found to hold of each machine's
    /// record, or had written there: what a keep's line of what
    /// moved is told against.
    stood: HashMap<String, since::Stood>,
}

impl Keeps {
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The messages of the hour before `now` as `list` answers those
    /// sent since it began, or as a keep of the last [`SHARED_FOR`]
    /// listed its own, and when that was. One lists at a time: a
    /// keep that comes as another lists waits and takes its answer.
    pub(super) fn hour(
        &self,
        now: i64,
        list: impl FnOnce(i64) -> Vec<String>,
    ) -> (i64, Arc<BTreeSet<String>>) {
        let mut shared = self.shared();
        if let Some((when, at, ids)) = &shared.listed
            && when.elapsed() < SHARED_FOR
        {
            return (*at, Arc::clone(ids));
        }
        let ids: Arc<BTreeSet<String>> =
            Arc::new(list(now.saturating_sub(HOUR)).into_iter().collect());
        shared.listed = Some((Instant::now(), now, Arc::clone(&ids)));
        (now, ids)
    }

    /// Whether `older`, what is held back from `machine` from before
    /// its hour, is other than this store or a copy of it last wrote
    /// as that, where it wrote any. One sent before `since` is left
    /// out of what was written as it is of `older`: whoever reads
    /// drops it, so its going is nothing to write.
    pub(super) fn moved(&self, machine: &str, older: &[String], since: i64) -> bool {
        let shared = self.shared();
        (shared.older.get(machine)).is_none_or(|wrote| {
            let kept = wrote.iter().filter(|id| sent_since(id, since));
            !kept.eq(older)
        })
    }

    /// Notes `older` as what was written of `machine`'s from before
    /// its hour.
    pub(super) fn wrote(&self, machine: &str, older: Vec<String>) {
        self.shared().older.insert(machine.to_owned(), older);
    }

    /// Forgets what was written of `machine`'s from before its
    /// hour, so the next keep writes it whatever it is: over a file
    /// given up as one that won't open.
    pub(super) fn unwrote(&self, machine: &str) {
        self.shared().older.remove(machine);
    }

    /// Notes whether a keep's listing of the hour `failed`, and
    /// answers whether that is new: it failed, and the listing
    /// before it didn't.
    pub(super) fn faulted(&self, failed: bool) -> bool {
        let was = std::mem::replace(&mut self.shared().faulted, failed);
        failed && !was
    }

    /// Hands `with` what the disk was last found to hold of
    /// `machine`'s record, where any is known, and keeps what it
    /// leaves there. One keep or read of a machine's record is at
    /// that at a time, so a line is added to the record the line
    /// before it made.
    pub(super) fn stood<T>(
        &self,
        machine: &str,
        with: impl FnOnce(&mut Option<since::Stood>) -> T,
    ) -> T {
        let mut shared = self.shared();
        let mut stood = shared.stood.remove(machine);
        let answer = with(&mut stood);
        if let Some(stood) = stood {
            shared.stood.insert(machine.to_owned(), stood);
        }
        answer
    }

    /// Notes that `machine`'s record was read whole by a link, which
    /// holds all of it itself from here.
    pub(super) fn read_whole(&self, machine: &str) {
        self.shared().late.remove(machine);
    }

    /// Notes what became of `machine`'s record that no link read
    /// whole.
    pub(super) fn read_late(&self, machine: &str, late: Late) {
        self.shared().late.insert(machine.to_owned(), late);
    }

    /// What became of `machine`'s record, where a read of it found
    /// its hour unlisted or its file shut and no link has read it
    /// whole since.
    pub(super) fn late(&self, machine: &str) -> Option<Late> {
        self.shared().late.get(machine).cloned()
    }
}
