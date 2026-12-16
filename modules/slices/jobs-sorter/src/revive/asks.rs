//! How one ask of the reviver's is put to the kernel: for idle cache
//! alone first, of each group under the user's service where one may
//! be asked (`src/revive/each.rs`), then of the jobs slice's own, by
//! its own count, for what is still wanted; then of the jobs slice
//! the plain way for what that leaves, and the line that says which
//! group gave what. `src/revive.rs` says why each is so, and when an
//! ask is made.

use super::asked::{JOBS, joined};
use super::each::{Each, Groups, Of, Through};
use super::floors;
use super::mib;
use super::rows::Row;
use crate::lists::{self, Lists};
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
/// nothing maps and no write holds, on a kernel that ranks pages by
/// `lists`: its inactive cache, and under the older lists its active
/// cache with it (`src/lists.rs`), less all that is mapped, dirty or
/// being written back. Those may be the same pages or others, so this
/// is a floor under its idle cache, never more than it, though which
/// pages an ask that size takes is the kernel's to choose. Or why it
/// can't be said.
pub fn idle(stat: &str, lists: Lists) -> Result<u64, String> {
    let figure = |key| lists::stat_of(stat, key);
    Ok(lists
        .cache(stat)?
        .saturating_sub(figure("file_mapped")?)
        .saturating_sub(figure("file_dirty")?)
        .saturating_sub(figure("file_writeback")?))
}

/// How long the look at the groups, or the writes after it, may take
/// before an ask's line says how long it took.
const SLOW: Duration = Duration::from_millis(100);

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

/// What came of the ask for idle cache alone, which the plain part
/// follows and the ask's line says first.
struct First {
    /// Why the ask wasn't for cache first, or what befell it, each in
    /// a line's words, begun «and».
    leads: Vec<String>,
    /// The bytes the jobs slice gave of idle cache by its own count.
    own: u64,
    /// The bytes asked of idle cache that gave less.
    short: u64,
    /// Each group under the user's service that was asked.
    groups: Vec<Of>,
    /// When the ask began, by the slice's clock, and how long the
    /// look at the groups took from then, where groups were looked
    /// at.
    timed: Option<(Instant, Duration)>,
}

impl First {
    /// No ask for idle cache, with `lead` for why, where there is
    /// one to say.
    fn none(lead: Option<String>) -> First {
        First {
            leads: lead.into_iter().collect(),
            own: 0,
            short: 0,
            groups: Vec::new(),
            timed: None,
        }
    }

    /// What the groups under the user's service made of an ask.
    fn of(each: Each) -> First {
        let short = each.asked.iter().filter(|of| !of.gave);
        First {
            short: short.map(|of| of.bytes).sum(),
            leads: each.leads,
            groups: each.asked,
            ..First::none(None)
        }
    }

    /// The leads as they follow why the ask was made.
    fn led(&self) -> String {
        let led = |led: String, lead: &String| led + ", " + lead;
        self.leads.iter().fold(String::new(), led)
    }

    /// What the groups under the user's service gave, in bytes.
    fn of_groups(&self) -> u64 {
        let gave = self.groups.iter().filter(|of| of.gave);
        gave.map(|of| of.bytes).sum()
    }

    /// The bytes idle cache gave, all told.
    fn cache(&self) -> u64 {
        self.of_groups().saturating_add(self.own)
    }

    /// Whether the last group that gave is the jobs slice, so that
    /// what a line says next is of the one it has just named.
    fn ends_on_jobs(&self) -> bool {
        let last = self.groups.iter().rfind(|of| of.gave);
        last.is_some_and(|of| of.name == JOBS)
    }

    /// Who gave idle cache, and how much, for a line that counts
    /// `cache` bytes of it given: each group what was asked of it,
    /// in the order asked, then the jobs slice what is left of that
    /// by its own count. A group is said to have given «above its
    /// floors» only where nothing read across its ask says
    /// otherwise.
    fn gave(&self, cache: u64) -> String {
        let own = cache.saturating_sub(self.of_groups());
        let gave: Vec<&Of> = self.groups.iter().filter(|of| of.gave).collect();
        if gave.is_empty() {
            return format!("{JOBS} gave back {} MiB of idle cache", mib(own));
        }
        // Those asked one after another that read alike share the
        // words that say which.
        let mut named = 0;
        let mut alike = Vec::new();
        for run in gave.chunk_by(|one, other| one.above == other.above) {
            let each = run.iter().map(|of| {
                named += 1;
                match named {
                    1 => format!("{} gave back {} MiB", of.name, mib(of.bytes)),
                    _ => format!("{} {} MiB", of.name, mib(of.bytes)),
                }
            });
            let each: Vec<String> = each.collect();
            let above = match (run.first().is_some_and(|of| of.above), run.len()) {
                (false, _) => "",
                (true, 1) => " above its floors",
                (true, _) => " above their floors",
            };
            alike.push(format!("{} of idle cache{above}", joined(&each, "and")));
        }
        let groups = joined(&alike, "and");
        // Told apart from what it gave above its floors, where it
        // gave as a group too.
        match (mib(own), self.ends_on_jobs()) {
            (0, _) => groups,
            (own, true) => format!("{groups} and {own} MiB of idle cache by its own count"),
            (own, false) => {
                format!("{groups} and {JOBS} {own} MiB of idle cache by its own count")
            }
        }
    }

