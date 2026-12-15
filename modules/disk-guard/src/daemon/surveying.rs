//! Surveys: walking a disk's sources for offers, and learning from what
//! a pass did with them.

use super::quest_trees::{held_trees, mark_lived, pinned_trees, spent_trees};
use super::revived::{GaveUp, judged};
use super::unrecorded::also_on;
use super::{Guard, Why, held_off};
use crate::band::{Band, Thresholds};
use crate::clock::Tick;
use crate::config::{Config, Source};
use crate::disk_reads::{Walk, Walked};
use crate::giving_way::{Elsewhere, GivingWay, beside};
use crate::holders::Taken;
use crate::host::{FRESH, Scan};
use crate::journal::Line;
use crate::pass::{Acted, End, Goal, Outcome, Report};
use crate::plan::Class;
use crate::survey::{Action, Offer, World, survey};
use crate::{finished, garbage};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::{fs, io};

/// The weight each timed pass carries against those before it.
pub(super) const PASS_WEIGHT: f64 = 0.3;

/// How soon upkeep comes again when it kept something only the system
/// daemon could have vouched for, and couldn't be asked. A switch restarts
/// both daemons, so the user's upkeep can begin while the system's is down;
/// ten minutes lets it come back. Only once in a row: on 27 November the
/// system daemon, busy with its own passes, went unheard upkeep after
/// upkeep, and each came back for another walk of 15 GB. It walks every
/// source as any upkeep does, so it waits out a survey's spacing too,
/// coming later than this when the last survey walked for long.
pub(super) const UNHEARD_AGAIN: f64 = 600.0;

/// When the soonest build offered in a pinned snapshot, not yet spent, or
/// the soonest older build there, will have gone an hour unused. One a
/// build ran in or a session sat in, which the survey kept or couldn't
/// spend, is looked at again an hour on, since it may be done by then.
pub(super) fn snapshot_spends(
    offers: &[Offer],
    kept: &[(PathBuf, crate::activity::Use)],
    snapshots: &[PathBuf],
    now: f64,
) -> Option<f64> {
    let pinned = |dir: &Path| snapshots.iter().any(|tree| dir == tree);
    let hour = crate::trees::SNAPSHOT_UNUSED;
    let offered = offers
        .iter()
        .map(|offer| &offer.candidate)
        .filter(|candidate| {
            matches!(
                candidate.class,
                Class::Target | Class::Install | Class::Replaced
            ) && !candidate.spent
                && candidate.checkout.as_deref().is_some_and(pinned)
        })
        .map(|candidate| {
            if candidate.occupied {
                now + hour
            } else {
                now + (hour - candidate.idle).max(0.0)
            }
        });
    let busy = kept
        .iter()
        .filter(|(tree, _)| snapshots.iter().any(|snapshot| tree.starts_with(snapshot)))
        .map(|_| now + hour);
    offered.chain(busy).reduce(f64::min)
}

/// Each of `here`'s offers under what tells its candidate from every
/// other, its path and its kind, the first of a key standing: what a
/// pass did is found among them at once. Searched for each action, a
/// pass over tens of thousands of offers was quadratic as it ended.
fn by_key(here: &[Offer]) -> HashMap<crate::plan::Key, &Offer> {
    let mut offers = HashMap::with_capacity(here.len());
    for offer in here {
        offers.entry(offer.candidate.key()).or_insert(offer);
    }
    offers
}

/// How many replaced builds a pass took from each target among `here`'s
/// offers, and their bytes.
pub(super) fn replaced_taken(here: &[Offer], actions: &[Acted]) -> BTreeMap<PathBuf, (u64, u64)> {
    let offers = by_key(here);
    let mut taken: BTreeMap<PathBuf, (u64, u64)> = BTreeMap::new();
    for acted in actions {
        if acted.outcome != Outcome::Reclaimed {
            continue;
        }
        let offered = offers.get(&acted.key()).copied();
        if let Some(Offer {
            candidate,
            action: Action::Build { target, .. },
            ..
        }) = offered
        {
            let (count, bytes) = taken.entry(target.clone()).or_default();
            *count += 1;
            *bytes += candidate.size;
        }
    }
    taken
}

