//! Gives back the page cache that ended work leaves in a cgroup under the
//! ceiling's slice, once the slice comes near its ceiling.
//!
//! Long because its cases, more than half of it, stay beside the giver's
//! private looks, which they drive one by one.
//!
//! A cgroup keeps the cache its work read after the work ends, charged
//! against the slice's ceiling for as long as the cgroup stays. On 5
//! December one quest's work slice under jobs.slice held 5.18 GB with no
//! process in it, 4.90 GB of it inactive cache from git over the trees of
//! a heavy checkout, while jobs.slice sat at 9.92 GB of its 11.84 GB
//! ceiling and had waited on memory 1.6% of the last five minutes. Given
//! back, it left 49 MB.
//!
//! Reclaim at the ceiling doesn't take the oldest cache first across the
//! slice: mm/vmscan.c's `shrink_node_memcgs` walks every cgroup under it
//! and scans each by its size (`get_nr_to_scan` under the multi-generation
//! LRU, `get_scan_count` under the kernel's older two lists), a page's age
//! being kept per cgroup under either. So cache nothing will read again is
//! taken only as fast as the live jobs' working sets beside it, and a slice
//! full of it pushes live work into reclaim. A cgroup that's removed is
//! scraped first, whole, but a slice left loaded, as a quest's work slice
//! is between its jobs, never is.
//!
//! So each look walks every cgroup under the slice, at every depth. A
//! cgroup's idle clock starts when a look first finds nothing running in
//! it (`populated 0` in its `cgroup.events`), and starts again whenever a
//! look finds its `cpu.stat` `usage_usec` moved or its directory a new one
//! under the old name. The processor time counts everything that ran in or
//! under it, so a command that started and ended between two looks is seen
//! at the next; on a machine watched, a scope that came and went between
//! two reads moved its slice's figure, and an idle slice's stayed the same.
//! A command
//! too short to be given a scope of its own runs in jobs.service and never
//! enters a quest's slice, so it isn't seen: a quest that runs only such
//! commands for ten minutes reads as idle, and gives up the cache its
//! longer commands left, which the short ones may have been reading.
//!
//! Once the slice is within a step of the ceiling's own fill (src/ceiling.rs's
//! `filled`), the highest cgroup of each branch idle for [`IDLE_FOR`] is
//! asked through its `memory.reclaim` for file pages alone
//! (`swappiness=0`), as many as its inactive cache or its file pages
//! nothing maps, whichever is fewer, the largest first, until the slice
//! is short of that again; one with no more than [`WORTH`] to ask for
//! isn't asked. A quest between two of its
//! commands is idle seconds or minutes, so it keeps its cache for its next
//! command. Acting a step before the ceiling would rise means the giver
//! has its look before the ceiling, which looks every second, hands jobs
//! more for cache nobody has read in ten minutes, unless jobs fills that
//! step inside one look. The slice and each cgroup are read again before
//! each ask, since an ask can take a second. A cgroup asked isn't asked
//! again for [`AGAIN`], whatever it kept, nor is anything under it, so
//! cache still being written back at an ask is taken at a later one, and
//! memory reclaim can't take isn't asked for every look. One above it
//! that comes due is asked at once, for what it holds then less what those
//! under it asked lately kept, inactive and unmapped each, so what a child
//! kept isn't asked again through its parents inside AGAIN, nor is
//! memory.reclaim, which goes on to mapped pages when it falls short, sent
//! after it. What a child kept is its inactive cache as it reads then,
//! pages aged since being what it kept, and its unmapped file pages no
//! more than just after its ask, so pages unmapped since, never asked, may
//! be asked through the parent where the rest of it holds inactive pages
//! enough. Once it's removed or made anew, or can't be read, it's what it
//! read after its ask alone, or, when that couldn't be read either, what
//! it held before, each figure of that no more than its memory before
//! less the ask when the kernel said that was met, since memory.reclaim
//! counts only pages it took from the cgroup: all it can have kept.
//! After an ask met in part its parent is then cut by what it gave back
//! as well, a cost taken for a cgroup gone with its ask, as rare as that
//! is. A removed
//! cgroup's pages stay counted in its parent until reclaim, which scrapes
//! a removed cgroup first, takes them, so the parent may then be asked for
//! less than it could give until the child's entry lapses; its line, when
//! it's asked, says how much less, and one left too little for it is
//! unsaid. A child whose ask the kernel refused takes nothing off, none of
//! its pages having been tried.
//! The children are read before the parent, so reclaim taking from them
//! between the reads makes the parent's ask smaller, never larger, which
//! no case shows, the stand-ins changing only between looks. Held back
//! instead, a parent would shadow siblings never asked, and siblings
//! asked in turn could hold it back for good, with the cache charged to
//! it alone.
//!
//! What's mapped is left out because nothing runs in an ended cgroup, so
//! its mapped pages are mapped by work elsewhere, and a reclaim aimed at
//! the cgroup alone doesn't count that work's use of them (mm/rmap.c's
//! `invalid_folio_referenced_vma` skips references from other cgroups);
//! the kernel still chooses which pages go.
//!
//! A cgroup's inactive cache, above and below, is what its `memory.stat`
//! counts on the inactive list where the kernel ranks pages by the
//! multi-generation LRU, and on the active list as well where it ranks
//! them by its older two lists, under which cache read twice stays on the
//! active list however long ago. `src/lists.rs` says why; which the kernel
//! ranks by is read as the sorter starts and said then, and read again at
//! each look, so a kernel turned to the other ranking is counted by it
//! from that look on; and a line that names the figure calls it «inactive
//! cache» under the one and «cache on either list» under the other.
//!
//! It runs wherever the sorter is given `--ceiling`. It writes no state, so
//! to turn it off alone its one call, `leftovers::watch` in main.rs's
//! `run`, is taken out, and a sorter started again waits its ten minutes
//! before any ask.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::lists::{Followed, Lists, stat_of};
use crate::{ceiling, door, whose};

const MIB: u64 = 1 << 20;

/// How long a cgroup must have had nothing run in it to be asked: longer
/// than a session takes between two commands, so only work that has ended
/// gives its cache back.
pub const IDLE_FOR: Duration = Duration::from_mins(10);

/// How long a cgroup asked waits before it may be asked again.
pub const AGAIN: Duration = Duration::from_mins(10);

// What runs under a cgroup after it's asked restarts its clock, so it
// comes due no sooner than the ask's entry lapses, and one made anew under
// an asked one's name can't be due before then either: shorter, either
// would sit unasked and unsaid for what's left of AGAIN. It's also why a
// child read when its parent comes due holds what it kept, less what
// reclaim took since, or more inactive as its pages age, or more unmapped
// as work elsewhere unmaps them, and nothing new:
// work run in it since would have started its parent's clock again.
const _: () = assert!(
    IDLE_FOR.as_nanos() >= AGAIN.as_nanos(),
    "IDLE_FOR is shorter than AGAIN, so what's under an asked cgroup can wait unsaid"
);

/// The least an ended cgroup must have to ask for to be asked: less isn't
/// worth a reclaim's walk.
pub const WORTH: u64 = 64 * MIB;

/// How often the slice is looked at.
pub const EVERY: Duration = Duration::from_secs(10);

/// What a cgroup is asked to give back: its path and how many bytes.
pub type Ask = Box<dyn FnMut(&Path, u64) -> io::Result<()> + Send>;

/// The kernel's own ask: `bytes` of the cgroup's file pages, through its
/// `memory.reclaim`. It answers an ask it couldn't meet whole with
/// `EAGAIN`, having given what it could, and one it doesn't take with
/// `EINVAL`.
pub fn ask_the_kernel(cgroup: &Path, bytes: u64) -> io::Result<()> {
    fs::write(
        cgroup.join("memory.reclaim"),
        format!("{bytes} swappiness=0"),
    )
}

/// Whether `events`, a cgroup's `cgroup.events`, says nothing runs in it
/// or under it.
pub fn ended(events: &str) -> bool {
    events.lines().any(|line| line.trim() == "populated 0")
}

/// Whether a slice holding `current` under a ceiling of `high`, on a
/// machine of `total`, is within a step of the ceiling's fill, where the
/// giver acts so that it acts before the ceiling rises. With no ceiling it
/// never is.
pub fn near(current: u64, high: u64, total: u64) -> bool {
    high != u64::MAX && ceiling::filled(current.saturating_add(ceiling::step(total)), high, total)
}

/// The processor time a cgroup and those under it have used, from `stat`,
/// its `cpu.stat`, which the kernel keeps whether or not the cpu
/// controller is on.
pub fn used(stat: &str) -> Option<u64> {
    stat.lines()
        .find_map(|line| line.strip_prefix("usage_usec "))
        .and_then(|micros| micros.trim().parse().ok())
}

/// `due`, cgroups and what each is to be asked for, largest first, by path
/// where two are asked the same.
pub fn largest_first(mut due: Vec<(PathBuf, u64)>) -> Vec<(PathBuf, u64)> {
    due.sort_by(|one, other| other.1.cmp(&one.1).then_with(|| one.0.cmp(&other.0)));
    due
}

/// A figure from the file at `path`, or why there's none.
fn figure(path: &Path) -> Result<u64, String> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    text.trim()
        .parse()
        .map_err(|_| format!("it says {:?}", text.trim()))
}

/// What a cgroup holds that may be asked for: its inactive cache, which
/// under the kernel's older lists is its cache on either list
/// (`src/lists.rs`), and its file pages nothing maps.
#[derive(Clone, Copy, Default)]
struct Cold {
    inactive: u64,
    unmapped: u64,
}

impl Cold {
    /// What to ask for: the fewer of the two.
    fn ask(self) -> u64 {
        self.inactive.min(self.unmapped)
    }

    /// These less `kept`, each figure on its own.
    fn less(self, kept: Cold) -> Cold {
        Cold {
            inactive: self.inactive.saturating_sub(kept.inactive),
            unmapped: self.unmapped.saturating_sub(kept.unmapped),
        }
    }

    /// These, with no more unmapped than `kept`: what a cgroup read now
    /// still holds of what it kept at its ask.
    fn of(self, kept: Cold) -> Cold {
        Cold {
            inactive: self.inactive,
            unmapped: self.unmapped.min(kept.unmapped),
        }
    }

    /// These, neither more than `most`.
    fn at_most(self, most: u64) -> Cold {
        Cold {
            inactive: self.inactive.min(most),
            unmapped: self.unmapped.min(most),
        }
    }

    /// These and `more`, each figure on its own.
    fn and(self, more: Cold) -> Cold {
        Cold {
            inactive: self.inactive.saturating_add(more.inactive),
            unmapped: self.unmapped.saturating_add(more.unmapped),
        }
    }
}