    /// Who gave the plain part, said after what this gave of idle
    /// cache: no one new where the jobs slice itself was the last
    /// named there, by its own count or as the last group that gave.
    fn then(&self) -> &'static str {
        if self.own > 0 || self.of_groups() == 0 || self.ends_on_jobs() {
            ""
        } else {
            "the jobs slice "
        }
    }

    /// Who was asked for nothing the plain way, said after what this
    /// gave of idle cache: no one new where the jobs slice alone
    /// gave.
    fn spared(&self) -> &'static str {
        let gave = |of: &&Of| of.gave && of.name != JOBS;
        match self.groups.iter().find(gave) {
            Some(_) => "the jobs slice ",
            None => "",
        }
    }
}

/// The jobs slice as it is asked, and the groups beside it.
pub(super) struct Slice {
    /// Its cgroup.
    cgroup: PathBuf,
    /// The groups under the cgroup that holds it, the user's service,
    /// while they are asked for idle cache: none where the slice's
    /// path names nothing over it or no name for it there, or once
    /// they can't be listed for want of leave.
    groups: Option<Groups>,
    /// The groups never asked for their idle cache, by name, whether
    /// or not any group is asked.
    never: Vec<String>,
    tell: Tell,
    /// Whether the kernel takes an ask for cache alone, as far as is
    /// known: it is until the kernel refuses one as no ask at all.
    cache_alone: bool,
    /// When the kernel last said the jobs slice's idle cache gave
    /// less than was asked of it, as a group or by its own count, and
    /// how long from then the cache is left alone: `AGAIN`, doubled
    /// by each short answer in a row, up to `ALONE`. Counted on a
    /// clock that stops while the machine sleeps, so a sleep is no
    /// part of it. The groups take this row while they are asked, so
    /// it is one, whichever way an ask reaches the jobs slice. It
    /// is of short answers alone: a floor in the jobs slice taken
    /// from keeps a row apart, among the groups'.
    left_alone: Option<Row>,
    /// The lists the kernel ranks pages by, which say what a group
    /// counts of idle cache: the generations until it is told other.
    lists: Lists,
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
            lists: Lists::Generations,
            clock: Box::new(Instant::now),
        }
    }

    /// Counts idle cache as a kernel that ranks pages by `lists`
    /// does, the jobs slice's own and each group's, whether it is
    /// told so before or after it is told to ask the groups.
    pub(super) fn counting(&mut self, lists: Lists) {
        self.lists = lists;
        if let Some(groups) = &mut self.groups {
            groups.counting(lists);
        }
    }

    /// Has idle cache asked of the groups under the group that holds
    /// the jobs slice, where its path names one, but those it was
    /// told never to ask, and says which names took effect by that.
    pub(super) fn wide(&mut self) -> &[String] {
        let over = self.cgroup.parent();
        let over = over.filter(|over| !over.as_os_str().is_empty());
        self.under(over.map(Path::to_path_buf))
    }

    /// The same, of the groups under `service`, where there is one:
    /// the jobs slice's parent, but for a case that hands in a
    /// folder that can't be listed while the jobs slice itself
    /// reads, which no real folder is for a reason that may pass.
    pub(super) fn under(&mut self, service: Option<PathBuf>) -> &[String] {
        let jobs = self.cgroup.file_name();
        let jobs = jobs.map(|name| name.to_string_lossy().into_owned());
        self.groups = service.zip(jobs).map(|(over, jobs)| {
            let mut groups = Groups::new(over, jobs, &self.never);
            groups.counting(self.lists);
            groups
        });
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
        let cache = first.cache();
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
        if cache == 0 || mib(rest) > 0 {
            return self.plainly(rest, held, first, why, said);
        }
        // Under a mebibyte is left of an ask that nothing held and
        // the jobs slice's own cache gave the last of, which no line
        // could count, so that cache gave it all. The groups are
        // counted at what each was asked.
        let of_cache = match held {
            None if first.own > 0 => bytes,
            _ => cache,
        };
        let took = self.took(&first);
        let (led, gave) = (first.led(), first.gave(of_cache));
        said.push(match held {
            None => format!("{why}{led}{took}, so {gave} to bring it back."),
            Some(held) => format!(
                "{why}{led}{took}, so {gave} to bring it back, and {}was asked for nothing \
                 off cache and programs alike{}.",
                first.spared(),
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
    /// the groups under the user's service first, each above its
    /// floors, where there are such groups, then of the jobs slice by
    /// its own count for all that is still wanted, whatever became of
    /// the groups' asks. It adds each line said once to `said`.
    fn cache(&mut self, bytes: u64, now: Instant, said: &mut Vec<String>) -> First {
        if !self.cache_alone {
            return First::none(Some(
                "and the kernel takes no ask for cache alone".to_owned(),
            ));
        }
        let mut first = First::none(None);
        // What is left of the jobs slice's own count where it gave as
        // a group at this ask.
        let mut left = None;
        // When the jobs slice's row began, to tell one begun by this
        // ask's own short answer, which its line has said.
        let stood = self.left_alone.as_ref().map(|row| row.then);
        if let Some(mut groups) = self.groups.take() {
            let began = (self.clock)();
            let through = Through {
                tell: &mut self.tell,
                clock: &mut self.clock,
                began,
            };
            groups.lend(self.left_alone.take());
            let each = groups.ask(bytes, now, through, said);
            self.left_alone = groups.back();
            match each {
                Ok(each) => {
                    let timed = Some((began, each.looked));
                    // Where no group may be asked, each has said why
                    // once as it was found; the groups are looked at
                    // again at the next ask.
                    if !each.askable {
                        groups.once.none(said);
                    }
                    left = each.left;
                    first = First {
                        timed,
                        ..First::of(each)
                    };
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
                    groups.once.unlisted(&unlisted, said);
                    self.groups = Some(groups);
                }
            }
        }
        // No ask is less for cache first than one made of the jobs
        // slice alone, which asked for all its own memory.stat counts
        // as idle before anything came off its programs. So whatever
        // the groups made of their asks, met in part, short, held by
        // the floors over them, each with little, refused, gone or
        // none to ask, what is still wanted is asked of the jobs
        // slice's own cache before any of it goes the plain way: the
        // plain ask is made of the jobs slice too, and sees no floor
        // the ask for cache alone would have crossed.
        let of_groups = first.of_groups();
        let wanted = bytes.saturating_sub(of_groups);
        // But where the jobs slice answered short as a group at this
        // very ask: the same file would give the same answer.
        let row = self.left_alone.as_ref();
        let short_now = row.is_some_and(|row| Some(row.then) != stood);
        if mib(wanted) > 0 && !short_now {
            let mut own = self.own(wanted, left, of_groups > 0, now);
            first.own = own.own;
            first.short = first.short.saturating_add(own.short);
            // The groups have said so where they found the jobs slice
            // left alone among them.
            own.leads.retain(|lead| !first.leads.contains(lead));
            first.leads.append(&mut own.leads);
        } else if left.is_some() {
            // The jobs slice met its ask as a group, and the groups
            // gave all that was wanted between them, so its own
            // count is asked for nothing: what an ask met was
            // before any group was asked, which ends the row.
            self.left_alone = None;
        }
        first
    }

    /// Asks the jobs slice for as much of `bytes` as its own
    /// `memory.stat` counts as idle cache, alone, and says what came
    /// of it, or why no such ask was made at `now`. Where it gave as
    /// a group at this ask, no more is asked than is `left` of what
    /// it counted as it was weighed once that is taken off, so the
    /// same cache is not asked for twice; the count as it reads now
    /// may be the less, the kernel having taken what was given off
    /// it, and then holds. Where a group `gave`, little left of the
    /// jobs slice's own is not said: the ask was for cache first.
    ///
    /// The row of the jobs slice's short answers ends here at an ask
    /// it meets by this count, and where it met one as a group at
    /// this ask that leaves under a mebibyte to ask by this count.
    /// As a group under a user's service with no floor it is asked
    /// for all it counts as idle, or all that is wanted, so a row
    /// that only an ask by this count ended would never end there,
    /// and would double across any number of asks met. It doesn't
    /// end where this count is asked after an ask met as a group
    /// and answers short: that ask was for what the floors left,
    /// often little.
    fn own(&mut self, bytes: u64, left: Option<u64>, gave: bool, now: Instant) -> First {
        // An ask this soon after the cache gave less would wait on the
        // kernel for the same answer, whichever way that ask was made.
        let row = self.left_alone.as_ref();
        if let Some(alone) = row.and_then(|row| row.gave_less(JOBS, now)) {
            return First::none(Some(alone));
        }
        let stat = match fs::read_to_string(self.cgroup.join("memory.stat")) {
            Ok(stat) => stat,
            // A cgroup with no memory.stat has no memory.reclaim either,
            // which the plain ask's own line says.
            Err(error) if error.kind() == io::ErrorKind::NotFound => return First::none(None),
            Err(error) => return First::none(Some(unread(&error.to_string()))),
        };
        let cache = match idle(&stat, self.lists) {
            Ok(idle) => left.map_or(idle, |left| idle.min(left)).min(bytes),
            Err(why) => return First::none(Some(unread(&why))),
        };
        if mib(cache) == 0 {
            // Where it met an ask as a group at this ask, that left
            // nothing to ask by this count, and ends the row its
            // short answers began as an ask met by this count does.
            if left.is_some() {
                self.left_alone = None;
            }
            let little = "and under a mebibyte of the jobs slice's cache reads as surely idle";
            return First::none((!gave).then(|| little.to_owned()));
        }
        let reclaim = self.cgroup.join("memory.reclaim");
        let asked = (self.clock)();
        match (self.tell)(&reclaim, &format!("{cache} swappiness=0")) {
            Ok(()) => {
                // An ask the cache meets by this count ends the row
                // its short answers began. The row a floor in the
                // jobs slice began is the groups' and stands: this
                // ask read no floor.
                self.left_alone = None;
                First {
                    own: cache,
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
                self.left_alone = Some(Row::short(now + took, self.left_alone.as_ref()));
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

    /// How long the look at the groups took before this ask's first
    /// write, and how long its writes after that, with the reads
    /// around each, up to now: for the ask's line, from the comma
    /// on, each where it was over [`SLOW`], and nothing where no
    /// group was looked at. A line says the seconds of a short
    /// answer besides; these are of the walk and of answers met too,
    /// which the next look waits on all the same.
    fn took(&mut self, first: &First) -> String {
        let Some((began, looked)) = first.timed else {
            return String::new();
        };
        let since = (self.clock)().saturating_duration_since(began);
        let asks = since.saturating_sub(looked);
        let (looked, asks) = (looked.as_secs_f64(), asks.as_secs_f64());
        let slow = SLOW.as_secs_f64();
        match (looked > slow, asks > slow) {
            (true, true) => {
                format!(", and the look at the groups took {looked:.1} s and the asks {asks:.1} s")
            }
            (true, false) => format!(", and the look at the groups took {looked:.1} s"),
            (false, true) => format!(", and the asks took {asks:.1} s"),
            (false, false) => String::new(),
        }
    }

    /// Asks the jobs slice, and no other group, for `bytes` back the
    /// plain way, which the kernel shares between cache and programs,
    /// so that no ask takes a program's own memory, which no file
    /// backs, outside the slice.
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
        let took = self.took(&first);
        let size = mib(bytes);
        let held = held.map(Held::said).unwrap_or_default();
        // Why the ask wasn't for cache first, and what the cache gave.
        let (led, then, cache) = (first.led(), first.then(), first.cache());
        let plain = led.is_empty();
        let led = led + &took;
        said.push(match (cache > 0, plain, &told) {
            (false, true, Ok(())) => format!(
                "{why}{led}, so the jobs slice gave back {size} MiB to bring it back{held}."
            ),
            (false, true, Err(error)) => format!(
                "{why}{led}, and the jobs slice gave back less than {size} MiB{held}: {error}"
            ),
            (false, false, Ok(())) => format!(
                "{why}{led}, so the jobs slice gave back {size} MiB off cache and programs \
                 alike to bring it back{held}."
            ),
            (false, false, Err(error)) => format!(
                "{why}{led}, and the jobs slice gave back less than {size} MiB off cache and \
                 programs alike{held}: {error}"
            ),
            (true, _, Ok(())) => format!(
                "{why}{led}, so {} and {then}{size} MiB more off cache and programs alike to \
                 bring it back{held}.",
                first.gave(cache)
            ),
            (true, _, Err(error)) => format!(
                "{why}{led}, so {}, and {then}less than {size} MiB more off cache and programs \
                 alike{held}: {error}",
                first.gave(cache)
            ),
        });
        Gave {
            met: told.is_ok(),
            of_cache: cache,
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
