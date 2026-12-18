//! A carry of a quest's sessions from one machine to another: what
//! the two ends tell each other of the carries their nodes ordered
//! (`told_home.rs` for what a made machine tells the one that made it),
//! the asking of one, the arrival of one asked back, the carrying of
//! this machine's own sessions as the other end asks, and whether a
//! take-back spent a carry.

use crate::carry::kept;
use crate::link::asks::asked_back::{AskedBack, names_its_own};
use crate::link::tally::Counted;
use crate::link::{Arrivals, End, Frame, Here, asked_said, membership, refusal, send, starts};
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::{Request, Start};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io;
use tokio::io::AsyncWrite;

/// What the end that made `there` tells it of `carry`, one this
/// machine's node told: nothing unless it goes to `there` from another
/// machine than this one, `here`, since only a sibling's arrival is
/// started on that word, and this node asks it of that machine's
/// still, which its line says as not left. One the node asked has
/// answered is kept as left and timed at the answer, each session
/// having arrived by then, so told on it would let more arrive for an
/// hour after the carry ended. Of one it tells only when it was
/// ordered and by whom, its quest, the two machines and its reason,
/// which is all such an arrival is held to
/// ([`crate::carry::told_by_its_maker`]). Its session, its address
/// and what its session answered stay here: quest ids and reasons
/// aren't work, and the machine told is a worker.
fn arriving_there(carry: &Value, here: &str, there: &str) -> Option<Value> {
    let said = |name: &str| carry.get(name).and_then(Value::as_str);
    let asked_still = carry.get("left") == Some(&Value::Bool(false));
    if !asked_still || said("to") != Some(there) || said("from").is_none_or(|from| from == here) {
        return None;
    }
    let held_to = ["at", "by", "quest", "from", "to", "why"];
    let told = held_to
        .into_iter()
        .filter_map(|name| Some((name.to_owned(), carry.get(name)?.clone())));
    Some(Value::Object(told.collect()))
}

impl<S: Store> End<S> {
    /// Tells the other end of the carries this end's machine's node
    /// ordered, if the two ends tell each other so. An end that made
    /// the other's machine ([`Arrivals::Tells`]) tells it only those
    /// that go to that machine, as [`Self::tell_arriving`] says, and
    /// the machine it made tells it, where it is the end kept as
    /// having made it, only those that leave that machine
    /// ([`Self::tell_its_maker`]). Ahead of those it says what it
    /// has to say of sworn carries ([`Self::say_sworn`]).
    pub(in crate::link) async fn send_carries(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        self.say_sworn(writing).await?;
        if self.arrivals == Arrivals::Tells {
            return self.tell_arriving(writing).await;
        }
        if self.arrivals == Arrivals::Keeps && self.made_by_other() {
            return self.tell_its_maker(writing).await;
        }
        if !self.shows {
            return Ok(());
        }
        let carries = self
            .store
            .told_carries()
            .remove(&self.here)
            .unwrap_or_default();
        send(writing, &Frame::Carries { carries }).await
    }

    /// As a link opens, lets go of what was told of carries under
    /// the other end's name over an earlier link, where what this
    /// one tells takes its place ([`Self::lets_told_go_as_it_opens`]),
    /// and of the sworn lines a worker told ([`Self::open_sworn`]),
    /// and tells the other end of this machine's.
    pub(in crate::link) async fn open_carries(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.lets_told_go_as_it_opens() {
            let record = format!("{}'s carries", self.other);
            self.kept(&record, self.put_told(&[]));
        }
        self.open_sworn();
        self.send_carries(writing).await
    }

    /// At a catch-up, tells of this machine's carries again where
    /// one of the two machines made the other, since a watch may
    /// have missed them changing, and any other end only what this
    /// one has to say of sworn carries ([`Self::say_sworn`]).
    pub(in crate::link) async fn catch_up_carries(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if matches!(self.arrivals, Arrivals::Tells | Arrivals::Keeps) {
            return self.send_carries(writing).await;
        }
        self.say_sworn(writing).await
    }

