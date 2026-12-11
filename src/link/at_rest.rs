//! The links a node lets rest: of the machines it links itself, those
//! whose link it dropped because nothing was on them, kept to be
//! dialled again before anything names them. One record for the node,
//! as every copy of its [`super::refused::Refusals`] shares it, kept
//! while the node runs and no longer: a node that starts dials every
//! way it is given, so nothing rests across a start.
//!
//! What judges a link idle asks its rest ([`AtRest::ask`]); each way
//! that reaches the machine hears it ([`AtRest::down`]) and drops its
//! link, the first of them taking the rest ([`AtRest::taken`]) so it
//! is marked and said once; and each waits until the machine is
//! dialled again ([`AtRest::dial`], [`AtRest::up`]). A machine at rest
//! says nothing: what judges reads it as a machine out of reach, so
//! a rest is never evidence of anything, and what would act on it
//! dials it first.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use tokio::sync::Notify;

use super::aside::StoodAside;

/// The words that end what a machine at rest is said stopped by, in
/// what a node answers of its machines
/// ([`crate::facts::Stopped::rests`]).
pub const SAID: &str = "its link is let rest";

/// How a node that lets links rest paces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// How often it looks at the links it would let rest.
    pub every: Duration,
    /// For how many seconds a machine's row must have said its link
    /// would rest, at every look, before it is let rest.
    pub apart: i64,
    /// After how many seconds a machine at rest is dialled again
    /// whatever is known of it, so that what the node hears of it by
    /// no other road is heard that often.
    pub most: i64,
}

impl Pace {
    /// A look a minute, a rest after ten minutes, a dial after an
    /// hour.
    pub const USUAL: Self = Self {
        every: Duration::from_secs(60),
        apart: 10 * 60,
        most: 60 * 60,
    };
}

/// For how long a machine dialled again out of its rest is still
/// awaited by whatever names it ([`AtRest::waits_on`]): as long as an
/// ask waits for its link and a turn of its way's besides. Only the
/// first to name it took it out of its rest; a start, a run or an
/// ask that named it seconds later read a machine plainly out of
/// reach, and was refused where the first one waited. It is also
/// the minute a take's dial of a machine standing aside is kept to
/// ([`super::aside::StoodAside::names`]).
pub const DIALLED_FOR: Duration = Duration::from_secs(60);

/// How long no rest is asked of a machine whose rest couldn't be
/// marked ([`AtRest::unmarkable`]). Its link was dropped before the
/// mark was tried and dialled again as it failed, and asked again at
/// the next look that found it due, a store that fails for an hour
/// had its standing link cut and dialled every ten minutes.
pub const UNMARKED_FOR: Duration = Duration::from_secs(60 * 60);

/// The machines at rest, and those whose rest is asked.
#[derive(Debug, Clone, Default)]
pub struct AtRest(Arc<Kept>);

#[derive(Debug, Default)]
struct Kept {
    of: Mutex<Of>,
    /// Told at each change.
    moved: Notify,
    /// The ways that stand aside, which are no rest: kept here so
    /// what asks of a machine by name, which holds this record,
    /// reaches them ([`AtRest::aside`]).
    aside: StoodAside,
}

#[derive(Debug, Default)]
struct Of {
    /// Each machine whose rest is asked and no way has taken, with
    /// why.
    asked: BTreeMap<String, String>,
    /// Each machine at rest.
    resting: BTreeMap<String, Rest>,
    /// How many asks are put to each machine's link now and not yet
    /// answered ([`AtRest::asked_of`]).
    asking: BTreeMap<String, usize>,
    /// Each machine dialled again out of its rest, with until when
    /// it is awaited still ([`DIALLED_FOR`]).
    dialled: BTreeMap<String, tokio::time::Instant>,
    /// Each machine whose rest couldn't be marked, with until when
    /// no rest is asked of it ([`UNMARKED_FOR`]).
    unmarked: BTreeMap<String, tokio::time::Instant>,
    /// Each way kept still, by the number it was counted under,
    /// with what names the machine it reaches ([`AtRest::kept`]).
    ways: BTreeMap<u64, Reaches>,
    /// The number the next way kept is counted under.
    next_way: u64,
    /// Each machine whose rest a way kept no longer forgot while
    /// another way to it was kept, the dial that way makes not yet
    /// said ([`AtRest::brings`]).
    unsaid: BTreeSet<String>,
}

