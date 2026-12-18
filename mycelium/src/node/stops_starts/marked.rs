//! How an armed node starts, at need, stopped machines that bear a
//! mark root names, none of which root's file need name.
//!
//! Root's file names each machine the node may stop, and a start at
//! need takes only those ([`super::needs`]). Machines kept stopped
//! to be started as need rises come and go, and a file naming each
//! is laid anew with every one. So one line of it names a mark
//! instead ([`Mark`]), and where a reading between two looks wants
//! more machines than the named ones give, the node asks its one
//! provider which places bear the mark ([`unlisted::marked`]) and
//! starts the stopped ones among them, the last stopped first, each
//! by its provider's `start` of the place for the asker root's line
//! says ([`By::Mark`]).
//!
//! The answer is asked fresh before every such start and kept by
//! nothing: it says which places are stopped and how many stand
//! started, so the count root's line bounds ([`spare`]) is of what
//! stands, whoever started it and whenever this node began. Only
//! the askings under way are held, in memory ([`Marking`]). An
//! answer that began no start is asked again no sooner than
//! [`MARK_ASKED_AGAIN_AFTER`], so need that no marked machine can
//! meet costs one run of the provider's program a minute and no
//! more.
//!
//! What vouches for a machine is its provider and never the mark,
//! which whoever may label a machine can lay: the program says only
//! places it holds as made here for the asker it is told, and
//! starts only such a place. A machine that bears the mark and is
//! no such place the program passes over, naming it beside its
//! answer, which the node's log says once for as long as it stands
//! ([`Marking::passed`]): such a machine is counted and taken by
//! nothing here, and stops no start of the places that hold. The
//! node passes over its own machine,
//! one root's file names, which that line's own rules start, and
//! one cordoned outright, and starts none while its taints file
//! was never read, as [`super::starts::to_start`] holds the named
//! ones.
//!
//! The mark starts and never stops: nothing here, and no look,
//! stops, cordons or empties a machine for bearing it. What stops
//! a machine so started is what stops any machine root's file
//! doesn't name: that machine's own node, where root armed it
//! there to ask for its own stop ([`super::stops_itself`]), or a
//! hand. This node asks a stop only of a machine its file names
//! ([`super::acts`]), so until one of those the mark adds what the
//! machines it lets stand cost. A machine
//! so started is dialled at once and filled as its link is let in,
//! for as long as the node keeps its way ([`super::dials`]). A way
//! goes, beside as any way does, once the provider's answer names
//! its machine no longer and the machine doesn't say itself: one
//! released stays dialled by nothing, and one whose mark was taken
//! off while it runs keeps its link. A node that begins again holds
//! no answer, so the look that finds it keeping such a way asks
//! for one, with no need said ([`Shared::asks_of_the_kept`]), and
//! no look asks again once one was taken.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::super::Shared;
use super::super::demand::UNREAD;
use super::armed::{Mark, May, Outside, a_place};
use super::needs::{Asks, NEED_SAID};
use super::starts::{By, never, set_aside};
use crate::store::Store;
use crate::unlisted::{self, Marked};

/// The least time between two asks of the provider for the places
/// that bear the mark, after one that began no start: a minute, as
/// often as the node looks.
pub(super) const MARK_ASKED_AGAIN_AFTER: Duration = Duration::from_secs(60);

/// What an armed node holds of its starts by a mark, in memory
/// alone: a node that starts again asks its provider anew, whose
/// answer counts what stands.
#[derive(Debug, Default, Clone)]
pub(super) struct Marking(Arc<Mutex<Held>>);

/// Whether the provider is being asked, when an answer last began
/// no start, the starts under way, those that ended well since a
/// look last read the node's own links file, the machines that
/// look found the file to keep that root's file doesn't name, those
/// of them the provider's last answer said bear the mark no longer,
/// whether an answer was taken since the node began, what the log
/// was last told of why none begins, and what it was last told of
/// the machines the provider passed over.
#[derive(Debug, Default)]
struct Held {
    listing: bool,
    quiet: Option<Instant>,
    asking: BTreeSet<String>,
    started: Vec<String>,
    dialled: Vec<String>,
    absent: Vec<String>,
    answered: bool,
    told: Option<String>,
    passed: String,
}

