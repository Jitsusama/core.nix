//! Passes on a disk: which are due, how each is run and told, and how a
//! disk rests after one that fell short.

use super::deletes::Spacing;
use super::keeps_now::KeptNow;
use super::relist::row_after;
use super::status::{LastPass, Passing, Status};
use super::{Aim, Guard, Rest, Watched, aim};
use crate::band::{Band, Thresholds};
use crate::clock::Tick;
use crate::config::Source;
use crate::decide::{Decision, Fill};
use crate::disk_reads::{Walk, Walked};
use crate::filesystem::Filesystem;
use crate::host::{FRESH, Reclaim, Scan};
use crate::journal::{Journal, Journaled, Line};
use crate::pace::{Monotonic, Pacer, Probe};
use crate::pass::{End, Goal, Learned, pass};
use crate::pool::pool;
use crate::state::Memory;
use crate::survey::Offer;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;
use std::{fs, io};

/// How long a filesystem rests after a pass that fell short, at first and
/// at most: what was kept is in use or can't be judged, and looking again
/// at once would only find the same and spend a scan saying so. The worse
/// the band, the sooner it looks again, since what's in use there may
/// stop being so any moment and the disk can't wait long.
pub(super) const FIRST_REST: f64 = 60.0;

/// What must have grown idle enough for the band to take, of what a
/// filling or nearly full disk's survey offered, before the disk a second
/// pass in a row found nothing more to clear on surveys again. Each survey reads the
/// metadata of everything it walks: on 1 December, resting an hour each
/// time, seven read 9.3 to 13.5 GB apiece and freed 0.2 to 1.75 GB, as
/// what the band takes ripens by idle time alone and little of it had in
/// an hour. The first such pass rests only a minute, since one that
/// expired generations or a build that ended leaves garbage only the next
/// can take. A filling disk has a tenth of its room or more, and a worse
/// band, or an owner's end, ends the rest at once. A nearly full disk
/// rests so too: on 3 December, resting at most five minutes, ten surveys
/// in six hours read 104 GB and most freed under 250 MB, while the disk
/// still had 148 GiB and a day and a half before it was critically full.
/// A forecast of that band ends its rest as a worse band does.
pub(super) const RIPE_FOR_A_SURVEY: u64 = 1 << 30;

/// The longest an emptied disk rests however little ripens, for
/// what neither ripening nor an owner's end tells of, as a temp file whose
/// maker ended or a source new since the survey: as long as upkeep waits
/// on a healthy disk.
pub(super) const EMPTIED_LONGEST: f64 = crate::decide::UPKEEP_EVERY;

/// How long a filling or nearly full disk a second pass in a row found
/// nothing more to clear on rests, given what the pass was offered there, at `band`:
/// until what `learned` says frees `RIPE_FOR_A_SURVEY` of it has idled
/// into the band's reach, or `EMPTIED_LONGEST`, but never less than
/// `FIRST_REST`. The offers were walked at most `aged` seconds before the
/// rest starts, so as much is taken off: the disk surveys again no later
/// than its offers ripen. Says too whether enough ever ripens, so the
/// journal can tell a rest that waits for it from one that rests the
/// longest for want of it.
pub(super) fn emptied_rest(
    offered: &[Offer],
    band: Band,
    aged: f64,
    learned: &Learned,
) -> (f64, bool) {
    let candidates: Vec<crate::plan::Candidate> = offered
        .iter()
        .map(|offer| offer.candidate.clone())
        .collect();
    let ripe = crate::plan::ripens(&candidates, band, RIPE_FOR_A_SURVEY, |class| {
        learned.ratio(class)
    });
    ripe.map_or((EMPTIED_LONGEST, false), |seconds| {
        ((seconds - aged).clamp(FIRST_REST, EMPTIED_LONGEST), true)
    })
}