/// Why a clear of `path` is held off by `keeps`, when it is: the first
/// by name of the keeps on, around or inside it, and how many more.
/// One of podman's prunes leaves its storage's `volumes` alone, so no
/// keep inside that holds it. A path that is itself a link is judged
/// where it lies as well as where it points: a store root lies in its
/// tree and points into the store, where no keep on the tree reaches.
pub(super) fn why_held(keeps: &crate::keeps::Keeps, path: &Path, podman: bool) -> Option<String> {
    held_where_it_points(keeps, path, podman)
        .or_else(|| held_at(keeps, &where_it_lies(path), podman))
}

/// Why a clear where `path` points is held off, a link at its end
/// followed: how a command's folder is judged by the name its
/// configuration gives it. The command clears where that points and
/// leaves the link, so a keep around the link alone holds nothing of
/// it; judged where the link lies too, a pass held the command its
/// survey had offered, at every pass.
pub(super) fn held_where_it_points(
    keeps: &crate::keeps::Keeps,
    path: &Path,
    podman: bool,
) -> Option<String> {
    let points = fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    held_at(keeps, &points, podman)
}

/// `path` with the folder holding it resolved but not the path itself,
/// which is where a link lies whatever it points at.
pub(super) fn where_it_lies(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) => fs::canonicalize(folder).map(|folder| folder.join(name)),
        _ => fs::canonicalize(path),
    }
    .unwrap_or_else(|_| path.to_owned())
}

/// What a keep would hold of `offer`: the folder a keep on, around or
/// inside holds it by, whether it is one of podman's prunes, and the
/// command's name when it is a command. None for a producer whose
/// command leaves its folder's files alone, which no keep holds. A
/// survey and a pass that takes the offer judge it by the same.
pub(super) fn what_a_keep_holds<'a>(
    config: &Config,
    offer: &'a Offer,
) -> Option<(&'a Path, bool, Option<&'a String>)> {
    let class = offer.candidate.class;
    let (path, command) = match &offer.action {
        Action::Run { source, .. }
            if matches!(class, Class::Producer { .. }) && config.leaves_files(source) =>
        {
            return None;
        }
        Action::Run { root, source, .. } => (root.as_path(), Some(source)),
        _ => (offer.candidate.path.as_path(), None),
    };
    Some((path, matches!(class, Class::Podman { .. }), command))
}

/// Why a clear of the folder `resolved` is held off, as `why_held`
/// says it: the folder named with its links resolved, as keeps name
/// theirs.
pub(super) fn held_at(
    keeps: &crate::keeps::Keeps,
    resolved: &Path,
    podman: bool,
) -> Option<String> {
    let volumes = podman.then(|| resolved.join("volumes"));
    let left = |kept: &Path| volumes.as_ref().is_some_and(|left| kept.starts_with(left));
    let mut holding = crate::keeps::touching(keeps, resolved).filter(|kept| !left(kept));
    let kept = holding.next()?;
    Some(crate::survey::held_by(kept, holding.count()))
}

/// Whether a pass says how long reaching for room takes. One that ends
/// waiting or at a stop ends in moments, not when its work is done, and so
/// does one that reclaimed nothing, as on a disk with nothing to clear, a
/// forecast's past its target, or one whose every find was kept: learned,
/// each drew the forecast's lead toward its floor. A reach that deleted a
/// batch and then waits is left out too, on purpose: it took real time,
/// but not the time its work needs, and so is one its length cut short,
/// which would draw the lead toward that length. An asked collection
/// reaches only for generations and garbage, so it says nothing of a
/// whole reach.
pub(super) fn teaches_pass_length(goal: Goal, why: Why, report: &Report) -> bool {
    goal == Goal::Reach
        && !matches!(why, Why::Collect)
        && report
            .actions
            .iter()
            .any(|acted| matches!(acted.outcome, Outcome::Reclaimed))
        && !matches!(report.end, End::Waiting | End::Stopped | End::Unfinished)
}