impl Marking {
    /// What it holds, held.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins an ask of the provider at `now`, answering whether it
    /// may: none is under way, and none that began no start ended
    /// inside [`MARK_ASKED_AGAIN_AFTER`].
    pub(super) fn begins(&self, now: Instant) -> bool {
        let mut held = self.held();
        let lately = |at: Instant| now.saturating_duration_since(at) < MARK_ASKED_AGAIN_AFTER;
        if held.listing || held.quiet.is_some_and(lately) {
            return false;
        }
        held.listing = true;
        true
    }

    /// Ends the ask of the provider at `now`, having `begun` so
    /// many starts: asked by the ask as it is let go ([`Listing`]).
    pub(super) fn ends(&self, now: Instant, begun: usize) {
        let mut held = self.held();
        held.listing = false;
        held.quiet = (begun == 0).then_some(now);
    }

    /// Whether an ask that began no start has ended and none is
    /// under way: what a case waits on to read what an answer began.
    #[cfg(test)]
    pub(super) fn rests(&self) -> bool {
        let held = self.held();
        !held.listing && held.quiet.is_some()
    }

    /// Keeps that a start of `machine` by the mark is under way.
    pub(super) fn asks(&self, machine: &str) {
        self.held().asking.insert(machine.to_owned());
    }

    /// Keeps that the start of `machine` by the mark ended, `well`
    /// where its provider started it.
    pub(super) fn ended(&self, machine: &str, well: bool) {
        let mut held = self.held();
        held.asking.remove(machine);
        if well && !held.started.iter().any(|one| one == machine) {
            held.started.push(machine.to_owned());
        }
    }

    /// The machines whose start by the mark is under way.
    pub(super) fn under_way(&self) -> Vec<String> {
        self.held().asking.iter().cloned().collect()
    }

    /// Lays the machines a look found the node's own links file to
    /// keep that root's file doesn't name, `dialled`: each was
    /// started by the mark, and one started since that the file
    /// keeps no longer reads stopped, or its line was let go.
    pub(super) fn dials(&self, dialled: Vec<String>) {
        let mut held = self.held();
        held.started.retain(|one| dialled.contains(one));
        held.absent.retain(|one| dialled.contains(one));
        held.dialled = dialled;
    }

    /// Takes the provider's answer, `listed`: a machine the node
    /// started by the mark that the answer names no longer is one
    /// released or relabelled, whose way a look lets go unless the
    /// machine says itself still ([`Self::absent`]).
    pub(super) fn answered(&self, listed: &[Marked]) {
        let mut held = self.held();
        let names = |one: &&String| !listed.iter().any(|place| place.machine == **one);
        let started = held.dialled.iter().chain(&held.started);
        let absent: Vec<String> = started.filter(names).cloned().collect();
        held.absent = absent;
        held.answered = true;
    }

    /// The machines the node started by the mark that its
    /// provider's last answer named no longer.
    pub(super) fn absent(&self) -> Vec<String> {
        self.held().absent.clone()
    }

    /// The machines the node fills for having started them by the
    /// mark: those its last look found its own links file to keep,
    /// and those whose start ended well since, each once.
    pub(super) fn to_fill(&self) -> Vec<String> {
        let held = self.held();
        let since = held
            .started
            .iter()
            .filter(|one| !held.dialled.contains(one));
        held.dialled.iter().chain(since).cloned().collect()
    }

    /// Whether the node keeps a way on no answer of its provider:
    /// its last look found its own links file to keep one to a
    /// machine root's file doesn't name, and no answer was taken
    /// since the node began. A look that finds it so asks for one
    /// ([`Shared::asks_of_the_kept`]).
    pub(super) fn unanswered(&self) -> bool {
        let held = self.held();
        !held.answered && !held.dialled.is_empty()
    }

