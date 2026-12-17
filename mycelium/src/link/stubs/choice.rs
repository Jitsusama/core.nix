//! What a link was last told of the sessions living through the
//! others, kept for the link, and how that follows the stubs as they
//! are made again.
//!
//! A link's stubs are chosen of every session living elsewhere: each
//! is weighed, those told are put in order and a map is built of
//! them. What chooses them is who lives where, in reach or out of
//! it, and what the link is; what a stub says chooses nothing. A
//! session that says another state has its stub made again, and a
//! node whose every link chose anew at each such making, 125 links
//! of 500 sessions some four times a second, spent a third of its
//! one thread weighing, building and letting go maps that held what
//! the last ones did but for one stub. So a making that moves only
//! what stubs say is kept as the stubs that moved ([`Log`]), and a
//! link whose choice was made of an earlier making takes those and
//! is told the rest as chosen ([`Choice::reaches`]). A session that
//! comes or goes, lives on another machine or falls out of reach
//! moves what a choice is made by, and every link chooses anew, as
//! each did at every making before.
//!
//! What a link is told is handed to it as kept, shared and not
//! copied: a choice that stood was copied whole for each pass of
//! each link, up to [`super::TOLD_MOST`] stubs of it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::Arc;

use super::{KEPT, Shaped, Stub, There, Told, chosen, made, stands_until};
use crate::store::Reading;

/// The most makings back a link's choice may be and still take what
/// moved since: one further back is chosen anew. A making is a
/// reading in which a stub was made anew: one in which a session
/// said a word, or one of the stubs of a session held on two
/// machines was made anew. A link asks
/// at each it is woken for, so one this far behind was held up, and
/// what is kept for it is bounded by this and not by how long that
/// lasts.
const LOGGED_MOST: usize = 64;

/// A stub that says something it didn't, from one making to the
/// next.
pub(super) struct Word {
    /// Its session.
    session: String,
    /// The stub the earlier making held of it.
    was: Stub,
    /// The stub the later one holds.
    now: Stub,
}

/// What moved from one making to the next.
struct Step {
    /// The number of the earlier making.
    from: u64,
    /// The number of the later.
    to: u64,
    /// The stubs that say something they didn't, where nothing else
    /// a link's are chosen by moved; none where something did.
    words: Option<Arc<[Word]>>,
}

/// What moved at each of the last makings on this thread, the oldest
/// first, [`LOGGED_MOST`] of them at most. Each begins at the number
/// the one before it ended at, since a thread's stubs are numbered
/// nowhere but as they are made on it.
#[derive(Default)]
pub(super) struct Log(VecDeque<Step>);

impl Log {
    /// Keeps what moved from the making numbered `from` to the one
    /// numbered `to`: `words`, the stubs that say something they
    /// didn't where nothing else moved ([`words_alone`]), and none
    /// where something did. The oldest kept is let go past
    /// [`LOGGED_MOST`].
    pub(super) fn keep(&mut self, from: u64, to: u64, words: Option<Vec<Word>>) {
        if self.0.len() >= LOGGED_MOST {
            self.0.pop_front();
        }
        let words: Option<Arc<[Word]>> = words.map(Arc::from);
        self.0.push_back(Step { from, to, words });
    }

    /// The stubs that moved at each making from the one numbered
    /// `from` to the one numbered `to`, in the makings' order. None
    /// where a making between them moved more than what stubs say,
    /// or where this thread keeps no making numbered `from`: one
    /// more than [`LOGGED_MOST`] back, or made on another thread.
    fn between(&self, from: u64, to: u64) -> Option<Vec<Arc<[Word]>>> {
        let first = self.0.iter().position(|step| step.from == from)?;
        let mut moved = Vec::new();
        for step in self.0.iter().skip(first) {
            moved.push(Arc::clone(step.words.as_ref()?));
            if step.to == to {
                return Some(moved);
            }
        }
        None
    }
}

