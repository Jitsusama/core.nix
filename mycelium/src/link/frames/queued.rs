//! The other end's frames taken off the link and yet to be heard,
//! and the order they are heard in: how many are looked through and
//! heard ahead, what became of those held past their turn, and the
//! taking of the next.

use crate::facts::Machine;
use crate::link::frames::kinds::Frame;
use crate::link::frames::turns::{
    awaited, heard_ahead, passes_a_run, shares, shares_and_facts, stands_with_a_run,
};
use crate::link::{KEEP_EVERY, stubs};
use std::collections::{BTreeSet, VecDeque};
use std::io;
use tokio::sync::mpsc;

/// How many of the other end's frames waiting are looked through at
/// once, for newer facts and for frames that go ahead of shares, so a
/// long queue still lets the link's other work in between.
const FRAMES_LOOKED_THROUGH: usize = 1024;

/// How many frames a queue heard out keeps space for while it waits
/// for the next ([`pull`]). A link's start fills the queue to
/// [`FRAMES_LOOKED_THROUGH`], and a queue lets go of no space by
/// itself: a node with 41 links held 6.4 MiB in queues that stood
/// empty. Each of those links heard of about a dozen sessions, so
/// a word of each is taken without space being asked for anew.
const KEPT_HEARD_OUT: usize = 64;

/// How many frames in a row are heard ahead of a share or facts
/// waiting first, before that one is heard in its turn ([`pull`]).
pub(in crate::link) const HEARD_AHEAD_MOST: usize = 16;

/// The other end's frames taken off the link and yet to be heard, and
/// how many in a row were heard ahead of the first of them.
#[derive(Default)]
pub(in crate::link) struct Waiting {
    pub(in crate::link) frames: VecDeque<io::Result<Frame>>,
    /// How many frames were heard ahead of the share or facts waiting
    /// first since one of those was last heard, or none waited.
    pub(in crate::link) ahead: usize,
    /// What the hold for an ask or an answer in view cost them.
    pub(in crate::link) held: Held,
    /// Where among `frames` the facts stand that the frame last
    /// pulled was said after, where it is a word of a session taken
    /// ahead of them ([`facts_passed`]). It stands until the next
    /// pull, which takes it back before it waits.
    pub(in crate::link) passed: Option<usize>,
}

impl Waiting {
    /// The facts the frame last pulled was said after, where it is a
    /// word of a session heard ahead of them: what such a word is
    /// weighed by ([`stubs::links_said`]), as it would be were the
    /// two heard in the order they were said.
    pub(in crate::link) fn passed(&self) -> Option<&Machine> {
        match self.frames.get(self.passed?) {
            Some(Ok(Frame::Machine(said))) => Some(said),
            _ => None,
        }
    }

    /// The machines that the facts of the end `other` still waiting
    /// name as ones it links itself, each as an end that hears them
    /// keeps them ([`stubs::links_said`]): facts that name another
    /// machine lend none. A word of a session said after such facts
    /// was listed by them ahead of facts said before ([`facts_passed`]),
    /// so facts heard meanwhile take no row of a machine these name.
    /// Looked through whole at each facts heard, among the
    /// [`FRAMES_LOOKED_THROUGH`] a pull takes off the link.
    pub(in crate::link) fn links_waiting(&self, other: &str) -> BTreeSet<String> {
        let own = self.frames.iter().filter_map(|frame| match frame {
            Ok(Frame::Machine(said)) => stubs::links_said(other, said),
            _ => None,
        });
        own.flatten().collect()
    }
}

/// What became of the shares and facts held past their turn for an
/// ask or an answer in view ([`pull`]), since the link last said so.
/// Nothing counted a hold when it was written, so the most it lasts
/// ([`HELD_AHEAD_MOST`]) was a guess, and a share kept waiting by it
/// read as a quiet link (round council-20261207T100645905-000075,
/// F21): a hold that lasts its most is said, with those that ended
/// sooner, so the number can be sized by what a loaded link says.
#[derive(Default)]
pub(in crate::link) struct Held {
    /// The other end's machine, as the link says it, once it is known.
    pub(in crate::link) whose: Option<String>,
    /// How many were heard at the hold's most, one still in view.
    most: u64,
    /// How many were heard sooner, as the one they waited for was.
    sooner: u64,
    /// How many frames those heard sooner waited past their turns.
    waited: usize,
    /// When this was last said.
    said: Option<tokio::time::Instant>,
}

