//! How one ask of the reviver's is put to the kernel: for idle cache
//! alone first, of each group under the user's service where one may
//! be asked (`src/revive/each.rs`) and of the jobs slice's own where
//! none may, then of the jobs slice the plain way for what that
//! leaves, and the line that says which group gave what.
//! `src/revive.rs` says why each is so, and when an ask is made.

use super::asked::{JOBS, joined};
use super::each::{Each, Groups, Of, Through};
use super::floors;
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
pub(in crate::revive) type Clock = Box<dyn FnMut() -> Instant + Send>;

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

/// What the groups made of one ask.
pub(super) struct Gave {
    /// Whether they gave all that was asked.
    pub(super) met: bool,
    /// The bytes idle cache alone gave.
    pub(super) of_cache: u64,
    /// How many of those the groups under the user's service gave,
    /// the jobs slice's own cache having given the rest.
    pub(super) of_groups: u64,
    /// The bytes asked of idle cache that gave less, before the ask
    /// was made the plain way.
    pub(super) short_cache: u64,
    /// The bytes asked of the jobs slice the plain way.
    pub(super) plainly: u64,
    /// Each group under the user's service that was asked for idle
    /// cache, with the bytes asked of it, in the order asked.
    pub(super) groups: Vec<Of>,
}

/// Who gave idle cache at an ask for it alone.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Who {
    /// No one: none was asked for, or none given whole.
    None,
    /// The jobs slice, of its own.
    Jobs,
    /// Groups under the user's service, above their floors.
    Groups,
}

/// What came of the ask for idle cache alone, which the plain part
/// follows and the ask's line says first.
struct First {
    /// Why the ask wasn't for cache first, or what befell it, each in
    /// a line's words, begun «and».
    leads: Vec<String>,
    who: Who,
    /// The bytes idle cache gave, all told.
    cache: u64,
    /// The bytes asked of idle cache that gave less.
    short: u64,
    /// Each group under the user's service that was asked.
    groups: Vec<Of>,
}

impl First {
    /// No ask for idle cache, with `lead` for why, where there is
    /// one to say.
    fn none(lead: Option<String>) -> First {
        First {
            leads: lead.into_iter().collect(),
            who: Who::None,
            cache: 0,
            short: 0,
            groups: Vec::new(),
        }
    }

    /// What the groups under the user's service made of an ask.
    fn of(each: Each) -> First {
        let sum = |gave: bool| -> u64 {
            let of = each.asked.iter().filter(|of| of.gave == gave);
            of.map(|of| of.bytes).sum()
        };
        let cache = sum(true);
        First {
            who: if cache > 0 { Who::Groups } else { Who::None },
            cache,
            short: sum(false),
            leads: each.leads,
            groups: each.asked,
        }
    }

    /// The leads as they follow why the ask was made.
    fn led(&self) -> String {
        let led = |led: String, lead: &String| led + ", " + lead;
        self.leads.iter().fold(String::new(), led)
    }

    /// Who gave idle cache, and how much, for a line: the jobs slice
    /// `bytes` of its own, or each group what was asked of it, in the
    /// order asked.
    fn gave(&self, bytes: u64) -> String {
        if self.who != Who::Groups {
            return format!("{JOBS} gave back {} MiB of idle cache", mib(bytes));
        }
        let gave = self.groups.iter().filter(|of| of.gave);
        let gave: Vec<String> = gave
            .enumerate()
            .map(|(at, of)| match at {
                0 => format!("{} gave back {} MiB", of.name, mib(of.bytes)),
                _ => format!("{} {} MiB", of.name, mib(of.bytes)),
            })
            .collect();
        let floors = if gave.len() == 1 { "its" } else { "their" };
        format!(
            "{} of idle cache above {floors} floors",
            joined(&gave, "and")
        )
    }

