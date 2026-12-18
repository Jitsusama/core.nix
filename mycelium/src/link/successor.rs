//! A link the node keeps, handed on to a successor before the way
//! under it grows old.
//!
//! A way into a machine in a cloud runs through a tunnel its provider ends
//! at the tunnel's twelfth hour, and the link ended with it: every machine
//! of a node whose links began together dropped together, twice a day, and
//! each was dialled again as a drop. A link a newer one takes over lays no
//! mark of a drop ([`super::leaving`]), so the node makes the newer one
//! itself, on purpose and in time.
//!
//! Only the link of a way that says something ends it by age is
//! handed on ([`Dial::ends_by_age`]): one over SSH alone runs for as
//! long as it stands, with whatever crosses it.
//!
//! Once such a link is [`SUCCEEDED_AT`] old, and a part of [`SPREAD`]
//! later that its way's name gives ([`spread`]), so links begun in
//! one second don't all move in another, the node dials its way a
//! second time and runs the link that comes of it beside the first.
//! That one asks for the machine's claim as any newer link does, the
//! first lets it go, and the node goes on with the second as the
//! way's link. The first ends as one taken over, which nothing above
//! this hears.
//!
//! A successor's dial takes a turn of the node's budget of dials, as
//! any dial of the node's does ([`refused::Bringing::turn`]), and
//! holds it as any does: until the successor stands as the way's
//! link, or until the making of it ends another way, or for as
//! long as a dial that says nothing holds one,
//! whichever is first. So a node of fifty machines whose links fall due
//! together dials them a second time no faster than it dials anything,
//! [`super::budget::IN_FLIGHT`] in flight at once, and a dial for a machine
//! that dropped waits behind no more than those.
//!
//! A link with an ask of its own unanswered, or a run, a lend or a
//! session's entries crossing it, is waited on for [`IDLE_WITHIN`]
//! first, since what crosses the older link as it lets go is dropped
//! with it ([`End::say_idle`]). Where something crosses it still
//! once that wait is over, the log says so as each dial of its way
//! answers, which a dial does once its program is started. Where
//! something begins to cross it while the dial waits its turn, the
//! turn is let go and the link is tried again as after a successor
//! that failed, and no later than [`IDLE_WITHIN`] after it fell due.
//!
//! A successor whose dial fails, or that hasn't taken the link over
//! within [`STANDS_WITHIN`], is let go, the first link standing as
//! it did, and the next is dialled after [`AGAIN_FIRST`], each wait
//! twice the last and none past [`AGAIN_MOST`]. One that fails once
//! it has asked for the machine's claim has ended the first link all
//! the same, which lets go for whatever asks: that link marks its
//! own drop a second late, as any whose taker is gone does, and its
//! way is dialled again as after any drop. A link that ends of
//! itself while its successor is being made is the way's link no
//! longer: the successor is, and the marks of a drop are its to lay
//! if it fails before it stands ([`Given`]). The node is then told
//! how the link before it ended, which stood, and not how a
//! successor that never came up did ([`heard`]): why that one never
//! stood is said in the log.
//!
//! An older link lets go at an ask it heeds, its successor's or
//! another link's, and before the asker holds the claim, so it is
//! said handed on, and the successor's dial counted as one whose
//! link was seen to stand, only once the successor stands. A
//! successor that ends first, the older link over by then, is the
//! way's link no more than the older is. Where none came up for it
//! or it was turned away as it began, as where another link took
//! the older one over, its node hears that takeover, as it would
//! have with no successor, and the log says when the older ended.
//! Where it had begun, its node hears how it ended, and the log
//! says so in a line of its own.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::budget::Flight;
use super::dial::{Connection, Dial, HEARD_HELLO_WITHIN};
use super::leaving::Owed;
use super::membership::Membership;
use super::moved::Minding;
use super::refused::{self, Refusals};
use super::starts::Starting;
use super::{End, Ending, Housed, failure_said, never_stood, run_paced, share_pace, taken_over_by};
use crate::share::exchange::Places;
use crate::store::Store;