    /// Tells the machine this end made of the carries this machine's
    /// node asks of another's still that go to it, and of each only
    /// what an arrival there is held to ([`arriving_there`]): by them
    /// that machine starts a sibling machine's arrival
    /// ([`Self::answer_arrival`]). It tells only where they differ
    /// from what it last told over this link, so it says nothing
    /// while none goes there and tells of none once those it told
    /// have gone; what it told over an earlier link the other end
    /// lets go as this one opens ([`Self::open`]). It looks as the
    /// link opens, as this node's carries change, and at each
    /// catch-up ([`Self::catch_up`]), since a watch can miss a
    /// change, and a carry withdrawn unseen would let an arrival
    /// there for the rest of its hour. Carries that can't be read
    /// are said here and not told as none: what was last told stands
    /// until they read.
    pub(in crate::link) async fn tell_arriving(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let own = match self.store.told_carries_of(&self.here) {
            Ok(own) => own,
            Err(error) => {
                said!(
                    "the carries that go to {} can't be told it: {error}",
                    self.other
                );
                return Ok(());
            }
        };
        let arriving = |carry: &Value| arriving_there(carry, &self.here, &self.other);
        let carries: Vec<Value> = own.iter().filter_map(arriving).collect();
        if carries == self.told_there {
            return Ok(());
        }
        self.told_there.clone_from(&carries);
        send(writing, &Frame::Carries { carries }).await
    }

    /// Keeps the carries the other end's machine's node ordered, which
    /// only that end tells of: refused where the two ends never agreed to
    /// tell them, or where they are more than a machine may tell at once.
    /// One told with the mark this machine keeps on what the end that
    /// made it told ([`crate::carry::MAKERS`]), whatever it is set to,
    /// is refused with all told beside it, and what that end told
    /// before is let go, but for what bears the maker's mark where
    /// no key a hand pinned proved the end, so no end's word reads
    /// as that maker's.
    /// What the end that made this machine
    /// tells ([`Arrivals::Keeps`]) is kept with that mark, each of them,
    /// where that end is the one kept as having made it, over a link
    /// a key pinned to its name let in
    /// ([`Exchange::made_by_the_other`]), and
    /// every one names this machine as where it goes; one that
    /// names another is refused with all told beside it, and what was
    /// kept stays. Nothing an end tells that no key a hand pinned
    /// to its name proved lets go or takes the place of what the
    /// maker told under that name ([`Self::put_told`]). What a worker
    /// this node made tells of its own is kept as [`Self::keep_made`]
    /// says.
    ///
    /// [`Exchange::made_by_the_other`]: crate::share::exchange::Exchange::made_by_the_other
    pub(in crate::link) fn keep_carries(&self, carries: &[Value]) {
        let record = format!("{}'s carries", self.other);
        let marked = |carry: &Value| carry.get(crate::carry::MAKERS).is_some();
        if carries.iter().any(marked) {
            let why = format!(
                "{} told of a carry as one the end that made this machine told, a mark only \
                 this machine's own end writes",
                self.other
            );
            self.kept(&record, Err(refusal(why)));
            self.kept(&record, self.put_told(&[]));
            return;
        }
        if self.keeps_carries_told() {
            return self.kept(&record, self.keep_made(carries));
        }
        if self.arrivals == Arrivals::Keeps && self.made_by_other() {
            let here = |carry: &Value| {
                carry.is_object() && carry.get("to").and_then(Value::as_str) == Some(&self.here)
            };
            let put = if carries.iter().all(here) {
                kept::fits(carries).map_err(refusal).and_then(|()| {
                    let mut makers = carries.to_vec();
                    for carry in &mut makers {
                        carry[crate::carry::MAKERS] = Value::Bool(true);
                    }
                    self.store.put_told_carries(&self.other, &makers)
                })
            } else {
                Err(refusal(format!(
                    "{} told of a carry that goes to another machine, where it tells this one, \
                     which it made, only of those that come here",
                    self.other
                )))
            };
            self.kept(&record, put);
            return;
        }
        if !self.shows {
            self.kept(
                &record,
                Err(refusal(format!(
                    "{} told of its carries where this link doesn't show them",
                    self.other
                ))),
            );
            return;
        }
        if let Err(why) = kept::fits(carries) {
            self.kept(&record, Err(refusal(why)));
            return;
        }
        self.kept(&record, self.put_told(carries));
    }