    /// Who gave the plain part, said after what this gave of idle
    /// cache: no one new where the jobs slice itself was the last
    /// named there, of its own or as the last group that gave.
    fn then(&self) -> &'static str {
        let last = self.groups.iter().rfind(|of| of.gave);
        match self.who {
            Who::Groups if last.is_none_or(|of| of.name != JOBS) => "the jobs slice ",
            _ => "",
        }
    }

    /// What the groups under the user's service gave, in bytes.
    fn of_groups(&self) -> u64 {
        match self.who {
            Who::Groups => self.cache,
            _ => 0,
        }
    }
}

/// The jobs slice as it is asked, and the groups beside it.
pub(super) struct Slice {
    /// Its cgroup.
    cgroup: PathBuf,
    /// The groups under the cgroup that holds it, the user's service,
    /// while they are asked for idle cache: none where the slice's
    /// path names nothing over it, or once they can't be listed for
    /// want of leave.
    groups: Option<Groups>,
    /// The groups never asked for their idle cache, by name, whether
    /// or not any group is asked.
    never: Vec<String>,
    tell: Tell,
    /// Whether the kernel takes an ask for cache alone, as far as is
    /// known: it is until the kernel refuses one as no ask at all.
    cache_alone: bool,
    /// When the kernel last said the jobs slice's own idle cache gave
    /// less than was asked of it, and how long from then the cache is
    /// left alone: [`AGAIN`], doubled by each short answer in a row,
    /// up to [`ALONE`]. Counted on a clock that stops while the
    /// machine sleeps, so a sleep is no part of it.
    left_alone: Option<(Instant, Duration)>,
    pub(super) clock: Clock,
}

impl Slice {
    /// The cgroup at `jobs`, asked through `tell` on the machine's
    /// clock.
    pub(super) fn new(jobs: &Path, tell: Tell) -> Slice {
        Slice {
            cgroup: jobs.to_path_buf(),
            groups: None,
            never: Vec::new(),
            tell,
            cache_alone: true,
            left_alone: None,
            clock: Box::new(Instant::now),
        }
    }

    /// Has idle cache asked of the groups under the group that holds
    /// the jobs slice, where its path names one, but those it was
    /// told never to ask, and says which names took effect by that.
    pub(super) fn wide(&mut self) -> &[String] {
        let jobs = self.cgroup.file_name();
        let jobs = jobs.map(|name| name.to_string_lossy().into_owned());
        self.groups = self
            .cgroup
            .parent()
            .filter(|over| !over.as_os_str().is_empty())
            .map(|over| Groups::new(over.to_path_buf(), jobs, &self.never));
        self.unasked()
    }

    /// Never asks the groups named `never` for their idle cache,
    /// whether it is told so before or after it is told to ask the
    /// groups, and says which names took effect by that.
    pub(super) fn never(&mut self, never: &[String]) -> &[String] {
        self.never = never.to_vec();
        if let Some(groups) = &mut self.groups {
            groups.never(never);
        }
        self.unasked()
    }

    /// The groups left unasked by name: none where no group is asked.
    fn unasked(&self) -> &[String] {
        match self.groups {
            Some(_) => &self.never,
            None => &[],
        }
    }

