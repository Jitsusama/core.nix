//! The one judge of a hold's program in which nothing presents: how
//! long it counts, from when, when it looks, and what it answers
//! whoever asks it.
//!
//! A program begun again by a bare command may stand at a question
//! on a terminal nobody has: its hold runs a program and nothing
//! presents. The bound is
//! [`NOT_PRESENTING_AFTER`], and it is counted from when the hold's
//! program is seen running with nothing presenting in it: from the
//! close of a connection whose hold then runs, or from the look that
//! first finds the hold woken. A parked hold counts nothing, and a
//! holder that waits for its turn reads as parked. The judgement
//! says, in the session's record ([`crate::node::stuck`]) and to its
//! own web ([`super`]), and never ends or begins anything: a loaded
//! machine presents late.
//!
//! A start that runs late is no stall, and is told from one by
//! what its program uses of the processor ([`super::works`]): a
//! count is judged at the bound where its program has stood still,
//! and where it works once it stands still or three minutes are
//! over, whichever is first.
//!
//! The look comes in time by a timer of the wait's own: one task at
//! the most a node, armed only while a count waits and gone when
//! none does, that sleeps to the earliest read or judgement and
//! makes the look the node makes as what is held changes
//! ([`Holdings::let_go_ended`]). A count begins at a close or at
//! that look, so no look on a pace is added.
//!
//! A hold nothing ever presented in has no close to count from. One
//! this node started in a fence, since this node began, is counted
//! from the look that first sees its program run, and its start's
//! asker is told once at the same bound ([`Holdings::sees_unnamed`]).
//! A hold older than this run of the node, or one no fence was said
//! of, as a session's that speaks at no worker socket, is none of
//! the judge's: what presented in it is not known here. What is
//! known of such a hold is the presence the node before this one
//! left for it, counted from this node's start and taken up where
//! nothing presents ([`super::before`]). Such a session may live
//! and be late to this node, so whoever asks is answered that it is
//! still on its way for [`RETURNS_WITHIN`] past its judgement
//! ([`NotPresenting::Returning`]); the judgement itself waits on
//! nothing.
//!
//! What the judge says of a session in a hold is asked by any part
//! of the node ([`Shared::not_presenting`]), as its regrow asks it
//! before it ends a hold, so nothing beside it counts a bound of its
//! own. The node's own regrow of one it judged so is beside it
//! ([`super::regrows`]), looked at by the judge's one look too.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::Instant;

use super::super::stands::ending;
use super::super::{Connection, Held, Holdings, Present};
use super::Became;
use super::works::{Found, Works};
use crate::declared::Kind;
use crate::forage;
use crate::node::{Shared, stood};
use crate::store::{Reading, Store};

/// How long a hold's program runs with nothing presenting in it
/// before the session that hung up there is judged not presenting,
/// where that program stands still ([`super::works`]): three times
/// the fifteen seconds a start on a loaded worker machine takes to
/// present.
pub(in crate::node) const NOT_PRESENTING_AFTER: Duration = Duration::from_secs(45);

/// How long past its judgement a presence the node before this one
/// left is answered an asker as still on its way: the longest a
/// session waits between two tries at a node's socket, so one that
/// lives and whose first try at this node failed has its next before
/// anything ends its hold on the judge's word.
pub(in crate::node) const RETURNS_WITHIN: Duration = Duration::from_secs(30);

/// How long after a finding told of a hold none more is, and how
/// much longer than [`NOT_PRESENTING_AFTER`] a telling waits for a
/// reading that holds its session's presence.
pub(in crate::node::worker) const PACE: Duration = Duration::from_secs(5 * 60);

/// How long an end said in a hold that starts its session again is
/// held before it is written ([`super::super::restarts`]): the
/// judgement ends nothing, so this is no bound of the judge's.
pub(in crate::node::worker) const END_HELD: Duration = Duration::from_secs(5 * 60);

/// The most characters of a machine's name a notice of the judge's
/// repeats.
pub(super) const MACHINE_MOST: usize = 40;