    /// Keeps `told` as what the other end's machine tells of its
    /// carries, unless no key a hand pinned to its name proved that
    /// end and what is kept under its name bears the mark of the end
    /// that made this machine ([`crate::carry::MAKERS`]). That was
    /// told over a link such a key let in. Any end that dials in
    /// says a name, and a key pinned from a way passed on
    /// ([`membership::Pinned::FromAWay`]) is the word of whichever
    /// machine passed the way on, under whatever name it chose, so
    /// no word of an end let in by either lets it go or takes its
    /// place. It is left with no line of its own, and every refusal
    /// said of what such an end tells is said before this, so the
    /// end reads nothing of what is kept under the name it said.
    /// The one pin trusted is named, as
    /// [`Self::vouches_for_its_maker`] names it, so a key pinned any
    /// other way is held off too. The look for the mark and the put
    /// are two asks of the store, and no other link's put comes
    /// between them: this end holds its machine's claim
    /// ([`takeover::claimed_as`]) from before it keeps anything its
    /// machine told until it ends, a lock every process over these
    /// folders shares, so no two links under one name stand at once,
    /// and each writes only what its own name told.
    ///
    /// [`takeover::claimed_as`]: crate::link::takeover::claimed_as
    pub(in crate::link) fn put_told(&self, told: &[Value]) -> io::Result<()> {
        let makers = |carry: &Value| carry.get(crate::carry::MAKERS).is_some();
        let by_a_hands_pin = self.proven && self.pinned == membership::Pinned::ByAHand;
        if !by_a_hands_pin && self.store.told_carries_of(&self.other)?.iter().any(makers) {
            return Ok(());
        }
        self.store.put_told_carries(&self.other, told)
    }

    /// Why a carry of `quest`'s sessions to `to` is asked of no worker
    /// whose name no make of this node's booked, where `to` is this
    /// machine: this end starts what a worker carries back only for a
    /// carry it asked of a machine its node made
    /// ([`Self::carried_back`]), so each session such a worker told
    /// would end there, its start here be refused, and it would run
    /// nowhere. Nor is one asked of a worker a make of this node's
    /// booked where this machine's node says, with the carry, that
    /// it would refuse a start in the agent fence as it stands
    /// (`back`): this end starts each arrival in that fence at least
    /// ([`Self::answer_back`]), and the machine's look ahead weighs an
    /// arrival only as the arrival declares it. Nor is it asked of a
    /// machine this node made for the person, no worker by its way in,
    /// unless this machine has said it declares itself no worker, or its
    /// end judges none: one that declares itself a worker weighs what that
    /// machine asks as a worker's whenever that machine declares itself one
    /// too, and the arrival is weighed minutes after the ask, by what the
    /// two declare then; one that has yet to say can't tell which it will
    /// be, and is to be asked again in a moment. What each refusal gives
    /// the person: no session is told, and each runs on where it is. A
    /// machine lifts its own refusal of the carry back on this end's
    /// `homes` ([`Hello::homes`]), so for a carry this end asks of a
    /// machine its node made, these hold it while this link stands,
    /// and what this machine's node kept of the ask on disk holds
    /// it over a link made again between the ask and an arrival
    /// ([`Self::carried_back`]). A carry to this
    /// machine that another machine's end asks is held by neither:
    /// its arrivals are no carry's this end asked, and are weighed
    /// as any other start of the machine that asks them.
    ///
    /// [`Hello::homes`]: crate::link::membership::Hello::homes
    pub(in crate::link) fn asks_no_carry_back(
        &self,
        quest: &str,
        to: &str,
        back: &starts::Homing,
    ) -> Option<String> {
        let (here, other) = (&self.here, &self.other);
        let booked = self.carrying_back.booked;
        if to != here {
            return None;
        }
        let none = format!("{here} asks {other} to carry none of {quest}'s sessions back to it");
        let runs_on = "None was told to carry, and each runs on where it is";
        if self.worker && !booked {
            return Some(format!(
                "{none}: {here} hears {other} as a worker whose name no make of its own \
                 booked, and starts nothing such a worker asks but a gate, so each session \
                 would end on {other} and start nowhere. {runs_on}"
            ));
        }
        if let (true, Some(why)) = (self.worker, &back.unfenced) {
            return Some(format!(
                "{none}: {here} would start each that came back in the agent fence or a \
                 stricter one, and it would refuse a start in the agent fence as it stands \
                 now: {why}. So each session could end on {other} and start nowhere. {runs_on}"
            ));
        }
        if self.worker || !booked {
            return None;
        }
        match self.homed.here {
            Here::Unjudged | Here::Lasting => None,
            Here::Worker => Some(format!(
                "{none}: {here} made {other} for the person and declares itself a worker, so \
                 it would weigh what {other} asks as a worker's whenever {other} declares \
                 itself one too, and start none of them as this carry's arrival: each could \
                 end on {other} and start nowhere. {runs_on}"
            )),
            Here::Held => Some(format!(
                "{none}: {here} made {other} for the person and says it always reaches a \
                 network, and its node has given no answer of the networks it guards, so \
                 until one is read it can't tell that it would start them as this carry's \
                 arrival, and each could end on {other} and start nowhere. No order of this \
                 carry works until {here}'s node answers, which this end asks of it at \
                 each keep of the link until an answer comes; where none comes, ask whoever \
                 started {here}'s node. {runs_on}"
            )),
            Here::Asking | Here::Unsaid => Some(format!(
                "{none}: {here} made {other} for the person and has yet to say what it \
                 declares itself, and until it has it can't tell that it would start them \
                 as this carry's arrival, so each could end on {other} and start nowhere. \
                 Ask again in a moment. {runs_on}"
            )),
        }
    }

