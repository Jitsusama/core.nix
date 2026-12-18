//! The guard's making and its step: what each step reads, in what order
//! it asks the rest, and what it resumes after a sleep.

use super::hearing::spoken_for;
use super::passes::healthy_ends_rest;
use super::relist::Relist;
use super::spacing::survey_spacing;
use super::{Explained, Guard, Places, Rest, Senses, held_off, predicates};
use crate::anchor::Dir;
use crate::band::{Band, Space, Thresholds};
use crate::clock::Tick;
use crate::config::Config;
use crate::decide::{Decision, Situation, calm, decide, overloaded, powered, roomy, sustained};
use crate::finished::Answers;
use crate::garbage::Listing;
use crate::holders::{LastMeasure, Taken};
use crate::journal::{Journal, Line};
use crate::pass::Outcome;
use crate::plan::Candidate;
use crate::replaced::Uses;
use crate::socket::{Reply, Request};
use crate::state::Memory;
use crate::writers::Writers;
use crate::{journal, state};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::{fs, io};

/// How long a pass is assumed to take before one has been timed.
pub(super) const FIRST_PASS_SECONDS: f64 = 60.0;

/// How often what was learned is saved when no pass has run.
pub(super) const SAVE_EVERY: f64 = 300.0;

/// How long a user daemon waits for the system daemon to hear its
/// heartbeat.
pub(super) const HEARTBEAT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

impl Guard {
    pub fn new(config: Config, places: &Places) -> io::Result<Guard> {
        let (state, memory_path) = (&places.state, places.state.join(crate::state::MEMORY));
        let kept = kept(&memory_path, state, &config)?;
        let (listing, listing_path) = listing_kept(state);
        let ((uses, uses_kept), (answers, answers_path)) = (uses_read(state), answers_read(state));
        Ok(Guard {
            // Read before the config moves in.
            home: user_home(&config),
            pained: super::pained::Pained::by(&config, state),
            status_path: places.status.clone().filter(|_| config.status_file),
            boot: places.boot.clone(),
            predicates: predicates(&config),
            config,
            processes: places.processes.clone(),
            system: places.system.clone(),
            memory_path,
            memory: kept.memory,
            journal: Journal::new(&state.join("journal.jsonl"), journal::LIMIT),
            answers,
            answers_path,
            watched: BTreeMap::new(),
            unheld: super::watching::Unheld::default(),
            last: None,
            failed: None,
            passing: None,
            started: BTreeMap::new(),
            saved_at: None,
            save_refused: None,
            written: None,
            beaten: Arc::default(),
            resumed: false,
            stepped: Instant::now(),
            listing_begun: listing.as_ref().map(|listing| listing.listed_at),
            listing_ended: listing.as_ref().and_then(Listing::ended),
            listing_failed: false,
            writers_held: false,
            holds_seen: super::holds::Looked::default(),
            room_awaited: None,
            reached_short: BTreeMap::new(),
            upkeep_judged: None,
            listing,
            listing_path,
            listing_out: None,
            hearing: None,
            collected_on: BTreeSet::new(),
            running: places.running.clone(),
            system_heard: false,
            relist: Relist::default(),
            tried: BTreeSet::new(),
            stale_listing: false,
            refused: BTreeSet::new(),
            revived: BTreeMap::new(),
            alive_gave_up: None,
            holding: None,
            told_wont_run: std::cell::RefCell::default(),
            owners_at: None,
            produced: Vec::new(),
            snapshot_spends: None,
            snapshots_known: None,
            spent_on: BTreeSet::new(),
            budget_looked: None,
            root_left: false,
            held_ended: false,
            collect: false,
            collect_rest: None,
            delete_rest: crate::band::DeleteRest::default(),
            left_by_collect: BTreeSet::new(),
            dedupe_out: None,
            dedupe_failed: None,
            uses: Arc::new(Mutex::new(uses)),
            uses_kept,
            opens: None,
            marks: marks_kept(state),
            marks_saved: None,
            listening: Arc::new(AtomicBool::new(false)),
            min_free: None,
            freeze: None,
            measure: Arc::new(crate::sys::space),
            lookup: Arc::new(crate::pool::pool),
            image: Arc::new(crate::pool::image_of),
            disks: None,
            stop: Box::new(|| false),
            writers: Writers::default(),
            writers_unread: super::outage::Outage::default(),
            left_behind: super::left_behind::LeftBehind::default(),
            own_scopes: super::runaways::OwnScopes::default(),
            unread: (0, None),
            damaged: kept.damaged,
            kept: Vec::new(),
            ledgers_noted: crate::survey::LedgerNotes::default(),
            said: super::survey_says::Said::default(),
            unoffered: BTreeMap::new(),
            survey_said: None,
            lingering: crate::parks::Lingering::default(),
            offered: None,
            sizes: kept.sizes,
            remeasure: super::measuring::Again::default(),
            left: kept.left,
            measured: Arc::new(Mutex::new(kept.measured)),
            measuring: None,
            counts: super::counting::Counts::default(),
        })
    }

