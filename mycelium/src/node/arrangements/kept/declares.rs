//! How a node keeps what root's list declares as it starts: each
//! entry kept as an arrangement made here, one the list no longer
//! names ended, and whatever the person arranged by a press left as
//! they made it.
//!
//! A press and a declared one by the same key are one arrangement,
//! and the press's stands: the list writes over nothing a press made,
//! standing or ended, here or at another of the person's machines,
//! and a later list that drops a name ends only what a list alone
//! made. One the list still declares as it is held is left as it is,
//! its instant with it, so a restart tells the node's links nothing
//! new.

use std::collections::BTreeSet;

use jiff::{SignedDuration, Timestamp};

use super::super::declared::BY;
use super::{Arrangements, MOST, WORDS, ended_longest_ago, here, made_here};
use crate::record::arrangement::{Arrangement, Key, State};

impl Arrangements {
    /// These arrangements holding what root's list declares at `now`
    /// ([`Self::declared`]).
    #[must_use]
    pub fn declaring(self, declared: Vec<Arrangement>, now: Timestamp) -> Self {
        // A stand-in, so the cases build and are red for want of it.
        todo!("keep {} declared at {now}", declared.len())
    }

    /// Keeps each of `declared`, the list's entries as arrangements,
    /// where none is held by its key or the one held was itself
    /// declared and says other than it, stamped later than that one;
    /// and ends, at `now`, each one a list declared here that stands
    /// and `declared` no longer names. All of it is one write of the
    /// file, and nothing is written where nothing changes.
    ///
    /// Where the file can't take it, or more would be kept than the
    /// node keeps with none ended to go, what stood stands and the
    /// log says so: the next start reads the list again.
    pub fn declared(&self, declared: Vec<Arrangement>, now: Timestamp) {
        let mut held = self.lock();
        let mut next = held.clone();
        let mut named: BTreeSet<Key> = BTreeSet::new();
        for mut one in declared {
            let key = one.key();
            named.insert(key.clone());
            match next.get(&key) {
                // A press's stands, and so does a declared one that says the same.
                Some(stands) if stands.by != BY || same(stands, &one) => continue,
                Some(stands) => one.at = past(stands.at, now),
                None => one.at = now,
            }
            next.insert(key, one);
        }
        for (key, one) in &mut next {
            let dropped = one.by == BY && one.from.is_none() && !named.contains(key);
            if dropped && one.state == State::Stands {
                one.state = State::Ended;
                one.at = past(one.at, now);
            }
        }
        if next == *held {
            return;
        }
        let most = MOST.max(held.len());
        while next.len() > most {
            let Some(ended) = ended_longest_ago(&next, &Key::default()) else {
                said!(
                    "{} can't take what root's list declares: {most} arrangements are kept \
                     and none of them is ended; what stood there stands",
                    self.file.display()
                );
                return;
            };
            next.remove(&ended);
        }
        if let Err(why) = self.writes() {
            said!("what root's list declares is kept by nothing: {why}");
            return;
        }
        if self.copied_first().is_err() {
            return;
        }
        let list: Vec<&Arrangement> = next.values().collect();
        if let Err(error) = super::own_file::written(&self.file, &list, &WORDS) {
            said!(
                "{} can't be written ({error}); what root's list declares is kept by \
                 nothing, and what stood there stands",
                self.file.display()
            );
            return;
        }
        let moved = !here(&held).eq(here(&next));
        *held = next;
        if moved && let Some(tell) = &self.tell {
            // Handed under the lock, as any made here is.
            tell(made_here(&held));
        }
        drop(held);
        self.said.send_modify(|said| *said += 1);
    }
}

/// Whether `held`, one a list declared here, stands and says what
/// `one`, the list's entry now, says.
fn same(held: &Arrangement, one: &Arrangement) -> bool {
    let said = |one: &Arrangement| {
        (
            one.host.clone(),
            one.author.clone(),
            one.repository.clone(),
            one.paths.clone(),
            one.mode,
            one.surface.clone(),
        )
    };
    held.from.is_none() && held.state == State::Stands && said(held) == said(one)
}

/// The instant past `held`, or `now` where that is later: one that
/// takes another's place is the later wherever both are read.
fn past(held: Timestamp, now: Timestamp) -> Timestamp {
    let past = held.checked_add(SignedDuration::from_millis(1)).ok();
    past.map_or(now, |past| past.max(now))
}