    /// The frame that asks the other machine, as ask `id`, to carry
    /// `quest` to `to`: `checked` as this end vouches the person asks
    /// it, and `asked` the program on this machine that does, and
    /// why, where one does.
    pub(in crate::link) fn asks_carry(
        id: u64,
        (quest, to): (String, String),
        checked: bool,
        asked: Option<crate::wire::ByAProgram>,
    ) -> Frame {
        Frame::Carry {
            ask: id,
            quest,
            to,
            checked,
            asked,
        }
    }

    /// Whether `start` is the arrival of a carry this end itself asked
    /// the other machine, a room this machine made, to make back to
    /// this one for the person (KP0L6A's 517e9fc5, 8 December 2026):
    /// the other end a worker by its way in; the start word for word
    /// a carry's arrival nobody ordered, from that
    /// machine, needing this one by name and saying nothing more
    /// ([`crate::carry::sibling_arrival`]), asked under a name of
    /// that machine's own ([`names_its_own`]); and a carry of its quest
    /// to this machine, which this machine's node said the person's
    /// own login asked, sent over this link within the hour and not
    /// yet answered, listed the session that arrives, or the quest
    /// itself for its own trees, and has let that arrival under no
    /// other name ([`CarryingBack::lets`]). A carry's steps ask each
    /// start before the carry is answered, so the ask in hand holds
    /// what the room may start to that one carry, for as long as it
    /// runs, and to the sessions this machine's own node held of
    /// that quest on that room as it asked, each once.
    ///
    /// A link made again between the ask and an arrival has an end
    /// that holds no ask. So where all of that holds but this end
    /// holds no ask in hand that listed the session, what this
    /// machine's node kept on disk of the carries it asked that
    /// machine back decides, read last
    /// ([`Places::asked_back_lets`]): the quest's handover is marked
    /// as taken from that machine, and an ask kept beside the mark,
    /// made within the hour and no later than now, listed the
    /// session and let its arrival under no other name. An ask in
    /// hand that listed the session and doesn't let it holds it
    /// under another name, and what is kept isn't asked. So a
    /// session listed and not yet arrived can be asked by that
    /// machine for the rest of the hour after its link dropped,
    /// once, as it could over the link that dropped.
    ///
    /// What holds the machine to its name is this node's own make: such a
    /// carry is asked of a worker only where a make of this node's booked
    /// its name, so its dial held the hello to that name before the machine
    /// linked ([`Self::asks_no_carry_back`]), and this reads it again. That
    /// dial proves no name as a key does, and it is what this machine asks
    /// its machines everything else by.
    ///
    /// Every other start of a worker's stays refused as it was: an
    /// agent on a machine starts nothing on the machine that made it, and
    /// this lets only what the person asked here. Which of the sessions
    /// listed arrives is the machine's word, as what its handover holds is.
    ///
    /// [`CarryingBack::lets`]: crate::link::asks::asked_back::CarryingBack::lets
    pub(in crate::link) fn carried_back(&self, start: &Start) -> bool {
        let now = tokio::time::Instant::now();
        let asked = crate::carry::sibling_arrival(start, &self.other, &self.here);
        let once = start.once.as_deref();
        let named = once.filter(|_| names_its_own(once, &self.other));
        self.worker
            && self.carrying_back.booked
            && named.zip(asked.ok()).is_some_and(|(once, asked)| {
                let arrives = (asked.arrives.quest, asked.arrives.session);
                let (quest, session) = arrives;
                let in_hand =
                    |one: &AskedBack| one.stands(quest, now) && one.lets.contains_key(session);
                // Read last, and only where no ask in hand listed it.
                let kept = || {
                    !self.carrying_back.asked.values().any(in_hand)
                        && self.places.as_ref().is_some_and(|places| {
                            places.asked_back_lets(&self.other, quest, (session, once))
                        })
                };
                asked.ordered.is_none() && (self.carrying_back.lets(arrives, once, now) || kept())
            })
    }