    /// Watches the disks, and says what `watch` leaves a stepping
    /// guard to say.
    fn watches(&mut self, tick: &Tick) {
        for unwatched in self.watch(tick) {
            say!("{unwatched}");
        }
    }

    /// The candidate a source offers at `path`, or the nearest one holding
    /// it, and how it's in use now. Nothing is taken.
    pub fn explain(&mut self, tick: &Tick, path: &Path) -> io::Result<Explained> {
        self.memory.awake.observe(tick);
        // Its lines are a stepping guard's to say, as `watch` says.
        self.watch(tick);
        let (mut scan, offers, _) = self.offers(tick, None)?;
        let holds = |held: &Path| path.starts_with(held);
        // A command's candidate names no file: an entry may lie at its
        // very name, and is then the one a path is asked about. With
        // none there the command answers for its name, as a plan
        // lists it.
        let offered = offers
            .into_iter()
            .map(|offer| offer.candidate)
            .filter(|candidate| holds(&candidate.path))
            .max_by_key(|candidate| {
                let entry = !candidate.class.command();
                (candidate.path.as_os_str().len(), entry)
            });
        let kept = self
            .kept
            .iter()
            .filter(|(tree, _)| holds(tree))
            .max_by_key(|(tree, _)| tree.as_os_str().len())
            .cloned();
        // The nearest of either is what decides it.
        let deeper = |kept: &PathBuf, candidate: &Candidate| {
            kept.as_os_str().len() > candidate.path.as_os_str().len()
        };
        Ok(match (offered, kept) {
            (Some(candidate), Some((tree, _))) if !deeper(&tree, &candidate) => {
                let used = crate::reclaim::Looker::judge(
                    &mut scan,
                    &candidate.path,
                    candidate.checkout.as_deref(),
                )?;
                Explained::Offered { candidate, used }
            }
            (_, Some((path, used))) => Explained::Kept { path, used },
            (Some(candidate), None) => {
                let used = crate::reclaim::Looker::judge(
                    &mut scan,
                    &candidate.path,
                    candidate.checkout.as_deref(),
                )?;
                Explained::Offered { candidate, used }
            }
            (None, None) => Explained::Nothing,
        })
    }

    /// How many processes the last survey couldn't read, even vouched for,
    /// and why the system daemon couldn't be asked, if it couldn't: a tree
    /// one of them might use is kept, so a plan doesn't show it.
    pub fn unread(&self) -> (usize, Option<String>) {
        self.unread.clone()
    }

    /// Freezes a runaway writer through `freeze`, when nothing else is
    /// left to take; without one, nothing is ever frozen.
    pub fn freeze_with(&mut self, freeze: Box<dyn crate::freeze::Freeze>) {
        self.freeze = Some(freeze);
    }

    /// Has `measure` read each filesystem's space in place of the
    /// disks: what a case hands a guard to prove what it does as one
    /// disk of two grows short, which no write to a real one can show
    /// where both are held to the same bands. Handed before any beat
    /// is taken, since a beat keeps the measure it was made with, and
    /// to a guard with no cargo source under a budget, which reads the
    /// machine's own count whatever is handed here.
    pub fn measure_with(&mut self, measure: crate::filesystem::Measure) {
        self.measure = measure;
    }

    /// Looks up the pool a folder lies on with `lookup` at every
    /// look the step holds as out, its watch's and each through
    /// `Guard::lies` beside it, and the pool of each file a writer
    /// it walks has open (`Running::open_until`): what a case
    /// hands a guard to see each such look it makes, and what it
    /// holds as out meanwhile. A look held by nothing else asks
    /// the machine itself.
    pub fn lookup_with(&mut self, lookup: crate::pool::Lookup) {
        self.lookup = lookup;
    }

