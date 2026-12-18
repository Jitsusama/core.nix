//! The messages held back from the other end: how long one stays
//! held, what a link keeps of each and judges it by, the sending of
//! those the other end can use now, and the keeping of the rest for
//! the next link.

use crate::link::messages::sent::got::Awaited;
use crate::link::messages::sent::have::REACH;
use crate::link::said_together::Kind;
use crate::link::tally::Counted;
use crate::link::usable::One;
use crate::link::{End, Here, Homed, There, millis, now, set_aside, usable};
use crate::store;
use crate::store::Store;
use crate::unanswered;
use serde_json::Value;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;
use tokio::time::Instant;

mod for_a_hold;

/// How long, by when it was sent, a message held back from the other end
/// stays held and kept for the next link: an hour, but for one held for
/// a machine a reach holds ([`HeldBy::Hold`]), which stays so for the
/// week a record reaches back. A worker's link holds
/// back nearly every message, about 25,000 a day on a busy machine, so a
/// week of them made a record of megabytes rewritten at every message,
/// and every first presence there judged them all again from disk. A
/// peer that comes there within the hour still gets its messages.
/// An answer stays held for the two hours a node counts a question
/// as waiting ([`unanswered::WITHIN_MS`]), and until the ten minutes
/// they end in have turned ([`ANSWERS_TURN`]), where the link may
/// send it after its sender ([`HeldBack::kept_for`]) and keeps who
/// that is ([`usable::Aim::may_follow`]): a session that comes to
/// live at the other end in those is sent what it answered, and so
/// isn't counted there as owing an answer it gave. Such a link is
/// one to a machine this end reached as a worker, and an answer is
/// some of what it holds, so it keeps that much more of each such
/// hour's lines.
pub(in crate::link) const HELD_FOR: Duration = Duration::from_secs(60 * 60);

/// The ten minutes, in milliseconds, at whose turn an answer held
/// past its hour is set aside: the folders keep what is held from
/// before the hour in a file written whole as it moves, at the turn
/// of each ten minutes (`TEN_MINUTES` in `src/store/held_back.rs`),
/// so answers set aside a minute apart would have every worker's
/// link write that file each minute. Set aside at those turns,
/// they leave it near when others come to it: a writing or two at
/// a turn, and none for them in the minutes between.
const ANSWERS_TURN: i64 = 10 * 60 * 1000;

/// What a link holds back from the other end, and what it let go or set
/// aside of that, kept for the next link ([`End::keep_held_back`]).
/// A node's links to its workers hold back nearly the same messages,
/// so each id here is the one copy every link on this thread that
/// keeps it shares ([`One`]), as is what each message names
/// ([`usable::Aim::held`]).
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
    held: BTreeMap<One<str>, HeldBy>,
    /// What the aims kept in `held` count for ([`usable::Aim::weight`]),
    /// never over [`MOST_KEPT_OF_HELD`].
    kept: usize,
    /// The messages held back and then let go on this link, which stay
    /// in the record kept for the next link until a Have there says the
    /// far end holds them, since one sent as this link drops may never
    /// have reached it.
    released: HashSet<One<str>>,
    /// The messages held back past [`HELD_FOR`], which this link judges
    /// no more, so each minute's catch-up neither reads them again nor
    /// holds them back again.
    pub(super) aged: HashSet<One<str>>,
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
    waited: VecDeque<One<str>>,
    /// How many that waited were set aside since then, those no
    /// longer among `waited` too.
    set_aside: usize,
    /// When the log last said how many wait, by the link's clock.
    waits_said: Option<Instant>,
    /// What is held for a machine a reach holds ([`HeldBy::Hold`]).
    for_a_hold: for_a_hold::Counts,
    /// The writing of the record a keep began away from the link's
    /// thread, until that keep has seen it end
    /// ([`End::keep_held_back`]).
    keeping: Option<tokio::task::JoinHandle<io::Result<()>>>,
    /// Whether an answer goes to the other end for its own sender's
    /// sake ([`usable::Lives::following`]), so one is held for as
    /// long as its question waits ([`HELD_FOR`]).
    follows: bool,
    /// Since when the link's first catch-up judges what was said,
    /// where that is further back than the link reaches
    /// ([`Self::kept_for`]), until that catch-up takes it.
    first_from: Option<i64>,
    /// The copies held back for the other end's word that it got
    /// each ([`got`]), of which no record is kept.
    ///
    /// [`got`]: crate::link::messages::sent::got
    pub(super) awaited: Awaited,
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
    /// is read as any ([`HeldBack::caught_up`]), but the first of a
    /// link that opens on a machine yet to say itself, which may yet
    /// say a reach that holds it (`End::opens_unheard`): that one
    /// leaves in hand as many as a hold may hold
    /// ([`HeldBack::leave_in_hand`]).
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
    /// Its file, as it is held for a machine a reach holds
    /// ([`HeldBack::hold_for_a_hold`]): read again with the minute
    /// alone, and set aside by no hour while it is held so.
    Hold,
}