/// Whether a delete failed for garbage that came alive since the listing.
pub(super) fn stale(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Failed(why) if garbage::stale(why))
}

/// Whether a pass run for `why`, aimed at `aimed` on a disk measured
/// in `measured`, gives way to a writers' hold begun since it started:
/// where a hold that stood would have kept it from starting, so each
/// is judged as its own gate judges it. A step keeps a reach, an
/// upkeep and the garbage's own off by the disk as measured, whatever
/// band a forecast aims the reach at; an account's collect is kept off
/// by the band it asked in; producers with news and an ended tree's
/// wait for any hold; and a clear somebody asked for heeds none.
pub(super) fn heeds(why: Why, aimed: Band, measured: Band) -> bool {
    match why {
        Why::Clear => false,
        Why::Producers | Why::Ended => true,
        Why::Collect => held_off(true, aimed),
        Why::Reach | Why::Upkeep | Why::Garbage => held_off(true, measured),
    }
}

/// When upkeep was last done, and whether it went unheard, once one more
/// upkeep pass of a step at `wall` ends: `retry`, so it comes again soon,
/// when the pass `kept` what only an unheard system daemon could vouch
/// for, unless the upkeep `before` the step had gone unheard already, and
/// `wall` otherwise. None leaves the retry an earlier pass of the step set.
pub(super) fn upkept_after(
    upkept: Option<f64>,
    (wall, retry): (f64, f64),
    before: bool,
    kept: bool,
) -> Option<(f64, bool)> {
    if upkept == Some(retry) {
        return None;
    }
    let again = kept && !before;
    Some((if again { retry } else { wall }, again))
}

/// What a survey told to stop answers. A walk a stop cut short found
/// only part of what's there, and a checkout it never reached would look
/// gone, so nothing is taken.
fn stopped() -> io::Error {
    io::Error::new(
        io::ErrorKind::Interrupted,
        "told to stop during the survey, so it takes nothing",
    )
}

/// What a whole survey offered, as the holders' check reads it: each
/// offer's path, its size, and whether a pass would clear it now.
fn offered(offers: &[Offer]) -> crate::holders::Offers {
    crate::holders::Offers::new(
        offers
            .iter()
            .map(|offer| crate::holders::Offered {
                path: offer.candidate.path.clone(),
                kind: offer.candidate.class.kind(),
                size: offer.candidate.size,
                now: crate::plan::clears(&offer.candidate),
            })
            .collect(),
    )
}

impl Guard {
    /// What reads this machine's processes for `me`, vouched for by the
    /// system daemon under every source's roots when there is one.
    pub(super) fn scan(&self, me: u32) -> Scan {
        let scan = Scan::new(&self.processes, Path::new("/proc/locks"), me, FRESH);
        let Some(socket) = &self.system else {
            return scan;
        };
        let roots: Vec<PathBuf> = self
            .config
            .sources
            .values()
            .flat_map(Source::under)
            .map(Path::to_owned)
            .collect();
        scan.vouched_by(socket, &roots)
    }

    /// Every process, scanned for the pass to judge by, and what every
    /// source offers.
    /// What the sources offer now, or with `part`, only what its sources
    /// offer, for a clear or a producer with news: a survey of that part
    /// leaves what the holders say of the rest as the last whole one did.
    /// With it, how long the survey took and what it read from disk, for
    /// each pass it serves to journal, since a pass's own leave out this
    /// walk.
    pub(super) fn offers(
        &mut self,
        tick: &Tick,
        part: Option<&Config>,
    ) -> io::Result<(Scan, Vec<Offer>, Walked)> {
        self.offers_within(tick, part, None)
    }