/// What names the machine a way reaches, at each look: never run
/// while the record is held, since it is a dial's own code. With
/// it, the name the node kept over the way as the way was first
/// kept, where it kept one ([`Counted::named_before`]).
#[derive(Clone)]
struct Reaches(
    Arc<dyn Fn() -> Option<String> + Send + Sync>,
    Option<String>,
);

impl std::fmt::Debug for Reaches {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Reaches")
    }
}

/// A way counted as kept, for as long as this is ([`AtRest::kept`]):
/// while one that reaches a machine is, a way to it kept no longer
/// leaves the machine's dial awaited ([`AtRest::forget`]).
#[derive(Debug)]
pub struct Counted {
    at_rest: AtRest,
    way: u64,
}

impl Counted {
    /// Forgets `machine`'s rest as the way this counts is kept no
    /// longer, or named no longer, as [`AtRest::forget`] does but
    /// asking of every way kept other than this one: whether it was
    /// at rest. So a way forgets from where it stands, its count
    /// still held, and its own count is never read as another
    /// way's. Until then the count was let go first, by the order
    /// of two lines, and a way named no longer was counted no more
    /// while its task ran on (VTE40Q's row 9fa1043a).
    pub fn forgets(&self, machine: &str) -> bool {
        self.at_rest.forgotten(machine, Some(self.way))
    }

    /// Counts the way among those that may yet bring `machine`'s
    /// link ([`AtRest::may_bring`]) until a link over it names one
    /// in this run of the node: `machine` is the name the node
    /// keeps over it, read once as the way is first kept. A
    /// forgetting counts such a way to no machine still
    /// ([`AtRest::forget`]), as this did: with the machine's other
    /// way aside an ask was answered at once though this way
    /// dialled still (the owner's row, 5c8643ec).
    #[must_use]
    pub fn named_before(self, machine: Option<String>) -> Self {
        if let Some(reaches) = self.at_rest.of().ways.get_mut(&self.way) {
            reaches.1 = machine;
        }
        self
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        // Taken out under the record's guard and let go after it:
        // what it holds of a dial is the dial's own to drop.
        let gone = self.at_rest.of().ways.remove(&self.way);
        drop(gone);
    }
}

/// An ask put to a machine's link, for as long as this is kept: no
/// rest of the machine is taken until it is dropped
/// ([`AtRest::asked_of`]).
#[derive(Debug)]
pub struct Busy {
    at_rest: AtRest,
    machine: String,
}

impl Drop for Busy {
    fn drop(&mut self) {
        let mut of = self.at_rest.of();
        if let Some(left) = of.asking.get_mut(&self.machine) {
            *left = left.saturating_sub(1);
            if *left == 0 {
                of.asking.remove(&self.machine);
            }
        }
    }
}

/// A machine's rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rest {
    /// When its link was dropped, in seconds since the epoch.
    pub since: i64,
    /// Why it was let rest.
    pub why: String,
}

impl Rest {
    /// What the machine is said stopped by, in what a node answers
    /// of its machines and of its health: why it was let rest, then
    /// the words a reader knows a rest by ([`SAID`]).
    #[must_use]
    pub fn said(&self) -> String {
        format!("{}; {SAID}", self.why)
    }
}

impl AtRest {
    /// Asks that `machine`'s link rest, saying `why`: false of one
    /// asked already or at rest, whose first why stands, and of one
    /// whose rest couldn't be marked within [`UNMARKED_FOR`].
    pub fn ask(&self, machine: &str, why: &str) -> bool {
        let now = tokio::time::Instant::now();
        let mut of = self.of();
        of.unmarked.retain(|_, until| now < *until);
        if of.asked.contains_key(machine)
            || of.resting.contains_key(machine)
            || of.unmarked.contains_key(machine)
        {
            return false;
        }
        of.asked.insert(machine.to_owned(), why.to_owned());
        drop(of);
        self.0.moved.notify_waiters();
        true
    }

    /// Says something is asked of `machine` over its link until
    /// what this answers is dropped: a rest asked of the machine
    /// meanwhile is taken by no way ([`Self::taken`]), so the link
    /// isn't dropped under what it carries. A rest was asked on what
    /// a look read, and an ask put to the link after that reading, or
    /// one unanswered longer than a link is watched before it rests,
    /// as a room's update may be, shows in no reading.
    #[must_use]
    pub fn asked_of(&self, machine: &str) -> Busy {
        *self.of().asking.entry(machine.to_owned()).or_default() += 1;
        Busy {
            at_rest: self.clone(),
            machine: machine.to_owned(),
        }
    }