impl HeldBack {
    /// What the last link kept as held back, `ids`, held back again.
    pub(in crate::link) fn of(ids: HashSet<String>) -> Self {
        Self {
            held: (ids.into_iter().map(|id| (One::of(id), HeldBy::Handed))).collect(),
            ..Self::default()
        }
    }

    /// What the last link to `machine` kept as held back, held back
    /// again ([`Self::of`]), on a link over which an answer goes
    /// after its sender, or doesn't, as `follows` says. Where it
    /// does and no link to `machine` ever stood, none kept anything
    /// and this link reaches back to nothing, so its first catch-up
    /// judges what was said in the two hours a node counts a
    /// question as waiting ([`unanswered::WITHIN_MS`]), reading
    /// each line of them, and takes of them only what names peers
    /// alone ([`usable::Aim::owed_from_before`]): a session
    /// carried to a machine made for it is sent what was said to
    /// it within the hour a line is held, and what it answered in
    /// those two. A line for a group or for nobody from before the
    /// link is never that machine's to hear, as nothing is from
    /// before the link to any other machine never linked: every
    /// session there would take talk it was never part of as new.
    /// A link that ends before that catch-up leaves the machine
    /// linked, so the link after reads no two hours: it names what
    /// its catch-up would have taken in the record it leaves
    /// ([`Self::hand_on`]), and the link after judges each as a
    /// word it is handed.
    pub(in crate::link) fn kept_for(store: &impl Store, machine: &str, follows: bool) -> Self {
        let kept = store.held_back(machine, now() - millis(REACH));
        let unlinked = follows && store.linked_until(machine).is_none();
        Self {
            follows,
            first_from: unlinked.then(|| now() - unanswered::WITHIN_MS),
            ..Self::of(kept.into_iter().collect())
        }
    }

    /// Since when the link's first catch-up judges what was said,
    /// where that is further back than the link reaches, taken so
    /// that no catch-up after it reads so far ([`Self::kept_for`]).
    pub(super) const fn take_first_from(&mut self) -> Option<i64> {
        self.first_from.take()
    }

    /// Holds the message `id` as one a link is handed
    /// ([`HeldBy::Handed`]), where it isn't held: one this link's
    /// first catch-up would have taken from before its reach, as the
    /// link ends before that catch-up, so the record it leaves names
    /// it for the link after.
    pub(super) fn hand_on(&mut self, id: String) {
        if let Entry::Vacant(unheld) = self.held.entry(One::of(id)) {
            unheld.insert(HeldBy::Handed);
            self.changed = true;
        }
    }

    /// Whether nothing is held back.
    pub(in crate::link) fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// Every message held back, each to be judged by its file at its
    /// next judging and not by what this link kept of it
    /// ([`HeldBy::Unread`]), as one the last link held is: what was
    /// kept of one says who it is aimed at, and of an answer who
    /// signed it, and not whose session said it, this machine's or
    /// another's.
    pub(super) fn read_again(&mut self) -> Vec<String> {
        for by in self.held.values_mut() {
            if matches!(by, HeldBy::Aim(_)) {
                *by = HeldBy::Unread;
            }
        }
        self.kept = 0;
        self.ids().map(str::to_owned).collect()
    }

    /// Whether the message `id` is held back.
    pub(in crate::link) fn holds(&self, id: &str) -> bool {
        self.held.contains_key(id)
    }

    /// Every message held back.
    pub(in crate::link) fn ids(&self) -> impl Iterator<Item = &str> {
        self.held.keys().map(|id| &**id)
    }