/// The stubs that say something they didn't between `was` and `now`,
/// what two makings were of each presence living elsewhere
/// ([`Shaped`]), where nothing else differs: each presence is the one
/// in its place before, on the machine it lived on, in reach or out
/// of it since when it was, with a stub where it had one and none
/// where it had none. None where anything else moved, which a link's
/// stubs are chosen by.
pub(super) fn words_alone(was: &[Shaped], now: &[Shaped]) -> Option<Vec<Word>> {
    if was.len() != now.len() {
        return None;
    }
    let mut words = Vec::new();
    for (was, now) in was.iter().zip(now) {
        if was.session != now.session || was.machine != now.machine || was.since != now.since {
            return None;
        }
        match (&was.stub, &now.stub) {
            (Some(before), Some(stub)) => {
                if !before.same(stub) {
                    words.push(Word {
                        session: now.session.clone(),
                        was: before.clone(),
                        now: stub.clone(),
                    });
                }
            }
            (None, None) => {}
            _ => return None,
        }
    }
    Some(words)
}

/// What `there` is told of `reading`'s sessions at `now`, in
/// milliseconds since the epoch, as [`chosen`] says, each stub the one
/// every link of its kind, a worker's or not, is told of that reading
/// ([`made`]). `home` says whether a quest, by its id, is kept home
/// from a machine lent that is told of a session on it living on a
/// machine, by its name ([`super::make`]).
///
/// What was chosen is `kept` for the link and told again unchosen
/// for as long as all it was chosen by stands ([`Chosen`]): a node
/// of 73 links chose each link's anew at each of its looks, a
/// second apart, from some 450 sessions of which none had moved.
/// It is handed on as kept, and the link reads it there.
pub fn chosen_for(
    reading: &Reading,
    there: There<'_>,
    is_worker: impl Fn(&str) -> bool,
    told_before: impl Fn(&str) -> bool,
    home: impl Fn(&str, &str) -> bool,
    now: i64,
    kept: &mut Chosen,
) -> Arc<Told> {
    let (made, number) = made(reading, now, home);
    if let Some(choice) = &mut kept.0
        && choice.stands(there, &is_worker, now)
        && let Some(moved) = choice.reaches(number)
    {
        if let Some(since) = &mut kept.1 {
            since.extend(moved);
        }
        return Arc::clone(&choice.told);
    }
    kept.1 = None;
    #[cfg(test)]
    super::super::built::one("chosen");
    let asked: RefCell<HashMap<String, bool>> = RefCell::default();
    let is_worker = |machine: &str| {
        let known = asked.borrow().get(machine).copied();
        known.unwrap_or_else(|| {
            let worker = is_worker(machine);
            asked.borrow_mut().insert(machine.to_owned(), worker);
            worker
        })
    };
    let told = Arc::new(chosen(
        (&reading.presences, &made),
        there,
        is_worker,
        told_before,
        now,
    ));
    // One that told of a stub standing no longer is chosen again:
    // its link ends that stub, and is then told of it no more.
    kept.0 = (told.lapsed == 0).then(|| Choice {
        made: number,
        name: there.name.to_owned(),
        worker: there.worker,
        bare: there.bare,
        links: there.links.clone(),
        held: there.held.clone(),
        workers: asked.into_inner().into_iter().collect(),
        told: Arc::clone(&told),
    });
    told
}

/// Whether `told`, what a link is told at a pass where it tells
/// stubs at all, holds a stub of `session`.
pub fn tells(told: Option<&Told>, session: &str) -> bool {
    told.is_some_and(|told| told.stubs.contains_key(session))
}

/// The stubs last chosen for a link, which the link keeps and is
/// told again, unchosen, for as long as all they were chosen by
/// stands ([`Choice::stands`]) and no making since moved more than
/// what stubs say ([`Choice::reaches`]). Which sessions the link was
/// told of before is the one thing not kept here: the link forgets
/// what was chosen as it begins or stops telling of a session
/// ([`Self::forget`]). With them, the sessions whose stub it took
/// as made since the link last asked which had
/// ([`Self::moved_since`]).
#[derive(Default)]
pub struct Chosen(Option<Choice>, Option<Vec<String>>);