/// How old a link is when its node first means to hand it on: five
/// hours and a half. A tunnel into a machine ends at its twelfth, and
/// may be five hours old as a link begins over it, since a link begun
/// again rides the tunnel it had rather than open another. What comes
/// after this at most ([`SPREAD`], [`IDLE_WITHIN`] and
/// [`STANDS_WITHIN`]) is done with that tunnel 24 minutes short of its
/// end. A link handed on is older than a tunnel may be ridden to, so
/// its successor is opened one of its own.
pub const SUCCEEDED_AT: Duration = Duration::from_secs((5 * 60 + 30) * 60);

/// The most a link waits past [`SUCCEEDED_AT`] by its way's name
/// ([`spread`]): forty minutes.
pub const SPREAD: Duration = Duration::from_secs(40 * 60);

/// How long a link due to be handed on is waited on while something
/// crosses it: twenty minutes. Past that it is handed on all the
/// same, and what still crosses it is dropped as at any takeover.
pub const IDLE_WITHIN: Duration = Duration::from_secs(20 * 60);

/// How long a successor has, from its dial's answer, to take the
/// link over: six minutes, a minute past the five a provider's
/// program has to say hello over a way heard over before
/// ([`HEARD_HELLO_WITHIN`]), which covers the ten seconds an older
/// link has to let go. A successor that says nothing ends by its own
/// hello's bound before this.
pub const STANDS_WITHIN: Duration = Duration::from_secs(HEARD_HELLO_WITHIN.as_secs() + 60);

/// How long after a successor that failed the next is dialled.
pub const AGAIN_FIRST: Duration = Duration::from_secs(60);

/// The longest wait between two successors.
pub const AGAIN_MOST: Duration = Duration::from_secs(10 * 60);

/// What a way in said of its machine, read once its link is over.
type Said = Option<JoinHandle<Option<refused::Said>>>;

/// A link as it runs.
type Running<'a> = Pin<Box<dyn Future<Output = io::Result<Ending>> + Send + 'a>>;

/// How far past [`SUCCEEDED_AT`] the link of the way that goes by
/// `name` is handed on: a part of [`SPREAD`] read from the name
/// alone, whole seconds, so it is the same at each link of that way
/// and at each start of its node, and differs between ways.
#[must_use]
pub fn spread(name: &str) -> Duration {
    // FNV-1a, which the standard library doesn't keep the same
    // between its versions as it does nothing it hashes by.
    let hashed = name
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hashed, byte| {
            (hashed ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        });
    Duration::from_secs(hashed % SPREAD.as_secs())
}

/// What a link and the node that hands it on tell each other.
#[derive(Clone)]
pub(super) struct Told(Arc<Tells>);

/// What [`Told`] holds.
struct Tells {
    /// Whether nothing crosses the link, as its end last said.
    idle: watch::Sender<bool>,
    /// Whether a successor is being made for the link.
    succeeding: AtomicBool,
    /// Whether the link this one was made to succeed ended as its
    /// machine handed over.
    handed_over: AtomicBool,
    /// Whether the link stands: its end holds its machine's claim
    /// and carries what crosses it.
    stands: watch::Sender<bool>,
}

impl Told {
    fn new() -> Self {
        Self(Arc::new(Tells {
            idle: watch::channel(true).0,
            succeeding: AtomicBool::new(false),
            handed_over: AtomicBool::new(false),
            stands: watch::channel(false).0,
        }))
    }

    /// Waits until the link stands, however long that is.
    async fn stood(&self) {
        let mut stands = self.0.stands.subscribe();
        // Never closed: this holds what says it.
        let _ = stands.wait_for(|stands| *stands).await;
    }

    /// Whether the link stands, as its end last said.
    fn stands(&self) -> bool {
        *self.0.stands.borrow()
    }

    /// Whether nothing crosses the link, as its end last said.
    fn idle(&self) -> watch::Receiver<bool> {
        self.0.idle.subscribe()
    }

    /// Says whether a successor is being made for the link.
    fn succeeding(&self, now: bool) {
        self.0.succeeding.store(now, Ordering::Relaxed);
    }