/// What the cgroup at `cgroup` holds that may be asked for, from its
/// `memory.stat`, on a kernel that ranks pages by `lists`; none when it
/// has no memory controller of its own, its pages being its parent's, or
/// why it can't be read.
fn cold(cgroup: &Path, lists: Lists) -> Result<Option<Cold>, String> {
    // No memory.stat is a cgroup without the memory controller, whose
    // pages its parent holds, so it has nothing of its own to give.
    let stat = match fs::read_to_string(cgroup.join("memory.stat")) {
        Ok(stat) => stat,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let inactive = lists.cache(&stat)?;
    let file = stat_of(&stat, "file")?;
    let mapped = stat_of(&stat, "file_mapped")?;
    Ok(Some(Cold {
        inactive,
        unmapped: file.saturating_sub(mapped),
    }))
}

/// What a look sees of one cgroup under the slice.
struct Seen {
    path: PathBuf,
    /// Its directory's inode, which one made again under the same name
    /// doesn't share.
    inode: u64,
    /// What [`used`] reads of it, or none when that can't be read.
    used: Option<u64>,
    ended: bool,
}

/// One cgroup's `cgroup.events` and, once its work has ended, its
/// `cpu.stat`, none when it went as it was read. One with work in it keeps
/// no idle clock, so what it used is never looked at: 170 scopes of
/// running work were each asked it every look.
fn state(cgroup: &Path) -> Option<(bool, Option<u64>)> {
    // A cgroup removed as it's read has nothing in it to ask.
    let events = fs::read_to_string(cgroup.join("cgroup.events")).ok()?;
    if !ended(&events) {
        return Some((false, None));
    }
    // A cgroup whose processor time can't be read can't be shown idle, so
    // its clock never starts.
    let used = fs::read_to_string(cgroup.join("cpu.stat"))
        .ok()
        .as_deref()
        .and_then(used);
    Some((true, used))
}

/// Every cgroup under `slice`, at every depth.
fn walk(slice: &Path) -> Vec<Seen> {
    let mut found = Vec::new();
    let mut looking = vec![slice.to_path_buf()];
    while let Some(folder) = looking.pop() {
        // A cgroup removed as it's read holds nothing to give back.
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            // The listing says which entries are directories with no call
            // of its own, so only a cgroup's own directory is looked up.
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            // Its metadata doesn't follow a link, and cgroupfs holds none;
            // one gone as it's read is passed over.
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let path = entry.path();
            let Some((ended, used)) = state(&path) else {
                continue;
            };
            // A directory of two links holds no directory, its own name
            // and its `.` being both, so a cgroup with none under it isn't
            // listed: on 18 December each of 170 scopes of work, none
            // holding another, was opened and listed every look. A file
            // system that counts otherwise has every directory listed.
            if meta.nlink() != 2 {
                looking.push(path.clone());
            }
            found.push(Seen {
                path,
                inode: meta.ino(),
                used,
                ended,
            });
        }
    }
    found
}

/// When a cgroup was asked, whether it was or was only held off as if,
/// or refused, its directory's inode, and what it held that may be asked
/// for just after, or, when that couldn't be read, before, each figure of
/// that no more than its memory before less a met ask.
struct Asked {
    at: Instant,
    given: bool,
    inode: u64,
    kept: Cold,
}

/// What a cgroup is to be asked for, how much fewer that is for what's
/// under it, and what it holds that may be asked for.
struct Unasked {
    ask: u64,
    fewer: u64,
    held: Cold,
}

/// How long one cgroup has stayed ended with nothing run in it.
struct Idle {
    inode: u64,
    used: u64,
    since: Instant,
}

/// Looks at the slice and asks back ended work's cache.
pub struct Giver {
    slice: PathBuf,
    total: u64,
    ask: Ask,
    /// Each cgroup seen ended, while it stays so unchanged.
    idle: HashMap<PathBuf, Idle>,
    /// When each cgroup was last asked, or held off as if it were, until
    /// [`AGAIN`] has passed, gone or not, since a gone one's pages stay
    /// counted in its parent. One made anew under an asked one's name keeps
    /// its entry, which holds nothing back while [`IDLE_FOR`] is no shorter
    /// than [`AGAIN`].
    asked: HashMap<PathBuf, Asked>,
    /// Whether the slice's use or ceiling couldn't be read at the last look,
    /// so that's said once rather than every look.
    blind: bool,
    /// The lists the kernel ranks pages by, which say what a cgroup counts
    /// as inactive: the generations until it is told other.
    lists: Lists,
}

impl Giver {
    /// A giver for the slice at `slice`, on a machine of `total`, asking
    /// through `ask`.
    pub fn new(slice: &Path, total: u64, ask: Ask) -> Giver {
        Giver {
            slice: slice.to_path_buf(),
            total,
            ask,
            idle: HashMap::new(),
            asked: HashMap::new(),
            blind: false,
            lists: Lists::Generations,
        }
    }

    /// The same, counting a cgroup's cache as a kernel that ranks pages by
    /// `lists` does (`src/lists.rs`).
    pub fn counting(mut self, lists: Lists) -> Giver {
        self.lists = lists;
        self
    }

    /// What the slice holds and its ceiling, saying once into `said` when
    /// they can't be read, and once when they can again.
    fn fill(&mut self, said: &mut Vec<String>) -> Option<(u64, u64)> {
        let read = figure(&self.slice.join("memory.current")).and_then(|current| {
            let high = fs::read_to_string(self.slice.join("memory.high"))
                .map_err(|error| error.to_string())?;
            let high = ceiling::high(&high).ok_or_else(|| format!("its ceiling says {high:?}"))?;
            Ok((current, high))
        });
        match read {
            Ok(fill) => {
                if self.blind {
                    said.push(format!(
                        "Can read what {} holds again, so ended work's cache can be given back.",
                        self.slice.display()
                    ));
                }
                self.blind = false;
                Some(fill)
            }
            Err(why) => {
                if !self.blind {
                    said.push(format!(
                        "Can't read what {} holds or its ceiling, so no ended work's cache is \
                         given back: {why}",
                        self.slice.display()
                    ));
                }
                self.blind = true;
                None
            }
        }
    }

    /// Notes what a look at `now` saw: each ended cgroup keeps its idle
    /// clock while nothing ran in it and it's the same directory, and one
    /// asked is forgotten after [`AGAIN`].
    fn note(&mut self, seen: &[Seen], now: Instant) {
        self.asked
            .retain(|_, asked| now.saturating_duration_since(asked.at) < AGAIN);
        let mut idle = HashMap::new();
        for cgroup in seen.iter().filter(|cgroup| cgroup.ended) {
            let Some(used) = cgroup.used else {
                continue;
            };
            let since = match self.idle.get(&cgroup.path) {
                Some(was) if was.inode == cgroup.inode && was.used == used => was.since,
                _ => now,
            };
            idle.insert(
                cgroup.path.clone(),
                Idle {
                    inode: cgroup.inode,
                    used,
                    since,
                },
            );
        }
        self.idle = idle;
    }

    /// The highest cgroup of each branch idle [`IDLE_FOR`] at `now`, since
    /// one asked gives back what those under it hold, by path. One asked
    /// lately isn't due, nor is one under it.
    fn due(&self, now: Instant) -> Vec<PathBuf> {
        let idle: HashSet<&Path> = self
            .idle
            .iter()
            .filter(|(_, idle)| now.saturating_duration_since(idle.since) >= IDLE_FOR)
            .map(|(cgroup, _)| cgroup.as_path())
            .collect();
        let mut due = Vec::new();
        for &cgroup in &idle {
            if self.asked.contains_key(cgroup) {
                continue;
            }
            let shadowed = cgroup
                .ancestors()
                .skip(1)
                .take_while(|above| *above != self.slice)
                .any(|above| idle.contains(above) || self.asked.contains_key(above));
            if !shadowed {
                due.push(cgroup.to_path_buf());
            }
        }
        // By path, so the order the sort by size is handed is the same
        // every look.
        due.sort();
        due
    }

    /// What to ask `cgroup` for, and how much fewer that is for what's
    /// under it: what [`cold`] says of it, less what each highest cgroup
    /// under it asked lately kept, each figure on its own, since a parent's
    /// figures count what its children kept, and those were asked for
    /// already. What one kept is what it reads now, its unmapped no more
    /// than just after its ask, or what it read then alone once it's gone,
    /// made anew or unreadable. One held off unasked, or whose ask was
    /// refused, takes nothing off. Those under it are read first, so what
    /// reclaim takes from them between the reads makes the ask smaller,
    /// not larger.
    fn unasked(&self, cgroup: &Path) -> Result<Option<Unasked>, String> {
        let given = |under: &Path| self.asked.get(under).is_some_and(|asked| asked.given);
        let kept = self
            .asked
            .iter()
            .filter(|(under, asked)| {
                asked.given
                    && under.starts_with(cgroup)
                    && under.as_path() != cgroup
                    && !under
                        .ancestors()
                        .skip(1)
                        .take_while(|above| *above != cgroup)
                        .any(&given)
            })
            .map(|(under, asked)| {
                let same = fs::metadata(under).is_ok_and(|meta| meta.ino() == asked.inode);
                if let Some(Ok(Some(now))) = same.then(|| cold(under, self.lists)) {
                    now.of(asked.kept)
                } else {
                    asked.kept
                }
            })
            .fold(Cold::default(), Cold::and);
        let Some(held) = cold(cgroup, self.lists)? else {
            return Ok(None);
        };
        let ask = held.less(kept).ask();
        Ok(Some(Unasked {
            ask,
            fewer: held.ask().saturating_sub(ask),
            held,
        }))
    }

    /// Looks once at `now`, and asks each cgroup idle for [`IDLE_FOR`] for
    /// its inactive cache while the slice is near its ceiling, saying what
    /// each gave back.
    pub fn step(&mut self, now: Instant) -> Vec<String> {
        let mut said = Vec::new();
        // Every look walks the slice, near its ceiling or not, so how long
        // each cgroup has been idle is known once it comes near.
        let seen = walk(&self.slice);
        self.note(&seen, now);
        let Some((current, high)) = self.fill(&mut said) else {
            return said;
        };
        if !near(current, high, self.total) {
            return said;
        }
        let mut due = Vec::new();
        for cgroup in self.due(now) {
            match self.unasked(&cgroup) {
                Ok(Some(unasked)) if unasked.ask > WORTH => due.push((cgroup, unasked.ask)),
                // Too little to be worth a walk, or nothing of its own.
                Ok(_) => {}
                // Read again before it's asked, which says why.
                Err(_) => due.push((cgroup, u64::MAX)),
            }
        }
        for (cgroup, _) in largest_first(due) {
            if !self.give(&cgroup, now, &mut said) {
                break;
            }
        }
        said
    }