    /// The ask under way that [`Self::begins`] began, to be held by
    /// whoever makes it: it ends as it is let go ([`Listing`]).
    pub(super) fn listing(&self) -> Listing {
        Listing {
            marking: self.clone(),
            begun: 0,
            answered: false,
        }
    }

    /// Keeps that no ask of the provider is under way, and leaves
    /// when the next may be made as it was.
    fn lets_go(&self) {
        self.held().listing = false;
    }

    /// What the node's log is told of the machines its provider
    /// passed over among those that bear `mark`, as its program
    /// `said` them beside its answer, nothing where it passed over
    /// none: said where that differs from what was told last. The
    /// log says it on one line, each line's end and control
    /// character of the program's escaped, as it says any line.
    pub(super) fn passed(&self, mark: &str, said: &str) -> Option<String> {
        let mut held = self.held();
        if held.passed == said {
            return None;
        }
        said.clone_into(&mut held.passed);
        Some(if said.is_empty() {
            format!("its provider passes over no machine that bears the mark {mark}")
        } else {
            format!("its provider passes over machines that bear the mark {mark}: {said}")
        })
    }

    /// What the node's log is told of why no machine that bears
    /// `mark` is started, `why`, none where its provider said the
    /// places that bear it: said where that differs from what was
    /// told last.
    pub(super) fn told(&self, mark: &str, why: Option<String>) -> Option<String> {
        let mut held = self.held();
        if held.told == why {
            return None;
        }
        held.told = why;
        Some(held.told.as_ref().map_or_else(
            || format!("reads the places that bear the mark {mark} again"),
            |why| format!("starts no machine that bears the mark {mark}: {why}"),
        ))
    }
}

/// An ask of the provider under way, held by whoever makes it. It
/// ends as this is let go, by the ask's own end or by a panic that
/// unwinds past it, having begun the starts it was told of and none
/// where it was told of none: so no ask leaves the provider marked
/// as being asked until the node begins again.
#[derive(Debug)]
pub(super) struct Listing {
    marking: Marking,
    begun: usize,
    answered: bool,
}

impl Listing {
    /// Keeps that the ask began `begun` starts.
    pub(super) fn began(&mut self, begun: usize) {
        self.begun = begun;
    }

    /// Keeps that the ask was one to start nothing and took its
    /// answer: it says nothing of need, so it lays no wait on the
    /// next ask, which need may make at once.
    pub(super) fn answered(&mut self) {
        self.answered = true;
    }
}

impl Drop for Listing {
    fn drop(&mut self) {
        if self.answered {
            self.marking.lets_go();
        } else {
            self.marking.ends(Instant::now(), self.begun);
        }
    }
}

/// How many more machines may be started by a mark that lets `most`
/// stand started: `most` less those `listed` that aren't stopped
/// and those whose start is `under_way`, each counted once.
pub(super) fn spare(listed: &[Marked], most: usize, under_way: &[String]) -> usize {
    let up = listed.iter().filter(|one| !one.stopped);
    let standing: BTreeSet<&str> = (up.map(|one| one.machine.as_str()))
        .chain(under_way.iter().map(String::as_str))
        .collect();
    most.saturating_sub(standing.len())
}

/// The machines a mark may have started, the one to ask first
/// first: each of `listed` that is stopped, whose start isn't
/// `under_way` and that isn't `passed` over, the last stopped first,
/// one that says no stop last, and by name within a second.
pub(super) fn to_start_by_mark<'a>(
    listed: &'a [Marked],
    under_way: &[String],
    passed: impl Fn(&str) -> bool,
) -> Vec<&'a Marked> {
    let mut due: Vec<&Marked> = (listed.iter())
        .filter(|one| one.stopped && !under_way.contains(&one.machine) && !passed(&one.machine))
        .collect();
    due.sort_unstable_by(|one, other| {
        let last_first = (other.stopped_since, &one.machine);
        last_first.cmp(&(one.stopped_since, &other.machine))
    });
    due
}