    /// Whether a successor is being made for the link, which owes
    /// its machine the marks of a drop from then on ([`Given`]).
    pub(super) fn succeeded(&self) -> bool {
        self.0.succeeding.load(Ordering::Relaxed)
    }

    /// Says that the link this one was made to succeed ended as its
    /// machine handed over.
    fn handed_over(&self) {
        self.0.handed_over.store(true, Ordering::Relaxed);
    }

    /// Whether the link this one was made to succeed ended as its
    /// machine handed over: a handover is a link's work done, so
    /// its successor owes that machine no mark of a drop ([`Owed`]).
    pub(super) fn owes_nothing(&self) -> bool {
        self.0.handed_over.load(Ordering::Relaxed)
    }
}

/// What the node gives a link it may hand on.
pub(super) struct Given<S: Store> {
    told: Told,
    /// The marks of a drop, owed from before the link begins, for a
    /// successor: its predecessor lays none once it is told one is
    /// being made.
    owed: Option<Owed<S>>,
}

/// What the link with `machine` its node gave `given` owes that
/// machine ([`Owed`]), and what it tells its node: the debt it was
/// given, where it was given one for that machine, and one made here
/// for any other link.
pub(super) fn owed<S: Store>(
    given: Option<Given<S>>,
    store: &S,
    machine: &str,
    starting: Option<&Starting>,
) -> (Owed<S>, Option<Told>) {
    let (told, given) = given.map_or((None, None), |given| (Some(given.told), given.owed));
    let owed = given
        .filter(|owed| owed.machine() == machine)
        .unwrap_or_else(|| Owed::to(store, machine, Housed::of(starting)));
    (owed, told)
}

impl<S: Store> End<S> {
    /// Tells the node that may hand this link on whether anything
    /// crosses it now: an ask of this end's unanswered, or a run, a
    /// lend or a session's entries either end asked the other for.
    /// And that the link stands, which an end that says this does:
    /// it holds its machine's claim and carries what crosses it.
    pub(super) fn say_idle(&self) {
        let Some(told) = &self.succeeds else {
            return;
        };
        (told.0.stands).send_if_modified(|stood| !std::mem::replace(stood, true));
        let idle = self.asks.is_empty() && self.runs.idle();
        (told.0.idle).send_if_modified(|was| std::mem::replace(was, idle) != idle);
    }
}

/// What every link of one way is run with.
struct Way<'a, D, S, M> {
    dial: &'a D,
    store: S,
    membership: &'a M,
    shares: Option<Places>,
    starting: Starting,
    refusals: &'a Refusals,
}

/// One link of a way.
struct Link<'a> {
    running: Running<'a>,
    said: Said,
    told: Told,
    began: Instant,
    /// What minds it as this machine's addresses move, for as long
    /// as it runs: none once its end was heard, though it is held
    /// here a while longer.
    minding: Option<Minding>,
}

