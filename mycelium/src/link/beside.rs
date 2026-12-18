//! A build a machine asks of a machine beside it by name: a take said at
//! the asking machine's own socket, which no machine has proved yet.
//!
//! A room took a build from a room beside it only where that room's
//! node had proved the build and passed it on, and from the machine
//! that made it. So a first take was asked from that machine alone,
//! and whoever judges which build is good had to sit there. On 7
//! December 2026 the order was that a program on any room picks the
//! rooms that take a build first (KP0L6A 0a50f54f), the machine that
//! made them asked nothing.
//!
//! So a machine asks a machine beside it to take a build of mycelium where
//! the take names its machines and that machine among them, and a machine
//! hands such a take to its node. Every machine it restarts is one the
//! asker named: it names its machines, so it goes on from each to the
//! machines named and no others ([`crate::take::word`]). The build is held
//! as any is, by the one key its node was started with and by its floor.
//! And it is taken as a build passed on is, so the mark that keeps a
//! machine on the build it runs holds it ([`crate::take::passed::stays`]),
//! which the machine that made it lays over its link ([`super::brake`]). A
//! machine is asked so only where its end says it hands that brake on: an
//! end from before it could be held by no hand but one at the machine.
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
//! left out ([`named_by_no_worker_machine`], council 000173;
//! [`passed_by_no_worker_machine`], council 000177).

use super::{Asked, End, Frame, Here, Homed, Housed, Refused, There, too_old};
use crate::store::Store;

/// Why a take of mycelium `other`, a machine beside `here`, asked is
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

/// What an end keeps of not reading the other as the machine that
/// made this one ([`End::unread_at_a_take`]).
#[derive(Default)]
pub(super) struct Unread {
    /// Whether it doesn't, for as long as a take weighed so is
    /// judged.
    pub(super) now: bool,
    /// The reason its log last said, so that take after take over
    /// one link says a reason once, and again once it changes.
    logged: Option<String>,
}

/// `why` a take is refused, and after it that `other` said its way
/// in releases `here`, which `here` doesn't read for itself, and how
/// a record that is wrong is mended: the machine that made a room
/// whose record doesn't read so is weighed as any other end, and
/// reads here what a hand does (council 000195, F15, F22). The
/// answer names the two machines and nothing the record holds
/// (council 000196, F12). Why it isn't read is said by this end
/// ([`no_maker`]), and an end so weighed always dialled, so the
/// line is said on in `other`'s own log behind the link's name
/// ([`super::refused`]): the sentence sends its reader there, where
/// it sent it to `here`'s log, which holds no such line (council
/// 000197, F4, F22). The name is written before the mark goes,
/// since an end reads the mark at each take and a name another end
/// said first must never stand unmarked (F3); and a record that
/// named another as the link opened is read anew only once the
/// link opens again ([`End::unread_at_a_take`]; F1, F23), which a
/// mend brings: the link ends at its next keep after the record
/// reads as `other`'s ([`End::mended_since`]; council 000201, F25),
/// a minute at most where no act of its share runs longer, since a
/// link behind such an act keeps nothing until it ends (council
/// 20261207T221151961-000004, F17).
pub(super) fn unread_said(here: &str, other: &str, why: &str) -> String {
    format!(
        "{why}. {other} says its way in releases {here}, which {here} doesn't read for \
         itself, as {other}'s own log says why behind this link's name: where {here}'s \
         record of which machine made it is wrong, a hand that knows its maker writes \
         that machine's name to `made-by` in {here}'s state where it isn't the name \
         there, and then removes the mark `said-made-by` beside it, with its node \
         stopped; a record that named another as this link opened is read anew once the \
         link opens again, and the link ends for that at its next keep after the mend, a \
         minute at most where no act of its share runs longer"
    )
}

