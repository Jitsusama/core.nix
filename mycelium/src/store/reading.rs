//! One reading of the presence folder, shared by every clone of a folders
//! store, so the links told of one change read the folder once between
//! them rather than once each.
//!
//! A reading stands for one generation of the folder: a count moved by
//! each change a watch of the folder sees, and by each write the node
//! makes to presence itself, once that write has landed and before its
//! change is told. A store's readers share one watch, and two stand only
//! while one is let go as the next is made; a file changed is then seen
//! by both, and the count moves only for the first, which finds the
//! file's stamp new, so the other reads what it read. Nothing moves the
//! count while no watch stands, so a reading is then never kept.
//!
//! What moves the count is kept by name too, for a reader that makes
//! its reading anew by looking only at the files named ([`Told`]):
//! each file a watch or a write of the node's names, and whether
//! anything moved that names none.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Instant;

use super::Reading;
use super::folder::Stamp;

/// What every clone of a folders store shares of its reading of presence.
#[derive(Debug, Default)]
pub(super) struct Shared {
    /// The folder's generation: moved by each change a watch sees first,
    /// and by each write the node makes to presence.
    generation: AtomicU64,
    /// How many watches of the folder stand.
    watching: AtomicUsize,
    /// How many watches hear the folder that keeps this one's copies,
    /// which is read in its place where other accounts may write here.
    copies: AtomicUsize,
    /// The stamp each watch last saw each presence file with, by its name,
    /// so only the first watch to see a file change moves the generation.
    /// One gone is kept as none, so its going moves the generation once,
    /// whether or not any watch saw it before: one that stood before every
    /// watch began, gone unchanged, was otherwise never moved for. The
    /// names kept grow only with the sessions ended here, a few hundred
    /// a week.
    seen: Mutex<HashMap<String, Option<Stamp>>>,
    /// Each presence file a watch heard given a new time and nothing
    /// else, by its name: the stamp what is kept of it was read at,
    /// and the stamp it stands at as it was read then, on that word
    /// ([`Self::vouches`]). Kept until a watch hears of the file
    /// anything that may be of what it holds ([`Self::altered`]), or
    /// may have missed that ([`Self::missed`]).
    vouched: Mutex<HashMap<String, (Stamp, Stamp)>>,
    /// What was told moved since a look last took it, from the first
    /// look that takes it: none before, so a folder nothing reads by
    /// name keeps no names.
    told: Mutex<Option<Told>>,
    /// The reading kept, locked only to look at it or put one in its
    /// place, never while one is made: a judgement made off the node's
    /// one thread, as long as a contended disk takes, would otherwise hold
    /// the thread for all of it.
    kept: Mutex<Option<Kept>>,
    /// Held while a reading is made, so a caller away from the node's
    /// thread waits for the one under way and takes it, rather than list
    /// the folder beside it; one on the thread never waits for it.
    making: Mutex<()>,
    /// Whether the last reading made could stand for none after it, as
    /// one made while no watch stands or holding a verdict already due:
    /// a caller away from the thread then makes its own beside one under
    /// way, as waiting for one it couldn't take would only line them up.
    fleeting: AtomicBool,
    /// How many callers have waited for a reading under way, so a test
    /// sees one waiting rather than guess when it does.
    #[cfg(test)]
    waited: AtomicUsize,
}

/// What a store was told moved of its folder since a look last took it
/// ([`Shared::took`]).
#[derive(Debug, Default)]
struct Told {
    /// Each file named as moved, by a watch or by a write of the node's.
    named: BTreeSet<String>,
    /// Whether something moved that names no file: a watch began, ended,
    /// failed or overflowed, or told of the folder itself.
    anything: bool,
    /// Each file a listing found moved that nothing had named, with the
    /// stamp it found, none of one gone, until something names it at
    /// that stamp: a watch may tell a change a moment after a listing
    /// read it.
    unnamed: BTreeMap<String, Option<Stamp>>,
}

