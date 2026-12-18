//! The one listing of the messages kept that every link of a node
//! shares while the store's watch stands.
//!
//! A link asks which messages are held as it opens, at each
//! minute's keep and when a watch may have missed something, and
//! each ask listed the whole top of `messages/` and each day's
//! folder since the link's reach. On 8 December 2026 a node of 73
//! links spent a twentieth of its time so, most of it reading
//! names off the disk, on the one thread its links share.
//!
//! So one listing is kept and handed to each ask that it covers:
//! one from the time it was read from, or later. A link asks from
//! its own reach, so an ask from before what is kept reads the disk
//! and is kept in its place, and the links of a node list the
//! folder as few as twice a minute between them, and a few times
//! more where their reaches differ and the earlier ask later.
//! The watch adds each message it tells of, and the store each it
//! writes itself, so what is kept names a new message as soon as a
//! listing from disk would. What neither tells of is found once
//! the listing has stood [`STANDS`] and the disk is read again: a
//! message is named at most that long after a listing from disk
//! would have named it, and none is lost, since a link's own reach
//! and what it has sent decide what it sends, never this. Nothing
//! is kept while no watch stands, or of a listing that fell short,
//! and what is kept is dropped whole, never mended, where a
//! message leaves the top, a day's folder is moved or gone, a
//! tidy ran or a watch may have missed something.
//!
//! Where other accounts may write in `messages/` a listing names
//! each copy this account keeps as well, and is judged by which
//! names a copy is kept of. Those names are kept beside the listing
//! ([`Listing::copies`]) and outlast it: they are read from the disk
//! once and told of each copy kept or gone, by the folder that
//! writes it and by the watch of the copies' folder ([`Copied`]),
//! so neither a listing read anew nor the judging of one kept lists
//! the copies again.
//!
//! What is kept answers an ask for one message too, where it names
//! that message nowhere ([`Listing::lacks`]): the store then
//! answers that none is here with no folder opened
//! (`asked.rs` beside this).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::{day_of, sent_since};
use crate::store::folder::copied::Copied;

/// How long a listing kept stands before the disk is read again:
/// the longest a message that no watch told of, and the store
/// didn't write, goes unnamed past when a listing from disk would
/// have named it. Half a keep, so such a message still crosses
/// within two keeps, and a node's links list as few as twice a
/// minute between them: once more for each ask from an earlier time
/// than the listing then kept was read from.
pub(super) const STANDS: Duration = Duration::from_secs(30);

/// The messages a listing read from disk: every record at the top
/// of `messages/`, and those of each day's folder it read, by the
/// day, none yet left out for when it was sent.
#[derive(Clone, Debug, Default)]
pub(super) struct Read {
    /// Those at the top.
    pub top: BTreeSet<String>,
    /// Those of each day's folder read, by the folder's name.
    pub days: BTreeMap<String, BTreeSet<String>>,
}

impl Read {
    /// The messages sent at or after `since` among these, as a
    /// listing from then names them, in the order of their ids,
    /// each once: those at the top and in the folder of `since`'s
    /// day or a later one. The days go first, each holding what was
    /// sent before what the top holds, so the ids most often come
    /// in their order already and the sort only walks them.
    pub fn since(&self, since: i64) -> Vec<String> {
        let earliest = day_of(since).unwrap_or_default();
        let days = self.days.range(earliest..).flat_map(|(_, ids)| ids);
        let mut ids: Vec<String> = (days.chain(&self.top))
            .filter(|id| sent_since(id, since))
            .cloned()
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}

/// A listing kept.
#[derive(Debug)]
struct Kept {
    /// When it was read from disk.
    at: Instant,
    /// From when it was listed: it holds no day's folder before that
    /// day's, so it answers no ask from before.
    since: i64,
    /// What it read, and what was told of since.
    read: Read,
}

/// A listing being read from disk, to be kept once read
/// ([`Listing::begin`]).
pub(super) struct Begun {
    /// How often what was kept had been dropped as it began.
    drops: u64,
}

/// What a store keeps of its messages' listing.
#[derive(Debug, Default)]
struct Held {
    /// The listing kept, where one is.
    kept: Option<Kept>,
    /// How often what was kept was dropped, so a listing read across
    /// a drop isn't kept.
    drops: u64,
    /// How many listings are being read from disk now.
    reading: usize,
    /// Each message told of while one was being read, with its
    /// day's folder where it lies in one: the reading may have
    /// passed its place before it was written.
    told: Vec<(Option<String>, String)>,
}

/// The one listing of a store's messages, shared by its clones,
/// and the names kept of the messages' copies.
#[derive(Debug, Default)]
pub(super) struct Listing(Mutex<Held>, Arc<Copied>);

impl Listing {
    /// What keeps the names of the messages' copies while a watch
    /// hears their folder.
    pub const fn copies(&self) -> &Arc<Copied> {
        &self.1
    }