/// What `here`'s end says on its log as `other` asks it a take,
/// having said in its hello that its way in releases `here`, where
/// `here` doesn't read for itself that `other` made it, for `why`
/// ([`End::unread_at_a_take`]). Over a link `other` dialled, as
/// every link of an end so weighed is, the line is kept in
/// `other`'s log, behind the link's name, so `why` says that
/// `here`'s record names another machine and never which: a
/// refused claimant told the name is told what to say next
/// (HBZALA 0b73adf7).
fn no_maker(here: &str, other: &str, why: &str) -> String {
    format!(
        "take: {other} says its way in releases {here}, and {here} doesn't read for itself \
         that {other} made it: {why}; its take is weighed as where it never said so, by \
         what the two declare, and held where it says it is passed on or names {here}"
    )
}

/// What `here`'s log says as it hands its node a take `other`, a
/// machine beside it, asked by naming it: that no machine is said to have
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
/// names it (council 000173, F17). The words hold on a machine that
/// lasts too, which no room stands beside (HBZALA aed9de5a).
pub(super) fn named_by_no_worker_machine(here: &str, other: &str) -> String {
    format!(
        "take: {other} asked it and named {here}, and {here} doesn't hold {other} as a room \
         beside it: its node is told the take is one passed on, which a stay mark laid on \
         {here} holds, as of every end but the machine {here} reads as having made it"
    )
}

/// What `here`'s log says as it hands its node a take `other` says
/// its node passes on, where it doesn't hold `other` as a room beside
/// it: a room alone passes a build on, and the end asked hears a take
/// ahead of the facts said before it, so it may still hold the passer
/// as what it said a minute ago. The take is held as a room's is all
/// the same (council 000177, F3).
pub(super) fn passed_by_no_worker_machine(here: &str, other: &str) -> String {
    format!(
        "take: {other} asked it and said its node passes it on, and {here} doesn't hold \
         {other} as a room beside it: its node is told the take is one passed on, which a \
         stay mark laid on {here} holds, as of every end but the machine {here} reads as \
         having made it"
    )
}

impl<S: Store> End<S> {
    /// Whether the other end, which said its way in releases this
    /// machine, isn't read as the machine that made this one, for a
    /// take; not so where it is read as such, or never said it.
    ///
    /// A take of the machine that made this one is told to its node
    /// as a plain one, which no mark holds, and its hello's word
    /// that it did ([`Homed`]) stands wherever the record of which
    /// machine made this one names none, was kept on the first word
    /// of an end that said so, or can't be read: any end a pinned
    /// key lets in says it. So the end reads the record for itself
    /// at each take, the record its node reads before it lays or
    /// lifts its mark at that machine's word, and the log says why
    /// an end that said the word isn't read so, once for each
    /// reason a link meets (HBZALA aed9de5a, 5ddf5bff). An end
    /// whose word was read as unsaid as the link opened, the record
    /// naming another then ([`super::weighed`]), stays so weighed
    /// until the link opens again, and is told why here too.
    /// Nothing new is let in by it: the word reads as unsaid over a
    /// link this node dialled, so an end so weighed came in by a
    /// pinned key. One no key proved is handed no take whatever it
    /// says ([`Self::take_build`]), so nothing is read for it, and
    /// it buys no line of the log by asking.
    pub(super) fn unread_at_a_take(&mut self) -> bool {
        use crate::share::exchange::Exchange;
        let against = (self.exchange.as_ref()).is_some_and(Exchange::made_by_another);
        if !(self.proven && (self.homed.made || against)) {
            return false;
        }
        let why = match self.unread_as_its_maker() {
            Some(why) => why,
            None if against => format!(
                "{}'s record of which machine made it named another as this link opened, \
                 and its word is weighed by that until the link opens again",
                self.here
            ),
            None => {
                self.unread.logged = None;
                return false;
            }
        };
        if self.unread.logged.as_deref() != Some(why.as_str()) {
            said!("{}", no_maker(&self.here, &self.other, &why));
            self.unread.logged = Some(why);
        }
        true
    }

