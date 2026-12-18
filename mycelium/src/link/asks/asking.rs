//! The asking of the other machine: what this machine's node asks of
//! another's is framed here, followed a piece at a time until it ends,
//! and answered at this end where it can't cross or the other end is
//! too old for it.

use crate::lend::Lent;
use crate::link::asks::arrangements;
use crate::link::asks::biddings::{self, FromEnd};
use crate::link::asks::older;
use crate::link::asks::regrows;
use crate::link::asks::running::knows_no_run;
use crate::link::asks::senses::Senses;
use crate::link::runs::RunSaid;
use crate::link::stands::sessions_here;
use crate::link::starts::{Ask, Asked, Asking, Starting, heard};
use crate::link::tally::Counted;
use crate::link::{
    End, Frame, cannot_carry, carried, copies, hands, sends_a_quest, settle, stands, unbegun,
};
use crate::store::Store;
use crate::wire::{Entered, Ran, Reply, Response, Start};
use serde_json::Value;
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;
use tokio::sync::{mpsc, oneshot, watch};

/// How long a link `machine` dialled waits for its node to take the asks
/// of `machine` ([`asked_of`]): far past the moment a node at hand takes,
/// so only a node stalled for longer has its facts go on first.
pub(in crate::link) const ASKS_TAKEN_WITHIN: Duration = Duration::from_secs(5);

/// The starts this machine's node asks of `machine`, taken for this link
/// until what it answers is dropped, when the link carries the node's
/// starts: in the node's own process for a link it keeps, and over its
/// socket for one `machine` dialled. None otherwise.
///
/// A link `machine` dialled waits, up to [`ASKS_TAKEN_WITHIN`], for its
/// node to take the asks before the link goes on to say `machine`'s
/// facts, since those mark it ready: a start placed there in between
/// would otherwise find no link reaching it. A node that can't be reached
/// ends the wait at once, and is asked again as [`carried::from_node`]
/// says, while the link carries on.
///
/// What `machine` hands this one, as `handed` says it last, goes to the
/// node the way its asks come: over the node's socket from the node's own
/// process, for a link it keeps, and over the connection carrying its
/// asks, for one `machine` dialled, where each move of its machine the
/// node writes comes back to wake this end
/// ([`carried::moved`]). The node takes it from nowhere else.
/// Each bidding `machine` tells goes to the node over its socket
/// either way ([`biddings::to_node`]): from the node's own process
/// for a link it keeps, and from this end's for one `machine`
/// dialled, which the node takes where `machine` made this one.
/// Each arrangement it tells goes the same way
/// ([`arrangements::to_node`]).
///
/// `said` is what the link's end heard as it connected
/// ([`heard::Said`]): whether this link's membership says `machine`
/// keeps copies of the hyphae shared with it, which a link `machine`
/// dialled says to its node as it asks to carry and a link the node
/// keeps in its own process never says, since no line of this
/// machine's let that one in; and whether `machine` said in its
/// hello that it lands a session parked, which either kind of link
/// says for as long as it stands.
///
/// The last it answers says what the asking knows of whether a node
/// is there, for a link `machine` dialled alone: such a link outlives
/// its node's restart, and holds a start asked meanwhile until a node
/// answers anew ([`node_away::Away`]). With it goes where the
/// link's end says it left, from when its node is asked no more
/// ([`carried::Left`]). For as long as what it
/// answers is held, such a link also asks its node again what it
/// guards each time a node answers its asking
/// ([`node_away::guards_again`]), since the node that answers may
/// be another start than the one the link first asked.
///
/// [`node_away::Away`]: crate::link::node_away::Away
pub(in crate::link) async fn asked_of(
    starting: Option<&Starting>,
    (machine, said): (&str, impl Into<heard::Said>),
    (handed, twice): (FromEnd, watch::Receiver<Vec<String>>),
) -> (
    Option<mpsc::UnboundedReceiver<Ask>>,
    Option<Box<dyn Send>>,
    Option<(watch::Receiver<carried::Node>, carried::Left)>,
) {
    let Some(starting) = starting else {
        return (None, None, None);
    };
    let said = said.into();
    match &starting.asking {
        Some(Asking::Kept(asks, there)) => {
            // Reached and counted in one step, so the machine is at
            // no moment reached and uncounted.
            let (asked, reaching, kept) = asks.keep(machine, (there.clone(), said.kept()));
            reaching.hears_twice(twice);
            let handing = hands::to_node(starting.node.clone(), machine, handed.hands);
            let bidding = biddings::to_node(starting.node.clone(), machine, handed.biddings);
            let arranging =
                arrangements::to_node(starting.node.clone(), machine, handed.arrangements);
            let held = (reaching, kept, handing, bidding, arranging);
            (Some(asked), Some(Box::new(held)), None)
        }
        Some(Asking::Dialled) => {
            let bidding = biddings::to_node(starting.node.clone(), machine, handed.biddings);
            let arranging =
                arrangements::to_node(starting.node.clone(), machine, handed.arrangements);
            let handed = (handed.hands, twice, handed.woke);
            let (asked, carrying, taken) =
                carried::from_node(starting.node.clone(), (machine, said), handed);
            match tokio::time::timeout(ASKS_TAKEN_WITHIN, taken).await {
                Ok(Ok(())) => {}
                Ok(Err(_)) => said!(
                    "mycelium: the asking of the node for {machine} ended before the node took \
                     its asks; its facts go on, and a start there finds no link"
                ),
                Err(_) => said!(
                    "mycelium: the node hasn't taken its asks of {machine} through this link \
                     yet; its facts go on, and a start there may find no link until it does"
                ),
            }
            let node = carrying.node();
            let again =
                super::super::node_away::guards_again(starting.guarded.clone(), node.clone());
            let asking = (node, carrying.left());
            (
                Some(asked),
                Some(Box::new((carrying, again, bidding, arranging))),
                Some(asking),
            )
        }
        None => (None, None, None),
    }
}

