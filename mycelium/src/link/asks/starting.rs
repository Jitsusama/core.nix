//! The starting of a session another machine asks: which starts an
//! end answers and how each is let, the arrival of a carried session
//! and the mark it is let on, a gate's start, and the handing of a
//! start to this machine's node; and with them whether this end
//! vouches that the other end made this machine, which other asks
//! read too, here and in the folder above, and the writing of each
//! answer that crosses as a start's does.

use crate::gate::Gates;
use crate::link::asks::roads;
use crate::link::starts::Starting;
use crate::link::tally::Counted;
use crate::link::{End, Frame, Refused, hyphae, membership, node_away, send, starts};
use crate::share::exchange::{Exchange, GIFTS_WAIT, Marking, Places};
use crate::store::Store;
use crate::wire::{Reply, Response, Start, Started};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWrite;
use tokio::sync::mpsc;

/// How many arrivals of the other end's a link's end makes the
/// marks of at once ([`End::hand_on_marked`]). Each may hold a thread
/// that blocks for as long as a person's word waits on this machine's
/// gifts; one asked while as many are made waits its turn, which
/// takes no thread.
pub(in crate::link) const MARKS_AT_ONCE: usize = 4;

/// How many rounds of marks the arrivals a link's end keeps in hand
/// make, [`MARKS_AT_ONCE`] at a time ([`MARKS_IN_HAND`]).
const MARK_ROUNDS: u32 = 4;

/// How many arrivals of the other end's a link's end keeps in hand
/// at most, their marks being made or waiting their turn
/// ([`End::hand_on_marked`]). A room carries its sessions one after
/// another, and several carries at once ask a few together, so one
/// past this many is a room repeating itself while the gifts are
/// stuck: it is refused, to be carried again. With the gifts stuck
/// the last in hand is refused once each round before it has waited
/// for them as long as a person's word does.
pub(in crate::link) const MARKS_IN_HAND: usize = MARKS_AT_ONCE * MARK_ROUNDS as usize;

// The last arrival in hand is answered, with the gifts stuck, inside
// half of what the room that asked it waits for a start's answer.
const _: () = assert!(
    GIFTS_WAIT.saturating_mul(MARK_ROUNDS).as_secs() * 2 <= starts::START_ANSWERED_WITHIN.as_secs()
);

/// What hands a start the other end asked to this machine's node,
/// as its link stood when it was let ([`End::handing`]).
pub(in crate::link) struct Handing {
    /// This machine's node's socket, where this link hands it starts.
    node: Option<PathBuf>,
    /// This machine, and the one at the other end.
    named: (String, String),
    /// Whether this end's key proved the other end or a pinned key
    /// proved it a sibling room, and whether it is the machine kept
    /// as having made this one.
    pub(in crate::link) said: (bool, bool),
    /// Where the link's loop takes the answer from, to write it.
    answering: mpsc::UnboundedSender<(u64, Reply)>,
    /// What holds the start while this machine's node is away.
    away: node_away::Away,
    /// When the start's asker stops waiting, where its frame said.
    until: Option<tokio::time::Instant>,
}

impl Handing {
    /// Hands `start` to the node and answers `ask` with what came of
    /// it, or that this link starts nothing where it hands its node
    /// none. A start that names itself and that no node was there
    /// to take is held until the node is back and handed on then,
    /// once ([`node_away::Away::back`]): nothing of it left this
    /// link, so nothing can have started. One the node was asked is
    /// never held, whatever came of it, and neither is one held
    /// already.
    pub(in crate::link) async fn hand(self, ask: u64, start: Start) {
        let Some(node) = self.node.clone() else {
            let refused = Err(format!("{} starts nothing over this link", self.named.0));
            // The link outlives this call, so its loop is there to send it.
            let _ = self.answering.send((ask, refused));
            return;
        };
        // Read before the node is tried, so one that came back just
        // after is seen as back.
        let (seen, named) = (self.away.seen(), start.once.is_some());
        let (to, from) = (node.clone(), self.named.clone());
        let reply = match starts::answer(to, from, start.clone(), self.said).await {
            Ok(reply) => reply,
            Err(starts::NoNode(why)) => {
                let began = tokio::time::Instant::now();
                let most = node_away::held_most(named, self.until);
                let fared = self.away.back(seen, most).await;
                self.says_held(fared, began.elapsed(), &why);
                if fared == node_away::Held::Back {
                    starts::answer(node, self.named, start, self.said)
                        .await
                        .unwrap_or_else(|starts::NoNode(why)| Err(why))
                } else {
                    Err(why)
                }
            }
        };
        // Only this end's own refusal says that nothing started
        // ([`End::answer_arrival`]): whatever its node answers
        // of a start handed on, the start may have begun. So
        // for every end and every start, whatever its hello
        // said: the one word a node could change is one that
        // opens so, and none in this tree does.
        let reply = reply.map_err(|why| {
            if crate::wire::nothing_started(&why) {
                format!("its node answered: {why}")
            } else {
                why
            }
        });
        // A link that dropped meanwhile has nobody to answer.
        let _ = self.answering.send((ask, reply));
    }