    /// Takes the rest asked of `machine`, as its link is dropped at
    /// `since`: the rest, for the first way to take it, which marks
    /// and says it; none for any other, and where none was asked. One
    /// asked while something is asked of the machine
    /// ([`Self::asked_of`]) is taken back, one line in the log saying
    /// so, and no way takes it.
    pub fn taken(&self, machine: &str, since: i64) -> Option<Rest> {
        let mut of = self.of();
        if of.asking.contains_key(machine) {
            let asked = of.asked.remove(machine).is_some();
            drop(of);
            if asked {
                said!("{machine}'s link is not let rest: something is asked of it now");
            }
            return None;
        }
        let why = of.asked.remove(machine)?;
        let rest = Rest { since, why };
        of.resting.insert(machine.to_owned(), rest.clone());
        // A dial left unsaid from a rest before this one is none of
        // this rest's.
        of.unsaid.remove(machine);
        Some(rest)
    }

    /// Has `machine` dialled again, saying `why` in the one line the
    /// log holds of it: whether it was at rest. A rest asked that no
    /// way took yet is taken back unsaid: nothing was dropped for it.
    pub fn dial(&self, machine: &str, why: &str) -> bool {
        // The rest goes and the dial is noted under one guard: what
        // named the machine between the two would read it neither at
        // rest nor dialled, and not wait (council 000023: F3, F15,
        // F21).
        let mut of = self.of();
        let asked = of.asked.remove(machine).is_some();
        let rested = of.resting.remove(machine).is_some();
        if rested {
            let until = tokio::time::Instant::now() + DIALLED_FOR;
            of.dialled.insert(machine.to_owned(), until);
        }
        drop(of);
        if asked || rested {
            self.0.moved.notify_waiters();
        }
        if rested {
            said!("{machine}'s link, let rest, is dialled again: {why}");
        }
        rested
    }

    /// Takes back `machine`'s rest, which couldn't be marked, as
    /// [`Self::dial`] does and saying so, and has no rest asked of
    /// it for [`UNMARKED_FOR`], one more line saying that: whether it
    /// was at rest.
    pub fn unmarkable(&self, machine: &str) -> bool {
        let until = tokio::time::Instant::now() + UNMARKED_FOR;
        let first = (self.of().unmarked)
            .insert(machine.to_owned(), until)
            .is_none();
        if first {
            said!(
                "{machine}'s link is let rest no more for {} minutes: its rest could not be \
                 marked",
                UNMARKED_FOR.as_secs() / 60
            );
        }
        self.dial(machine, "it could not be marked out of reach")
    }

    /// Has `machine` dialled again as [`Self::dial`] does, for one
    /// that needs its link: whether it waits for the link, as the
    /// first to name a machine at rest does and each that names it
    /// within [`DIALLED_FOR`] of that dial.
    pub fn waits_on(&self, machine: &str, why: &str) -> bool {
        self.dial(machine, why) || self.dialled(machine)
    }

    /// Whether `machine` was dialled out of its rest within
    /// [`DIALLED_FOR`], its link perhaps not in yet.
    fn dialled(&self, machine: &str) -> bool {
        let now = tokio::time::Instant::now();
        let mut of = self.of();
        of.dialled.retain(|_, until| now < *until);
        of.dialled.contains_key(machine)
    }

    /// Whether whatever names `machine` waits for its link: it is at
    /// rest, and is dialled as it is named, or was dialled out of
    /// its rest within [`DIALLED_FOR`].
    pub fn awaited(&self, machine: &str) -> bool {
        self.rests(machine) || self.dialled(machine)
    }