    /// What `offers` answers, but with `only`, each root walked only
    /// within those folders, as a tree's end surveys just that tree.
    pub(super) fn offers_within(
        &mut self,
        tick: &Tick,
        part: Option<&Config>,
        only: Option<&[PathBuf]>,
    ) -> io::Result<(Scan, Vec<Offer>, Walked)> {
        let walk = Walk::start();
        let (scan, offers) = self.survey(tick, part, only)?;
        Ok((scan, offers, walk.end()))
    }

    /// What `offers_within` answers, untimed, for the sources `part` names,
    /// or all of them, each root walked within `only` when it's given.
    fn survey(
        &mut self,
        tick: &Tick,
        part: Option<&Config>,
        only: Option<&[PathBuf]>,
    ) -> io::Result<(Scan, Vec<Offer>)> {
        let me = std::process::id();
        let mut scan = self.scan(me);
        let processes = scan.processes()?.to_vec();
        self.unread = (
            processes.iter().filter(|process| !process.readable).count(),
            scan.unheard().map(str::to_owned),
        );
        let boot = crate::sys::boot(Path::new("/proc/stat"))?;
        let parks = self.parks(&boot, tick);
        let (uses, (short, calm)) = (self.uses_now(), self.short_and_calm(part.is_none()));
        let (predicates, answers) = (&self.predicates, &mut self.answers);
        // A tree a finished quest cut is finished with it, whatever its
        // branch says: its builds were the quest's. So is one nobody holds
        // any more, its builds having been its holders'. A pid holds its
        // tree only while it runs as the process that started then; one
        // that can't be read can't be ruled out, so holds it. A tree held
        // is never finished, whatever its branch or its quest says.
        let running = |pid: u32, started: f64| {
            processes.iter().any(|process| {
                let since = boot.wall + crate::units::float(process.start_ticks) / boot.ticks;
                process.pid == pid && (!process.readable || (since - started).abs() <= 2.0)
            })
        };
        let listed = &mut self.memory.quests_listed;
        let trees = spent_trees(&self.config, running, (&tick.boot, &boot), &parks, listed);
        self.said.surveyed(&trees);
        let held = held_trees(&self.config, running, &parks);
        let snapshots = pinned_trees(&self.config);
        // A build's checkout is its sources' git top, which is the path a
        // snapshot's record names; a checkout nested inside one is its own.
        let pinned = |dir: &Path| snapshots.iter().any(|tree| dir == tree);
        let mut finished = |dir: &Path| {
            if held.iter().any(|tree| dir.starts_with(tree)) {
                return false;
            }
            if trees.spends(dir) {
                return true;
            }
            let Some(checkout) = finished::read(dir) else {
                return false;
            };
            let Some(predicate) = finished::predicate_for(predicates, &checkout.remote) else {
                return false;
            };
            // Asked afresh each time, before what's remembered of its head:
            // a merged head stays merged while someone goes on editing.
            if finished::changed(dir) {
                return false;
            }
            answers.finished(dir, &checkout.head, tick.wall, || {
                finished::ask(predicate, dir, &checkout)
            })
        };
        self.sizes.began(tick.wall);
        let mut world = World {
            processes: &processes,
            me,
            // SAFETY: geteuid only reads the process's own credentials.
            uid: unsafe { libc::geteuid() },
            home: self.home.as_deref(),
            boot,
            awake: &self.memory.awake,
            now: tick.wall,
            finished: &mut finished,
            pinned: &pinned,
            ran: &self.memory.ran,
            said: &self.memory.said,
            uses: &uses,
            kept: Vec::new(),
            ledger_notes: std::cell::RefCell::default(),
            unoffered: std::cell::RefCell::default(),
            counted: std::cell::RefCell::default(),
            sizes: std::cell::RefCell::new(std::mem::take(&mut self.sizes)),
            walked: 0,
            spared: 0,
            reads: crate::survey::Reads::default(),
            only,
            // Every walk that finished is whole, in a survey of part of
            // the sources or one a stop ended later, so all are kept; but
            // one walked within `only`, which keeps none.
            marks: &mut self.marks,
            pressed: &short,
            calm: &calm,
            unread: Vec::new(),
            parks: &parks,
            parked: (0, Vec::new()),
            stop: &*self.stop,
        };
        let mut offers = survey(part.unwrap_or(&self.config), &mut world);
        let (kept, mut sizes) = (std::mem::take(&mut world.kept), world.sizes.take());
        let (ledger_notes, unoffered) = (world.ledger_notes.take(), world.unoffered.take());
        let said = super::survey_says::line(&mut world, tick.wall);
        drop(world);
        mark_lived(&self.config, &mut offers, &trees.lived, &held);
        // Only a whole survey asks for every size it would, so only one
        // may forget the rest.
        if part.is_none() && !(self.stop)() {
            sizes.ended();
            self.snapshot_spends = snapshot_spends(&offers, &kept, &snapshots, tick.wall);
        }
        self.sizes = sizes;
        if (self.stop)() {
            return Err(stopped());
        }
        self.unoffered = unoffered;
        self.hold_kept(&mut offers)?;
        if part.is_some() {
            return Ok((scan, offers));
        }
        (self.kept, self.survey_said) = (kept, Some(said));
        self.ledgers_noted = ledger_notes;
        self.offered = Some(offered(&offers));
        offers.extend(self.generation_offers(tick));
        offers.extend(self.garbage_offers(tick));
        offers.extend(self.asked_offers());
        Ok((scan, offers))
    }

