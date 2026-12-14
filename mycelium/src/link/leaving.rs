//! How an end leaves: the marks it lays for its link and its machine
//! as the link ends, and who owes them where a newer link takes the
//! link over.
//!
//! A link a newer one takes over ([`takeover`]) hands its machine on:
//! the newer link carries it within the second, so the older one's
//! leaving is no drop. Until 12 December 2026 it laid a drop's marks
//! all the same, and the newer link took them off as it was let in.
//! So each takeover read for its second as a machine gone: its
//! sessions out of reach, its record unready, and one more drop
//! counted against its link. A link to a room in a cloud ends with
//! the tunnel under it, at that tunnel's twelfth hour, and is to
//! move to a fresh one before then by a takeover: each such move
//! would have shown the person a room lost.
//!
//! Such a link lays none of them now, where the newer link asked
//! within [`ASKED_WITHIN`] of its leaving and a link holds the
//! machine's claim [`TAKEN_UP_WITHIN`] after the older let it go
//! ([`End::taken_up`]). The newer link owes them instead, from
//! before it asks until its own end is made ([`Owed`]): one that
//! fails in between lays them as it goes, where no link holds the
//! machine's claim and the machine still reads as linked. A newer
//! link that asked and is gone takes no claim up, so the older one
//! marks its own drop, a second late. The sessions the record names
//! stay in reach through a takeover; what the machine's node alone
//! said is dropped as after a drop, since the newer link may be
//! another run's ([`store::taken_over`]).
//!
//! What stays unmarked: a newer link killed outright once it holds
//! the claim, as any link killed outright marks nothing, and one
//! that ends where the claim can't be asked for. Both are ended by
//! the next link let in, or by the node's next start.
//!
//! A drop is marked no earlier than its link was let in, where that
//! is less than a keep ahead of it ([`store::mark_dropped`]), and a
//! link is let in at the millisecond past its machine's last drop
//! where that millisecond is less than a keep ahead of the clock
//! ([`past_each_drop`]): a link let in after the clock was set back
//! behind its machine's last drop, the millisecond past that drop
//! less than a keep ahead, reads as standing while it does, and as
//! dropped once it has.

use std::io;
use std::time::Duration;

use super::successor::Told;
use super::takeover::{self, Name, TAKEN_OVER_WITHIN};
use super::{Asking, End, Ending, Housed, KEEP_EVERY, LOOK_EVERY, Starting, link_stands, millis};
use crate::facts::{Machine, Readiness};
use crate::link::presence::heard::left::left_now;
use crate::store::{self, Store};

/// How long before a link ends as taken over its newer link may have
/// asked for the older to leave its marks to it: half of what a newer
/// link waits for the claim ([`TAKEN_OVER_WITHIN`]), so one that
/// asked this long ago waits yet, and takes the claim the older lets
/// go. An ask older than that may be one whose link was refused and
/// is gone, so the older link marks its own drop, as any link does.
const ASKED_WITHIN: Duration = Duration::from_secs(TAKEN_OVER_WITHIN.as_secs() / 2);

/// How long a link that leaves its marks to a newer one waits, its
/// claim let go, for a link to take the claim up: four of the looks
/// a newer link makes for it ([`takeover::claimed_as`]).
const TAKEN_UP_WITHIN: Duration = LOOK_EVERY;

/// Whether a newer link with `machine` asked for its claim within
/// [`ASKED_WITHIN`] of `left`, by an ask a link whose far end's name
/// is proved as `name` says heeds: the newest of the marks that
/// read. One that can't be read is no ask, so the link marks its
/// drop.
fn asked_lately(store: &impl Store, machine: &str, name: Name, left: i64) -> bool {
    let unproved = match name {
        Name::Proved => Ok(None),
        Name::Unproved => store.superseded_unproved(machine),
    };
    let asks = [store.superseded(machine), unproved];
    let newest = asks.into_iter().filter_map(|ask| ask.ok().flatten()).max();
    newest.is_some_and(|asked| u128::from(left.abs_diff(asked)) <= ASKED_WITHIN.as_millis())
}

impl Housed {
    /// Where the end of a link whose node gave it `starting` runs.
    pub(super) fn of(starting: Option<&Starting>) -> Self {
        let asking = starting.and_then(|starting| starting.asking.as_ref());
        if matches!(asking, Some(Asking::Dialled)) {
            Self::ApartFromItsNode
        } else {
            Self::InItsNode
        }
    }

