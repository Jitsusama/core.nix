//! A build a room asks of a room beside it by name: a take said at
//! the asking room's own socket, which no room has proved yet.
//!
//! A room took a build from a room beside it only where that room's
//! node had proved the build and passed it on, and from the machine
//! that made it. So a first take was asked from that machine alone,
//! and whoever judges which build is good had to sit there. On 7
//! December 2026 the order was that a program on any room picks the
//! rooms that take a build first (KP0L6A 0a50f54f), the machine that
//! made them asked nothing.
//!
//! So a room asks a room beside it to take a build of mycelium where
//! the take names its rooms and that room among them, and a room
//! hands such a take to its node. Every room it restarts is one the
//! asker named: it names its rooms, so it goes on from each to the
//! rooms named and no others ([`crate::take::word`]). The build is
//! held as any is, by the one key its node was started with and by
//! its floor. And it is taken as a build passed on is, so the mark
//! that keeps a room on the build it runs holds it
//! ([`crate::take::passed::stays`]), which the machine that made the
//! room lays over its link ([`super::brake`]). A room is asked so
//! only where its end says it hands that brake on: an end from
//! before it could be held by no hand but one at the room.
//!
//! Only a room beside takes it so. A worker's node sends on a take
//! that names any machine but the one its record says made it, and
//! a lasting machine the room dialled by its key, or the machine
//! that made it, would take one as a plain take that no mark holds
//! (HBZALA 603a6b60). So the node says of such a take that it was
//! asked by name ([`crate::take::Take::named`]), and the end of the
//! link holds one so said to a room beside, by what each end
//! declares, and asks nothing while either has yet to say. The end
//! never works out for itself which take that is: it knows what its
//! machine is only as of when it last said it, and its node reads
//! it at each ask (council 000167). And the node hands such a take
//! only to a link that says it holds one
//! ([`super::carried::Newer::Beside`]), and that says its end asks
//! one only of an end that holds it ([`super::carried::Newer::Braked`]).
//!
//! The end asked holds it too, since the asker's hold is by what
//! each end last said and a take is heard ahead of the facts said
//! before it: it tells its node of every take that names its
//! machine, or says it is passed on, as one a room beside it asks,
//! whatever it holds the asker as, the machine that made it alone
//! left out ([`named_by_no_room`], council 000173;
//! [`passed_by_no_room`], council 000177).

use super::{Asked, End, Here, Homed, Housed, There};
use crate::store::Store;

/// Why a take of mycelium `other`, a room beside `here`, asked is
/// refused, it neither saying that `other`'s node passed the build
/// on nor naming `here`: what `here`'s log says of it, and what
/// `other` is answered.
pub(super) fn neither(here: &str, other: &str) -> (&'static str, String) {
    (
        "it was neither passed on by that room's node nor names this one",
        format!(
            "{here} takes a build of mycelium from {other}, a room beside it, only where \
             {other}'s node says it proved the build and passes it on, or where the take \
             names {here} among the rooms it goes onward to, and this take does neither: \
             one asked at {other}'s socket of every room, or of rooms {here} isn't among, \
             is none, and a node older than both words says neither"
        ),
    )
}

/// What `here`'s log says as it hands its node a take `other`, a
/// room beside it, asked by naming it: that no room is said to have
/// proved the build, and what holds it all the same.
pub(super) fn named(here: &str, other: &str) -> String {
    format!(
        "take: {other} asked it at its own socket and named {here}: no room is said to \
         have proved the build, and {here} takes it as one passed on, which its mark holds"
    )
}

/// What `here`'s log says as it hands its node a take that names it
/// from `other`, which it doesn't hold as a room beside it: the
/// asking end sends a take by name only where both ends said they are
/// workers, and the end asked hears a take ahead of the facts said
/// before it, so it may still hold its asker as what it said a
/// minute ago. The take is held as a room's is all the same, and
/// only the machine that made `here` moves it by a plain take that
/// names it (council 000173, F17).
pub(super) fn named_by_no_room(here: &str, other: &str) -> String {
    format!(
        "take: {other} asked it and named {here}, though {other} has not said it is a room \
         beside {here}: {here} takes a build that names it as one passed on, which its mark \
         holds, from every machine but the one that made it"
    )
}

/// What `here`'s log says as it hands its node a take `other` says
/// its node passes on, where it doesn't hold `other` as a room beside
/// it: a room alone passes a build on, and the end asked hears a take
/// ahead of the facts said before it, so it may still hold the passer
/// as what it said a minute ago. The take is held as a room's is all
/// the same (council 000177, F3).
pub(super) fn passed_by_no_room(here: &str, other: &str) -> String {
    format!(
        "take: {other} asked it and said its node passes it on, though {other} has not said \
         it is a room beside {here}: {here} takes a build said to be passed on as one, which \
         its mark holds, from every machine but the one that made it"
    )
}

