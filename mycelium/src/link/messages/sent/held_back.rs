//! The messages held back from the other end: how long one stays
//! held, what a link keeps of each and judges it by, the sending of
//! those the other end can use now, and the keeping of the rest for
//! the next link.

use crate::link::messages::sent::have::REACH;
use crate::link::tally::Counted;
use crate::link::{End, Here, Homed, There, millis, now, set_aside, usable};
use crate::store;
use crate::store::Store;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;
use tokio::time::Instant;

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
    /// (`send_reached_or_held`), so there the oldest go last.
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
    pub(super) aged: HashSet<String>,
    /// Whether what is held back moved since its record was last kept,
    /// which is kept each minute and as the link ends, not at each hold.
    changed: bool,
    /// Whether all that is held back was judged again since the frame
    /// now being taken came, so one frame has it judged once.
    pub(in crate::link) judged: bool,
    /// How many wait on what a machine is known for
    /// ([`HeldBy::Waits`]), each read again with the minute: never
    /// over [`MOST_WAITING`].
    waiting: usize,
    /// Those that waited and were set aside since all set aside were
    /// last judged again, as they came past [`MOST_WAITING`] or past
    /// their hour: the last [`MOST_WAITING`] of them, the first set
    /// aside first, which is as many as a link's end may keep for
    /// the next link.
    waited: VecDeque<String>,
    /// How many that waited were set aside since then, those no
    /// longer among `waited` too.
    set_aside: usize,
    /// When the log last said how many wait, by the link's clock.
    waits_said: Option<Instant>,
}

/// The most words a link reads again each minute while they wait on
/// what a machine at either end is known for ([`HeldBack::wait`]):
/// as many as the lines an end remembers ahead. Such a wait is a
/// minute's as a rule, and lasts as long as the link where a machine
/// is held by its reach and its node gives no answer, on a machine
/// that hears some 25,000 words a day: so one that comes while so
/// many wait is read once and set aside, and no minute's catch-up
/// reads more, but a link's first, which reads each word it was
/// handed ([`HeldBy::Handed`]). A judging again of all set aside
/// ([`HeldBack::judge_aged_again`]) still reads each once in one
/// pass, as it did before this count.
pub(in crate::link) const MOST_WAITING: usize = 4096;

/// The most a link keeps of what it judges the messages it holds back
/// by, as [`usable::Aim::weight`] counts it, in bytes: a worker's link
/// holds back nearly every message for an hour, each kept as much as
/// 6 KiB of, on every link that held it, with nothing bounding how
/// many. A usual hour's, some hundred bytes each, fit many times over;
/// one held past it is held all the same ([`HeldBy::Whole`]).
const MOST_KEPT_OF_HELD: usize = 4 * 1024 * 1024;

/// What a link judges a message it holds back by.
#[derive(Debug)]
enum HeldBy {
    /// Its file, read at its next judging: one this link held by what
    /// it kept of it and reads again, or one set aside past the hour
    /// that never waited and is judged again.
    Unread,
    /// Its file, as no catch-up of this link has judged a word it
    /// was handed: one the last link's record names, or one that
    /// waited, was set aside and is held again. Read as one
    /// [`Self::Unread`] is, and never set aside past its hour
    /// ([`HeldBack::age`]): a link that ends before a catch-up of its
    /// own keeps each in hand, so the record names it for the next,
    /// and one that moved nothing leaves the last record as it
    /// stood. Once a catch-up has judged all held, each still handed
    /// is read as any ([`HeldBack::caught_up`]).
    Handed,
    /// What was kept of it as this link held it, so judging it again
    /// reads no file.
    Aim(usable::Aim),
    /// Its file, as this link keeps nothing of it: it names more than
    /// a link keeps of one, or came once the link kept all it may. It
    /// is read again with the minute alone, never as a presence at the
    /// other end moves, so whoever writes one chooses a read a minute
    /// and no more.
    Whole,
    /// Its file, as it waits on what a machine at either end is known
    /// for ([`HeldBack::wait`]) and not on where a peer lives: read
    /// again with the minute alone, as one kept whole is.
    Waits,
}