/// A piece of what a run or a lend asked of the other machine says, as
/// the link hands it on.
pub(in crate::link) trait Piece: Send + 'static {
    /// Whether nothing follows it.
    fn last(&self) -> bool;
    /// What its asker hears where the link to `other` drops first, or
    /// none where its asker is better left to see what it was handed end
    /// and judge for itself what that means.
    fn dropped(other: &str) -> Option<Self>
    where
        Self: Sized;
}

impl Piece for Ran {
    fn last(&self) -> bool {
        self.ends()
    }

    fn dropped(other: &str) -> Option<Self> {
        Some(Self::Failed(format!(
            "the link to {other} dropped before the run ended"
        )))
    }
}

impl Piece for Entered {
    fn last(&self) -> bool {
        self.ends()
    }

    fn dropped(other: &str) -> Option<Self> {
        Some(Self::Failed(format!(
            "the link to {other} dropped before the entries ended"
        )))
    }
}

impl Piece for Lent {
    fn last(&self) -> bool {
        self.ends()
    }

    /// None, so the node asking sees the lend end with nothing said and
    /// may ask it again, where the lender lets it go with its link, once
    /// nothing of it has reached pi.
    fn dropped(_: &str) -> Option<Self> {
        None
    }
}

impl<S: Store> End<S> {
    /// Answers `asked`, which the other end is too old to carry,
    /// with `why` and what its asker does next ([`older::refusal`]),
    /// save an ask of what a machine senses after the first over this link
    /// to be told so. That first is answered why, which the log says; each
    /// after it is held unanswered until the link ends or its asker gives
    /// up. So this machine's node is told once a link, and asks again of
    /// the link that opens after, the only one that can bring an end that
    /// says the word. An ask whose asker had gone tells nobody, and so
    /// isn't that first.
    ///
    /// Over a link the other machine dialled the asker this end sees
    /// is the link's own ([`carried`]), which waits for as long as its
    /// node's connection stands. So there the first ask is told
    /// whether or not the node's asker still waits, and one held is
    /// let go only as the link or that connection ends.
    fn too_old(&mut self, asked: &Asked, why: &str, answer: oneshot::Sender<Reply>) {
        let refusal = older::refusal(asked, why, &self.other);
        if !matches!(asked, Asked::Senses { .. }) {
            // The asker may have given up; then nobody hears it.
            let _ = answer.send(Err(refusal));
            return;
        }
        if let Some(held) = &mut self.sensing.unheard {
            // Those whose askers gave up are let go as the next waits.
            held.retain(|asker| !asker.is_closed());
            held.push(answer);
            return;
        }
        if answer.send(Err(refusal)).is_ok() {
            said!(
                "senses: {why}; each later ask waits unanswered until this link ends or its \
                 asker gives up"
            );
            self.sensing.unheard = Some(Vec::new());
        }
    }

