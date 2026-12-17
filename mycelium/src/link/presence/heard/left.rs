//! The ends a link still held as it ended: the handing of them to
//! the one watch a machine has, which outlives its links, and that
//! watch's looks until each is carried out, taken back or given up.
//! The same watch lets go each message a link left waiting as its
//! time comes, and the time a leaving link marks its machine's
//! sessions out of reach by is made here.

use crate::link::presence::heard::ended::{PRESENTS_WITHIN, RETURN_WATCHED, Why};
use crate::link::presence::heard::unkept::looks_after;
use crate::link::{End, LOOK_EVERY, now, waiting};
use crate::store;
use crate::store::Store;
use std::collections::{BTreeSet, HashMap};

/// Settles what the links with `machine`, a worker, left as they
/// ended, one watch for them all ([`End::watch_left`]): the ends they
/// held ([`End::leave_held`]), each carried out as its time comes,
/// so an end outlives the link that held it, and the messages they
/// kept for the next link ([`End::leave_waiting`]), each let go as
/// its own time comes where no link took it up. What a link leaves
/// while this runs is handed to it, taken up within a look, and it
/// is over once it holds nothing and nothing was handed; so a machine
/// has one of these however many of its links ended, where one a
/// link each read the same store at every look.
///
/// An end whose session has said its presence again by its time, or
/// that a link carried out, is settled already: the store keeps it
/// without the mark it read as its link ended, or not at all. One
/// handed again for a session held already is taken up as that end
/// or in its place ([`Left::take_up`]). A link's
/// claim on the machine is taken for the moment each is let go, which
/// a link opening then waits out. While a link with the machine
/// stands, the rest are left to it, since its Have holds again each
/// session it doesn't name, and are looked at again each
/// [`LOOK_EVERY`], reading nothing; so an end is carried out at the
/// first moment past its time that no link with its machine stands,
/// where no link held it its whole time. Those let go are said in
/// one line as they go, since no link stands to remember them for
/// their return ([`End::returned`]). One the store can't let go is
/// tried again ever less often, as a link tries its own
/// ([`End::end_one`]), and named the first time it is refused.
/// Where the store refuses the machine's claim none is tried, the
/// claim is asked for again a look on, and that is said at the
/// first of a run of refusals.
/// It runs with the node: one that stops leaves these as any session
/// of a machine out of reach, for the worker's next Have.
/// [`RETURN_WATCHED`] after its link ended it gives up on each end
/// that still stands as that link left it, saying which: a link
/// stood at each look since, or the store let none go. `here` is
/// this machine, in whose node's name the sayer of a message let
/// go is told.
async fn settle_left<S: Store>(store: S, here: String, machine: String) {
    let mut held: Vec<Left> = Vec::new();
    // When each message that waited is let go, each time once.
    let mut lapses: BTreeSet<tokio::time::Instant> = BTreeSet::new();
    // No look at the ends before this, a look on from the last.
    let mut looks_from = tokio::time::Instant::now();
    let mut claim_refused = false;
    loop {
        let holds = !(held.is_empty() && lapses.is_empty());
        let Some(handed) = store.left_to_watch(&machine, holds) else {
            return;
        };
        for ended in handed.ended {
            Left::take_up(&mut held, ended);
        }
        lapses.extend((handed.waited.into_iter()).map(|came| came + waiting::WAITS_FOR));
        let now = tokio::time::Instant::now();
        if lapses.first().is_some_and(|lapse| *lapse <= now) {
            lapses.retain(|lapse| *lapse > now);
            waiting::let_go_lapsed(&store, &here, &machine);
        }
        // Every end whose time has come is looked at in the one look,
        // and no look begins within a look of the last one's end, so
        // the machine's claim is asked for once a look however far
        // apart the ends fell due, and a store slower than a look is
        // never asked back to back. An end is carried out within a
        // look of its time, or of when its link handed it where that
        // came later: nothing wakes this as a link hands it more.
        if now >= looks_from && held.iter().any(|left| left.next() <= now) {
            let (due, later): (Vec<_>, Vec<_>) =
                (held.into_iter()).partition(|left| left.next() <= now);
            let settled = look_at_left(&store, &machine, due, now).await;
            claim_refused = settled.said(&machine, claim_refused);
            held = later;
            held.extend(settled.left);
            looks_from = tokio::time::Instant::now() + LOOK_EVERY;
        }
        let now = tokio::time::Instant::now();
        let next = (held.iter().map(|left| left.next().max(looks_from)))
            .chain(lapses.first().copied())
            .min();
        // No later than a look on, so what a link hands meanwhile is
        // taken up then; with nothing held, at once, to end or go on.
        if let Some(next) = next {
            tokio::time::sleep_until(next.min(now + LOOK_EVERY)).await;
        }
    }
}