impl<'a, D: Dial, S: Store, M: Membership> Way<'a, D, S, M> {
    /// Begins a link over `connection`, owing what `owed` says.
    fn begins(&self, mut connection: Connection, owed: Option<Owed<S>>) -> Link<'a> {
        let said = connection.said.take();
        let minding = (self.refusals.moved).minds(&mut connection, &self.starting);
        let told = Told::new();
        let given = Given {
            told: told.clone(),
            owed: owed.map(|owed| owed.unless(told.clone())),
        };
        let running = Box::pin(run_paced(
            self.store.clone(),
            self.membership,
            connection,
            (self.shares.clone(), share_pace::given()),
            (Some(self.starting.clone()), Some(given)),
        ));
        Link {
            running,
            said,
            told,
            began: Instant::now(),
            minding: Some(minding),
        }
    }

    /// Runs a successor over `connection` beside `link` until one of
    /// the two ends, and where `link` ends as one taken over, on
    /// until the successor stands or ends, and says which is the
    /// way's link from then.
    /// `turn` is the dial's, given on once the successor has had as
    /// long as a dial that says nothing holds one, and let go as
    /// this ends. A link that ends as one taken over is handed on
    /// only once the successor stands, since it lets go at an ask
    /// it heeds, the successor's or another link's, and before the
    /// asker holds the claim: until then the successor's dial
    /// counts as none heard, and nothing says a hand-on.
    async fn handed(
        &self,
        link: &mut Link<'a>,
        (mut turn, connection): (Flight, Connection),
    ) -> Handed<'a> {
        // Owed from here, by the successor: the link it is made for
        // lays no mark of a drop from now on, however it ends, where
        // a link takes its claim up.
        let housed = Housed::of(Some(&self.starting));
        let owed = (self.dial.machine()).map(|machine| Owed::to(&self.store, &machine, housed));
        link.told.succeeding(owed.is_some());
        let mut successor = self.begins(connection, owed);
        let silent = tokio::time::sleep(self.refusals.bringing.silent());
        let stands = tokio::time::sleep(STANDS_WITHIN);
        tokio::pin!(silent, stands);
        let mut given_on = false;
        let taken = loop {
            tokio::select! {
                biased;
                ended = &mut link.running => match ended {
                    Ok(Ending::HandedOver) => {
                        successor.told.handed_over();
                        return Handed::Over;
                    }
                    Err(error) if taken_over_by(&error).is_some() => break Ok(error),
                    ended => return Handed::Ended(successor, ended),
                },
                ended = &mut successor.running => break Err(match ended {
                    Ok(_) => "the newer one ended as its far end left".to_owned(),
                    Err(error) => format!("the newer one failed: {error}"),
                }),
                () = &mut silent, if !given_on => {
                    turn.gives_on();
                    given_on = true;
                }
                () = &mut stands => {
                    let within = format!("within {STANDS_WITHIN:?}");
                    break Err(format!("the newer one didn't take it over {within}"));
                }
            }
        };
        let taken = match taken {
            // How long after it began the older link ended is read
            // here, as its end is heard: the log says it only once
            // the successor stands or ends, which may be minutes on.
            Ok(taken) => (taken, link.began.elapsed()),
            Err(why) => {
                link.told.succeeding(false);
                return Handed::Not(why);
            }
        };
        // It is held here until the successor stands or ends, and
        // is a link no longer: nothing minds it in that wait, so a
        // move of this machine's addresses asks no word for it and
        // says nothing of it.
        link.minding = None;
        // The older link is over, so the successor is the way's only
        // link, standing or not. Nothing here bounds how long it
        // takes to stand: one that never does ends by a link's own
        // bounds, a hello unheard, a claim not had or a frame its
        // far end doesn't take.
        loop {
            tokio::select! {
                biased;
                () = successor.told.stood() => {
                    turn.stands();
                    return Handed::On(successor, taken.1);
                }
                ended = &mut successor.running => {
                    // One that stood and ended at one look was the
                    // way's link all the same.
                    let stood = successor.told.stands();
                    if stood {
                        turn.stands();
                    }
                    return Handed::Taken(taken, (ended, successor.said), stood);
                }
                () = &mut silent, if !given_on => {
                    turn.gives_on();
                    given_on = true;
                }
            }
        }
    }

    /// The way dialled again for the link `told` is of, no sooner
    /// than `next` and once nothing crosses that link or `waited` is
    /// past: the dial's turn of the node's budget and what the dial
    /// reached. Or why none was made: the way couldn't be dialled,
    /// or something began to cross the link while its turn was
    /// waited for, the turn left to another dial.
    async fn dialled_again(
        &self,
        told: &Told,
        (next, waited): (Instant, Instant),
    ) -> Result<(Flight, Connection), Undialled> {
        let mut idle = told.idle();
        tokio::time::sleep_until(next).await;
        let described = self.dial.describe();
        let machine = self.dial.machine().unwrap_or_else(|| described.clone());
        let _ = tokio::time::timeout_at(waited, idle.wait_for(|idle| *idle)).await;
        let turn = self.refusals.bringing.turn(&machine, &described).await;
        let crossed = !*idle.borrow();
        if crossed && Instant::now() < waited {
            return Err(Undialled::Crossed);
        }
        match self.dial.dial(&self.membership.hello().realm).await {
            Ok(connection) => {
                // Said of a dial that answered alone: one that failed
                // hands nothing on, and nothing is dropped for it.
                if crossed {
                    said!(
                        "{described}'s link is being handed on with something crossing it \
                         still, {IDLE_WITHIN:?} or more after it was first due: what crosses \
                         it is dropped if it lets go"
                    );
                }
                Ok((turn, connection))
            }
            Err(error) => Err(Undialled::Failed(error)),
        }
    }
}