/// A reading kept, and what it was made at.
#[derive(Debug)]
struct Kept {
    /// The generation it was made at.
    generation: u64,
    /// The count of ends told it was last judged at.
    ends: u64,
    /// When some verdict it holds is no longer kept, and so it isn't.
    until: Instant,
    reading: Arc<Reading>,
}

/// A reading made: the reading, and when the first verdict it holds on a
/// process is due to be judged again.
pub(super) struct Made {
    pub(super) reading: Reading,
    pub(super) until: Instant,
}

/// Each watch of the folder, counted while it stands.
pub(super) struct Watching(Arc<Shared>);

impl Drop for Watching {
    fn drop(&mut self) {
        self.0.watching.fetch_sub(1, Ordering::AcqRel);
        // Changes no other watch sees go unseen from here, so a reading
        // kept now is never served again.
        self.0.missed();
    }
}

/// Each watch of the folder that keeps this one's copies, counted
/// while it stands.
pub(super) struct Copies(Arc<Shared>);

impl Drop for Copies {
    fn drop(&mut self) {
        self.0.copies.fetch_sub(1, Ordering::AcqRel);
        // A copy that moves from here goes unheard.
        self.0.missed();
    }
}

impl Shared {
    /// Moves the generation, so no reading made before is served again:
    /// called once the change it follows has landed.
    pub(super) fn moved(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
    }

    /// The folder's generation as it stands.
    pub(super) fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    /// Counts a watch of the folder from now until what this answers is
    /// dropped. Whatever changed before it began went unseen, so the
    /// generation moves as it does.
    pub(super) fn watch(self: &Arc<Self>) -> Watching {
        self.watching.fetch_add(1, Ordering::AcqRel);
        self.missed();
        Watching(Arc::clone(self))
    }

    /// Whether a watch of the folder stands.
    pub(super) fn watched(&self) -> bool {
        self.watching.load(Ordering::Acquire) > 0
    }

    /// Counts a watch of the folder that keeps this one's copies from
    /// now until what this answers is dropped. Whatever moved among
    /// them before it began went unheard, so the generation moves as
    /// it does.
    pub(super) fn watch_copies(self: &Arc<Self>) -> Copies {
        self.copies.fetch_add(1, Ordering::AcqRel);
        self.missed();
        Copies(Arc::clone(self))
    }

    /// Whether a watch hears the folder that keeps this one's copies.
    pub(super) fn copies_watched(&self) -> bool {
        self.copies.load(Ordering::Acquire) > 0
    }

    /// What was told moved, where a look has begun its keeping.
    fn told(&self) -> MutexGuard<'_, Option<Told>> {
        // Each change to it is whole whether or not its thread went on.
        self.told.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Says something may have moved that names no file, and moves the
    /// generation: the next look lists the folder whole, and a file a
    /// listing found unnamed is no longer waited on, since what named
    /// it may be what went unheard. No file stands on a watch's word
    /// of its time any longer ([`Self::vouches`]), since a write in
    /// place may be what went unheard, so that listing reads each.
    pub(super) fn missed(&self) {
        if let Some(told) = self.told().as_mut() {
            told.anything = true;
            told.unnamed.clear();
        }
        self.vouched().clear();
        self.moved();
    }

    /// The files that stand as read on a watch's word of their times.
    fn vouched(&self) -> MutexGuard<'_, HashMap<String, (Stamp, Stamp)>> {
        // Each change to it is whole whether or not its thread went on.
        self.vouched.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The stamp the presence file `name`, read at the stamp `read`,
    /// stands at as it was read then: `read`, or the one a watch
    /// last heard it given a time to and nothing else
    /// ([`Self::vouches`]).
    pub(super) fn stands_at(&self, name: &str, read: Stamp) -> Stamp {
        let vouched = self.vouched();
        let known = vouched.get(name).filter(|(of, _)| *of == read);
        known.map_or(read, |(_, at)| *at)
    }