    /// Finds the file a disk first watched lives in with `image`,
    /// in place of the machine's mounts: what a case hands a guard
    /// to see that file asked after by its own name, and what is
    /// said where it can't be looked up.
    pub fn image_with(&mut self, image: crate::pool::Image) {
        self.image = image;
    }

    /// The guard's measure as its step makes it, held as out for as
    /// long as a disk is asked (`status::stepping`).
    pub(super) fn stepping(&self) -> crate::filesystem::Measure {
        super::status::stepping(&self.beaten, &self.measure)
    }

    /// The space of the filesystem `path` is on, as the guard measures.
    pub(super) fn space(&self, path: &Path) -> io::Result<crate::band::Space> {
        (self.stepping())(path)
    }

    /// Reads `disks` at every step and says how hard each is written, and
    /// how worn, in the status.
    pub fn watch_disks(&mut self, disks: Box<dyn crate::disks::Disks>) {
        self.disks = Some(crate::disks::Watch::new(disks));
    }

    /// Ends a survey as soon as `stop` says the daemon was told to stop,
    /// rather than once its walks are done, and acts on nothing it found:
    /// a stop otherwise waits out every walk, holding up the switch that
    /// sent it.
    pub fn stop_when(&mut self, stop: Box<dyn Fn() -> bool>) {
        self.stop = stop;
    }

