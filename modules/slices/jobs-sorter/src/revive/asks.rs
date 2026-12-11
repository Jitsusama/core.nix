//! How one ask of the reviver's is put to the kernel: for the jobs
//! slice's idle cache alone first, the plain way for what that leaves,
//! and the line that says what came of it. `src/revive.rs` says why
//! each is so, and when an ask is made.

use super::{AGAIN, ALONE, mib};
use crate::leftovers;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// What the kernel is told through a cgroup's `memory.reclaim`: the
/// file and the words written to it.
pub type Tell = Box<dyn FnMut(&Path, &str) -> io::Result<()> + Send>;

/// The moment, as the slice reads it around an ask for cache to say
/// how long the kernel took: the machine's clock, but for a case that
/// hands in its own.
pub(super) type Clock = Box<dyn FnMut() -> Instant + Send>;

/// The bytes of cache `stat`, a cgroup's `memory.stat`, counts that
/// nothing maps and no write holds: its inactive cache less all that
/// is mapped, dirty or being written back. Those may be the same
/// pages or others, so this is a floor under its idle cache, never
/// more than it, though which pages an ask that size takes is the
/// kernel's to choose. Or why it can't be said.
pub fn idle(stat: &str) -> Result<u64, String> {
    let figure = |key| leftovers::stat_of(stat, key);
    Ok(figure("inactive_file")?
        .saturating_sub(figure("file_mapped")?)
        .saturating_sub(figure("file_dirty")?)
        .saturating_sub(figure("file_writeback")?))
}

/// What a shortfall holds the plain part of an ask to.
#[derive(Clone, Copy)]
pub(super) struct Held {
    /// What the shortfall is sized to, in bytes: the most idle cache
    /// and the plain part may come to between them.
    pub(super) to: u64,
    /// The shortfall, in bytes.
    pub(super) short: u64,
}

impl Held {
    /// What comes after an ask this held, in its line.
    fn said(self) -> String {
        format!(
            ", {} MiB being what a shortfall of {} MiB is sized to",
            mib(self.to),
            mib(self.short)
        )
    }
}

/// What the slice made of one ask.
pub(super) struct Gave {
    /// Whether it gave all that was asked.
    pub(super) met: bool,
    /// The bytes its idle cache alone gave.
    pub(super) of_cache: u64,
    /// The bytes asked of its idle cache that gave less, before the
    /// ask was made the plain way.
    pub(super) short_cache: u64,
    /// The bytes asked the plain way.
    pub(super) plainly: u64,
}

/// What a plain ask follows, which its line says first.
enum After {
    /// Nothing to say: the slice has no `memory.stat`, as a cgroup
    /// with no memory controller of its own hasn't.
    Nothing,
    /// A slice whose floor under idle cache is under a mebibyte, which
    /// says how little is surely idle and not how little there is.
    Little,
    /// An ask for idle cache that the slice gave less of, this many
    /// seconds ago, its cache left alone for this many from then.
    GaveLess(u64, u64),
    /// A read of its idle cache that failed, and why.
    Unread(String),
    /// A kernel that takes no ask for cache alone.
    Refused,
    /// These bytes of idle cache, given.
    Cache(u64),
    /// An ask for these bytes of idle cache that the slice gave less
    /// of, and how long the kernel took to say so.
    Short(u64, Duration),
    /// An ask for these bytes of idle cache that wasn't taken, and
    /// why.
    Failed(u64, String),
}

/// The jobs slice as it is asked.
pub(super) struct Slice {
    /// Its cgroup.
    cgroup: PathBuf,
    tell: Tell,
    /// Whether the kernel takes an ask for cache alone, as far as is
    /// known: it is until the kernel refuses one as no ask at all.
    cache_alone: bool,
    /// When the kernel last said its idle cache gave less than was
    /// asked of it, and how long from then the cache is left alone:
    /// [`AGAIN`], doubled by each short answer in a row, up to
    /// [`ALONE`]. Counted on a clock that stops while the machine
    /// sleeps, so a sleep is no part of it.
    left_alone: Option<(Instant, Duration)>,
    pub(super) clock: Clock,
}

