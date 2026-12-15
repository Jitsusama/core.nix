//! Moving this machine's own copy of a quest's record or scratch folder
//! aside before the other end's copy takes its place, so nothing it held
//! is lost.
//!
//! A copy moves into mycelium's own folder where it can, and beside itself
//! where that folder is on another filesystem ([`aside`]). What moves it is
//! a [`Mover`], so a test can fail a move as a machine's filesystems would.
//!
//! A file that goes at another machine's word is kept there too: one
//! deleted moves there, or is copied there where the folder is on another
//! filesystem ([`aside_file`]), and one cut to nothing is copied
//! ([`copy_aside`]). What is kept so of a quest is held to a size, the
//! oldest going first, and what an hour kept to four times it
//! ([`held_to`]).
//!
//! Long because its tests, half of it, lay out lots of files by the
//! times their names read as against the one pass that holds them to
//! a size, and read best beside it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::ended::beside;

/// What moves a folder from one name to another. One implementation asks
/// the machine's filesystems; a test gives its own.
pub trait Mover: Send + Sync {
    /// Moves `from` to `to`, as `rename(2)` does.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
}

/// The machine's own filesystems.
pub struct Filesystem;

impl Mover for Filesystem {
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}

/// Moves `folder` to `kept`, under `root`, by `mover`, answering where it
/// went. Where that fails, or making a folder for `kept` does, the folders
/// this made for it below `root` are taken away again, and none it didn't
/// make, such as one another move made in the same second; and where it
/// failed for crossing filesystems, `folder` moves beside itself instead,
/// under a name starting with a dot and stamped `stamp` ([`beside`]),
/// which [`may_name`](super::tree::may_name) never shares. Any other
/// failure is answered as it is, with `folder` where it was.
pub fn aside(
    folder: &Path,
    kept: &Path,
    root: &Path,
    stamp: &str,
    mover: &dyn Mover,
) -> io::Result<PathBuf> {
    let made = made_for(kept.parent().unwrap_or(kept), root)?;
    let error = match mover.rename(folder, kept) {
        Ok(()) => return Ok(kept.to_owned()),
        Err(error) => error,
    };
    take_away(&made);
    if error.kind() != io::ErrorKind::CrossesDevices {
        return Err(error);
    }
    let name = folder
        .file_name()
        .ok_or_else(|| io::Error::other(format!("{} names no folder", folder.display())))?;
    let beside_itself = folder.with_file_name(beside(&name.to_string_lossy(), stamp));
    mover.rename(folder, &beside_itself)?;
    Ok(beside_itself)
}

/// Where a file that goes at another machine's word is kept rather
/// than lost.
pub struct Keeping<'a> {
    /// The folder it is kept under, by its place and its path there.
    pub under: &'a Path,
    /// Mycelium's folder of what was moved aside, which `under` is in.
    pub root: &'a Path,
    /// What moves it there.
    pub mover: &'a dyn Mover,
}

impl Keeping<'_> {
    /// Keeps `file` as `kept`, a path under [`Self::under`]: copied
    /// where `copied` says it is about to be written over
    /// ([`copy_aside`]), and moved where it is to go ([`aside_file`]).
    /// Answers where a copy was made, to be taken away should that
    /// write fail, so no copy stays kept of a file that is whole in
    /// its place.
    ///
    /// # Errors
    ///
    /// When it can't be kept, naming the file and where, under the
    /// kind the failure had: one that says the file isn't found may
    /// mean it went meanwhile.
    pub fn keep(&self, file: &Path, kept: &Path, copied: bool) -> io::Result<Option<PathBuf>> {
        let done = if copied {
            copy_aside(file, kept, self.root).map(Some)
        } else {
            aside_file(file, kept, self.root, self.mover).map(|()| None)
        };
        done.map_err(|error| {
            let (file, kept) = (file.display(), kept.display());
            io::Error::new(
                error.kind(),
                format!("{file} can't be kept as {kept}: {error}"),
            )
        })
    }
}