/// What one ask of the provider at need is held by: the starts at
/// need, what the node holds of its starts by the mark, and the ask
/// under way.
type Asked = (Asks, Marking, Listing);

/// What one ask of the provider is made with.
struct Ask {
    /// The mark, as root's file says it.
    mark: Mark,
    /// How many machines are wanted started.
    wanted: usize,
    /// The machines root's file names.
    named: Vec<String>,
    /// Whether they are wanted for what the placers' lists lack.
    for_lists: bool,
    /// The folder the node's looks are kept in.
    folder: PathBuf,
}

impl<S: Store> Shared<S> {
    /// Begins, for a reading that wants `wanted` more machines than
    /// those root's file names give, the starts of stopped machines
    /// that bear `mark`: its provider is asked which places bear it
    /// and the stopped ones are asked started, as many as are
    /// wanted and root's line lets stand ([`Self::begins_marked`]).
    /// Nothing is asked while such an ask is under way or one that
    /// began no start ended inside [`MARK_ASKED_AGAIN_AFTER`]. The
    /// ask is begun here and ends by itself, each start's line kept
    /// in `folder`; one begun `for_lists` is held against the
    /// placers' lists as a named machine's is.
    pub(super) fn starts_by_mark(
        &self,
        (mark, wanted): (&Mark, usize),
        may: &May,
        (asks, marking): (&Asks, &Marking),
        for_lists: bool,
        folder: &Path,
    ) {
        if !marking.begins(Instant::now()) {
            return;
        }
        let asked = Ask {
            mark: mark.clone(),
            wanted,
            named: may.keys().cloned().collect(),
            for_lists,
            folder: folder.to_owned(),
        };
        let held = (asks.clone(), marking.clone(), marking.listing());
        tokio::spawn((self.clone()).asks_marked(asked, held));
    }

    /// One ask of the provider for the places that bear a mark and
    /// the starts it begins ([`Self::begins_marked`]): the node's
    /// log is told once why none can begin, and once that the
    /// places are read again. The ask ends as `listing` is let go,
    /// here or by a panic.
    async fn asks_marked(self, asked: Ask, (asks, marking, mut listing): Asked) {
        let begun = self.begins_marked(&asked, &asks, &marking).await;
        let (begun, why) = match begun {
            Ok(begun) => (begun, None),
            Err(why) => (0, Some(why)),
        };
        if let Some(said) = marking.told(&asked.mark.word, why) {
            said!("{said}");
        }
        listing.began(begun);
    }

    /// Asks the node's provider which places bear `mark` for a look
    /// that keeps a way to a machine root's file doesn't name while
    /// the node holds no answer ([`Marking::unanswered`]), as a node
    /// begun again does until need rises. The answer says which of
    /// those machines bear the mark, so the look after lets go the
    /// way to one it leaves out, and nothing is started by it. It
    /// is asked as any ask of the mark is, one at a time and no
    /// sooner than [`MARK_ASKED_AGAIN_AFTER`] after one that began
    /// no start, so one that failed is asked again by a later look,
    /// and by no look once an answer was taken. One that is
    /// answered lays no such wait itself: it says nothing of need,
    /// which may ask at once. The ask is begun here and ends by
    /// itself.
    pub(super) fn asks_of_the_kept(&self, mark: &Mark, marking: &Marking) {
        if !marking.unanswered() || !marking.begins(Instant::now()) {
            return;
        }
        let held = (marking.clone(), marking.listing());
        tokio::spawn((self.clone()).reads_marked(mark.clone(), held));
    }

    /// One ask of the provider for the places that bear `mark` that
    /// starts nothing ([`Self::asks_of_the_kept`]): the node's log
    /// is told once why the answer couldn't be had, as of an ask at
    /// need. The ask ends as `listing` is let go, here or by a
    /// panic.
    async fn reads_marked(self, mark: Mark, (marking, mut listing): (Marking, Listing)) {
        let why = self.marked_places(&mark, &marking).await.err();
        if why.is_none() {
            listing.answered();
        }
        if let Some(said) = marking.told(&mark.word, why) {
            said!("{said}");
        }
    }