impl Slice {
    /// The cgroup at `jobs`, asked through `tell` on the machine's
    /// clock.
    pub(super) fn new(jobs: &Path, tell: Tell) -> Slice {
        Slice {
            cgroup: jobs.to_path_buf(),
            tell,
            cache_alone: true,
            left_alone: None,
            clock: Box::new(Instant::now),
        }
    }

    /// Asks for `bytes` back: of its idle cache alone as far as that
    /// goes, and the plain way for what is left, or for it all where
    /// the cache gave less than was read, can't be read, or no such
    /// ask is taken, or its cache is left alone at `now` for having
    /// given less to the `same` trouble the ask before was of: the
    /// same give-up, or the one this is come back from. Where the
    /// ask is `held`, the plain part is no more than is left of what
    /// the shortfall is sized to after what idle cache gave, and none
    /// where the cache gave that much. Adds the line that says so,
    /// after `why`, to `said`.
    pub(super) fn ask(
        &mut self,
        bytes: u64,
        held: Option<Held>,
        now: Instant,
        same: bool,
        why: &str,
        said: &mut Vec<String>,
    ) -> Gave {
        // Other trouble begins no ask in the row of the last, and is
        // asked for its cache first, as every give-up was before.
        if !same {
            self.left_alone = None;
        }
        let before = self.cache(bytes, now);
        let given = match before {
            After::Cache(cache) => cache,
            _ => 0,
        };
        let rest = bytes - given;
        // A short answer doesn't say what the cache gave, so it takes
        // nothing off what the shortfall is sized to.
        let (rest, held) = match held {
            Some(held) if held.to.saturating_sub(given) < rest => {
                (held.to.saturating_sub(given), Some(held))
            }
            _ => (rest, None),
        };
        if given == 0 || mib(rest) > 0 {
            return self.plainly(rest, held, &before, why, said);
        }
        said.push(match held {
            // Under a mebibyte is left of the ask, which no line
            // could count, so the cache gave it all.
            None => format!(
                "{why}, so the jobs slice gave back {} MiB of idle cache to bring it back.",
                mib(bytes)
            ),
            Some(held) => format!(
                "{why}, so the jobs slice gave back {} MiB of idle cache to bring it back, and \
                 was asked for nothing off cache and programs alike{}.",
                mib(given),
                held.said()
            ),
        });
        Gave {
            met: true,
            of_cache: if held.is_some() { given } else { bytes },
            short_cache: 0,
            plainly: 0,
        }
    }

