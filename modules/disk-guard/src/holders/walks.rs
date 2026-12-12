//! What each place's last walk cost, kept beside its size, so a place
//! costly to walk is sized at most once a day and the costliest say
//! themselves in the journal.
//!
//! A place whose subvolume is as it was is sized from what's kept and
//! read no further. That spares the folders that are subvolumes of their
//! own, as a broker's trees are, and none of those that lie in a home's
//! one subvolume, which every write anywhere in the home moves: on 10
//! December a laptop's measure spared 821 places and still read 7.8 GB
//! walking the rest, four times a day. Nothing tells a guard without
//! root what changed inside a subvolume, so what it can go by is what
//! the walk cost the last time. A size a day old misleads nobody: no
//! clear is chosen by it, and the holder says when it is of.
//!
//! A rest is of the folder that was walked and not of its path, ends
//! with any clear of the guard's own that took from the place since,
//! and holds on no disk that is nearly full, where which place grew is
//! worth every walk. The day bounds which measure may still take the
//! size, so the size a holder says is older by the wait for the next
//! measure, and it says the day and minute it is of.

use crate::anchor::{Counted, Dir, NoSize, fault};
use crate::subvolume::Stamp;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::ops::Bound;
use std::path::{Path, PathBuf};

/// What sizes an open place by walking it, until told to stop.
pub type Sizing<'a> = dyn Fn(&Dir, &mut Counted, &dyn Fn() -> bool) -> Result<u64, NoSize> + 'a;

/// The walk a measure makes of a place: its size as `Dir::size_until`
/// gives it.
pub fn size(dir: &Dir, counted: &mut Counted, stop: &dyn Fn() -> bool) -> Result<u64, NoSize> {
    dir.size_until(counted, stop)
}

/// Why a walk gave its place no size, or one short of what lies there,
/// in words for the guard's log; none where it sized the place whole,
/// or where its own folder went, or may not be read, since it was
/// opened: that is no fault, as `anchor::fault` has it. A place whose
/// own folder won't list has no size until a measure lists it, and one
/// short by a folder is said at that size, so the log and the
/// journal's `walk` line are where either shows.
#[must_use]
pub fn short(bytes: &io::Result<u64>, counted: &Counted) -> Option<String> {
    match (bytes, counted.faults()) {
        (Err(error), _) if !fault(error) => None,
        (Err(error), _) => Some(format!("its own folder wouldn't list: {error}")),
        (Ok(_), Some((1, first))) => Some(format!("it left out {first}")),
        (Ok(_), Some((faults, first))) => {
            Some(format!("it left out {faults} names, the first {first}"))
        }
        (Ok(_), None) => None,
    }
}

/// Why a place that wouldn't open has no size, in the same words; none
/// where it is gone, as most that won't open are, or may not be read.
#[must_use]
pub fn unopened(error: &io::Error) -> Option<String> {
    fault(error).then(|| format!("it wouldn't open: {error}"))
}

/// How many of the places a measure couldn't size whole its log's
/// line names, each with why: the journal's line holds their count
/// alone, so the log is where which holder is missing shows.
const NAMED: usize = 3;

/// What the guard's log says of a measure's places that weren't sized
/// whole: how many, and the first `NAMED` each with why, in the order
/// they were measured; none where each was. A place is quoted, as a
/// folder left out is, since any process of the account may name one.
#[must_use]
pub fn left_short(short: &[(PathBuf, String)]) -> Option<String> {
    if short.is_empty() {
        return None;
    }
    let named = short.iter().take(NAMED);
    let named: Vec<String> = named
        .map(|(place, why)| format!("{}: {why}", crate::quoted(place)))
        .collect();
    let more = match short.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!("; and {more} more"),
    };
    Some(format!(
        "the measure of what holds the disks couldn't size {} of its places whole: {}{more}",
        short.len(),
        named.join("; ")
    ))
}

/// What a place's size is kept as: by the stamp read before its walk,
/// where one was told and the walk gave a size, unless a fault had the
/// walk leave something out, as `counted` says; or why it's kept by
/// none. Short by a folder a failed read hid, the size would be taken
/// again for as long as the subvolume rests, which moves no stamp when
/// the fault passes.
pub(super) fn keeps(
    stamped: Result<Stamp, Unkept>,
    bytes: &io::Result<u64>,
    counted: &Counted,
) -> Result<(Stamp, u64), Unkept> {
    let Ok(bytes) = bytes else {
        return Err(Unkept::Failed);
    };
    if counted.missed() {
        return Err(Unkept::Missed);
    }
    stamped.map(|stamp| (stamp, *bytes))
}