impl Chosen {
    /// Each session whose stub, as the link is told it, is another
    /// than when this was last asked, where all asked for since
    /// ([`chosen_for`]) stood: all that moved in what the link is
    /// told, a session more than once where its stub moved more than
    /// once. None where any was chosen anew, which may have moved
    /// any of it, and at the first asking.
    pub fn moved_since(&mut self) -> Option<Vec<String>> {
        self.1.replace(Vec::new())
    }

    /// Forgets what was chosen, so the next asked for is chosen anew:
    /// as the link is told of a session it wasn't, or of one no more,
    /// which a stub out of reach and the order at a cap are chosen by.
    pub fn forget(&mut self) {
        self.0 = None;
    }
}

/// What a link was told, and all it was chosen by beside which
/// sessions the link was told of before.
struct Choice {
    /// The number of the stubs' making ([`made`]) these are the
    /// stubs of: the one they were chosen from, or one since that
    /// they took what moved to ([`Self::reaches`]).
    made: u64,
    /// The machine the link is with, as [`There`] names it.
    name: String,
    /// Whether the link is one to a worker.
    worker: bool,
    /// Whether it is told each stub bare.
    bare: bool,
    /// The machines it said it links itself.
    links: BTreeSet<String>,
    /// Those held as ones it links itself still.
    held: BTreeSet<String>,
    /// Each machine asked of whether it is a worker, and the answer.
    workers: Vec<(String, bool)>,
    /// What it was told, shared with the link for a pass and held
    /// alone between two.
    told: Arc<Told>,
}

impl Choice {
    /// Whether the stubs chosen for `there` at `now` of the making
    /// these are of would be these: `there` is as it was, each
    /// machine asked of is a worker or none as `is_worker` said
    /// then, and each stub that stood with no link carrying its
    /// session stands still ([`stands_until`]). Nothing else chooses
    /// them but the making ([`Self::reaches`]) and which sessions
    /// the link was told of ([`Chosen::forget`]): one out of reach
    /// that the link holds no stub of is left out at any time, and
    /// one that stood no longer was never kept.
    fn stands(&self, there: There<'_>, is_worker: &impl Fn(&str) -> bool, now: i64) -> bool {
        let there_stands = self.name == there.name
            && self.worker == there.worker
            && self.bare == there.bare
            && self.links == *there.links
            && self.held == *there.held;
        let mut workers = self.workers.iter();
        let mut stood = self.told.stood.iter();
        there_stands
            && workers.all(|(machine, worker)| is_worker(machine) == *worker)
            && stood.all(|since| stands_until(*since, now).is_some())
    }

    /// Whether these are, or are made, the stubs that would be chosen
    /// of the making numbered `number`: it is the one they are of, or
    /// every making since that one moved only what stubs say
    /// ([`Log::between`]), and then each stub told that moved is told
    /// as last made. One is taken only where the link is told the
    /// very stub that moved: of two presences of one session, on two
    /// machines, a link is told one's, and the other's saying
    /// something moves nothing it is told. Where they are, the
    /// sessions whose stub the link is told as another than before
    /// are answered: a worker's, cut the same as it was, is the one
    /// it was.
    fn reaches(&mut self, number: u64) -> Option<Vec<String>> {
        if self.made == number {
            return Some(Vec::new());
        }
        let moved = KEPT.with_borrow(|kept| kept.moved.between(self.made, number))?;
        #[cfg(test)]
        super::super::built::one("taken");
        let told = Arc::make_mut(&mut self.told);
        let mut anew = Vec::new();
        for word in moved.iter().flat_map(|words| words.iter()) {
            let Some(stub) = told.stubs.get_mut(&word.session) else {
                continue;
            };
            if Arc::ptr_eq(stub, word.was.told(self.bare)) {
                let now = word.now.told(self.bare);
                if !Arc::ptr_eq(stub, now) {
                    anew.push(word.session.clone());
                }
                *stub = Arc::clone(now);
            }
        }
        self.made = number;
        Some(anew)
    }
}
