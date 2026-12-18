//! The starts held past the book's bound: the newest of each hold,
//! while the hold lives.
//!
//! A cell started in the morning runs all day, and the line of its
//! start alone says who asked for it, what it is called, who may end it
//! and what it sprouted from. The book holds its newest starts up to a
//! bound, so on a busy node that line went for room within hours and
//! the cell was drawn as made by nobody. So a start the bound lets go
//! is held here instead, beside the bound and never within it, where
//! it is the newest of its hold: what the book counts, and what it
//! lets go for room, stay as they were.
//!
//! One rule says how long. A hold's newest start is kept while a
//! session names the hold, and for a day after it was last started or
//! named. A session names its hold whatever its state, one out of
//! reach or ended too, for as long as the node holds its presence,
//! and the node names each hold on its own machine: so a link that
//! is down starts no day, the day is what a hold gets once nothing
//! names it, and one judgement that came up short loses no line. The
//! node says what lives each time it judges its sessions. A start
//! that keeps a session ([`names`]) has its hold count as named
//! while the node holds that session's presence, whichever hold
//! the session names by then.
//! Nothing goes in the hour after a node first says so, since each
//! link needs a while to say what lives on its machine and a node
//! started again knows of no naming before it: until then the book
//! holds what its file held and what was started since, and no more.
//! After it a bound holds these too, far past any count of living
//! holds a node has had, and the node says so when it lets any go.
//!
//! A start held here is newer than every start of its hold within
//! the bound, since a start of the hold kept after it takes its
//! place, and it stays while one of its hold is within, whatever the
//! day says, or that older one would be read as the newest again.
//! So a reader takes the lines within the bound first and these
//! last, and the book's file is written so that reading it back
//! holds each hold's lines in the order they were kept, and within
//! the bound what was within it, but for agents' starts that had left
//! their hour ([`Book::written_as`]).

use std::collections::{BTreeMap, BTreeSet};

use super::landed::Stamped;
use super::{Book, HOUR, KEPT_MOST, Kept, NODE_AN_HOUR, RESUMED_AN_HOUR, Starts};

mod arriving;
mod began;
mod ended;
mod first;
mod first_session;
mod listed;
mod names;
mod relayed;

pub use began::Began;
pub use ended::Ended;
pub use first_session::FirstSession;
pub(in crate::node) use first_session::Stood;
pub use listed::{KIND, LIVE};

/// How long the newest start of a hold is held past the bound after
/// the hold was last started or named by a session.
const UNNAMED: i64 = 24 * HOUR;

/// How long after a node first says what lives nothing held past the
/// bound is let go.
const SETTLING: i64 = HOUR;

/// The most starts held past the bound once [`SETTLING`] has passed.
/// Over it, those whose holds were started or named longest ago go,
/// down to an eighth under it, so the sorting is paid for only now
/// and then.
pub(in crate::node) const PAST_MOST: usize = 20 * KEPT_MOST;

const _: () = assert!(
    PAST_MOST == 40_960,
    "PROTOCOL.md tells clients this number and what it thins to, so change them with it"
);

// A day of the most starts agents may make lands under it, so no
// agent's starts alone bring the thinning on, which lets go the
// holds started or named longest ago and, of those named at one
// judgement, the ones whose machine and id sort first: a pace
// raised past this is a choice to make here.
const _: () = assert!(PAST_MOST > 24 * (NODE_AN_HOUR + RESUMED_AN_HOUR));

/// A hold, by the machine it landed on and its held id there.
type Hold = (String, String);