    /// Says on the log how a start no node was there to take
    /// `fared`, `held` so long, where it would be refused as `why`:
    /// each start that was held, since a link holds few, and of
    /// those refused with no hold only the first until a node
    /// answers here again ([`node_away::Away::says`]), since the far
    /// end sets how many of those there are. Nothing is said for a
    /// link that holds nothing, as before any start was held.
    fn says_held(&self, fared: node_away::Held, held: Duration, why: &str) {
        use node_away::Held;
        let (asker, held) = (&self.named.1, held.as_millis());
        let unheld = match fared {
            Held::Never => return,
            Held::Back => {
                said!(
                    "mycelium: a start {asker} asked was held {held} ms while this \
                     machine's node was away, and is handed on now that it is back"
                );
                return;
            }
            Held::Late { back: false } => {
                said!(
                    "mycelium: a start {asker} asked is refused after {held} ms, since \
                     this machine's node is away: {why}"
                );
                return;
            }
            Held::Late { back: true } => {
                said!(
                    "mycelium: a start {asker} asked is refused after {held} ms: this \
                     machine's node is back, and the start's turn among those held for \
                     it came too late: {why}"
                );
                return;
            }
            Held::Unnamed => "it names nothing and its asker said no wait, so nothing would \
                              find it again"
                .to_owned(),
            Held::Brief(left) => format!(
                "its asker waits only {} ms more, too little for a hold",
                left.as_millis()
            ),
            Held::Gone(away) => format!(
                "its node has been away {} s, too long to be restarting",
                away.as_secs()
            ),
            Held::Full => format!(
                "this link holds {} starts for its node already",
                node_away::HELD_MOST
            ),
        };
        if self.away.says() {
            said!(
                "mycelium: a start {asker} asked while this machine's node is away is \
                 refused and not held, since {unheld}; no more is said of such starts \
                 until a node answers here: {why}"
            );
        }
    }

    /// Answers `ask` that its arrival is refused for a mark this end
    /// didn't make, and why, in words that open as `opens`, and says
    /// so on the log. `what` says which the mark was for, a carry or
    /// its seat's own, since what mends the refusal differs: a carry
    /// is carried again, a seat's own waits on a person.
    fn refuse_unmarked(&self, ask: u64, opens: &str, what: &str, error: &str) {
        let (here, machine) = &self.named;
        let why = format!(
            "its hypha's handover can't be marked here as taken from {machine} for {what}: \
             {error}"
        );
        said!("carry: refused an arrival {machine}, a sibling room, asked: {why}");
        let refused = Err(format!(
            "{opens}{here} starts no arrival for {machine}: {why}"
        ));
        // A link that dropped meanwhile has nobody to answer.
        let _ = self.answering.send((ask, refused));
    }
}

/// Why an arrival a room beside asked starts nothing here.
#[derive(Debug)]
pub(in crate::link) struct Unlet {
    /// What the asking room is told.
    pub(in crate::link) told: String,
    /// What this machine's log keeps besides: what this machine holds
    /// of the quest, or couldn't read. The asking room isn't told it,
    /// so its answer reads the same whatever is held here, as what
    /// a room beside is answered of a quest does
    /// ([`hyphae::reaches_beside`]).
    pub(in crate::link) kept: Option<String>,
}