    /// Keeps that the presence file `name`, read at the stamp `read`,
    /// stands as it was read at the stamp `at`, where it stood so at
    /// `was` on a watch's word ([`Self::vouches`]); answers whether it
    /// did. The store itself gave it the time `at` is of, which that
    /// word then covers as it covered `was`.
    pub(super) fn vouched_on(&self, name: &str, read: Stamp, was: Stamp, at: Stamp) -> bool {
        let mut vouched = self.vouched();
        let stood = vouched.get(name) == Some(&(read, was));
        if stood {
            vouched.insert(name.to_owned(), (read, at));
        }
        stood
    }

    /// Says a watch heard the presence file `name` given new times,
    /// by a word the system says of no write, and finds it at `now`;
    /// answers whether the file stands as it was read, having kept
    /// so and kept `now` as seen, naming nothing and moving no
    /// generation. It does only where a watch stands; where what is
    /// kept of the file, read at the stamp `read` answers, stood for
    /// it at the stamp before ([`Self::stands_at`]); where that is
    /// the stamp a watch last saw the file with, so nothing was
    /// heard of it since that no look has read; and where `now` is
    /// that stamp at another written time and nothing else
    /// ([`Stamp::retimed_as`]). A file it answers no of is the
    /// caller's to say seen ([`Self::saw`]).
    ///
    /// A stamp can't tell a file given a time and then written in
    /// place to the very length from one given a time alone, where
    /// both were done before the first word is heard. The write's
    /// own word comes after and finds what is kept here
    /// ([`Self::altered`]).
    pub(super) fn vouches(
        &self,
        name: &str,
        now: Stamp,
        read: impl FnOnce() -> Option<Stamp>,
    ) -> bool {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(read) = read() else {
            return false;
        };
        let mut vouched = self.vouched();
        let known = vouched.get(name).filter(|(of, _)| *of == read);
        let was = known.map_or(read, |(_, at)| *at);
        let unheard = seen.get(name).is_none_or(|last| *last == Some(was));
        let stands = self.watched() && unheard && was.retimed_as(&now);
        if stands {
            vouched.insert(name.to_owned(), (read, now));
            seen.insert(name.to_owned(), Some(now));
        }
        stands
    }

    /// Says a watch heard the presence file `name` made, written,
    /// renamed or gone, now of `stamp`, as [`Self::saw`] takes it.
    /// Where the file stood as read on a watch's word of its time
    /// ([`Self::vouches`]) it does no longer, and the generation
    /// moves whatever its stamp: the word may be of a write in place
    /// made before that one was heard, which the stamp seen then
    /// held already. The file is named before the generation moves,
    /// so a reading made for the move reads it; where its stamp was
    /// new, the generation has moved for that already.
    pub(super) fn altered(&self, name: &str, stamp: Option<Stamp>) {
        let doubted = self.vouched().remove(name).is_some();
        let before = self.generation();
        self.saw(name, stamp);
        if doubted && self.generation() == before {
            self.moved();
        }
    }

    /// Names the file `name` for the next look to look at, where a
    /// look has begun the keeping.
    pub(super) fn name(&self, name: &str) {
        if let Some(told) = self.told().as_mut()
            && !told.named.contains(name)
        {
            told.named.insert(name.to_owned());
        }
    }

    /// Takes what was told moved since the last look took it: each file
    /// named, and whether anything moved that names none. The first to
    /// ask is told nothing, and the keeping begins with it, so that look
    /// lists the folder whole.
    pub(super) fn took(&self) -> Option<(BTreeSet<String>, bool)> {
        let mut told = self.told();
        if let Some(told) = told.as_mut() {
            let named = std::mem::take(&mut told.named);
            return Some((named, std::mem::take(&mut told.anything)));
        }
        *told = Some(Told::default());
        None
    }