/// What the book holds past its bound, and what it was told lives.
#[derive(Debug, Default)]
pub(super) struct Past {
    /// The newest start of each hold the bound let go.
    pub(super) kept: Stamped<BTreeMap<Hold, Kept>>,
    /// When a session last named each hold the book has a line of, as
    /// this process was told, within [`UNNAMED`].
    named: BTreeMap<Hold, i64>,
    /// When this process was first told what lives, or told again
    /// after telling nothing for [`UNNAMED`] or more.
    began: Option<i64>,
    /// When it was last told.
    judged: Option<i64>,
    /// Whether it was told so past [`SETTLING`] since it began.
    settled: bool,
    /// Whether it let starts go for being over [`PAST_MOST`] and the
    /// file was not written again since.
    thinned: bool,
    /// The holds the log was told of a session past the most a
    /// start keeps, each while the book holds a start of it.
    ninth: BTreeSet<Hold>,
    /// The sessions the log was told named a hold later than the
    /// one they are kept on, each while the node holds its presence.
    later: BTreeSet<String>,
    /// Each hold a start kept a first session of at a judgement,
    /// with that session, until the node has it kept with the
    /// session's address ([`first_session`]).
    first: Vec<(Hold, String)>,
    /// What it holds of how holds ended beside its starts
    /// ([`ended`]).
    ends: ended::Ends,
    /// What tells the watchers of the starts it lists ([`listed`]).
    told: listed::Told,
    /// The words it holds of arrivals, each from the moment the id
    /// of its hold was made ([`arriving`]): no start, and held apart
    /// from them.
    arriving: arriving::Words,
}

impl Past {
    /// Lets go the starts over [`PAST_MOST`] and an eighth more, those
    /// whose holds were started or named longest ago as `now` reads
    /// them, and says how many went: a start dated over an hour ahead
    /// is taken as long ago here as it is by the day, so its hold
    /// ranks by when it was named alone. None goes whose hold has a
    /// start `within` the bound, which would be read as its newest
    /// again.
    fn thins(&mut self, within: &BTreeSet<(&str, &str)>, now: i64) -> usize {
        if self.kept.len() <= PAST_MOST {
            return 0;
        }
        let over = self.kept.len() - (PAST_MOST - PAST_MOST / 8);
        let mut oldest: Vec<(i64, Hold)> = (self.kept.iter())
            .filter(|(hold, _)| !within.contains(&(hold.0.as_str(), hold.1.as_str())))
            .map(|(hold, start)| {
                let ahead = start.at > now.saturating_add(HOUR);
                let started = if ahead { i64::MIN } else { start.at };
                let named = self.named.get(hold).copied();
                (
                    named.map_or(started, |named| named.max(started)),
                    hold.clone(),
                )
            })
            .collect();
        oldest.sort_unstable();
        let going = over.min(oldest.len());
        for (_, hold) in oldest.into_iter().take(going) {
            self.kept.remove(&hold);
        }
        going
    }
}

/// The hold `start` landed as, where it says one.
fn hold_of(start: &Kept) -> Option<Hold> {
    Some((start.machine.clone()?, start.held.clone()?))
}

/// The hold `start` landed as, where it says one, by its own words.
fn landed(start: &Kept) -> Option<(&str, &str)> {
    Some((start.machine.as_deref()?, start.held.as_deref()?))
}

/// Whether `start` landed as `hold`.
fn landed_as(start: &Kept, hold: &Hold) -> bool {
    landed(start) == Some((&hold.0, &hold.1))
}

impl Book {
    /// Every start the book holds: those within its bound, oldest
    /// first, then those held past it, each of which is newer than
    /// any start of its hold within, so the newest line of a hold is
    /// the last read of it.
    pub(super) fn lines(&self) -> impl Iterator<Item = &Kept> {
        self.kept.iter().chain(self.past.kept.values())
    }