/// Looks at `due`, the ends links with `machine` left whose time has
/// come as of `now`, off the thread the links share
/// ([`let_go_left`]).
async fn look_at_left<S: Store>(
    store: &S,
    machine: &str,
    due: Vec<Left>,
    now: tokio::time::Instant,
) -> Settled {
    let tried = sessions_said(&due);
    let (reading, of) = (store.clone(), machine.to_owned());
    let settled = tokio::task::spawn_blocking(move || let_go_left(&reading, &of, due, now));
    settled.await.unwrap_or_else(|error| {
        said!(
            "lost track of the sessions {machine} said ended before its link did, \
             which its next link's Have settles: {error}: {tried}"
        );
        Settled::default()
    })
}

/// The sessions of `left`, as a line names them.
fn sessions_said(left: &[Left]) -> String {
    let sessions: Vec<&str> = left.iter().map(|left| left.session.as_str()).collect();
    crate::declared::controls_escaped(&sessions.join(", "))
}

/// An end a link held as it ended ([`End::watch_left`]).
struct Left {
    /// The session it is of.
    session: String,
    /// When it is carried out, or next tried.
    due: tokio::time::Instant,
    /// When its session went out of reach as the link ended, as the
    /// store marks it until its presence is kept again.
    mark: i64,
    /// How many times the store has refused to let it go.
    tries: u32,
    /// When it is given up, [`RETURN_WATCHED`] after its link ended.
    gives_up: tokio::time::Instant,
}

impl Left {
    /// The end `ended`, as its link handed it, not yet tried.
    fn of(ended: store::Ended) -> Self {
        Self {
            session: ended.session,
            due: ended.due,
            mark: ended.mark,
            tries: 0,
            gives_up: ended.link_ended + RETURN_WATCHED,
        }
    }

    /// Takes up `ended` among `held`. One held already for its
    /// session, with the mark it reads, is the same end, which a
    /// later link held again from its Have: it stays due as it first
    /// was, since an end is counted from the worker's word whatever
    /// links come, and is given up by the later link's time. One
    /// held with another mark is an end the session has returned
    /// from since, so the newer takes its place.
    fn take_up(held: &mut Vec<Self>, ended: store::Ended) {
        let new = Self::of(ended);
        match held.iter_mut().find(|left| left.session == new.session) {
            Some(same) if same.mark == new.mark => {
                same.due = same.due.min(new.due);
                same.gives_up = same.gives_up.max(new.gives_up);
            }
            Some(older) => *older = new,
            None => held.push(new),
        }
    }

    /// When it is next looked at: as it is due, or as it is given up.
    fn next(&self) -> tokio::time::Instant {
        self.due.min(self.gives_up)
    }
}

/// What a look at the ends links left came to ([`let_go_left`]).
#[derive(Default)]
struct Settled {
    /// Those still to settle, each with when it is next looked at.
    left: Vec<Left>,
    /// The sessions let go.
    gone: Vec<String>,
    /// The sessions given up, which still stand as their link left
    /// them.
    given_up: Vec<String>,
    /// The sessions the store refused to let go at this look that
    /// it hadn't refused before.
    refused: Vec<String>,
    /// Why it refused the first of those.
    why: String,
    /// Why the store refused the machine's claim, where it did, so
    /// none was tried.
    claim_refused: Option<String>,
}