    /// Keeps each file of `found` that a listing read as moved though
    /// nothing had named it, with the stamp it found, but for those
    /// named since the listing began.
    pub(super) fn found_unnamed(&self, mut found: BTreeMap<String, Option<Stamp>>) {
        if let Some(told) = self.told().as_mut() {
            found.retain(|name, _| !told.named.contains(name));
            told.unnamed = found;
        }
    }

    /// Takes the files a listing found moved that nothing has named
    /// since at the stamp it found.
    pub(super) fn left_unnamed(&self) -> Vec<String> {
        let mut told = self.told();
        let left = told.as_mut().map(|told| std::mem::take(&mut told.unnamed));
        left.unwrap_or_default().into_keys().collect()
    }

    /// Says a watch saw the presence file `name` change, now of `stamp`,
    /// none once it is gone or isn't a plain file, moving the generation
    /// only where no watch had seen it so. The stamp is kept before the
    /// generation moves, so a watch that sees the same change finds it
    /// seen only once the move it waits on is made. The file is named
    /// as moved whether or not its stamp is new, and before the
    /// generation moves, so a reading made for the move looks at it: a
    /// write of the node's that a watch tells after costs one look
    /// more, never one fewer.
    pub(super) fn saw(&self, name: &str, stamp: Option<Stamp>) {
        if let Some(told) = self.told().as_mut()
            && told.unnamed.get(name) == Some(&stamp)
        {
            told.unnamed.remove(name);
        }
        self.name(name);
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        if seen.insert(name.to_owned(), stamp) != Some(stamp) {
            self.moved();
        }
    }

    /// Runs `retime`, which gives the presence file `name` a new time
    /// and answers, with its own word, the stamp that leaves the file
    /// at where what is kept of it stands, and keeps that stamp as
    /// seen, naming and moving nothing. What a watch says it saw waits
    /// until then, so the watch that tells of the new time finds it
    /// seen; one that finds the file at any other stamp moves the
    /// generation, as for any change. With no stamp answered nothing
    /// is kept.
    pub(super) fn retimed<T>(&self, name: &str, retime: impl FnOnce() -> (T, Option<Stamp>)) -> T {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        let (answer, stamp) = retime();
        if let Some(stamp) = stamp {
            seen.insert(name.to_owned(), Some(stamp));
        }
        answer
    }

    /// The reading of this generation, made by `read` where none is kept,
    /// or the one kept is of an earlier generation, of fewer ends told
    /// than `ends` says, or holds a verdict past its time. One made of
    /// fewer ends told is kept still where `still` finds what it holds
    /// unmoved by them, as when another clone's end, or the same end told
    /// to another clone's watch, has already been judged. While no watch
    /// stands, nothing is kept. One on the node's thread never waits for
    /// a reading another is making, and makes its own beside it.
    pub(super) fn reading(
        &self,
        ends: &AtomicU64,
        read: impl FnOnce() -> Made,
        still: impl Fn(&Reading) -> Option<Instant>,
    ) -> Arc<Reading> {
        self.made(ends, read, still, false)
    }

    /// The reading of this generation as [`Self::reading`] makes it, for
    /// a caller away from the node's thread, which waits for one being
    /// made and takes it, so two links told of one change list the folder
    /// once between them.
    pub(super) fn awaited(
        &self,
        ends: &AtomicU64,
        read: impl FnOnce() -> Made,
        still: impl Fn(&Reading) -> Option<Instant>,
    ) -> Arc<Reading> {
        self.made(ends, read, still, true)
    }