    pub fn step(&mut self, tick: &Tick, senses: &Senses) -> io::Result<()> {
        self.stepped = Instant::now();
        // A pass a stop cut short ended with the step it began in.
        self.started.clear();
        // Once: what it resumes it journals as ended, so looking again
        // would only re-read the journal every step to find nothing.
        if !self.resumed {
            self.resumed = true;
            self.resume(tick)?;
        }
        self.memory.awake.observe(tick);
        self.watches(tick);
        if let Some(disks) = &mut self.disks {
            disks.observe(tick);
        }
        // Before the marks, which a hold keeps from walking.
        self.heed_holds(tick);
        self.mark(tick);
        self.read_min_free(tick.wall);
        self.heartbeat();
        self.heard_garbage(tick.wall);
        self.watch_owners(tick);
        // An overloaded machine spares nothing for routine work; a disk past
        // healthy is still answered, since its bands don't ask for a spare
        // moment.
        let overload = overloaded(senses.pressure);
        // A disk its bands let past 70% used isn't left to a day off the
        // charger, nor what an owner that ended left, nor any routine
        // work to three days off it.
        let moment = self.power_moment(senses, tick, overload);
        let (spare_moment, charged_moment) = (moment.spare, moment.charged);
        let (mut due, mut forgot) = (Vec::new(), false);
        let (heard, spaced) = (self.system_heard, self.surveys_spaced(tick.wall));
        let store = self.store().map(|(_, store)| store);
        let (measured, pressing) = self.measured(tick);
        let spare = self.upkeep_goes(moment, pressing, tick.wall);
        for &(device, space, thresholds) in &measured {
            let Some(watched) = self.watched.get_mut(&device) else {
                continue;
            };
            watched.band = thresholds.band(&space, watched.spend_left());
            self.delete_rest.measured(store, device, watched.band);
            watched.fill.observe(tick.monotonic, space.free);
            (watched.space, watched.measured_since) = (Some(space), true);
            forgot |= healthy_ends_rest(watched, &mut self.memory);
            let situation = Situation {
                band: watched.band,
                free: space.free,
                thresholds,
                fill: &watched.fill,
                pass_seconds: self.memory.pass_seconds.unwrap_or(FIRST_PASS_SECONDS),
                upkept: self.memory.upkept,
                now: tick.wall,
                spare,
            };
            let decision = decide(&situation);
            watched.sustained = sustained(&situation);
            // The spell a cut reach belonged to is over, and what it judged
            // kept may be free to clear when the disk fills again; not while
            // a healthy disk still reaches, as it does when forecast to fill.
            if watched.band == Band::Healthy && !matches!(decision, Decision::Reach(_)) {
                self.reached_short.remove(&device);
            }
            let woken = spaced && self.spent_on.contains(&device);
            let resting = rests(watched.rest, tick.monotonic, heard, decision, woken);
            // A user daemon on this filesystem asks for the garbage in its
            // turn; the system's own upkeep goes on.
            let driven =
                matches!(decision, Decision::Reach(_)) && spoken_for(self.hearing.as_ref(), device);
            let waits = held_off(self.writers_held, watched.band);
            if decision != Decision::Rest && !resting && !driven && !waits {
                if self.writers_held {
                    let full = match watched.band {
                        Band::CriticallyFull => "critically",
                        _ => "nearly",
                    };
                    say!(
                        "disk-guard: {} is {full} full, so its pass goes though the writers' \
                         hold stands",
                        watched.path.display()
                    );
                }
                due.push((device, decision, thresholds));
            }
        }
        // The disk shortest of room passes first, so a long pass on another
        // never keeps it waiting.
        due.sort_by_key(|&(device, ..)| {
            Reverse(self.watched.get(&device).map(|watched| watched.band))
        });
        self.says_pain(&measured, tick.wall);
        // On the bands just read, and before any survey or pass of this
        // step: a writer frozen for a disk that has room again waits on
        // none of them, which took 1252 seconds in one pass on 13
        // December.
        let was = self.thaws(tick);
        // Once the bands are read, and before a pass: on a restart every
        // band reads healthy until this step reads it, so the first measure
        // waited out a whole pass, and passes took 20 and 29 minutes on 26
        // October.
        self.read_disks(tick.wall, senses, moment);
        self.watch_roots();
        self.list_garbage(tick.wall, spare_moment, overload, roomy(senses.pressure));
        // Before the garbage's own pass is weighed, which needs no survey
        // and so may go while the others wait.
        self.space_surveys(tick.wall, &mut due);
        self.collect_garbage(tick.wall, &mut due);
        // Deduplicating reads every file not yet linked and relinks its
        // twins, and nothing is lost by putting it off, so it alone still
        // waits for a calm disk.
        let calm_moment = spare_moment && calm(senses.pressure) && !self.writers_held;
        self.dedupe(tick, calm_moment, powered(senses.power, senses.saver))?;
        self.collects(tick);
        let asked = self.clear_asked(tick)?;
        let produced = self.produce(tick)?;
        // First, so it runs whatever else passed. On a battery over half
        // too: its pass walks the ended tree alone and takes what is
        // spent, where upkeep walks every source for what is due.
        let ended = self.clear_ended(tick, spare_moment || charged_moment)?;
        let passed = ended || asked || produced || !due.is_empty();
        if passed {
            // So a pass's heartbeat starts from what the disks are now. A
            // disk too full to hold the status is the one the pass is for,
            // so a status unwritten stops nothing but the telling.
            if let Err(error) = self.write_status(tick.wall) {
                say!("disk-guard: writing the status before a pass: {error}");
            }
            self.passes(tick, &due)?;
        }
        self.adopt_own_scopes(tick);
        self.runaways(tick);
        // A freeze, a failed one or a thaw, which is kept as it's made
        // too, is saved as the step ends, and at each step after until a
        // save lands: a guard restarted before then would never look at
        // its writer again, and a disk full enough to freeze on is
        // one that refuses. The writers themselves are compared, since one
        // let go and another frozen in a step leave as many.
        if was.0 != self.memory.frozen || was.1 != self.memory.unfrozen {
            self.saved_at = None;
        }
        let unsaved = self.saved_at.is_none_or(|at| tick.wall - at >= SAVE_EVERY);
        // A save refused is told of and the step goes on, the save tried
        // again at the next: the status isn't on the disk that refuses, so a
        // writer just frozen shows there at once, and the desktop, told only
        // of a step that ends well, hears of the freeze.
        if passed || forgot || unsaved {
            self.saved_or_told(tick.wall);
        }
        self.write_status(tick.wall)
    }

    /// Saves everything, or tells of the refusal and leaves it to be tried
    /// again at the next step, whatever asked for it. A refusal is told of
    /// once until its reason changes, and its end once: a disk that keeps
    /// refusing would otherwise put the same line in the log every step,
    /// and nothing would say when the record reached it.
    pub(super) fn saved_or_told(&mut self, wall: f64) {
        match self.save_all(wall) {
            Ok(()) => {
                if self.save_refused.take().is_some() {
                    say!("disk-guard: saved again after refusals");
                }
            }
            Err(error) => {
                self.saved_at = None;
                let said = error.to_string();
                if self.save_refused.as_ref() != Some(&said) {
                    say!("disk-guard: {said}");
                }
                self.save_refused = Some(said);
            }
        }
    }