    /// Hands the arrival `start` of a carry this end asked back
    /// ([`Self::carried_back`]) to this machine's node, said unproven
    /// as any start over a node's dial is, and keeps the name it was
    /// asked under with the carry, so the session's arrival is let
    /// under no other ([`CarryingBack::let_under`]). The name is
    /// kept on disk first, with what this machine's node kept of
    /// the carry ([`Places::let_asked_back_under`]), whichever of
    /// the two let the arrival: one whose name can't be kept there
    /// is refused as one this end never handed on, so no link made
    /// again lets the session under a second name. The quest's own
    /// trees arrive with no session, so their mark as the person's
    /// carry is struck. A session's mark as the
    /// person's carry goes on as the machine said it, though no key proved
    /// the machine: this end's own ask listed the session, from its node's
    /// own record, and by reading the node, run at no home, a machine that
    /// keeps no maker then notes the session's cell, so it arrives as the
    /// cell it was, its address there an alias of it. Which cell that is a
    /// file in the machine's handover says, which the machine's sessions
    /// can write: one a session here that has not ended goes by stands as
    /// none, and the node's log says which cell each carried session stands
    /// as. One that declares no fence is handed on declaring the agent
    /// fence, a session's and the quest's own trees' alike: a machine a
    /// person works on starts a link's relay as the person's, in the fence
    /// it declares and no other, and an agent on the machine wrote the
    /// handover the arrival reads and the session takes up. One that
    /// declares a fence keeps it. What that fence holds is the node's: by
    /// reading it, a node that holds its fences runs the whole arrival
    /// within the fence's launcher, and one whose pi fences itself lays
    /// none, so there the arrival's steps before pi read that handover as
    /// the node's own account and only pi is fenced. The machine's look
    /// ahead weighed the arrival as it declared it, before this raised it,
    /// so the carry is asked only where this machine's node said it would
    /// start one in the agent fence as it stood then
    /// ([`Self::asks_no_carry_back`]); one that can't by the time the
    /// arrival comes refuses it here, its session ended on the machine.
    ///
    /// [`CarryingBack::let_under`]: crate::link::asks::asked_back::CarryingBack::let_under
    pub(in crate::link) fn answer_back(&mut self, ask: u64, mut start: Start) {
        let machine = &self.other;
        let arrival = crate::carry::unordered_arrival(&start.command);
        let (session, quest) = arrival.map_or(("", ""), |one| (one.session, one.quest));
        let own = session == quest;
        let what = if own {
            format!("{quest}'s own trees")
        } else {
            format!("{session} in {quest}")
        };
        let kept = (self.places.as_ref())
            .zip(start.once.as_deref())
            .map_or(Ok(()), |(places, once)| {
                places.let_asked_back_under(machine, quest, (session, once))
            });
        if let Err(error) = kept {
            let opens = if self.said.seats {
                crate::wire::NOTHING_STARTED
            } else {
                ""
            };
            let here = &self.here;
            let why = format!(
                "the name it was asked under can't be kept with the carry back {here} \
                 asked: {error}"
            );
            said!(
                "carry: refused the arrival of {what} that {machine} asked for a carry back: {why}"
            );
            let refused = Err(format!(
                "{opens}{here} starts no arrival for {machine}: {why}"
            ));
            // A link that dropped meanwhile has nobody to answer.
            let _ = self.answering.send((ask, refused));
            return;
        }
        if let Some(once) = start.once.as_deref() {
            let now = tokio::time::Instant::now();
            self.carrying_back.let_under((quest, session), once, now);
        }
        said!(
            "carry: let {machine}, a room this machine asked to carry {quest} back for the \
             person, ask the arrival of {what}"
        );
        start.carries &= !own;
        start
            .work
            .fence
            .get_or_insert(crate::placement::DeclaredFence {
                kind: crate::placement::FenceKind::Fence,
                from: crate::placement::FenceFrom::Default,
            });
        self.hand_on(ask, start);
    }

