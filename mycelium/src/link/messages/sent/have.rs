//! What an end says it has as a link opens, and what it takes of
//! the other end's: how far back a link reaches for messages, how
//! many ids a Have's line holds and which are named when not all
//! fit, and the taking of the Have the other end said.

use crate::link::presence::heard::few::Earlier;
use crate::link::tally::Counted;
use crate::link::{End, millis, now};
use crate::store;
use crate::store::Store;
use crate::wire::Fare;
use std::collections::HashSet;
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;

/// How far back a link reaches for messages at most: the mesh's own week,
/// so a link never hands back a message the other end has already let go.
pub(in crate::link) const REACH: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The most a `Have` names of messages, in the bytes their ids take
/// in its line, which is longer by the living sessions it names
/// ([`LIVING_LARGEST`]) and the little that wraps them: over a million
/// ids as the mesh writes them. The newest that fit are named and the
/// oldest left
/// ([`newest_that_fit`]), so the line no longer grows with all a
/// machine holds. It is set high, since each message left unnamed is
/// one the other end sends again whole where it holds it. A line of
/// that length has to cross inside [`SILENT_AFTER`], as every line
/// does, which is some 270 KiB a second, or 320 where the living
/// sessions are at their most too: a slower link to a machine that
/// holds as much doesn't open, as it didn't before there was a most.
///
/// [`SILENT_AFTER`]: crate::link::SILENT_AFTER
pub(in crate::link) const HAVE_LARGEST: usize = 48 << 20;

/// The most a `Have` names of the sessions living on its machine, in
/// the bytes their ids take in its line, counted as a message's are
/// ([`taken_in_a_have`]): over 200,000 ids of 36 bytes, which is more
/// than a machine runs, so it is a ceiling over the line and nothing
/// a machine works by. With [`HAVE_LARGEST`] and what wraps the two,
/// a `Have`'s line is under 57 MiB.
///
/// One left unnamed is, to the other end, one that ended, until a
/// presence of it says otherwise: what an earlier link kept of it
/// there is let go with its leases and written among the gone, or
/// has its end held [`PRESENTS_WITHIN`] where the other end is a worker's
/// home node, and is kept anew as the presence comes. So the
/// shortest ids are the ones named, each as long as it is counted,
/// and of ids as long the first ([`shortest_that_fit`]): no fewer
/// could be left, and an id, which is whatever a presence's file
/// says, leaves out no session but its own and ones with ids as long
/// or longer. The presences of those left are the first this end
/// sends of those it tells the other of ([`End::told_first`]), in
/// the order they would have been named, where they would else have
/// waited their turn among every session's. The other end takes a
/// presence only once it has written its own catch-up to the `Have`,
/// so one left unnamed is ended there that long at the least, and
/// while it is, a lease it holds is free there for another session
/// to take. A worker's home node, which holds back a message for a
/// session it counts as gone, counts one left unnamed so until its
/// presence comes: a message for it over an hour old, held back
/// across a minute's keep that falls in that wait, is set aside and
/// not sent on this link or the next. A worker's end that tells
/// another worker few of its sessions ([`End::fewer`]) sends a
/// presence only of those, and says the rest ended, as it does of
/// any it leaves out; one that has yet to hear what the other end is
/// tells it few too, and those left keep their place until it tells
/// of them.
///
/// [`PRESENTS_WITHIN`]: crate::link::presence::heard::ended::PRESENTS_WITHIN
pub(in crate::link) const LIVING_LARGEST: usize = 8 << 20;

/// How far back a link to `machine` reaches for messages, in milliseconds
/// since the epoch: to when this end last heard `machine` over a link
/// ([`Hearing::linked_until`]), earlier by as long as a far end's line is
/// noted ([`store::NOTED_WITHIN`]), and never past the mesh's week. So far
/// back for what was in flight when it was last heard and for a line this
/// end kept late, by another machine, while no link stood: a line young
/// enough for its sender to be told of is then one this link sends or one
/// the other end's `Have` names, never one neither end spoke of.
/// A machine never linked has no mark yet as this is read, so its first
/// link reaches back to nothing: every session hearing a week of talk it
/// was never part of would take it as new. The link after it reaches from
/// the first one's mark, so up to ten minutes of what was said before the
/// machines were first linked crosses then. The first catch-up of the
/// first link to a worker this end reached judges further back than this,
/// what names peers alone ([`HeldBack::kept_for`]).
///
/// [`Hearing::linked_until`]: crate::link::Hearing::linked_until
/// [`HeldBack::kept_for`]: crate::link::messages::sent::held_back::HeldBack::kept_for
pub(in crate::link) fn reach_start(store: &impl Store, machine: &str) -> i64 {
    let now = now();
    let week = now.saturating_sub(millis(REACH));
    store
        .linked_until(machine)
        .map_or(now, |until| until.saturating_sub(store::NOTED_WITHIN))
        .max(week)
}