    /// Marks `machine` out of reach since `left`, when its link dropped.
    fn drops(self, store: &impl Store, machine: &str, left: i64) {
        // A link the node keeps drops as the node runs, so it sees the
        // drop as it is. One running apart may drop while the node is
        // stopped, so it marks when the link went and leaves the seeing
        // to the node: its next start, or its easing, which times a mark
        // it hasn't seen from the drop.
        let seen = (self == Self::InItsNode).then_some(left);
        store::out_of_reach(store, machine, left, seen, left);
    }
}

/// The marks of a drop, owed to a machine by a link that asks for its
/// claim, from before it asks until its end is made
/// ([`Self::end_made`]), which lays them from then on
/// ([`End::leave`]). A link taken over leaves them to the newer one,
/// so where that one fails before it has an end they are laid as
/// this is dropped: after the claim it took, if it took one, which
/// is made after this and so let go before.
pub(super) struct Owed<S: Store> {
    store: S,
    machine: String,
    housed: Housed,
    owes: bool,
    /// Whether another link held the machine's claim as this one
    /// began, so that this one takes it over.
    takes_over: bool,
    /// What says this owes nothing after all, for a link made to
    /// succeed another ([`Told::owes_nothing`]).
    unless: Option<Told>,
}

impl<S: Store> Owed<S> {
    /// What a link with `machine`, housed as `housed` says, owes it.
    pub(super) fn to(store: &S, machine: &str, housed: Housed) -> Self {
        Self {
            store: store.clone(),
            machine: machine.to_owned(),
            housed,
            owes: true,
            takes_over: matches!(store.claim(machine), Ok(None)),
            unless: None,
        }
    }

    /// This, owing nothing once `told` says the link it succeeds
    /// ended as its machine handed over.
    pub(super) fn unless(mut self, told: Told) -> Self {
        self.unless = Some(told);
        self
    }

    /// Puts the machine's record back as the link is let in: as
    /// ready where it read out of reach, and without what its node
    /// alone said where this link takes another over.
    pub(super) fn let_in(&self) -> store::Revived {
        if self.takes_over {
            store::taken_over(&self.store, &self.machine)
        } else {
            store::reached(&self.store, &self.machine)
        }
    }

    /// The machine this is owed to.
    pub(super) fn machine(&self) -> &str {
        &self.machine
    }

    /// The link's end is made, so this owes nothing more; where that
    /// end runs.
    pub(super) fn end_made(mut self) -> Housed {
        self.owes = false;
        self.housed
    }
}

impl<S: Store> Drop for Owed<S> {
    fn drop(&mut self) {
        if !self.owes || self.unless.as_ref().is_some_and(Told::owes_nothing) {
            return;
        }
        // A link that holds the claim marks its own drop, and a claim
        // that can't be asked for may be held. Asked for before the
        // marks are read, so two that owe them lay them once.
        if let Ok(Some(_claim)) = self.store.claim(&self.machine)
            && stands_unmarked(&self.store, &self.machine)
        {
            let left = left_now();
            let _ = store::mark_dropped(&self.store, &self.machine, left);
            self.housed.drops(&self.store, &self.machine, left);
        }
    }
}