    /// Takes out of `told`, the carries the end that made this machine
    /// told it, each of `asked`'s quest from the machine at the other end
    /// that was ordered no later than this machine last took that quest
    /// back from that machine ([`Places::taken_back`]), and answers when
    /// that was, as it was read, for the mark to be made against
    /// ([`Places::take_for_a_carry_as_judged`]), and why none of those
    /// lets the arrival, where any was taken out: when the newest of
    /// them was ordered and when the quest was taken back, the first
    /// by the clock of the machine that ordered it and the second by
    /// this one's, weighed with no allowance between them.
    pub(in crate::link) fn spent_by_a_take_back(
        &self,
        places: &Places,
        told: &mut BTreeMap<String, Vec<Value>>,
        asked: &crate::carry::SiblingArrival<'_>,
    ) -> Result<(Option<jiff::Timestamp>, Option<String>), String> {
        let (machine, here) = (&self.other, &self.here);
        let quest = asked.arrives.quest;
        let taken_back = places.taken_back(machine, quest).map_err(|error| {
            format!(
                "when {here} last took {quest} back from {machine} can't be read: {error}; \
                 taking {quest} back from {machine} again on {here} (`mycelium unshare {quest} \
                 --from {machine}`) writes it anew, and passes over each carry ordered before \
                 then"
            )
        })?;
        let Some(at) = taken_back else {
            return Ok((None, None));
        };
        let spent = crate::carry::told_after(told, quest, machine, at).map(|ordered| {
            format!(
                "a carry of {quest} from {machine} that the end that made {here} told of is \
                 passed over: it was ordered at {ordered}, no later than {here} took that \
                 hypha back from {machine} at {at}, each by its own machine's clock (mycelium \
                 unshare --from)"
            )
        });
        Ok((taken_back, spent))
    }