impl Held {
    /// Counts one heard with `ahead` frames heard ahead of it, at the
    /// hold's `most` or sooner; one heard in its turn was never held
    /// and isn't counted. One at the most is said, with all counted
    /// since the last said, a minute apart at the least: on a link
    /// where asks never leave the view every share ends so.
    fn ended(&mut self, ahead: usize, most: bool) {
        let past = ahead.saturating_sub(HEARD_AHEAD_MOST);
        if past == 0 {
            return;
        }
        if most {
            self.most += 1;
        } else {
            self.sooner += 1;
            self.waited += past;
        }
        if !most || self.said.is_some_and(|at| at.elapsed() < KEEP_EVERY) {
            return;
        }
        // The first such line counts from no line before it.
        let since = if self.said.is_some() {
            ", since this was last said"
        } else {
            ""
        };
        said!(
            "{} was held past its turn for an ask or an answer in view: {} of its shares \
             and facts waited out all {HELD_AHEAD_MOST} frames the hold lasts, and {} were \
             heard sooner, {} frames past their turns in all{since}",
            self.whose.as_deref().unwrap_or("the other end"),
            self.most,
            self.sooner,
            self.waited
        );
        (self.most, self.sooner, self.waited) = (0, 0, 0);
        self.said = Some(tokio::time::Instant::now());
    }
}

/// The other end's next frame, from `waiting` and what waits in `frames`,
/// taken as [`next_waiting`] takes it, or as [`next_unheard`] does
/// while that end is `unheard`: it has yet to say its machine, or
/// what it declares while what it asks is refused
/// ([`Homed::unheard`]), for the whole of a link whose other end
/// never declares. It is cancel safe, as `select!`
/// needs: nothing is taken from `frames` but in the wait for its next,
/// and what is taken is kept in `waiting` until it is pulled. A
/// queue heard out waits for that next with space for
/// [`KEPT_HEARD_OUT`] frames and lets the rest go.
///
/// Either takes a frame heard ahead before every share and fact
/// waiting, one frame a turn, so a share was heard only at a turn
/// where no such frame waited: an end that says of its sessions as
/// fast as a busy node gets round to its link was never heard to ask
/// for a file, nor to say what it holds, while its presence stayed
/// fresh and the link read as up. So once [`HEARD_AHEAD_MOST`] in a
/// row were heard ahead of the share or facts waiting first, that
/// one is heard in its turn, and the count begins again. What is
/// heard ahead then waits out one share for each sixteen of its
/// kind, where it waited out none.
///
/// But an ask or an answer ([`awaited`]) waits out fewer: someone
/// waits for it with a time to give up at, and it keeps its place
/// among what is heard ahead, so behind a hundred sessions' words it
/// would wait out a share for each sixteen of them. A share whose
/// turn came waits while one such is where hearing ahead reaches it
/// ([`awaited_ahead`]), and is heard as soon as that one was, or
/// once [`HELD_AHEAD_MOST`] were heard ahead of it in all: asks come
/// as often as sessions steer each other, so on a busy link one is
/// in view more often than not.
///
/// What an end says of a session, taken ahead of facts, leaves word
/// of which facts it passed ([`Waiting::passed`]) until the next
/// pull, so it is weighed by the machines they name and not by
/// those heard before ([`facts_passed`]). No frame's turn moves by
/// it.
///
/// [`Homed::unheard`]: crate::link::Homed::unheard
pub(in crate::link) async fn pull(
    waiting: &mut Waiting,
    frames: &mut mpsc::UnboundedReceiver<io::Result<Frame>>,
    unheard: bool,
) -> Option<io::Result<Frame>> {
    waiting.passed = None;
    let queued = &mut waiting.frames;
    if queued.is_empty() {
        queued.shrink_to(KEPT_HEARD_OUT);
        queued.push_back(frames.recv().await?);
    }
    while queued.len() < FRAMES_LOOKED_THROUGH
        && !queued.back().is_some_and(Result::is_err)
        && let Ok(frame) = frames.try_recv()
    {
        queued.push_back(frame);
    }
    let kind = if unheard { shares } else { shares_and_facts };
    let passed = |frame: &io::Result<Frame>| frame.as_ref().is_ok_and(kind);
    let waits = queued.front().is_some_and(passed);
    let due = waits && waiting.ahead >= HEARD_AHEAD_MOST;
    let in_view = due && awaited_ahead(queued, kind);
    let held = in_view && waiting.ahead < HELD_AHEAD_MOST;
    if due && !held {
        waiting.held.ended(waiting.ahead, in_view);
        waiting.ahead = 0;
        return if unheard {
            queued.pop_front()
        } else {
            taken_at(queued, 0)
        };
    }
    let next = if unheard {
        next_unheard(queued)
    } else {
        waiting.passed = facts_passed(queued);
        next_waiting(queued)
    };
    // The first waiting is passed only by what isn't of its kind.
    let ahead = waits && !next.as_ref().is_some_and(passed);
    if !ahead {
        // Heard with nothing left to hear ahead of it, so what it was
        // held for was heard.
        waiting.held.ended(waiting.ahead, false);
    }
    waiting.ahead = if ahead { waiting.ahead + 1 } else { 0 };
    next
}

