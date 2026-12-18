//! A look that rests, and one that looks only at what stirred: a
//! look that finds nothing moved since this link's last whole look,
//! and nothing waiting on it, asks nothing of the disk and says
//! nothing, and one that finds a few hyphae named looks at those
//! alone ([`Exchange::looks_narrow`]).
//!
//! A look that was whole at every word a worker says would walk
//! every hypha that worker is given, and a node's busiest workers
//! hold the most: one word of one hypha would cost a walk of
//! hundreds, each second. What stirs a link nearly always names
//! the hypha it is of: the word heard ([`Exchange::hear`]), the
//! ledger the table of this machine's state tells of ([`Moved`]),
//! the record or folder the watch of the hyphae's files heard
//! ([`Watch::stirred`]), the ledger this process holds back
//! unwritten, the ask out and what is unsaid. A look takes those
//! for the hyphae to look at ([`Exchange::stirred_at`]), and is
//! whole only where it can't tell which they are: before a whole
//! look has stood, as a mark moves, as a word is heard that names
//! no hypha or is one more than are kept, as something waits that
//! is no one hypha's, as a watch doesn't hear, and as the machines
//! this node's links reach change. A whole look comes
//! [`WHOLE_EVERY`] after the last whatever was named: where that
//! look finds something to say that the looks before it kept
//! back, the log says so once a link, since it names a thing that
//! moves and tells nobody.
//!
//! A link looks each second, and at that pace alone a gift waits
//! up to a second to be said, and what its worker then says it
//! holds as long again to be written. So the share wakes its link
//! for a look ahead of that pace ([`Exchange::woken`]) as the table
//! tells of a gift to the link's other end, and as a ledger that a
//! word the link heard left held back unwritten comes due. A
//! ledger told, any other mark, and a ledger another link's word
//! or a look left held back wake no link and are found at each
//! link's next look at its pace: many links mind one, and woken
//! for it they would all look in the one moment. A folder of
//! ledgers or of marks made wakes one link alone, whose look has
//! the watch asked again. A
//! link between two workers beside each other is woken for
//! nothing: a look at once comes before the other worker marked
//! a carry's arrival, and what is said of the hypha's record so
//! soon crosses only by what that worker keeps of it until the
//! mark, in memory alone.
//! Looks so woken come no closer than [`WOKEN_EVERY`], and are
//! counted among none of those that read who was given what.
//!
//! What a look asks of the marks under this machine's state is
//! answered from what the table remembers of them, while it can
//! say that none moved ([`Moved::looking`]): a whole look then
//! asks the disk of no mark, and a mark that moved and told the
//! table nothing is found by no look until one of its machine's
//! moves.
//!
//! Each look is counted, in memory alone, as what it was and, where
//! it was whole, by the road that made it so ([`counted`]): what a
//! node's links spend on whole looks is then read by road, where
//! the log says nothing of a look.
//!
//! [`Watch::stirred`]: super::super::watch::Watch::stirred

use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::super::moved::{Moved, What};
use super::caught_up::Awaited;
use super::gifts_moved::Looks;
use super::quest_looked::{Gathered, shares_said};
use super::took_said::TookSaid;
use super::{Above, Exchange, Say, renamed};

mod counted;

use counted::{Looked, Road};

/// How long a link goes between two whole looks at the most, so a
/// change no table was told of is found within it.
pub(super) const WHOLE_EVERY: Duration = Duration::from_secs(60);

/// The least time between two looks a link is woken for ahead of
/// its pace, so things that move faster than that cost one look a
/// link each time it passes and no more.
pub(super) const WOKEN_EVERY: Duration = Duration::from_millis(250);

/// How many hyphae the words heard between two looks may name
/// before a word more has the next look whole: the other end
/// chooses the names, so they are kept only so far.
const HEARD_MOST: usize = 64;

/// What stirs a link short of a whole look.
struct Stirred {
    /// The hyphae to look at.
    hyphae: BTreeSet<String>,
    /// Whether something is owed the other end that is no one
    /// hypha's, so a look says it though no hypha stirred.
    owed: bool,
}