    /// Carries `quest`'s sessions off this machine to `to` as the other
    /// end asks for the person, away from the link's own work, since it
    /// waits minutes for them to end: only when the other end is proven
    /// to be its machine and its node `checked` the person asked, so no
    /// agent there carries a session here, and never as anyone but the
    /// person.
    ///
    /// Where the other end is also the machine kept as the one that
    /// made this one ([`Places::maker`]), the end says of the carry's
    /// tell and takes, as it puts them to its own node, that a link
    /// proved them ([`crate::carry::through::for_a_link`]): the word
    /// by which a node that takes no asker for the person may tell
    /// this carry from an agent's. A sibling machine is refused the carry
    /// before this, as any worker is, unless its hello says its way in
    /// releases this machine and that word stands, which it doesn't where
    /// the record names another ([`weighed`]), and the far end of a line
    /// this node dialled as one no key proved; any other machine a key
    /// proved carries as before, with no such word, a sibling whose word
    /// stands among them. A carry back to the machine that made this one is
    /// refused before the node is asked anything
    /// ([`Self::starts_nowhere_back`]). A record of the maker that can't be
    /// read, or that names none, vouches for none. Where none is kept as a
    /// link opens, the first end a key proved to say it made this machine
    /// is kept, a machine beside this one as readily as its maker, which
    /// writing the record as the machine is made closes.
    ///
    /// One that says who `asked` it in the person's place is no
    /// person's carry, and is handed to this machine's node whole
    /// ([`Self::carry_asked`]).
    ///
    /// [`weighed`]: crate::link::weighed
    pub(in crate::link) fn carry(
        &self,
        ask: u64,
        (quest, to): (String, String),
        checked: bool,
        asked: Option<crate::wire::ByAProgram>,
    ) {
        if let Some(asked) = asked {
            if asked.starter.is_some() {
                return self.starters_carry(ask, (quest, to), checked, asked);
            }
            return self.carry_asked(ask, (quest, to), checked, asked);
        }
        let answering = self.answering.clone();
        let hands = if !self.proven {
            Err(format!(
                "{} carries a session only when asked over a link its key proved, which \
                 this one isn't",
                self.here
            ))
        } else if !checked {
            Err(format!(
                "{} didn't say it saw the person ask, so {} carries none of {quest}'s \
                 sessions for it",
                self.other, self.here
            ))
        } else if let Some(why) = self.starts_nowhere_back(&quest, &to) {
            Err(why)
        } else {
            self.node
                .clone()
                .zip(
                    self.exchange
                        .as_ref()
                        .map(|exchange| exchange.places().clone()),
                )
                .ok_or_else(|| format!("{} carries no sessions over this link", self.here))
        };
        let (node, places) = match hands {
            Ok(hands) => hands,
            Err(why) => {
                let (asked, outcome) = (
                    format!("carry {quest} to {to}"),
                    format!(", refused: {why}"),
                );
                said!("{}", asked_said(&self.other, &self.here, &asked, &outcome));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let asked = format!("carry {quest} to {to}");
        let vouched = self.vouches_for_its_maker();
        let outcome = if vouched {
            ", for the person, said proven to its node as asked by the machine that made it"
        } else {
            ", for the person"
        };
        said!("{}", asked_said(&self.other, &self.here, &asked, outcome));
        let (here, guarded) = (self.here.clone(), self.guarded.now());
        tokio::spawn(async move {
            let reply = starts::carry(node, places, here, (quest, to, vouched), guarded).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Hands this machine's node the carry of `quest`'s one session here to
    /// `to` that a program on the other end's machine `asked`, away from
    /// the link's own work: one ask ([`crate::wire::Request::CarryAsked`])
    /// naming the other end as the machine that asks, which the node judges
    /// for itself and answers once its session is told or refused. This end
    /// runs no step of such a carry. What it gives: a program on the
    /// machine that made two machines moves a session between them with
    /// nothing of the person's hand.
    ///
    /// Taken only from the machine kept as the one that made this
    /// one, over a link a key a hand pinned proved
    /// ([`Self::vouches_for_its_maker`]), with that test's window,
    /// or from a machine beside this one held to its name
    /// ([`Self::beside_by_its_name`]), which the node takes only as
    /// root's file here names it; and never said with `checked`: no
    /// node both saw the person ask and asks for a program, so one
    /// that says both is refused whole, not carried as either. Any
    /// other worker is refused the frame before this. Each refusal
    /// is answered before the node is asked anything. One that names
    /// the starter of a lane never comes here ([`Self::starters_carry`]).
    fn carry_asked(
        &self,
        ask: u64,
        (quest, to): (String, String),
        checked: bool,
        asked: crate::wire::ByAProgram,
    ) {
        let answering = self.answering.clone();
        let (here, other) = (&self.here, &self.other);
        let beside = self.beside_by_its_name();
        let refused = if !(self.proven || beside) {
            Some(format!(
                "{here} carries a session only when asked over a link its key proved, which \
                 this one isn't"
            ))
        } else if checked {
            Some(format!(
                "{other} said both that it saw the person ask and that a program of its own \
                 asks, so {here} carries none of {quest}'s sessions for it"
            ))
        } else if !(beside || self.vouches_for_its_maker()) {
            Some(format!(
                "{here} carries a session at a program's asking only for the machine that \
                 made it or one beside it held to its name, and reads {other} as neither \
                 over this link: ask on one of those"
            ))
        } else {
            None
        };
        let said = format!("carry {quest} to {to}");
        let node = match (refused, self.node.clone()) {
            (None, Some(node)) => Ok(node),
            (None, None) => Err(format!("{here} carries no sessions over this link")),
            (Some(why), _) => Err(why),
        };
        let node = match node {
            Ok(node) => node,
            Err(why) => {
                let outcome = format!(", for a program there, refused: {why}");
                said!("{}", asked_said(other, here, &said, &outcome));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let whose = if beside {
            "a machine beside"
        } else {
            "the machine that made"
        };
        let outcome = format!(", for a program there, handed to its node as asked by {whose} it");
        said!("{}", asked_said(other, here, &said, &outcome));
        let carry = crate::wire::CarryAsked {
            quest,
            to,
            from: other.clone(),
            asked,
        };
        tokio::spawn(async move {
            let reply = starts::carry_asked(node, Request::CarryAsked(carry)).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Why a carry of `quest`'s sessions to `to`, asked for the
    /// person, is refused before this machine's node is asked
    /// anything, if it is: this machine declares itself a worker, or
    /// has yet to say what it declares, and `to` is the other end,
    /// the machine kept as having made this one, which a key a hand
    /// pinned proved ([`Self::vouches_for_its_maker`]), and whose
    /// hello doesn't say `homes` ([`Hello::homes`]). Such a machine
    /// hears a room it made as a worker by its way in, and its end
    /// starts nothing a worker asks but a gate
    /// ([`Self::refused_of_worker`]): each session told to carry
    /// would end here, its start there be refused, and it would run
    /// nowhere, its files in the handover (KP0L6A's 517e9fc5, 8
    /// December 2026). So none is told, and the refusal says each
    /// runs on. The machine is named as this link holds it, never as
    /// the ask says it.
    ///
    /// One that says `homes` starts the arrivals of the carry it
    /// asked ([`Self::carried_back`]), so its carry goes to the node.
    ///
    /// This end can't tell how the other reached it, so a machine
    /// made for the person that declares itself a worker is refused
    /// as an agents' machine is by a maker that doesn't say `homes`, though
    /// that machine's end would start its sessions. One that declares
    /// itself no worker is refused
    /// nothing here, and neither is a carry to any other machine, nor
    /// one asked by an end this one doesn't vouch for: each is judged
    /// as before.
    ///
    /// [`Hello::homes`]: crate::link::membership::Hello::homes
    fn starts_nowhere_back(&self, quest: &str, to: &str) -> Option<String> {
        let (here, made) = (&self.here, &self.other);
        let may_be_a_worker = !matches!(self.homed.here, Here::Unjudged | Here::Lasting);
        let starts_none = !self.said.homes;
        (may_be_a_worker && to == made && starts_none && self.vouches_for_its_maker()).then(|| {
            format!(
                "{here} carries none of {quest}'s sessions back to {made}, the machine that \
                 made it: {made} starts nothing a worker asks but a gate, so where it hears \
                 {here} as one each session would end on {here} and start nowhere. None was \
                 told to carry, and each runs on where it is"
            )
        })
    }
}