    /// The reading kept where it stands, as [`Self::reading`] says, or
    /// one made by `read`, waiting first for one being made where `waits`.
    fn made(
        &self,
        ends: &AtomicU64,
        read: impl FnOnce() -> Made,
        still: impl Fn(&Reading) -> Option<Instant>,
        waits: bool,
    ) -> Arc<Reading> {
        if let Some(kept) = self.standing(ends, &still) {
            return kept;
        }
        // While no watch stands, nothing made now could be taken, however
        // the last reading was made.
        let waits = waits
            && self.watching.load(Ordering::Acquire) > 0
            && !self.fleeting.load(Ordering::Acquire);
        let making = if waits {
            #[cfg(test)]
            self.waited.fetch_add(1, Ordering::AcqRel);
            Some(self.making.lock().unwrap_or_else(PoisonError::into_inner))
        } else {
            match self.making.try_lock() {
                Ok(making) => Some(making),
                Err(TryLockError::Poisoned(making)) => Some(making.into_inner()),
                Err(TryLockError::WouldBlock) => None,
            }
        };
        // What was made while this waited stands for it too.
        if making.is_some()
            && let Some(kept) = self.standing(ends, &still)
        {
            return kept;
        }
        // The watches are counted before the generation is taken, so a
        // watch that begins after can't vouch for a reading made before.
        let watched = self.watching.load(Ordering::Acquire) > 0;
        let generation = self.generation.load(Ordering::Acquire);
        let ends = ends.load(Ordering::Acquire);
        let Made { reading, until } = read();
        let reading = Arc::new(reading);
        let fleeting = !watched || until <= Instant::now();
        self.fleeting.store(fleeting, Ordering::Release);
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        // Of two made at once, one of a later generation stands.
        if kept.as_ref().is_none_or(|one| one.generation <= generation) {
            *kept = watched.then(|| Kept {
                generation,
                ends,
                until,
                reading: Arc::clone(&reading),
            });
        }
        drop(kept);
        drop(making);
        reading
    }

    /// The reading kept, where a watch stands and it is of this
    /// generation, holds no verdict past its time, and was judged at as
    /// many ends told as `ends` says or `still` finds it unmoved by them.
    fn standing(
        &self,
        ends: &AtomicU64,
        still: &impl Fn(&Reading) -> Option<Instant>,
    ) -> Option<Arc<Reading>> {
        // As in making one, the watches are counted first.
        let watched = self.watching.load(Ordering::Acquire) > 0;
        let generation = self.generation.load(Ordering::Acquire);
        let ends = ends.load(Ordering::Acquire);
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let one = kept
            .as_mut()
            .filter(|one| watched && one.generation == generation && Instant::now() < one.until)?;
        if one.ends != ends {
            let until = still(&one.reading)?;
            one.ends = ends;
            one.until = one.until.min(until);
        }
        Some(Arc::clone(&one.reading))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use super::*;

    /// Longer than any step here takes, so a test that would hang fails.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// A reading made, standing a minute.
    fn fresh() -> Made {
        Made {
            reading: Reading::new(Vec::new()),
            until: Instant::now() + Duration::from_secs(60),
        }
    }

    /// A judgement no end told moves, for a minute.
    fn unmoved() -> impl Fn(&Reading) -> Option<Instant> + Copy + Send + 'static {
        |_| Some(Instant::now() + Duration::from_secs(60))
    }

    /// Whether a caller away from the node's thread, asking while a
    /// reading is being made, waits for it rather than make its own: it
    /// waited once the count of waits moves, and made its own once it
    /// answers first. Nothing must stand when it asks, or it takes that.
    fn waits_beside_one_under_way(shared: &Arc<Shared>, ends: &Arc<AtomicU64>) -> bool {
        let making = shared.making.lock().expect("the making lock");
        let waited = shared.waited.load(Ordering::Acquire);
        let (answered, answer) = std::sync::mpsc::channel();
        let away = std::thread::spawn({
            let (shared, ends) = (Arc::clone(shared), Arc::clone(ends));
            move || {
                shared.awaited(&ends, fresh, unmoved());
                answered.send(()).expect("the test listens");
            }
        });
        let deadline = Instant::now() + PATIENCE;
        let waits = loop {
            if shared.waited.load(Ordering::Acquire) > waited {
                break true;
            }
            if answer.try_recv().is_ok() {
                break false;
            }
            assert!(
                Instant::now() < deadline,
                "the one away neither waited nor answered"
            );
            std::thread::yield_now();
        };
        drop(making);
        away.join().expect("the caller away from the thread");
        waits
    }