/// The newest of `ids` that fit `most` bytes of a `Have`'s line, by
/// when each says it was sent, how many older are left out, and how
/// many were taken as the oldest for a stamp ahead of `now`; all of
/// them, as they came, where they fit. The newest are taken until one
/// doesn't fit, so each named is newer than every one left, or of its
/// millisecond and before it as they came. One whose id says it was
/// sent more than [`store::NOTED_WITHIN`] after `now` is taken as sent
/// long ago, as one that says no time is: an id is whatever an end
/// said, and one stamped far ahead would else hold a newer one's
/// place for good. Up to that far ahead it is the newest still, since
/// two machines' clocks read a little apart.
pub(in crate::link) fn newest_that_fit(
    mut ids: Vec<String>,
    most: usize,
    now: i64,
) -> (Vec<String>, usize, usize) {
    let all = ids
        .iter()
        .fold(0_usize, |sum, id| sum.saturating_add(taken_in_a_have(id)));
    if all <= most {
        return (ids, 0, 0);
    }
    let ahead = now.saturating_add(store::NOTED_WITHIN);
    let sent = |id: &String| store::folders::sent_at(id);
    let stamped_ahead = ids
        .iter()
        .filter(|id| sent(id).is_some_and(|at| at > ahead))
        .count();
    ids.sort_by_cached_key(|id| std::cmp::Reverse(sent(id).filter(|at| *at <= ahead)));
    let (ids, left) = first_that_fit(ids, most);
    (ids, left, stamped_ahead)
}

/// The first of `ids`, as they come, that fit `most` bytes of a
/// `Have`'s line ([`taken_in_a_have`]), and how many are left out:
/// they are taken until one doesn't fit, so none is named past one
/// that isn't.
fn first_that_fit(mut ids: Vec<String>, most: usize) -> (Vec<String>, usize) {
    let mut room = most;
    let fit = ids
        .iter()
        .take_while(|id| {
            let takes = taken_in_a_have(id);
            let fits = takes <= room;
            if fits {
                room -= takes;
            }
            fits
        })
        .count();
    let left = ids.len() - fit;
    ids.truncate(fit);
    (ids, left)
}

/// Those of `ids`, which come in their order, that fit `most` bytes
/// of a `Have`'s line ([`taken_in_a_have`]), and those left out, each
/// still in that order. The shortest are taken first, and of ids as
/// long the first, until one doesn't fit, which none after it then
/// does: so as many are named as could be, and an id too long to fit
/// leaves out only itself, where taken in their order until one
/// didn't fit, as a message's are, it left out every session after
/// it at every opening.
pub(in crate::link) fn shortest_that_fit(
    ids: Vec<String>,
    most: usize,
) -> (Vec<String>, Vec<String>) {
    let takes: Vec<usize> = ids.iter().map(|id| taken_in_a_have(id)).collect();
    let mut shortest_first: Vec<usize> = (0..ids.len()).collect();
    shortest_first.sort_by_key(|at| takes[*at]);
    let mut room = most;
    let mut fits = vec![false; ids.len()];
    for at in shortest_first {
        if takes[at] > room {
            break;
        }
        room -= takes[at];
        fits[at] = true;
    }
    let (named, left): (Vec<_>, Vec<_>) = ids.into_iter().zip(fits).partition(|(_, fits)| *fits);
    let ids = |of: Vec<(String, bool)>| of.into_iter().map(|(id, _)| id).collect();
    (ids(named), ids(left))
}

/// The most bytes `id` could take in a `Have`'s line, its quotes and
/// comma with it: six a byte where any of it is written escaped.
pub(in crate::link) fn taken_in_a_have(id: &str) -> usize {
    let escaped = |byte: u8| byte < 0x20 || byte == b'"' || byte == b'\\';
    let each = if id.bytes().any(escaped) { 6 } else { 1 };
    id.len().saturating_mul(each).saturating_add(3)
}

impl<S: Store> End<S> {
    /// Takes what the other end has: the `messages` it holds and the
    /// sessions `living` there, where it names them. What an earlier
    /// link to that machine left out of reach is settled now: those
    /// still living come again as presences, and the rest have ended.
    /// An end that names none can't say, so all go, and the living come
    /// again. A worker's at its home node go only after a while, as one
    /// it said had ended does, and what its living sessions said before
    /// they were reached by still counts ([`Self::spoke_before`]).
    pub(in crate::link) async fn take_have(
        &mut self,
        messages: Vec<String>,
        living: Option<Vec<String>>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let living: HashSet<String> = living.into_iter().flatten().collect();
        self.earlier = Earlier::Counted;
        if self.holds_ends() {
            self.hold_unnamed(&living);
        } else {
            self.let_go_unnamed(&living);
        }
        if self.hears_a_worker() {
            self.spoke_before(&living);
        }
        for id in &messages {
            self.store.note_far_has(&self.other, id, false);
            self.fared(id, Fare::There);
        }
        self.has.extend(messages);
        // Where its hello already said it made this machine, what the
        // last link held back is judged, and counted for the log,
        // before the catch-up sends it uncounted. What this `Have`
        // names of it is held there, and not counted.
        self.send_its_own_held(false, writing).await?;
        self.catch_up(writing).await
    }
}