/// Since when a hold's program has run with nothing presenting in
/// it: by the node's own count of time, which no clock set anew
/// moves, and by the clock, for whoever reads it.
#[derive(Clone, Copy)]
pub(in crate::node::worker) struct Counted {
    since: Instant,
    pub(super) at: jiff::Timestamp,
}

impl Counted {
    /// A count that begins now.
    pub(super) fn now() -> Self {
        Self {
            since: Instant::now(),
            at: jiff::Timestamp::now(),
        }
    }

    /// When it began, by the node's own count of time.
    pub(super) fn since(&self) -> Instant {
        self.since
    }

    /// When it is judged, whatever its hold's program uses.
    fn judged_at(&self) -> Instant {
        self.since + NOT_PRESENTING_AFTER
    }

    /// Whether it has run [`NOT_PRESENTING_AFTER`].
    pub(super) fn over(&self) -> bool {
        self.since.elapsed() >= NOT_PRESENTING_AFTER
    }

    /// How many whole seconds it has run.
    pub(super) fn seconds(&self) -> u64 {
        self.since.elapsed().as_secs()
    }

    /// What the judge answers of it now, `found` what it finds of
    /// it as it would judge it and `next` when it reads next what
    /// its program uses. Where it is `unseen`, the count of a
    /// presence the node before this one left, one judged is
    /// answered as returning until [`RETURNS_WITHIN`] past its
    /// judgement's bound, and as any other from that instant on.
    fn answer(&self, found: Option<Found>, next: Instant, unseen: bool) -> NotPresenting {
        let returns = self.judged_at() + RETURNS_WITHIN;
        if found.is_some() && unseen && Instant::now() < returns {
            return NotPresenting::Returning {
                until: self.by_the_clock(returns),
            };
        }
        if found.is_some() {
            return NotPresenting::For { since: self.at };
        }
        let at = self.by_the_clock(next.max(self.judged_at()));
        NotPresenting::Until { at }
    }

    /// `then`, an instant of the node's own count of time, as the
    /// clock says it.
    fn by_the_clock(&self, then: Instant) -> jiff::Timestamp {
        let left = then.saturating_duration_since(Instant::now());
        jiff::Timestamp::now()
            .checked_add(jiff::SignedDuration::try_from(left).unwrap_or_default())
            .unwrap_or(self.at)
    }
}

/// When a connection closed whose presence came to stand, and whether
/// what became of it was said and told since.
#[derive(Clone, Copy)]
pub(in crate::node::worker) struct Closed {
    /// By the clock, for whoever is told.
    pub(super) at: jiff::Timestamp,
    /// Since when its hold's program has run with nothing presenting
    /// in it: from the close, or from the look that first saw the
    /// hold woken after a park; none while the hold is parked.
    counted: Option<Counted>,
    pub(super) told: bool,
    /// Whether this node never saw it: the presence is one the node
    /// before left ([`super::before`]), so its judgement alone is
    /// told, and no time its session hung up at.
    pub(super) unseen: bool,
    /// What the judge found of its count as it judged it, from when
    /// its session's record says it is not presenting, as it does
    /// until its hold presents, parks or ends.
    found: Option<Found>,
}

impl Closed {
    /// A close seen now.
    pub(in crate::node::worker) fn now() -> Self {
        Self {
            at: jiff::Timestamp::now(),
            counted: Some(Counted::now()),
            told: false,
            unseen: false,
            found: None,
        }
    }

    /// The close of a presence the node before this one left, which
    /// this node never saw: `counted` from its first sight of the
    /// hold running, and from its waking where it was kept parked.
    pub(in crate::node::worker) fn unseen(counted: Option<Counted>) -> Self {
        Self {
            counted,
            unseen: true,
            ..Self::now()
        }
    }

    /// Its count, begun now where a look finds its hold living and
    /// none runs.
    fn counts(&mut self) -> Counted {
        *self.counted.get_or_insert_with(Counted::now)
    }

    /// Whether it is to be told now that nothing presents in its
    /// hold, as a look finds that hold living: its count was judged
    /// and nothing was told of it since.
    pub(super) fn due(&self) -> bool {
        !self.told && self.found.is_some()
    }