impl HeldBack {
    /// What the last link kept as held back, `ids`, held back again.
    pub(in crate::link) fn of(ids: HashSet<String>) -> Self {
        Self {
            held: (ids.into_iter().map(|id| (id, HeldBy::Handed))).collect(),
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
    pub(super) fn read_again(&mut self) -> Vec<String> {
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
    /// ([`HeldBy::Whole`]) and those that wait on what a machine is
    /// known for ([`HeldBy::Waits`]), which wait for the minute.
    fn judged_at_a_move(&self) -> Vec<String> {
        (self.held.iter())
            .filter(|(_, by)| !matches!(by, HeldBy::Whole | HeldBy::Waits))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Whether the other end can use the message `id`, where `lives`,
    /// as what this link kept of it says, with no file read but that
    /// of a message it answers which `earlier` has yet to find; none
    /// where this link kept nothing of it, so its file says.
    pub(super) fn usable(
        &mut self,
        id: &str,
        lives: &usable::Lives,
        earlier: impl FnOnce(&str) -> Option<Value>,
    ) -> Option<bool> {
        match self.held.get_mut(id)? {
            HeldBy::Aim(aim) => Some(lives.aimed(aim, earlier)),
            HeldBy::Unread | HeldBy::Handed | HeldBy::Whole | HeldBy::Waits => None,
        }
    }

    /// Holds back the message `id`, keeping `aim`, what it was judged
    /// by, where there is one and the link has yet to keep all it may
    /// ([`MOST_KEPT_OF_HELD`]).
    pub(super) fn hold(&mut self, id: String, aim: Option<usable::Aim>) {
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

    /// Holds back the message `id`, one that waits on what a machine
    /// at either end is known for, with nothing kept of it, so each
    /// minute reads it again: where fewer than [`MOST_WAITING`] wait
    /// so. One past them is set aside as it comes, read no more
    /// until all set aside are judged again: once the wait ends
    /// ([`Self::judge_aged_again`]), or by the next link where this
    /// one ends first and keeps it ([`Self::held_again_at_its_end`]).
    pub(super) fn wait(&mut self, id: String) {
        if matches!(self.held.get(&id), Some(HeldBy::Waits)) {
            return;
        }
        let was = self.dropped(&id).is_some();
        if self.waiting < MOST_WAITING {
            self.waiting += 1;
            self.held.insert(id, HeldBy::Waits);
            self.changed |= !was;
            return;
        }
        self.changed |= was;
        if self.aged.insert(id.clone()) {
            self.set_aside_as_waited(id);
        }
    }

    /// Counts `id`, set aside, as one that waited, and keeps it
    /// among the last [`MOST_WAITING`] of them.
    fn set_aside_as_waited(&mut self, id: String) {
        self.set_aside += 1;
        if self.waited.len() == MOST_WAITING {
            self.waited.pop_front();
        }
        self.waited.push_back(id);
    }

    /// Holds again, as the link ends, words that waited and were set
    /// aside, so the record kept for the next link names each and
    /// that link judges it, and answers how many more it lets go: a
    /// wait that ends by ending the link, as a machine held by its
    /// reach may once its node answers, would otherwise lose the
    /// other end every word set aside, which is in no record and
    /// before the next link's reach. No more are held again than,
    /// with those that still wait, make [`MOST_WAITING`], those set
    /// aside last: the next link reads the file of each it is left,
    /// and one whose wait stands leaves as many to the link after
    /// it, so no link opens on more words that waited than a minute
    /// reads again, but one that follows a link ended before its
    /// catch-up, which is handed what that one was as well
    /// ([`HeldBy::Handed`]). At no keep but the last, since each word
    /// held again is one more in the record.
    fn held_again_at_its_end(&mut self) -> usize {
        let room = MOST_WAITING.saturating_sub(self.waiting);
        let kept = self.waited.len().min(room);
        let let_go = self.set_aside - kept;
        let from = self.waited.len() - kept;
        for id in std::mem::take(&mut self.waited).into_iter().skip(from) {
            if self.aged.remove(&id) {
                self.held.entry(id).or_insert(HeldBy::Unread);
                self.changed = true;
            }
        }
        self.set_aside = 0;
        let_go
    }

    /// How many words wait and are read again each minute, and how
    /// many that waited are set aside, for the log at `at`: nothing
    /// where a line was said within [`set_aside::SAID_EVERY`], or
    /// none waits and none that waited is set aside.
    fn waits_owed(&mut self, at: Instant) -> Option<(usize, usize)> {
        let lately = |said: Instant| at.saturating_duration_since(said) < set_aside::SAID_EVERY;
        if self.waits_said.is_some_and(lately) || (self.waiting == 0 && self.set_aside == 0) {
            return None;
        }
        self.waits_said = Some(at);
        Some((self.waiting, self.set_aside))
    }

    /// Holds the message `id` back no more, as the other end holds it.
    pub(super) fn let_go(&mut self, id: &str) {
        self.changed |= self.dropped(id).is_some();
    }

    /// Holds the message `id` back no more, as it is sent, keeping
    /// that it was let go where it was held.
    pub(super) fn release(&mut self, id: &str) {
        if self.dropped(id).is_some() {
            self.released.insert(id.to_owned());
        }
    }

    /// Takes the message `id` from those held, and answers with what
    /// it was held by, or nothing where it wasn't held.
    fn dropped(&mut self, id: &str) -> Option<HeldBy> {
        let by = self.held.remove(id);
        match &by {
            Some(HeldBy::Aim(aim)) => self.kept -= aim.weight(),
            Some(HeldBy::Waits) => self.waiting -= 1,
            Some(HeldBy::Unread | HeldBy::Handed | HeldBy::Whole) | None => {}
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
    /// again. None this link was handed and no catch-up of its has
    /// judged ([`HeldBy::Handed`]) is set aside: it stays held, for
    /// the record to name.
    fn age(&mut self, held_since: i64, since: i64, aside: &mut set_aside::Gathered) {
        let aged: Vec<String> = (self.held.iter())
            .filter(|(_, by)| !matches!(by, HeldBy::Handed))
            .map(|(id, _)| id)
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
            if matches!(by, Some(HeldBy::Waits)) {
                self.set_aside_as_waited(id.clone());
            }
            self.aged.insert(id);
        }
        self.released
            .retain(|id| store::folders::sent_since(id, since));
    }

    /// Holds back again, to be judged, what was set aside past the
    /// hour: each that waited and is still in hand for the link's
    /// end as one this link is handed ([`HeldBy::Handed`]), so a
    /// link that ends before a catch-up judges it keeps it still,
    /// in a record written anew, since none written while it was set
    /// aside names it.
    pub(in crate::link) fn judge_aged_again(&mut self) {
        let waited: HashSet<String> = std::mem::take(&mut self.waited).into_iter().collect();
        self.set_aside = 0;
        for id in std::mem::take(&mut self.aged) {
            let by = if waited.contains(&id) {
                self.changed = true;
                HeldBy::Handed
            } else {
                HeldBy::Unread
            };
            self.held.entry(id).or_insert(by);
        }
    }

    /// Has each word this link was handed read as any held is from
    /// here on ([`HeldBy::Unread`]), a catch-up of this link having
    /// judged all held: what it left held is past its hour by this
    /// link's own judging, and is set aside as one a link held
    /// itself is.
    pub(super) fn caught_up(&mut self) {
        for by in self.held.values_mut() {
            if matches!(by, HeldBy::Handed) {
                *by = HeldBy::Unread;
            }
        }
    }

    /// What is held back and what was let go, to keep for the next
    /// link, where either moved since it was last kept.
    fn to_keep(&self) -> Option<BTreeSet<String>> {
        (self.changed).then(|| self.held.keys().chain(&self.released).cloned().collect())
    }
}

/// What the words an end keeps from `other` wait on, as `homed`
/// takes the two machines, for the log of `here`'s end, and what
/// waits with them where a worker's end holds its own sessions'
/// words for a machine held by its reach ([`Homed::few_by_a_hold`]).
pub(in crate::link) fn waited_on(homed: &Homed, here: &str, other: &str) -> String {
    let unanswered = format!(
        "{here}'s node has given no answer of the networks it guards, which this end asks \
         of it at each keep; where none comes, ask whoever started {here}'s node"
    );
    match (homed.here, homed.there) {
        (Here::Held, _) => {
            format!("{here} says it always reaches a network and {unanswered}")
        }
        (Here::Asking | Here::Unsaid, _) => {
            format!("{here}'s node has yet to say whether {here} is a worker")
        }
        (_, There::Held) => {
            let own = if homed.few_by_a_hold() {
                format!(
                    "; counted with them are the words {here}'s own sessions said that a \
                     worker can't use, which wait as they do"
                )
            } else {
                String::new()
            };
            format!("{other} says it always reaches a network and {unanswered}{own}")
        }
        _ => format!("{other} has yet to say what it declares"),
    }
}

/// What the log is told at a keep of the words `here`'s end keeps
/// from `other`: how many `wait`, how many that waited are set
/// `aside`, and `why` they wait ([`waited_on`]).
pub(in crate::link) fn waits_said(
    (here, other): (&str, &str),
    (wait, aside): (usize, usize),
    why: &str,
) -> String {
    format!(
        "{here} passes {other} none of the words it keeps that its own sessions didn't say: \
         {wait} wait, each read again once a minute for an hour from when it was sent, and \
         {aside} more that waited are set aside and read no more for now, as no more than \
         {MOST_WAITING} are read again once a minute; all are judged again once the wait \
         ends on this link, and where the link ends first, its end leaving in order, it \
         keeps for the next link to judge no more than {MOST_WAITING} of them, those that \
         wait and then those set aside last, and lets the others go. They wait because {why}"
    )
}

/// What the log is told as `here`'s link to `other` ends having
/// `let_go` of words that waited.
pub(in crate::link) fn let_go_said(here: &str, other: &str, let_go: usize) -> String {
    format!(
        "{here}'s link to {other} ends with {let_go} words that waited let go, past the \
         {MOST_WAITING} it keeps for the next link to judge"
    )
}

impl<S: Store> End<S> {
    /// Says how many words wait on what a machine at either end is
    /// known for, and how many are set aside, at a keep: by the first
    /// that finds any, then once in ten minutes, so a machine that
    /// has waited a week reads as one in its log.
    fn say_what_waits(&mut self) {
        if !self.waits_on_a_word() {
            return;
        }
        let Some(counts) = self.held_back.waits_owed(Instant::now()) else {
            return;
        };
        let why = waited_on(&self.homed, &self.here, &self.other);
        said!("{}", waits_said((&self.here, &self.other), counts, &why));
    }

    /// Holds again, as the link ends, the words that waited and were
    /// set aside, as many as it may keep for the next link
    /// ([`HeldBack::held_again_at_its_end`]), and says how many more
    /// it lets go, where it lets any: the other end never has those
    /// by this link or the next, and nothing else says so.
    fn say_what_is_let_go(&mut self) {
        let let_go = self.held_back.held_again_at_its_end();
        if let_go > 0 {
            said!("{}", let_go_said(&self.here, &self.other, let_go));
        }
    }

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
    /// outright loses at most a minute's holds. What was set aside
    /// while words waited on what a machine is known for is held again
    /// as the link ends ([`HeldBack::held_again_at_its_end`]), so only
    /// by an end that leaves in order: one killed outright keeps none
    /// of it, as none was kept before. How many wait is said at a
    /// keep. What keeps set aside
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
            let at = Instant::now();
            (self.aside).owed(&self.other, HELD_FOR, now(), at)
        };
        if let Some(line) = line {
            said!("{line}");
        }
        if ending {
            self.say_what_is_let_go();
        } else {
            self.say_what_waits();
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

#[cfg(test)]
mod tests {
    use super::*;

    /// When the cases' words were sent, and the hour before which one
    /// held back is set aside, in milliseconds.
    const SENT: i64 = 1_797_000_000_000;

    /// The id of the `n`th word TIDE01 said, sent at `at`.
    fn word(at: i64, n: usize) -> String {
        format!("{at}-TIDE01-1-{n:05x}")
    }

    /// Holds `id` back as a word that waits on what a machine at
    /// either end is known for.
    fn waits(held: &mut HeldBack, id: String) {
        held.wait(id);
    }

    /// What `held` keeps for the next link as its link ends, and how
    /// many words that waited it lets go.
    fn ends(held: &mut HeldBack) -> (BTreeSet<String>, usize) {
        let let_go = held.held_again_at_its_end();
        (held.to_keep().unwrap_or_default(), let_go)
    }

    /// Has `held` be as it is once a catch-up of its link has judged
    /// all it holds.
    fn catches_up(held: &mut HeldBack) {
        held.caught_up();
    }

    /// How many words that waited and were set aside `held` keeps
    /// in hand for its link's end.
    fn in_hand(held: &HeldBack) -> usize {
        held.waited.len()
    }

    /// What the log is owed now of the words that wait.
    fn owed(held: &mut HeldBack) -> Option<(usize, usize)> {
        held.waits_owed(Instant::now())
    }

    // A lead's ruling of 12 December 2026 on a wait that may last a
    // link's life: a machine held by its reach waits, as one yet to
    // declare itself does, on what it is known for, and each word it
    // heard waited with it, every one read again each minute for an
    // hour, with no count. No more than 4096 are read again a
    // minute: one that comes while so many wait is set aside as it
    // comes, and takes a place once one is let go. One held with
    // nothing kept of it for another cause takes no place among
    // them (our council 000018).
    #[test]
    fn no_more_words_that_wait_are_read_again_a_minute_than_the_most_and_the_rest_are_set_aside() {
        let mut held = HeldBack::default();
        held.hold(word(SENT - 1, 0), None);
        for n in 0..=MOST {
            waits(&mut held, word(SENT, n));
        }
        let last = word(SENT, MOST);
        assert_eq!(
            held.ids().count(),
            MOST + 1,
            "as many as a minute reads again, beside the one held for another cause"
        );
        assert!(
            !held.holds(&last) && held.aged.contains(&last) && held.aged.len() == 1,
            "and the one past them is set aside as it comes: {:?}",
            held.aged
        );
        waits(&mut held, word(SENT, 0));
        assert_eq!(
            held.ids().count(),
            MOST + 1,
            "one that waits already waits once"
        );
        held.let_go(&word(SENT, 0));
        waits(&mut held, word(SENT, MOST + 1));
        assert!(
            held.holds(&word(SENT, MOST + 1)) && held.aged.len() == 1,
            "and one let go leaves its place to the next that comes"
        );
        // Two hand faults lived here: a word that waits is judged by
        // its file, read again, and one held before that is set
        // aside as it comes to wait leaves the record.
        let known = std::sync::Arc::new(usable::Known::of(&[], 0));
        let lives = usable::Lives::among(known, "tern", true);
        assert_eq!(
            (
                held.holds(&word(SENT, 1)),
                held.usable(&word(SENT, 1), &lives, |_| None)
            ),
            (true, None),
            "a word that waits is held, and judged by nothing kept of it"
        );
        let (mut full, late) = (HeldBack::default(), word(SENT, MOST + 1));
        full.hold(late.clone(), None);
        for n in 0..MOST {
            waits(&mut full, word(SENT, n));
        }
        full.changed = false;
        waits(&mut full, late);
        assert!(
            full.to_keep().is_some(),
            "one held, set aside as it comes to wait past the most, moves what is kept"
        );
    }

    // The same ruling, and what its writer then found at the source:
    // a wait that ends by ending the link, as a held machine's may
    // once its node answers, left what was set aside in no record,
    // and the next link reaches back ten minutes before it last
    // heard that machine. So a word that waited and was set aside
    // is named in the record the link's end keeps, and one set
    // aside that waited on no machine is not, as before, on a link
    // where words waited too.
    #[test]
    fn what_was_set_aside_while_words_waited_is_kept_for_the_next_link_as_this_one_ends() {
        let hour = SENT + 1;
        let mut aside = set_aside::Gathered::default();
        let mut held = HeldBack::default();
        waits(&mut held, word(SENT, 1));
        held.hold(word(SENT, 2), None);
        held.age(hour, 0, &mut aside);
        assert!(held.is_empty(), "an hour sets both aside");
        let (kept, let_go) = ends(&mut held);
        assert!(
            kept.contains(&word(SENT, 1)) && let_go == 0,
            "and the link's end keeps the one that waited for the next: {kept:?}"
        );
        assert!(
            !kept.contains(&word(SENT, 2)),
            "one set aside that waited on no machine is left out, as it was: {kept:?}"
        );
    }

    // Our council 000018, four of its reviewers: a link's end held
    // again every word ever set aside on it, and the next link read
    // each one's file, set it aside again and named it again at its
    // own end, a week of words a link for as long as a node stayed
    // silent. A link's end keeps for the next no more words that
    // waited than a minute reads again: those that still wait, then
    // those set aside last, and it counts the others as let go. So
    // the link after it, where the wait stands, holds no more.
    #[test]
    fn a_links_end_keeps_for_the_next_no_more_words_that_waited_than_a_minute_reads_again() {
        let mut held = HeldBack::default();
        for n in 0..MOST + 10 {
            waits(&mut held, word(SENT, n));
        }
        let (kept, let_go) = ends(&mut held);
        assert_eq!(
            (kept.len(), let_go),
            (MOST, 10),
            "those that wait fill the most, so each set aside is let go"
        );
        assert_eq!(ends(&mut held).1, 0, "which an end counts once");

        let hour = SENT + 1;
        let mut aside = set_aside::Gathered::default();
        let mut held = HeldBack::default();
        for n in 0..MOST + 10 {
            waits(&mut held, word(SENT, n));
        }
        held.age(hour, 0, &mut aside);
        assert!(held.is_empty(), "an hour sets aside each that waited");
        assert_eq!(
            in_hand(&held),
            MOST,
            "and of those set aside no more are kept in hand than a link's end may keep"
        );
        for n in 0..3 {
            waits(&mut held, word(hour, n));
        }
        let (kept, let_go) = ends(&mut held);
        let in_hand_first = (0..3).any(|n| kept.contains(&word(SENT, n)));
        assert_eq!(
            (kept.len(), let_go, in_hand_first),
            (MOST, 13, false),
            "three still wait, and of those in hand the first three set aside are let go"
        );
        assert!(
            kept.contains(&word(SENT, 3)) && kept.contains(&word(SENT, MOST - 1)),
            "and each set aside after them is kept"
        );

        let mut next = HeldBack::of(kept.into_iter().collect());
        for id in next.read_again() {
            waits(&mut next, id);
        }
        let (_, let_go) = ends(&mut next);
        assert_eq!(
            (next.ids().count(), let_go),
            (MOST, 0),
            "the next link, where the wait stands, holds and leaves no more"
        );
    }

    // Our council 000019: no case ended a link after a wait that had
    // settled once, where what was set aside before is counted no
    // more, nor one that opened on words a link's end kept, which
    // are an hour old as it opens. Each keeps no more than the most
    // and counts what it lets go from what was set aside since.
    #[test]
    fn a_link_that_judged_all_again_or_opened_on_what_was_kept_ends_by_the_same_bound() {
        let hour = SENT + 1;
        let mut held = HeldBack::default();
        waits(&mut held, word(SENT, 0));
        held.age(hour, 0, &mut set_aside::Gathered::default());
        held.judge_aged_again();
        assert_eq!(
            in_hand(&held),
            0,
            "judged again, none is in hand as one set aside"
        );
        for n in 1..MOST + 2 {
            waits(&mut held, word(hour, n));
        }
        let (kept, let_go) = ends(&mut held);
        assert_eq!(
            (kept.len(), let_go),
            (MOST + 1, 1),
            "the one judged again is held as any, the most wait, and the one past them is let go"
        );

        let mut next = HeldBack::default();
        for n in 0..MOST {
            waits(&mut next, word(SENT, n));
        }
        next.age(hour, 0, &mut set_aside::Gathered::default());
        for n in 0..MOST + 5 {
            waits(&mut next, word(hour, n));
        }
        let (kept, let_go) = ends(&mut next);
        let new_kept = (0..MOST).all(|n| kept.contains(&word(hour, n)));
        assert_eq!(
            (kept.len(), let_go, new_kept),
            (MOST, MOST + 5, true),
            "a link opened on the most, each an hour old, keeps the most that wait and lets go \
             each set aside"
        );
    }

    // A word the last link kept for this one to judge is an hour old
    // as this one opens. Where this link ended in order before a
    // catch-up of its own judged it, the end's keep set it aside past
    // its hour, so a record written then named it no more and the next
    // link's reach is before it. No word a link was handed is set
    // aside until a catch-up of that link has judged it: a link that
    // ends first keeps each in hand, lets none go and says none let go,
    // and writes a record only where something moved, which names
    // each, however many, so one that moved nothing leaves the last
    // record as it stood. Once a catch-up has judged all held, what
    // it left is set aside past its hour as any word a link holds is:
    // one that never waited is kept for no link, and none is let go.
    #[test]
    fn a_word_a_link_was_handed_is_kept_in_hand_until_a_catch_up_of_its_own_has_judged_it() {
        let hour = SENT + 1;
        let handed: HashSet<String> = (0..MOST + 3).map(|n| word(SENT, n)).collect();
        let mut held = HeldBack::of(handed.clone());
        held.age(hour, 0, &mut set_aside::Gathered::default());
        assert_eq!(
            held.ids().count(),
            MOST + 3,
            "an hour sets aside no word this link was handed and has yet to judge"
        );
        assert_eq!(
            (held.held_again_at_its_end(), held.to_keep()),
            (0, None),
            "a link that ends so lets none go, and having moved nothing writes no record, so \
             the last stands"
        );
        held.hold(word(hour, 0), None);
        let kept = held.to_keep().expect("what is held moved");
        assert!(
            handed.iter().all(|id| kept.contains(id)),
            "and where something moved, the record names each handed word still, past the most \
             a minute reads again"
        );

        catches_up(&mut held);
        held.age(hour, 0, &mut set_aside::Gathered::default());
        assert!(
            !handed.iter().any(|id| held.holds(id)),
            "one a catch-up of this link judged and left held is set aside past its hour"
        );
        let (kept, let_go) = ends(&mut held);
        assert!(
            let_go == 0 && !handed.iter().any(|id| kept.contains(id)),
            "as one that never waited: kept for no link, and none let go, as before"
        );
    }

    // A word that waited, was set aside past its hour and is held
    // again as a wait ends is judged by the pass that follows, and a
    // link that ends before that pass reaches it kept it for no link:
    // it was held again as any word and set aside as one that never
    // waited. It is kept in hand as one the link was handed. One held
    // for another cause and judged again with it ages as before, so a
    // judging again keeps for the next link no word that never waited.
    // The record a keep wrote while both were set aside names neither,
    // so the link's end writes one anew.
    #[test]
    fn a_word_that_waited_and_is_judged_again_is_kept_in_hand_and_no_other_is() {
        let hour = SENT + 1;
        let mut held = HeldBack::default();
        waits(&mut held, word(SENT, 0));
        held.hold(word(SENT, 1), None);
        held.age(hour, 0, &mut set_aside::Gathered::default());
        assert!(held.is_empty(), "an hour sets both aside");
        // A keep writes the record while both are set aside, so it names
        // neither.
        held.changed = false;
        held.judge_aged_again();
        held.age(hour, 0, &mut set_aside::Gathered::default());
        let let_go = held.held_again_at_its_end();
        let kept = held.to_keep().expect("a record is written anew");
        assert!(
            kept.contains(&word(SENT, 0)) && let_go == 0,
            "the one that waited is kept for the next link, and none is let go: {kept:?}"
        );
        assert!(
            !kept.contains(&word(SENT, 1)),
            "the one that never waited is set aside again and left out, as before: {kept:?}"
        );
    }

    // The same ruling: a machine that has waited a week reads as one
    // in its log. What waits is owed a line at the first keep that
    // finds any, with how many wait and how many that waited are
    // set aside; then once in ten minutes.
    #[tokio::test(start_paused = true)]
    async fn what_waits_is_owed_the_log_once_in_ten_minutes_with_how_many_wait_and_are_set_aside() {
        let mut held = HeldBack::default();
        assert_eq!(owed(&mut held), None, "none waits, so nothing is said");
        held.hold(word(SENT - 1, 0), None);
        assert_eq!(owed(&mut held), None, "nor of one held for another cause");
        waits(&mut held, word(SENT - 1, 2));
        assert_eq!(
            held.judged_at_a_move(),
            Vec::<String>::new(),
            "and neither is judged again as a presence moves, which a word that waits isn't for"
        );
        held.let_go(&word(SENT - 1, 2));
        waits(&mut held, word(SENT - 1, 1));
        held.age(SENT, 0, &mut set_aside::Gathered::default());
        held.judge_aged_again();
        held.let_go(&word(SENT - 1, 1));
        held.let_go(&word(SENT - 1, 0));
        assert_eq!(
            owed(&mut held),
            None,
            "nor of one that waited, was set aside and has been judged again since"
        );
        for n in 0..MOST + 2 {
            waits(&mut held, word(SENT, n));
        }
        assert_eq!(
            owed(&mut held),
            Some((MOST, 2)),
            "those that wait, and those that waited and are set aside"
        );
        let short = set_aside::SAID_EVERY.saturating_sub(Duration::from_secs(1));
        tokio::time::advance(short).await;
        assert_eq!(owed(&mut held), None, "within ten minutes nothing more");
        waits(&mut held, word(SENT, MOST + 2));
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(
            owed(&mut held),
            Some((MOST, 3)),
            "and ten minutes on, with one more set aside since"
        );
    }

    /// The most that wait at once, as the ruling names it.
    const MOST: usize = 4096;
}
