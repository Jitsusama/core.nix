//! A lend one machine asks of another: what this end lends and
//! through whom, what it was handed to lend from, the answering of a
//! lend asked of this machine, and why an end is asked none.

use crate::lend::lender::Lender;
use crate::lend::{BACKLOG, Fed, Hands, Lend, Lent, lender};
use crate::link::membership::Hello;
use crate::link::runs::{RunSaid, RunningHere};
use crate::link::starts::Starting;
use crate::link::{End, hands};
use crate::store::Store;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};

/// What this end lends the other machine: through its lender, where the
/// other end is a worker of this machine or one its way in releases, a
/// machine its node made, such as one made for the person; nothing,
/// where this machine lends nothing; or nothing to it, where it is
/// neither.
pub(in crate::link) enum Lending {
    /// Through its lender, and whether a lend that names the other
    /// end whole follows its name: a make of this machine's booked
    /// it, where a name only said is lent and handed nothing by such
    /// a lend ([`lender::answer_named`]).
    By(Arc<Lender>, bool),
    Nothing,
    NotToIt,
}

/// The lender this end hands the other its lend through, if any: only
/// one it lends through, and only to an end whose `said` hello takes
/// what is handed, since an older end would refuse each frame of it.
pub(in crate::link) fn handing_through<'a>(
    lending: &'a Lending,
    said: &Hello,
) -> Option<(&'a Arc<Lender>, bool)> {
    match lending {
        Lending::By(lender, name_booked) if said.hands => Some((lender, *name_booked)),
        _ => None,
    }
}

/// Passes on to `machine`, a machine beside this one, through `saying`
/// to the link's loop, what `hand` passes on to a machine beside it
/// ([`Lender::passes_on`]): as the link comes up, at the look that
/// finds it changed, and again every `every` while it stands, looking
/// every `looked`. Nothing is said while it passes nothing on, since
/// only the lender's own hand ends a token; the log says the feeds'
/// names as they change, never a token.
pub(in crate::link) async fn passes_on(
    hand: Arc<Lender>,
    machine: String,
    saying: mpsc::UnboundedSender<RunSaid>,
    (looked, every): (Duration, Duration),
) {
    let mut looking = tokio::time::interval(looked);
    let mut said: Option<(Vec<Fed>, tokio::time::Instant)> = None;
    loop {
        looking.tick().await;
        let feeds = hand.passes_on(&machine, jiff::Timestamp::now().as_second());
        let stands =
            |(last, at): &(Vec<Fed>, tokio::time::Instant)| *last == feeds && at.elapsed() < every;
        if feeds.is_empty() || said.as_ref().is_some_and(stands) {
            continue;
        }
        let names = |fed: &[Fed]| fed.iter().map(|one| one.name.clone()).collect::<Vec<_>>();
        if said
            .as_ref()
            .is_none_or(|(last, _)| names(last) != names(&feeds))
        {
            said!(
                "mycelium: passed on to {machine}, a machine beside this one, what {} fed this \
                 one: {}",
                hand.from(),
                names(&feeds).join(" and ")
            );
        }
        if saying
            .send(RunSaid::Hands(Hands::passed_on(feeds.clone())))
            .is_err()
        {
            return;
        }
        said = Some((feeds, tokio::time::Instant::now()));
    }
}

impl<S: Store> End<S> {
    /// What this end hands the other for as long as the link stands:
    /// its lend, where it lends through a lender to an end that takes
    /// hands, and the tokens this machine was fed, where the other end
    /// is a machine beside it that something proved as the link opened
    /// and the node that keeps this end holds what it was handed
    /// ([`hands::Handing::start_paced`]). An end SSH started apart
    /// holds none, and passes nothing on.
    pub(in crate::link) fn handings(&self) -> [Option<hands::Handing>; 2] {
        let start = |lender: &Arc<Lender>, booked: bool, feeding: bool| {
            let named = (self.other.clone(), booked);
            hands::Handing::start(Arc::clone(lender), named, self.runs.saying.clone(), feeding)
        };
        let handing = handing_through(&self.lender, &self.said)
            .map(|(lender, name_booked)| start(lender, name_booked, self.worker));
        let beside = self.said.hands && self.hears_a_proven_sibling();
        let passing = (self.hand.as_ref().filter(|_| beside)).map(|hand| start(hand, false, false));
        [handing, passing]
    }
}

/// What this machine was handed to lend itself, where the node that
/// keeps this end holds it and lends by no file: lent to none but a
/// machine beside this one ([`End::lend_beside`]).
pub(in crate::link) fn hand_of(starting: Option<&Starting>) -> Option<Arc<Lender>> {
    starting
        .and_then(|starting| starting.lender.clone())
        .filter(|lender| lender.lends_a_hand())
}