/// What a link keeps of the looks its share wakes it for.
#[derive(Default)]
struct Wake {
    /// Where the table stood as what moved was last weighed for a
    /// look: none until the link first looks or waits.
    weighed: Option<u64>,
    /// The ledger held back that this link next looks for.
    held: Option<HeldBack>,
    /// When the last ledger held back after that one is due, for a
    /// look of its own once that one's is called for.
    later: Option<Instant>,
    /// Whether a look is wanted that none was called for yet, kept
    /// so a wait given up for other work loses nothing.
    wanted: bool,
    /// When a look was last called for, by the link's clock.
    last: Option<tokio::time::Instant>,
    /// Whether the look now made is one called for here.
    woke: bool,
}

/// A ledger that a word this link heard left held back unwritten.
struct HeldBack {
    /// When it is due to be written.
    due: Instant,
    /// When that is by the link's clock, once the link waits for it.
    until: Option<tokio::time::Instant>,
}

impl HeldBack {
    /// One due at `due`, which the link has yet to wait for.
    const fn due_at(due: Instant) -> Self {
        Self { due, until: None }
    }
}

impl Wake {
    /// Keeps where the table `stood` as a look began, where the
    /// link neither looked nor waited yet: what moves from its
    /// first look on is weighed as it first waits, or a gift that
    /// moved while that look ran woke it for none.
    fn looks_from(&mut self, stood: u64) {
        self.weighed = self.weighed.or(Some(stood));
    }

    /// Keeps that a ledger a word this link heard first held back
    /// is due at `due`, where one is. One waited for already stands,
    /// and the last held back after it is looked for in its turn.
    fn holds_back(&mut self, due: Option<Instant>) {
        let Some(due) = due else {
            return;
        };
        match &self.held {
            Some(held) if due > held.due => self.later = self.later.max(Some(due)),
            Some(_) => {}
            None => self.held = Some(HeldBack::due_at(due)),
        }
    }

    /// When the link's wait for the ledger held back ends, by its
    /// own clock: none where none is held back. Reckoned once, as
    /// the link first waits for it, so a wait given up and begun
    /// again ends when it would have.
    fn held_until(&mut self) -> Option<tokio::time::Instant> {
        let held = self.held.as_mut()?;
        let left = held.due.saturating_duration_since(Instant::now());
        let until = (held.until).get_or_insert_with(|| tokio::time::Instant::now() + left);
        Some(*until)
    }

    /// Keeps that the wait for the ledger held back has ended, so a
    /// look is wanted for it, and no second one: a look that leaves
    /// it unwritten, as where another holds it, is followed by none.
    /// The last held back after it is waited for next.
    fn held_is_due(&mut self) {
        self.wanted |= self.held.is_some();
        self.held = self.later.take().map(HeldBack::due_at);
    }
}

/// What a link keeps of its looks' rest.
pub(super) struct Rest {
    /// What moved under this machine's state.
    pub(super) moved: Arc<Moved>,
    /// Where the table stood as the last whole look began, where it
    /// stood, moved on by each look since that was not whole: none
    /// until one does, and after a look that failed.
    stood: Option<u64>,
    /// When the last whole look ended: none before the first.
    whole_at: Option<Instant>,
    /// Whether a word that names no one hypha was heard on the
    /// link since the last look, or more names than are kept.
    stirred: bool,
    /// The hyphae the words heard since the last look named.
    heard: BTreeSet<String>,
    /// The machines this node's links reached as the last whole
    /// look began.
    linked: Option<BTreeSet<String>>,
    /// Whether the log was told that a rest would have kept back
    /// what a whole look said.
    missed_said: bool,
    /// What this link keeps of the hyphae renamed here, its marks
    /// read again at each whole look ([`Exchange::reads_marks`]).
    pub(super) renamed: renamed::Link,
    /// Where this end stands among its looks at who was given what,
    /// so the marks are read on those [`Looks::next`] names: a look
    /// that rests is counted among them ([`Looks::rested`]).
    pub(super) looks: Looks,
    /// What this end took from its worker and has yet to say,
    /// which a look says once a line is due
    /// ([`Exchange::says_took`]).
    pub(super) took: TookSaid,
    /// What this end keeps of the looks it is woken for
    /// ([`Exchange::woken`]).
    wake: Wake,
    /// What this end awaits of the hyphae it said anew to its
    /// worker ([`Exchange::keeps_read`]).
    pub(super) awaited: Awaited,
}