/// How many times its own length a whole survey waits before the next,
/// while no disk is worse than filling, and the longest that wait may be.
/// On 27 November surveys reading 15 GB apiece walked for 32 of 50 minutes,
/// each for a reach that ended waiting or an upkeep that freed nothing,
/// and kept the disk busy beside everything Joel ran. Spaced three times
/// their walk, at most half an hour, seven from 05:58 to 09:26 still read
/// 136 GB, walking 15 to 30 minutes each, and none freed more than 1.3 GB.
/// The walk's length stands for what it read, so a survey slowed by a busy
/// disk waits the longer for it and one that read little waits little. A
/// filling disk has a tenth of its room or more, and a worse band, or a
/// forecast of one, waits for none.
pub(super) const SURVEY_SPACING: f64 = 12.0;

/// The longest a survey waits for the one before, however long it walked.
pub(super) const SURVEY_SPACING_LONGEST: f64 = 3.0 * 3600.0;

/// The shortest walk that spaces the next survey at all: one shorter read
/// too little to be worth a wait, and twelve times it is within the minute
/// a guard looks again anyway.
pub(super) const SURVEY_SPACED_FROM: f64 = 5.0;

/// How long after a whole survey that walked `seconds` the next waits, as
/// `SURVEY_SPACING` says.
pub(super) fn survey_spacing(seconds: f64) -> f64 {
    if seconds < SURVEY_SPACED_FROM {
        return 0.0;
    }
    (SURVEY_SPACING * seconds).min(SURVEY_SPACING_LONGEST)
}

/// Keeps in `memory` the emptied rest `watched` has just been given, its
/// end on the wall clock from `at`, its length and its band, or forgets one when it
/// has none, so a restart rests the disk for what's left and no longer.
/// When `ripens` says one began, whether it waits for what ripens, its
/// line goes in `journal`; a failed write is only said, as the rest holds
/// all the same.
fn keep_emptied(
    memory: &mut Memory,
    journal: &mut Journal,
    watched: &Watched,
    ripens: Option<bool>,
    at: f64,
) {
    let Some(rest) = watched.rest.filter(|rest| rest.emptied) else {
        memory.emptied.remove(&watched.path);
        memory.emptied_for.remove(&watched.path);
        memory.emptied_bands.remove(&watched.path);
        return;
    };
    let until = at + rest.seconds;
    memory.keep_band(&watched.path, until, rest.band);
    memory.emptied.insert(watched.path.clone(), until);
    memory
        .emptied_for
        .insert(watched.path.clone(), rest.seconds);
    let Some(ripens) = ripens else {
        return;
    };
    let line = Line::Rest {
        at,
        band: rest.band,
        path: watched.path.clone(),
        seconds: rest.seconds,
        ripens,
    };
    if let Err(error) = journal.write(&line) {
        say!("disk-guard: journalling an emptied disk's rest: {error}");
    }
}

/// Ends `watched`'s rest once it reads healthy, and forgets the emptied
/// rest kept for it in `memory`, so a restart can't bring back a rest the
/// guard that kept it had already ended; whether it forgot one, so the
/// forgetting is saved before a restart reads it.
pub(super) fn healthy_ends_rest(watched: &mut Watched, memory: &mut Memory) -> bool {
    if watched.band != Band::Healthy {
        return false;
    }
    watched.rest = None;
    let forgot_for = memory.emptied_for.remove(&watched.path).is_some();
    let forgot_band = memory.emptied_bands.remove(&watched.path).is_some();
    memory.emptied.remove(&watched.path).is_some() || forgot_for || forgot_band
}

/// When the spacing after the whole survey `surveyed`, its end on the
/// wall clock and its walk's length, ended, on `tick`'s monotonic clock:
/// none while it lasts, where the survey walked too little to space any,
/// or where it is dated after `tick`, as a clock set back leaves it, which
/// spaces nothing.
pub(super) fn spacing_ended(surveyed: Option<(f64, f64)>, tick: &Tick) -> Option<f64> {
    let (ended, seconds) = surveyed?;
    let spacing = survey_spacing(seconds);
    let since = tick.wall - ended - spacing;
    (spacing > 0.0 && tick.wall >= ended && since >= 0.0).then_some(tick.monotonic - since)
}