    /// What the judge found of its count, once it judged it.
    pub(super) fn found(&self) -> Option<Found> {
        self.found
    }

    /// Has it wait on nothing, as its hold is found parked: a parked
    /// hold starts no program, and one woken later is counted anew.
    /// Its record says it no more ([`Holdings::settle`]).
    pub(super) fn rests(&mut self) {
        self.counted = None;
        self.found = None;
    }

    /// Whether its count has run [`PACE`] past its judgement, past
    /// which a reading that came up short is waited on no more.
    pub(super) fn long(&self) -> bool {
        (self.counted).is_some_and(|count| count.since.elapsed() >= NOT_PRESENTING_AFTER + PACE)
    }

    /// How many whole seconds its hold's program has run with
    /// nothing presenting in it.
    pub(super) fn seconds(&self) -> u64 {
        self.counted.map_or(0, |count| count.seconds())
    }
}

/// What the judge answers of a session in a hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum NotPresenting {
    /// The judge says it is not presenting: its program has run
    /// with nothing presenting in it, counted since then, for
    /// [`NOT_PRESENTING_AFTER`] and stands still, or for as long as
    /// one that works is waited on ([`super::works`]).
    For { since: jiff::Timestamp },
    /// Its program runs with nothing presenting in it, and is judged
    /// at this time where it stands still by then; one that works
    /// still is read again then.
    Until { at: jiff::Timestamp },
    /// The judge says it is not presenting, of a presence the node
    /// before this one left: this node never saw its session, which
    /// may live and be on its way here, so until this time whoever
    /// asks is answered so, and [`Self::For`] from then.
    Returning { until: jiff::Timestamp },
    /// A connection from it holds a session now, whichever session:
    /// one that presents there in another's place lets that one go
    /// at once.
    Presents,
    /// It is parked, as a holder that waits for its turn reads too:
    /// it runs no program, so nothing is counted.
    Parked,
    /// No hold of that id lies here with a holder that runs, or its
    /// end was asked.
    Unheld,
    /// It runs a program, and this node counts nothing of that
    /// session in it: it kept no close of it there, as after the
    /// node itself was started again or where sessions speak at no
    /// worker socket.
    Unseen,
}

/// A hold this node started in a fence in which nothing has presented
/// since its program was first seen running.
struct Unnamed {
    /// The hold's id.
    held: String,
    counted: Counted,
    /// Whether its start's asker was told, or the log that there is
    /// none.
    told: bool,
}

/// What the judge keeps beside each close: its one look, and the
/// holds nothing presented in.
#[derive(Default)]
pub(in crate::node::worker) struct Judge {
    /// What the node before this one left, waited on until it is
    /// taken up ([`super::before`]).
    pub(super) before: super::before::Before,
    /// What each hold's program that is counted was last seen to
    /// have used.
    pub(super) works: Works,
    /// The look armed for the earliest judgement, and when it comes.
    look: Option<(Instant, tokio::task::AbortHandle)>,
    /// Held by whoever makes a look, for as long as it is made.
    looking: Arc<Mutex<()>>,
    /// Each hold counted that nothing ever presented in, by its wake.
    unnamed: HashMap<String, Unnamed>,
    /// The wake of each hold that lies here in which a connection
    /// held a session since this node began.
    named: HashSet<String>,
    /// Each session judged not presenting whose regrow the node may
    /// ask of itself.
    pub(super) regrows: super::regrows::Regrows,
}

impl Held {
    /// Each count still to be judged, by its hold's wake: of a close
    /// that stands, and of a presence the node before left.
    pub(super) fn waits(&self) -> Vec<(String, Counted)> {
        let closes = (self.connections.values())
            .filter(|one| one.stands && one.holding.is_some())
            .filter_map(|one| Some((one.wake.clone()?, one.closed.as_ref()?)))
            .filter(|(_, closed)| closed.found.is_none())
            .filter_map(|(wake, closed)| Some((wake, closed.counted?)));
        closes.chain(self.judge.before.counts()).collect()
    }
}