    /// Why `asked` is sent to no end whose name is its hello's word
    /// alone, where it isn't: what the other end answers a quest, or
    /// how its take went, is read as its machine's own, under the
    /// name it says. Each is held by its own rule: a quest by what
    /// proved the link, and how a take went by what held the far end
    /// to its name before it said one
    /// ([`Self::takes_no_word_because`]). A steer a page asked is
    /// held by another: it goes to no end that reads no surface
    /// ([`super::steered::stays_because`]), and of the steers for
    /// another machine only a pick goes
    /// ([`super::passed_on::stays_because`]).
    fn asked_of_no_end_because(&self, asked: &Asked) -> Option<String> {
        match asked {
            Asked::Hypha { .. } | Asked::Chemosense(_) => {
                sends_a_quest(self.homed.here, self.proved()).refusal(&self.here, &self.other)
            }
            Asked::Stood => self.takes_no_word_because(),
            Asked::Steer(steer) => super::steered::stays_because(steer, &self.said, &self.other)
                .or_else(|| super::passed_on::stays_because(steer, &self.here)),
            Asked::Carry {
                quest, to, back, ..
            } => self.asks_no_carry_back(quest, to, back),
            _ => None,
        }
    }

    /// The frame that asks the other machine, as ask `id`, to start
    /// `start`, saying how long its asker still waits where it stops
    /// waiting at `until` ([`Ask::left`]), so the other end holds the
    /// start no longer than that while its node is away.
    fn asks_start(id: u64, start: Start, until: Option<tokio::time::Instant>) -> Frame {
        Frame::Start {
            ask: id,
            start: Box::new(start),
            within: until.map(Ask::left),
        }
    }

    /// The frame that asks the other machine, as ask `id`, to hand
    /// `steer` on, saying as its surface the word that named where
    /// the node checked it, and the machine its session lives on
    /// where the node laid one for the other end to pass it on to.
    fn asks_steer(id: u64, mut steer: crate::steer::Steer) -> Frame {
        Frame::Steer {
            ask: id,
            surface: steer.asked_afar(),
            on: steer.passed_afar().map(Value::String),
            address: steer.address,
            steer: Value::Object(steer.body),
            checked: steer.checked,
        }
    }