/// Whether a pass begun at `now` follows in a row the one whose rest ended
/// at `rested`: within `longest` of when it could first go, which is the
/// rest's end, or the end of the survey's spacing that `held` it past
/// that. All on the monotonic clock.
///
/// On 8 December a filling disk's surveys walked about five minutes
/// each, so each spaced the next an hour off, four times the quarter hour
/// a pass may follow its rest by. Counted from the rest's end alone no
/// pass followed in a row, no rest waited for what ripens, and 17 surveys
/// an hour apart read 170 GB to free 7.
pub(super) fn in_a_row(rested: f64, held: Option<f64>, now: f64, longest: f64) -> bool {
    let could_go = held.map_or(rested, |held| held.max(rested));
    now - could_go <= longest
}

/// Whether a pass due as `decision` on a disk in `band` goes past a
/// survey's spacing: one for a disk worse than filling, or forecast to
/// be, as a forecast's pass starts early so it's done before the band
/// arrives.
pub(super) fn pressed(decision: Decision, band: Band) -> bool {
    band > Band::Filling || matches!(decision, Decision::Reach(reach) if reach > Band::Filling)
}

pub(super) fn longest_rest(band: Band) -> f64 {
    match band {
        Band::CriticallyFull => 60.0,
        Band::NearlyFull => 300.0,
        _ => 900.0,
    }
}

/// What marks a line on the error stream as an error for systemd's
/// journal, so `journalctl -p err` finds it. A Mac's log file would show
/// it as written, so there it's left off.
pub(super) const ERROR_LEVEL: &str = if cfg!(target_os = "linux") { "<3>" } else { "" };

// What marks a line as a warning there, kept beside `say!` since a
// survey's notes say theirs too.
pub(super) use crate::WARNING_LEVEL;

/// Says how a pass that took `seconds` went, at `when`, and how it went
/// wrong if it did, where people look: the journal or the Mac's log file,
/// since the guard's own journal is read only by the guard.
pub(super) fn say_pass(
    report: &crate::pass::Report,
    scan: &Scan,
    seconds: f64,
    when: &str,
) -> Option<crate::pass::Failing> {
    if let Some(line) = crate::pass::told(report, seconds, when) {
        say!("{line}");
    }
    if scan.went_unheard() {
        say!(
            "{WARNING_LEVEL}{}",
            crate::pass::unheard_line(scan.unheard(), when)
        );
    }
    let failing = crate::pass::failing(report);
    if let Some(failing) = &failing {
        say!(
            "{ERROR_LEVEL}{}",
            crate::pass::failed_line(failing, report, when)
        );
    }
    failing
}

/// Says no pass is at work in `passing` and in the status `beaten` keeps
/// for the beats to write.
pub(super) fn no_pass_at_work(passing: &mut Option<Passing>, beaten: &Mutex<Option<Status>>) {
    *passing = None;
    if let Some(status) = beaten
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_mut()
    {
        status.passing = None;
    }
}

/// Where the filesystem holding `path`, the pool `device`, is mounted:
/// the highest directory above it still on that pool, which is how a
/// person knows the disk, so a Btrfs pool is named by its topmost mount
/// rather than by whichever subvolume a source lies in. Failing that,
/// `path` itself.
pub(super) fn mounted(path: &Path, device: u64) -> PathBuf {
    let Ok(mut top) = fs::canonicalize(path) else {
        return path.to_owned();
    };
    while let Some(above) = top.parent()
        && pool(above).is_ok_and(|above| above == device)
    {
        top = above.to_owned();
    }
    top
}