    /// A reading made, numbered by how many have been, standing until
    /// `until`.
    fn made(count: &Cell<u32>, until: Instant) -> Made {
        count.set(count.get() + 1);
        Made {
            reading: Reading::new(Vec::new()),
            until,
        }
    }

    #[test]
    fn a_reading_is_kept_only_while_a_watch_stands_and_nothing_moved() {
        // Proves the rules a shared reading is kept by: only while a watch
        // stands, until the generation moves, an end is told that moves a
        // verdict, or a verdict it holds passes its time.
        let shared = Arc::new(Shared::default());
        let ends = AtomicU64::new(0);
        let count = Cell::new(0);
        let later = || Instant::now() + Duration::from_secs(60);
        let unmoved = |_: &Reading| Some(Instant::now() + Duration::from_secs(60));
        let read = |shared: &Arc<Shared>| shared.reading(&ends, || made(&count, later()), unmoved);

        read(&shared);
        read(&shared);
        assert_eq!(count.get(), 2, "nothing kept while no watch stands");

        let watching = shared.watch();
        let first = read(&shared);
        let again = read(&shared);
        assert_eq!(count.get(), 3, "kept while a watch stands");
        assert!(Arc::ptr_eq(&first, &again), "the one reading shared");

        shared.moved();
        read(&shared);
        assert_eq!(count.get(), 4, "read again once the generation moves");

        ends.fetch_add(1, Ordering::AcqRel);
        read(&shared);
        assert_eq!(count.get(), 4, "kept through an end that moved no verdict");
        ends.fetch_add(1, Ordering::AcqRel);
        shared.reading(&ends, || made(&count, later()), |_| None);
        assert_eq!(count.get(), 5, "read again once an end moved a verdict");

        // A verdict whose time has passed, as JUDGED_FOR passing leaves it.
        shared.moved();
        shared.reading(&ends, || made(&count, Instant::now()), unmoved);
        assert_eq!(count.get(), 6, "read again once the generation moves");
        read(&shared);
        assert_eq!(count.get(), 7, "read again once a verdict's time passed");

        drop(watching);
        read(&shared);
        read(&shared);
        assert_eq!(count.get(), 9, "nothing kept once no watch stands");
    }

    #[test]
    fn one_away_takes_the_reading_being_made_and_one_on_the_thread_never_waits() {
        // Proves that a caller away from the thread waits for a reading
        // being made, that one on the node's thread makes its own beside
        // it rather than wait too, and that the one away takes that
        // reading once it is made rather than list the folder again.
        let shared = Arc::new(Shared::default());
        let _watching = shared.watch();
        let ends = Arc::new(AtomicU64::new(0));
        let making = shared.making.lock().expect("the making lock");
        let away = std::thread::spawn({
            let (shared, ends) = (Arc::clone(&shared), Arc::clone(&ends));
            move || shared.awaited(&ends, || unreachable!("made beside one"), unmoved())
        });
        let deadline = Instant::now() + PATIENCE;
        while shared.waited.load(Ordering::Acquire) == 0 {
            assert!(
                Instant::now() < deadline,
                "the one away waits for the one being made"
            );
            std::thread::yield_now();
        }
        let (made_here, here) = std::sync::mpsc::channel();
        std::thread::spawn({
            let (shared, ends) = (Arc::clone(&shared), Arc::clone(&ends));
            move || {
                let made = shared.reading(&ends, fresh, unmoved());
                made_here.send(made).expect("the test listens");
            }
        });
        let here = here
            .recv_timeout(PATIENCE)
            .expect("one on the thread made its own beside one being made, never waiting");
        drop(making);
        let taken = away.join().expect("the caller away from the thread");
        assert!(
            Arc::ptr_eq(&here, &taken),
            "the one away took the reading made"
        );
    }