impl Settled {
    /// Says what the look came to for `machine`'s sessions, and
    /// whether the store refused the machine's claim, having
    /// `refused` it at the look before. A refusal to let an end go is
    /// said the first time that end meets one, since one watch holds
    /// the ends of many links and one end's trouble is not
    /// another's: those first refused at one look are named in one
    /// line, with why the first was. A refusal of the claim is said
    /// in its own words, at the first of a run of them, since the
    /// claim is asked for again at each look and no end is tried.
    fn said(&self, machine: &str, refused: bool) -> bool {
        if !self.gone.is_empty() {
            said!(
                "let go of {} sessions {machine} said ended before its link did, as their \
                 time came with no link with it standing: {}",
                self.gone.len(),
                crate::declared::controls_escaped(&self.gone.join(", "))
            );
        }
        if !self.refused.is_empty() {
            said!(
                "couldn't let go of {}, which {machine} said ended before its link did, so \
                 each is tried again, ever less often: {}",
                crate::declared::controls_escaped(&self.refused.join(", ")),
                self.why
            );
        }
        if let Some(error) = self.claim_refused.as_ref().filter(|_| !refused) {
            said!(
                "couldn't take {machine}'s claim to let go of the sessions it said ended \
                 before its link did, so none is tried and it is asked for again at each \
                 look: {error}"
            );
        }
        if !self.given_up.is_empty() {
            said!(
                "gave up letting go of {} sessions {machine} said ended before its \
                 link did, with a link standing or the store refusing at each look \
                 since, which its next link's Have settles: {}",
                self.given_up.len(),
                crate::declared::controls_escaped(&self.given_up.join(", "))
            );
        }
        self.claim_refused.is_some()
    }
}

/// When a link leaves, as [`now`] but never the same millisecond
/// twice in one node, so the mark a session out of reach reads tells
/// one link's leaving from the next ([`End::watch_left`]). It leads
/// the clock, then, by a millisecond for each link that left in one
/// already said, until the clock passes it: a link let in inside that
/// lead after its machine's drop is let in just past the drop where
/// that is less than a keep ahead, so it reads as standing
/// ([`past_each_drop`]).
///
/// [`past_each_drop`]: crate::link::leaving::past_each_drop
pub(in crate::link) fn left_now() -> i64 {
    static LAST: std::sync::Mutex<i64> = std::sync::Mutex::new(i64::MIN);
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    *last = now().max(last.saturating_add(1));
    *last
}

/// Lets go of each of `sessions` that still stands out of reach
/// through `machine` as its link left it, where no link with it
/// stands ([`settle_left`]), as of `now`. While one stands, or the
/// store refuses the machine's claim, none is tried: nothing is
/// read and each is looked at again a look on, unless one of them is
/// given up at this look: which still stand so is then read, to say
/// those given up and no other.
fn let_go_left<S: Store>(
    store: &S,
    machine: &str,
    sessions: Vec<Left>,
    now: tokio::time::Instant,
) -> Settled {
    let again = |left: Left, looks: u32| Left {
        due: now + LOOK_EVERY * looks,
        ..left
    };
    let over = |left: &Left| left.gives_up <= now;
    let mut settled = Settled::default();
    // A link holds its machine's claim for as long as it runs.
    let claim = store.claim(machine).unwrap_or_else(|error| {
        settled.claim_refused = Some(error.to_string());
        None
    });
    if claim.is_none() && !sessions.iter().any(over) {
        settled.left = (sessions.into_iter()).map(|left| again(left, 1)).collect();
        return settled;
    }
    let marks: HashMap<String, i64> = (store.presences().into_iter())
        .filter(|presence| presence.elsewhere.as_deref() == Some(machine))
        .filter_map(|presence| Some((presence.session, presence.unreachable_since?)))
        .collect();
    for left in sessions {
        if marks.get(&left.session) != Some(&left.mark) {
            continue;
        }
        let last = over(&left);
        if claim.is_none() {
            // A link stands, which holds it again from its Have, or
            // the claim was refused.
            if last {
                settled.given_up.push(left.session);
            } else {
                settled.left.push(again(left, 1));
            }
            continue;
        }
        match store.remove_presence(&left.session, machine) {
            Ok(()) => settled.gone.push(left.session),
            Err(error) => {
                if left.tries == 0 {
                    if settled.refused.is_empty() {
                        settled.why = error.to_string();
                    }
                    settled.refused.push(left.session.clone());
                }
                if last {
                    settled.given_up.push(left.session);
                } else {
                    let tries = left.tries.saturating_add(1);
                    (settled.left).push(again(Left { tries, ..left }, looks_after(tries)));
                }
            }
        }
    }
    settled
}