impl Guard {
    /// Notes every filesystem a source or the store lies on, keeping what
    /// was seen of those already watched. A user daemon watches the store
    /// when it looks after an account's generations, which free it.
    pub(super) fn watch(&mut self, tick: &Tick) {
        let mut seen = BTreeMap::new();
        let store = (self.config.system.is_some() || self.config.nix.profiles.is_some())
            .then_some(self.config.nix.store.as_path());
        for path in self
            .config
            .sources
            .values()
            .flat_map(Source::under)
            .chain(store)
        {
            let (Ok(meta), Ok(device)) = (fs::metadata(path), pool(path)) else {
                continue;
            };
            if !meta.is_dir() || seen.contains_key(&device) {
                continue;
            }
            let watched = self.watched.remove(&device).unwrap_or_else(|| {
                let at = mounted(path, device);
                let rest = self.emptied_before(tick, &at);
                Watched {
                    path: at,
                    band: Band::Healthy,
                    fill: Fill::default(),
                    space: None,
                    rest,
                    backing: crate::pool::backed_by(path),
                }
            });
            seen.insert(device, watched);
        }
        // A guard started with spent builds unjudged knows only that some
        // disk holds them, so every disk it watches judges its own again;
        // a disk no longer watched has none left here to judge.
        if self.memory.spent_due && self.spent_on.is_empty() {
            self.spent_on = seen.keys().copied().collect();
        }
        self.spent_on.retain(|device| seen.contains_key(device));
        self.memory.spent_due = !self.spent_on.is_empty();
        self.watched = seen;
    }

    /// Marks every disk watched as holding spent builds no pass has judged,
    /// since an owner's trees, or a snapshot's builds, may lie on any.
    pub(super) fn mark_spent(&mut self) {
        self.spent_on = self.watched.keys().copied().collect();
        self.memory.spent_due = !self.spent_on.is_empty();
    }

    /// Notes that the pass on `device` judged what was spent there.
    pub(super) fn judged_spent(&mut self, device: u64) {
        self.spent_on.remove(&device);
        self.memory.spent_due = !self.spent_on.is_empty();
    }

    /// The rest an earlier guard gave the disk mounted at `path`, left
    /// with nothing to clear, for what's left of it now. A rest that
    /// ended, or that reads as longer than it was, as a wall clock set
    /// back would make it, is none; one an earlier guard kept without its
    /// length is held to `EMPTIED_LONGEST`. It comes back in the band it
    /// was given in, so a worse band still ends it; one kept without its
    /// band, with another rest's, or in a band this guard doesn't know or
    /// gives no emptied rest in, comes back as filling's.
    fn emptied_before(&self, tick: &Tick, path: &Path) -> Option<Rest> {
        let left = self.memory.emptied.get(path)? - tick.wall;
        let longest = self
            .memory
            .emptied_for
            .get(path)
            .map_or(EMPTIED_LONGEST, |seconds| seconds.min(EMPTIED_LONGEST));
        (left > 0.0 && left <= longest).then_some(Rest {
            until: tick.monotonic + left,
            seconds: left,
            band: self
                .memory
                .kept_band(path)
                .filter(|band| matches!(band, Band::Filling | Band::NearlyFull))
                .unwrap_or(Band::Filling),
            unvouched: false,
            exhausted: true,
            emptied: true,
            row: 0,
        })
    }

    /// Puts off, at `now`, every pass `due` that walks every source while
    /// the last whole survey's spacing lasts, unless a disk is worse than
    /// filling, or forecast to be within a pass, whose pass walks for them
    /// all: a forecast's pass starts early so it's done before the band
    /// arrives, which a wait would undo. Nor does any wait while one due
    /// holds spent builds no pass has judged. Each is due again at the next
    /// step. The spacing is kept across restarts, as a switch restarts the
    /// guard, and a wall clock set back ends it.
    pub(super) fn space_surveys(&self, now: f64, due: &mut Vec<(u64, Decision, Thresholds)>) {
        let Some((ended, seconds)) = self.memory.surveyed else {
            return;
        };
        if !(0.0..survey_spacing(seconds)).contains(&(now - ended)) {
            return;
        }
        // Builds an owner left go within a minute, however soon after the
        // last survey, so a pass due on a disk holding them unjudged goes,
        // and the survey it brings serves every disk due beside it; only
        // upkeep that's merely due again waits.
        if due
            .iter()
            .any(|(device, ..)| self.spent_on.contains(device))
        {
            return;
        }
        let pressing = due.iter().any(|&(device, decision, _)| {
            self.watched
                .get(&device)
                .is_some_and(|watched| pressed(decision, watched.band))
        });
        if !pressing {
            due.retain(|&(_, decision, _)| decision == Decision::Collect);
        }
    }