    /// The places the one provider the node asks says bear `mark`,
    /// taken as its answer ([`Marking::answered`]), the node's log
    /// told which machines its program passed over as that changes
    /// ([`Marking::passed`]).
    ///
    /// # Errors
    ///
    /// When the node asks another count of providers than one, the
    /// provider's answer can't be had, or it says a place that
    /// could be none.
    async fn marked_places(&self, mark: &Mark, marking: &Marking) -> Result<Vec<Marked>, String> {
        let [provider] = &*self.providers else {
            return Err(format!(
                "the node asks {} providers, not the one whose places the mark is read of",
                self.providers.len()
            ));
        };
        let (listed, passed) = unlisted::marked(provider, &mark.word, &mark.asker).await?;
        if let Some(one) = listed.iter().find(|one| !a_place(&one.place)) {
            return Err(format!(
                "its provider said a place of {} that could be none",
                one.machine
            ));
        }
        if let Some(said) = marking.passed(&mark.word, &passed) {
            said!("{said}");
        }
        marking.answered(&listed);
        Ok(listed)
    }

    /// Asks the one provider the node asks which places bear the
    /// mark and begins the starts `asked` wants, answering how many:
    /// of the stopped ones ([`to_start_by_mark`]) that aren't the
    /// node's own machine, one root's file names or one cordoned
    /// outright, as many as are wanted and root's line lets stand
    /// ([`spare`]), each begun as a start at need is
    /// ([`Self::asks_start_at_need`]). None is begun while a record
    /// says the node's taints file was never read.
    ///
    /// # Errors
    ///
    /// When the provider's answer can't be had
    /// ([`Self::marked_places`]).
    async fn begins_marked(
        &self,
        asked: &Ask,
        asks: &Asks,
        marking: &Marking,
    ) -> Result<usize, String> {
        let Mark { word, most, asker } = &asked.mark;
        let listed = self.marked_places(&asked.mark, marking).await?;
        let others = self.others();
        if others.iter().any(|one| never(one, UNREAD)) {
            return Ok(0);
        }
        let under_way = marking.under_way();
        let passed = |one: &str| {
            one == self.machine
                || asked.named.iter().any(|named| named == one)
                || (others.iter()).any(|held| held.name == one && set_aside(held))
        };
        let most = spare(&listed, *most, &under_way).min(asked.wanted);
        let (mut begun, now) = (0, Instant::now());
        for one in to_start_by_mark(&listed, &under_way, passed) {
            if begun >= most {
                break;
            }
            if !asks.begin(&one.machine, now) {
                continue;
            }
            begun += 1;
            marking.asks(&one.machine);
            if asked.for_lists {
                asks.for_lists(&one.machine);
            }
            said!(
                "asks to start {} at need: {NEED_SAID} readings together said one more \
                 machine is needed, it is stopped and bears the mark {word} root armed the \
                 node for",
                one.machine
            );
            let outside = Outside {
                place: one.place.clone(),
                asker: asker.clone(),
            };
            let start = (one.machine.clone(), Some(outside), By::Mark);
            let held = (asks.clone(), marking.clone());
            let folder = asked.folder.clone();
            tokio::spawn((self.clone()).asks_start_by_mark(start, held, folder));
        }
        Ok(begun)
    }

    /// One asking to start a machine by the mark, made and kept as
    /// a start at need is, and kept as under way no longer once it
    /// ends.
    async fn asks_start_by_mark(
        self,
        asked: (String, Option<Outside>, By),
        (asks, marking): (Asks, Marking),
        folder: PathBuf,
    ) {
        let machine = asked.0.clone();
        let began = self.asks_start_at_need(asked, asks, folder).await;
        marking.ended(&machine, began);
    }
}