impl From<String> for Unlet {
    fn from(told: String) -> Self {
        Self { told, kept: None }
    }
}

/// Why a seat's own arrival isn't let.
#[derive(Debug)]
enum NotItsOwn {
    /// By what the arrival says of itself, which its asker said and
    /// so may be told.
    Said(String),
    /// By what this machine keeps or couldn't read, which goes to its
    /// log alone.
    Kept(String),
}

/// The gates this machine answers its workers, if its node names any.
pub(in crate::link) fn gates_of(starting: Option<&Starting>) -> Option<Arc<Gates>> {
    starting.and_then(|starting| starting.gates.clone())
}

impl<S: Store> End<S> {
    /// How a start numbered `ask` is refused an end weighed as a worker
    /// is: a worker beside this one that nothing proved is told that,
    /// with which proof is wanting and, but for one that
    /// [`Self::waits_on_a_way`] has words for, what a session that
    /// meets the refusal tells ([`Self::wants_proof`]), and any
    /// other is refused as all else it asks is ([`Self::refused`]).
    pub(in crate::link) fn start_refused(&self, ask: u64) -> Refused {
        if self.worker || !self.homed.siblings() {
            return self.refused(ask, self.starts_nothing_for());
        }
        let (here, other, wants) = (&self.here, &self.other, self.wants_proof());
        Refused::Answered(Box::new(Frame::Started {
            ask,
            reply: Err(format!(
                "{here} starts nothing for {other}, a worker no pinned key proved to it: {wants}"
            )),
        }))
    }

    /// Whether a worker's start that is no arrival is judged as it's
    /// answered: a gate, of an end that answers them, or a sibling
    /// room's whole start, of an end that answers no gates.
    pub(in crate::link) fn gated_or_beside(&self) -> bool {
        (self.gates.is_some() && self.hears_a_worker()) || self.starts_for_a_sibling()
    }

    /// Whether a start the other end asks goes whole to this machine's
    /// node, though the other is heard as a worker: it is a sibling a
    /// pinned key proved, and this end answers no worker's gates,
    /// since one that does answers each worker by them alone
    /// ([`Self::answer_gate`]). Only an end its node dialled ever
    /// holds gates, so one a link came in by takes a sibling's start
    /// whole whatever gates its machine answers elsewhere. Nothing
    /// else such an end asks is let in by this.
    pub(in crate::link) const fn starts_for_a_sibling(&self) -> bool {
        self.gates.is_none() && self.hears_a_proven_sibling()
    }

    /// Whether this end vouches that the other end's machine made
    /// this one, as it says of each start it hands its node and of
    /// each run it hands on as a proven machine's (`made`); a run
    /// weighed as a sibling room's is never said so, whatever the
    /// record names. The link's key proved that machine, and the
    /// record of this machine's maker names it, read as each is
    /// handed on, since a hand may have mended it since. A record
    /// that can't be read, or that names none or another, vouches
    /// for none, and so does a link that shares nothing, which keeps
    /// no such record. It is the test a carry is said `proven` by
    /// ([`Self::carry`]), with its window: where none is kept as a
    /// link opens, the first end a key proved to say it made this
    /// machine is kept, a room beside this one as readily as its
    /// maker, which writing the record as the machine is made
    /// closes. A key a way pinned vouches for none either
    /// ([`membership::FromAWay`]): the record names a machine, and
    /// such a key under that name is the word of whichever machine
    /// passed the way on, where the maker's own a hand pinned.
    pub(in crate::link) fn vouches_for_its_maker(&self) -> bool {
        self.proven
            && self.pinned == membership::Pinned::ByAHand
            && self.exchange.as_ref().is_some_and(|exchange| {
                let made = exchange.places().maker().ok().flatten();
                made.is_some_and(|made| made == self.other)
            })
    }