/// How much a walk read from the disk, in bytes, from which its place is
/// costly and rests. A walk reads only what the page cache doesn't hold,
/// so one that read little is cheap to make again whatever lies there.
pub const COSTLY: u64 = 16 << 20;

/// How long a costly place's size stands before it is walked again, in
/// seconds: a day, within which the ledger reads a day's growth.
pub const RESTS: f64 = 86_400.0;

/// How many of a measure's costliest walks the journal names.
pub const SAID: usize = 3;

/// How long a walk whose reads can't be told takes, in seconds, from
/// which the journal names it: as on a Mac, which tells no reads.
pub const SLOW: f64 = 5.0;

/// The most paths clears took from within a day that are kept. Past it
/// the folders holding the most of them stand for those, until half as
/// many are kept (`fold`), and no place in or over such a folder rests
/// on a walk older than the newest clear beneath it. The root stands
/// for them all only where nothing nearer holds them.
pub const CLEARS: usize = 4096;

/// The most rounds a fold takes, each a reading of every kept path's
/// folders on the guard's own thread. Folders crowded in one another
/// give way a level a round, and the depth of what a clear took from
/// is the disk's to say: past this many, the root stands for all.
pub const ROUNDS: usize = 32;

/// Why a walk's size isn't kept by its subvolume's stamp, so the place
/// is spared no walk however still it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unkept {
    /// Nothing told a subvolume's record there: not Btrfs, or a kernel
    /// that won't say.
    Unstamped,
    /// Its subvolume changed within `sizes::SETTLED` of the ask, too
    /// fresh to tell from a change to come.
    Unsettled,
    /// A fault had the walk leave something out, so its size is short.
    Missed,
    /// The walk failed, and gave no size.
    Failed,
}

/// A place's last walk: when the measure that made it began, in wall
/// seconds, the size it gave, how long it took, what it read from the
/// disk, or none where that can't be told, why its size isn't kept by
/// a stamp, where it isn't, and the device and inode of the folder it
/// walked, or none in a file kept before they were.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LastWalk {
    pub at: f64,
    pub bytes: u64,
    pub seconds: f64,
    pub read: Option<u64>,
    pub unkept: Option<Unkept>,
    #[serde(default)]
    pub folder: Option<(u64, u64)>,
}

impl LastWalk {
    /// Whether its size still stands at `now`, in wall seconds: it read
    /// `COSTLY` or more, gave a whole size, and is under `within`
    /// seconds old, `RESTS` at the most. A
    /// walk whose reads can't be told never rests, as on a Mac, nor one
    /// kept from ahead of now, the clock set back since. A clock set
    /// back by less than the walk's age lengthens the rest by as much:
    /// nothing kept across boots tells time that only goes on.
    #[must_use]
    pub fn rests(&self, now: f64, within: f64) -> bool {
        let whole = !matches!(self.unkept, Some(Unkept::Missed | Unkept::Failed));
        let costly = self.read.is_some_and(|read| read >= COSTLY);
        whole && costly && (0.0..within.min(RESTS)).contains(&(now - self.at))
    }

    /// Whether the folder now at its place, of the device and inode
    /// `here`, is the one it walked: one removed and made again by
    /// anything is another folder, whatever its path. A disk that
    /// hands a freed inode's number to the next folder made can have
    /// the two taken for one, until the day ends.
    #[must_use]
    pub fn walked(&self, here: Option<(u64, u64)>) -> bool {
        here.is_some() && self.folder == here
    }

    /// Whether the journal names it: it read `COSTLY` or more, or took
    /// `SLOW` or longer where its reads can't be told.
    #[must_use]
    pub fn said(&self) -> bool {
        self.read
            .map_or(self.seconds >= SLOW, |read| read >= COSTLY)
    }
}

/// Each path a clear of the guard's own took from, with when it last
/// did, in wall seconds.
pub type Clears = BTreeMap<PathBuf, f64>;

