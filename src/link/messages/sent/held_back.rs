//! The messages held back from the other end: how long one stays
//! held, what a link keeps of each and judges it by, the sending of
//! those the other end can use now, and the keeping of the rest for
//! the next link.

use crate::link::messages::sent::have::REACH;
use crate::link::tally::Counted;
use crate::link::{End, millis, now, set_aside, usable};
use crate::store;
use crate::store::Store;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;

/// How long, by when it was sent, a message held back from the other end
/// stays held and kept for the next link: an hour. A worker's link holds
/// back nearly every message, about 25,000 a day on a busy machine, so a
/// week of them made a record of megabytes rewritten at every message,
/// and every first presence there judged them all again from disk. A
/// peer that comes there within the hour still gets its messages.
pub(in crate::link) const HELD_FOR: Duration = Duration::from_secs(60 * 60);

/// What a link holds back from the other end, and what it let go or set
/// aside of that, kept for the next link ([`End::keep_held_back`]).
#[derive(Debug, Default)]
pub(in crate::link) struct HeldBack {
    /// The messages within reach held back from the other end, since no
    /// peer they are for lives there, until one does or a Have asks for
    /// them, each with what this link judges it again by ([`HeldBy`]).
    /// A message from there answering one has it judged again at once.
    /// Kept in the order of their ids, so each reading of them gives
    /// the least id first, the same each run, and not as a hash map
    /// happens to hold them. A catch-up still sends what is within
    /// its reach ahead of what was held from before it
    /// (`reached_or_held`), so there the oldest go last.
    held: BTreeMap<String, HeldBy>,
    /// What the aims kept in `held` count for ([`usable::Aim::weight`]),
    /// never over [`MOST_KEPT_OF_HELD`].
    kept: usize,
    /// The messages held back and then let go on this link, which stay
    /// in the record kept for the next link until a Have there says the
    /// far end holds them, since one sent as this link drops may never
    /// have reached it.
    released: HashSet<String>,
    /// The messages held back past [`HELD_FOR`], which this link judges
    /// no more, so each minute's catch-up neither reads them again nor
    /// holds them back again.
    pub(in crate::link) aged: HashSet<String>,
    /// Whether what is held back moved since its record was last kept,
    /// which is kept each minute and as the link ends, not at each hold.
    changed: bool,
    /// Whether all that is held back was judged again since the frame
    /// now being taken came, so one frame has it judged once.
    pub(in crate::link) judged: bool,
}

/// The most a link keeps of what it judges the messages it holds back
/// by, as [`usable::Aim::weight`] counts it, in bytes: a worker's link
/// holds back nearly every message for an hour, each kept as much as
/// 6 KiB of, on every link that held it, with nothing bounding how
/// many. A usual hour's, some hundred bytes each, fit many times over;
/// one held past it is held all the same ([`HeldBy::Whole`]).
const MOST_KEPT_OF_HELD: usize = 4 * 1024 * 1024;

/// What a link judges a message it holds back by.
#[derive(Debug)]
pub(in crate::link) enum HeldBy {
    /// Its file, read as this link first judges it: one the last link
    /// held, or one set aside past the hour that is judged again.
    Unread,
    /// What was kept of it as this link held it, so judging it again
    /// reads no file.
    Aim(usable::Aim),
    /// Its file, as this link keeps nothing of it: it names more than
    /// a link keeps of one, or came once the link kept all it may. It
    /// is read again with the minute alone, never as a presence at the
    /// other end moves, so whoever writes one chooses a read a minute
    /// and no more.
    Whole,
}

impl HeldBack {
    /// What the last link kept as held back, `ids`, held back again.
    pub(in crate::link) fn of(ids: HashSet<String>) -> Self {
        Self {
            held: (ids.into_iter().map(|id| (id, HeldBy::Unread))).collect(),
            ..Self::default()
        }
    }

    /// Whether nothing is held back.
    pub(in crate::link) fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// Every message held back, each to be judged by its file at its
    /// next judging and not by what this link kept of it
    /// ([`HeldBy::Unread`]), as one the last link held is: what was
    /// kept of one says who it is aimed at and not who said it.
    pub(in crate::link) fn read_again(&mut self) -> Vec<String> {
        for by in self.held.values_mut() {
            if matches!(by, HeldBy::Aim(_)) {
                *by = HeldBy::Unread;
            }
        }
        self.kept = 0;
        self.held.keys().cloned().collect()
    }

    /// Whether the message `id` is held back.
    pub(in crate::link) fn holds(&self, id: &str) -> bool {
        self.held.contains_key(id)
    }

    /// Every message held back.
    pub(in crate::link) fn ids(&self) -> impl Iterator<Item = &String> {
        self.held.keys()
    }