    /// Answers a start the other end asks, the arrival of a carry
    /// a sibling room asks ([`Self::answer_arrival`]) or any other
    /// ([`Self::answer_start`]), keeping first how long its asker
    /// still waits, where its frame said `within` in milliseconds,
    /// for its handing to read ([`Self::handing`]), counted from
    /// when the frame was read off the link and not from now: it
    /// may have waited its turn behind shares since. A wait too
    /// long to count is kept as none said.
    pub(in crate::link) fn hear_start(&mut self, ask: u64, start: Start, within: Option<u64>) {
        let read = self.starts_read.heard(ask);
        let within = within.map(Duration::from_millis);
        self.start_until = within.and_then(|within| read.checked_add(within));
        if self.asks_an_arrival(&start) {
            self.answer_arrival(ask, start);
        } else {
            self.answer_start(ask, start);
        }
    }

    /// Answers a start the other end asks that is no arrival of a
    /// carry. A proven sibling room's goes whole to this machine's
    /// node ([`Self::starts_for_a_sibling`]), never as the person's
    /// carry: a sibling's word is no carry's but for the arrival its
    /// maker told of ([`Self::answer_arrival`]). A worker's is
    /// answered by the gates alone ([`Self::answer_gate`]), but for
    /// the arrival of a carry this end asked back
    /// ([`Self::answer_back`]) and a lane it sprouts here
    /// ([`Self::answer_sprouted`]); any other's goes whole to the node.
    fn answer_start(&mut self, ask: u64, mut start: Start) {
        if self.carried_back(&start) {
            self.answer_back(ask, start);
        } else if self.sprouts_as_its_worker(&start) {
            self.answer_sprouted(ask, start);
        } else if self.starts_for_a_sibling() {
            start.carries = false;
            self.answer(ask, start);
        } else if self.hears_a_worker() {
            self.answer_gate(ask, &start);
        } else {
            self.answer(ask, start);
        }
    }

    /// Hands a start the other end asks of this machine to its node, away
    /// from the link's own work, since starting waits on the holder. Its
    /// mark as the person's carry passes only where the other end is
    /// proven to be its machine, since the node reads the carry's cell as
    /// that machine's word. A sibling a pinned key proved is said to the
    /// node as proven for its start, whichever of the two proved it
    /// ([`Self::hears_a_proven_sibling`]): for a start alone, that
    /// word means the key a link came in by or this node's dial of a
    /// line of its SSH file, and the node takes either as an agent's
    /// start where no person works.
    fn answer(&self, ask: u64, mut start: Start) {
        start.carries &= self.proven;
        self.hand_on(ask, start);
    }

    /// Hands `start` to this machine's node as it stands, its mark as
    /// the person's carry with it ([`Self::answer`]). Beyond a link
    /// its key proved, only a sibling room's arrival goes so, of a
    /// carry its maker told of or of a seat's own for a quest its
    /// maker gave that room ([`Self::answer_arrival`]): the word
    /// that lets it is the machine's that made this one, not the
    /// room's, whichever pinned key proved the room. It is said
    /// `made` where the other end is the machine kept as having made
    /// this one ([`Self::vouches_for_its_maker`]), which no room
    /// beside this one is while the record names its maker.
    pub(in crate::link) fn hand_on(&self, ask: u64, start: Start) {
        tokio::spawn(self.handing().hand(ask, start));
    }

    /// What hands a start to this machine's node and answers the
    /// other end with what came of it ([`Self::hand_on`]), read off
    /// this link now so the handing can be done later, away from it.
    pub(in crate::link) fn handing(&self) -> Handing {
        let sibling = self.hears_a_proven_sibling();
        Handing {
            node: self.node.clone(),
            named: (self.here.clone(), self.other.clone()),
            said: (self.proven || sibling, self.vouches_for_its_maker()),
            answering: self.answering.clone(),
            away: self.away.clone(),
            until: self.start_until,
        }
    }