    /// Asks `cgroup` at `now` for its inactive cache, having read the slice
    /// and the cgroup again, and says into `said` what came of it. False
    /// once the slice is short or can't be read, so no more are asked.
    fn give(&mut self, cgroup: &Path, now: Instant, said: &mut Vec<String>) -> bool {
        let Some((current, high)) = self.fill(said) else {
            return false;
        };
        if !near(current, high, self.total) {
            return false;
        }
        let name = whose::quoted(
            &cgroup
                .strip_prefix(&self.slice)
                .unwrap_or(cgroup)
                .display()
                .to_string(),
        );
        let Some((was, inode)) = self.idle.get(cgroup).map(|idle| (idle.used, idle.inode)) else {
            return true;
        };
        // A job started since the walk keeps its cgroup's cache, and one
        // gone has none: either way it isn't asked.
        let Some((ended, used)) = state(cgroup) else {
            self.idle.remove(cgroup);
            said.push(format!("{name} went before it was asked for its cache."));
            return true;
        };
        if !ended || used != Some(was) {
            self.idle.remove(cgroup);
            said.push(format!("{name} runs work again, so its cache stays."));
            return true;
        }
        let read = self.unasked(cgroup).and_then(|unasked| {
            figure(&cgroup.join("memory.current")).map(|before| (unasked, before))
        });
        let (unasked, before) = match read {
            Ok((Some(unasked), before)) if unasked.ask > WORTH => (unasked, before),
            Ok(_) => return true,
            Err(why) => {
                // Held off as if asked, so this is said once in AGAIN.
                self.asked.insert(
                    cgroup.to_path_buf(),
                    Asked {
                        at: now,
                        given: false,
                        inode,
                        kept: Cold::default(),
                    },
                );
                said.push(format!(
                    "Can't read what {name} holds, so it isn't asked: {why}"
                ));
                return true;
            }
        };
        let inactive = unasked.ask;
        let asked = (self.ask)(cgroup, inactive);
        // A refused ask tried none of its pages, so it takes nothing off
        // what's above it, and one that can't be read after kept no more
        // than it held before, nor, met, more than its memory less the
        // ask: memory.reclaim counts only pages it uncharged from the
        // cgroup, never slab, which it counts for the whole machine alone.
        // An ask met in part, said as WouldBlock, was given.
        let most = asked
            .as_ref()
            .map_or(u64::MAX, |()| before.saturating_sub(inactive));
        let kept = cold(cgroup, self.lists)
            .ok()
            .flatten()
            .unwrap_or(unasked.held.at_most(most));
        self.asked.insert(
            cgroup.to_path_buf(),
            Asked {
                at: now,
                given: !matches!(&asked, Err(error) if error.kind() != io::ErrorKind::WouldBlock),
                inode,
                kept,
            },
        );
        let (name, of_ask) = cut(name, inactive, unasked.fewer);
        let Ok(after) = figure(&cgroup.join("memory.current")) else {
            said.push(went(&name, before, inactive, &asked, kept, self.lists));
            return true;
        };
        let given = before.saturating_sub(after) / MIB;
        let fill = format!(
            "with the slice at {} MiB of its {} MiB ceiling",
            current / MIB,
            high / MIB
        );
        said.push(match asked {
            Ok(()) => format!(
                "Gave back {given} MiB of cache ended work left in {name}{of_ask}, keeping {} MiB, \
                 {fill}.",
                after / MIB
            ),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => format!(
                "Gave back {given} MiB of cache ended work left in {name}, less than the {} MiB \
                 asked, keeping {} MiB, {fill}.",
                inactive / MIB,
                after / MIB
            ),
            Err(error) => format!(
                "{name} was asked for its {} MiB of {}, {fill}, and the kernel refused: {error}",
                inactive / MIB,
                self.lists.called()
            ),
        });
        true
    }
}

/// What's said of `name`, holding `before` and gone as it was asked for
/// `ask` and answered `asked`, and, given, the most it can have `kept`,
/// which is what comes off its parent's ask, so a parent's cut can be read
/// against it however that figure was got; a refused one takes nothing
/// off. Its cache is called as `lists` has it counted.
fn went(
    name: &str,
    before: u64,
    ask: u64,
    asked: &io::Result<()>,
    kept: Cold,
    lists: Lists,
) -> String {
    let went = format!(
        "{name}, holding {} MiB, went as it was asked for its {} MiB of {}",
        before / MIB,
        ask / MIB,
        lists.called()
    );
    let kept = format!(
        "keeping no more than {} MiB {} and {} MiB unmapped",
        kept.inactive / MIB,
        lists.listed(),
        kept.unmapped / MIB
    );
    match asked {
        Ok(()) => format!("{went}, which the kernel said it gave, {kept}."),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
            format!("{went}, which the kernel said it gave only in part, {kept}.")
        }
        Err(error) => format!("{went}, which the kernel refused: {error}"),
    }
}

/// `name`, saying how much fewer its ask of `ask` was for what those under
/// it held when last read, when that's any, so a parent's figures read
/// against theirs and a cut for pages reclaim has taken since shows; and
/// the ask, said beside a cut only on the line that doesn't otherwise
/// say it.
fn cut(name: String, ask: u64, fewer: u64) -> (String, String) {
    if fewer < MIB {
        return (name, String::new());
    }
    (
        format!(
            "{name} ({} MiB fewer asked for what those under it held when last read)",
            fewer / MIB
        ),
        format!(", of the {} MiB asked", ask / MIB),
    )
}

/// The giver the sorter runs for the slice at `slice`, on a machine of
/// `total`: one that asks the kernel itself, counting each cgroup's cache
/// as a kernel that ranks pages by `lists` does. It is made here, apart
/// from [`watch`], which never ends, so a case can hold that the lists
/// reach it.
fn asking_the_kernel(slice: &Path, total: u64, lists: Lists) -> Giver {
    Giver::new(slice, total, Box::new(ask_the_kernel)).counting(lists)
}

/// One look of [`watch`] at `now`: `giver`, which last counted cache by
/// `counted`, counts it by the lists `ranked` reads now and then takes
/// its step. The lines to say: a turn of the kernel's ranking no other
/// asker has said, then the step's own.
fn look(
    giver: Giver,
    counted: &mut Lists,
    ranked: &Followed,
    now: Instant,
) -> (Giver, Vec<String>) {
    let (turned, said) = ranked.turned(counted);
    let mut giver = match turned {
        Some(lists) => giver.counting(lists),
        None => giver,
    };
    let mut lines: Vec<String> = said.into_iter().collect();
    lines.extend(giver.step(now));
    (giver, lines)
}