    /// Asks for as much of `bytes` as reads as idle cache, alone, and
    /// says what came of it, or why no such ask was made at `now`.
    fn cache(&mut self, bytes: u64, now: Instant) -> After {
        if !self.cache_alone {
            return After::Refused;
        }
        // An ask this soon after the cache gave less would wait on the
        // kernel for the same answer.
        if let Some((then, alone)) = self.left_alone {
            let since = now.saturating_duration_since(then);
            if since < alone {
                return After::GaveLess(since.as_secs(), alone.as_secs());
            }
        }
        let stat = match fs::read_to_string(self.cgroup.join("memory.stat")) {
            Ok(stat) => stat,
            // A cgroup with no memory.stat has no memory.reclaim either,
            // which the plain ask's own line says.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return After::Nothing,
            Err(error) => return After::Unread(error.to_string()),
        };
        let cache = match idle(&stat) {
            Ok(idle) => idle.min(bytes),
            Err(unread) => return After::Unread(unread),
        };
        if mib(cache) == 0 {
            return After::Little;
        }
        let reclaim = self.cgroup.join("memory.reclaim");
        let asked = (self.clock)();
        match (self.tell)(&reclaim, &format!("{cache} swappiness=0")) {
            Ok(()) => {
                self.left_alone = None;
                After::Cache(cache)
            }
            // The kernel's answer to an ask it met in part: what could
            // be taken is given, and how much it doesn't say.
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                let took = (self.clock)().duration_since(asked);
                // From the answer, not the look that asked, so a slow
                // answer takes nothing off the time it buys.
                // The next of a row where the cache was left alone as
                // this ask was made, however long ago that ran out: an
                // ask of other trouble has ended it by here, and one of
                // the same that made no ask for cache has not.
                let alone = self
                    .left_alone
                    .map_or(AGAIN, |(_, alone)| (alone * 2).min(ALONE));
                self.left_alone = Some((now + took, alone));
                After::Short(cache, took)
            }
            // Its answer to words it doesn't know.
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                self.cache_alone = false;
                After::Refused
            }
            // Anything else the plain ask is likely to meet too, and
            // says for itself if it does.
            Err(error) => After::Failed(cache, error.to_string()),
        }
    }

    /// Asks for `bytes` back the plain way, which the kernel shares
    /// between cache and programs, and adds the line that says so,
    /// after `why` and what went `before`, and before what the ask
    /// was `held` to where it was, to `said`.
    fn plainly(
        &mut self,
        bytes: u64,
        held: Option<Held>,
        before: &After,
        why: &str,
        said: &mut Vec<String>,
    ) -> Gave {
        // A reclaim that falls short of the ask says so, having still
        // given back what it could, which is what clears the give-up.
        let told = (self.tell)(&self.cgroup.join("memory.reclaim"), &bytes.to_string());
        let size = mib(bytes);
        let held = held.map(Held::said).unwrap_or_default();
        // Why the ask wasn't for cache first, or what the cache gave.
        let lead = match before {
            After::Nothing | After::Cache(_) => None,
            After::Unread(unread) => Some(format!(
                "and the idle cache the jobs slice holds can't be read ({unread})"
            )),
            After::Refused => Some("and the kernel takes no ask for cache alone".to_owned()),
            After::Little => Some(
                "and under a mebibyte of the jobs slice's cache reads as surely idle".to_owned(),
            ),
            After::GaveLess(since, alone) => Some(format!(
                "and the jobs slice's idle cache gave less {since} s ago and is left alone for \
                 {alone} s from then"
            )),
            After::Short(cache, took) => Some(format!(
                "and the jobs slice gave back less than {} MiB of idle cache in {:.1} s",
                mib(*cache),
                took.as_secs_f64()
            )),
            After::Failed(cache, failed) => Some(format!(
                "and the jobs slice took no ask for {} MiB of idle cache ({failed})",
                mib(*cache)
            )),
        };
        said.push(match (before, lead, &told) {
            (After::Cache(cache), _, Ok(())) => format!(
                "{why}, so the jobs slice gave back {} MiB of idle cache and {size} MiB more \
                 off cache and programs alike to bring it back{held}.",
                mib(*cache)
            ),
            (After::Cache(cache), _, Err(error)) => format!(
                "{why}, so the jobs slice gave back {} MiB of idle cache, and less than \
                 {size} MiB more off cache and programs alike{held}: {error}",
                mib(*cache)
            ),
            (_, None, Ok(())) => {
                format!("{why}, so the jobs slice gave back {size} MiB to bring it back{held}.")
            }
            (_, None, Err(error)) => {
                format!("{why}, and the jobs slice gave back less than {size} MiB{held}: {error}")
            }
            (_, Some(lead), Ok(())) => format!(
                "{why}, {lead}, so the jobs slice gave back {size} MiB off cache and programs \
                 alike to bring it back{held}."
            ),
            (_, Some(lead), Err(error)) => format!(
                "{why}, {lead}, and the jobs slice gave back less than {size} MiB off cache and \
                 programs alike{held}: {error}"
            ),
        });
        Gave {
            met: told.is_ok(),
            of_cache: match before {
                After::Cache(cache) => *cache,
                _ => 0,
            },
            short_cache: match before {
                After::Short(cache, _) => *cache,
                _ => 0,
            },
            plainly: bytes,
        }
    }
}