    /// Makes `marking`, the mark the arrival `ask` asked is let on,
    /// and then hands `start` on ([`Self::hand_on`]), away from this
    /// link's own work: the mark is made holding this machine's
    /// gifts, which may be another's for as long as a person's word
    /// waits on them, and an end a node dials answers where that
    /// node serves every link and client. A mark that can't be made
    /// refuses the arrival as one this end never handed on. Four
    /// marks are made at once ([`MARKS_AT_ONCE`]); an arrival asked
    /// meanwhile waits its turn, and one asked while this end keeps
    /// as many in hand as it may ([`MARKS_IN_HAND`]) is refused. The
    /// log says which it was once the mark is made or refused, as
    /// `arrival` names it.
    fn hand_on_marked(&self, ask: u64, start: Start, arrival: String, marking: Marking) {
        let opens = if self.said.seats {
            crate::wire::NOTHING_STARTED
        } else {
            ""
        };
        let handing = self.handing();
        let what = if marking.is_a_sessions_own() {
            "its seat's own"
        } else {
            "a carry"
        };
        let Ok(place) = Arc::clone(&self.marks_in_hand).try_acquire_owned() else {
            let named = arrival
                .split_once(", ")
                .map_or(&*arrival, |(named, _)| named);
            // A carry is carried again; a seat asks its own again.
            let again = if marking.is_a_sessions_own() {
                "ask"
            } else {
                "carry"
            };
            let waiting = format!(
                "{MARKS_IN_HAND} arrivals {} asked already wait for their marks here, as many \
                 as this end keeps in hand, so {named} is refused: {again} it again once one \
                 has ended",
                self.other
            );
            return handing.refuse_unmarked(ask, opens, what, &waiting);
        };
        let turns = Arc::clone(&self.marks);
        tokio::spawn(async move {
            // Its turn comes as an earlier mark is made or refused, and
            // waiting for it takes no thread. The turns are never
            // closed, so one always comes.
            let turn = turns.acquire_owned().await;
            let marked = tokio::task::spawn_blocking(move || marking.make()).await;
            // Its turn and its place are another arrival's once its
            // mark is made or refused: handing the start on blocks no
            // thread.
            drop((turn, place));
            let marked = match marked {
                Ok(marked) => marked.map_err(|error| error.to_string()),
                Err(stopped) => Err(format!("the marking stopped: {stopped}")),
            };
            match marked {
                Ok(()) => {
                    let machine = &handing.named.1;
                    said!("carry: let {machine}, a sibling room, ask {arrival}");
                    handing.hand(ask, start).await;
                }
                Err(error) => handing.refuse_unmarked(ask, opens, what, &error),
            }
        });
    }

    /// Whether `start` is one a sibling room asks that opens as a
    /// carried session's arrival does: the other end is no worker of
    /// this machine's by its way in, and both machines have said they
    /// declare themselves workers ([`Homed::siblings`]). Such a start
    /// is weighed as an arrival and let or refused as one
    /// ([`Self::answer_arrival`]); every other start of such an end is
    /// let only where a pinned key proved it
    /// ([`Self::starts_for_a_sibling`]), and each of an end yet to say
    /// what it is is refused as before.
    ///
    /// [`Homed::siblings`]: crate::link::Homed::siblings
    pub(in crate::link) fn asks_an_arrival(&self, start: &Start) -> bool {
        !self.worker && self.homed.siblings() && crate::carry::opens_as_an_arrival(&start.command)
    }