    /// Whether a way may yet bring `machine`'s link: no way to it
    /// stands aside ([`StoodAside::stands`]), or more ways that
    /// reach it are kept ([`Self::kept`]) than stand aside, a way
    /// no link named a machine over in this run counted by the name
    /// kept before ([`Counted::named_before`]), as one aside is.
    /// What is asked over the link of a machine dialled out of its
    /// rest ([`crate::link::starts::Asks`]) waits for that link
    /// only while this holds, and so does the node's own wait as a
    /// run or a carry names the machine, where its wait as a start
    /// names it reads none of it: once each way to the machine
    /// stands aside, no dial of the rest is on its way, and what
    /// waited on waited the whole of its patience for nothing
    /// (council 000138: F1, F7, F11, F15). Each way is asked with
    /// the record let go, as [`Self::forget`] asks them.
    #[must_use]
    pub fn may_bring(&self, machine: &str) -> bool {
        let aside = self.0.aside.standing(machine);
        let kept = || self.of().ways.values().cloned().collect::<Vec<Reaches>>();
        let reaches = |way: &&Reaches| {
            let named = (way.0)().or_else(|| way.1.clone());
            named.as_deref() == Some(machine)
        };
        aside == 0 || kept().iter().filter(reaches).count() > aside
    }

    /// Counts a way as kept, until what this gives is dropped:
    /// `machine` names the machine it reaches at each look, none
    /// until a link over it has said one. Counted from when the way
    /// is first kept, and not from when it first hears a rest: where
    /// a rest couldn't be marked, the way that took it dialled again
    /// before the other heard of it, and that way going forgot the
    /// hour and the dial though the other linked the machine still
    /// (council 000032: F19). A way that names no machine yet, or
    /// another, holds none of this one's hour or dial standing: one
    /// that never linked in this run of the node is such a way
    /// until its first hello, whatever [`Self::may_bring`] counts
    /// it to. `machine` is run with the record let go, so it may be
    /// any dial's, but it is run at each forgetting and at each
    /// look of a wait for a link dialled out of a rest while a way
    /// stands aside ([`Self::may_bring`]), so it must be cheap.
    #[must_use]
    pub fn kept(&self, machine: impl Fn() -> Option<String> + Send + Sync + 'static) -> Counted {
        let mut of = self.of();
        let way = of.next_way;
        of.next_way += 1;
        of.ways.insert(way, Reaches(Arc::new(machine), None));
        drop(of);
        Counted {
            at_rest: self.clone(),
            way,
        }
    }

    /// Forgets `machine`'s rest, and one asked of it: whether it was
    /// at rest. Where no way that reaches it is kept
    /// ([`Self::kept`]), that it was dialled out of a rest is
    /// forgotten too, since what named it within [`DIALLED_FOR`]
    /// waited its whole patience for a link nothing dialled, and so
    /// is that its rest couldn't be marked, which was said of a
    /// machine that may be made again under the name; nothing is
    /// said, the way's own ending saying it. Where another way is
    /// kept, that way dials at once as the rest goes, so the dial
    /// stands, and where the machine rested one is noted: what names
    /// it waits for the link that way brings, and that way says the
    /// dial in its one line as it goes to make it
    /// ([`Self::brings`]). A way of the node forgets through its
    /// own count ([`Counted::forgets`]), asked of every way but
    /// itself.
    pub fn forget(&self, machine: &str) -> bool {
        self.forgotten(machine, None)
    }

    /// Says the dial a way makes as it finds its machine's rest
    /// forgotten by a way kept no longer ([`Self::forget`]), once,
    /// whichever way wakes to it first. Said by the way that dials,
    /// and not as the rest is forgotten: said there, a node's stop
    /// and two lines taken out at once each said a dial of a way
    /// that went a moment on and dialled nothing (council 000033:
    /// F1, F18).
    pub fn brings(&self, machine: &str) {
        let unsaid = self.of().unsaid.remove(machine);
        if unsaid {
            said!(
                "{machine}'s link, let rest, is dialled again: a way to it is kept no longer, \
                 and another brings its link"
            );
        }
    }

    /// [`Self::forget`], asking of every way kept but the one
    /// counted under `but`, where one is given
    /// ([`Counted::forgets`]).
    fn forgotten(&self, machine: &str, but: Option<u64>) -> bool {
        // Each way is asked with the record let go: what names its
        // machine is a dial's own code, which may take what a caller
        // of this holds (council 000033: F4, F12, F15, F19). The
        // ways change on the node's one thread alone, so those
        // copied out are those kept still at the second hold; a
        // rest asked or a dial made between the two, as the look
        // that rests links does from a thread of its own, takes
        // nothing of the ways and ends as one made before or after
        // (council 000034: F23).
        let others: Vec<Reaches> = (self.of().ways.iter())
            .filter(|(way, _)| Some(**way) != but)
            .map(|(_, reaches)| reaches.clone())
            .collect();
        let brought = (others.iter()).any(|reaches| (reaches.0)().as_deref() == Some(machine));
        drop(others);
        let mut of = self.of();
        let asked = of.asked.remove(machine).is_some();
        let rested = of.resting.remove(machine).is_some();
        if !brought {
            of.dialled.remove(machine);
            of.unmarked.remove(machine);
            of.unsaid.remove(machine);
        } else if rested {
            let until = tokio::time::Instant::now() + DIALLED_FOR;
            of.dialled.insert(machine.to_owned(), until);
            of.unsaid.insert(machine.to_owned());
        }
        drop(of);
        if asked || rested {
            self.0.moved.notify_waiters();
        }
        rested
    }