impl Rest {
    /// None yet, of the state folder `state`.
    pub(super) fn of(state: &Path) -> Self {
        Self {
            moved: Moved::of(state),
            stood: None,
            whole_at: None,
            stirred: false,
            heard: BTreeSet::new(),
            linked: None,
            missed_said: false,
            renamed: renamed::Link::default(),
            looks: Looks::default(),
            took: TookSaid::default(),
            wake: Wake::default(),
            awaited: Awaited::default(),
        }
    }

    /// Whether this link's last whole look stood: until one has, a
    /// look says every hypha anew, and none of them just given.
    pub(super) const fn stands(&self) -> bool {
        self.stood.is_some()
    }
}

#[cfg(test)]
thread_local! {
    /// How far ahead of the clock this thread's looks read the time
    /// ([`ahead_here`]).
    static AHEAD: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
    /// How many whole looks this thread made ([`whole_here`]).
    static WHOLE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The hyphae each look of this thread that was neither whole
    /// nor at rest looked at ([`narrow_here`]).
    static NARROW: std::cell::RefCell<Vec<Vec<String>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Has the looks of the thread that calls it read the time `by`
/// further ahead, for a test that can't wait a minute.
#[cfg(test)]
pub(super) fn ahead_here(by: Duration) {
    AHEAD.with(|ahead| ahead.set(ahead.get() + by));
}

/// How many whole looks the thread that calls it has made.
#[cfg(test)]
pub(super) fn whole_here() -> usize {
    WHOLE.with(std::cell::Cell::get)
}

/// The hyphae each look of the thread that calls it looked at,
/// of those that were neither whole nor at rest, in their order.
#[cfg(test)]
pub(super) fn narrow_here() -> Vec<Vec<String>> {
    NARROW.with_borrow(Clone::clone)
}

/// The time, as a look reads it.
#[cfg(not(test))]
pub(super) fn now() -> Instant {
    Instant::now()
}

/// The time, as a look reads it: ahead by what a test asked.
#[cfg(test)]
pub(super) fn now() -> Instant {
    Instant::now() + AHEAD.with(std::cell::Cell::get)
}

#[cfg(test)]
impl super::Places {
    /// Tells the table of this machine's state that the file at
    /// `path` moved, as its watch does, for a test of a link, whose
    /// tables watch nothing.
    pub(crate) fn told_moved(&self, path: &Path) {
        Moved::of(&self.state).hear(path);
    }
}

/// Takes an exchange apart field by field, so one added to it fails
/// the build until it is named here: among `kept`, which no look
/// waits on, or among `waits`, which the rest then reads.
macro_rules! apart {
    ($exchange:expr, kept: [$($kept:ident),* $(,)?], waits: [$($waits:ident),* $(,)?]) => {
        let Exchange { $($kept: _,)* $($waits,)* } = $exchange;
    };
}

impl Exchange {
    /// Looks at every shared quest for changes as
    /// [`Self::look_whole`] does, or at those something named
    /// alone ([`Self::looks_narrow`]), or rests: where nothing
    /// moved and nothing waits ([`Self::stirred_at`]) it says
    /// nothing and asks nothing of the disk.
    ///
    /// # Errors
    ///
    /// As [`Self::look_whole`] fails.
    pub fn look(&mut self) -> io::Result<Vec<Say>> {
        // What it asks of the marks its table may answer from memory.
        let _looking = self.rest.moved.looking();
        let at = now();
        self.says_took(at);
        self.rest.wake.looks_from(self.rest.moved.count());
        let woken = std::mem::take(&mut self.rest.wake.woke);
        let due = (self.rest.whole_at).is_none_or(|whole| at.duration_since(whole) >= WHOLE_EVERY);
        let stirred = self.stirred_at(at);
        let rests = (stirred.as_ref()).is_ok_and(|stirred| stirred.hyphae.is_empty());
        let by = match stirred {
            Ok(stirred) if !due => {
                // One woken ahead of the link's pace is none of the
                // looks its pace counts, or the marks were read oftener.
                if !woken {
                    self.rest.looks.rested();
                }
                if rests && !stirred.owed {
                    self.counts_look(Looked::Rest);
                    return Ok(Vec::new());
                }
                self.counts_look(Looked::Narrow);
                return self.looks_narrow(&stirred.hyphae);
            }
            Ok(_) => Road::Floor,
            Err(road) => road,
        };
        let stood = self.rest.moved.count();
        self.rest.linked = self.linked.as_ref().map(|linked| linked());
        self.rest.stirred = false;
        self.rest.heard.clear();
        #[cfg(test)]
        WHOLE.with(|whole| whole.set(whole.get() + 1));
        self.rest.looks.woken(woken);
        let read = self.rest.looks.read();
        let looked = self.look_whole();
        let read = self.rest.looks.read() != read;
        self.counts_look(Looked::Whole { by, read });
        self.rest.looks.woken(false);
        self.rest.whole_at = Some(now());
        self.rest.stood = looked.is_ok().then_some(stood);
        if rests && let Ok(says) = &looked {
            self.says_missed(says);
        }
        looked
    }

    /// Counts the look now made, of this link, as what it `looked`
    /// ([`counted`]).
    fn counts_look(&self, looked: Looked) {
        counted::count(&self.places.state, &self.other, looked);
    }

    /// Looks at the hyphae in `stirred` alone, each as a whole look
    /// looks at it ([`Self::looks_past`]), and says what that
    /// finds with what is owed and what is asked in its turn: every
    /// other hypha this link says stands as the last look said it.
    /// Nothing a whole look does once for the link is done: the
    /// gifts and what stands above them are read no more than
    /// they were, so who was given each hypha is told as it last
    /// was.
    ///
    /// # Errors
    ///
    /// As a look at one of them fails, where nothing more is to be
    /// said; the next look is then whole.
    fn looks_narrow(&mut self, stirred: &BTreeSet<String>) -> io::Result<Vec<Say>> {
        #[cfg(test)]
        NARROW.with_borrow_mut(|narrow| narrow.push(stirred.iter().cloned().collect()));
        self.rest.heard.clear();
        self.places.ledgers().write_due();
        let looked = self.looks_at_each(stirred);
        self.look_failed = looked.as_ref().err().map(ToString::to_string);
        if looked.is_err() {
            self.rest.stood = None;
        }
        let mut turns = self.ask_in_turn();
        turns.extend(self.outbox_again());
        let says = self.with_more(looked, turns)?;
        Ok(self.outbound(says))
    }

    /// What a look at the hyphae in `stirred` says, each one this
    /// link said at its last look: the hyphae shared where what is
    /// told of one of them changed or it is shared no longer, what
    /// is held of each, and what was owed.
    fn looks_at_each(&mut self, stirred: &BTreeSet<String>) -> io::Result<Vec<Say>> {
        let ledgers = self.places.ledgers();
        self.says_what_failed();
        let mut look = Gathered::default();
        for id in stirred {
            self.looks_past(&ledgers, id.clone(), false, &mut look)?;
        }
        let mut moved = false;
        for id in stirred {
            let before = self.told.remove(id);
            let mut told = look.shares.remove(id);
            if let (Some(told), Some(before)) = (&mut told, &before) {
                told.given.clone_from(&before.given);
                told.reaches.clone_from(&before.reaches);
                told.writes.clone_from(&before.writes);
            }
            moved |= told != before;
            self.told.extend(told.map(|told| (id.clone(), told)));
            self.whole.remove(id);
        }
        self.whole.extend(look.whole);
        self.passed_over.extend(look.passed_over);
        let shares = std::mem::take(&mut self.told);
        let mut says = Vec::new();
        if moved {
            says.push(shares_said(&shares, &self.reached, self.known.says()));
        }
        says.extend(look.holds);
        says.append(&mut self.owed);
        self.look_stands(&shares);
        self.told = shares;
        Ok(says)
    }

    /// Takes what the other end said, returning what this end says back,
    /// to a worker over what it said ([`Self::over_theirs`]). Of what a
    /// worker beside this one said only a carry's handover is heard
    /// ([`Self::heard_of_sibling`]), and it is said back nothing else
    /// ([`Self::said_to_sibling`]). The next look looks at the quest
    /// the word names, and is whole where it names none or comes
    /// after [`HEARD_MOST`] were named since the last.
    ///
    /// # Errors
    ///
    /// As [`Self::answer`] fails.
    pub fn hear(&mut self, say: Say) -> io::Result<Vec<Say>> {
        match say.quest() {
            Some(id) if self.rest.heard.len() < HEARD_MOST => {
                self.rest.heard.insert(id.to_owned());
            }
            _ => self.rest.stirred = true,
        }
        let began = Instant::now();
        let heard = self.heard(say);
        let due = self.places.ledgers().due_since(began);
        self.rest.wake.holds_back(due);
        Ok(self.outbound(heard?))
    }

    /// Waits until the share of `exchange` wants a look ahead of
    /// its link's pace, and for ever where the end shares nothing
    /// or its other end is a worker beside this one, which takes a
    /// hypha's record only once it marked the arrival: until the
    /// table tells of something moved that wakes this
    /// link ([`Self::wakes_for`]), or a ledger that a word it
    /// heard left held back unwritten is due, and then until
    /// [`WOKEN_EVERY`] has passed since the last look so called
    /// for. The look made next is then counted as none of its
    /// pace's. A wait given up for other work loses nothing: what
    /// it found wanted is kept, and what moved meanwhile is weighed
    /// as it is begun again.
    pub async fn woken(exchange: &mut Option<Self>) {
        let Some(exchange) = exchange.as_mut().filter(|end| !end.sibling()) else {
            return std::future::pending().await;
        };
        let mut told = exchange.rest.moved.tells();
        while !exchange.wakes() {
            let heard = match exchange.rest.wake.held_until() {
                Some(until) => tokio::time::timeout_at(until, told.changed()).await,
                None => Ok(told.changed().await),
            };
            match heard {
                Ok(Ok(())) => {}
                Err(_) => exchange.rest.wake.held_is_due(),
                // The table is kept by this end, so it tells for as
                // long as this waits; were it gone, nothing would.
                Ok(Err(_)) => return std::future::pending().await,
            }
        }
        let wake = &mut exchange.rest.wake;
        if let Some(last) = wake.last {
            tokio::time::sleep_until(last + WOKEN_EVERY).await;
        }
        wake.last = Some(tokio::time::Instant::now());
        wake.wanted = false;
        wake.woke = true;
    }

    /// Whether a look is wanted ahead of the link's pace: one found
    /// wanted before and not called for yet, or something the table
    /// tells moved since it was last weighed that wakes this link.
    /// What moved before the link first looked or waited is its
    /// first look's to find, which comes as it opens.
    fn wakes(&mut self) -> bool {
        if self.rest.wake.wanted {
            return true;
        }
        let (wakes, now) = match self.rest.wake.weighed {
            Some(weighed) => {
                let wakes = |what: &What| self.wakes_for(what);
                self.rest.moved.wakes_since(weighed, wakes)
            }
            None => (false, self.rest.moved.count()),
        };
        self.rest.wake.weighed = Some(now);
        self.rest.wake.wanted = wakes;
        wakes
    }

    /// Whether `what` moved calls for a look ahead of the link's
    /// pace: a gift to the other end's machine alone. A ledger,
    /// which many links may mind, and any other mark, which every
    /// link minds, wait for each link's next look at its pace.
    fn wakes_for(&self, what: &What) -> bool {
        match what {
            What::Gift(worker) => *worker == self.other,
            What::Ledger(_) | What::Anything => false,
        }
    }

    /// What stirs this link at a look made at the time `at`, where
    /// it can be told short of a whole look, and none where it
    /// can't. The hyphae to look at are those the words heard since
    /// the last look named, those something asked, unsaid or put
    /// off waits on ([`Self::awaited`]), those whose ledgers this
    /// process holds back unwritten or the table tells of as moved
    /// since, where this link minds them ([`Self::minds`]), and
    /// those the watch of the quests' files heard something of
    /// ([`super::super::watch::Watch::stirred`]). It can't be told
    /// before a whole look has stood, once a word that names no
    /// hypha was heard, where something waits that is no one
    /// hypha's, where this node's links reach other machines than
    /// they did, where either watch can't say what moved, where a
    /// mark moved, and where one of the hyphae named is not one
    /// this link said at its last look and serves still
    /// ([`Self::says_still`]). Where it can, what the table told
    /// is read no more; where it can't, the road that has the look
    /// whole is said, the first it meets, and of marks moved
    /// whether each was a gift to another machine than the other
    /// end's ([`Road`]).
    fn stirred_at(&mut self, at: Instant) -> Result<Stirred, Road> {
        // An ahead file bound to the other end since this link last
        // looked is found whole: no look need have named its hypha.
        if self.ahead_bound_anew() {
            return Err(Road::Bound);
        }
        let stood = self.rest.stood.ok_or(Road::Unstood)?;
        if self.rest.stirred {
            return Err(Road::Word);
        }
        let mut stirred = self.awaited(at).ok_or(Road::Waits)?;
        stirred.hyphae.extend(self.rest.heard.iter().cloned());
        let linked = self.linked.as_ref().map(|linked| linked());
        if linked != self.rest.linked {
            return Err(Road::Reach);
        }
        let watched = self.watch.stirred().ok_or(Road::Watch)?;
        stirred.hyphae.extend(watched);
        let unwritten = self.places.ledgers().unwritten_here();
        let (moved, now) = self.rest.moved.since(stood).ok_or(Road::Watch)?;
        let held = unwritten.into_iter().map(What::Ledger);
        let mut mark = None;
        for what in moved.into_iter().chain(held) {
            // Once a mark moved the look is whole: no ledger is asked of.
            let minded = mark.is_none() && self.minds(&what);
            match what {
                What::Ledger(id) if minded => {
                    stirred.hyphae.insert(id);
                }
                What::Ledger(_) => {}
                What::Gift(to) if to != self.other => {
                    mark.get_or_insert(Road::GiftsElsewhere);
                }
                What::Gift(_) | What::Anything => mark = Some(Road::Mark),
            }
        }
        if let Some(road) = mark {
            return Err(road);
        }
        if !stirred.hyphae.iter().all(|id| self.says_still(id)) {
            return Err(Road::Unsaid);
        }
        self.rest.stood = Some(now);
        Ok(stirred)
    }

    /// Whether quest `id` is one this link said at its last look
    /// and would say at a whole look now: shared here still, and
    /// served the other end still. One that is not is the whole
    /// look's to say or to leave out.
    fn says_still(&self, id: &str) -> bool {
        let shared = || self.places.ledgers().shares_surely(id).unwrap_or(false);
        self.told.contains_key(id) && shared() && self.serves(id)
    }

    /// Whether `what` moved may change what this link's look finds:
    /// anything unplaced may, and a ledger where the other end is
    /// served every quest, or where it is a worker and the quest is
    /// one this link said or passed over, one it is given, one above
    /// such a one, or one it began.
    fn minds(&self, what: &What) -> bool {
        let What::Ledger(id) = what else {
            return true;
        };
        if !(self.lent() || self.sibling()) {
            return true;
        }
        self.told.contains_key(id)
            || self.passed_over.contains(id)
            || self.untaken.above.contains(id)
            || self.places.given(&self.other, id)
            || self.places.began(&self.other, id)
            || self.says_record_beside(id)
            || self.names_ahead(id)
    }

    /// What this link asked, owes or put off that waits on a look
    /// at the time `at`, where each such thing is some one hypha's
    /// or is only to be said: the hyphae of what is unsaid, of an
    /// ask out or waiting its turn, of a look that failed after it
    /// took something in or left a quest unlooked, and of what is
    /// due by `at` of an ended quest's scratch in use and of a
    /// quest this machine may not read; and whether a word is owed
    /// the other end. None where something waits that only a whole
    /// look finds: the quests this end knows unsaid, a gate or an
    /// outbox kept, a clone being made, a look that failed, a quest
    /// passed by or named by its id alone, the judgings a look left
    /// over once a look reads who was given what
    /// ([`Looks::reads_next`]), which alone judges on, a file with
    /// no body or a quest deleted whole, the quests above just lifted or to be
    /// decided again, a gift untaken, and what is due by `at` of a
    /// quest refused and of a walk of the quests made here.
    fn awaited(&self, at: Instant) -> Option<Stirred> {
        apart!(
            self,
            kept: [
                places, machine, other, told, findings, pieces, left, watch, too_large,
                handed, spent_told, home, sent_here, by_name, named_refused, looked_at,
                theirs, ahead, asks, out, passed_said, answered, said_again, untrue,
                told_untrue, cut_said, beside_as, apart_beside, unseen_said, readme_ended,
                stands_over, full, long, waited, settled, held_journeys, rehashed,
                whole_refused, users, mover, take_up_wait, refused, stopped_holds,
                stopped_said, ended, unnamed, refused_holds, living_there, worker,
                undeclared, beside, held_back, ungiven_holds, whole, passed_over,
                unsaid_told, gates, outbox_said, outbox_hashes, outbox_failed, made, record,
                given_said, judge, linked, cuts, reached, reaches_said, judged, rest,
            ],
            waits: [
                unsaid, spent_owed, cloning, wanted, to_want, unanswered, unbegun, unplaced,
                owed, above_again, look_failed, unlooked, passed_by, named_alone, took_in,
                gate_wanted, outbox_passed, judged_to, deleted_whole, no_body, above,
                untaken, take_up_again, sweep_again, unread, made_here, known,
            ]
        );
        let asked = !(gate_wanted.is_empty() && outbox_passed.is_empty());
        let looked = *above_again
            || look_failed.is_some()
            || (judged_to.is_some() && self.rest.looks.reads_next())
            || !(passed_by.is_empty() && named_alone.is_empty());
        let sent = no_body.coming
            || !(deleted_whole.quests.is_empty()
                && no_body.quests.is_empty()
                && no_body.unasked.is_empty());
        let put_off = *above == Above::Lifted || untaken.unheld || !cloning.idle();
        let walks = self.made_by_the_other() && made_here.again.is_none_or(|again| again <= at);
        let due = take_up_again.is_some_and(|again| again <= at);
        if known.owed() || asked || looked || sent || put_off || walks || due {
            return None;
        }
        let files = wanted
            .keys()
            .chain(unanswered)
            .chain(unbegun.keys())
            .chain(unplaced);
        let of_files = files.map(|(quest, _)| quest);
        let named = (unsaid.keys().chain(spent_owed.keys())).chain(to_want.keys());
        let walked = took_in.keys().chain(unlooked);
        let swept = sweep_again.iter().filter(|(_, again)| **again <= at);
        let unseen = unread.iter().filter(|(_, unread)| unread.again <= at);
        let late = swept
            .map(|(quest, _)| quest)
            .chain(unseen.map(|(quest, _)| quest));
        let hyphae = of_files.chain(named).chain(walked).chain(late);
        Some(Stirred {
            hyphae: hyphae.cloned().collect(),
            owed: !owed.is_empty(),
        })
    }

    /// Tells the log, once a link, that this look said what a rest
    /// would have kept back: it was whole only for the minute since
    /// the last, nothing having stirred the link, and found `says`
    /// to say, so something moved that told nobody.
    fn says_missed(&mut self, says: &[Say]) {
        let Some(first) = says.first() else {
            return;
        };
        if std::mem::replace(&mut self.rest.missed_said, true) {
            return;
        }
        let of = first.quest().unwrap_or("what it shares");
        said!(
            "a look at rest would have missed {} to say to {}, the first of {of}: nothing \
             told this machine's share that it moved, so it was found by the whole look a \
             link makes each {}s and not within a second; this link says so once",
            says.len(),
            self.other,
            WHOLE_EVERY.as_secs()
        );
    }
}