impl<S: Store> End<S> {
    /// Why this end asks the other to take no build as `asked` asks
    /// it, where it doesn't: a build this machine's node proved is
    /// passed on to no end nothing proved
    /// ([`Self::passed_no_build_because`]), and one this machine's
    /// node says it let by only for naming the other end
    /// ([`crate::take::Take::named`]) is asked only of a room beside
    /// this one, and only as that room can be held
    /// ([`Self::asks_no_room_beside_because`]). Any other take is
    /// the other machine's to judge.
    ///
    /// Which take was asked by name is the node's word and never
    /// worked out here. The node reads what its machine declares at
    /// each ask, and holds one it can't read as a worker's; this end
    /// knows only what it last said its machine is. Where the two
    /// differed, an end that judged for itself let a take cross as a
    /// plain one (council 000167).
    pub(super) fn asks_no_build_because(&self, asked: &Asked) -> Option<String> {
        match asked {
            Asked::Passed(_) => self.passed_no_build_because(),
            Asked::Take(take) if take.named => self.asks_no_room_beside_because(),
            _ => None,
        }
    }

    /// Why the other end is asked no build a client of this node
    /// named it in, where it isn't. It is asked only where it is a
    /// room beside this one: both declare themselves workers and
    /// the other didn't make this machine ([`Homed::keeps_few`]).
    /// Any other machine takes a take with no word `passed` as a
    /// plain one, which no mark holds, so a machine that made this
    /// one, one that declares itself no worker and one that declares
    /// nothing are asked none; and while either end has yet to say
    /// what it is nothing is asked yet, and the asker is told to ask
    /// again. The take names a store path and its answer is read as
    /// that room's, so it leaves for no end whose name is only its
    /// hello's word ([`Self::proved`]). And it leaves only for an end
    /// that says it hands on a brake (`stays`): the mark that brake
    /// lays is what holds a build a room beside asks, and a room
    /// from before it would take one with no hold but a hand at the
    /// room. And only for one that says it holds every take that
    /// names it (`brakes`): an end from before that may hand one
    /// it heard ahead of this end's facts to its node as a plain
    /// take, and a link's process outlives its node's restart, so
    /// which ends hold is each end's to say (council 000177, F21).
    /// One from after the hold and before the word holds such a
    /// take and can't say so, so the asker is told only that one
    /// could pass (council 000191, F2, F17). The
    /// word is the end's alone: what holds the take is its node,
    /// and a node from before the mark, behind a newer end, holds
    /// nothing (council 000188, F3).
    fn asks_no_room_beside_because(&self) -> Option<String> {
        let (here, other) = (&self.here, &self.other);
        if let Some(why) = no_room_beside(here, other, &self.homed) {
            return Some(why);
        }
        if !self.proved() {
            return Some(format!(
                "{here} asks {other}, a room beside it, to take no build: nothing proved it \
                 is {other}, neither the key this link came in by nor this node's dial of a \
                 line of its SSH file"
            ));
        }
        if !self.said.stays {
            return Some(format!(
                "{other}'s mycelium is too old to be asked a build by a room beside it: it \
                 hands on no brake, so nothing but a hand at {other} could hold it there"
            ));
        }
        (!self.said.brakes).then(|| {
            // What renews the other end goes by who dialled: one
            // this node dialled is a process the other machine's way
            // in started, which only a dial replaces, and one that
            // dialled here is its node's own (council 000191, F15).
            let renewed = match self.housed {
                Housed::InItsNode => {
                    format!("{other}'s way in starts a newer build and {here} dials it again")
                }
                Housed::ApartFromItsNode => format!("{other}'s node runs a newer build"),
            };
            format!(
                "{other}'s end of its link with {here} is too old to be asked a build by a \
                 room beside it: it doesn't say it holds every take that names it as one \
                 passed on, so one it heard before it heard what {here} is could pass its \
                 mark. Ask at {other} itself, or again once {renewed}"
            )
        })
    }
}

/// Why `other` is no room beside `here` that a build is asked of by
/// name, by what each end said it is (`homed`), or nothing where it
/// is one: the machine that made `here`, one that declares itself no
/// worker and one that declares nothing are none, and an end yet to
/// say what it is isn't known to be one, which ends in `; ask again`.
///
/// `here`'s node says the take was asked by name, which it says only
/// where it read that `here` declares itself a worker. So an end that
/// hasn't said `here` is one is behind its node, whatever it takes
/// its machine for: what it heard of `other` answers nothing yet,
/// and it asks nothing until it has said so.
fn no_room_beside(here: &str, other: &str, homed: &Homed) -> Option<String> {
    let none = |is: &str| {
        Some(format!(
            "{here} asks {other} to take no build by name: {other} {is}, and a worker asks \
             a build by name only of a room beside it, which declares itself a worker as it \
             does; ask at {other} itself, or at a machine that declares itself no worker"
        ))
    };
    if homed.made {
        return none(&format!("made {here}"));
    }
    match (homed.here, homed.there) {
        (Here::Worker, There::Worker) => None,
        (Here::Worker, There::Lasting) => none("declares itself no worker"),
        (Here::Worker, There::Nothing) => none("declares nothing"),
        (Here::Worker, There::Unheard | There::Awaited | There::Unsaid) => Some(format!(
            "{other} has yet to say what it declares, so whether it is a room beside {here} \
             isn't known and it is asked no build by name yet; ask again"
        )),
        (Here::Unjudged | Here::Asking | Here::Unsaid | Here::Lasting, _) => Some(format!(
            "{here}'s end of its link to {other} has yet to say that {here} is a worker, as \
             {here}'s node read that it is, so whether {other} is a room beside it isn't \
             known and {other} is asked no build by name yet; ask again"
        )),
    }
}