    /// Whether `machine` is at rest: a way that took no rest of it
    /// drops its link all the same where another way did.
    pub fn rests(&self, machine: &str) -> bool {
        self.of().resting.contains_key(machine)
    }

    /// `machine`'s rest, where it is at rest.
    pub fn of_machine(&self, machine: &str) -> Option<Rest> {
        self.of().resting.get(machine).cloned()
    }

    /// Each machine at rest, by name.
    pub fn all(&self) -> Vec<(String, Rest)> {
        let of = self.of();
        of.resting
            .iter()
            .map(|(machine, rest)| (machine.clone(), rest.clone()))
            .collect()
    }

    /// Whether `machine`'s link is to be down: its rest is asked, or
    /// it is at rest.
    fn is_down(&self, machine: &str) -> bool {
        let of = self.of();
        of.asked.contains_key(machine) || of.resting.contains_key(machine)
    }

    /// Waits until the machine a way reaches, as `machine` names it
    /// at each look, is to be down, and names it: never, of a way
    /// that keeps no machine's name.
    pub async fn down(&self, machine: impl Fn() -> Option<String>) -> String {
        loop {
            // Listening before it looks, so an ask between the look
            // and the wait isn't missed.
            let moved = self.0.moved.notified();
            tokio::pin!(moved);
            moved.as_mut().enable();
            if let Some(machine) = machine().filter(|machine| self.is_down(machine)) {
                return machine;
            }
            moved.await;
        }
    }

    /// Waits until `machine` is dialled again.
    pub async fn up(&self, machine: &str) {
        loop {
            let moved = self.0.moved.notified();
            tokio::pin!(moved);
            moved.as_mut().enable();
            if !self.is_down(machine) {
                return;
            }
            moved.await;
        }
    }

    /// The ways that stand aside, their way in having said their
    /// machine is stopped, which a take that names the machine has
    /// dialled once more ([`StoodAside::names`]).
    #[must_use]
    pub fn aside(&self) -> &StoodAside {
        &self.0.aside
    }

    fn of(&self) -> MutexGuard<'_, Of> {
        self.0.of.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod asked;

#[cfg(test)]
mod tests {
    use super::*;

    fn named(machine: &'static str) -> impl Fn() -> Option<String> {
        move || Some(machine.to_owned())
    }

    #[tokio::test]
    async fn a_rest_asked_is_heard_by_each_way_and_taken_by_the_first() {
        let at_rest = AtRest::default();
        let (first, second) = (at_rest.clone(), at_rest.clone());
        let first = tokio::spawn(async move { first.down(named("wren")).await });
        let second = tokio::spawn(async move { second.down(named("wren")).await });

        assert!(at_rest.ask("wren", "nothing is on it"));
        assert!(!at_rest.ask("wren", "said again"), "its first why stands");

        assert_eq!(first.await.expect("the first way hears"), "wren");
        assert_eq!(second.await.expect("the second way hears"), "wren");
        let rest = at_rest.taken("wren", 7).expect("the first takes it");
        assert_eq!((rest.since, rest.why.as_str()), (7, "nothing is on it"));
        assert_eq!(at_rest.taken("wren", 9), None, "no other way takes it");
        assert_eq!(at_rest.of_machine("wren"), Some(rest.clone()));
        assert_eq!(at_rest.all(), vec![("wren".to_owned(), rest)]);
    }