/// What a write took from this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Went {
    /// Nothing: no file was here to go, or what was written holds bytes,
    /// as a change does.
    Nothing,
    /// The file, deleted, and whether it is kept.
    Deleted {
        /// Whether it was moved aside rather than removed.
        kept: bool,
    },
    /// What the file held, cut to nothing, and whether it is kept.
    Cut {
        /// Whether what it held was copied aside before the empty one
        /// was written.
        kept: bool,
    },
}

/// How many files that went at another machine's word are kept of one
/// quest ([`held_to`]).
pub const KEPT_FILES: usize = 8_192;

/// How many bytes of files that went at another machine's word are kept
/// of one quest ([`held_to`]).
pub const KEPT_BYTES: u64 = 1 << 30;

/// Moves `file` to `kept`, under `root`, by `mover`, or to the name
/// after it that is free where something is kept as `kept` already
/// ([`unheld`]). Where that fails for crossing filesystems the file is
/// copied there, the copy written through to its disk, and removed
/// instead: left beside itself, as a folder is ([`aside`]), each file
/// would stay in the quest's own folder, where nothing holds what is
/// kept to a size. Any failure is answered as it is, with `file` where
/// it was, nothing kept of it and the folders this made for it taken
/// away again.
pub fn aside_file(file: &Path, kept: &Path, root: &Path, mover: &dyn Mover) -> io::Result<()> {
    let made = made_for(kept.parent().unwrap_or(kept), root)?;
    let kept = &unheld(kept);
    let went = match mover.rename(file, kept) {
        Err(error) if error.kind() == io::ErrorKind::CrossesDevices => fs::copy(file, kept)
            .and_then(|_| fs::File::open(kept)?.sync_all())
            .and_then(|()| fs::remove_file(file))
            .inspect_err(|_| {
                let _ = fs::remove_file(kept);
            }),
        went => went,
    };
    if went.is_err() {
        take_away(&made);
    }
    went
}

/// Copies `file` to `kept`, under `root`, or to the name after it
/// that is free ([`unheld`]), leaving it where it is: for a file
/// about to be written over, which stays whole should that write
/// fail. Answers where the copy is. Any failure is answered as it is,
/// with nothing kept of it and the folders this made for it taken
/// away again.
pub fn copy_aside(file: &Path, kept: &Path, root: &Path) -> io::Result<PathBuf> {
    let made = made_for(kept.parent().unwrap_or(kept), root)?;
    let kept = unheld(kept);
    let copied = fs::copy(file, &kept).inspect_err(|_| {
        let _ = fs::remove_file(&kept);
    });
    if copied.is_err() {
        take_away(&made);
    }
    copied.map(|_| kept)
}

/// `kept`, or where something is kept under that name already, the
/// first name after it that is free: `kept` with `.1` after it, then
/// `.2`, and so on. What was kept first is never written over by what
/// goes later, as a file cut to nothing and deleted within the second
/// would be, and a keep that fails takes away only what it made.
fn unheld(kept: &Path) -> PathBuf {
    let held = |at: &Path| fs::symlink_metadata(at).is_ok();
    let Some(name) = kept.file_name().filter(|_| held(kept)) else {
        return kept.to_owned();
    };
    let name = name.to_string_lossy();
    (1..=u32::MAX)
        .map(|nth| kept.with_file_name(format!("{name}.{nth}")))
        .find(|at| !held(at))
        .unwrap_or_else(|| kept.to_owned())
}

/// How many seconds before the lot just made another is kept with
/// it, past the size ([`held_to`]).
const KEPT_WITH: i64 = 60 * 60;

/// The lots kept with the one just made may come, with it, to this
/// many times the size a quest's kept files are held to
/// ([`held_to`]).
pub const KEPT_WITH_TIMES: u8 = 4;