/// What this machine lends the other end, as `starting` says; none where
/// the link carries no starts, so every lend it asks is refused. What it
/// was handed to lend itself is no such lend ([`hand_of`]).
pub(in crate::link) fn lends_to(
    starting: Option<&Starting>,
    borrows: bool,
    name_booked: bool,
) -> Lending {
    let lender = starting
        .and_then(|starting| starting.lender.clone())
        .filter(|lender| !lender.lends_a_hand());
    match lender {
        _ if !borrows => Lending::NotToIt,
        Some(lender) => Lending::By(lender, name_booked),
        None => Lending::Nothing,
    }
}

/// What this machine's node at `node` answers a lend that `from`, a
/// machine beside `here` whose link this end is, asks of what `here` was
/// handed: each line as it comes. The node takes it only from a link's
/// end, and its lender says what it refuses. Letting the answers go
/// hangs up on the node, which lets the lend go. A node that can't be
/// asked, or that answers what is no lend's, as one built before such a
/// lend does, is said as a refusal naming `here`.
fn lent_by_node(node: PathBuf, (here, from): (String, String), lend: Lend) -> mpsc::Receiver<Lent> {
    let (sending, answers) = mpsc::channel(BACKLOG);
    tokio::spawn(async move {
        let unasked = |error: io::Error| format!("{here}'s node didn't answer: {error}");
        let asked = async {
            let stream = tokio::net::UnixStream::connect(&node).await;
            let (reading, mut writing) = stream.map_err(unasked)?.into_split();
            let asking = crate::wire::Request::LendBeside(crate::wire::LendBeside { from, lend });
            let mut line = serde_json::to_string(&asking).map_err(|error| error.to_string())?;
            line.push('\n');
            writing.write_all(line.as_bytes()).await.map_err(unasked)?;
            let mut lines = BufReader::new(reading).lines();
            loop {
                let said = lines.next_line().await.map_err(unasked)?;
                let said = said.ok_or_else(|| format!("{here}'s node ended its answer early"))?;
                let piece = serde_json::from_str::<Lent>(&said).map_err(|_| {
                    format!(
                        "{here}'s node answered what is no lend's, as one built before a \
                         room lent a room beside it does"
                    )
                })?;
                let ends = piece.ends();
                if sending.send(piece).await.is_err() || ends {
                    return Ok::<(), String>(());
                }
            }
        };
        let unsaid = tokio::select! {
            asked = asked => asked.err(),
            // The other end let it go: hanging up on the node ends it.
            () = sending.closed() => None,
        };
        if let Some(why) = unsaid {
            let _ = sending.send(Lent::Refused { status: 502, why }).await;
        }
    });
    answers
}

/// Sends the other end each piece this machine's lender `answers` for its
/// lend `ask`, through the link's loop at `saying`, one more each time the
/// other end takes one, as its `window` allows. The other end letting go,
/// which drops `stopped`'s sender, lets the lender's answer go. The
/// answer is held until the loop has written its last piece, not only
/// queued it, since the lender counts the lend in flight until it is let
/// go, and a node's stop, which ends the loop with what is queued, waits
/// on that count.
pub(in crate::link) async fn hand_lent(
    ask: u64,
    mut answers: mpsc::Receiver<Lent>,
    saying: mpsc::UnboundedSender<RunSaid>,
    (window, mut stopped): (Arc<tokio::sync::Semaphore>, oneshot::Receiver<()>),
) {
    loop {
        let permit = tokio::select! {
            permit = window.acquire() => permit,
            _ = &mut stopped => return,
        };
        // The window is never closed, so this only guards.
        let Ok(permit) = permit else { return };
        let lent = tokio::select! {
            lent = answers.recv() => lent,
            _ = &mut stopped => return,
        };
        // The lender always ends with its last piece, so one gone sooner
        // failed, and its asker is told so rather than left waiting.
        let lent = lent.unwrap_or_else(|| Lent::Refused {
            status: 502,
            why: "the lender ended before its answer did".to_owned(),
        });
        permit.forget();
        if !lent.ends() {
            if saying.send(RunSaid::Lent(ask, lent, None)).is_err() {
                return;
            }
            continue;
        }
        let (written, wrote) = oneshot::channel();
        if saying.send(RunSaid::Lent(ask, lent, Some(written))).is_ok() {
            tokio::select! {
                _ = wrote => {}
                _ = &mut stopped => {}
            }
        }
        return;
    }
}

impl<S: Store> End<S> {
    /// Takes what the other end `handed` this machine to lend its own
    /// sessions from, for this machine's node. A lend carries a key, so
    /// it is taken only from a machine its key proved, never one whose
    /// hello merely names the machine this one borrows from, and only
    /// where a node here takes it; the log says which it was not. What a
    /// machine beside this one passed on carries no key, and is taken from
    /// one a pinned key or a line of this node's SSH file proved
    /// ([`Self::hears_a_proven_sibling`]): the mark that says so is this
    /// end's own judgement, taken off what any other end hands.
    pub(in crate::link) fn take_hands(&self, handed: Hands) {
        let handed = handed.marked_passed_on(self.hears_a_proven_sibling());
        if !self.proven && !handed.is_passed_on() {
            said!(
                "mycelium: {} handed this machine a lend over a link its key didn't prove, \
                 which is dropped",
                self.other
            );
        } else if self.node.is_none() {
            said!(
                "mycelium: {} handed this machine a lend, which no node here takes",
                self.other
            );
        } else {
            drop(self.handed_on.hands.send_replace(Some(handed)));
        }
    }