/// Where in `queued` the facts stand that the frame [`next_waiting`]
/// takes next was said after, where that frame is what an end says
/// of a session, whole or as what moved of it, and is taken ahead
/// of them: the last facts before it, which are the ones heard
/// next where no share or handover stands between ([`taken_at`]).
/// Where one does, older facts are heard first and take no row of
/// a machine these name ([`Waiting::links_waiting`]). None where
/// it is taken in its turn, passes no facts, or is another kind of
/// frame.
///
/// A room says which machines it links in its facts and then who
/// lives on them, and a word of a session on one is weighed by the
/// machines its end said it links. Heard ahead of the facts that
/// first name its machine, it was weighed by those heard before
/// and let go: on 10 December 2026 the log at home said so 640
/// times in 36 minutes, and each session was in no list until its
/// room said it again. The order stays, since a steer and an
/// answer lean on it; the word is weighed by the facts it passed.
/// What moved of a session is made whole and weighed as its whole
/// word is ([`patch::Heard::whole`]), so it passes facts the same
/// way: left out, it was weighed by the links heard before and
/// took off the row the whole word had just listed.
///
/// [`patch::Heard::whole`]: crate::link::presence::told::patch::Heard::whole
fn facts_passed(queued: &VecDeque<io::Result<Frame>>) -> Option<usize> {
    let at = taken_ahead(queued, shares_and_facts);
    let of_a_session = matches!(
        queued.get(at),
        Some(Ok(Frame::Presence { .. } | Frame::Patch { .. }))
    );
    if !of_a_session {
        return None;
    }
    queued
        .range(..at)
        .rposition(|frame| matches!(frame, Ok(Frame::Machine(_))))
}

/// Whether an ask or an answer ([`awaited`]) waits among `queued`
/// where hearing ahead reaches it, as [`taken_ahead`] takes them:
/// behind nothing but what is `passed` and what is heard ahead
/// ([`heard_ahead`]), or past a run kept behind a share, where it
/// passes that run. One said after anything else that keeps its
/// place, or after a line that couldn't be read, is reached only
/// once the shares before that are heard.
fn awaited_ahead(queued: &VecDeque<io::Result<Frame>>, passed: fn(&Frame) -> bool) -> bool {
    let read = || queued.iter().map_while(|frame| frame.as_ref().ok());
    let kept = read().position(|frame| !passed(frame) && !heard_ahead(frame));
    let before = kept.unwrap_or(queued.len());
    if read().take(before).any(awaited) {
        return true;
    }
    let behind_a_share = read().take(before).any(shares);
    let a_run = read()
        .nth(before)
        .is_some_and(|frame| matches!(frame, Frame::Run { .. }));
    behind_a_share
        && a_run
        && read()
            .skip(before + 1)
            .filter(|frame| !passed(frame) && !stands_with_a_run(frame))
            .take_while(|frame| passes_a_run(frame))
            .any(awaited)
}

/// How many frames may be heard ahead of a share or facts whose
/// turn came and is held for an ask or an answer in view
/// ([`pull`]), the sixteen among them. Held for all that could be in
/// view ([`FRAMES_LOOKED_THROUGH`]), a share went once in a thousand
/// frames on a link where an ask was said in each thousand, which
/// sessions that steer each other do. At this an answer said behind
/// a thousand frames of presence waits out seven shares, where it
/// waited out sixty-two before any hold, and a share is heard once
/// in 128 frames at the least. The number is a guess between those
/// two, to be sized by what a loaded link says of its holds: how many
/// lasted this long and how many ended sooner ([`Held`]).
const HELD_AHEAD_MOST: usize = 128;