    #[tokio::test]
    async fn a_machine_at_rest_is_waited_on_until_it_is_dialled() {
        let at_rest = AtRest::default();
        at_rest.ask("wren", "nothing is on it");
        at_rest.taken("wren", 7);
        let waits = at_rest.clone();
        let (waits_now, waited) = tokio::sync::oneshot::channel();
        let waiting = tokio::spawn(async move {
            let up = waits.up("wren");
            tokio::pin!(up);
            tokio::select! {
                biased;
                () = up.as_mut() => panic!("one at rest is waited on"),
                () = std::future::ready(()) => {}
            }
            waits_now.send(()).expect("the test listens");
            up.await;
        });
        waited.await.expect("the way waits");

        assert!(at_rest.dial("wren", "a start names it"), "it was at rest");
        waiting.await.expect("its way stops waiting");
        assert!(!at_rest.dial("wren", "a start names it"), "dialled once");
        assert_eq!(at_rest.of_machine("wren"), None);
        at_rest.up("gull").await;
    }

    #[tokio::test]
    async fn a_rest_asked_and_never_taken_goes_as_the_machine_is_dialled() {
        let at_rest = AtRest::default();
        at_rest.ask("wren", "nothing is on it");

        assert!(
            !at_rest.dial("wren", "a start names it"),
            "nothing was dropped, so no link is waited for"
        );
        assert_eq!(at_rest.taken("wren", 7), None, "nothing is left to take");
        at_rest.up("wren").await;
        assert_eq!(at_rest.all(), Vec::new(), "and none is at rest");
    }

    // Councils 000023 and 000025 (three reviewers of each): a way
    // kept no longer forgot the rest and not the dial out of it, so
    // for the rest of that minute each start, run, carry and ask
    // that named the machine waited its whole patience for a link
    // nothing dialled.
    #[tokio::test(start_paused = true)]
    async fn what_names_a_machine_waits_no_longer_once_its_rest_is_forgotten() {
        let at_rest = AtRest::default();
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 7).expect("the first takes it");
        assert!(at_rest.dial("wren", "a start names it"), "it rested");
        assert!(at_rest.awaited("wren"), "its link is awaited");
        assert!(!at_rest.forget("wren"), "it rests no longer");
        assert!(
            !at_rest.awaited("wren"),
            "and no way is left to bring its link"
        );
    }