    /// Why this end doesn't read for itself that the other end's
    /// machine made this one, and nothing where it does: the record
    /// of which machine made this one names it, and was laid as
    /// this machine was made, not kept on the first word of an end
    /// that said it did, which a machine beside this one says as readily as
    /// its maker ([`crate::share::exchange::Places::maker_said_first`]). A
    /// record a build older than that mark kept on a first word
    /// bears none, and reads as laid here as it does there. Which
    /// machine a record names is said in no reason, since each is
    /// said on to the end refused ([`no_maker`]).
    pub(super) fn unread_as_its_maker(&self) -> Option<String> {
        let here = &self.here;
        let record = format!("{here}'s record of which machine made it");
        let mend = format!(
            "a hand that knows its maker writes that machine's name to `made-by` in \
             {here}'s state where it isn't the name there, and then removes the mark \
             `said-made-by` beside it, with the node stopped"
        );
        let Some(exchange) = self.exchange.as_ref() else {
            return Some(format!(
                "{here} shares nothing, so it keeps no record of which machine made it, and \
                 reads no end as that machine until its node shares"
            ));
        };
        let places = exchange.places();
        let named = match places.maker() {
            Ok(named) => named,
            Err(error) => {
                return Some(format!(
                    "{record}, `made-by` in its state, couldn't be read: {error}"
                ));
            }
        };
        if named.as_deref() != Some(self.other.as_str()) {
            let named = named.map_or("none", |_| "another machine");
            return Some(format!(
                "{record} names {named}: where that is wrong, {mend}"
            ));
        }
        match places.maker_said_first() {
            Err(error) => Some(format!(
                "whether {record} was laid as {here} was made couldn't be read, by the mark \
                 `said-made-by` in its state: {error}"
            )),
            Ok(true) => Some(format!(
                "{record} was kept on the first word of an end that said it did, not laid \
                 as {here} was made: {mend}"
            )),
            Ok(false) => None,
        }
    }

    /// Ends a link that opened against the record ([`super::weighed`])
    /// once the record reads as the other end's for itself: it names
    /// that end's machine and bears no mark of a first word. Such an
    /// end's word reads as unsaid for as long as its link stands, a
    /// link SSH started outlives its node's stop, and nothing else
    /// ends one for having come to read right: so the machine that
    /// did make a room whose record a hand mended stayed refused
    /// until something dropped its link (council 000201, F25). The
    /// next opening is weighed as any is, so nothing is let in by
    /// it, and why names the two machines alone.
    pub(super) fn mended_since(&self) -> std::io::Result<()> {
        if self.unread_as_its_maker().is_some() {
            return Ok(());
        }
        Err(std::io::Error::other(format!(
            "{here}'s record of which machine made it named another as this link opened, \
             and has come to name {other} with no mark that it was kept on a first word: \
             this link ends, for the next to be weighed by it",
            here = self.here,
            other = self.other
        )))
    }

    /// `why` a take is refused, and after it why this end doesn't
    /// read the other as the machine that made this one
    /// ([`unread_said`]), where the take is weighed as where the
    /// other never said so ([`Self::take_as_judged`]).
    pub(super) fn refused_unread(&self, why: String) -> String {
        if self.unread.now {
            unread_said(&self.here, &self.other, &why)
        } else {
            why
        }
    }

    /// `refused`, an ask's answer saying why with
    /// [`Self::refused_unread`] after it: what refuses a take ahead
    /// of its being handed on says why in its own words, a worker's
    /// ask or one of an end yet to say what it declares among them,
    /// and each is answered with what a hand mends (council 000196,
    /// F2, F13, F22). Outside a take so weighed it is as it was.
    pub(super) fn told_unread(&self, refused: Refused) -> Refused {
        match refused {
            Refused::Answered(answer) if self.unread.now => match *answer {
                Frame::Started {
                    ask,
                    reply: Err(why),
                } => Refused::Answered(Box::new(Frame::Started {
                    ask,
                    reply: Err(self.refused_unread(why)),
                })),
                other => Refused::Answered(Box::new(other)),
            },
            refused => refused,
        }
    }