    #[test]
    fn one_away_never_waits_for_a_reading_none_could_take() {
        // Proves that while no watch stands, a caller away from the
        // thread makes its own beside one being made, as it could take
        // nothing by waiting, even where the last reading was made while
        // a watch stood.
        let shared = Arc::new(Shared::default());
        let ends = Arc::new(AtomicU64::new(0));
        assert!(
            !waits_beside_one_under_way(&shared, &ends),
            "none waits while no watch stands"
        );
        let watching = shared.watch();
        shared.awaited(&ends, fresh, unmoved());
        drop(watching);
        assert!(
            !waits_beside_one_under_way(&shared, &ends),
            "nor once the watch a reading was made under has gone"
        );
    }

    #[test]
    fn one_away_waits_only_while_the_last_reading_made_could_stand() {
        // Proves that while a watch stands, a caller away from the thread
        // makes its own beside a reading being made where the last one
        // held a verdict already due, and waits again once one made after
        // it can stand.
        let shared = Arc::new(Shared::default());
        let _watching = shared.watch();
        let ends = Arc::new(AtomicU64::new(0));
        let due = || Made {
            reading: Reading::new(Vec::new()),
            until: Instant::now(),
        };
        shared.awaited(&ends, due, unmoved());
        assert!(
            !waits_beside_one_under_way(&shared, &ends),
            "none waits after a reading made due"
        );
        // The one it made then can stand; a move leaves none standing, so
        // the next is made rather than taken.
        shared.moved();
        assert!(
            waits_beside_one_under_way(&shared, &ends),
            "one waits once a reading made can stand"
        );
    }

    #[test]
    fn a_change_seen_by_many_watches_moves_the_generation_once() {
        // Proves that each link's watch seeing the same change moves the
        // generation once between them, and a further change again.
        let shared = Shared::default();
        let at = |generation: u64| shared.generation.load(Ordering::Acquire) == generation;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("s-one.json");
        std::fs::write(&file, "{}").expect("written");
        let stamp = super::super::folder::stamp_at(&file).expect("stamped");
        for _ in 0..22 {
            shared.saw("s-one.json", stamp);
        }
        assert!(at(1), "one move for 22 watches");
        std::fs::write(&file, "{\"a\":1}").expect("written again");
        let again = super::super::folder::stamp_at(&file).expect("stamped");
        for _ in 0..22 {
            shared.saw("s-one.json", again);
        }
        assert!(at(2), "one more for the next change");
        for _ in 0..22 {
            shared.saw("s-one.json", None);
        }
        assert!(at(3), "and one once it is gone");
    }

    // Its own fault: what is kept of a file standing on a word of
    // its time outliving the file, so it grows with every session
    // that ever stood here.
    #[test]
    fn a_file_standing_on_a_word_of_its_time_is_let_go_once_told_gone() {
        let shared = Arc::new(Shared::default());
        let _watch = shared.watch();
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("s-one.json");
        std::fs::write(&file, "{}").expect("written");
        let stamped = || super::super::folder::stamp_at(&file).expect("stamped");
        let read = stamped().expect("there");
        shared.saw("s-one.json", Some(read));
        let long_ago = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(86_400);
        let times = std::fs::FileTimes::new()
            .set_accessed(long_ago)
            .set_modified(long_ago);
        (std::fs::File::options().append(true).open(&file))
            .and_then(|file| file.set_times(times))
            .expect("given a time");
        let now = stamped().expect("there still");
        assert!(
            shared.vouches("s-one.json", now, || Some(read)),
            "given a time and nothing else, it stands as read"
        );
        assert_eq!(
            shared.stands_at("s-one.json", read),
            now,
            "at the stamp found"
        );
        assert_eq!(shared.vouched().len(), 1, "which is kept of it");
        std::fs::remove_file(&file).expect("taken away");
        shared.altered("s-one.json", stamped());
        assert!(shared.vouched().is_empty(), "and let go with the file");
    }
}