/// What a clear took: an entry, by the name it lay under, or what a
/// command let go of in the folder it ran in, by its candidate's
/// name, which is that folder's and its source's (`survey::named`).
/// What made the clear says which, and never the name: an entry's own
/// name may hold a command's mark. Told by the name, an entry so
/// named was noted at its folder too, wherever a link beside it led,
/// and a folder full of such names crowded nothing, so the root came
/// to stand for them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    Entry(PathBuf),
    Command(PathBuf),
}

impl Taken {
    /// What a clear of `kind` took, `path` its candidate's: `kind` as
    /// `Class::kind` names it and a journal's line keeps it.
    ///
    /// A profile's generations are a command's whose candidate is
    /// named for the profile's own link, and what an expire took is
    /// the links beside it: entries where that name lay, the link
    /// never followed. Followed as a command's folder is, an expire
    /// was noted in the store, where it unlinked nothing, under
    /// another name once a switch moved the profile; and a profile an
    /// account pointed at the root ended every place's rest.
    #[must_use]
    pub fn of(kind: &str, path: &Path) -> Taken {
        match kind {
            "generations" => Taken::Entry(unnamed(path).unwrap_or_else(|| path.to_owned())),
            kind if crate::plan::Class::runs(kind) => Taken::Command(path.to_owned()),
            _ => Taken::Entry(path.to_owned()),
        }
    }

    /// Where it lay with the links above it resolved, as a place's
    /// are: an entry's own name never followed (`lain`), and a
    /// command's folder through its own name too, since the command
    /// ran where that leads (`survey::sources`).
    fn lies(&self) -> PathBuf {
        match self {
            Taken::Entry(path) => lain(path),
            // One named for no folder is noted as an entry is.
            Taken::Command(named) => {
                unnamed(named).map_or_else(|| lain(named), |folder| resolved(&folder))
            }
        }
    }
}

/// Notes in `clears` that a clear took `taken` at `at`, by where it
/// lay (`Taken::lies`). Where the most kept was reached, says what
/// the fold left once this clear is noted too.
pub fn took(clears: &mut Clears, taken: &Taken, at: f64) -> Option<Folded> {
    let lies = taken.lies();
    let mut folded = None;
    // A path kept already is no more to keep, whatever is kept.
    let full = |clears: &Clears| clears.len() >= CLEARS && !clears.contains_key(&lies);
    if full(clears) {
        // A clear a day older than this one ends no rest, no walk
        // that old resting still, and between two measures nothing
        // else lets go of it.
        forget(clears, at);
    }
    if full(clears) {
        folded = Some(fold(clears));
    }
    let known = clears.entry(lies).or_insert(at);
    *known = known.max(at);
    let (stood, rounds, capped) = folded?;
    let kept = clears.len();
    Some(Folded {
        kept,
        stood,
        rounds,
        capped,
    })
}

/// What a fold left: how many paths are kept, the clear that brought
/// it among them, each folder that came to stand for the clears
/// beneath it, the shallowest first and then by name, how many
/// rounds it took, each a reading of every kept path's folders and
/// the root's coming to stand one more, and whether it went as many
/// rounds as a fold goes and they left folders crowded, so the root
/// stands for those.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folded {
    pub kept: usize,
    pub stood: Vec<PathBuf>,
    pub rounds: usize,
    pub capped: bool,
}