    /// Why this end asks the other to take no build as `asked` asks
    /// it, where it doesn't: a build this machine's node proved is
    /// passed on to no end nothing proved
    /// ([`Self::passed_no_build_because`]), and one this machine's
    /// node says it let by only for naming the other end
    /// ([`crate::take::Take::named`]) is asked only of a machine beside
    /// this one, and only as that machine can be held
    /// ([`Self::asks_no_worker_machine_beside_because`]). Any other take is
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
            Asked::Take(take) if take.named => self.asks_no_worker_machine_beside_because(),
            _ => None,
        }
    }

    /// Why the other end is asked no build a client of this node
    /// named it in, where it isn't. It is asked only where it is a
    /// room beside this one: both declare themselves workers and
    /// the other didn't make this machine ([`Homed::siblings`]).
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
    fn asks_no_worker_machine_beside_because(&self) -> Option<String> {
        let (here, other) = (&self.here, &self.other);
        if let Some(why) = no_worker_machine_beside(here, other, &self.homed) {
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
            return Some(too_old::hands_on_no_brake(other));
        }
        // An end in its node is one this node dialled.
        let dialled = self.housed == Housed::InItsNode;
        (!self.said.brakes).then(|| too_old::says_no_hold(here, other, dialled))
    }
}

/// Why `other` is no machine beside `here` that a build is asked of by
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
fn no_worker_machine_beside(here: &str, other: &str, homed: &Homed) -> Option<String> {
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
        (Here::Worker, There::Held) => Some(format!(
            "{other} says it always reaches a network and {here}'s node has given no answer \
             of the networks it guards, so whether it is a room beside {here} isn't known and \
             it is asked no build by name yet; ask again once that node answers, which \
             {here}'s end asks of it at each keep of the link until an answer comes, and where \
             none comes ask whoever started {here}'s node"
        )),
        (Here::Held, _) => Some(format!(
            "{here}'s end of its link to {other} holds {here} by its reach, as {here}'s node \
             has given that end no answer of the networks it guards, so whether {other} is a \
             room beside {here} isn't known and {other} is asked no build by name yet; ask \
             again once that node answers, which {here}'s end asks of it at each keep of the \
             link until an answer comes, and where none comes ask whoever started {here}'s \
             node"
        )),
        (Here::Unjudged | Here::Asking | Here::Unsaid | Here::Lasting, _) => Some(format!(
            "{here}'s end of its link to {other} has yet to say that {here} is a worker, as \
                 {here}'s node read that it is, so whether {other} is a room beside it isn't \
                 known and {other} is asked no build by name yet; ask again"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Homed, Reached};
    use super::*;
    use crate::declared::Declared;
    use crate::guarded::Guarded;

    // Our councils 000016 and 000017: a worker's end asked a build by
    // name told whoever asked that the other machine had yet to say
    // what it declares, of one that had said it in full and is held
    // by its reach for want of an answer from this end's own node.
    // The refusal names that answer and who to ask where none
    // comes; and so does that of an end that is itself held, which
    // our council 000018 found ending on «ask again» alone.
    #[test]
    fn a_build_asked_by_name_of_a_machine_held_by_its_reach_is_refused_by_whose_answer_waits() {
        let unanswered = Guarded::of_no_node();
        let held = Declared {
            reach: vec!["cove".to_owned()],
            ..Declared::default()
        };
        let paid = Declared {
            costs_money: true,
            ..Declared::default()
        };
        let refused = |own: &Declared, other: &Declared| {
            let mut skiff = crate::placement::tests::machine("skiff", "linux", 60, &[]);
            skiff.declared = Some(own.clone());
            let (here, there) = (Here::Asking, There::Unheard);
            let mut homed = Homed::new(true, here, there, false, Reached::AsItDeclares);
            homed.said(&skiff, &unanswered);
            homed.heard(Some(other), false, &unanswered);
            no_worker_machine_beside("skiff", "tern", &homed).unwrap_or_default()
        };
        let of_held = refused(&paid, &held);
        assert!(
            of_held.contains("skiff's node has given no answer of the networks it guards")
                && of_held.ends_with("where none comes ask whoever started skiff's node"),
            "a worker's end, of a held machine: {of_held}"
        );
        let by_held = refused(&held, &paid);
        assert!(
            by_held.contains("skiff's node has given that end no answer of the networks it guards")
                && by_held.ends_with("where none comes ask whoever started skiff's node"),
            "a held end, of a worker: {by_held}"
        );
    }
}