    /// Whether what's freed on the watched filesystem `on` is freed on
    /// `device` too, as an image's builds are on the disk it's a file on.
    pub(super) fn backs(&self, device: u64, on: u64) -> bool {
        self.watched
            .get(&on)
            .is_some_and(|watched| watched.backing == Some(device))
    }

    /// Where the images on `device` that `here` offers from are mounted.
    pub(super) fn images(&self, device: u64, here: &[Offer]) -> Vec<PathBuf> {
        let images: BTreeSet<u64> = here
            .iter()
            .map(|offer| offer.device)
            .filter(|&on| on != device)
            .collect();
        images
            .iter()
            .filter_map(|on| self.watched.get(on).map(|watched| watched.path.clone()))
            .collect()
    }

    /// Whether an offer on an image is gone already: its builds are offered
    /// both to its own disk's pass and to the one beneath it, and the first
    /// of the two in a round may have taken it.
    pub(super) fn taken(&self, offer: &Offer) -> bool {
        self.watched
            .get(&offer.device)
            .is_some_and(|watched| watched.backing.is_some())
            && crate::survey::gone(&offer.candidate, &self.tried)
    }

    /// Keeps what the next reach on `device` skips, by how the pass for
    /// `decision` there `end`ed, as `pass::skipped_after` says.
    pub(super) fn note_reached_short(&mut self, device: u64, decision: Decision, end: &End) {
        let skipped = self.reached_short.remove(&device);
        if let Some(skipped) = crate::pass::skipped_after(skipped, decision, end, &self.tried) {
            self.reached_short.insert(device, skipped);
        }
    }

    /// Walks every source, keeping when the walk ended and how long it
    /// took, for the next one's spacing, and the survey for a plan to read.
    /// One a stop or a failure cut short is spaced by what it walked too:
    /// a switch is likelier than not to land in a half-hour walk, and the
    /// guard it starts would otherwise walk again at once. Its memory is
    /// saved then, as the step it ends saves nothing; not over a damaged
    /// one, which the next full save sets aside first.
    fn survey_whole(&mut self, tick: &Tick) -> io::Result<(Scan, Vec<Offer>, Walked)> {
        let started = Instant::now();
        let (scan, offers, walked) = self.offers(tick, None).inspect_err(|_| {
            let ended = tick.wall + self.stepped.elapsed().as_secs_f64();
            self.memory.surveyed = Some((ended, started.elapsed().as_secs_f64()));
            if !self.damaged
                && let Err(error) = crate::state::save(&self.memory_path, &self.memory)
            {
                say!("disk-guard: keeping when a survey cut short ended: {error}");
            }
            self.end_passing();
        })?;
        let ended = tick.wall + self.stepped.elapsed().as_secs_f64();
        self.memory.surveyed = Some((ended, walked.seconds));
        self.say_ledgers();
        self.say_unoffered();
        // Kept for a plan to read; one that can't be kept only means the
        // next plan surveys for itself.
        let kept = crate::surveyed::Surveyed::new(tick.wall, &offers);
        if let Err(error) = crate::surveyed::save(self.state(), &kept) {
            say!("disk-guard: keeping the survey: {error}");
        }
        // Kept for the guard after a restart; one that can't be kept only
        // means its first survey walks everything again.
        if let Err(error) = self.sizes.save(self.state()) {
            say!("disk-guard: keeping the survey's sizes: {error}");
        }
        Ok((scan, offers, walked))
    }