    /// Drops from `offers` what a keep holds, the keeps read afresh each
    /// survey, so one holds from the next step. Keeps that won't read
    /// stop the survey rather than risk what they keep. The
    /// configuration's own count even before a daemon has written them,
    /// so a plan made from it honours them too.
    ///
    /// A keep names its folder with every link resolved, and a source's
    /// root may be named through one, so each offer is resolved too. A
    /// command takes what it likes of its folder, and its offer goes by
    /// the folder and its source's name after it, which lies in no
    /// folder, so it's held against the folder: a producer ran over a
    /// keep on its folder, and over one inside it. One that says its
    /// command leaves its folder's files alone is held by no keep: a
    /// Mac's snapshot thinning names the whole disk, which holds every
    /// keep. podman's prunes take images and build cache and never a
    /// volume, so a keep inside its storage's `volumes` holds neither: a
    /// database's volume is the likeliest keep there. Each is told by
    /// what its offer is, a producer's or podman's, and not by its
    /// name: podman's second prune goes by its source's name with
    /// `:unused` after it, and a producer so named that leaves its
    /// files alone freed that prune from every keep.
    ///
    /// The commands held join `unoffered`, by name with which keep, the
    /// first by name that holds each and how many more, for the
    /// daemon's own surveys to say; a plan's survey says nothing.
    fn hold_kept(&mut self, offers: &mut Vec<Offer>) -> io::Result<()> {
        let keeps =
            crate::keeps::with_declared(crate::keeps::load(self.state())?, &self.config.keep, 0.0);
        let mut held = BTreeMap::new();
        offers.retain(|offer| {
            let Some((path, podman, command)) = what_a_keep_holds(&self.config, offer) else {
                return true;
            };
            let Some(why) = why_held(&keeps, path, podman) else {
                return true;
            };
            if let Some(source) = command {
                held.insert(source.clone(), why);
            }
            false
        });
        self.unoffered.extend(held);
        Ok(())
    }