/// The second the lot named `stamp` was made, where its name reads
/// as a time. It may under more spellings than the one a lot is
/// given, a year with its sign among them, so two names don't sort
/// as the times they read as.
fn made(stamp: &str) -> Option<i64> {
    let at = jiff::civil::DateTime::strptime("%Y%m%dT%H%M%SZ", stamp).ok()?;
    let at = at.to_zoned(jiff::tz::TimeZone::UTC).ok()?;
    Some(at.timestamp().as_second())
}

/// Whether the lot named `stamp` is kept with the one named
/// `newest`, just made: itself, one made less than [`KEPT_WITH`]
/// before it, or one made after it, as another link makes one
/// meanwhile. One whose name says no time is kept with none.
fn kept_with(stamp: &str, newest: &str) -> bool {
    stamp == newest
        || matches!(
            (made(stamp), made(newest)),
            (Some(at), Some(newest)) if at > newest - KEPT_WITH
        )
}

/// Holds what is kept of one quest's files that went at another
/// machine's word to `files` files and `bytes` bytes. Each folder of
/// `quest` is named by the stamp of when its files went, and the
/// oldest are taken away, whole, until the rest is within both; never
/// `newest`, the one just made, so what went last is kept whatever its
/// size, nor one made after it, as another link makes one meanwhile.
/// One made within the hour before it ([`kept_with`]) goes only once
/// all older has gone and what is left, every lot counted, is past
/// [`KEPT_WITH_TIMES`] times `files` or `bytes`, the oldest of the
/// hour first, as their names read as times ([`made`]): a sweep
/// that takes more than a second is heard as several words and kept
/// as several lots, and held to size by the last alone, the first of
/// them went as it was made; held to no size, a file cut and written
/// again each second kept a copy each time, for as long as the disk
/// had room. A lot that can't be taken away is left and counted
/// still, which the log says, and the rest are held all the same:
/// one such lot ending the pass, nothing after it was ever held.
/// Answers each stamp taken away with how many files it held.
///
/// # Errors
///
/// When what is kept of the quest can't be listed or counted.
pub fn held_to(
    quest: &Path,
    newest: &str,
    (files, bytes): (usize, u64),
) -> io::Result<Vec<(String, usize)>> {
    let mut stamps = Vec::new();
    for entry in fs::read_dir(quest)? {
        let entry = entry?;
        let (held, size) = holds(&entry.path())?;
        stamps.push((entry.file_name().to_string_lossy().into_owned(), held, size));
    }
    stamps.sort();
    let mut all = stamps.iter().map(|(_, held, _)| held).sum::<usize>();
    let mut sized = (stamps.iter()).fold(0_u64, |sized, (_, _, size)| sized.saturating_add(*size));
    let wide = (
        files.saturating_mul(usize::from(KEPT_WITH_TIMES)),
        bytes.saturating_mul(u64::from(KEPT_WITH_TIMES)),
    );
    let (mut with, older): (Vec<_>, Vec<_>) = stamps
        .into_iter()
        .partition(|(stamp, ..)| kept_with(stamp, newest));
    // Those made before the newest, earliest first, by the times
    // their names read as. Each of these reads as a time or is the
    // newest, so none is before a newest that reads as none.
    let before = made(newest);
    with.retain(|(stamp, ..)| made(stamp) < before);
    with.sort_by_key(|(stamp, ..)| made(stamp));
    let older = older.into_iter().map(|lot| (lot, (files, bytes)));
    let with = with.into_iter().map(|lot| (lot, wide));
    let mut taken = Vec::new();
    for ((stamp, held, size), (files, bytes)) in older.chain(with) {
        if all <= files && sized <= bytes {
            break;
        }
        let at = quest.join(&stamp);
        let gone = if at.is_dir() {
            fs::remove_dir_all(at)
        } else {
            fs::remove_file(at)
        };
        if let Err(error) = gone {
            said!(
                "what was kept since {stamp} under {} couldn't be taken away, so what \
                 is left of it stays, counted still: {error}",
                quest.display()
            );
            continue;
        }
        all -= held;
        sized = sized.saturating_sub(size);
        taken.push((stamp, held));
    }
    Ok(taken)
}