    /// Surveys once and runs each filesystem's pass over what lies on it.
    pub(super) fn passes(
        &mut self,
        tick: &Tick,
        due: &[(u64, Decision, Thresholds)],
    ) -> io::Result<()> {
        self.tried.clear();
        // Read before this step's survey replaces it: the spacing that
        // held these passes off until now, if one did.
        let spaced_until = spacing_ended(self.memory.surveyed, tick);
        // Garbage alone needs no survey, which walks every source.
        let (mut scan, offers, surveyed) = if due
            .iter()
            .all(|(_, decision, _)| *decision == Decision::Collect)
        {
            let me = std::process::id();
            let scan = Scan::new(&self.processes, Path::new("/proc/locks"), me, FRESH);
            (scan, self.garbage_offers(tick), None)
        } else {
            // A survey can walk for most of an hour before any judging, so
            // the first disk it's for is told as at work from its start.
            let first = due.iter().find_map(|&(device, decision, _)| {
                let watched = self.watched.get(&device)?;
                (decision != Decision::Collect).then(|| (watched.path.clone(), aim(decision, None)))
            });
            if let Some((path, aimed)) = first {
                self.tell_passing(tick, &path, aimed.band, aimed.why);
            }
            let (scan, offers, walked) = self.survey_whole(tick)?;
            (scan, offers, Some(walked))
        };
        for &(device, decision, thresholds) in due {
            if !self.watched.contains_key(&device) {
                continue;
            }
            // A disk short of room is offered too what an image on it holds
            // that the band would take: on one laptop on 12 November the
            // cargo build disk held 28 GiB of the system disk, and its own
            // passes came only once the image itself filled.
            let reaching = matches!(decision, Decision::Reach(_));
            // Only a reach that its length can cut skips what a cut one
            // judged: one at a worse band runs on, sees every offer, and so
            // never calls a disk exhausted over offers it wasn't shown.
            let judged = match decision {
                Decision::Reach(band) if band <= Band::Filling => self.reached_short.get(&device),
                _ => None,
            };
            let here: Vec<Offer> = offers
                .iter()
                .filter(|offer| {
                    offer.device == device || reaching && self.backs(device, offer.device)
                })
                .filter(|offer| !self.taken(offer))
                .cloned()
                .collect();
            let afresh = crate::pass::judged_all(&here, judged, |offer| &offer.candidate.path);
            // Every offer on the disk ripens, whether this pass skips what a
            // cut one judged or not.
            let ripening = here.clone();
            let here = crate::pass::left_to_judge(&here, judged, |offer| &offer.candidate.path);
            if afresh {
                self.reached_short.remove(&device);
            }
            let offered = if decision == Decision::Collect {
                self.collect_offers(tick.wall)
            } else {
                Vec::new()
            };
            let aimed = aim(decision, surveyed);
            let end = self.pass_on(tick, device, &here, aimed, thresholds, &mut scan);
            // Taken after every pass, so one disk's answer isn't another's.
            let relisting = self.told_relisting(device, &scan);
            let uncounted = self.spared(device, &end, &scan);
            scan.take_relisting();
            if decision == Decision::Collect {
                self.rest_collect(tick.wall + self.stepped.elapsed().as_secs_f64(), &offered);
            }
            self.note_reached_short(device, decision, &end);
            let Decision::Reach(band) = decision else {
                continue;
            };
            let unheard = scan.went_unheard();
            // From when the pass ended, on the step's clock: one ran 24
            // minutes on 25 November, and a rest counted from its start was
            // over before it ended.
            let since = self.stepped.elapsed().as_secs_f64();
            if let Some(watched) = self.watched.get_mut(&device) {
                let unvouched = unheard && !watched.rest.is_some_and(|rest| rest.unvouched);
                // A pass that gave way to a disk shorter of room, to a
                // stop or to its own length fell short of nothing; its disk
                // is due again.
                let fell_short = !matches!(end, End::Reached | End::Stopped | End::Unfinished);
                // One that couldn't ask the system daemon found nothing
                // left only for want of its word, which comes back in a
                // minute or two. Nor has one that ran out while Nix's
                // garbage is listed again, here or by the system daemon it
                // asked, which that listing may yet name: on 7 December
                // two such passes rested a disk six hours. A few in a row
                // only, though: a failed listing rests hours with its ask
                // standing, any account can keep one asked for, and a
                // nearly full disk surveys at every pass.
                let ran_out = matches!(end, End::Exhausted) && !unheard;
                let exhausted = ran_out && !uncounted;
                // Filling or nearly full only: a healthy disk's rest goes at
                // its next measure, so a long rest promised there would never
                // hold, and a critically full one can't wait. Nor a
                // forecast's pass, reaching past the band the disk is in, as
                // the band it's forecast to reach is near. In a row only when
                // it began within the longest rest of when it could first
                // go: one after hours of holding off judges what those hours
                // built. A survey's spacing holds off only a pass that isn't
                // pressed, and a pressed one counts from its rest's end.
                let held = spaced_until.filter(|_| !pressed(decision, watched.band));
                let emptied = exhausted
                    && watched.rest.is_some_and(|rest| {
                        rest.exhausted
                            && in_a_row(rest.until, held, tick.monotonic, longest_rest(band))
                    })
                    && band <= watched.band
                    && matches!(watched.band, Band::Filling | Band::NearlyFull);
                let ripens = (fell_short && emptied)
                    .then(|| emptied_rest(&ripening, band, since, &self.memory.learned));
                let doubled = watched.rest.map_or(FIRST_REST, |rest| {
                    (rest.seconds * 2.0).min(longest_rest(band))
                });
                watched.rest = fell_short.then(|| {
                    let seconds = ripens.map_or(doubled, |(seconds, _)| seconds);
                    Rest {
                        until: tick.monotonic + since + seconds,
                        seconds,
                        band,
                        unvouched,
                        exhausted,
                        emptied,
                        row: row_after(watched.rest, ran_out, relisting, emptied),
                    }
                });
                keep_emptied(
                    &mut self.memory,
                    &mut self.journal,
                    watched,
                    ripens.map(|(_, ripens)| ripens),
                    tick.wall + since,
                );
            }
        }
        Ok(())
    }