    /// Drops what was said of each command among `offers`, and its rest
    /// with it: one a survey offers is held no longer, whether or not a
    /// pass runs it.
    pub(super) fn forget_offered(&mut self, offers: &[Offer]) {
        for offer in offers {
            if let Action::Run { source, .. } = &offer.action {
                self.memory.unrun.remove(source);
                self.memory.unrun_why.remove(source);
            }
        }
    }

    /// The watched filesystems but `device`'s, as their last measure left
    /// them and with whether a writer stands frozen for each, for a pass
    /// there to give way to. One this step couldn't measure is among
    /// them as last measured, since the pass measures each anew as it
    /// goes; only one nothing has measured yet, whose size nobody
    /// knows, is left out. A writer taken with no record waits on
    /// every disk it has a file open on, read only where a pass in
    /// `band` could give way to its thaw: each read opens every file
    /// the writer has open.
    pub(super) fn elsewhere(&self, device: u64, band: Band) -> Vec<Elsewhere> {
        let others = self
            .watched
            .iter()
            .filter(|&(&other, _)| other != device)
            .filter_map(|(_, watched)| {
                let bands = Thresholds::new(&self.config.bands, watched.known_room()?.total);
                Some((watched.path.clone(), bands, watched.band))
            });
        let mut others = beside(others, &self.memory.frozen);
        let thaws = |other: &&mut Elsewhere| {
            band < Band::NearlyFull && other.band >= Band::NearlyFull && other.frozen.is_some()
        };
        for other in others.iter_mut().filter(thaws) {
            let by = (other.path.as_path(), device);
            other.also = also_on(&self.memory.frozen, &self.processes, &self.watched, by);
        }
        others
    }

    /// What a pass in `band` on `device`, run for `why` from the
    /// monotonic time `now`, gives way to: another disk grown short of
    /// room, a thaw, and a writers' hold where one would have kept the
    /// pass from starting. A clear somebody asked for finishes, resting
    /// no more: its ask is spent whatever its pass did, and no hold
    /// keeps it off. Beside another disk and a thaw a pass is as short
    /// of room as the worse of its aim and its disk: the garbage's own
    /// aims as upkeep does on a disk of any band, and gives way to
    /// neither on a nearly full one. A hold it heeds as [`heeds`] says.
    pub(super) fn gives_way(&self, now: f64, device: u64, band: Band, why: Why) -> GivingWay {
        let measured = (self.watched.get(&device)).map_or(band, |watched| watched.band);
        let measure = std::sync::Arc::clone(&self.measure);
        let aimed = band.max(measured);
        let giving = GivingWay::new(aimed, self.elsewhere(device, aimed))
            .measured_by(Box::new(move |path| measure(path)));
        if why == Why::Clear {
            return giving.finishing();
        }
        if !heeds(why, band, measured) {
            return giving;
        }
        let looks = self.looks_for_holds(now);
        giving.heeding(Box::new(move || looks.held()))
    }

    /// Whether a pass, with the system daemon unheard, kept something only
    /// it could vouch for: kept by the survey before it was offered, or by
    /// the pass.
    pub(super) fn kept_unvouched(&self, scan: &Scan, report: &crate::pass::Report) -> bool {
        scan.went_unheard()
            && (self
                .kept
                .iter()
                .any(|(_, used)| matches!(used, crate::activity::Use::Unknown(_)))
                || report
                    .actions
                    .iter()
                    .any(|acted| matches!(acted.outcome, Outcome::Kept(_))))
    }

    /// Makes upkeep due at the next spare moment, for a reason of its own,
    /// so the one it brings gets its own retry if it goes unheard, however
    /// the upkeep before it went.
    pub(super) fn upkeep_due(&mut self) {
        self.memory.upkept = None;
        self.memory.upkeep_unheard = false;
    }