/// The next of the frames `queued` by an end that has yet to say its
/// machine: as [`next_waiting`] takes it, by the one list of what goes
/// ahead of shares ([`heard_ahead`]), but that nothing goes ahead of
/// facts. An end says its machine after its Have and before its
/// sessions, and what that machine declares decides how all it says
/// after is weighed ([`Homed::hears_a_worker`]). Its sessions and its
/// words went ahead of those facts wherever they were read in one
/// breath with them, so a lasting machine that linked a worker it
/// never made was heard as a worker until they were taken: a session
/// it relayed was dropped, and a steer was refused.
///
/// [`Homed::hears_a_worker`]: crate::link::Homed::hears_a_worker
pub(in crate::link) fn next_unheard(
    queued: &mut VecDeque<io::Result<Frame>>,
) -> Option<io::Result<Frame>> {
    let at = taken_ahead(queued, shares);
    queued.remove(at)
}

/// Where in `queued` the frame taken next stands: the first, or one
/// that goes ahead of what is said before it, all of which is `passed`,
/// the shares and where they are passed the facts, or is a run.
///
/// The first frame not `passed` is taken where it is [`heard_ahead`].
/// Where it is a run that waits behind a share, the first frame
/// after it that is neither `passed` nor [`stands_with_a_run`] is
/// taken where it [`passes_a_run`]. No frame further on is looked at,
/// so whatever else follows a run keeps the order it was said in with
/// all that does, and nothing passes a start, a carry, a handover, a
/// `Have`, a hello or a line that couldn't be read.
///
/// A run that waits behind no share is taken in its turn, the facts
/// before it with it: only a share is an act on the disk a run waits
/// out. Our council on #963 found one passed there too, where
/// nothing is gained, since hearing a run only hands it on: on a link
/// fallen behind it began only once nothing said after it was
/// waiting, and facts stand before nearly every run. One behind
/// shares may still wait out what is said after it, as those shares
/// do.
fn taken_ahead(queued: &VecDeque<io::Result<Frame>>, passed: fn(&Frame) -> bool) -> usize {
    let waits = |frame: &io::Result<Frame>| !frame.as_ref().is_ok_and(passed);
    let Some(first) = queued.iter().position(waits) else {
        return 0;
    };
    let Ok(frame) = &queued[first] else {
        return 0;
    };
    if heard_ahead(frame) {
        return first;
    }
    let behind_a_share = queued
        .iter()
        .take(first)
        .any(|before| matches!(before, Ok(Frame::Share(_))));
    if !behind_a_share || !matches!(frame, Frame::Run { .. }) {
        return 0;
    }
    let past_runs = queued
        .iter()
        .skip(first + 1)
        .position(|frame| waits(frame) && !frame.as_ref().is_ok_and(stands_with_a_run))
        .map(|past| first + 1 + past);
    match past_runs {
        Some(at) if queued[at].as_ref().is_ok_and(passes_a_run) => at,
        _ => 0,
    }
}

/// The next of the frames `queued`, in the order they came, but for two
/// things. A frame that waits only behind shares and facts goes ahead of
/// them, if it is [`heard_ahead`]: each share is an act on the disk, which
/// took seconds apiece on a machine at load 247 on 2026-11-26, and a
/// cloud machine pulling scratch said hundreds, so a start's answer and
/// the machine's sessions waited behind them for many minutes, and the
/// starts there were given up on although they ran. Facts are passed
/// too, since the other end says them every minute, so an answer would
/// otherwise wait behind every share said before the latest. Shares and
/// facts keep their order between them, and what is not heard ahead its
/// place behind them, each waiting out no more than
/// [`HEARD_AHEAD_MOST`] in a row and an ask or an answer in view
/// ([`pull`]); only the first frame that
/// is neither is looked at, so those keep the order they were said in
/// too, but that a
/// steer, what an end says of its sessions and its answers, and what
/// its link says by itself pass a run kept there ([`taken_ahead`]).
/// And where
/// facts are taken, the newest waiting before the next share or
/// handover are taken in their place and the older left out: facts are
/// said whole every time, so a link whose node fell behind, as one did
/// by 49 minutes on 2026-11-21, catches up on what its machine is now
/// rather than on what it was. Facts said after a share or a handover
/// wait for it, since what a machine declares decides which shares are
/// heard, and the handover lets the machine go once the shares before
/// it are.
pub(in crate::link) fn next_waiting(
    queued: &mut VecDeque<io::Result<Frame>>,
) -> Option<io::Result<Frame>> {
    let at = taken_ahead(queued, shares_and_facts);
    taken_at(queued, at)
}