    /// Asks for `bytes` back: of idle cache alone as far as that
    /// goes, and of the jobs slice the plain way for what is left, or
    /// for it all where the cache gave less than was read, can't be
    /// read, or no such ask is taken, or the cache is left alone at
    /// `now` for having given less to the `same` trouble the ask
    /// before was of: the same give-up, or the one this is come back
    /// from. Where the ask is `held`, the plain part is no more than
    /// is left of what the shortfall is sized to after what idle
    /// cache gave, and none where the cache gave that much. Adds the
    /// line that says so, after `why`, to `said`.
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
            if let Some(groups) = &mut self.groups {
                groups.begin();
            }
        }
        let first = self.cache(bytes, now, said);
        let cache = first.cache;
        let rest = bytes.saturating_sub(cache);
        // A short answer doesn't say what the cache gave, so it takes
        // nothing off what the shortfall is sized to.
        let (rest, held) = match held {
            Some(held) if held.to.saturating_sub(cache) < rest => {
                (held.to.saturating_sub(cache), Some(held))
            }
            _ => (rest, None),
        };
        // The plain part follows, but where idle cache was given and
        // under a mebibyte is left to ask for.
        if first.who == Who::None || mib(rest) > 0 {
            return self.plainly(rest, held, first, why, said);
        }
        // Under a mebibyte is left of an ask of the jobs slice's own
        // cache that nothing held, which no line could count, so the
        // cache gave it all. The groups are counted at what each was
        // asked.
        let of_cache = match (first.who, held) {
            (Who::Jobs, None) => bytes,
            _ => cache,
        };
        let (led, gave) = (first.led(), first.gave(of_cache));
        said.push(match held {
            None => format!("{why}{led}, so {gave} to bring it back."),
            Some(held) => format!(
                "{why}{led}, so {gave} to bring it back, and {}was asked for nothing off \
                 cache and programs alike{}.",
                first.then(),
                held.said()
            ),
        });
        Gave {
            met: true,
            of_cache,
            of_groups: first.of_groups(),
            short_cache: first.short,
            plainly: 0,
            groups: first.groups,
        }
    }

    /// Asks for as much of `bytes` as reads as idle cache, alone, and
    /// says what came of it, or why no such ask was made at `now`: of
    /// the groups under the user's service, each above its floors, or
    /// of the jobs slice's own where there are no such groups or none
    /// may be asked, which it adds a line to `said` for, or where the
    /// floors over the groups leave nothing to ask them for, which
    /// the ask's own line says.
    fn cache(&mut self, bytes: u64, now: Instant, said: &mut Vec<String>) -> First {
        if !self.cache_alone {
            return First::none(Some(
                "and the kernel takes no ask for cache alone".to_owned(),
            ));
        }
        // Why the jobs slice's own cache is asked for where groups
        // might have been, for the ask's own line.
        let mut leads = Vec::new();
        if let Some(mut groups) = self.groups.take() {
            let through = Through {
                tell: &mut self.tell,
                clock: &mut self.clock,
            };
            match groups.ask(bytes, now, through, said) {
                Ok(each) if each.askable && !each.held => {
                    self.groups = Some(groups);
                    return First::of(each);
                }
                // The floors over the groups left nothing to ask any
                // of them for, or no group may be asked, each having
                // said why once as it was found. This ask goes on to
                // the jobs slice's own cache, as every ask did before,
                // and the groups are looked at again at the next.
                Ok(each) => {
                    if each.held {
                        leads = each.leads;
                    } else {
                        groups.none(said);
                    }
                    self.groups = Some(groups);
                }
                // What can't be listed for want of leave can't be
                // later: the kernel's leave doesn't change under a
                // running sorter. So the groups are looked for no
                // more, and that is said once.
                Err(unlisted) if floors::lasting(&unlisted) => said.push(format!(
                    "The groups under the user's service can't be listed ({unlisted}), so \
                     idle cache is asked of the jobs slice alone until the sorter starts again."
                )),
                // Any other failure may pass, a service not there yet
                // among them: the groups are looked for again at the
                // next ask.
                Err(unlisted) => {
                    groups.unlisted(&unlisted, said);
                    self.groups = Some(groups);
                }
            }
        }
        let mut first = self.own(bytes, now);
        leads.append(&mut first.leads);
        First { leads, ..first }
    }

    /// Asks the jobs slice for as much of `bytes` as its own
    /// `memory.stat` counts as idle cache, alone, and says what came
    /// of it, or why no such ask was made at `now`.
    fn own(&mut self, bytes: u64, now: Instant) -> First {
        // An ask this soon after the cache gave less would wait on the
        // kernel for the same answer.
        if let Some((then, alone)) = self.left_alone {
            let since = now.saturating_duration_since(then);
            if since < alone {
                return First::none(Some(format!(
                    "and the jobs slice's idle cache gave less {} s ago and is left alone \
                     for {} s from then",
                    since.as_secs(),
                    alone.as_secs()
                )));
            }
        }
        let stat = match fs::read_to_string(self.cgroup.join("memory.stat")) {
            Ok(stat) => stat,
            // A cgroup with no memory.stat has no memory.reclaim either,
            // which the plain ask's own line says.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return First::none(None),
            Err(error) => return First::none(Some(unread(&error.to_string()))),
        };
        let cache = match idle(&stat) {
            Ok(idle) => idle.min(bytes),
            Err(why) => return First::none(Some(unread(&why))),
        };
        if mib(cache) == 0 {
            return First::none(Some(
                "and under a mebibyte of the jobs slice's cache reads as surely idle".to_owned(),
            ));
        }
        let reclaim = self.cgroup.join("memory.reclaim");
        let asked = (self.clock)();
        match (self.tell)(&reclaim, &format!("{cache} swappiness=0")) {
            Ok(()) => {
                self.left_alone = None;
                First {
                    who: Who::Jobs,
                    cache,
                    ..First::none(None)
                }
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
                First {
                    short: cache,
                    ..First::none(Some(format!(
                        "and the jobs slice gave back less than {} MiB of idle cache in {:.1} s",
                        mib(cache),
                        took.as_secs_f64()
                    )))
                }
            }
            // Its answer to words it doesn't know: no ask for cache
            // alone is made of the jobs slice or of any group again.
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                self.cache_alone = false;
                First::none(Some(
                    "and the kernel takes no ask for cache alone".to_owned(),
                ))
            }
            // Anything else the plain ask is likely to meet too, and
            // says for itself if it does.
            Err(error) => First::none(Some(format!(
                "and the jobs slice took no ask for {} MiB of idle cache ({error})",
                mib(cache)
            ))),
        }
    }

    /// Asks the jobs slice, and no other group, for `bytes` back the
    /// plain way, which the kernel shares between cache and programs,
    /// so that no ask takes a page of a program outside the slice.
    /// Adds the line that says so to `said`: after `why` and what
    /// came `first`, and before what the ask was `held` to, where it
    /// was.
    fn plainly(
        &mut self,
        bytes: u64,
        held: Option<Held>,
        first: First,
        why: &str,
        said: &mut Vec<String>,
    ) -> Gave {
        // A reclaim that falls short of the ask says so, having still
        // given back what it could, which is what clears the give-up.
        let told = (self.tell)(&self.cgroup.join("memory.reclaim"), &bytes.to_string());
        let size = mib(bytes);
        let held = held.map(Held::said).unwrap_or_default();
        // Why the ask wasn't for cache first, and what the cache gave.
        let (led, then) = (first.led(), first.then());
        said.push(match (first.who, led.is_empty(), &told) {
            (Who::None, true, Ok(())) => {
                format!("{why}, so the jobs slice gave back {size} MiB to bring it back{held}.")
            }
            (Who::None, true, Err(error)) => {
                format!("{why}, and the jobs slice gave back less than {size} MiB{held}: {error}")
            }
            (Who::None, false, Ok(())) => format!(
                "{why}{led}, so the jobs slice gave back {size} MiB off cache and programs \
                 alike to bring it back{held}."
            ),
            (Who::None, false, Err(error)) => format!(
                "{why}{led}, and the jobs slice gave back less than {size} MiB off cache and \
                 programs alike{held}: {error}"
            ),
            (_, _, Ok(())) => format!(
                "{why}{led}, so {} and {then}{size} MiB more off cache and programs alike to \
                 bring it back{held}.",
                first.gave(first.cache)
            ),
            (_, _, Err(error)) => format!(
                "{why}{led}, so {}, and {then}less than {size} MiB more off cache and programs \
                 alike{held}: {error}",
                first.gave(first.cache)
            ),
        });
        Gave {
            met: told.is_ok(),
            of_cache: first.cache,
            of_groups: first.of_groups(),
            short_cache: first.short,
            plainly: bytes,
            groups: first.groups,
        }
    }
}

/// Why no ask is made of the jobs slice's own idle cache where what
/// it holds can't be read, for `why`.
fn unread(why: &str) -> String {
    format!("and the idle cache the jobs slice holds can't be read ({why})")
}