    /// Those held back that are judged again as a presence at the
    /// other end moves: all but those this link keeps nothing of
    /// ([`HeldBy::Whole`]), which wait for the minute.
    fn judged_at_a_move(&self) -> Vec<String> {
        (self.held.iter())
            .filter(|(_, by)| !matches!(by, HeldBy::Whole))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Whether the other end can use the message `id`, where `lives`,
    /// as what this link kept of it says, with no file read but that
    /// of a message it answers which `earlier` has yet to find; none
    /// where this link kept nothing of it, so its file says.
    pub(in crate::link) fn usable(
        &mut self,
        id: &str,
        lives: &usable::Lives,
        earlier: impl FnOnce(&str) -> Option<Value>,
    ) -> Option<bool> {
        match self.held.get_mut(id)? {
            HeldBy::Aim(aim) => Some(lives.aimed(aim, earlier)),
            HeldBy::Unread | HeldBy::Whole => None,
        }
    }

    /// Holds back the message `id`, keeping `aim`, what it was judged
    /// by, where there is one and the link has yet to keep all it may
    /// ([`MOST_KEPT_OF_HELD`]).
    pub(in crate::link) fn hold(&mut self, id: String, aim: Option<usable::Aim>) {
        let was = self.dropped(&id).is_some();
        let by = match aim {
            Some(aim) if self.kept + aim.weight() <= MOST_KEPT_OF_HELD => {
                self.kept += aim.weight();
                HeldBy::Aim(aim)
            }
            _ => HeldBy::Whole,
        };
        self.held.insert(id, by);
        self.changed |= !was;
    }

    /// Holds the message `id` back no more, as the other end holds it.
    pub(in crate::link) fn let_go(&mut self, id: &str) {
        self.changed |= self.dropped(id).is_some();
    }

    /// Holds the message `id` back no more, as it is sent, keeping
    /// that it was let go where it was held.
    pub(in crate::link) fn release(&mut self, id: &str) {
        if self.dropped(id).is_some() {
            self.released.insert(id.to_owned());
        }
    }

    /// Takes the message `id` from those held, and answers with what
    /// it was held by, or nothing where it wasn't held.
    fn dropped(&mut self, id: &str) -> Option<HeldBy> {
        let by = self.held.remove(id);
        if let Some(HeldBy::Aim(aim)) = &by {
            self.kept -= aim.weight();
        }
        by
    }

    /// Has what each held reply answers looked for again at its next
    /// judging, where it wasn't found ([`usable::Aim::look_again`]):
    /// with each minute, before it judges them.
    pub(in crate::link) fn look_again(&mut self) {
        for by in self.held.values_mut() {
            if let HeldBy::Aim(aim) = by {
                aim.look_again();
            }
        }
    }

    /// Sets aside each held back that wasn't sent since `held_since`,
    /// to be judged no more until the link judges all it held again
    /// ([`Self::judge_aged_again`]), and forgets each let go that
    /// wasn't sent since `since`. Counts each it set aside in `aside`,
    /// for the log: one judged again and set aside again is counted
    /// again.
    fn age(&mut self, held_since: i64, since: i64, aside: &mut set_aside::Gathered) {
        let aged: Vec<String> = (self.held.keys())
            .filter(|id| !store::folders::sent_since(id, held_since))
            .cloned()
            .collect();
        for id in aged {
            let by = self.dropped(&id);
            let aim = match &by {
                Some(HeldBy::Aim(aim)) => Some(aim),
                _ => None,
            };
            aside.add(&id, aim);
            self.aged.insert(id);
        }
        self.released
            .retain(|id| store::folders::sent_since(id, since));
    }

    /// Holds back again, to be judged, what was set aside past the
    /// hour.
    pub(in crate::link) fn judge_aged_again(&mut self) {
        for id in std::mem::take(&mut self.aged) {
            self.held.entry(id).or_insert(HeldBy::Unread);
        }
    }

    /// What is held back and what was let go, to keep for the next
    /// link, where either moved since it was last kept.
    fn to_keep(&self) -> Option<BTreeSet<String>> {
        (self.changed).then(|| self.held.keys().chain(&self.released).cloned().collect())
    }
}

impl<S: Store> End<S> {
    /// Sends the messages held back from the other end that it can use
    /// now, once a presence of a session there arrived that `moved` what
    /// messages reach it by: its first, or one whose addresses or groups
    /// moved.
    pub(in crate::link) async fn send_held_back(
        &mut self,
        moved: bool,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !moved || self.held_back.is_empty() {
            return Ok(());
        }
        self.held_back.judged = true;
        let held = self.held_back.judged_at_a_move();
        self.send_messages(held, writing, true).await
    }

    /// Keeps the messages held back from the other end for the next link
    /// to it, so one whose peer comes there later is still judged again
    /// once a link stands, while the mark stays the last word heard. One
    /// held past [`HELD_FOR`] is set aside here, judged no more on this
    /// link and left out of the record at its next writing. Those let go
    /// on this link are kept with them within the week, since the far end
    /// may not hold what was sent as the link dropped, however late in its
    /// hour it went; the next link takes each off once its Have says the
    /// far end holds it. The record is written only when what is held or
    /// let go moved, each minute and as the link ends, so a node killed
    /// outright loses at most a minute's holds. What keeps set aside
    /// is said in one line of all since the last ([`set_aside`]), by
    /// the first keep to set any aside, then once in ten minutes, and
    /// where the link is `ending`: a link that stands for hours
    /// judges little of it again, and nothing else says so.
    pub(in crate::link) fn keep_held_back(&mut self, ending: bool) {
        let since = now() - millis(REACH);
        (self.held_back).age(now() - millis(HELD_FOR), since, &mut self.aside);
        let line = if ending {
            (self.aside).left(&self.other, HELD_FOR, now())
        } else {
            let at = tokio::time::Instant::now();
            (self.aside).owed(&self.other, HELD_FOR, now(), at)
        };
        if let Some(line) = line {
            said!("{line}");
        }
        let Some(ids) = self.held_back.to_keep() else {
            return;
        };
        match self.store.keep_held_back(&self.other, &ids, since) {
            Ok(()) => self.held_back.changed = false,
            Err(error) => said!(
                "couldn't keep what was held back from {}: {error}",
                self.other
            ),
        }
    }
}