/// How many files `at` holds, at any depth, and their bytes: itself
/// where it is no folder. A link is counted as the link it is.
fn holds(at: &Path) -> io::Result<(usize, u64)> {
    let (mut files, mut bytes) = (0, 0_u64);
    let mut left = vec![at.to_owned()];
    while let Some(at) = left.pop() {
        let found = fs::symlink_metadata(&at)?;
        if found.is_dir() {
            for entry in fs::read_dir(&at)? {
                left.push(entry?.path());
            }
        } else {
            files += 1;
            bytes = bytes.saturating_add(found.len());
        }
    }
    Ok((files, bytes))
}

/// Makes `folder` and each folder above it that is missing, answering those
/// made below `root`, the deepest last. Where making one fails, those are
/// taken away again before the error is answered.
fn made_for(folder: &Path, root: &Path) -> io::Result<Vec<PathBuf>> {
    let missing: Vec<&Path> = folder.ancestors().take_while(|at| !at.exists()).collect();
    let mut made = Vec::new();
    for at in missing.into_iter().rev() {
        match fs::create_dir(at) {
            Ok(()) if at != root && at.starts_with(root) => made.push(at.to_owned()),
            // Mycelium's own folder, and what holds it, stay once made.
            Ok(()) => {}
            // Made meanwhile by another move, so it isn't this one's.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                take_away(&made);
                return Err(error);
            }
        }
    }
    Ok(made)
}

/// Takes away the folders `made`, the deepest first, each while it is
/// empty: one another move filled meanwhile stays, with those above it.
fn take_away(made: &[PathBuf]) {
    for at in made.iter().rev() {
        if fs::remove_dir(at).is_err() {
            break;
        }
    }
}

/// A [`Mover`] for tests, failing the moves a test says.
#[cfg(test)]
pub mod fake {
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

    use super::Mover;

    /// Moves as the filesystem does, but for a move from under `from` into
    /// `into` while `errno` holds an error the kernel gives, which that
    /// move fails with; 0 fails none. Each such move is counted in `tries`.
    #[derive(Clone)]
    pub struct Failing {
        /// Where a move fails from.
        pub from: PathBuf,
        /// Where a move fails to.
        pub into: PathBuf,
        /// The error a move there fails with, as the kernel numbers it.
        pub errno: Arc<AtomicI32>,
        /// How many moves there were tried.
        pub tries: Arc<AtomicUsize>,
    }

    impl Failing {
        /// One failing each move from under `from` into `into` with
        /// `errno`.
        pub fn moving(from: &Path, into: &Path, errno: rustix::io::Errno) -> Self {
            Self {
                from: from.to_owned(),
                into: into.to_owned(),
                errno: Arc::new(AtomicI32::new(errno.raw_os_error())),
                tries: Arc::new(AtomicUsize::new(0)),
            }
        }

        /// Fails no move from now on.
        pub fn pass(&self) {
            self.errno.store(0, Ordering::SeqCst);
        }

        /// How many such moves were tried.
        pub fn tried(&self) -> usize {
            self.tries.load(Ordering::SeqCst)
        }
    }

    impl Mover for Failing {
        fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
            if from.starts_with(&self.from) && to.starts_with(&self.into) {
                self.tries.fetch_add(1, Ordering::SeqCst);
                let errno = self.errno.load(Ordering::SeqCst);
                if errno != 0 {
                    return Err(io::Error::from_raw_os_error(errno));
                }
            }
            std::fs::rename(from, to)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::Failing;
    use super::*;
    use crate::share::ended::is_beside;
    use crate::share::tree::may_name;

    const QUEST: &str = "QEST-20261013-4UHC5Q";