impl<S: Store> End<S> {
    /// Says which ends are held as the link ends, and gives them, each
    /// with when it is due, for a watch that outlives the link
    /// ([`Self::watch_left`]). Carried out here, a worker's node
    /// replaced as it runs would lose every session it had said ended
    /// a moment before; forgotten here, a worker that never links
    /// again would keep each for good. An end that holds no end
    /// the other says ([`Self::holds_ends`]) gives none: what it
    /// holds is of a node that answered again, the link's ending
    /// marks each such session out of reach as any, and the next
    /// link's Have says which live, as it does of every session
    /// there.
    pub(in crate::link) fn leave_held(&mut self) -> Vec<(String, tokio::time::Instant)> {
        let ending = std::mem::take(&mut self.ending);
        // Those held for their presence are settled no further on
        // this link, so the one line of each kind says how many here.
        let handed = |why| ending.values().filter(|held| held.why == why).count();
        let (unnamed, back) = (handed(Why::Unnamed), handed(Why::Back));
        let watched = self.holds_ends();
        let unwatched: Vec<&str> = (ending.iter())
            .filter(|(_, held)| !watched && held.why == Why::Back)
            .map(|(session, _)| session.as_str())
            .collect();
        let unwatched = crate::declared::controls_escaped(&unwatched.join(", "));
        let held: Vec<(String, tokio::time::Instant)> = (ending.into_iter())
            .filter(|_| watched)
            .map(|(session, held)| (session, held.came + held.held_for()))
            .collect();
        self.held_fared(Why::Unnamed, Some(unnamed));
        self.held_fared(Why::Back, Some(back));
        if !watched && back > 0 {
            said!(
                "the link with {other} ended inside the {within} s its node's answer gave \
                 {back} of its sessions to say their presence, so no end of one is held \
                 past the link and each stays out of reach until a link with {other} says \
                 which live: {unwatched}",
                other = self.other,
                within = PRESENTS_WITHIN.as_secs()
            );
        }
        if held.is_empty() {
            return held;
        }
        let sessions: Vec<&str> = held.iter().map(|(session, _)| session.as_str()).collect();
        said!(
            "the link with {} ended holding the end of {} of its sessions, each carried \
             out as its time comes unless it has said its presence again or a link with \
             {} stands then: {}",
            self.other,
            held.len(),
            self.other,
            crate::declared::controls_escaped(&sessions.join(", "))
        );
        held
    }

    /// Hands the ends `held` as the link ended, and when each message
    /// it left `waited` came, to the one watch its machine has, which
    /// outlives the link ([`settle_left`]), and starts that watch
    /// where none runs. It is handed once the link has marked its
    /// machine's sessions out of reach ([`Self::leave`]): each end goes
    /// with the mark its session then reads, which stands until the
    /// session's presence is kept again, so the watch can tell one
    /// that returned over a later link, and went out of reach again
    /// as that link dropped, from one that never did. One the store
    /// couldn't mark reads as returned, and is left to the worker's
    /// next Have. One a later link's Have named as living, whose
    /// presence that link never kept, reads as one that never
    /// returned.
    pub(in crate::link) fn watch_left(
        &self,
        held: Vec<(String, tokio::time::Instant)>,
        waited: Vec<tokio::time::Instant>,
    ) {
        let mut ended = Vec::new();
        if !held.is_empty() {
            let link_ended = tokio::time::Instant::now();
            let marks: HashMap<String, i64> = (self.store.presences().into_iter())
                .filter(|presence| presence.elsewhere.as_deref() == Some(self.other.as_str()))
                .filter_map(|presence| Some((presence.session, presence.unreachable_since?)))
                .collect();
            ended.extend(held.into_iter().filter_map(|(session, due)| {
                let mark = *marks.get(&session)?;
                Some(store::Ended {
                    session,
                    due,
                    mark,
                    link_ended,
                })
            }));
        }
        let leavings = store::Leavings { ended, waited };
        if leavings.is_empty() || !self.store.hand_left(&self.other, leavings) {
            return;
        }
        drop(tokio::spawn(settle_left(
            self.store.clone(),
            self.here.clone(),
            self.other.clone(),
        )));
    }
}