    /// Every start the book holds, as its file is written: read back
    /// in this order, each hold's lines are held in the order they
    /// were kept, and what is within the bound is within it again,
    /// but for agents' starts that had left their hour. The book
    /// lets one such go at each start it keeps, so a reading can let
    /// go one that still stood, or leave within one that had gone,
    /// the oldest of the person's there going past the bound or
    /// coming within in its place. Such a start counts toward no
    /// ask, and one that is its hold's newest is held past the bound
    /// as it goes, so no hold's newest start is lost. Those held
    /// past the bound come first, as they went first. One newer than
    /// a start of its hold still within comes after that start
    /// instead, behind the last such start within:
    /// each of those is an agent's that outstayed the person's after
    /// it, which is so read after every older line that would crowd
    /// it out, and before the start that un-names it.
    pub(super) fn written_as(&self) -> Vec<&Kept> {
        let past = &self.past.kept;
        let split = |one: &Kept| hold_of(one).filter(|hold| past.contains_key(hold));
        let after = if past.is_empty() {
            0
        } else {
            let last = self.kept.iter().rposition(|one| split(one).is_some());
            last.map_or(0, |at| at + 1)
        };
        let older: BTreeSet<Hold> = (self.kept.iter().take(after)).filter_map(split).collect();
        let (newer, alone): (Vec<_>, Vec<_>) =
            past.iter().partition(|(hold, _)| older.contains(*hold));
        let alone = alone.into_iter().map(|(_, start)| start);
        let newer = newer.into_iter().map(|(_, start)| start);
        alone
            .chain(self.kept.iter().take(after))
            .chain(newer)
            .chain(self.kept.iter().skip(after))
            .collect()
    }

    /// The newest start the book holds as `held`, on whichever
    /// machine. Of one hold it is the start past the bound, else the
    /// one kept last. Between two machines' holds of one id, which
    /// only chance or a far end's choosing gives, the later dated
    /// is, and of two dated alike the one whose machine's name sorts
    /// last, wherever each is held, so the answer never moves as a
    /// line goes for room.
    pub(super) fn newest_as(&self, held: &str) -> Option<&Kept> {
        let held_as = |one: &&Kept| one.held.as_deref() == Some(held);
        let mut machines = BTreeSet::new();
        let mut within: Vec<&Kept> = (self.kept.iter().rev())
            .filter(held_as)
            .filter(|one| machines.insert(one.machine.as_deref()))
            .map(|one| {
                let newer = hold_of(one).and_then(|hold| self.past.kept.get(&hold));
                newer.unwrap_or(one)
            })
            .collect();
        within.reverse();
        let past = self.past.kept.values().filter(held_as);
        past.chain(within)
            .max_by_key(|one| (one.at, one.machine.as_deref()))
    }

    /// The newest start the book holds of the hold `held` on
    /// `machine`: the one past the bound, else the one kept last,
    /// whatever another machine holds under that id.
    pub(super) fn newest_on(&self, machine: &str, held: &str) -> Option<&Kept> {
        let within = || (self.kept.iter().rev()).find(|one| landed(one) == Some((machine, held)));
        (self.past.kept)
            .get(&(machine.to_owned(), held.to_owned()))
            .or_else(within)
    }

    /// What the book holds within its bound and what is still landing,
    /// without what it holds past the bound: all an ask is judged by,
    /// so judging one copies no more than the bound.
    pub(super) fn within(&self) -> Self {
        Self {
            kept: self.kept.clone(),
            going: self.going.clone(),
            next: self.next,
            written: self.written,
            whole: self.whole,
            past: Past::default(),
        }
    }

    /// Takes `start`, about to be held, as the newest of its hold: one
    /// held past the bound for that hold is its newest no more.
    pub(super) fn newer(&mut self, start: &Kept) {
        if self.past.kept.is_empty() {
            return;
        }
        if let Some(hold) = hold_of(start) {
            self.past.kept.remove(&hold);
        }
    }

    /// Takes `gone`, which the bound let go from the place `at`: held
    /// past the bound where it is the newest of a hold. It isn't
    /// where a start after that place is of the hold, nor where one
    /// is held past the bound for it already, which was kept after
    /// every start of the hold still within.
    pub(super) fn passes(&mut self, gone: Kept, at: usize) {
        let Some(hold) = hold_of(&gone) else {
            return;
        };
        if self.kept.iter().skip(at).any(|one| landed_as(one, &hold)) {
            return;
        }
        self.past.kept.entry(hold).or_insert(gone);
    }
}

impl Book {
    /// Whether starts went for being over [`PAST_MOST`] since the file
    /// was last written whole, asked as it is about to be written or
    /// left: the file still names them, and a node started again
    /// would read each back, hold it an hour and say it let go again.
    /// Asked once: a writing that fails is tried again only once the
    /// file has doubled, as any is, and until then the file names them.
    pub(super) fn thinned(&mut self) -> bool {
        std::mem::take(&mut self.past.thinned)
    }
}