impl Holdings {
    /// What a look holds while it is made, so the one the judge
    /// times and the ones the node makes come one at a time: two at
    /// once would each find the same session due and tell it twice.
    pub(in crate::node::worker) fn looking(&self) -> Arc<Mutex<()>> {
        Arc::clone(&self.lock().judge.looking)
    }

    /// Settles what the judge keeps as a look ends, a connection
    /// closes or one presents: the record of each session it said
    /// not presenting whose close stands so no more says it no more,
    /// at once ([`Shared::says_not_presenting`]); and the one look
    /// is armed for the earliest read or judgement of a count still
    /// to be judged ([`Works::next`]), or put down where none waits
    /// ([`Self::arms`]).
    pub(in crate::node::worker) fn settle<S: Store>(&self, shared: &Shared<S>) {
        let (said, next) = {
            let mut held = self.lock();
            let held = &mut *held;
            let of = (held.connections.values()).filter(|one| one.holding.is_some());
            (held.judge.named).extend(of.filter_map(|one| one.wake.clone()));
            let said: HashSet<String> = (held.connections.values())
                .filter(|one| one.stands)
                .filter(|one| one.closed.is_some_and(|closed| closed.found.is_some()))
                .filter_map(|one| Some(one.holding.as_ref()?.session.clone()))
                .collect();
            let waits = held.waits();
            held.judge.works.keeps(&waits);
            let works = &held.judge.works;
            let waits = (waits.iter()).map(|(wake, counted)| works.next(wake, *counted));
            let unnamed = (held.judge.unnamed.values())
                .filter(|one| !one.told)
                .map(|one| one.counted.judged_at());
            // One already over waits on the looks the node makes:
            // a look armed for it would be made again at once.
            let now = Instant::now();
            let next = waits.chain(unnamed).chain(held.judge.regrows.next());
            (said, next.filter(|at| *at > now).min())
        };
        for session in shared.said_not_presenting() {
            if !said.contains(&session) {
                shared.says_not_presenting(&session, None);
            }
        }
        self.arms(shared, next);
    }