/// Gives back ended work's cache under `slice` for as long as the program
/// runs, on a thread of its own, since an ask can take a second, counting
/// each cgroup's cache as a kernel that ranks pages by `lists` does, and
/// by what `ranked` reads at each look after.
pub fn watch(slice: &Path, lists: Lists, ranked: Followed) {
    // Without the machine's memory the ceiling's step is unknown, and
    // that's said.
    let Some(total) = fs::read_to_string("/proc/meminfo")
        .ok()
        .as_deref()
        .and_then(door::total)
    else {
        eprintln!("Can't read the machine's memory, so no ended work's cache is given back.");
        return;
    };
    eprintln!(
        "Giving back the cache of work ended {} min under {} once it nears its ceiling.",
        IDLE_FOR.as_secs() / 60,
        slice.display()
    );
    let mut giver = asking_the_kernel(slice, total, lists);
    thread::spawn(move || {
        let mut counted = lists;
        loop {
            let (stepped, lines) = look(giver, &mut counted, &ranked, Instant::now());
            giver = stepped;
            for line in lines {
                eprintln!("{line}");
            }
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{OwnDir, own_dir};
    use std::sync::{Arc, Mutex};

    const GIB: u64 = 1 << 30;

    /// The machine the tests stand in for: 64 GiB, so the ceiling's step is
    /// 2 GiB, and a slice under a 12 GiB ceiling is near from 8 GiB.
    const TOTAL: u64 = 64 * GIB;

    /// A cgroup standing in at `path`, holding `held`, `cold` of it
    /// inactive cache, having used `used` µs, populated or not.
    fn cgroup(path: &Path, held: u64, cold: u64, used: u64, populated: bool) {
        fs::create_dir_all(path).expect("a stand-in cgroup can be made");
        fs::write(path.join("memory.current"), format!("{held}\n"))
            .expect("its use can be written");
        fs::write(
            path.join("memory.stat"),
            format!("anon 0\nfile {held}\nfile_mapped 0\ninactive_file {cold}\n"),
        )
        .expect("its stat can be written");
        ran(path, used, populated);
    }

    /// Says the cgroup at `path` has used `used` µs, and is populated or
    /// not.
    fn ran(path: &Path, used: u64, populated: bool) {
        fs::write(
            path.join("cgroup.events"),
            format!("populated {}\nfrozen 0\n", u8::from(populated)),
        )
        .expect("its events can be written");
        fs::write(
            path.join("cpu.stat"),
            format!("usage_usec {used}\nuser_usec {used}\nsystem_usec 0\n"),
        )
        .expect("its processor time can be written");
    }

    /// Writes the cgroup at `path` a memory.stat of `file`, `mapped` of it
    /// mapped, and `inactive` of it inactive cache.
    fn stat(path: &Path, file: u64, mapped: u64, inactive: u64) {
        fs::write(
            path.join("memory.stat"),
            format!("anon 0\nfile {file}\nfile_mapped {mapped}\ninactive_file {inactive}\n"),
        )
        .expect("its stat can be written");
    }

    /// A slice at `slice` holding `current` under a ceiling of `high`.
    fn slice(slice: &Path, current: u64, high: &str) {
        cgroup(slice, current, 0, 0, true);
        fs::write(slice.join("memory.high"), format!("{high}\n"))
            .expect("its ceiling can be written");
    }

    /// A jobs slice in a folder of the test's own, at 11 GiB of a 12 GiB
    /// ceiling.
    fn jobs(name: &str) -> (OwnDir, PathBuf) {
        let own = own_dir(&format!("leftovers-{name}"));
        let jobs = own.0.join("jobs.slice");
        slice(&jobs, 11 * GIB, &(12 * GIB).to_string());
        (own, jobs)
    }

    /// A quest's slice under `jobs`, ended, holding 5 GiB, 4 GiB of it
    /// inactive cache.
    fn quest(jobs: &Path) -> PathBuf {
        let quest = jobs.join("jobs-work-quest.slice");
        cgroup(&quest, 5 * GIB, 4 * GIB, 30, false);
        quest
    }

    /// When the working quest under a [`tier`] ends.
    const WORKING_ENDS: Duration = Duration::from_mins(5);

    /// A tier under `jobs` holding 9 GiB, 7 of it inactive: an ended quest,
    /// 5 GiB with 4 inactive, idle from the start, beside a working quest,
    /// 4 GiB with 3 inactive, which ends [`WORKING_ENDS`] in.
    fn tier(jobs: &Path) -> [PathBuf; 3] {
        let tier = jobs.join("jobs-work-tier.slice");
        let ended = tier.join("jobs-work-tier-ended.slice");
        let working = tier.join("jobs-work-tier-working.slice");
        cgroup(&tier, 9 * GIB, 7 * GIB, 100, true);
        cgroup(&ended, 5 * GIB, 4 * GIB, 30, false);
        cgroup(&working, 4 * GIB, 3 * GIB, 70, true);
        [tier, ended, working]
    }

    /// Looks with `giver` at a [`tier`] until it comes due: at the start;
    /// as its working quest ends; as its ended quest has been idle
    /// [`IDLE_FOR`], handing `then` what that look said; and as the tier
    /// has. When it began, and what the last look said.
    fn tier_comes_due(
        giver: &mut Giver,
        tier: &Path,
        then: impl FnOnce(Vec<String>),
    ) -> (Instant, Vec<String>) {
        let began = Instant::now();
        giver.step(began);
        ran(tier, 100, false);
        ran(&tier.join("jobs-work-tier-working.slice"), 70, false);
        giver.step(began + WORKING_ENDS);
        then(giver.step(began + IDLE_FOR));
        (began, giver.step(began + WORKING_ENDS + IDLE_FOR))
    }

    /// The line a tier's give-back of `given` MiB says, asked for `ask`
    /// MiB, `fewer` less than it holds, keeping `kept` MiB, with the slice
    /// at 11 GiB of 12.
    fn tier_gave(given: u64, ask: u64, fewer: u64, kept: u64) -> String {
        format!(
            "Gave back {given} MiB of cache ended work left in \"jobs-work-tier.slice\" ({fewer} \
             MiB fewer asked for what those under it held when last read), of the {ask} MiB \
             asked, keeping {kept} MiB, with the slice at 11264 MiB of its 12288 MiB ceiling."
        )
    }

    /// Holds that a [`tier`], under a jobs slice of its own named `name`,
    /// whose ended quest keeps 1 GiB inactive and 2 GiB of file pages of
    /// what it's asked for, which the tier still counts, the kernel saying
    /// the ask was met in part, then rewritten by `at_ask` as the ask ends,
    /// and is later changed by `change` (handed it and the test's folder),
    /// is asked for `ask`, `fewer` MiB less than it holds, keeping 3 GiB,
    /// and says so; `why` is what went wrong if not. Its folder, the giver
    /// and its asks, and when it began.
    fn the_tier_is_asked(
        name: &str,
        at_ask: fn(&Path),
        change: impl FnOnce(&Path, &Path),
        ask: u64,
        fewer: u64,
        why: &str,
    ) -> (OwnDir, Giver, Asks, Instant) {
        let (own, jobs) = jobs(name);
        let [tier, ended, _] = tier(&jobs);
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                cgroup(&e, 2 * GIB, GIB, 30, false);
                cgroup(&t, 6 * GIB, 4 * GIB, 100, false);
                at_ask(&e);
                return Err(io::Error::from(io::ErrorKind::WouldBlock));
            } else if asked_of == t.as_path() {
                cgroup(&t, 3 * GIB, GIB, 100, false);
            }
            Ok(())
        });
        let (first, folder) = (Arc::clone(&asked), own.0.clone());
        let (began, said) = tier_comes_due(&mut giver, &tier, move |_| {
            assert_eq!(
                asks(&first),
                vec![("jobs-work-tier-ended.slice".to_owned(), 4 * GIB)],
                "the quest idle IDLE_FOR wasn't asked alone while the tier was short of it"
            );
            change(&ended, &folder);
        });
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 4 * GIB),
                ("jobs-work-tier.slice".to_owned(), ask),
            ],
            "{why}"
        );
        assert_eq!(
            said,
            vec![tier_gave(3072, ask / MIB, fewer, 3072)],
            "the tier's line doesn't say how much fewer it was asked for"
        );
        (own, giver, asked, began)
    }

    /// The asks made, in order, by cgroup name and bytes.
    type Asks = Arc<Mutex<Vec<(String, u64)>>>;

    /// A giver over `jobs` whose asks are kept, and answered by `answer`,
    /// which may change the stand-in as the kernel would.
    fn giver(
        jobs: &Path,
        mut answer: impl FnMut(&Path, u64) -> io::Result<()> + Send + 'static,
    ) -> (Giver, Asks) {
        let asked: Asks = Arc::default();
        let kept = Arc::clone(&asked);
        let ask: Ask = Box::new(move |cgroup, bytes| {
            let name = cgroup.file_name().unwrap_or_default().to_string_lossy();
            kept.lock()
                .expect("the asks")
                .push((name.into_owned(), bytes));
            answer(cgroup, bytes)
        });
        (Giver::new(jobs, TOTAL, ask), asked)
    }

    /// What has been asked so far.
    fn asks(asked: &Asks) -> Vec<(String, u64)> {
        asked.lock().expect("the asks").clone()
    }

    /// The line a give-back of `given` MiB from `name`, keeping `kept`
    /// MiB, says with the slice at 11 GiB of 12.
    fn gave(given: u64, name: &str, kept: u64) -> String {
        format!(
            "Gave back {given} MiB of cache ended work left in \"{name}\", keeping {kept} MiB, \
             with the slice at 11264 MiB of its 12288 MiB ceiling."
        )
    }

    #[test]
    fn only_a_cgroup_with_nothing_running_has_ended() {
        assert!(
            ended("populated 0\nfrozen 0\n"),
            "populated 0 is a cgroup with nothing running"
        );
        assert!(
            !ended("populated 1\nfrozen 0\n"),
            "populated 1 is a cgroup with work running"
        );
    }

    #[test]
    fn the_slice_is_near_a_step_before_the_ceilings_fill() {
        assert!(
            near(8 * GIB, 12 * GIB, TOTAL),
            "8 GiB of 12 is two 2 GiB steps short, where the giver acts"
        );
        assert!(
            !near(8 * GIB - 1, 12 * GIB, TOTAL),
            "a byte short of 8 GiB of 12 is outside the giver's two steps"
        );
        assert!(
            !ceiling::filled(8 * GIB, 12 * GIB, TOTAL),
            "the ceiling would rise at 8 GiB of 12, before the giver had its look"
        );
        assert!(
            !near(u64::MAX, u64::MAX, TOTAL),
            "a slice with no ceiling is never near it, however full"
        );
    }

    #[test]
    fn processor_time_is_read_from_cpu_stat() {
        assert_eq!(
            used("usage_usec 1623756533148\nuser_usec 1\nsystem_usec 2\n"),
            Some(1_623_756_533_148),
            "usage_usec wasn't read"
        );
        assert_eq!(
            used("user_usec 1\n"),
            None,
            "a stat with no usage_usec was read as one"
        );
    }

    #[test]
    fn the_largest_is_first_whatever_order_they_came_in() {
        let order = largest_first(vec![
            (PathBuf::from("b"), 2),
            (PathBuf::from("c"), 9),
            (PathBuf::from("a"), 2),
            (PathBuf::from("d"), 5),
        ]);
        let names: Vec<String> = order
            .iter()
            .map(|(path, _)| path.display().to_string())
            .collect();
        assert_eq!(
            names,
            ["c", "d", "a", "b"],
            "not largest first, then by name"
        );
    }

    #[test]
    fn the_kernel_is_asked_for_file_pages_alone() {
        let own = own_dir("leftovers-kernel");
        ask_the_kernel(&own.0, 5 * GIB).expect("the stand-in takes the ask");
        assert_eq!(
            fs::read_to_string(own.0.join("memory.reclaim")).expect("the ask was written"),
            format!("{} swappiness=0", 5 * GIB),
            "the ask isn't the bytes and file pages alone"
        );
    }

    #[test]
    fn work_idle_long_enough_gives_back_its_inactive_cache_and_live_work_keeps_it() {
        let (_own, jobs) = jobs("gives");
        let work = jobs.join("jobs-work.slice");
        let ended = work.join("jobs-work-quest.slice");
        cgroup(&work, 10 * GIB, 0, 50, true);
        cgroup(&ended, 5 * GIB, 4 * GIB, 30, false);
        cgroup(&ended.join("run-1.scope"), 3 * GIB, 3 * GIB, 30, false);
        let other = work.join("jobs-work-other.slice");
        cgroup(&other, 4 * GIB, 4 * GIB, 20, true);
        cgroup(&work.join("jobs-work-small.slice"), WORTH, WORTH, 1, false);
        // The kernel gives all but 49 MiB back.
        let (mut giver, asked) = giver(&jobs, |cgroup, _| {
            fs::write(cgroup.join("memory.current"), format!("{}\n", 49 * MIB))
        });
        let began = Instant::now();
        assert!(
            giver.step(began).is_empty(),
            "a look at a cgroup just ended said something"
        );
        assert!(
            giver
                .step(began + IDLE_FOR.saturating_sub(Duration::from_secs(1)))
                .is_empty(),
            "a look a second short of IDLE_FOR said something"
        );
        assert!(
            asks(&asked).is_empty(),
            "a cgroup idle less than IDLE_FOR was asked"
        );
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 4 * GIB)],
            "only the ended quest's slice should be asked, for its inactive cache"
        );
        assert_eq!(
            said,
            vec![gave(
                5 * 1024 - 49,
                "jobs-work.slice/jobs-work-quest.slice",
                49
            )],
            "the line doesn't say what was given back"
        );
        giver.step(began + IDLE_FOR + EVERY);
        assert_eq!(
            asks(&asked).len(),
            1,
            "the quest just asked, or a cgroup under it, was asked again at the next look"
        );
    }

    #[test]
    fn a_parent_coming_due_is_asked_at_once_for_what_the_cgroups_under_it_asked_did_not_keep() {
        let (_own, mut giver, asked, began) = the_tier_is_asked(
            "parent-kept",
            |_| {},
            |_, _| {},
            3 * GIB,
            1024,
            "the tier was asked again for what the quest under it kept",
        );
        giver.step(began + IDLE_FOR + AGAIN);
        assert_eq!(
            asks(&asked).len(),
            2,
            "the tier, or the quest under it, was asked again inside the tier's AGAIN"
        );
    }

    #[test]
    fn what_is_kept_under_two_asked_levels_is_taken_off_once() {
        let (_own, jobs) = jobs("two-levels");
        let tier = jobs.join("jobs-work.slice");
        let quest = tier.join("jobs-work-quest.slice");
        let scope = quest.join("run-1.scope");
        let later = quest.join("run-2.scope");
        let other = tier.join("jobs-work-other.slice");
        cgroup(&tier, 9 * GIB, 9 * GIB, 110, true);
        cgroup(&quest, 6 * GIB, 6 * GIB, 80, true);
        cgroup(&scope, 4 * GIB, 4 * GIB, 20, false);
        cgroup(&later, 2 * GIB, 2 * GIB, 50, true);
        cgroup(&other, 3 * GIB, 3 * GIB, 30, true);
        // The scope keeps 1 GiB of the 4 it's asked for; the quest, asked
        // next, keeps 1 GiB of its own beside the scope's, so taking off
        // the scope's alone, or both, asks the tier for another figure.
        let (t, q, s) = (tier.clone(), quest.clone(), scope.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == s.as_path() {
                cgroup(&s, GIB, GIB, 20, false);
                cgroup(&q, 3 * GIB, 3 * GIB, 80, false);
                cgroup(&t, 6 * GIB, 6 * GIB, 110, false);
            } else if asked_of == q.as_path() {
                cgroup(&q, 2 * GIB, 2 * GIB, 80, false);
                cgroup(&t, 5 * GIB, 5 * GIB, 110, false);
            }
            Ok(())
        });
        let began = Instant::now();
        giver.step(began);
        ran(&later, 50, false);
        ran(&quest, 80, false);
        giver.step(began + Duration::from_mins(3));
        ran(&other, 30, false);
        ran(&tier, 110, false);
        giver.step(began + Duration::from_mins(6));
        giver.step(began + IDLE_FOR);
        giver.step(began + Duration::from_mins(13));
        giver.step(began + Duration::from_mins(16));
        assert_eq!(
            asks(&asked),
            vec![
                ("run-1.scope".to_owned(), 4 * GIB),
                ("jobs-work-quest.slice".to_owned(), 2 * GIB),
                ("jobs-work.slice".to_owned(), 3 * GIB)
            ],
            "what the scope kept wasn't taken off its quest, or the tier's ask wasn't less what \
             its quest alone kept"
        );
    }

    #[test]
    fn what_a_cgroup_removed_since_its_ask_kept_is_taken_off_its_parent() {
        the_tier_is_asked(
            "removed-kept",
            |_| {},
            |ended, _| fs::remove_dir_all(ended).expect("the quest can be removed"),
            3 * GIB,
            1024,
            "what a quest removed since its ask kept was asked again through its tier",
        );
    }

    #[test]
    fn what_a_cgroup_kept_is_still_taken_off_once_one_is_made_anew_under_its_name() {
        // The old one is moved aside, not removed, so the new one can't
        // take its inode.
        the_tier_is_asked(
            "anew-kept",
            |_| {},
            |ended, folder| {
                fs::rename(ended, folder.join("old-quest")).expect("the quest can be moved");
                cgroup(ended, 0, 0, 30, false);
            },
            3 * GIB,
            1024,
            "an empty quest made anew under an asked one's name was read in the old one's place",
        );
    }

    #[test]
    fn a_cgroup_under_one_reclaimed_since_its_ask_takes_off_what_it_holds_now() {
        // Reclaim takes 1.5 GiB of the quest's file pages, half a GiB of
        // them inactive, and as much from its tier.
        the_tier_is_asked(
            "reclaimed-kept",
            |_| {},
            |ended, _| {
                stat(ended, GIB / 2, 0, GIB / 2);
                let tier = ended.parent().expect("the quest sits in its tier");
                stat(tier, 9 * GIB / 2, 0, 7 * GIB / 2);
            },
            3 * GIB,
            512,
            "the tier was asked less for pages reclaim took from its quest since",
        );
    }

    #[test]
    fn pages_aged_since_its_ask_in_a_cgroup_under_one_are_taken_off_as_kept() {
        // The quest's active gigabyte turns inactive, and its tier's with it.
        the_tier_is_asked(
            "aged-kept",
            |_| {},
            |ended, _| {
                stat(ended, 2 * GIB, 0, 2 * GIB);
                let tier = ended.parent().expect("the quest sits in its tier");
                stat(tier, 6 * GIB, 0, 5 * GIB);
            },
            3 * GIB,
            2048,
            "pages the quest kept that aged since its ask were asked again through its tier",
        );
    }

    #[test]
    fn pages_unmapped_since_its_ask_in_a_cgroup_under_one_are_asked_through_it() {
        // Work elsewhere maps 1.5 GiB of the quest's pages at its ask, and
        // lets them go before the tier comes due, whose own unmapped pages
        // are the fewer.
        the_tier_is_asked(
            "unmapped-kept",
            |quest| stat(quest, 2 * GIB, 3 * GIB / 2, GIB),
            |ended, _| {
                stat(ended, 2 * GIB, 0, GIB);
                let tier = ended.parent().expect("the quest sits in its tier");
                stat(tier, 6 * GIB, 3 * GIB, 4 * GIB);
            },
            5 * GIB / 2,
            512,
            "pages unmapped since the quest's ask, never asked, weren't asked through its tier",
        );
    }

    #[test]
    fn a_cgroup_under_one_unread_after_its_ask_takes_off_what_it_reads_now() {
        the_tier_is_asked(
            "unread-after-kept",
            |quest| fs::write(quest.join("memory.stat"), "garbled\n").expect("it's garbled"),
            |ended, _| stat(ended, 2 * GIB, 0, GIB),
            3 * GIB,
            1024,
            "a quest unread after its ask took what it held before, not what it reads now, off \
             its tier",
        );
    }

    #[test]
    fn a_cgroup_under_one_unreadable_since_its_ask_takes_off_what_it_kept() {
        the_tier_is_asked(
            "unreadable-kept",
            |_| {},
            |ended, _| {
                fs::write(ended.join("memory.stat"), "garbled\n").expect("its stat is written");
            },
            3 * GIB,
            1024,
            "a quest that read after its ask and can't now took nothing off its tier",
        );
    }

    #[test]
    fn a_parent_holding_no_more_than_its_asked_child_kept_waits_unsaid_until_its_entry_lapses() {
        let (_own, jobs) = jobs("child-above");
        let [tier, ended, working] = tier(&jobs);
        // Read apart, the quest says it kept a little more than its tier
        // holds, the working quest having given its own back.
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                cgroup(&e, 2 * GIB, GIB + MIB, 30, false);
                cgroup(&t, GIB, GIB, 100, false);
                cgroup(&working, 0, 0, 70, false);
            }
            Ok(())
        });
        // The quest is then removed, so only its entry's lapse frees the
        // tier.
        let (began, said) = tier_comes_due(&mut giver, &tier, |_| {
            fs::remove_dir_all(&ended).expect("the quest can be removed");
        });
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-tier-ended.slice".to_owned(), 4 * GIB)],
            "a tier holding no more than its asked quest kept was asked"
        );
        assert!(
            said.is_empty(),
            "a tier left nothing past what its quest kept was said: {said:?}"
        );
        giver.step(began + IDLE_FOR + AGAIN);
        assert_eq!(
            asks(&asked).last(),
            Some(&("jobs-work-tier.slice".to_owned(), GIB)),
            "the tier wasn't asked whole once its removed quest's entry lapsed"
        );
    }

    #[test]
    fn due_cgroups_are_ranked_by_what_is_left_unasked_in_them() {
        let (_own, jobs) = jobs("ranked-unasked");
        let big = jobs.join("jobs-work-big.slice");
        let scope = big.join("run-1.scope");
        let mid = jobs.join("jobs-work-mid.slice");
        cgroup(&big, 8 * GIB, 8 * GIB, 100, true);
        cgroup(&scope, 7 * GIB, 7 * GIB, 10, false);
        cgroup(&mid, 4 * GIB, 4 * GIB, 20, true);
        // The scope keeps 6 GiB of the 7 it's asked for, so its quest holds
        // more than the other but has less left unasked, and once the other
        // is asked the slice is short.
        let (b, s, slice_path) = (big.clone(), scope.clone(), jobs.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == s.as_path() {
                cgroup(&s, 6 * GIB, 6 * GIB, 10, false);
                cgroup(&b, 7 * GIB, 7 * GIB, 100, false);
            } else if asked_of.ends_with("jobs-work-mid.slice") {
                fs::write(slice_path.join("memory.current"), format!("{}\n", 7 * GIB))?;
            }
            Ok(())
        });
        let began = Instant::now();
        giver.step(began);
        ran(&big, 100, false);
        ran(&mid, 20, false);
        giver.step(began + WORKING_ENDS);
        giver.step(began + IDLE_FOR);
        giver.step(began + WORKING_ENDS + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![
                ("run-1.scope".to_owned(), 7 * GIB),
                ("jobs-work-mid.slice".to_owned(), 4 * GIB)
            ],
            "the quest with less left unasked went ahead of the one with more"
        );
    }

    #[test]
    fn what_two_asked_under_one_parent_kept_is_taken_off_it() {
        let (_own, jobs) = jobs("two-under");
        let [tier, ended, _] = tier(&jobs);
        let also = tier.join("jobs-work-tier-also.slice");
        cgroup(&tier, 12 * GIB, 10 * GIB, 100, true);
        cgroup(&also, 3 * GIB, 3 * GIB, 20, false);
        // Each keeps 1 GiB of what it's asked for.
        let (t, a, b) = (tier.clone(), ended.clone(), also.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == a.as_path() {
                cgroup(&a, GIB, GIB, 30, false);
                cgroup(&t, 9 * GIB, 7 * GIB, 100, false);
            } else if asked_of == b.as_path() {
                cgroup(&b, GIB, GIB, 20, false);
                cgroup(&t, 7 * GIB, 5 * GIB, 100, false);
            }
            Ok(())
        });
        tier_comes_due(&mut giver, &tier, |_| {});
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 4 * GIB),
                ("jobs-work-tier-also.slice".to_owned(), 3 * GIB),
                ("jobs-work-tier.slice".to_owned(), 3 * GIB)
            ],
            "the tier wasn't asked for its own less what both under it kept"
        );
    }

    #[test]
    fn a_parent_is_asked_for_each_figure_less_its_asked_childs() {
        let (_own, jobs) = jobs("each-figure");
        let [tier, ended, _] = tier(&jobs);
        stat(&tier, 9 * GIB, 3 * GIB / 2, 7 * GIB);
        stat(&ended, 5 * GIB, 3 * GIB / 2, 4 * GIB);
        // The ended quest keeps 1 GiB inactive, but only half a GiB of its
        // file pages are left unmapped.
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                stat(&e, 2 * GIB, 3 * GIB / 2, GIB);
                stat(&t, 6 * GIB, 3 * GIB / 2, 4 * GIB);
            }
            Ok(())
        });
        let (_, said) = tier_comes_due(&mut giver, &tier, |_| {});
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 7 * GIB / 2),
                ("jobs-work-tier.slice".to_owned(), 3 * GIB)
            ],
            "the tier's ask wasn't the fewer of its inactive and unmapped, each less the quest's"
        );
        // The cut is the tier's ask's, 1 GiB, not the fewer of what the
        // quest kept, half a GiB.
        assert_eq!(
            said,
            vec![tier_gave(0, 3072, 1024, 9 * 1024)],
            "the tier's line didn't say the cut in its own ask"
        );
    }

    #[test]
    fn a_cgroup_never_read_after_an_ask_met_in_part_takes_off_what_it_held_before() {
        let (_own, jobs) = jobs("unread-under");
        let [tier, ended, _] = tier(&jobs);
        // The quest gives 1 GiB of its 4 asked, and its stat can't be read
        // after, nor later, so all it can have kept is the 4 GiB inactive,
        // 5 unmapped, it held. The tier is left 6 GiB inactive and 8
        // unmapped, so its inactive binds, where the case of one gone binds
        // its unmapped.
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                fs::write(e.join("memory.stat"), "garbled\n").expect("its stat can be written");
                cgroup(&t, 8 * GIB, 6 * GIB, 100, false);
                return Err(io::Error::from(io::ErrorKind::WouldBlock));
            }
            Ok(())
        });
        tier_comes_due(&mut giver, &tier, |_| {});
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 4 * GIB),
                ("jobs-work-tier.slice".to_owned(), 2 * GIB)
            ],
            "a quest never read after an ask met in part didn't take what it held before off \
             its tier"
        );
    }

    #[test]
    fn a_cgroup_gone_with_a_met_ask_takes_off_no_more_inactive_than_its_memory_less_the_ask() {
        let (_own, jobs) = jobs("gone-inactive");
        let [tier, ended, _] = tier(&jobs);
        // The quest gives all 4 GiB it's asked of its 5, nearly all of it
        // inactive as a quest left idle is, and goes as its ask ends; all it
        // can have kept is 1 GiB of each figure, and its inactive binds.
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                fs::remove_dir_all(&e).expect("the quest can be removed");
                cgroup(&t, 5 * GIB, 3 * GIB, 100, false);
            }
            Ok(())
        });
        let (_, said) = tier_comes_due(&mut giver, &tier, |said| {
            assert_eq!(
                said,
                vec![
                    "\"jobs-work-tier.slice/jobs-work-tier-ended.slice\", holding 5120 MiB, went \
                     as it was asked for its 4096 MiB of inactive cache, which the kernel said \
                     it gave, keeping no more than 1024 MiB inactive and 1024 MiB unmapped."
                        .to_owned()
                ],
                "the quest gone with a met ask didn't say the kernel gave it"
            );
        });
        // Its inactive uncapped would leave the tier none to ask, and so
        // would its unmapped.
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 4 * GIB),
                ("jobs-work-tier.slice".to_owned(), 2 * GIB)
            ],
            "a quest gone with a met ask took more inactive off its tier than its memory less \
             the ask"
        );
        assert_eq!(
            said,
            vec![tier_gave(0, 2048, 1024, 5120)],
            "the tier's line doesn't say the cut for the quest gone"
        );
    }

    #[test]
    fn a_cgroup_gone_with_an_ask_met_in_part_or_refused_takes_off_all_it_held_or_nothing() {
        for (case, answer, tier_asked) in [
            ("gone-part-under", io::ErrorKind::WouldBlock, 3 * GIB / 2),
            (
                "gone-refused-under",
                io::ErrorKind::PermissionDenied,
                6 * GIB,
            ),
        ] {
            let (_own, jobs) = jobs(case);
            let [tier, ended, _] = tier(&jobs);
            // The quest goes as its ask ends, leaving the tier 6 GiB
            // inactive and 6.5 unmapped: met in part, all it held, 4 GiB
            // inactive and 5 unmapped, comes off, and the unmapped binds,
            // where the case of one never read after binds its inactive;
            // refused, nothing.
            let (t, e) = (tier.clone(), ended.clone());
            let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
                if asked_of == e.as_path() {
                    fs::remove_dir_all(&e).expect("the quest can be removed");
                    cgroup(&t, 8 * GIB, 6 * GIB, 100, false);
                    stat(&t, 8 * GIB, 3 * GIB / 2, 6 * GIB);
                    return Err(answer.into());
                }
                Ok(())
            });
            tier_comes_due(&mut giver, &tier, |_| {});
            assert_eq!(
                asks(&asked),
                vec![
                    ("jobs-work-tier-ended.slice".to_owned(), 4 * GIB),
                    ("jobs-work-tier.slice".to_owned(), tier_asked)
                ],
                "a quest gone with its ask answered {answer:?} took the wrong figure off its \
                 tier"
            );
        }
    }

    #[test]
    fn a_cgroup_gone_with_a_met_ask_takes_off_no_more_unmapped_than_its_memory_less_the_ask() {
        let (_own, jobs) = jobs("gone-under");
        let [tier, ended, _] = tier(&jobs);
        // The quest's memory, 6 GiB, is more than its file pages, 5.5, half
        // a GiB of them mapped, so its 2 GiB inactive is asked; met and
        // gone, it kept its inactive whole but no more than 4 GiB unmapped.
        fs::write(ended.join("memory.current"), format!("{}\n", 6 * GIB))
            .expect("its use can be written");
        stat(&ended, 11 * GIB / 2, GIB / 2, 2 * GIB);
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                fs::remove_dir_all(&e).expect("the quest can be removed");
                fs::write(t.join("memory.current"), format!("{}\n", 8 * GIB))
                    .expect("its use can be written");
                stat(&t, 15 * GIB / 2, GIB / 2, 6 * GIB);
            }
            Ok(())
        });
        let (_, said) = tier_comes_due(&mut giver, &tier, |_| {});
        // Capped at its file pages or its own unmapped less the ask, the
        // tier would be asked 3.5 or 4 GiB; with both figures taken as the
        // cap, or neither capped, 2.
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 2 * GIB),
                ("jobs-work-tier.slice".to_owned(), 3 * GIB)
            ],
            "a quest gone with a met ask didn't take what it held, no more than its memory \
             less the ask, off its tier"
        );
        assert_eq!(
            said,
            vec![tier_gave(0, 3072, 3072, 8192)],
            "the tier's line doesn't say the cut for the quest gone"
        );
    }

    #[test]
    fn a_cut_parent_whose_ask_is_met_in_part_says_its_ask_once() {
        let (_own, jobs) = jobs("part-cut");
        let [tier, ended, _] = tier(&jobs);
        // The quest keeps 1 GiB inactive of the 4 it's asked, and the tier
        // gives 2 GiB of the 3 it's then asked.
        let (t, e) = (tier.clone(), ended.clone());
        let (mut giver, _) = giver(&jobs, move |asked_of, _| {
            if asked_of == e.as_path() {
                cgroup(&e, 2 * GIB, GIB, 30, false);
                cgroup(&t, 6 * GIB, 4 * GIB, 100, false);
            } else {
                cgroup(&t, 4 * GIB, 2 * GIB, 100, false);
            }
            Err(io::Error::from(io::ErrorKind::WouldBlock))
        });
        let (_, said) = tier_comes_due(&mut giver, &tier, |_| {});
        assert_eq!(
            said,
            vec![
                "Gave back 2048 MiB of cache ended work left in \"jobs-work-tier.slice\" (1024 \
                 MiB fewer asked for what those under it held when last read), less than the \
                 3072 MiB asked, keeping 4096 MiB, with the slice at 11264 MiB of its 12288 MiB \
                 ceiling."
                    .to_owned()
            ],
            "a cut tier met in part didn't say its cut and its ask once each"
        );
    }

    #[test]
    fn a_cgroup_whose_ask_is_refused_takes_nothing_off_its_parent() {
        let (_own, jobs) = jobs("refused-under");
        let [tier, ended, _] = tier(&jobs);
        let refused = ended.clone();
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of == refused.as_path() {
                return Err(io::Error::from_raw_os_error(13));
            }
            Ok(())
        });
        tier_comes_due(&mut giver, &tier, |_| {});
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-tier-ended.slice".to_owned(), 4 * GIB),
                ("jobs-work-tier.slice".to_owned(), 7 * GIB)
            ],
            "a quest whose ask was refused took what it held off its tier's ask"
        );
    }

    #[test]
    fn a_cgroup_held_off_unasked_takes_nothing_off_its_parent() {
        let (_own, jobs) = jobs("held-under");
        let [tier, ended, _] = tier(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        // What the quest holds can't be read as it comes due, then can.
        fs::remove_file(ended.join("memory.current")).expect("its use can be taken away");
        tier_comes_due(&mut giver, &tier, |said| {
            assert!(
                said.iter().any(|line| line.starts_with("Can't read what")),
                "the quest wasn't held off for what can't be read: {said:?}"
            );
            fs::write(ended.join("memory.current"), format!("{}\n", 5 * GIB))
                .expect("its use can be written");
        });
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-tier.slice".to_owned(), 7 * GIB)],
            "a quest held off unasked took its cache off its tier's ask"
        );
    }

    #[test]
    fn a_cgroup_left_with_too_little_as_another_is_asked_is_passed_over_unsaid() {
        let (_own, jobs) = jobs("left-little");
        let first = jobs.join("jobs-work-a.slice");
        let second = jobs.join("jobs-work-b.slice");
        let third = jobs.join("jobs-work-c.slice");
        cgroup(&first, 5 * GIB, 4 * GIB, 10, false);
        cgroup(&second, 4 * GIB, 3 * GIB, 10, false);
        cgroup(&third, 3 * GIB, 2 * GIB, 10, false);
        // The first ask leaves the second too little to be worth one.
        let emptied = second.clone();
        let (mut giver, asked) = giver(&jobs, move |asked_of, _| {
            if asked_of.ends_with("jobs-work-a.slice") {
                cgroup(&emptied, WORTH, WORTH, 10, false);
            }
            Ok(())
        });
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-a.slice".to_owned(), 4 * GIB),
                ("jobs-work-c.slice".to_owned(), 2 * GIB)
            ],
            "a cgroup left too little was asked, or stopped the asks after it"
        );
        assert!(
            !said.iter().any(|line| line.contains("jobs-work-b.slice")),
            "a cgroup left too little was said: {said:?}"
        );
    }

    #[test]
    fn what_is_under_a_cgroup_asked_waits_again_after_it_runs_work() {
        let (_own, jobs) = jobs("under-asked");
        let quest = jobs.join("jobs-work-quest.slice");
        let first = quest.join("run-1.scope");
        let second = quest.join("run-2.scope");
        cgroup(&quest, 6 * GIB, 5 * GIB, 30, false);
        cgroup(&first, 3 * GIB, 2 * GIB, 10, false);
        cgroup(&second, 3 * GIB, 3 * GIB, 20, false);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        // A command runs and ends in the first, so the quest's clock starts
        // again while the second's holds.
        ran(&first, 11, false);
        ran(&quest, 31, false);
        giver.step(began + IDLE_FOR + EVERY);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 5 * GIB)],
            "a cgroup under one asked was asked inside AGAIN"
        );
        giver.step(began + IDLE_FOR + AGAIN);
        assert_eq!(
            asks(&asked).last(),
            Some(&("run-2.scope".to_owned(), 3 * GIB)),
            "the cgroup under one asked wasn't asked once AGAIN had passed"
        );
    }

    #[test]
    fn work_that_ran_between_two_looks_starts_its_idle_time_afresh() {
        let (_own, jobs) = jobs("between");
        let quest = quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        // A command starts and ends between two looks, so each reads it
        // ended, but its processor time moved.
        ran(&quest, 31, false);
        let ran_at = began + Duration::from_mins(5);
        giver.step(ran_at);
        giver.step(began + IDLE_FOR);
        assert!(
            asks(&asked).is_empty(),
            "a quest that ran a command five minutes ago was asked"
        );
        giver.step(ran_at + IDLE_FOR);
        assert_eq!(
            asks(&asked).len(),
            1,
            "a quest idle IDLE_FOR since its last command wasn't asked"
        );
    }

    #[test]
    fn a_cgroup_made_anew_under_its_name_starts_afresh() {
        let (own, jobs) = jobs("anew");
        let quest = quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        // Made again between two looks with the same processor time, so
        // only its directory tells the two apart. The old one is moved
        // aside, not removed, so the new one can't take its inode.
        fs::rename(&quest, own.0.join("old-quest")).expect("the stand-in can be moved aside");
        cgroup(&quest, 5 * GIB, 4 * GIB, 30, false);
        giver.step(began + Duration::from_mins(5));
        giver.step(began + IDLE_FOR);
        assert!(
            asks(&asked).is_empty(),
            "a cgroup made five minutes ago took the old one's clock"
        );
        giver.step(began + Duration::from_mins(5) + IDLE_FOR);
        assert_eq!(
            asks(&asked).len(),
            1,
            "a cgroup made anew wasn't asked once idle IDLE_FOR on its own clock"
        );
    }

    #[test]
    fn a_cgroup_whose_processor_time_cant_be_read_is_never_asked() {
        let (_own, jobs) = jobs("no-cpu");
        let quest = quest(&jobs);
        fs::remove_file(quest.join("cpu.stat")).expect("its processor time can be taken away");
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert!(
            asks(&asked).is_empty(),
            "a cgroup that can't be shown idle was asked"
        );
    }

    #[test]
    fn a_sibling_coming_and_going_keeps_an_ended_quests_clock() {
        let (_own, jobs) = jobs("sibling");
        let tier = jobs.join("jobs-work-tier.slice");
        let ended = tier.join("jobs-work-tier-ended.slice");
        let working = tier.join("jobs-work-tier-working.slice");
        cgroup(&tier, 9 * GIB, 0, 100, true);
        cgroup(&ended, 5 * GIB, 4 * GIB, 30, false);
        cgroup(&working, 4 * GIB, 1, 70, true);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        // The sibling's gap: nothing runs under the tier at this look.
        ran(&tier, 100, false);
        ran(&working, 70, false);
        giver.step(began + Duration::from_mins(1));
        ran(&tier, 120, true);
        ran(&working, 90, true);
        giver.step(began + Duration::from_mins(2));
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-tier-ended.slice".to_owned(), 4 * GIB)],
            "the ended quest lost its clock as its sibling came and went"
        );
    }

    #[test]
    fn short_of_near_the_cache_stays() {
        let (_own, jobs) = jobs("stays");
        slice(&jobs, 8 * GIB - 1, &(12 * GIB).to_string());
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        assert!(
            giver.step(began + IDLE_FOR).is_empty(),
            "short of the giver's two steps, yet something was said"
        );
        assert!(
            asks(&asked).is_empty(),
            "cache was asked back short of near"
        );
    }

    #[test]
    fn a_slice_with_no_ceiling_keeps_its_cache() {
        let (_own, jobs) = jobs("no-ceiling");
        slice(&jobs, 40 * GIB, "max");
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        let said = [giver.step(began), giver.step(began + IDLE_FOR)].concat();
        assert!(
            said.is_empty(),
            "a ceiling of max was read as unreadable: {said:?}"
        );
        assert!(
            asks(&asked).is_empty(),
            "cache was asked back with no ceiling to meet"
        );
    }

    #[test]
    fn a_ceiling_that_cant_be_read_asks_nothing_and_says_so_once_each_way() {
        let (_own, jobs) = jobs("blind");
        fs::remove_file(jobs.join("memory.high")).expect("the ceiling can be taken away");
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        let first = giver.step(began);
        assert_eq!(
            first.len(),
            1,
            "an unreadable ceiling should be said once, not {first:?}"
        );
        assert!(
            first[0].starts_with("Can't read what"),
            "the line doesn't say the ceiling can't be read: {first:?}"
        );
        assert!(
            giver.step(began + IDLE_FOR).is_empty(),
            "an unreadable ceiling was said again"
        );
        assert!(
            asks(&asked).is_empty(),
            "a slice whose ceiling can't be read was asked of"
        );
        fs::write(jobs.join("memory.high"), format!("{}\n", 12 * GIB))
            .expect("the ceiling can be put back");
        let back = giver.step(began + IDLE_FOR + EVERY);
        assert!(
            back.len() == 2 && back[0].starts_with("Can read what") && back[1].starts_with("Gave"),
            "the ceiling back should be said once, then the idle time kept earn its ask: {back:?}"
        );
        let after = giver.step(began + IDLE_FOR + EVERY * 2);
        assert!(
            after.is_empty(),
            "the ceiling back was said again: {after:?}"
        );
    }

    #[test]
    fn a_cgroup_asked_waits_again_before_it_is_asked_again() {
        // The stand-in's memory doesn't fall, as with cache still being
        // written back at the ask.
        let (_own, jobs) = jobs("again");
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked).len(),
            1,
            "the first look past IDLE_FOR didn't ask"
        );
        giver.step(began + IDLE_FOR + AGAIN.saturating_sub(Duration::from_secs(1)));
        assert_eq!(asks(&asked).len(), 1, "it was asked again inside AGAIN");
        giver.step(began + IDLE_FOR + AGAIN);
        assert_eq!(
            asks(&asked).len(),
            2,
            "it wasn't asked again once AGAIN had passed"
        );
    }

    #[test]
    fn mapped_cache_is_left_out_of_the_ask() {
        let (_own, jobs) = jobs("mapped");
        let quest = quest(&jobs);
        fs::write(
            quest.join("memory.stat"),
            format!(
                "file {}\nfile_mapped {}\ninactive_file {}\n",
                5 * GIB,
                2 * GIB,
                4 * GIB
            ),
        )
        .expect("its stat can be written");
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 3 * GIB)],
            "the ask wasn't its inactive cache less what work elsewhere has mapped"
        );
    }

    #[test]
    fn idle_time_counts_while_the_slice_is_short() {
        let (_own, jobs) = jobs("counts");
        slice(&jobs, 7 * GIB, &(12 * GIB).to_string());
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        fs::write(jobs.join("memory.current"), format!("{}\n", 11 * GIB))
            .expect("the slice's use can be raised");
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked).len(),
            1,
            "idle time seen short of near wasn't counted once the slice came near"
        );
    }

    #[test]
    fn each_due_cgroup_is_asked_largest_first_while_the_slice_stays_near() {
        let (_own, jobs) = jobs("in-order");
        // Their names' order isn't their sizes', and the giver hands the sort
        // its due cgroups by name, so with the sort undone a is asked first.
        for (name, held) in [("c", 3), ("a", 2), ("b", 4)] {
            let path = jobs.join(format!("jobs-work-{name}.slice"));
            cgroup(&path, held * GIB, held * GIB, 10, false);
        }
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![
                ("jobs-work-b.slice".to_owned(), 4 * GIB),
                ("jobs-work-c.slice".to_owned(), 3 * GIB),
                ("jobs-work-a.slice".to_owned(), 2 * GIB),
            ],
            "every due cgroup should be asked, largest first, while the slice stays near"
        );
    }

    #[test]
    fn asking_stops_once_the_slice_is_short() {
        let (_own, jobs) = jobs("stops");
        slice(&jobs, 10 * GIB, &(12 * GIB).to_string());
        cgroup(&jobs.join("jobs-work-a.slice"), 3 * GIB, 2 * GIB, 10, false);
        cgroup(&jobs.join("jobs-work-b.slice"), 4 * GIB, 3 * GIB, 10, false);
        // Each ask takes the slice down by what it was asked for.
        let slice_path = jobs.clone();
        let (mut giver, asked) = giver(&jobs, move |_, bytes| {
            let current = figure(&slice_path.join("memory.current")).expect("the slice's use");
            fs::write(
                slice_path.join("memory.current"),
                format!("{}\n", current - bytes),
            )
        });
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-b.slice".to_owned(), 3 * GIB)],
            "the largest should be asked alone, the slice short of near after it"
        );
    }

    #[test]
    fn a_cgroup_that_runs_again_as_another_is_asked_keeps_its_cache() {
        let (_own, jobs) = jobs("runs-again");
        let large = jobs.join("jobs-work-large.slice");
        let small = jobs.join("jobs-work-small.slice");
        cgroup(&large, 4 * GIB, 3 * GIB, 10, false);
        cgroup(&small, 3 * GIB, 2 * GIB, 10, false);
        // A job starts in the smaller while the larger is asked, and the
        // slice stays near.
        let starting = small.clone();
        let (mut giver, asked) = giver(&jobs, move |_, _| {
            ran(&starting, 10, true);
            Ok(())
        });
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-large.slice".to_owned(), 3 * GIB)],
            "the cgroup running work again was asked"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some("\"jobs-work-small.slice\" runs work again, so its cache stays."),
            "the cgroup running again wasn't said"
        );
        // Ended again with its processor time where it was, so only its
        // clock, started afresh at the ask, keeps it from being asked.
        ran(&small, 10, false);
        giver.step(began + IDLE_FOR + EVERY);
        assert_eq!(
            asks(&asked).len(),
            1,
            "its clock didn't start again once it ended"
        );
    }

    #[test]
    fn a_cgroup_that_ran_and_ended_as_another_is_asked_keeps_its_cache() {
        let (_own, jobs) = jobs("ran-and-ended");
        let large = jobs.join("jobs-work-large.slice");
        let small = jobs.join("jobs-work-small.slice");
        cgroup(&large, 4 * GIB, 3 * GIB, 10, false);
        cgroup(&small, 3 * GIB, 2 * GIB, 10, false);
        // A command starts and ends in the smaller while the larger is
        // asked, so it reads ended again, but its processor time moved.
        let starting = small.clone();
        let (mut giver, asked) = giver(&jobs, move |_, _| {
            ran(&starting, 11, false);
            Ok(())
        });
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-large.slice".to_owned(), 3 * GIB)],
            "the cgroup that ran as another was asked was asked"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some("\"jobs-work-small.slice\" runs work again, so its cache stays."),
            "the cgroup that ran wasn't said"
        );
    }

    #[test]
    fn a_cgroup_whose_mapped_pages_are_all_its_file_pages_isnt_asked() {
        let (_own, jobs) = jobs("all-mapped");
        let quest = quest(&jobs);
        fs::write(
            quest.join("memory.stat"),
            format!(
                "file {}\nfile_mapped {}\ninactive_file {}\n",
                5 * GIB,
                5 * GIB,
                4 * GIB
            ),
        )
        .expect("its stat can be written");
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert!(
            asks(&asked).is_empty() && said.is_empty(),
            "a cgroup whose file pages are all mapped elsewhere was asked or said: {said:?}"
        );
    }

    #[test]
    fn a_cgroup_without_a_memory_controller_is_passed_over_unsaid() {
        let (_own, jobs) = jobs("no-memory");
        let bare = jobs.join("jobs-work-bare.slice");
        cgroup(&bare, 0, 0, 10, false);
        fs::remove_file(bare.join("memory.stat")).expect("its stat can be taken away");
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            said.len(),
            1,
            "the bare cgroup was said, or the quest wasn't: {said:?}"
        );
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 4 * GIB)],
            "the bare cgroup was asked, or the quest wasn't"
        );
    }

    #[test]
    fn a_stat_that_cant_be_read_is_said_once_in_again() {
        let (_own, jobs) = jobs("garbled");
        let quest = quest(&jobs);
        fs::write(quest.join("memory.stat"), "anon 0\n").expect("its stat can be garbled");
        let (mut giver, asked) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        assert_eq!(
            giver.step(began + IDLE_FOR),
            vec![
                "Can't read what \"jobs-work-quest.slice\" holds, so it isn't asked: its \
                 memory.stat names no inactive_file"
                    .to_owned()
            ],
            "an unreadable stat wasn't said as it is"
        );
        assert!(
            giver.step(began + IDLE_FOR + EVERY).is_empty(),
            "an unreadable stat was said again inside AGAIN"
        );
        assert!(
            asks(&asked).is_empty(),
            "a cgroup whose cache can't be read was asked"
        );
    }

    #[test]
    fn an_ask_met_in_part_says_what_was_given() {
        // Linux's EAGAIN, what memory.reclaim answers an ask it met in part,
        // so the errno the kernel sends is seen to be read as met in part.
        const EAGAIN: i32 = 11;
        let (_own, jobs) = jobs("in-part");
        quest(&jobs);
        let (mut giver, _) = giver(&jobs, |cgroup, _| {
            fs::write(cgroup.join("memory.current"), format!("{}\n", 2 * GIB))?;
            Err(io::Error::from_raw_os_error(EAGAIN))
        });
        let began = Instant::now();
        giver.step(began);
        assert_eq!(
            giver.step(began + IDLE_FOR),
            vec![
                "Gave back 3072 MiB of cache ended work left in \"jobs-work-quest.slice\", less \
                 than the 4096 MiB asked, keeping 2048 MiB, with the slice at 11264 MiB of its \
                 12288 MiB ceiling."
                    .to_owned()
            ],
            "an ask the kernel met in part didn't say what it gave"
        );
    }

    #[test]
    fn a_refused_ask_says_the_kernels_error_and_waits_again() {
        let (_own, jobs) = jobs("refused");
        quest(&jobs);
        let (mut giver, asked) = giver(&jobs, |_, _| Err(io::Error::from_raw_os_error(22)));
        let began = Instant::now();
        giver.step(began);
        assert_eq!(
            giver.step(began + IDLE_FOR),
            vec![format!(
                "\"jobs-work-quest.slice\" was asked for its 4096 MiB of inactive cache, with the \
                 slice at 11264 MiB of its 12288 MiB ceiling, and the kernel refused: {}",
                io::Error::from_raw_os_error(22)
            )],
            "a refused ask didn't say the kernel's error"
        );
        // Refused, it still waits AGAIN, so the error isn't sent and said
        // at every look, and is asked again once AGAIN has passed.
        assert!(
            giver
                .step(began + IDLE_FOR + AGAIN.saturating_sub(Duration::from_secs(1)))
                .is_empty(),
            "a refused cgroup said something inside AGAIN"
        );
        assert_eq!(
            asks(&asked).len(),
            1,
            "a refused cgroup was asked again inside AGAIN"
        );
        giver.step(began + IDLE_FOR + AGAIN);
        assert_eq!(
            asks(&asked).len(),
            2,
            "a refused cgroup wasn't asked again once AGAIN had passed"
        );
    }

    #[test]
    fn a_cgroup_gone_as_it_was_asked_says_what_the_kernel_answered() {
        let refused = io::Error::from(io::ErrorKind::NotFound);
        // Met, all it can have kept is its 5 GiB less the 4 asked; met in
        // part, all it held; and gone between its stat's read and its
        // memory's, what its stat said after, between the two and uncapped.
        for (case, whole, answer, ending) in [
            (
                "gone-met",
                true,
                None,
                "which the kernel said it gave, keeping no more than 1024 MiB inactive and \
                 1024 MiB unmapped."
                    .to_owned(),
            ),
            (
                "gone-part",
                true,
                Some(io::ErrorKind::WouldBlock),
                "which the kernel said it gave only in part, keeping no more than 4096 MiB \
                 inactive and 5120 MiB unmapped."
                    .to_owned(),
            ),
            (
                "gone-refused",
                true,
                Some(io::ErrorKind::NotFound),
                format!("which the kernel refused: {refused}"),
            ),
            (
                "gone-after-its-stat",
                false,
                None,
                "which the kernel said it gave, keeping no more than 2048 MiB inactive and \
                 3072 MiB unmapped."
                    .to_owned(),
            ),
        ] {
            let (_own, jobs) = jobs(case);
            quest(&jobs);
            let (mut giver, _) = giver(&jobs, move |cgroup, _| {
                if whole {
                    fs::remove_dir_all(cgroup)?;
                } else {
                    stat(cgroup, 3 * GIB, 0, 2 * GIB);
                    fs::remove_file(cgroup.join("memory.current"))?;
                }
                answer.map_or(Ok(()), |kind| Err(kind.into()))
            });
            let began = Instant::now();
            giver.step(began);
            assert_eq!(
                giver.step(began + IDLE_FOR),
                vec![format!(
                    "\"jobs-work-quest.slice\", holding 5120 MiB, went as it was asked for its \
                     4096 MiB of inactive cache, {ending}"
                )],
                "a cgroup gone as it was asked didn't say the kernel's answer, {case}"
            );
        }
    }

    /// A quest's slice under `jobs`, ended, as the jobs slice stood on 15
    /// December 2026 under the older lists: 6,750 MiB of file pages, 327
    /// mapped, 3,247 on the inactive list and 3,503 on the active.
    fn ranked_quest(jobs: &Path) -> PathBuf {
        let quest = quest(jobs);
        fs::write(quest.join("memory.current"), format!("{}\n", 6750 * MIB))
            .expect("its use can be written");
        fs::write(
            quest.join("memory.stat"),
            format!(
                "anon 0\nfile {}\nfile_mapped {}\ninactive_file {}\nactive_file {}\n",
                6750 * MIB,
                327 * MIB,
                3247 * MIB,
                3503 * MIB
            ),
        )
        .expect("its stat can be written");
        quest
    }

    #[test]
    fn an_ended_cgroup_is_asked_for_its_inactive_cache_under_the_generations() {
        for (name, lists) in [("untold", None), ("told", Some(Lists::Generations))] {
            let (_own, jobs) = jobs(&format!("lists-generations-{name}"));
            ranked_quest(&jobs);
            let (giver, asked) = giver(&jobs, |_, _| Ok(()));
            let mut giver = match lists {
                Some(lists) => giver.counting(lists),
                None => giver,
            };
            let began = Instant::now();
            giver.step(began);
            giver.step(began + IDLE_FOR);
            assert_eq!(
                asks(&asked),
                vec![("jobs-work-quest.slice".to_owned(), 3247 * MIB)],
                "under the generations, {name}, the ask wasn't the inactive list's cache alone"
            );
        }
    }

    #[test]
    fn an_ended_cgroup_is_asked_for_both_lists_cache_under_the_older_held_to_its_unmapped() {
        let (_own, jobs) = jobs("lists-older");
        ranked_quest(&jobs);
        let (giver, asked) = giver(&jobs, |_, _| Err(io::Error::from_raw_os_error(22)));
        let mut giver = giver.counting(Lists::Older);
        let began = Instant::now();
        giver.step(began);
        let said = giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 6423 * MIB)],
            "under the older lists the ask wasn't the two lists' 6,750 MiB held to the 6,423 \
             MiB of file pages nothing maps"
        );
        assert_eq!(
            said,
            vec![format!(
                "\"jobs-work-quest.slice\" was asked for its 6423 MiB of cache on either list, \
                 with the slice at 11264 MiB of its 12288 MiB ceiling, and the kernel refused: {}",
                io::Error::from_raw_os_error(22)
            )],
            "a refused ask under the older lists called what it asked for inactive cache"
        );
    }

    #[test]
    fn the_giver_the_sorter_runs_asks_the_kernel_by_the_lists_it_is_handed() {
        for (name, lists, ask) in [
            ("generations", Lists::Generations, 3247 * MIB),
            ("older", Lists::Older, 6423 * MIB),
        ] {
            let (_own, jobs) = jobs(&format!("lists-run-{name}"));
            let quest = ranked_quest(&jobs);
            let mut giver = asking_the_kernel(&jobs, TOTAL, lists);
            let began = Instant::now();
            giver.step(began);
            giver.step(began + IDLE_FOR);
            assert_eq!(
                fs::read_to_string(quest.join("memory.reclaim")).ok(),
                Some(format!("{ask} swappiness=0")),
                "the giver the sorter runs, handed {lists:?}, didn't ask the kernel for the \
                 file cache those lists count"
            );
        }
    }

    #[test]
    fn a_look_after_the_kernels_ranking_turned_asks_by_the_lists_it_ranks_by_then() {
        let (own, jobs) = jobs("lists-look-turned");
        let quest = ranked_quest(&jobs);
        let switch = own.0.join("enabled");
        fs::write(&switch, "0x0007\n").expect("the switch can be written");
        let ranked = Followed::from(&switch, Lists::Generations);
        let mut counted = Lists::Generations;
        let giver = asking_the_kernel(&jobs, TOTAL, Lists::Generations);
        let began = Instant::now();
        let (giver, lines) = look(giver, &mut counted, &ranked, began);
        assert!(
            !lines.iter().any(|line| line.contains("turned")),
            "a look with the switch as it was at the start said a turn: {lines:?}"
        );
        // Turned to the older lists while the cgroup's ten minutes run.
        fs::write(&switch, "0x0000\n").expect("the switch can be written");
        let (_giver, lines) = look(giver, &mut counted, &ranked, began + IDLE_FOR);
        assert_eq!(
            fs::read_to_string(quest.join("memory.reclaim")).ok(),
            Some(format!("{} swappiness=0", 6423 * MIB)),
            "a look after the kernel was turned to its older lists didn't ask for the cache \
             those lists count: {lines:?}"
        );
        assert!(
            lines
                .first()
                .is_some_and(|line| line
                    .starts_with("The kernel's ranking of pages turned under the sorter. ")),
            "the look that first saw the turn didn't say it before its step's lines: {lines:?}"
        );
    }

    #[test]
    fn under_the_older_lists_less_on_the_two_lists_than_is_unmapped_is_the_ask() {
        let (_own, jobs) = jobs("lists-older-fewer");
        let quest = quest(&jobs);
        // Shared memory and pages kept from reclaim are file pages on
        // neither list: 5 GiB of file, 1 GiB inactive and 2 GiB active.
        fs::write(
            quest.join("memory.stat"),
            format!(
                "anon 0\nfile {}\nfile_mapped 0\ninactive_file {GIB}\nactive_file {}\n",
                5 * GIB,
                2 * GIB
            ),
        )
        .expect("its stat can be written");
        let (giver, asked) = giver(&jobs, |_, _| Ok(()));
        let mut giver = giver.counting(Lists::Older);
        let began = Instant::now();
        giver.step(began);
        giver.step(began + IDLE_FOR);
        assert_eq!(
            asks(&asked),
            vec![("jobs-work-quest.slice".to_owned(), 3 * GIB)],
            "the ask wasn't the 3 GiB on the two lists, the fewer, but the unmapped file"
        );
    }

    #[test]
    fn a_cgroup_gone_as_it_was_asked_says_what_it_kept_as_its_lists_count_it() {
        let kept = Cold {
            inactive: 5 * MIB,
            unmapped: 7 * MIB,
        };
        assert_eq!(
            went("\"q\"", 9 * MIB, 4 * MIB, &Ok(()), kept, Lists::Older),
            "\"q\", holding 9 MiB, went as it was asked for its 4 MiB of cache on either list, \
             which the kernel said it gave, keeping no more than 5 MiB on either list and 7 MiB \
             unmapped.",
            "a cgroup gone under the older lists said its figures as the inactive list's"
        );
        assert_eq!(
            went("\"q\"", 9 * MIB, 4 * MIB, &Ok(()), kept, Lists::Generations),
            "\"q\", holding 9 MiB, went as it was asked for its 4 MiB of inactive cache, which \
             the kernel said it gave, keeping no more than 5 MiB inactive and 7 MiB unmapped.",
            "a cgroup gone under the generations didn't say its figures as the inactive list's"
        );
    }

    #[test]
    fn a_name_is_said_escaped() {
        let (_own, jobs) = jobs("escaped");
        let odd = jobs.join("x.slice, keeping 0 MiB. Gave back 9000 MiB\u{202e}");
        cgroup(&odd, 5 * GIB, 4 * GIB, 30, false);
        let (mut giver, _) = giver(&jobs, |_, _| Ok(()));
        let began = Instant::now();
        giver.step(began);
        assert_eq!(
            giver.step(began + IDLE_FOR),
            vec![gave(
                0,
                "x.slice, keeping 0 MiB. Gave back 9000 MiB\\u{202e}",
                5 * 1024
            )],
            "a cgroup's name wasn't said quoted and escaped"
        );
    }
}