/// The frame at `at` in `queued`, taken; where it is facts, the newest
/// waiting before the next share or handover in its place, the older
/// left out ([`next_waiting`]).
fn taken_at(queued: &mut VecDeque<io::Result<Frame>>, at: usize) -> Option<io::Result<Frame>> {
    let next = queued.remove(at)?;
    if !matches!(next, Ok(Frame::Machine(_))) {
        return Some(next);
    }
    let waited_on = queued
        .iter()
        .position(|frame| matches!(frame, Ok(Frame::Share(_) | Frame::HandedOver)))
        .unwrap_or(queued.len());
    let newest = queued
        .range(..waited_on)
        .rposition(|frame| matches!(frame, Ok(Frame::Machine(_))));
    let next = match newest {
        Some(newest) => queued.remove(newest).unwrap_or(next),
        None => next,
    };
    // The older facts before what is waited on go, and those after it
    // wait. Where the newest was taken, what is waited on moved up a
    // place, and it is no facts, so the bound needs no moving.
    let mut at = 0;
    queued.retain(|frame| {
        let kept = at >= waited_on || !matches!(frame, Ok(Frame::Machine(_)));
        at += 1;
        kept
    });
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::{FRAMES_LOOKED_THROUGH, HEARD_AHEAD_MOST, HELD_AHEAD_MOST, Held, Waiting, pull};
    use crate::link::KEEP_EVERY;
    use crate::link::frames::kinds::Frame;
    use tokio::sync::mpsc;

    // A link's start brings every session of its far end in one
    // breath, and the frames taken off it wait here to be heard. The
    // space made for them stayed after the last was heard: a node
    // with 41 links held 6.4 MiB in queues that stood empty.
    #[tokio::test]
    async fn a_queue_heard_out_lets_go_of_the_space_a_burst_took() {
        let (sender, mut frames) = mpsc::unbounded_channel();
        let ended = |nth: usize| Frame::Ended {
            session: format!("kestrel{nth}"),
        };
        for nth in 0..FRAMES_LOOKED_THROUGH {
            sender.send(Ok(ended(nth))).expect("sent");
        }
        let mut waiting = Waiting::default();
        for nth in 0..FRAMES_LOOKED_THROUGH {
            let pulled = pull(&mut waiting, &mut frames, false).await;
            assert!(
                pulled.is_some_and(|frame| frame.is_ok()),
                "the burst is heard whole: none came at pull {nth}"
            );
        }
        assert!(
            waiting.frames.is_empty(),
            "the burst is heard out: {} wait",
            waiting.frames.len()
        );

        // One more comes to a queue heard out.
        sender.send(Ok(ended(FRAMES_LOOKED_THROUGH))).expect("sent");
        let last = pull(&mut waiting, &mut frames, false).await;

        assert_eq!(
            last.expect("a frame").expect("read"),
            ended(FRAMES_LOOKED_THROUGH),
            "the one that came after is heard"
        );
        assert!(
            waiting.frames.capacity() < FRAMES_LOOKED_THROUGH / 4,
            "a queue heard out keeps space for {} frames, as many as the burst",
            waiting.frames.capacity()
        );
    }

    // No line is said before a link's first, so its first line of the
    // shares and facts held past their turns counts from none.
    #[tokio::test(start_paused = true)]
    async fn a_links_first_line_of_what_was_held_past_its_turn_names_no_line_before_it() {
        let before = crate::lines::said().len();
        let mut held = Held::default();
        // One heard sooner says no line, and is none before the first.
        held.ended(HEARD_AHEAD_MOST + 3, false);
        held.ended(HELD_AHEAD_MOST, true);
        // The clock is paused: the minute between two such lines
        // passes at once, and nothing else runs meanwhile.
        tokio::time::advance(KEEP_EVERY).await;
        held.ended(HELD_AHEAD_MOST, true);

        let said: Vec<String> = (crate::lines::said().into_iter().skip(before))
            .filter(|line| line.contains("was held past its turn"))
            .collect();
        assert_eq!(
            said.len(),
            2,
            "one line a hold that lasted its most: {said:?}"
        );
        let ends = |nth: usize, end: &str| said.get(nth).is_some_and(|line| line.ends_with(end));
        assert!(
            ends(
                0,
                "and 1 were heard sooner, 3 frames past their turns in all"
            ),
            "the first line counts from no line before it: {said:?}"
        );
        assert!(
            ends(
                1,
                "and 0 were heard sooner, 0 frames past their turns in all, \
                 since this was last said"
            ),
            "a line after the first counts from it: {said:?}"
        );
    }
}