    // What went last is kept whatever its size: a sweep of more than
    // a quest's are held to would otherwise take away the very files
    // it just kept.
    #[test]
    fn what_is_kept_is_held_to_a_size_but_for_the_lot_just_kept() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = dir.path().join("before-share/deleted").join(QUEST);
        let put = |stamp: &str, name: &str, text: &str| {
            let folder = quest.join(stamp).join("scratch/notes");
            fs::create_dir_all(&folder).expect("made");
            fs::write(folder.join(name), text).expect("written");
        };
        let (old, new) = ("20261201T000000Z", "20261202T000000Z");
        put(old, "a.md", "a\n");
        for name in ["b.md", "c.md", "d.md"] {
            put(new, name, "more\n");
        }

        let taken = held_to(&quest, new, (2, 4)).expect("held");

        // By hand: with the lot just kept taken away as any other is
        // while the rest is past the size, this fails.
        let just_kept = fs::read_dir(quest.join(new).join("scratch/notes"));
        assert_eq!(
            (
                taken,
                quest.join(old).exists(),
                just_kept.map(Iterator::count).ok(),
            ),
            (vec![(old.to_owned(), 1)], false, Some(3)),
            "the older lot goes, and the one just kept stays, though it alone is \
             past both the files and the bytes"
        );
        // By hand: with a lot read as holding its folders too, this
        // fails.
        assert_eq!(
            held_to(&quest, new, (3, 15)).expect("held"),
            Vec::new(),
            "and nothing goes while what is kept is within both"
        );
    }

    // A sweep that takes more than a second is heard as several words
    // and kept as several lots, and a quest may share more than its
    // kept files are held to: held to that size by the last lot alone,
    // the lots kept seconds before it of the same sweep went as it was
    // made (council 000006 of 6 December). So a lot kept within the
    // hour before the one just made stays with it, up to four times
    // the size, as the next case holds; one made after it by another
    // link stays whatever the size. What is older than the hour is
    // held to the size itself, which this case holds and the next
    // doesn't: its older lots go under either.
    #[test]
    fn a_lot_kept_within_the_hour_before_the_one_just_kept_stays_with_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = dir.path().join("before-share/deleted").join(QUEST);
        let (before, hour, within) = ("20261231T225959Z", "20261231T230000Z", "20261231T230001Z");
        let (new, after, unread) = ("20270101T000000Z", "20270101T000001Z", "kept");
        for stamp in [before, hour, within, new, after, unread] {
            let folder = quest.join(stamp).join("scratch/notes");
            fs::create_dir_all(&folder).expect("made");
            fs::write(folder.join("a.md"), "a\n").expect("written");
        }

        let taken = held_to(&quest, new, (1, u64::MAX)).expect("held");