    /// Arms the judge's one look for `next`, the earliest judgement
    /// that waits, where none is armed for then or sooner, and puts
    /// down the one armed where nothing waits. The look is the one
    /// the node makes as what is held changes, made by a task that
    /// sleeps until then: it judges what is due and arms the next.
    /// Nothing is armed where no runtime runs to sleep in.
    fn arms<S: Store>(&self, shared: &Shared<S>, next: Option<Instant>) {
        let mut held = self.lock();
        let armed = held.judge.look.take();
        let Some(at) = next else {
            if let Some((_, look)) = armed {
                look.abort();
            }
            return;
        };
        if let Some((sooner, look)) = armed {
            if sooner <= at && !look.is_finished() {
                held.judge.look = Some((sooner, look));
                return;
            }
            look.abort();
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let (holdings, shared) = (self.clone(), shared.clone());
        let look = runtime.spawn(async move {
            tokio::time::sleep_until(at).await;
            holdings.lock().judge.look = None;
            holdings.let_go_ended(&shared);
        });
        held.judge.look = Some((at, look.abort_handle()));
    }

    /// Counts each hold this node started in a fence since it began
    /// whose program runs and in which nothing has presented, from
    /// the look that first sees it so, and tells its start's asker
    /// once its count is over ([`Self::tells_asker`]). A hold that
    /// parks, ends or is asked to end is counted no more, and one
    /// woken is counted anew; one a session presents in is counted
    /// never again. The holds are read only where a fence is said
    /// of one, so a machine whose sessions speak at no worker socket
    /// pays one listing of the folder.
    pub(in crate::node::worker) fn sees_unnamed<S: Store>(&self, shared: &Shared<S>) {
        let dir = &shared.held;
        // A folder that can't be read says nothing of what lies in
        // it, so what is counted and named stands as it was.
        if !crate::hold::can_be_read(dir) {
            return;
        }
        let fenced = std::fs::read_dir(dir).is_ok_and(|entries| {
            (entries.filter_map(Result::ok))
                .any(|entry| entry.path().extension().is_some_and(|ext| ext == "fenced"))
        });
        let holds = if fenced {
            crate::hold::held(dir)
        } else {
            Vec::new()
        };
        let wake = |id: &str| crate::hold::wake(dir, id).to_str().map(str::to_owned);
        let lying: HashSet<String> = holds.iter().filter_map(|one| wake(&one.id)).collect();
        let runs: Vec<(String, &str)> = (holds.iter())
            .filter(|one| !one.parked && one.pid != 0 && !ending(dir, one))
            .filter(|one| began_since(&one.since, shared.run.began))
            .filter(|one| {
                let fence = crate::hold::fenced_in(dir, &one.id);
                matches!(fence, Some(Kind::Fence | Kind::Strict))
            })
            .filter_map(|one| Some((wake(&one.id)?, one.id.as_str())))
            .collect();
        let due: Vec<(String, Counted)> = {
            let mut held = self.lock();
            let held = &mut *held;
            let of = (held.connections.values()).filter(|one| one.holding.is_some());
            (held.judge.named).extend(of.filter_map(|one| one.wake.clone()));
            held.judge.named.retain(|wake| lying.contains(wake));
            let named = &held.judge.named;
            (held.judge.unnamed).retain(|wake, _| {
                !named.contains(wake) && runs.iter().any(|(running, _)| running == wake)
            });
            for (wake, id) in runs {
                if !named.contains(&wake) {
                    held.judge.unnamed.entry(wake).or_insert_with(|| Unnamed {
                        held: id.to_owned(),
                        counted: Counted::now(),
                        told: false,
                    });
                }
            }
            (held.judge.unnamed.values_mut())
                .filter(|one| !one.told && one.counted.over())
                .map(|one| {
                    one.told = true;
                    (one.held.clone(), one.counted)
                })
                .collect()
        };
        for (held, counted) in due {
            tells_asker(shared, &held, counted);
        }
    }

    /// What the judge answers of `session` in the hold `held` now,
    /// by the close this node kept of that session standing for
    /// that hold. A close whose hold was found woken by no look yet
    /// is counted from this ask.
    fn judged<S: Store>(&self, shared: &Shared<S>, held: &str, session: &str) -> NotPresenting {
        let dir = &shared.held;
        let holds = crate::hold::held(dir);
        let Some(one) = holds.iter().find(|one| one.id == held) else {
            return NotPresenting::Unheld;
        };
        let Some(wake) = crate::hold::wake(dir, held).to_str().map(str::to_owned) else {
            return NotPresenting::Unheld;
        };
        if ending(dir, one) {
            return NotPresenting::Unheld;
        }
        if one.parked || one.pid == 0 {
            return NotPresenting::Parked;
        }
        let mut locked = self.lock();
        let locked = &mut *locked;
        let of = |one: &&mut Connection| one.wake.as_ref() == Some(&wake) && one.holding.is_some();
        let (stand, present): (Vec<_>, Vec<_>) = (locked.connections.values_mut())
            .filter(of)
            .partition(|one| one.stands);
        if !present.is_empty() {
            return NotPresenting::Presents;
        }
        let asked = |one: &&mut Connection| {
            (one.holding.as_ref()).is_some_and(|holding| holding.session == session)
        };
        let closed = (stand.into_iter())
            .filter(asked)
            .find_map(|one| one.closed.as_mut());
        let Some(closed) = closed else {
            return NotPresenting::Unseen;
        };
        let (counted, works) = (closed.counts(), &locked.judge.works);
        let found = closed.found().or_else(|| works.found(&wake, counted));
        counted.answer(found, works.next(&wake, counted), closed.unseen)
    }
}

/// Whether a hold whose record says it started at `since` began in
/// this run of the node, which began at `began`, in milliseconds
/// since the epoch: only of such a hold does the node know that
/// nothing ever presented in it.
fn began_since(since: &str, began: i64) -> bool {
    (since.parse::<jiff::Timestamp>()).is_ok_and(|since| since.as_millisecond() >= began)
}

/// Tells the cell the book of starts names as the starter of the
/// hold `held` that no session names it, once its program has run
/// [`NOT_PRESENTING_AFTER`] by `counted`, this node's own first
/// sight of it and no asker's clock. Where the book names no asker
/// the log says so and nobody is told; where the store refuses the
/// finding the log says that, and it is tried no more. A carried
/// session's arrival is told to nobody: it lays its work down
/// before its program presents, nobody asked for a cell by it, and
/// its carry reads back how it landed.
fn tells_asker<S: Store>(shared: &Shared<S>, held: &str, counted: Counted) {
    let of = format!(
        "the hold {held}, started here in a fence, is named by no session {} s after its \
         program was seen running",
        counted.seconds()
    );
    let start = shared.starts.started(held, &shared.machine);
    if start.is_some_and(|start| start.moved_here()) {
        said!(
            "nobody is told that {of}: it is a carried session's arrival, which its carry \
             reads back"
        );
        return;
    }
    let starters = shared.starts.starters();
    let Some(asker) = (starters.of(&shared.machine, held)).and_then(super::address) else {
        said!("nobody is told that {of}: the book of starts names no asker of it");
        return;
    };
    let machine: String = forage::one_line(&shared.machine)
        .chars()
        .take(MACHINE_MOST)
        .collect();
    let named = stood::repeated(held).unwrap_or(stood::NO_ID);
    let way = stood::repeated(held).map_or_else(String::new, |held| {
        format!(" `mycelium attach {held}` there shows what it waits at.")
    });
    let text = format!(
        "The cell you asked for on {machine}, held there as {named}, is named by no session \
         {} s after its program was seen running: its hold still runs.{way}",
        counted.seconds()
    );
    match super::says(shared, &asker, &text) {
        Ok(()) => said!("told {asker} that {of}"),
        Err(error) => said!("{asker} can't be told that {of}: {error}"),
    }
}

impl<S: Store> Present<'_, S> {
    /// Judges what this connection stands for, as a look finds its
    /// hold living: where its count is over by what its hold's
    /// program uses ([`Works::found`]), its session's record says
    /// it is not presenting, from then until its hold presents,
    /// parks or ends ([`Holdings::settle`]), and whoever its web
    /// names is told, once a close ([`Self::tell`]). A count not yet
    /// begun, of a hold found woken, begins here. The record waits
    /// on no pace and no reading; the telling waits on both, as it
    /// did. `read` is the presences the store holds, read once a
    /// look.
    pub(in crate::node::worker) fn judge(&self, read: &mut Option<Arc<Reading>>) {
        let first = {
            let mut held = self.holdings.lock();
            let held = &mut *held;
            let Some(connection) = held.connections.get_mut(&self.id) else {
                return;
            };
            let Some(closed) = connection.closed.as_mut() else {
                return;
            };
            let counted = closed.counts();
            let first = closed.found.is_none();
            if first {
                closed.found = match connection.wake.as_deref() {
                    Some(wake) => held.judge.works.found(wake, counted),
                    None => counted.over().then_some(Found::Unread),
                };
            }
            let Some(found) = closed.found else {
                return;
            };
            let holding = connection.holding.clone();
            let wake = connection.wake.clone();
            let of = first.then_some(holding).flatten().zip(wake);
            of.map(|(of, wake)| (of, wake, counted, found))
        };
        if let Some((answered, wake, counted, found)) = first {
            let shared = self.shared;
            let reading = read.get_or_insert_with(|| shared.store.reading());
            let stuck = super::web::stuck(shared, reading, &answered, &wake, (counted, found));
            shared.says_not_presenting(&answered.session, Some(stuck));
        }
        self.tell(&Became::Unsaid, read);
    }
}

impl<S: Store> Shared<S> {
    /// What the one judge answers of `session` in the hold `held`
    /// now ([`NotPresenting`]): whether it judges that hold's
    /// program not presenting, counted since this node saw that
    /// session's connection close there.
    pub(in crate::node) fn not_presenting(&self, held: &str, session: &str) -> NotPresenting {
        self.lanes.judged(self, held, session)
    }
}