/// Has folders stand for the paths of `clears` crowded in them, each
/// at the newest of their times, until half the most are kept or
/// fewer. A folder is weighed by the kept paths within so many levels
/// beneath it, itself among them where it is kept: one level first,
/// the paths lying straight in it, then two, and so on, so what lies
/// together gives way before anything is carried far. At each reach
/// the fullest folders stand first, and no more of them than bring
/// the count to half: a day's clears lie mostly beside one another, so
/// a few folders hold nearly all, and a place elsewhere keeps its
/// rest, two clears in two places beside one another too. A fold by
/// depth alone carried each lone clear up beside the crowded ones,
/// and one of every folder holding two carried each pair up, to a
/// folder over places nothing took from. Gives the folders that came
/// to stand and still do, the shallowest first, and the rounds it
/// took. A round lets go of one path at the least, and of crowded
/// folders lying in one another one level, none standing in another:
/// so the rounds are no more than the deepest path has names, and no
/// more than `ROUNDS`, the root standing for what is left then.
fn fold(clears: &mut Clears) -> (Vec<PathBuf>, usize, bool) {
    let mut stood = BTreeSet::new();
    let mut rounds = 0;
    let mut capped = false;
    while clears.len() > CLEARS / 2 && rounds < ROUNDS {
        let crowded = crowded(clears);
        if crowded.is_empty() {
            // No two of them lie under one name: see below.
            break;
        }
        rounds += 1;
        let mut folded = Clears::new();
        for (path, at) in std::mem::take(clears) {
            // A folder that comes to stand does so for every path
            // kept beneath it, however far down.
            let stands = path.ancestors().find(|folder| crowded.contains(*folder));
            let lies = stands.map(Path::to_owned).unwrap_or(path);
            let known = folded.entry(lies).or_insert(at);
            *known = known.max(at);
        }
        *clears = folded;
        stood.extend(crowded);
    }
    if clears.len() > CLEARS / 2 {
        // Only paths that name no folder from the root are left this
        // many, each alone under its first name: none has a folder
        // above it a place could lie in, so the root stands for all.
        // Or folders crowded in one another deeper than the rounds
        // go are, and the root stands for them as well.
        let newest = clears.values().copied().fold(f64::MIN, f64::max);
        // Held to its rounds only where they left folders crowded:
        // the last of them may have left none, the root standing
        // then as it would after any fewer.
        capped = rounds == ROUNDS && !crowded(clears).is_empty();
        *clears = Clears::from([(PathBuf::from("/"), newest)]);
        stood.insert(PathBuf::from("/"));
        rounds += 1;
    }
    // One that a shallower folder came to stand for stands no longer.
    stood.retain(|folder| clears.contains_key(folder));
    let mut stood: Vec<PathBuf> = stood.into_iter().collect();
    stood.sort_by_key(|folder| folder.components().count());
    (stood, rounds, capped)
}

/// `path` and each folder above it, `reach` levels up at the most. A
/// path that names no folder from the root is taken the same way, as
/// far as its first name: what stands for such paths is no folder a
/// place lies in, and ends no rest.
fn within(path: &Path, reach: usize) -> impl Iterator<Item = &Path> {
    let named = |above: &&Path| !above.as_os_str().is_empty();
    path.ancestors().take(reach.saturating_add(1)).filter(named)
}

/// The least reach at which some folder holds two clears, so the one
/// at which the nearest of them give way: none where no two kept paths
/// lie under one name. Found by reading each path's folders once: a
/// count at each reach in turn read them all once a level, and one
/// clear a thousand names deep made that a thousand counts.
fn nearest(clears: &Clears) -> Option<usize> {
    // Of each folder, how far beneath it its two nearest clears lie.
    let mut nearest: BTreeMap<&Path, [usize; 2]> = BTreeMap::new();
    for path in clears.keys() {
        for (far, folder) in within(path, usize::MAX).enumerate() {
            let [first, next] = nearest.entry(folder).or_insert([usize::MAX; 2]);
            if far < *first {
                (*first, *next) = (far, *first);
            } else if far < *next {
                *next = far;
            }
        }
    }
    let reach = nearest.values().map(|[_, next]| *next).min();
    reach.filter(|reach| *reach < usize::MAX)
}