    /// Says no pass is at work, in the status the beats write as well, so
    /// a step that fails before its next status leaves none told.
    pub(super) fn end_passing(&mut self) {
        no_pass_at_work(&mut self.passing, &self.beaten);
    }

    /// Ends the telling of a clear, or of a producers' or ended trees'
    /// pass, and writes the status again, since a held disk's waiting is
    /// judged by whether a pass is told on it: the status the clear left
    /// says it neither waits nor clears.
    pub(super) fn stop_telling(&mut self, tick: &Tick) {
        self.end_passing();
        // Its passes are over, run or not, so a later one in this step on
        // the same disk journals its own start.
        self.started.clear();
        if let Err(error) = self.write_status(tick.wall) {
            say!("disk-guard: writing the status after a pass's telling: {error}");
        }
    }

    /// Runs a pass over what lies on the watched filesystem `device` and
    /// journals it.
    pub(super) fn pass_on(
        &mut self,
        tick: &Tick,
        device: u64,
        here: &[Offer],
        Aim {
            band,
            goal,
            why,
            surveyed,
        }: Aim,
        thresholds: Thresholds,
        scan: &mut Scan,
    ) -> End {
        let Some(Spacing {
            path,
            band: measured,
            spaced,
            resting,
            little,
        }) = self.deletes_on(tick, device, band, why)
        else {
            return End::Exhausted;
        };
        // Told before it starts, since each beat as it works writes the
        // status again as it was, and a pass can judge for hours.
        self.tell_passing(tick, &path, band, why);
        let candidates: Vec<_> = here.iter().map(|offer| offer.candidate.clone()).collect();
        let started = Instant::now();
        let walk = Walk::start();
        let since = self.stepped;
        let gentle = band < Band::NearlyFull;
        let pacer = Rc::new(RefCell::new(self.pacer(&path, band, thresholds)));
        let images = self.images(device, here);
        let reclaimer = Reclaim::new(here, scan)
            .during(band)
            .spacing_deletes(spaced, resting, little)
            .paced(Rc::clone(&pacer))
            .giving_way(self.elsewhere(device))
            .hearing(Arc::clone(&self.uses));
        let reclaimer = if gentle {
            reclaimer.gently()
        } else {
            reclaimer
        };
        let mut reclaim = Journaled {
            inner: KeptNow::new(reclaimer, self, here),
            journal: &mut self.journal,
            roots: here
                .iter()
                .map(|offer| (offer.candidate.path.clone(), offer.action.root().to_owned()))
                .collect(),
            at: tick.wall,
            since,
            band,
        };
        // A pass that can wait waits for the filesystem's own commits; one
        // that can't asks for them. Either beats while it waits.
        let disk = Filesystem::new(&path)
            .after(images)
            .paced(Rc::clone(&pacer));
        let mut disk = if gentle { disk.patient() } else { disk };
        let report = pass(
            &mut disk,
            &mut reclaim,
            &candidates,
            &thresholds,
            band,
            goal,
            &mut self.memory.learned,
        );
        // Only these two fields, as what reclaims still holds the journal.
        no_pass_at_work(&mut self.passing, &self.beaten);
        let held = reclaim.inner.take_held();
        let collected = reclaim.inner.inner.take_collected();
        let given_up = collected.given_up.clone();
        let answer = self.after_deletes(tick, (device, measured, why), collected, &report.end);
        // Only `passes` hands a pass a survey of every source: a producers'
        // or a clear's walks just their own, so it judges nothing else.
        let whole = surveyed.is_some() && matches!(goal, Goal::Upkeep | Goal::Reach);
        self.learn_from_pass(tick, device, (goal, why, whole), &report, scan, started);
        self.note_actions(here, &report.actions, (tick.wall, &given_up), &held);
        let end = self.ended(device, why, &report.end, scan);
        let seconds = started.elapsed().as_secs_f64();
        let failing = say_pass(&report, scan, seconds, &crate::clock::stamp(tick.wall));
        // A journal on a full disk is told of and the step goes on, as each
        // action's line already does, so the other disks still get their
        // passes and this one's rest is still noted.
        let line = Line::Pass {
            at: tick.wall,
            band: report.band,
            end: end.clone(),
            freed: report.freed,
            seconds,
            why: why.word(),
            offered: here.len(),
            judged: report.actions.len(),
            surveyed: surveyed.map(|walked| walked.seconds),
            read: walk.end().read,
            survey_read: surveyed.and_then(|walked| walked.read),
        };
        if let Err(error) = self.journal.write(&line) {
            say!("disk-guard: journalling a pass: {error}");
        }
        self.started.remove(&path);
        let last = LastPass {
            at: tick.wall,
            path,
            band: report.band,
            end,
            freed: report.freed,
            failing,
        };
        if last.failing.is_some() {
            self.failed = Some(last.clone());
        } else if self.failed.as_ref().is_some_and(|failed| {
            failed.path == last.path && (last.freed > 0 || last.band < Band::Filling)
        }) {
            self.failed = None;
        }
        self.last = Some(last);
        // After the pass's own line, and told of rather than returned when
        // refused, as a full disk's journal does: the pass has done its
        // work, so they cost it neither its record nor the rest of the step.
        self.journal_replaced(here, &report, tick.wall);
        answer.unwrap_or(report.end)
    }