    /// Keeps the memory alone, unflushed, telling of a refusal as
    /// `saved_or_told` does, and leaves the flushed save of everything
    /// to the step's end: for what a guard stopped later in the step
    /// must not lose, kept without waiting behind the writes of
    /// whatever is filling the disk.
    pub(super) fn kept_or_told(&mut self) {
        let save = state::save_unflushed::<Memory>;
        let kept = save_memory(&self.memory_path, &self.memory, &mut self.damaged, save);
        self.saved_at = None;
        if let Err(error) = kept {
            let said = format!("saving its memory: {error}");
            if self.save_refused.as_ref() != Some(&said) {
                say!("disk-guard: {said}");
            }
            self.save_refused = Some(said);
        }
    }

    /// Saves the memory, what uses each source and the answers, and the
    /// marks' targets when they moved, noting when; a refusal says which.
    fn save_all(&mut self, wall: f64) -> io::Result<()> {
        let saving = |what: &'static str| {
            move |error: io::Error| io::Error::new(error.kind(), format!("saving {what}: {error}"))
        };
        let save = state::save::<Memory>;
        save_memory(&self.memory_path, &self.memory, &mut self.damaged, save)
            .map_err(saving("its memory"))?;
        self.uses_kept
            .save(&self.uses, wall)
            .map_err(saving("what uses each source"))?;
        state::save(&self.answers_path, &self.answers).map_err(saving("its answers"))?;
        self.save_marks();
        self.saved_at = Some(wall);
        Ok(())
    }

    /// Saves the marks' targets when they changed since last saved: they
    /// move at most hourly, and a save comes at every pass. Only a head
    /// start, so one unsaved costs a walk, not the step.
    fn save_marks(&mut self) {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let written = match serde_json::to_vec(&self.marks) {
            Ok(written) => written,
            Err(error) => {
                say!("disk-guard: keeping the marks' targets: {error}");
                return;
            }
        };
        let mut hasher = DefaultHasher::new();
        written.hash(&mut hasher);
        let hash = hasher.finish();
        if self.marks_saved == Some(hash) {
            return;
        }
        match state::save(&self.state().join(crate::marks::FILE), &self.marks) {
            Ok(()) => self.marks_saved = Some(hash),
            Err(error) => say!("disk-guard: keeping the marks' targets: {error}"),
        }
    }

    /// Empties what a run that died mid reclaim left moved aside: the trash
    /// in each directory it began and never ended. Never put back, since
    /// its paths have been missing since, and outputs restored beside a
    /// build that has moved on could pass for fresh.
    pub(super) fn resume(&mut self, tick: &Tick) -> io::Result<()> {
        for (path, root) in self.journal.unfinished()? {
            let emptied = (|| -> io::Result<()> {
                let relative = path
                    .strip_prefix(&root)
                    .map_err(|_| io::Error::other("outside its root"))?;
                let dir = match Dir::open(&root).and_then(|root| root.child(relative)) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                    opened => opened?,
                };
                for left in dir.leftovers()? {
                    left.empty()?;
                }
                Ok(())
            })();
            // Emptied or not, it may have taken from the place it is in.
            self.remeasure.took(&Taken::Entry(path.clone()), tick.wall);
            self.journal.write(&Line::Action {
                at: tick.wall,
                band: Band::Healthy,
                path,
                kind: crate::journal::RESUMED.to_owned(),
                size: 0,
                outcome: match emptied {
                    Ok(()) => Outcome::Reclaimed,
                    Err(error) => Outcome::Failed(format!("emptying what was left: {error}")),
                },
            })?;
        }
        Ok(())
    }

    /// Tells the system daemon which filesystems this user daemon watches,
    /// learning those it collects garbage on, whose passes this one then
    /// drives. A system daemon that doesn't answer collects on none, and
    /// passes alone a minute later.
    pub(super) fn heartbeat(&mut self) {
        let Some(socket) = &self.system else {
            self.system_heard = false;
            return;
        };
        let paths: Vec<PathBuf> = self.watched.values().map(|w| w.path.clone()).collect();
        if paths.is_empty() {
            self.collected_on.clear();
            return;
        }
        let watching = Request::Watching { paths };
        self.heard(crate::socket::ask(socket, &watching, HEARTBEAT_TIMEOUT));
    }

    /// Takes what the machine's guard answered a heartbeat: whether
    /// it answered, and the disks of the paths it collects on, each
    /// looked up through the step's one door. A path whose lookup
    /// fails is on no disk the guard knows, and is left out with
    /// nothing said.
    pub(super) fn heard(&mut self, heard: io::Result<Reply>) {
        self.system_heard = heard.is_ok();
        self.collected_on = match heard {
            Ok(Reply::Collects(held)) => {
                let on = |path: &PathBuf| self.lies(path).ok();
                held.iter().filter_map(on).collect()
            }
            _ => BTreeSet::new(),
        };
    }
}