    /// Learns what a pass that `started` teaches: how long a pass takes,
    /// from a reach that reclaimed; when upkeep was last done, from an
    /// upkeep pass after a survey that got through what was due; and that
    /// what owners left on `device` has been judged, from an upkeep or a
    /// reach there after a survey of every source.
    pub(super) fn learn_from_pass(
        &mut self,
        tick: &Tick,
        device: u64,
        (goal, why, surveyed): (Goal, Why, bool),
        report: &Report,
        scan: &Scan,
        started: Instant,
    ) {
        // What owners left leads every plan, so an upkeep or a reach after
        // a whole survey has judged what lies on its own disk, unless a
        // stop cut it short, or it reached its band first, when the upkeep
        // it brings judges the rest. It's offered nothing on another disk,
        // and a disk that rested or was held off judged nothing, so each
        // disk is cleared by its own pass alone. Only then does that disk's
        // next survey wait out the spacing: a disk past healthy never gets
        // upkeep, and would otherwise walk every step.
        let judged_spent = surveyed
            && !matches!(report.end, End::Stopped)
            && !(goal == Goal::Reach && matches!(report.end, End::Reached));
        if judged_spent {
            self.judged_spent(device);
        }
        if teaches_pass_length(goal, why, report) {
            let seconds = started.elapsed().as_secs_f64();
            self.memory.pass_seconds = Some(match self.memory.pass_seconds {
                Some(before) => before + PASS_WEIGHT * (seconds - before),
                None => seconds,
            });
        } else if goal == Goal::Upkeep
            && surveyed
            && !matches!(report.end, End::Unfinished | End::Stopped)
        {
            // Only a pass that got through what was due counts as upkeep:
            // one cut short by its length or a stop leaves the rest due.
            // Garbage alone judges no build, so the upkeep a survey's
            // spacing put off stays due rather than waiting six hours.
            let retry = tick.wall - crate::decide::UPKEEP_EVERY + UNHEARD_AGAIN;
            // Every disk's upkeep in a step comes again if any of them kept
            // what only the unheard system daemon could vouch for, each
            // judged against the upkeep before the step, so a later disk's
            // keep isn't lost to an earlier disk that kept nothing, and a
            // retry that went unheard again isn't retried.
            let before = match self.upkeep_judged {
                Some((at, before)) if at.to_bits() == tick.wall.to_bits() => before,
                _ => self.memory.upkeep_unheard,
            };
            self.upkeep_judged = Some((tick.wall, before));
            let kept = self.kept_unvouched(scan, report);
            if let Some((upkept, unheard)) =
                upkept_after(self.memory.upkept, (tick.wall, retry), before, kept)
            {
                self.memory.upkept = Some(upkept);
                self.memory.upkeep_unheard = unheard;
            }
        }
    }

    /// Journals a walk no pass took, `step` naming it, and tells of a
    /// journal that won't take it, as a pass's line does.
    pub(super) fn journal_walk(
        &mut self,
        at: f64,
        step: &'static str,
        walked: Walked,
        spared: Option<usize>,
    ) {
        let line = Line::Walk {
            at,
            step,
            seconds: walked.seconds,
            read: walked.read,
            spared,
            rested: None,
            short: None,
            cut_short: false,
        };
        if let Err(error) = self.journal.write(&line) {
            say!("disk-guard: journalling a walk: {error}");
        }
    }

    /// Journals how many replaced builds a pass took from each target among
    /// `here`'s offers, and their bytes.
    pub(super) fn journal_replaced(&mut self, here: &[Offer], report: &Report, at: f64) {
        for (target, (count, bytes)) in replaced_taken(here, &report.actions) {
            let from = target.display().to_string();
            let line = Line::Replaced {
                at,
                band: report.band,
                target,
                count,
                bytes,
            };
            if let Err(error) = self.journal.write(&line) {
                say!("disk-guard: journalling the builds taken from {from}: {error}");
            }
        }
    }