/// Why a link's way wasn't dialled again.
enum Undialled {
    /// Something began to cross the link as the dial's turn came,
    /// its wait for nothing to cross it not yet over.
    Crossed,
    /// The dial failed, and how.
    Failed(io::Error),
}

/// How a link ended as one taken over, and how long after it began.
type Taken = (io::Error, Duration);

/// How one handing on of a link went.
enum Handed<'a> {
    /// The link ended as one taken over, how long after it began,
    /// and the successor stands: it is the way's link. How the link
    /// ended goes no further: its node hears a link before the
    /// way's last only where the last never stood ([`heard`]).
    On(Link<'a>, Duration),
    /// The link ended as one taken over, and how, and the successor
    /// ended before this heard it stood: how the successor ended,
    /// what its way in said, and whether it had stood. Neither is
    /// the way's link. The takeover is what its node hears where
    /// none came up for the successor or it was turned away as it
    /// began, as where another link took the older one over
    /// ([`heard`]), and the successor's own end otherwise.
    Taken(Taken, (io::Result<Ending>, Said), bool),
    /// The link ended of itself as its successor was being made, and
    /// how: the successor is the way's link, and owes the marks of
    /// that end where it fails before it stands.
    Ended(Link<'a>, io::Result<Ending>),
    /// The link ended as its machine handed over, which is its
    /// node's to hear: the successor is let go, owing nothing.
    Over,
    /// The successor isn't the way's link, and why: the link stands,
    /// unless the successor had asked for its machine's claim, which
    /// ends the link as a drop.
    Not(String),
}

/// When a link's successor is next made, and after how long the one
/// after that.
struct Tries {
    next: Instant,
    again: Duration,
}

impl Tries {
    /// The first try of a link due at `due`.
    fn from(due: Instant) -> Self {
        Self {
            next: due,
            again: AGAIN_FIRST,
        }
    }

    /// A successor failed: the wait until the next, which begins now
    /// and is cut short where `by` comes sooner. The one after it is
    /// twice what this one was whole.
    fn failed(&mut self, by: Option<Instant>) -> Duration {
        let now = Instant::now();
        let waits = by.map_or(self.again, |by| {
            by.saturating_duration_since(now).min(self.again)
        });
        self.next = now + waits;
        self.again = (self.again * 2).min(AGAIN_MOST);
        waits
    }
}

/// What a way's node hears as its last link ends as `last`: that
/// end and what its way in said, or, where that link never stood
/// and the one `before` it ended as it was being made, how that one
/// ended and what its way in said. That one stood, and its end is
/// what the node goes on from: a drop it dials again after, or a
/// takeover by a link that carries the machine in its place. Told
/// the end of a successor that never came up, a node would take
/// the machine as one never up, and dial it as seldom as it dials
/// those. Why the link of the way `described` never stood is said
/// in the log, since its node says only the end it is told.
fn heard(
    described: &str,
    last: (io::Result<Ending>, Said),
    before: Option<(io::Result<Ending>, Said)>,
) -> (io::Result<Ending>, Said) {
    match (last, before) {
        ((Err(error), _), Some(before)) if never_stood(&error) => {
            said!(
                "{described}'s newer link never stood ({}): its node is told how the link \
                 before it ended",
                failure_said(&error)
            );
            before
        }
        (last, _) => last,
    }
}

/// Tells the log the link of the way `described`, which ended
/// `began` after it began, was handed on to a newer one that stands.
fn handed_on_said(described: &str, began: Duration) {
    said!("{described}'s link was handed on to a newer one, {began:?} after it began");
}

/// Runs the link over `first`, a connection the way `dial` made, as
/// [`super::run`] does, and each successor it is handed on to, until
/// the last of them ends: how that one ended, and what its way in
/// said. `refusals` holds what minds each link as this machine's
/// addresses move, and the budget each successor's dial takes its
/// turn from.
pub async fn run<S: Store>(
    dial: &impl Dial,
    (store, membership): (S, &impl Membership),
    first: Connection,
    (shares, starting): (Option<Places>, Starting),
    refusals: &Refusals,
) -> (io::Result<Ending>, Said) {
    let way = Way {
        dial,
        store,
        membership,
        shares,
        starting,
        refusals,
    };
    let mut link = way.begins(first, None);
    if !dial.ends_by_age() {
        // Nothing ends the way, so nothing that crosses its link is
        // dropped to move it: it runs for as long as it stands.
        return (link.running.await, link.said);
    }
    let described = dial.describe();
    let due = |link: &Link<'_>| link.began + SUCCEEDED_AT + spread(&described);
    let mut tries = Tries::from(due(&link));
    // How the link before this one ended, and what its way in said,
    // where this one was being made as it did.
    let mut before = None;
    loop {
        let times = (tries.next, due(&link) + IDLE_WITHIN);
        let dialled = tokio::select! {
            ended = &mut link.running => return heard(&described, (ended, link.said), before),
            dialled = way.dialled_again(&link.told, times) => dialled,
        };
        // A link old enough to be handed on stood, so its own end is
        // what its node hears from here.
        before = None;
        // A link something crossed as its turn came is tried again
        // no later than its wait for nothing to cross it ends, which
        // a wait that only grew would run past.
        let by = matches!(dialled, Err(Undialled::Crossed)).then_some(times.1);
        let handed = match dialled {
            Ok(dialled) => way.handed(&mut link, dialled).await,
            Err(Undialled::Crossed) => {
                Handed::Not("something began to cross it as its turn to be dialled came".to_owned())
            }
            Err(Undialled::Failed(error)) => {
                Handed::Not(format!("its way couldn't be dialled: {error}"))
            }
        };
        match handed {
            Handed::On(successor, began) => {
                handed_on_said(&described, began);
                link = successor;
                tries = Tries::from(due(&link));
            }
            Handed::Ended(successor, ended) => {
                let how = match &ended {
                    Ok(_) => "its far end left".to_owned(),
                    Err(error) => error.to_string(),
                };
                said!(
                    "{described}'s link ended as a newer one was being made for it ({}), {:?} \
                     after it began: the newer one is the way's link from now",
                    crate::declared::controls_escaped(&how),
                    link.began.elapsed()
                );
                let older = std::mem::replace(&mut link, successor);
                before = Some((ended, older.said));
                tries = Tries::from(due(&link));
            }
            Handed::Taken((taken, began), newer, stood) => {
                if stood {
                    handed_on_said(&described, began);
                    return newer;
                }
                // One that didn't stand carried nothing, so it
                // ended as no far end's leaving but as a failure.
                match &newer.0 {
                    // Why it never stood, and what its node is told,
                    // are said as that is judged ([`heard`]): when
                    // the older ended is known only here.
                    Err(error) if never_stood(error) => said!(
                        "{described}'s link ended as one taken over, {began:?} after it \
                         began, as a newer one was being made for it"
                    ),
                    Err(error) => said!(
                        "{described}'s link ended as one a newer link took over, {began:?} \
                         after it began, and the newer one made for it ended before it stood \
                         ({}): its node is told how the newer one ended",
                        failure_said(error)
                    ),
                    Ok(_) => {}
                }
                return heard(&described, newer, Some((Err(taken), link.said)));
            }
            Handed::Over => return (Ok(Ending::HandedOver), link.said),
            Handed::Not(why) => said!(
                "{described}'s link wasn't handed on to a newer one ({}): it stands unless \
                 the newer had asked for its machine's claim, which ends it as a drop, and the \
                 next is made for it in {:?}",
                crate::declared::controls_escaped(&why),
                tries.failed(by)
            ),
        }
    }
}