/// The home a user's guard runs for, or none for the system's guard.
impl Guard {
    /// Every watched disk this step could measure, with its bands, and
    /// whether upkeep can't wait for the charger on any of them. One
    /// disk that can't wait brings upkeep to every disk, as the charger
    /// does: when upkeep last ran is kept once for the guard, and its
    /// survey walks every source. Upkept alone, it would put the
    /// others' off six hours past the charger's coming.
    fn measured(&mut self, tick: &Tick) -> (Vec<(u64, Space, Thresholds)>, bool) {
        let measure = self.stepping();
        let mut measured = Vec::new();
        for (&device, watched) in &mut self.watched {
            if let Some(space) = watched.measured(tick, measure(&watched.path)) {
                let thresholds = Thresholds::new(&self.config.bands, space.total);
                measured.push((device, space, thresholds));
            }
        }
        let pressing = measured
            .iter()
            .any(|(_, space, thresholds)| thresholds.upkeep_cant_wait(space));
        (measured, pressing)
    }

    /// Whether a survey's spacing since the last has passed at `wall`.
    fn surveys_spaced(&self, wall: f64) -> bool {
        // As `space_surveys` reads it: a survey dated ahead of a clock set
        // back spaces nothing.
        self.memory.surveyed.is_none_or(|(ended, seconds)| {
            !(0.0..survey_spacing(seconds)).contains(&(wall - ended))
        })
    }
}

/// Whether a disk resting `rest` still rests at `monotonic` for
/// `decision`: not once the system daemon is `heard` again after a rest
/// for want of its word, nor at a band worse than it rested at. Nor an
/// emptied disk's, once `woken`: it rests until what it was offered
/// ripens, which an owner ending doesn't hasten, yet builds an owner left
/// spent go at once, so a disk holding them wakes, though no sooner than
/// a survey's spacing allows, or owners ending every few minutes would
/// have it walk as often.
fn rests(rest: Option<Rest>, monotonic: f64, heard: bool, decision: Decision, woken: bool) -> bool {
    rest.is_some_and(|rest| {
        monotonic < rest.until
            && !(rest.unvouched && heard)
            && !(rest.emptied && woken)
            && matches!(decision, Decision::Reach(band) if band <= rest.band)
    })
}

/// Saves `memory` at `path` by `save`, first setting aside a damaged one
/// read there, which `damaged` says is still to be done.
pub(super) fn save_memory(
    path: &Path,
    memory: &Memory,
    damaged: &mut bool,
    save: fn(&Path, &Memory) -> io::Result<()>,
) -> io::Result<()> {
    if *damaged {
        fs::rename(path, path.with_file_name("memory.json.damaged"))?;
        *damaged = false;
    }
    save(path, memory)
}

/// What a guard starting finds kept.
struct Kept {
    /// What the last guard remembered.
    memory: Memory,
    /// Whether its memory was damaged.
    damaged: bool,
    /// When the measures it left began.
    left: super::measuring::Left,
    /// The last whole measure the ledger holds.
    measured: Option<crate::ledger::Measure>,
    /// The sizes its surveys kept, counting until the first whole survey
    /// what it sized after them.
    sizes: crate::sizes::Sizes,
}