    /// Hands a lend the other end asks of this machine to its lender, only
    /// when the other end is a worker of this machine or a machine its
    /// node made, such as one made for the person, and this machine lends.
    /// The lender knows the machine by this link's other end, and holds it
    /// to the same budgets as a worker; an end whose name no make of
    /// this node's booked is lent by no lend that names it whole, a
    /// key its link came in by or not. A machine beside this one that
    /// something proved is lent what this machine was handed instead
    /// ([`Self::lend_beside`]).
    pub(in crate::link) fn lend_here(&mut self, ask: u64, lend: Lend) {
        let lender = match &self.lender {
            Lending::By(lender, name_booked) => Ok((lender.clone(), *name_booked)),
            _ if self.hears_a_proven_sibling() => return self.lend_beside(ask, lend),
            Lending::Nothing => Err(format!("{} lends nothing", self.here)),
            Lending::NotToIt => Err(self.unproved_beside(format!(
                "{} lends only to its workers and the machines it made, and {} is neither",
                self.here, self.other
            ))),
        };
        let (lender, name_booked) = match lender {
            Ok(lender) => lender,
            Err(why) => {
                said!("{} asked {} to lend, refused: {why}", self.other, self.here);
                let refused = Lent::Refused { status: 403, why };
                // The link outlives this call, so its loop is there to send it.
                let _ = self.runs.saying.send(RunSaid::Lent(ask, refused, None));
                return;
            }
        };
        lender.counted_for(&self.realm);
        let answers = lender::answer_named(&lender, (&self.other, name_booked), lend);
        self.hand_answers(ask, answers);
    }

    /// Lends the other end, a machine beside this one that a pinned key or
    /// a line of this node's SSH file proved
    /// ([`Self::hears_a_proven_sibling`]), what this machine was handed to
    /// lend itself, and nothing else: no lend file's, and nothing borrowed
    /// on from the machine this one borrows from, so a loan is never lent
    /// on. An end its node keeps holds that hand and answers by it; one the
    /// other machine dialled, which SSH started apart from the node, asks
    /// its node for it ([`lent_by_node`]). Either way the lender counts it
    /// in this machine's day and under the other's name, and says every
    /// refusal, so the other machine asks the next machine.
    fn lend_beside(&mut self, ask: u64, lend: Lend) {
        let answers = match (&self.hand, self.node.clone()) {
            (Some(hand), _) => {
                hand.counted_for(&self.realm);
                lender::answer_beside(hand, &self.here, &self.other, lend)
            }
            (None, Some(node)) => lent_by_node(node, (self.here.clone(), self.other.clone()), lend),
            (None, None) => {
                let why = format!("{} lends nothing over this link", self.here);
                said!("{} asked {} to lend, refused: {why}", self.other, self.here);
                let refused = Lent::Refused { status: 403, why };
                let _ = self.runs.saying.send(RunSaid::Lent(ask, refused, None));
                return;
            }
        };
        self.hand_answers(ask, answers);
    }

    /// Sends the other end what a lender `answers` its lend `ask`, until
    /// it ends or the other end lets it go.
    fn hand_answers(&mut self, ask: u64, answers: mpsc::Receiver<Lent>) {
        let window = Arc::new(tokio::sync::Semaphore::new(BACKLOG));
        let (stop, stopped) = oneshot::channel();
        self.runs.lending.insert(
            ask,
            RunningHere {
                window: window.clone(),
                _stop: stop,
                fed: None,
            },
        );
        tokio::spawn(hand_lent(
            ask,
            answers,
            self.runs.saying.clone(),
            (window, stopped),
        ));
    }

    /// Why the other end is asked no lend, where it isn't: a lend
    /// carries a session's own words, so it leaves for no end whose
    /// name is only its hello's word ([`Self::proved`]), whatever that
    /// end says or declares it is, the machine this one borrows from
    /// among them; and a worker of this machine borrows of it and
    /// lends it nothing. An end something proved is asked, and judges
    /// for itself what it lends.
    pub(in crate::link) fn asked_no_lend_because(&self) -> Option<String> {
        let other = &self.other;
        if self.worker {
            return Some(format!(
                "{other} is a worker of this machine, which borrows of it and lends it nothing"
            ));
        }
        (!self.proved()).then(|| {
            format!(
                "no pinned key and no dialled line proved that this link's other end is \
                 {other}, which only its hello says, so no lend is asked of it"
            )
        })
    }
}