    /// Answers the arrival of a carried session a sibling room asks
    /// ([`Self::asks_an_arrival`]): handed to this machine's node
    /// whole, its mark as the person's carry with it
    /// ([`Self::hand_on`]), whatever gates this end answers, where a
    /// pinned key proved that room, the key its link came in by or
    /// this node's dial of a line of its SSH file
    /// ([`Self::hears_a_proven_sibling`]), the start is a carry's arrival
    /// from it and nothing more ([`crate::carry::sibling_arrival`]),
    /// and the end that made this machine told of that carry within
    /// the hour ([`crate::carry::told_by_its_maker`]): only what the
    /// machine kept as having made this one told is read
    /// ([`Places::maker`]), so a marked line of any other end lets
    /// nothing, and none is let where the link shares no quests and
    /// so keeps no such machine. On that word
    /// this end first marks the quest's handover as taken from that
    /// room for a carry
    /// ([`Places::take_for_a_carry`]), so that room's files of it
    /// cross this link; the mark is this end's to make and never the
    /// asking room's. One that misses
    /// any of these, or whose mark can't be made, is refused saying
    /// which, never started narrower,
    /// and the log says either way, naming the room that asked and,
    /// where it is let, on whose word, as the end or the machine
    /// that made this one and never by name. The log's words are
    /// this end's own but for a quest and a session, each held to an
    /// id's letters, and who it says ordered it: a cell's address,
    /// or the asking room's node by that room's name, which the line
    /// says already. What this machine's node then answers of one
    /// let goes to the room that asked.
    ///
    /// Where the room's end said it carries a seat's own arrival
    /// (`seats` in its hello), one its maker told of no carry that
    /// lets it is let on that maker's other word
    /// ([`Self::let_as_a_sessions_own`]), the log saying what the told
    /// carries missed beside it, and the mark is made on that word
    /// as on a told carry's: bounded by no hour and outliving it,
    /// until a person takes the quest back from that room here,
    /// which holds against every such ask after
    /// ([`Places::given_by_hand_since`]).
    /// Each refusal here opens with
    /// [`NOTHING_STARTED`](crate::wire::NOTHING_STARTED): this end
    /// refuses before its node is handed anything, so this ask
    /// started nothing and never will, which is said of no earlier
    /// ask of the same start. An end that
    /// said no such thing is answered word for word as before, but
    /// for what its node answers in those very words
    /// ([`Self::hand_on`]). The refusals of an arrival made elsewhere
    /// hand nothing on and are worded as they were: of one asked
    /// before both ends said what they declare, or over a link that
    /// hands its node nothing and so declares nothing
    /// ([`Self::asks_an_arrival`]), and of a node that can't be
    /// reached.
    fn answer_arrival(&self, ask: u64, start: Start) {
        let (machine, here) = (&self.other, &self.here);
        match self.arrival_let_by(&start) {
            Ok((arrival, marking)) => self.hand_on_marked(ask, start, arrival, marking),
            Err(Unlet { told: why, kept }) => {
                let besides = kept.map(|kept| format!(", and {kept}")).unwrap_or_default();
                said!("carry: refused an arrival {machine}, a sibling room, asked: {why}{besides}");
                // Only to an end that reads the words: nothing was
                // handed to this machine's node, so nothing started.
                let opens = if self.said.seats {
                    crate::wire::NOTHING_STARTED
                } else {
                    ""
                };
                let refused = Err(format!(
                    "{opens}{here} starts no arrival for {machine}: {why}"
                ));
                // The link outlives this call, so its loop is there to send it.
                let _ = self.answering.send((ask, refused));
            }
        }
    }

    /// Judges the arrival of a carried session `start` asks of this
    /// end for the sibling room at its other end, as
    /// [`Self::answer_arrival`] says, marking nothing and handing
    /// nothing on: the arrival as the log names it, on whose word,
    /// with the mark to make before it is handed on; or why it is
    /// refused. Apart, so an arrival weighed before its carry
    /// ([`Self::weigh`]) is judged by the very steps one asked is.
    pub(in crate::link) fn arrival_let_by(
        &self,
        start: &Start,
    ) -> Result<(String, Marking), Unlet> {
        let (machine, here) = (&self.other, &self.here);
        if self.hears_a_proven_sibling() {
            let asked = crate::carry::sibling_arrival(start, machine, here).map_err(Unlet::from);
            asked.and_then(|asked| {
                // Read only for a proven room's whole arrival, so one
                // refused sooner costs no read of what was told.
                let shares = self.exchange.as_ref().map(Exchange::places);
                let places = shares.ok_or_else(|| {
                    format!("this link shares no hyphae, so it reads no end as having made {here}")
                })?;
                let made = places
                    .maker()
                    .map_err(|error| format!("which end made {here} can't be read: {error}"))?
                    .filter(|made| !made.is_empty())
                    .ok_or_else(|| format!("{here} keeps no end as the one that made it"))?;
                let mut told = self.store.told_carries();
                told.retain(|teller, _| *teller == made);
                let (taken_back, spent) = self.spent_by_a_take_back(places, &mut told, &asked)?;
                let now = jiff::Timestamp::now();
                let told_of = crate::carry::told_by_its_maker(&told, &asked, here, now);
                // What the rest missed is said beside the one passed
                // over, which let nothing whatever they missed.
                let passed = |untold: String| match &spent {
                    Some(over) => format!("{over}; past it, {untold}"),
                    None => untold,
                };
                let (word, own) = match told_of.map_err(passed) {
                    Ok(_) => {
                        let word = "on the word of the end that made this machine, which told \
                                    of its carry"
                            .to_owned();
                        (word, false)
                    }
                    Err(untold) if self.said.seats => {
                        match self.let_as_a_sessions_own(places, start, &asked, taken_back) {
                            Ok(word) => (format!("{word}; {untold}"), true),
                            Err(NotItsOwn::Said(why)) => {
                                return Err(format!("{untold}, and {why}").into());
                            }
                            Err(NotItsOwn::Kept(why)) => {
                                let kept = Some(why);
                                return Err(Unlet { told: untold, kept });
                            }
                        }
                    }
                    Err(untold) => return Err(untold.into()),
                };
                let (quest, session) = (asked.arrives.quest, asked.arrives.session);
                // A seat's own is held to a person's gift since a
                // taking back, looked for again as the mark is made;
                // and the mark is made away from this link's work
                // ([`Self::hand_on_marked`]).
                let marking = self.marking_let(places, quest, taken_back, own);
                let arrival = format!("the arrival of {session} in {quest}, {word}");
                Ok((arrival, marking))
            })
        } else {
            Err(Unlet::from(self.unproved_beside(format!(
                "nothing proved it is {machine}, neither the key this link came in by nor this \
                 node's dial of a line of its SSH file"
            ))))
        }
    }