        let left = |stamp: &str| quest.join(stamp).exists();
        // By hand: with only the lot just kept staying, this fails; so
        // it does with one kept the hour before to the second staying,
        // with one made after it going, and with one whose name is no
        // stamp staying.
        assert_eq!(
            (taken, left(within), left(new), left(after)),
            (
                vec![
                    (before.to_owned(), 1),
                    (hour.to_owned(), 1),
                    (unread.to_owned(), 1),
                ],
                true,
                true,
                true,
            ),
            "what was kept an hour before or more goes, as does a lot whose name \
             says no time; one kept within the hour stays, as does one made after"
        );
    }

    // KP0L6A's ruling of 6 December on #1186: a lot kept within the
    // hour before the one just made was held to no size, so a file cut
    // and written again each second kept a copy each time, and an hour
    // of that could fill a worker's disk. What is kept within the hour
    // is held to four times the size, the oldest of it going first, so
    // a sweep heard as several words still stays whole up to that.
    #[test]
    fn what_is_kept_within_the_hour_is_held_to_four_times_the_size() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let kept = dir.path().join("before-share/deleted");
        let put = |quest: &Path, stamp: &str, files: usize| {
            let folder = quest.join(stamp).join("scratch/notes");
            fs::create_dir_all(&folder).expect("made");
            for nth in 0..files {
                fs::write(folder.join(format!("{nth}.md")), "a\n").expect("written");
            }
        };
        let lot = |stamp: &str, files: usize| (stamp.to_owned(), files);
        let (old, unread) = ("20261231T100000Z", "kept");
        let (first, second, third) = ("20261231T233000Z", "20261231T234000Z", "20261231T235000Z");
        let (new, after) = ("20270101T000000Z", "20270101T000001Z");
        // A name reads as a time under more spellings than the one a
        // lot is given, a year with its sign among them, and such a
        // one sorts before every lot named as they are: the last of
        // the hour, and one made after the lot just made.
        let (signed, signed_after) = ("+20261231T235500Z", "+20270101T000002Z");
        let quest = kept.join(QUEST);
        let left = |stamp: &str| quest.join(stamp).exists();
        let lots = [(old, 1), (unread, 1), (first, 3), (second, 2), (third, 2)];
        let rest = [(signed, 1), (new, 3), (after, 3), (signed_after, 1)];
        for (stamp, files) in lots.into_iter().chain(rest) {
            put(&quest, stamp, files);
        }

        // By hand: with what is kept within the hour held to no size,
        // this fails; so it does held to three times the size or to
        // five, with a lot of the hour going before one older than it
        // or one whose name says no time, and with the lots of the
        // hour going as their names sort.
        let taken = held_to(&quest, new, (2, u64::MAX)).expect("held");
        assert_eq!(
            (taken, left(signed), left(new), left(after)),
            (
                lots.map(|(stamp, files)| lot(stamp, files)).to_vec(),
                true,
                true,
                true
            ),
            "what is older than the hour goes first, then the oldest of the hour, \
             until what is left is within four times the files"
        );

        // By hand: with the lot just made, or one made after it, going
        // as one of the hour before it does, this fails; so it does
        // with a lot read as made before it where its name sorts so.
        let taken = held_to(&quest, new, (1, u64::MAX)).expect("held");
        assert_eq!(
            (taken, left(new), left(after), left(signed_after)),
            (vec![lot(signed, 1)], true, true, true),
            "the one just made and those made after it stay, though they alone \
             are past four times the files"
        );

        // By hand: with the bytes of the hour held to no size, to
        // three times the size or to five, this fails.
        let sized = kept.join("QEST-20261026-IZH11J");
        for (stamp, files) in [(first, 1), (second, 2), (new, 2)] {
            put(&sized, stamp, files);
        }
        let taken = held_to(&sized, new, (usize::MAX, 2)).expect("held");
        assert_eq!(
            (taken, sized.join(second).exists()),
            (vec![lot(first, 1)], true),
            "and the oldest of the hour goes until what is left is within four \
             times the bytes"
        );
    }

    // Council 000008 of 6 December: one lot that couldn't be taken
    // away ended the whole pass, so with an older lot a person had
    // left unwritable nothing of the hour was ever held to a size,
    // and the log named no lot.
    #[test]
    fn a_lot_that_cant_be_taken_away_is_left_and_the_rest_held_all_the_same() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = dir.path().join("before-share/deleted").join(QUEST);
        let (stuck, old) = ("20261231T100000Z", "20261231T110000Z");
        let (first, second, third) = ("20261231T233000Z", "20261231T234000Z", "20261231T235000Z");
        let new = "20270101T000000Z";
        let lots = [(stuck, 2), (old, 1), (first, 2), (second, 2), (third, 1)];
        for (stamp, files) in lots.into_iter().chain([(new, 1)]) {
            let folder = quest.join(stamp).join("scratch/notes");
            fs::create_dir_all(&folder).expect("made");
            for nth in 0..files {
                fs::write(folder.join(format!("{nth}.md")), "a\n").expect("written");
            }
        }
        // No file leaves a folder that may not be written.
        let held = quest.join(stuck).join("scratch/notes");
        let mode = |mode| fs::set_permissions(&held, fs::Permissions::from_mode(mode));
        mode(0o555).expect("held");
        if fs::remove_file(held.join("0.md")).is_ok() {
            eprintln!("skipped: a file leaves a folder held 0o555 here, as it does for root");
            return;
        }

        let taken = held_to(&quest, new, (1, u64::MAX));

        mode(0o755).expect("let go");
        let said = crate::lines::said();
        let told = |line: &String| {
            line.contains(stuck)
                && line.contains(&quest.display().to_string())
                && line.contains("couldn't be taken away")
        };
        // By hand: with the pass ended at the lot that can't go, this
        // fails; so it does with that lot answered as taken away,
        // with it counted no more, and with nothing said of it.
        let went = [(old, 1), (first, 2), (second, 2)];
        assert_eq!(
            (
                taken.map_err(|error| error.to_string()),
                held.join("0.md").exists(),
                quest.join(third).exists(),
                said.iter().filter(|line| told(line)).count(),
            ),
            (
                Ok(went
                    .map(|(stamp, files)| (stamp.to_owned(), files))
                    .to_vec()),
                true,
                true,
                1
            ),
            "the lot that can't go is left, which the log says, and the older and \
             the hour's are held to their sizes with it counted: {said:?}"
        );
    }

    #[test]
    fn a_copy_that_cant_cross_filesystems_moves_aside_beside_itself() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("scratch").join(QUEST).join("notes");
        fs::create_dir_all(&folder).expect("made");
        fs::write(folder.join("old.md"), "kestrel's own\n").expect("written");
        let state = dir.path().join("state");
        let root = state.join("before-share");
        let stamp = "20261127T000000Z";
        let kept = root.join(stamp).join(QUEST).join("scratch/notes");
        // Another quest's copy moved aside in the same second stays.
        let neighbour = root.join(stamp).join("QEST-20261026-IZH11J/record");
        fs::create_dir_all(&neighbour).expect("made");
        fs::write(neighbour.join("README.md"), "# Other\n").expect("written");
        // As the kernel says it, so the mapping to the kind the move reads
        // is pinned too.
        let across = Failing::moving(dir.path(), &state, rustix::io::Errno::XDEV);

        let moved = aside(&folder, &kept, &root, stamp, &across).expect("moved");

        assert_eq!(
            moved,
            folder.with_file_name(format!(".notes.before-share-{stamp}")),
            "beside itself"
        );
        assert!(
            is_beside(&moved.file_name().expect("named").to_string_lossy()),
            "under a name the sweep keeps"
        );
        assert_eq!(
            fs::read_to_string(moved.join("old.md")).expect("kept"),
            "kestrel's own\n",
            "where nothing it held is lost"
        );
        assert!(
            !folder.exists(),
            "its place is free for the other end's copy"
        );
        let name = moved.file_name().expect("named").to_string_lossy();
        assert!(!may_name(&name), "and the copy aside is never shared");
        assert!(
            !root.join(stamp).join(QUEST).exists(),
            "no empty folder is left in mycelium's own"
        );
        assert_eq!(
            fs::read_to_string(neighbour.join("README.md")).expect("kept"),
            "# Other\n",
            "but one holding another's copy stays"
        );

        let again = dir.path().join("scratch").join(QUEST).join("bench");
        fs::create_dir_all(&again).expect("made");
        let kept = root.join(stamp).join(QUEST).join("scratch/bench");
        let moved = aside(&again, &kept, &root, stamp, &Filesystem).expect("moved");
        assert_eq!(
            moved, kept,
            "one on the same filesystem goes into mycelium's own"
        );
    }

    #[test]
    fn a_copy_that_cant_move_aside_for_any_other_reason_stays_where_it_is() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch").join(QUEST);
        let folder = scratch.join("notes");
        fs::create_dir_all(&folder).expect("made");
        fs::write(folder.join("old.md"), "kestrel's own\n").expect("written");
        let root = dir.path().join("state/before-share");
        let stamp = "20261127T000000Z";
        let kept = root.join(stamp).join(QUEST).join("scratch/notes");
        let refused = Failing::moving(dir.path(), &root, rustix::io::Errno::ACCESS);

        let error = aside(&folder, &kept, &root, stamp, &refused).expect_err("refused");

        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{error}");
        assert_eq!(
            fs::read_to_string(folder.join("old.md")).expect("kept"),
            "kestrel's own\n",
            "the copy stays where it was"
        );
        let beside: Vec<_> = fs::read_dir(&scratch)
            .expect("read")
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(beside, ["notes"], "with nothing moved beside it");
        assert!(
            !root.join(stamp).exists(),
            "and no folder made for it is left"
        );
        assert!(root.exists(), "short of mycelium's own");
    }

    // Shows a gap left open: a copy that can't cross filesystems lies
    // beside itself inside the quest's scratch, and where that scratch is
    // a filesystem of its own, as a btrfs subvolume is, concluding the
    // quest takes the scratch away whole, the only copy with it. Cloned
    // into mycelium's own folder instead, it would outlast the scratch.
    #[test]
    fn a_copy_beside_itself_goes_when_its_scratch_is_taken_away_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch").join(QUEST);
        let folder = scratch.join("notes");
        fs::create_dir_all(&folder).expect("made");
        fs::write(folder.join("old.md"), "kestrel's own\n").expect("written");
        let state = dir.path().join("state");
        let root = state.join("before-share");
        let stamp = "20261127T000000Z";
        let kept = root.join(stamp).join(QUEST).join("scratch/notes");
        let across = Failing::moving(dir.path(), &state, rustix::io::Errno::XDEV);

        let moved = aside(&folder, &kept, &root, stamp, &across).expect("moved");
        assert!(moved.starts_with(&scratch), "the copy lies in the scratch");

        // As concluding the quest does.
        fs::remove_dir_all(&scratch).expect("taken away");
        assert!(!moved.exists(), "so it goes with the scratch");
    }

    #[test]
    fn the_folders_made_for_a_copy_go_again_when_making_the_rest_fails() {
        // Proves that where making the folders for a copy fails partway,
        // those already made for it are taken away, short of mycelium's
        // own, and the copy stays where it was.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("scratch").join(QUEST).join("notes");
        fs::create_dir_all(&folder).expect("made");
        let root = dir.path().join("state/before-share");
        let stamp = "20261127T000000Z";
        // A name no filesystem takes, so its folder can't be made.
        let kept = root.join(stamp).join("x".repeat(300)).join("scratch/notes");

        let error = aside(&folder, &kept, &root, stamp, &Filesystem).expect_err("refused");

        assert!(folder.exists(), "the copy stays where it was: {error}");
        assert!(
            !root.join(stamp).exists(),
            "and the folder made for it before the failure is gone"
        );
        assert!(root.exists(), "short of mycelium's own");
    }

    #[test]
    fn an_empty_folder_a_failed_move_didnt_make_stays() {
        // Proves that a move aside that fails takes away only the folders it
        // made, never an empty one it found, such as another move in the
        // same second made for its own copy.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("scratch").join(QUEST).join("notes");
        fs::create_dir_all(&folder).expect("made");
        let root = dir.path().join("state/before-share");
        let stamp = "20261127T000000Z";
        fs::create_dir_all(root.join(stamp)).expect("made");
        let kept = root.join(stamp).join(QUEST).join("scratch/notes");
        let refused = Failing::moving(dir.path(), &root, rustix::io::Errno::ACCESS);

        aside(&folder, &kept, &root, stamp, &refused).expect_err("refused");

        assert!(
            !root.join(stamp).join(QUEST).exists(),
            "the folders it made are gone"
        );
        assert!(
            root.join(stamp).is_dir(),
            "but the empty one it found stays"
        );
    }
}