    /// Those held back that are judged again as a presence at the
    /// other end moves: all but those this link keeps nothing of
    /// ([`HeldBy::Whole`]) and those that wait on what a machine is
    /// known for ([`HeldBy::Waits`]), which wait for the minute.
    fn judged_at_a_move(&self) -> Vec<String> {
        (self.held.iter())
            .filter(|(_, by)| !matches!(by, HeldBy::Whole | HeldBy::Waits | HeldBy::Hold))
            .map(|(id, _)| (**id).to_owned())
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
            HeldBy::Unread | HeldBy::Handed | HeldBy::Whole | HeldBy::Waits | HeldBy::Hold => None,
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
                HeldBy::Aim(aim.held())
            }
            _ => HeldBy::Whole,
        };
        self.held.insert(One::of(id), by);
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
        if matches!(self.held.get(id.as_str()), Some(HeldBy::Waits)) {
            return;
        }
        let was = self.dropped(&id).is_some();
        let id = One::of(id);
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
    fn set_aside_as_waited(&mut self, id: One<str>) {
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
        self.awaited.let_go(id);
        self.changed |= self.dropped(id).is_some();
    }

    /// Holds the message `id` back no more, as it is sent, keeping
    /// that it was let go where it was held.
    pub(super) fn release(&mut self, id: &str) {
        if self.dropped(id).is_some() {
            self.released.insert(One::of(id));
        }
    }

    /// Takes the message `id` from those held, and answers with what
    /// it was held by, or nothing where it wasn't held.
    fn dropped(&mut self, id: &str) -> Option<HeldBy> {
        let by = self.held.remove(id);
        match &by {
            Some(HeldBy::Aim(aim)) => self.kept -= aim.weight(),
            Some(HeldBy::Waits) => self.waiting -= 1,
            Some(HeldBy::Hold) => self.for_a_hold.let_go(),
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
    /// judged ([`HeldBy::Handed`]) is set aside, and one held for a
    /// machine a reach holds ([`HeldBy::Hold`]) only where it wasn't
    /// sent since `since` either, past which no record names it: it
    /// stays held till then, for the record to name. An answer that
    /// may yet go after its sender is set aside only once sent
    /// before `held_since` by as long again as a question waits past
    /// that hour ([`HELD_FOR`]), and before the turn of the ten
    /// minutes that falls in ([`ANSWERS_TURN`]).
    fn age(&mut self, held_since: i64, since: i64, aside: &mut set_aside::Gathered) {
        let longer = unanswered::WITHIN_MS - millis(HELD_FOR);
        let turned = (held_since - longer).div_euclid(ANSWERS_TURN) * ANSWERS_TURN;
        let answers_since = if self.follows { turned } else { held_since };
        let past = |id: &str, by: &HeldBy| match by {
            HeldBy::Handed => false,
            HeldBy::Hold => !store::folders::sent_since(id, since),
            HeldBy::Aim(aim) if aim.may_follow() => !store::folders::sent_since(id, answers_since),
            _ => !store::folders::sent_since(id, held_since),
        };
        let aged: Vec<One<str>> = (self.held.iter())
            .filter(|(id, by)| past(id, by))
            .map(|(id, _)| id.clone())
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
        let waited: HashSet<One<str>> = std::mem::take(&mut self.waited).into_iter().collect();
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
        let ids = || self.ids().chain(self.released.iter().map(|id| &**id));
        (self.changed).then(|| ids().map(str::to_owned).collect())
    }
}

/// What the words an end keeps from `other` wait on, as `homed`
/// takes the two machines, for the log of `here`'s end.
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
            format!("{other} says it always reaches a network and {unanswered}")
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
    /// moved. Where a hold of the other machine began since this was
    /// last asked ([`Self::hold_began`]) and `moved` is set, which
    /// [`Self::retell`] sets then only where this end told the machine
    /// few before, each held is judged, and what is held then is kept
    /// at once; where it isn't set, or nothing is held, that
    /// beginning has nothing judged and nothing kept.
    pub(in crate::link) async fn send_held_back(
        &mut self,
        moved: bool,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let began = self.hold_began();
        if !moved || self.held_back.is_empty() {
            return Ok(());
        }
        self.held_back.judged = true;
        // The keep written as a hold begins would set aside, by its
        // hour, one this link keeps nothing of before a minute read
        // it and held it for the hold: so each held is judged then,
        // as at a lift.
        let held = if began {
            self.held_back.ids().map(str::to_owned).collect()
        } else {
            self.held_back.judged_at_a_move()
        };
        self.send_messages(held, writing, true).await?;
        if began {
            self.keep_held_back(false).await;
        }
        Ok(())
    }

    /// Keeps the messages held back from the other end for the next link
    /// to it, so one whose peer comes there later is still judged again
    /// once a link stands, while the mark stays the last word heard. One
    /// held past [`HELD_FOR`] is set aside here, judged no more on this
    /// link and left out of the record at its next writing, but for one
    /// held for a machine a reach holds, set aside only past the week
    /// ([`HeldBack::age`]), and an answer that may yet go after its
    /// sender, set aside past the two hours its question waits, at
    /// the turn of ten minutes. Those let go
    /// on this link are kept with them within the week, since the far end
    /// may not hold what was sent as the link dropped, however late in its
    /// hour it went; the next link takes each off once its Have says the
    /// far end holds it. The record is written only when what is held or
    /// let go moved, each minute, as the link ends and as a hold
    /// begins on it where what is held is judged then
    /// ([`Self::send_held_back`]), so a node killed
    /// outright loses at most a minute's holds. What was set aside
    /// while words waited on what a machine is known for is held again
    /// as the link ends ([`HeldBack::held_again_at_its_end`]), so only
    /// by an end that leaves in order: one killed outright keeps none
    /// of it, as none was kept before. How many wait is said at a
    /// keep. What keeps set aside
    /// is said in one line of all since the last ([`set_aside`]), by
    /// the first keep to set any aside, then once in ten minutes, and
    /// where the link is `ending`: a link that stands for hours
    /// judges little of it again, and nothing else says so. A keep's
    /// line is one in a minute of all the links of this end's node
    /// ([`Self::say_together`]); an ending link's is said. A link
    /// to a worker never linked before that ends before a catch-up
    /// of its own keeps what that catch-up would have taken
    /// ([`Self::hand_on_what_is_owed`]).
    ///
    /// The store lists its folders from the disk to say what is
    /// still held, so a link that stands has its record written
    /// away from the node's one thread, which the node's loop and
    /// every link share ([`Self::written_away`]); one that is
    /// `ending` writes it on that thread, once any writing a keep
    /// left going has ended.
    pub(in crate::link) async fn keep_held_back(&mut self, ending: bool) {
        if ending {
            self.hand_on_what_is_owed();
        }
        let since = now() - millis(REACH);
        (self.held_back).age(now() - millis(HELD_FOR), since, &mut self.aside);
        if ending {
            if let Some(line) = (self.aside).left(&self.other, HELD_FOR, now()) {
                said!("{line}");
            }
        } else {
            let (at, aside) = (Instant::now(), self.aside.count());
            if let Some(line) = (self.aside).owed(&self.other, HELD_FOR, now(), at) {
                self.say_together(Kind::SetAside, aside, line);
            }
        }
        self.say_what_a_hold_holds();
        if ending {
            self.say_what_is_let_go();
        } else {
            self.say_what_waits();
        }
        // A keep let go of amid its writing, as that of a link
        // taken over is, left it going: it is waited out, so no
        // older record lands on the one this writes. Waited where
        // it is kept and let go of only once it has ended, so one
        // let go of amid this wait leaves it for the next.
        if let Some(older) = self.held_back.keeping.as_mut() {
            let _ = older.await;
            self.held_back.keeping = None;
        }
        let Some(ids) = self.held_back.to_keep() else {
            return;
        };
        let kept = if ending {
            self.store.keep_held_back(&self.other, &ids, since)
        } else {
            self.written_away(ids, since).await
        };
        match kept {
            Ok(()) => self.held_back.changed = false,
            Err(error) => said!(
                "couldn't keep what was held back from {}: {error}",
                self.other
            ),
        }
    }

    /// Has the store keep `ids`, less any sent before `since`, as
    /// what is held back from the other end, on a thread that may
    /// block, and waits for it to end. The task is kept by the end
    /// while it runs and never let go of unwatched: a keep dropped
    /// here leaves it for the link's end to wait out. One that is
    /// lost wrote nothing that is known, so it is an error, and
    /// what is held back still counts as moved.
    async fn written_away(&mut self, ids: BTreeSet<String>, since: i64) -> io::Result<()> {
        let (store, other) = (self.store.clone(), self.other.clone());
        let writing =
            tokio::task::spawn_blocking(move || store.keep_held_back(&other, &ids, since));
        let writing = self.held_back.keeping.insert(writing);
        let written = writing
            .await
            .unwrap_or_else(|lost| Err(io::Error::other(lost)));
        self.held_back.keeping = None;
        written
    }
}

#[cfg(test)]
mod tests;