    /// The messages sent at or after `since` as the listing kept
    /// names them at `now`, or none where none is kept, the one
    /// kept has stood [`STANDS`], or it was listed from a later
    /// time than `since`.
    pub fn held(&self, since: i64, now: Instant) -> Option<Vec<String>> {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = held.kept.as_ref()?;
        let stands = now.saturating_duration_since(kept.at) < STANDS;
        (stands && since >= kept.since).then(|| kept.read.since(since))
    }

    /// Whether the listing kept vouches at `now` that it holds no
    /// message `id`: it stands, it was listed from no later than
    /// `id` says it was sent, so it holds the top and that day's
    /// folder whole, and it names `id` in neither nor in any other
    /// day's. It vouches for nothing where none is kept, the one
    /// kept has stood [`STANDS`], or `id` says no time or one from
    /// before it was listed from.
    pub fn lacks(&self, id: &str, now: Instant) -> bool {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(kept) = held.kept.as_ref() else {
            return false;
        };
        let stands = now.saturating_duration_since(kept.at) < STANDS;
        let named =
            || kept.read.top.contains(id) || kept.read.days.values().any(|day| day.contains(id));
        stands && sent_since(id, kept.since) && !named()
    }

    /// Notes that a listing is being read from disk, so what is told
    /// of meanwhile is kept with it.
    pub fn begin(&self) -> Begun {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.reading += 1;
        Begun { drops: held.drops }
    }

    /// Ends the listing `begun`, keeping what it `read` from `since`,
    /// as of `at`, with each message told of while it was read:
    /// nothing where it read none whole, or where what was kept was
    /// dropped as it read, since it may hold what the drop was for.
    pub fn end(&self, begun: &Begun, read: Option<(i64, Read, Instant)>) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.reading = held.reading.saturating_sub(1);
        let told = if held.reading == 0 {
            std::mem::take(&mut held.told)
        } else {
            held.told.clone()
        };
        let Some((since, read, at)) = read.filter(|_| held.drops == begun.drops) else {
            return;
        };
        let mut kept = Kept { at, since, read };
        for (day, id) in told {
            kept.add(day.as_deref(), id);
        }
        held.kept = Some(kept);
    }

    /// Adds the message `id` to what is kept, at the top or in
    /// `day`'s folder: one a watch told of or the store wrote.
    pub fn add(&self, day: Option<&str>, id: &str) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if held.reading > 0 {
            held.told.push((day.map(str::to_owned), id.to_owned()));
        }
        if let Some(kept) = held.kept.as_mut() {
            kept.add(day, id.to_owned());
        }
    }

    /// Drops what is kept, so the next ask reads the disk.
    pub fn drop_kept(&self) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.kept = None;
        held.drops += 1;
        held.told.clear();
    }
}

impl Kept {
    /// Adds the message `id`, at the top or in `day`'s folder. One in
    /// a day's folder from before this was listed is left out, as
    /// that folder was.
    fn add(&mut self, day: Option<&str>, id: String) {
        match day {
            None => {
                self.read.top.insert(id);
            }
            Some(day) if day >= day_of(self.since).unwrap_or_default().as_str() => {
                self.read.days.entry(day.to_owned()).or_default().insert(id);
            }
            Some(_) => {}
        }
    }
}