    /// Notes what came of each action a pass took, whatever it was, so a
    /// failing command waits its window too. A command its pass came to
    /// counts as run though it never started, its folder gone since the
    /// survey or the guard stopped as it began: its news is spent, and it
    /// runs next on its schedule or from its band. One among `held`, which
    /// a keep made since the survey held as the pass reached it, doesn't:
    /// its news and its window stay as they were, as with one a survey
    /// holds, so it runs once the keep is let go. Noted as run, it waited
    /// out its window after, an hour for one run from a band.
    pub(super) fn note_actions(
        &mut self,
        here: &[Offer],
        actions: &[Acted],
        (wall, given_up): (f64, &[String]),
        held: &BTreeSet<crate::plan::Key>,
    ) {
        let offers = by_key(here);
        for acted in actions {
            let (taken, outcome) = (&acted.path, &acted.outcome);
            let key = acted.key();
            let held = held.contains(&key);
            // By its class too: an entry may lie at a command's name.
            let offered = offers.get(&key).copied();
            self.tried.insert(key);
            if held {
                continue;
            }
            if outcome.took() {
                self.remeasure.took(&Taken::of(acted.kind, taken), wall);
            }
            if *outcome == Outcome::Reclaimed
                && let Some(offered) = &mut self.offered
            {
                offered.forget(taken, acted.kind);
            }
            match offered.map(|offer| &offer.action) {
                Some(Action::Run { source, .. }) => {
                    self.memory.ran.insert(source.clone(), wall);
                    // A run by any pass ends the rest of one offered nothing.
                    self.memory.unrun.remove(source);
                    self.memory.unrun_why.remove(source);
                    if let Some(Source::Producer { watch, .. }) = self.config.sources.get(source)
                        && !watch.is_empty()
                    {
                        self.memory
                            .said
                            .insert(source.clone(), crate::survey::said(watch));
                    }
                }
                // What they kept is garbage now, which no listing holds.
                Some(Action::Expire { .. }) if *outcome == Outcome::Reclaimed => {
                    self.relist_for_expired();
                }
                // The listing's other batches would meet the same, so the
                // store is listed again, a listing under way being new
                // enough, and none of them is offered meanwhile. The batch
                // of what came alive before, after the others, meeting more
                // of it says nothing of the listing: the whole batch waits a
                // first hold, and the rest, never tried, is offered again
                // without the four the delete met, kept by name with those
                // met before until a try of it judges the paths, and their
                // own holds, doubled at each refusal, pace them after.
                Some(Action::Collect { .. }) if self.is_alive_batch(taken) => {
                    if stale(outcome) {
                        let ended = wall + self.stepped.elapsed().as_secs_f64();
                        let before = self.alive_gave_up.take();
                        let mark = GaveUp::again(before, (wall, ended), given_up);
                        self.alive_gave_up = Some(mark);
                    } else if judged(outcome) {
                        self.alive_gave_up = None;
                    }
                }
                Some(Action::Collect { .. }) if stale(outcome) => {
                    self.stale_listing = true;
                    self.relist_for_stale();
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nothing holds two sources to offering a path as one kind only
    // once. Searched in turn, the first told what a pass did there,
    // and it does still: by the last, a build taken was counted
    // under the target offered second.
    #[test]
    fn what_a_pass_took_is_told_by_the_first_offer_of_its_path_and_kind() {
        let offer = |target: &str, size| Offer {
            candidate: crate::git::candidate(PathBuf::from("/t/built"), size),
            action: Action::Build {
                root: PathBuf::from("/t"),
                target: PathBuf::from(target),
            },
            device: 1,
        };
        let here = [offer("/t/first", 5), offer("/t/second", 7)];
        let took = Acted {
            path: PathBuf::from("/t/built"),
            kind: here[0].candidate.class.kind(),
            outcome: Outcome::Reclaimed,
        };
        assert_eq!(
            replaced_taken(&here, &[took]),
            BTreeMap::from([(PathBuf::from("/t/first"), (1, 5))]),
            "a build taken was counted under another offer than the first of its key"
        );
    }
}