    /// The word that lets `asked` start as the arrival of a seat that
    /// carried itself from the room at the other end, which the end
    /// that made this machine told of no carry for, or why none does.
    /// It is such an arrival by what it says
    /// ([`crate::carry::sessions_own_arrival`]): ordered by a cell, or
    /// carried by that room's own node, to ease its machine or at
    /// the asking of a program on the machine that made it, and
    /// never marked the person's carry, so this machine's node starts
    /// it as an agent's, in its agent fence or stricter. And the
    /// machine kept as having made this one said that room was given
    /// its quest ([`Places::sibling_given`]), the word a run for a
    /// room beside goes by ([`Self::lets_a_run`]): its maker's, kept
    /// on this machine's disk, and never the asking room's. That word
    /// names so many machines a quest and no more, so one past that
    /// count, as one that word never named, is let only on its own
    /// word ([`Self::let_on_its_word`]). And this machine shares
    /// the quest itself, as a sibling's read of one holds it to
    /// ([`hyphae::reaches_beside`]): that word is kept for a quest
    /// this machine only reaches too, holding none of it, and one a
    /// person stopped here, one kept only as the quest above another
    /// or one whose ledger can't be read starts no seat either.
    /// And where a person took the quest back from that room on this
    /// machine (`taken_back`, as [`Self::spent_by_a_take_back`] read
    /// when), a person has given that room the quest here by hand
    /// since ([`Places::given_by_hand_since`]): the maker's word
    /// stands through a taking back here, which is the newer word of
    /// the two, so without this the room's next ask started a seat
    /// and put back the mark the person took away. A carry's own
    /// seat is no person's gift, nor is what a carry out of this
    /// machine gives that room to write, and a gift that can't be
    /// read is none.
    ///
    /// What the arrival says too little of is told its asker
    /// ([`NotItsOwn::Said`]), and so is a taking back, read only once
    /// all else would have let it: a carry told before then is told
    /// the same. What this machine keeps, or couldn't
    /// read, goes to its log alone ([`NotItsOwn::Kept`]): told, it
    /// would say to a room beside which quests this machine holds
    /// and which its maker gave that room.
    fn let_as_a_sessions_own(
        &self,
        places: &Places,
        start: &Start,
        asked: &crate::carry::SiblingArrival<'_>,
        taken_back: Option<jiff::Timestamp>,
    ) -> Result<String, NotItsOwn> {
        let (machine, here) = (&self.other, &self.here);
        let cell = crate::carry::sessions_own_arrival(start, asked).map_err(NotItsOwn::Said)?;
        let quest = asked.arrives.quest;
        let given = places.sibling_given(machine, quest).map_err(|error| {
            NotItsOwn::Kept(format!(
                "what the machine that made {here} said {machine} was given can't be read: {error}"
            ))
        })?;
        if !given {
            let on_its_word = self.let_on_its_word(places, quest, cell, taken_back);
            return on_its_word.map_err(NotItsOwn::Kept);
        }
        let shared = hyphae::shared_in_its_own_right(&places.ledgers(), quest)
            .map_err(|error| NotItsOwn::Kept(format!("{quest}'s ledger can't be read: {error}")))?;
        if !shared {
            return Err(NotItsOwn::Kept(format!(
                "{here} shares none of {quest} itself, so it starts no seat of it"
            )));
        }
        if let Some(at) = taken_back
            && !places.given_by_hand_since(machine, quest)
        {
            return Err(NotItsOwn::Said(format!(
                "{here} took {quest} back from {machine} at {at} (mycelium unshare --from), and \
                 no person has given {machine} that hypha on {here} since (mycelium share \
                 {quest} --to {machine})"
            )));
        }
        Ok(format!(
            "its seat's own, which it says {cell} ordered, on the word of the machine that \
             made this one that {machine} was given that hypha"
        ))
    }