    /// The pacer for a pass in `band` on the filesystem at `path`. Until
    /// the disk is nearly full it rests between batches, feeling the disk through a probe
    /// beside the guard's state when that lies on the same filesystem, and
    /// hurries once the disk becomes nearly full; from then on it never
    /// rests. Either keeps the status file's heartbeat.
    pub(super) fn pacer(&self, path: &Path, band: Band, thresholds: Thresholds) -> Pacer {
        let clock = Box::new(Monotonic::new());
        if band >= Band::NearlyFull {
            return Pacer::hurried(clock, self.beating());
        }
        let watched = path.to_owned();
        let pressed = move || {
            crate::sys::space(&watched)
                .is_ok_and(|space| thresholds.band(&space, band) >= Band::NearlyFull)
        };
        Pacer::paced(
            self.config.pacing,
            clock,
            self.probe(path),
            self.beating(),
            Box::new(pressed),
        )
    }

    /// A probe in the guard's state directory, when that lies on the same
    /// filesystem as `path`. Only on Linux: a Mac's sync flushes the drive's
    /// own cache, which a probe once a second has no business doing.
    pub(super) fn probe(&self, path: &Path) -> Option<Box<dyn Probe>> {
        if cfg!(not(target_os = "linux")) {
            return None;
        }
        let state = self.memory_path.parent()?;
        if pool(state).ok()? != pool(path).ok()? {
            return None;
        }
        match crate::pace::SyncedWrite::open(state, "probe") {
            Ok(probe) => Some(Box::new(probe)),
            Err(error) => {
                say!("disk-guard: opening its probe: {error}");
                None
            }
        }
    }
}