    // Council 000031 (F5, F12, F21): forgetting a rest left standing
    // the hour in which none is asked, said of a machine that may be
    // made again under the name, which then was not linked as any.
    #[tokio::test(start_paused = true)]
    async fn a_machine_forgotten_is_held_from_no_rest_by_what_went_before() {
        let at_rest = AtRest::default();
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 7).expect("the first takes it");
        assert!(at_rest.unmarkable("wren"), "its rest is taken back");
        assert!(!at_rest.ask("wren", "said again"), "and asked no more");
        assert!(!at_rest.forget("wren"), "it rests no longer");
        assert!(
            at_rest.ask("wren", "nothing is on it"),
            "one made again under the name rests as any"
        );
    }

    /// Wren, its rest taken back as one that couldn't be marked: the
    /// hour stands and its dial is awaited.
    fn wren_unmarked(at_rest: &AtRest) {
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 7).expect("the first takes it");
        assert!(at_rest.unmarkable("wren"), "its rest is taken back");
        assert!(at_rest.awaited("wren"), "its dial is awaited");
    }

    // Council 000033 (F2, F7, F16): every way a test kept named wren
    // from its first look, so what tells a way to this machine from
    // one to another, or to none yet, could be taken out with every
    // test green: any way kept then held the hour and the dial of a
    // machine no way reaches.
    #[tokio::test(start_paused = true)]
    async fn a_way_to_another_machine_or_to_none_yet_holds_nothing_of_this_one() {
        let at_rest = AtRest::default();
        let _other = at_rest.kept(named("gull"));
        let _unnamed = at_rest.kept(|| None);
        wren_unmarked(&at_rest);
        assert!(!at_rest.forget("wren"), "it rests no longer");
        assert!(!at_rest.awaited("wren"), "no way kept brings its link");
        assert!(
            at_rest.ask("wren", "nothing is on it"),
            "and one made again under the name rests as any"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_way_kept_to_a_machine_holds_its_hour_and_its_dial_until_it_goes() {
        let at_rest = AtRest::default();
        let kept = at_rest.kept(named("wren"));
        wren_unmarked(&at_rest);
        assert!(!at_rest.forget("wren"), "it rests no longer");
        assert!(at_rest.awaited("wren"), "the way kept brings its link");
        assert!(!at_rest.ask("wren", "said again"), "and its hour stands");

        drop(kept);
        assert!(!at_rest.forget("wren"));
        assert!(!at_rest.awaited("wren"), "no way is left to bring it");
        assert!(at_rest.ask("wren", "nothing is on it"), "nor its hour");
    }

    #[tokio::test(start_paused = true)]
    async fn a_way_is_counted_for_a_machine_from_when_it_names_it() {
        let at_rest = AtRest::default();
        let said = Arc::new(Mutex::new(None));
        let names = Arc::clone(&said);
        let _kept = at_rest.kept(move || names.lock().expect("the name").clone());
        wren_unmarked(&at_rest);
        *said.lock().expect("the name") = Some("wren".to_owned());
        assert!(!at_rest.forget("wren"), "it rests no longer");
        assert!(at_rest.awaited("wren"), "the way names it now");
        assert!(!at_rest.ask("wren", "said again"), "so its hour stands");
    }

    /// How often this test's thread said the dial another way
    /// brings.
    fn brought_said() -> usize {
        (crate::lines::said().iter())
            .filter(|one| one.ends_with("and another brings its link"))
            .count()
    }

    // Council 000034 (F3, F10): that the dial another way brings is
    // said once, and only of a rest a way forgot, was held by no
    // test: said at every wake out of a rest, or by each way that
    // woke, every test stayed green.
    #[tokio::test(start_paused = true)]
    async fn the_dial_another_way_brings_is_said_once_and_of_no_other_dial() {
        let at_rest = AtRest::default();
        let gone = at_rest.kept(named("wren"));
        let _second = at_rest.kept(named("wren"));
        let _third = at_rest.kept(named("wren"));
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 7).expect("the first takes it");
        assert!(at_rest.dial("wren", "a start names it"), "it rested");
        at_rest.brings("wren");
        assert_eq!(
            brought_said(),
            0,
            "a dial made for a start has its own line"
        );

        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 9).expect("it rests again");
        assert!(gone.forgets("wren"), "it rested");
        at_rest.brings("wren");
        at_rest.brings("wren");
        assert_eq!(brought_said(), 1, "said by the way that wakes first alone");
    }

    // Council 000034 (F3, F10): a dial left unsaid goes with the
    // last way to its machine, and with the next rest of it, whose
    // own dial has its own line.
    #[tokio::test(start_paused = true)]
    async fn a_dial_left_unsaid_goes_with_the_last_way_and_with_the_next_rest() {
        let at_rest = AtRest::default();
        let first = at_rest.kept(named("wren"));
        let second = at_rest.kept(named("wren"));
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 7).expect("the first takes it");
        assert!(first.forgets("wren"), "it rested");
        drop(first);
        assert!(!second.forgets("wren"), "it rests no longer");
        at_rest.brings("wren");
        assert_eq!(brought_said(), 0, "no way is left to dial");

        let _third = at_rest.kept(named("wren"));
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest.taken("wren", 9).expect("it rests again");
        assert!(second.forgets("wren"), "it rested");
        assert!(at_rest.ask("wren", "nothing is on it"));
        at_rest
            .taken("wren", 11)
            .expect("and again, before any way woke");
        assert!(at_rest.dial("wren", "a start names it"), "it rested");
        at_rest.brings("wren");
        assert_eq!(
            brought_said(),
            0,
            "the dial of an earlier rest is none of this"
        );
    }

    // Council 000034 (F5, F15): the pins above forget asking of
    // every way, where a way of the node forgets through its own
    // count, asked of every way but itself.
    #[tokio::test(start_paused = true)]
    async fn a_way_forgetting_counts_every_way_but_itself() {
        let at_rest = AtRest::default();
        let kept = at_rest.kept(named("wren"));
        wren_unmarked(&at_rest);
        assert!(!kept.forgets("wren"), "it rests no longer");
        assert!(!at_rest.awaited("wren"), "its own count brings no link");
        assert!(
            at_rest.ask("wren", "nothing is on it"),
            "nor holds its hour"
        );

        let _other = at_rest.kept(named("wren"));
        at_rest.taken("wren", 7).expect("the first takes it");
        assert!(at_rest.unmarkable("wren"), "its rest is taken back");
        assert!(!kept.forgets("wren"), "it rests no longer");
        assert!(at_rest.awaited("wren"), "the other way brings its link");
        assert!(!at_rest.ask("wren", "said again"), "and its hour stands");
    }
}