/// What the last guard remembered at `path`, whether it was damaged,
/// when the measures it left began, and the last whole measure the
/// ledger in `state` holds of the places `config` names: started
/// again, a guard says what held the disks when it last measured
/// until its own first measure ends, rather than nothing for minutes.
/// A damaged memory is begun afresh, and set aside at the first save
/// for whoever wants to know why, so a plan that never saves changes
/// nothing.
fn kept(path: &Path, state: &Path, config: &Config) -> io::Result<Kept> {
    let measured = crate::ledger::last(state, crate::holders::places(config));
    let whole = measured.as_ref();
    let (mut memory, damaged) = match state::load(path) {
        Ok(memory) => (memory.unwrap_or_default(), false),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => (Memory::default(), true),
        Err(error) => return Err(error),
    };
    // A measure the last guard didn't finish took no time yet, and is
    // made again as one cut short is: at once where a clear asked for
    // it, which is owed again, and in its hours otherwise.
    let mut unfinished = memory
        .holders_measured
        .take_if(|measure| measure.took <= 0.0);
    // One the ledger holds whole, `whole`, ended as its guard did: its
    // thread writes the ledger, and the guard notes the end a step
    // later. It is made no second time, and what it owed is settled
    // at the first step as any is. How long it took nothing kept, so
    // it spaces the next by the least a measure does.
    let ended =
        |left: &mut LastMeasure| whole.is_some_and(|(began, ..)| left.at.total_cmp(began).is_eq());
    let made = unfinished.take_if(ended).map(|left| {
        let at = left.at;
        memory.holders_measured = Some(LastMeasure {
            took: f64::MIN_POSITIVE,
            ..left
        });
        at
    });
    memory.holders_owed.asked |= unfinished.as_ref().is_some_and(|left| left.asked);
    let left = super::measuring::Left {
        unfinished: unfinished.map(|left| left.at),
        settles: whole.map(|(began, ..)| *began),
        unsettled: true,
        made,
    };
    Ok(Kept {
        sizes: sizes_read(state, memory.surveyed),
        memory,
        damaged,
        left,
        measured,
    })
}

/// The answers the last guard kept in `state`, less those of folders
/// that are gone, with where they are kept. What can't be read starts
/// afresh: an unwatched deps dates nothing.
fn answers_read(state: &Path) -> (Answers, PathBuf) {
    let path = state.join("finished.json");
    let mut answers: Answers = state::load(&path).ok().flatten().unwrap_or_default();
    answers.forget_gone();
    (answers, path)
}

/// The sizes the last guard kept in `state`, counting until the first
/// whole survey what it sized after them: `surveyed` is when its last
/// survey ended and how long it took.
fn sizes_read(state: &Path, surveyed: Option<(f64, f64)>) -> crate::sizes::Sizes {
    let mut sizes = crate::sizes::Sizes::load(state);
    if let Some((ended, seconds)) = surveyed {
        sizes.after_a_guard_surveyed(ended - seconds);
    }
    sizes
}

/// Which builds were used and when, as the last guard kept them in
/// `state`, less those whose folders are gone, and what saves them. The
/// next save keeps what went as a change, as it does any other.
fn uses_read(state: &Path) -> (Uses, crate::uses_kept::Kept) {
    let (mut uses, kept) = crate::uses_kept::read(state);
    uses.forget_gone();
    (uses, kept)
}

/// The listing of Nix's garbage the last guard kept in `state`, or
/// none, with where it is kept.
fn listing_kept(state: &Path) -> (Option<Listing>, PathBuf) {
    let path = state.join("garbage.json");
    // One that can't be read is listed afresh.
    let kept = fs::read(&path).ok();
    (
        kept.and_then(|bytes| serde_json::from_slice(&bytes).ok()),
        path,
    )
}

/// The targets the marks' walks found, as the last guard saved them in
/// `state`, or none, said, when they won't read, so a guard walking every
/// root at its start says why.
fn marks_kept(state: &Path) -> crate::marks::Marks {
    state::load(&state.join(crate::marks::FILE))
        .unwrap_or_else(|error| {
            say!("disk-guard: reading the marks' targets, so every root is walked: {error}");
            None
        })
        .unwrap_or_default()
}

fn user_home(config: &Config) -> Option<PathBuf> {
    matches!(config.scope, crate::config::Scope::User)
        .then(|| std::env::var_os("HOME").map(PathBuf::from))
        .flatten()
}