    /// Asks the other machine to start what this machine's node placed
    /// there, or answers why it can't be asked ([`cannot_carry`]).
    pub(in crate::link) async fn ask(
        &mut self,
        ask: Ask,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        // The machine that keeps copies is asked nothing whatever
        // its hello says it carries, so which refusal an asker
        // hears is none of that machine's to choose.
        let copies = self.asks_nothing_of_copies(&ask.asked);
        if let (None, Some(cannot)) = (&copies, cannot_carry(&ask.asked, &self.said)) {
            let why = older::too_old_for(&self.other, &self.here, cannot);
            self.too_old(&ask.asked, &why, ask.answer);
            return Ok(());
        }
        if let Some(why) = copies.or_else(|| self.frames_no_bare_word(&ask.asked)) {
            // The asker may have given up; then nobody hears it.
            let _ = ask.answer.send(Err(why));
            return Ok(());
        }
        if let Some(why) = self.asked_of_no_end_because(&ask.asked) {
            // The asker may have given up; then nobody hears it.
            let _ = ask.answer.send(Err(why));
            return Ok(());
        }
        if let Some(why) = self.asks_no_build_because(&ask.asked) {
            // Answered as a machine that refused it would answer, so a
            // passing goes on to the next machine at once.
            let _ = ask.answer.send(Err(why));
            return Ok(());
        }
        let id = self.next_ask;
        self.next_ask += 1;
        if matches!(ask.asked, Asked::Run(..) | Asked::Entries(..)) {
            return self.ask_followed(id, ask, writing).await;
        }
        if let Asked::Lend(lend, asker) = ask.asked {
            // A lend is under way as a run is; the asker may have given up.
            let _ = ask.answer.send(Ok(Response::Running {
                machine: self.other.clone(),
            }));
            if let Some(why) = self.asked_no_lend_because() {
                // Refused as a lender refuses, not as a link that
                // failed, so its asker goes on to the next machine.
                let _ = asker.try_send(Lent::Refused { status: 403, why });
                return Ok(());
            }
            self.runs
                .borrowed
                .insert(id, self.follow(id, asker, RunSaid::Unlend(id)));
            return self.say(Frame::Lend { ask: id, lend }, writing).await;
        }
        self.carrying_back
            .keep(id, &ask.asked, &self.here, tokio::time::Instant::now());
        self.asks.insert(id, ask.answer);
        let frame = match ask.asked {
            Asked::Start(start) | Asked::Reopen(start) => Self::asks_start(id, start, ask.until),
            Asked::Steer(steer) => Self::asks_steer(id, steer),
            Asked::Update => Frame::Update { ask: id },
            Asked::Stood => Frame::Stood { ask: id },
            Asked::Stays { lift } => Frame::Stays { ask: id, lift },
            Asked::Stops(act) => Frame::Stops { ask: id, act },
            Asked::StartsOf(of) => crate::link::starts_of::framed(id, of),
            Asked::Unbegun { session, held } => unbegun::asks(id, session, held),
            Asked::Regrow { session, by, asker } => regrows::asks(id, session, by, asker),
            Asked::Weigh { start } => Frame::Weigh { ask: id, start },
            Asked::Stands { sessions } => stands::asks(id, sessions),
            Asked::Uses { sessions } => crate::link::asks::uses::asks(id, sessions),
            Asked::JoinBack(join) => crate::link::asks::joins_back::asks(id, join),
            Asked::Sessions => sessions_here::asks(id),
            Asked::Settle(of) => settle::asks(id, of),
            Asked::LayAhead(asked) => crate::link::asks::lay_ahead::asks(id, asked),
            Asked::SettleLanded(of) => settle::landed::asks(id, of),
            Asked::Moves { hours } => crate::link::asks::moves::asks(id, hours),
            Asked::Take(take) => self.take_of(id, take, false),
            Asked::Passed(take) => self.take_of(id, take, true),
            Asked::Carry {
                quest,
                to,
                checked,
                asked,
                ..
            } => Self::asks_carry(id, (quest, to), checked, asked),
            Asked::End { held, by } => Frame::End { ask: id, held, by },
            Asked::Hypha {
                quest,
                document,
                by,
                reader,
            } => Frame::Hypha {
                ask: id,
                quest,
                document,
                by,
                reader,
            },
            Asked::Senses {
                source,
                units,
                after,
                fences,
            } => Frame::Senses(Senses {
                ask: id,
                source,
                units,
                after,
                fences,
            }),
            Asked::Chemosense(sought) => Frame::Chemosense { ask: id, sought },
            Asked::Run(..) => unreachable!("a run is sent above"),
            Asked::Lend(..) => unreachable!("a lend is sent above"),
            Asked::Entries(..) => unreachable!("entries are asked above"),
        };
        self.say_told(frame, ask.written, writing).await
    }

    /// Asks the other end, as `id`, the run or the session's entries
    /// that `ask` is. Each is under way once asked: what the other
    /// end says of it is followed to its asker ([`Self::follow`]),
    /// which is answered the machine it is asked of before the frame
    /// is said. `id` is of the one count of this end's asks, so it
    /// is said for no other while the link stands. A run that is
    /// fed is fed over the link from here on ([`Self::feeds`]).
    ///
    /// Entries whose asker left while they waited on this end's loop
    /// are asked of nobody: the other end would start a reader only
    /// to be told behind the ask to end it, and would hold a turn
    /// for it meanwhile that an asker who stays is then refused. A
    /// run so left is still asked and let go, as it was.
    async fn ask_followed(
        &mut self,
        id: u64,
        ask: Ask,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let machine = self.other.clone();
        let (frame, under_way) = match ask.asked {
            Asked::Run(run, asker, fed) => {
                let ran = self.follow(id, asker, RunSaid::Unrun(id));
                self.runs.asked.insert(id, ran);
                if let Some(pieces) = fed {
                    self.feeds(id, pieces);
                }
                (Frame::Run { ask: id, run }, Response::Running { machine })
            }
            Asked::Entries(_, asker) if asker.is_closed() => return Ok(()),
            Asked::Entries(which, asker) => {
                let entered = self.follow(id, asker, RunSaid::Unentries(id));
                self.runs.entered.insert(id, entered);
                let asks = Frame::Entries {
                    ask: id,
                    asked: which.entries,
                    asker: which.asker,
                    looser: which.looser,
                };
                (asks, Response::Entering { machine })
            }
            _ => unreachable!("only a run and a session's entries are asked so"),
        };
        // The asker may have given up; then what it asked is let go.
        let _ = ask.answer.send(Ok(under_way));
        self.say(frame, writing).await
    }