/// The folders that come to stand next, at the `nearest` reach: of
/// those holding more than one clear within it, the fullest first and
/// of two as full the deeper, as many as bring the count kept to half
/// the most, none of them in another; none where no folder holds two
/// at any reach. A folder is weighed by what lies within the reach,
/// and the count falls by every path kept beneath it, however far
/// down, since it comes to stand for them all (`fold`): counted by
/// those within the reach alone, a folder holding thousands deeper
/// was taken to have let go of two, and folders stood on after half
/// was reached.
fn crowded(clears: &Clears) -> BTreeSet<PathBuf> {
    let Some(reach) = nearest(clears) else {
        return BTreeSet::new();
    };
    let mut holds: BTreeMap<&Path, usize> = BTreeMap::new();
    for path in clears.keys() {
        for folder in within(path, reach) {
            *holds.entry(folder).or_default() += 1;
        }
    }
    let depth = |folder: &Path| folder.components().count();
    let mut fullest: Vec<(&Path, usize)> =
        holds.into_iter().filter(|(_, kept)| *kept > 1).collect();
    fullest.sort_by(|(one, few), (other, many)| {
        (many, depth(other), one).cmp(&(few, depth(one), other))
    });
    let mut left = clears.len();
    let mut stand: BTreeSet<PathBuf> = BTreeSet::new();
    for (folder, _) in fullest {
        if left <= CLEARS / 2 {
            break;
        }
        let under = folder.ancestors().any(|above| stand.contains(above));
        let from = (Bound::Included(folder), Bound::Unbounded);
        let over = stand
            .range::<Path, _>(from)
            .next()
            .is_some_and(|next| next.starts_with(folder));
        if !under && !over {
            // Itself and each path beneath it lie together in the
            // map's order, a path's being by its names.
            let beneath = clears.range::<Path, _>(from);
            let stands_for = beneath.take_while(|(path, _)| path.starts_with(folder));
            left -= stands_for.count().saturating_sub(1);
            stand.insert(folder.to_owned());
        }
    }
    stand
}

/// The folder a command's candidate runs in, where `path` is named as
/// `survey::named` names one, its mark after the folder's own name:
/// none for a path with no such mark. An entry whose own name holds
/// the mark reads as one too, so it is asked only of a command's
/// candidate (`Taken`, and a clear asked of a folder).
pub(crate) fn unnamed(path: &Path) -> Option<PathBuf> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let bytes = path.as_os_str().as_bytes();
    let name = bytes.iter().rposition(|byte| *byte == b'/')?;
    let mark = bytes[name..].iter().rposition(|byte| *byte == b'#')?;
    let folder = bytes[..name + mark].to_vec();
    Some(PathBuf::from(std::ffi::OsString::from_vec(folder)))
}

/// Where `path` lies with every link above it resolved, the path
/// itself often gone: by the nearest folder above it that is there.
fn resolved(path: &Path) -> PathBuf {
    for above in path.ancestors() {
        if let Ok(real) = std::fs::canonicalize(above) {
            // What is left below it is of no folder there to resolve.
            let below = path.strip_prefix(above).unwrap_or(Path::new(""));
            return real.join(below);
        }
    }
    path.to_owned()
}

/// Where the name a clear took lay: its folder with every link above
/// it resolved, and the name as it stood. A clear is noted as its pass
/// ends, and by then the name may be made again as a link to another
/// place, which the clear took nothing from.
fn lain(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) => resolved(folder).join(name),
        _ => resolved(path),
    }
}

/// Lets go of each clear a day or more before `now`, which no walk
/// that still rests is older than.
pub fn forget(clears: &mut Clears, now: f64) {
    clears.retain(|_, at| now - *at < RESTS);
}

/// Whether a clear took from `place` at `since` or after, by the
/// `clears` kept: one of a path within it, or of one holding it.
#[must_use]
pub fn cleared(clears: &Clears, place: &Path, since: f64) -> bool {
    clears
        .iter()
        .any(|(path, at)| *at >= since && (path.starts_with(place) || place.starts_with(path)))
}