/// The time a link with `machine` is let in at, where the clock reads
/// `from`: `from` itself, or the millisecond past the latest drop of
/// its link where that drop is marked at `from` or after, by a clock
/// set back since or by a leaving stamped ahead ([`left_now`]), and
/// that millisecond is less than a keep ([`KEEP_EVERY`]) past
/// `from`, so the link let in reads as standing ([`link_stands`]).
/// The store says how many links dropped since a time
/// ([`Store::endings`]) and not when the last did, so what lies
/// between `from` and a keep past it is halved down to the first
/// time with no drop since: eighteen counts at most, and one
/// wherever no drop is marked at `from` or after.
///
/// The lead is held under a keep because a link let in ahead of the
/// clock is read as linked ahead of it too ([`store::last_linked`]),
/// a keep ahead is the most a machine named as standing may be
/// ([`super::links_standing`]), and a drop is held to a letting in
/// less than a keep ahead of it ([`store::mark_dropped`]).
///
/// KNOWN WRONG. Where the millisecond past the latest drop is a keep
/// or more past `from`, the link is let in at `from` and reads as
/// dropped for as long as it stands, with no line said. A node
/// stamps each leaving past the last ([`left_now`]), so where its
/// last leaving was stamped that far ahead of its clock as set
/// back, each drop it marks at a leaving is ahead of the clock
/// too, and each link let in after one reads so, until the clock
/// is within a keep of the stamp. A link let in ahead misleads what
/// weighs marks against the clock, by its lead at most. A node begun
/// inside the lead reads the link as let in since it began, for
/// its run (`take::started::linked_since`, the node's `as_heard`,
/// `Unnamed::leaves_out`). A stub told of a session of the machine
/// stands the lead and two looks longer than its drop gives it, a
/// hold and two looks at most ([`super::stubs`]): the machine is
/// marked out of reach by the clock, behind the letting in, which
/// reads there as a link back. But a node that stops more than a
/// look inside the lead, the link standing, or is killed and begun
/// again so, marks the machine out of reach from the letting in
/// ([`store::stop_seeing_out_of_reach`],
/// [`store::out_of_reach_of_unclaimed`]), ahead of its clock, and
/// a stub of one of its sessions stands not at all. And the link's
/// drop, marked at its letting in, counts as one since a time
/// ([`Store::endings`]) for the lead longer, to what asks whether
/// the link dropped lately.
pub(super) fn past_each_drop(store: &impl Store, machine: &str, from: i64) -> i64 {
    let dropped_since = |at: i64| store.endings(machine, at) > 0;
    let (mut marked, mut clear) = (from, from.saturating_add(millis(KEEP_EVERY) - 1));
    if !dropped_since(marked) || dropped_since(clear) {
        return from;
    }
    while clear - marked > 1 {
        let between = marked + (clear - marked) / 2;
        if dropped_since(between) {
            marked = between;
        } else {
            clear = between;
        }
    }
    clear
}

/// Whether `machine` reads as linked with no drop marked: a link was
/// let in with it, none has marked its drop since ([`link_stands`]),
/// and its record, where one is kept, stands ready.
fn stands_unmarked(store: &impl Store, machine: &str) -> bool {
    let ready = |one: &Machine| one.name != machine || one.state == Readiness::Ready;
    link_stands(store, machine) && store.machines().iter().all(ready)
}

impl<S: Store> End<S> {
    /// Marks the link left as it ends, however it ended, and its machine
    /// out of reach, and gives back how it ended. But for one a newer
    /// link took over, that link having asked within [`ASKED_WITHIN`]
    /// and a link having taken its claim up ([`Self::taken_up`]): its
    /// machine is handed on, so it lays no mark of a drop. So for one
    /// its node is making a successor for ([`super::successor`]),
    /// however it ended short of its machine's handover, where a link
    /// has taken its claim up.
    pub(super) async fn leave(&mut self, result: io::Result<Ending>) -> io::Result<Ending> {
        let left = left_now();
        self.stands_apart(true);
        // Had the link died outright, the last minute's mark would stand.
        let _ = self
            .store
            .mark_linked(&self.other, self.hearing.linked_until());
        let taken = (result.as_ref()).is_err_and(|error| takeover::taken_over_by(error).is_some());
        let handed_over = matches!(result, Ok(Ending::HandedOver));
        let succeeded = !handed_over && self.succeeds.as_ref().is_some_and(Told::succeeded);
        let asked = taken && asked_lately(&self.store, &self.other, self.name, left);
        if (succeeded || asked) && self.taken_up().await {
            return result;
        }
        // A handover is the link's work done, so only a drop counts as one.
        if !handed_over {
            let _ = store::mark_dropped(&self.store, &self.other, left);
        }
        self.housed.drops(&self.store, &self.other, left);
        result
    }

    /// Lets the machine's claim go to the newer link that asked for
    /// it, and says [`TAKEN_UP_WITHIN`] on whether the marks of this
    /// link's leaving are another's to lay: a link holds the claim,
    /// which carries the machine or owes it its marks ([`Owed`]), or
    /// a drop was marked meanwhile. Where the claim is free then and
    /// nothing is marked, the link that asked is gone, so this one
    /// takes the claim back to mark its own drop under it. A claim
    /// that can't be asked for may be held, so nothing is laid.
    /// From before the claim goes, this end asks its node no more
    /// ([`super::carried::Left`]), whoever takes the claim up, this
    /// end itself among them: it ends once this answers.
    async fn taken_up(&mut self) -> bool {
        self.away.leaves();
        drop(self.claim.take());
        tokio::time::sleep(TAKEN_UP_WITHIN).await;
        match self.store.claim(&self.other) {
            Ok(Some(claim)) if stands_unmarked(&self.store, &self.other) => {
                self.claim = Some(claim);
                false
            }
            _ => true,
        }
    }
}