    /// Answers the one start a worker may ask, a gate or a lend this
    /// machine names it for ([`Gates::admit`]) of a quest given to it:
    /// run here by the gate's own path, with its quest and commit or id
    /// alone, a lend told the worker's name too, and answered as started,
    /// since the result crosses back as a file of the quest. How the run
    /// ended is said here, never to the worker. Any other start is
    /// refused, and why is said both here and to the worker.
    fn answer_gate(&self, ask: u64, start: &Start) {
        let worker = self.other.clone();
        let admitted = self
            .gates
            .as_ref()
            .ok_or(crate::gate::Refused::Unlisted)
            .and_then(|gates| gates.admit(&worker, start))
            .and_then(|answer| {
                let given = self
                    .exchange
                    .as_ref()
                    .is_some_and(|exchange| exchange.gives(answer.quest()));
                // Refused, the answer's place is freed as it drops.
                if given {
                    Ok(answer)
                } else {
                    Err(crate::gate::Refused::NotGiven)
                }
            });
        let reply = match admitted {
            Err(why) => {
                said!("gate: refused a start from {worker}, a worker: {why}");
                self.counted_gate(why);
                let next = roads::of_a_gate(why, &self.here, &worker);
                Err(format!(
                    "{} starts nothing for a worker but a gate or lend it answers: {why}: {next}",
                    self.here
                ))
            }
            Ok(answer) => match answer.command().spawn() {
                Err(error) => {
                    let noun = answer.act().noun();
                    said!("gate: couldn't start {worker}'s {noun}: {error}");
                    Err(format!("{} couldn't start the {noun}", self.here))
                }
                Ok(running) => {
                    said!(
                        "gate: answering {worker}'s {} of {} in {}",
                        answer.act().noun(),
                        answer.id(),
                        answer.quest()
                    );
                    let started = Started::held_on(
                        self.here.clone(),
                        format!("{}-{}", answer.act().noun(), &answer.id()[..12]),
                        Vec::new(),
                    );
                    // Its place is held until it ends, at the latest at
                    // its limit.
                    tokio::spawn(async move {
                        let ended =
                            crate::gate::ended(running, crate::gate::LIMIT, crate::gate::GRACE)
                                .await;
                        said!(
                            "gate: {}'s {} of {} in {} ended: {ended}",
                            answer.worker(),
                            answer.act().noun(),
                            answer.id(),
                            answer.quest(),
                        );
                    });
                    Ok(Response::Started(Box::new(started)))
                }
            },
        };
        // The link outlives this call, so its loop is there to send it.
        let _ = self.answering.send((ask, reply));
    }

    /// Sends the other end the answer to a start it asked of this machine.
    pub(in crate::link) async fn answered(
        &mut self,
        ask: u64,
        reply: Reply,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        // Work started here has reached this machine, however soon it
        // ends: a minute's keep may never see it running.
        self.handover.ran |= matches!(reply, Ok(Response::Started(_)));
        let quest = hyphae::chemosense::turn_of(&reply);
        send(writing, &Frame::Started { ask, reply }).await?;
        // An ask of what a room senses holds its source's place until
        // its answer is written.
        self.sensing.held.retain(|_, (held, _)| *held != ask);
        if let Some(sensed) = quest {
            // Its line is written, so the turn its answer held is let go.
            self.hyphae.written(sensed);
        }
        Ok(())
    }
}