    /// Hands what the run, the lend or the session's entries asked of
    /// the other machine as `ask` say on to `asker`, telling the
    /// other end each time a piece is
    /// taken, so it sends one more, and once `asker` lets go, with
    /// `let_go`, so it stops. Answers where the link puts what it says.
    fn follow<T: Piece>(
        &self,
        ask: u64,
        asker: mpsc::Sender<T>,
        let_go: RunSaid,
    ) -> mpsc::UnboundedSender<T> {
        let (said, mut saying) = mpsc::unbounded_channel::<T>();
        let (loop_, other) = (self.runs.saying.clone(), self.other.clone());
        tokio::spawn(async move {
            loop {
                let piece = tokio::select! {
                    piece = saying.recv() => piece.or_else(|| T::dropped(&other)),
                    () = asker.closed() => break,
                };
                // Dropping `asker` tells it the link went.
                let Some(piece) = piece else { return };
                let ends = piece.last();
                if asker.send(piece).await.is_err() {
                    break;
                }
                if ends {
                    return;
                }
                // The link outlives what it carries, or nobody needs this.
                let _ = loop_.send(RunSaid::Taken(ask));
            }
            let _ = loop_.send(let_go);
        });
        said
    }

    /// Hands the other end's `reply` to `ask` to its asker; one that has
    /// given up on it is answered to nobody. A refusal that opens
    /// with [`NOTHING_STARTED`](crate::wire::NOTHING_STARTED) is
    /// handed on so only from an end that said it reads and says
    /// those words (`seats` in its hello): an older end sends its
    /// node's words back as they came and promises nothing by them,
    /// so from one they are handed on as that end's words, which no
    /// asker reads as the promise. What it gives: the node that asked
    /// may run a session again where it was on those words alone,
    /// and never on an end that didn't mean them. A refusal the
    /// machine that keeps copies answered over the link it dialled
    /// in by is handed on as that machine's words, cut and escaped
    /// ([`copies::refusal_said`]): it is asked nothing but a quest's
    /// open view, and starts nothing, so no words of its choosing
    /// open or end what the asker reads.
    pub(in crate::link) fn started(&mut self, ask: u64, reply: Reply) {
        let reply = reply.map_err(|why| {
            if self.copies() == Some(copies::Side::DialledIn) {
                copies::refusal_said(&self.other, &why)
            } else if !self.said.seats && crate::wire::nothing_started(&why) {
                format!(
                    "{} answered, promising nothing by the words: {why}",
                    self.other
                )
            } else {
                why
            }
        });
        self.carrying_back.answered(ask);
        if let Some(answer) = self.asks.remove(&ask) {
            let _ = answer.send(reply);
        }
    }

    /// Hands what a run asked of the other machine says on to its
    /// asker ([`Runs::ran`]). Where a run this end asked fails as
    /// that machine's node knowing no run, its link's end being
    /// newer than its node, this machine's node is told first, and
    /// sends it no other until a link says another hello or ten
    /// minutes pass ([`starts::Asks::runless`]). The log says so
    /// where that is news, with what it answered cut to 200 letters.
    ///
    /// [`Runs::ran`]: crate::link::asks::running::Runs::ran
    /// [`starts::Asks::runless`]: crate::link::starts::Asks::runless
    pub(in crate::link) fn ran(&mut self, ask: u64, ran: Ran) {
        if let (Ran::Failed(why), Some((asks, hello))) = (&ran, &self.runless)
            && self.runs.asked.contains_key(&ask)
            && knows_no_run(why, &self.other)
            && asks.runless(&self.other, hello)
        {
            let answered: String = why.chars().take(200).collect();
            said!(
                "run: {}'s node is too old to run a command, as it answered ({}); none is \
                 sent it for ten minutes after it answers so, unless a link this node keeps \
                 to it says a different hello first, and its node started on a newer build \
                 mends it",
                self.other,
                answered.escape_debug()
            );
        }
        self.runs.ran(ask, ran);
    }
}