impl Starts {
    /// Tells the book the holds sessions name at `now`, each by its
    /// machine and held id, as the node finds them each time it judges
    /// its sessions, and answers how many starts it let go for being
    /// over [`PAST_MOST`]. A naming is noted only of a hold the book
    /// has a line of, so no session's word grows what it holds. The
    /// newest start of a hold held past the bound is let go once no
    /// session has named the hold, and none has started it, for
    /// [`UNNAMED`], and no older start of it is within the bound; one
    /// dated over an hour ahead is taken as long ago, as the hour's
    /// count takes it. Nothing is let go within [`SETTLING`] of the
    /// first telling, nor of one that follows [`UNNAMED`] or more
    /// with none, as a machine asleep leaves, or a clock set back
    /// over an hour: every naming is stale by then, or dated far
    /// ahead and dropped, and one judgement that came up short would
    /// lose a living hold's line. Where the first telling past either lets
    /// any go, the file is written again at the next start kept, if
    /// it is over its most: it may have been written whole meanwhile,
    /// with every start read back, and would else wait to double.
    /// Where any go for being over [`PAST_MOST`] it is written again
    /// at the next start kept whatever its size.
    pub fn lives<'a>(
        &self,
        claims: impl IntoIterator<Item = (&'a str, &'a str)>,
        now: i64,
    ) -> usize {
        let mut book = self.lock();
        let Book {
            kept, past, whole, ..
        } = &mut *book;
        let fresh = |at: i64| at <= now.saturating_add(HOUR) && now.saturating_sub(at) < UNNAMED;
        let within: BTreeSet<(&str, &str)> = kept.iter().filter_map(landed).collect();
        let known: BTreeSet<(&str, &str)> = (past.kept.keys())
            .map(|hold| (hold.0.as_str(), hold.1.as_str()))
            .chain(within.iter().copied())
            .collect();
        let claimed: Vec<Hold> = (claims.into_iter())
            .filter(|claim| known.contains(claim))
            .map(|(machine, held)| (machine.to_owned(), held.to_owned()))
            .collect();
        (past.named)
            .retain(|hold, at| fresh(*at) && known.contains(&(hold.0.as_str(), hold.1.as_str())));
        drop(known);
        past.named
            .extend(claimed.into_iter().map(|hold| (hold, now)));
        // A clock set back since leaves no hour that never ends, and
        // a process told nothing for a day, by when every naming it
        // holds is stale, settles again. So does one whose clock went
        // back over an hour since it last judged: every naming it held
        // is dated far ahead by then, and went above as one so dated.
        let slept = (past.judged.replace(now)).is_some_and(|last| {
            now.saturating_sub(last) >= UNNAMED || last.saturating_sub(now) > HOUR
        });
        let began = match past.began {
            Some(began) if !slept => began.min(now),
            _ => now,
        };
        past.began = Some(began);
        past.settled &= !slept;
        if now.saturating_sub(began) < SETTLING {
            return 0;
        }
        let held = past.kept.len();
        let named = &past.named;
        let stays = |hold: &Hold, start: &Kept| {
            named.contains_key(hold)
                || fresh(start.at)
                || within.contains(&(hold.0.as_str(), hold.1.as_str()))
        };
        // The starts are borrowed to change only where one goes, so a
        // telling that lets none go leaves standing what was read of
        // them ([`super::landed`]).
        let gone = past.kept.iter().filter(|(hold, start)| !stays(hold, start));
        let gone: Vec<Hold> = gone.map(|(hold, _)| hold.clone()).collect();
        for hold in &gone {
            past.kept.remove(hold);
        }
        let thinned = past.thins(&within, now);
        past.thinned |= thinned > 0;
        if past.kept.len() < held {
            past.told.tell();
        }
        if !std::mem::replace(&mut past.settled, true) && past.kept.len() < held {
            *whole = 0;
        }
        thinned
    }
}

#[cfg(test)]
mod tests;