/// The `SAID` costliest of `walks` that the journal names, by what
/// each read and then by how long it took, costliest first: a walk
/// whose reads can't be told comes after every one whose can.
#[must_use]
pub fn costliest(mut walks: Vec<(PathBuf, LastWalk)>) -> Vec<(PathBuf, LastWalk)> {
    walks.retain(|(_, walk)| walk.said());
    walks.sort_by(|(_, one), (_, other)| {
        (other.read, other.seconds)
            .partial_cmp(&(one.read, one.seconds))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    walks.truncate(SAID);
    walks
}

#[cfg(test)]
mod tests {
    use super::{
        COSTLY, LastWalk, SAID, SLOW, Unkept, costliest, keeps, left_short, short, unopened,
    };
    use crate::anchor::{Counted, Dir};
    use crate::holders::{Asking, Clears, Kind, Owner, Place, RESTS, Sized, measure};
    use crate::subvolume::Stamp;
    use std::ffi::OsStr;
    use std::io::{Error, ErrorKind};
    use std::path::PathBuf;

    #[test]
    fn a_walk_a_fault_left_short_or_unsized_says_what_it_left_out_and_why() {
        let mut counted = Counted::default();
        assert_eq!(short(&Ok(7), &counted), None, "a place sized whole");
        let interrupted = || Error::from_raw_os_error(libc::EINTR);
        let unlisted = short(&Err(interrupted()), &counted).unwrap_or_default();
        assert!(
            unlisted.starts_with("its own folder wouldn't list: ")
                && unlisted.contains("os error 4"),
            "a place that wouldn't list doesn't say what its call answered: {unlisted}"
        );
        counted.miss(OsStr::new("Caches"), &interrupted());
        let one = short(&Ok(7), &counted).unwrap_or_default();
        assert!(
            one.starts_with("it left out \"Caches\": ") && one.contains("os error 4"),
            "a size short by a folder doesn't name it and what its call answered: {one}"
        );
        counted.miss(OsStr::new("Logs"), &Error::from_raw_os_error(libc::EIO));
        let two = short(&Ok(7), &counted).unwrap_or_default();
        assert!(
            two.starts_with("it left out 2 names, the first \"Caches\": "),
            "a size short by two folders doesn't count them and name the first: {two}"
        );
        assert_eq!(
            left_short(&[]),
            None,
            "a measure that sized each place whole"
        );
        let mut places = vec![
            (PathBuf::from("/home/a/Lib\nrary"), unlisted),
            (PathBuf::from("/home/a/src"), two),
        ];
        let line = left_short(&places).unwrap_or_default();
        let first = "whole: \"/home/a/Lib\\nrary\": its own folder wouldn't list: ";
        assert!(
            line.contains("couldn't size 2 of its places whole")
                && line.contains(first)
                && line.contains("os error 4")
                && line.contains("; \"/home/a/src\": it left out 2 names")
                && !line.contains('\n')
                && !line.contains("more"),
            "the log's line doesn't count the places and say each, on its line, \
             with why: {line:?}"
        );
        // Past a few, the rest are counted: a line names what is worth
        // reading first, in the order the places were measured.
        for late in ["third", "fourth", "fifth"] {
            places.push((PathBuf::from(late), "it wouldn't open".to_owned()));
        }
        let line = left_short(&places).unwrap_or_default();
        assert!(
            line.contains("couldn't size 5 of its places whole")
                && line.contains("\"third\": it wouldn't open; and 2 more")
                && !line.contains("fourth"),
            "the log's line doesn't name the first few and count the rest: {line:?}"
        );
        // A place gone since it was named, or since it was opened, holds
        // nothing, and one this account may not read is left out by every
        // walk: neither is a fault to say.
        for quiet in [ErrorKind::NotFound, ErrorKind::PermissionDenied] {
            assert_eq!(
                (short(&Err(quiet.into()), &counted), unopened(&quiet.into())),
                (None, None),
                "a place gone or refused is said as a fault: {quiet:?}"
            );
        }
        let closed = unopened(&interrupted()).unwrap_or_default();
        assert!(
            closed.starts_with("it wouldn't open: ") && closed.contains("os error 4"),
            "a place whose open a fault failed doesn't say what the call answered: {closed}"
        );
    }

    #[test]
    fn the_costliest_walks_go_by_reads_then_seconds_and_cheap_ones_are_left_unnamed() {
        let walk = |name: &str, read: Option<u64>, seconds: f64| {
            let walk = LastWalk {
                at: 0.0,
                bytes: 0,
                seconds,
                read,
                unkept: None,
                folder: None,
            };
            (PathBuf::from(name), walk)
        };
        let named = |walks: Vec<(PathBuf, LastWalk)>| -> Vec<String> {
            let said = costliest(walks).into_iter();
            said.map(|(path, _)| path.display().to_string()).collect()
        };
        // Told reads first, the more the sooner, then the longer; a walk
        // whose reads are untold after them, and only once it is slow.
        let walks = vec![
            walk("untold and slow", None, 90.0),
            walk("cheap", Some(COSTLY - 1), 600.0),
            walk("costly and short", Some(COSTLY), 1.0),
            walk("costly and long", Some(COSTLY), 2.0),
            walk("untold and quick", None, SLOW - 0.5),
            walk("costliest", Some(2 * COSTLY), 0.1),
        ];
        assert_eq!(
            named(walks),
            ["costliest", "costly and long", "costly and short"],
            "the {SAID} costliest, a longer walk of two that read as much first"
        );
        // As on a Mac, where no reads are told: by how long each took.
        let untold = vec![
            walk("slow", None, SLOW),
            walk("quick", None, SLOW - 0.1),
            walk("slowest", None, 60.0),
        ];
        assert_eq!(named(untold), ["slowest", "slow"], "by seconds alone");
    }

    #[test]
    fn a_size_a_fault_cut_into_is_kept_by_no_stamp() {
        let stamp = Stamp {
            id: 258,
            transaction: 40,
            seconds: 1_796_688_000,
            nanos: 0,
        };
        let mut whole = Counted::default();
        assert_eq!(
            keeps(Ok(stamp), &Ok(7), &whole),
            Ok((stamp, 7)),
            "a size that left nothing out, by the stamp told"
        );
        for why in [Unkept::Unstamped, Unkept::Unsettled] {
            assert_eq!(
                keeps(Err(why), &Ok(7), &whole),
                Err(why),
                "no stamp to go by"
            );
        }
        let failed = Err(Error::from_raw_os_error(libc::EIO));
        assert_eq!(
            keeps(Ok(stamp), &failed, &whole),
            Err(Unkept::Failed),
            "the walk failed"
        );
        whole.miss(
            std::ffi::OsStr::new("target"),
            &Error::from_raw_os_error(libc::EIO),
        );
        assert_eq!(
            keeps(Ok(stamp), &Ok(7), &whole),
            Err(Unkept::Missed),
            "short of what a failed read hid, it would be taken again at this stamp"
        );
        assert_eq!(
            keeps(Err(Unkept::Unstamped), &Ok(7), &whole),
            Err(Unkept::Missed),
            "a fault is said before a stamp untold: it is the one to mend"
        );
    }

    // Through `measure`, as only the crate may note what a walk left
    // out: an interrupted call beneath a place, as a Mac's answered on
    // 10 December, leaves the place its size, short by that folder.
    #[test]
    fn a_place_short_by_a_folder_keeps_its_size_and_the_ledger_keeps_it_apart() {
        let dir = tempfile::tempdir().unwrap();
        let path = std::fs::canonicalize(dir.path()).unwrap();
        let owner = Owner {
            kind: Kind::Other,
            name: "src".to_owned(),
        };
        let place = Place {
            path: path.clone(),
            owner,
        };
        let stamp = Stamp {
            id: 258,
            transaction: 40,
            seconds: 1_796_688_000,
            nanos: 0,
        };
        let size = |_: &Dir, counted: &mut Counted, _: &dyn Fn() -> bool| {
            counted.miss(OsStr::new("Caches"), &Error::from_raw_os_error(libc::EINTR));
            Ok(7)
        };
        let asking = Asking {
            now: 0.0,
            stamp: &|_, _| Ok(stamp),
            stop: &|| false,
            size: &size,
            read: &|| None,
            cleared: &Clears::new(),
            rest: Some(RESTS),
        };
        let mut kept = Sized::default();
        let measured = measure(vec![place.clone()], &mut kept, &asking)
            .expect("a fault beneath a place cut the measure short");
        assert_eq!(
            measured.sized,
            [(place, 7)],
            "a place short by a folder isn't said at what its walk counted"
        );
        assert!(
            matches!(measured.short.as_slice(), [(short, why)]
                if *short == path && why.starts_with("it left out \"Caches\": ")),
            "a place short by a folder isn't said so, its folder named: {:?}",
            measured.short
        );
        measured.record(&path, 0.0).unwrap();
        let entries = crate::ledger::load(&path);
        assert!(
            entries.len() == 1 && entries[0].sizes.is_empty(),
            "the ledger keeps a size short by a folder among the whole: {entries:?}"
        );
        assert_eq!(
            entries[0].short.get(&path),
            Some(&7),
            "the ledger keeps no size short by a folder apart, for a guard started again to say"
        );
        assert_eq!(
            (kept.places.get(&path), kept.walks[&path].unkept),
            (None, Some(Unkept::Missed)),
            "a size short by a folder is kept by the stamp told, to be spared at"
        );
    }
}
