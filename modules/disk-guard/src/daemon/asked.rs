//! Clears asked for: the offers a person's or a command's ask makes,
//! and the collects run for them.

use super::{Aim, GARBAGE, Guard, Why, ending, held_off};
use crate::band::{Band, Thresholds};
use crate::clock::Tick;
use crate::config::Source;
use crate::disk_reads::Walked;
use crate::host::{FRESH, Scan};
use crate::pass::{End, Goal};
use crate::plan::{Candidate, Class};
use crate::socket::Reply;
use crate::survey::{Action, Offer, named};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// Marks a status's holders with the keeps and clears in `state` as they
/// are now, since `disk-guard keeps` and `clear` change them between
/// steps, but the clears whose asks are the files `made`: this guard
/// made them, and the files stayed. Keeps that won't read leave the
/// holders as they were.
pub(super) fn mark(
    status: &mut super::status::Status,
    state: &Path,
    made: &BTreeSet<PathBuf>,
    home: Option<&Path>,
) {
    if let Ok(keeps) = crate::keeps::load(state) {
        let clearing = crate::clears::clearing_but(state, made);
        crate::holders::mark(&mut status.holders, &keeps, &clearing, home);
    }
}

impl Guard {
    /// What a user daemon offers of the system daemon's garbage: on each
    /// filesystem it collects on, a collect asked of it, in garbage's turn
    /// once a disk is filling and measured like any command. Routine upkeep of
    /// garbage is the system daemon's own. The offer is named for the
    /// store, where the collect takes from, as the guard's own collect
    /// is: named for the filesystem's mount, a collect was noted as a
    /// clear of the mount, and ended the rest of every place on it. The
    /// system daemon collects on the store's filesystem alone, so the
    /// name is of one offer, and never beside the guard's own collect
    /// of the same name, which is offered only while no system daemon
    /// is heard (`gc_offer`), as this is only once one answered.
    pub(super) fn asked_offers(&self) -> Vec<Offer> {
        let Some(socket) = &self.system else {
            return Vec::new();
        };
        self.collected_on
            .iter()
            .filter_map(|&device| {
                let mount = &self.watched.get(&device)?.path;
                Some(Offer {
                    candidate: Candidate {
                        path: named(&self.config.nix.store, GARBAGE),
                        class: Class::Garbage {
                            kept: true,
                            order: 0,
                        },
                        idle: 0.0,
                        size: 0,
                        occupied: false,
                        session_keeps: None,
                        spent: false,
                        checkout: None,
                    },
                    action: Action::Ask {
                        root: mount.clone(),
                        socket: socket.clone(),
                    },
                    device,
                })
            })
            .collect()
    }

    /// Clears each folder Joel asked cleared, saying whether there were
    /// any. Each takes what the survey offers inside it that a clear takes
    /// (`crate::plan::clears`), judged for use again as it goes, paced by
    /// its disk's own band, so a clear on a healthy disk is a gentle one.
    /// An ask ends once its pass has, so until then the status says the
    /// folder is clearing.
    pub(super) fn clear_asked(&mut self, tick: &Tick) -> io::Result<bool> {
        let asks = self.asks_unmade(tick.wall)?;
        if asks.is_empty() {
            return Ok(false);
        }
        // Told as at work from before its survey, which walks for minutes:
        // under a writers' hold the disk otherwise says it waits, as if
        // the clear Joel asked for never started.
        let asked = asks.iter().map(|(_, ask)| ask.path.as_path());
        if !self.tell_before_survey(tick, asked, (None, Why::Clear))
            && let Err(error) = self.write_status(tick.wall)
        {
            // Joel asks most as the disk fills, when the status may not
            // fit: the clear goes on, and so does every pass after it.
            say!("disk-guard: writing the status before a clear: {error}");
        }
        let folders: Vec<PathBuf> = asks.iter().map(|(_, ask)| ask.path.clone()).collect();
        let scoped = crate::survey::within(&self.config, &folders);
        let (mut scan, offers, surveyed) = self
            .offers(tick, Some(&scoped))
            .inspect_err(|_| self.stop_telling(tick))?;
        let mut ended = Ok(());
        for (file, ask) in asks {
            let inside: Vec<Offer> = offers
                .iter()
                .filter(|offer| {
                    lies(&offer.candidate).starts_with(&ask.path)
                        && crate::plan::clears(&offer.candidate)
                })
                .cloned()
                .collect();
            // Ended whatever the pass did, since one that failed would
            // fail again, each step surveying everything to.
            ended = self.clear_on(tick, &inside, &mut scan, surveyed);
            self.ask_ended(&file, &ask.path, tick.wall);
            if ended.is_err() {
                break;
            }
        }
        // A clear that found nothing inside its folder ran no pass to end
        // the telling, and its disk would say it clears until the next.
        // Before a pass that failed ends the step, which writes no
        // status after: the one failure left to a pass here is its
        // disk's room refusing to read.
        self.end_survey(tick, "clear", surveyed);
        ended?;
        Ok(true)
    }

    /// The asks waiting whose clear this guard hasn't made, oldest
    /// first, each with its file. One made whose file stayed, as in a
    /// state folder gone read-only, is made no second time: its file
    /// is let go of again here, at each step, and nothing else of the
    /// step waits on it. Made again at each step the file stood, the
    /// step ended there, before its passes, its save and its status,
    /// and took no ask after it: a guard with one such file cleared
    /// nothing from a filling disk, surveyed for the clear every few
    /// seconds, and said one error a step that named neither. It is
    /// tried listed or not: kept only while listed, one that stood
    /// and didn't read at a step was forgotten, and its clear made
    /// again by the step that read it next. One that stays is said
    /// again a day on, at `now` in wall seconds, with why it stays
    /// by then.
    fn asks_unmade(&mut self, now: f64) -> io::Result<Vec<(PathBuf, crate::clears::Ask)>> {
        let mut asks = crate::clears::asked(self.state())?;
        let made = self.remeasure.stayed().clone();
        asks.retain(|(file, _)| !made.contains(file));
        // One gone by another hand is let go of as one here is.
        let mut stays = BTreeSet::new();
        for file in made {
            if let Err(error) = self.remeasure.let_go(&file) {
                self.remeasure.stays_still(&file, &error, now);
                stays.insert(file);
            } else {
                self.remeasure.says_gone(&file);
            }
        }
        // Set whole, so no beat between reads a file as an ask unmade.
        *self.remeasure.stayed() = stays;
        Ok(asks)
    }

    /// Notes in the memory the clear the ask in `file` had made of
    /// `folder`, at `now` in wall seconds, and lets go of the file.
    fn ask_ended(&mut self, file: &Path, folder: &Path, now: f64) {
        // Kept in the memory, and saved before the ask's file is let
        // go: a guard started again before the measure begins, a
        // writers' hold or one under way keeping it, is asked for it
        // still. Saved at the step's end, as a pass is, a stop later
        // in the step left neither the file nor the memory to say a
        // clear was asked for. Where the save is refused, as on a
        // disk too full to write on, the file goes all the same and
        // the step's end tries the save again: kept, the clear would
        // run again at every step until one landed. Its folder is
        // kept with the ask, as sized before the clear.
        self.memory.holders_owed.clears(folder, now);
        self.saved_or_told(now);
        // Its file staying, the clear is made and asks for its
        // measure as any does: this guard makes it no more, and what
        // stands is said by its file, now and each day it stands,
        // since a hand ends it where what refuses doesn't pass. The
        // file is the ask by itself, so a guard started while it
        // stands makes the clear once more.
        if let Err(error) = self.remeasure.let_go(file) {
            self.remeasure.says_stays((folder, file), &error, now);
            self.remeasure.stayed().insert(file.to_owned());
        }
    }

    /// Runs each producer whose watched files said something new, an hour
    /// or more after it last ran, saying whether there were any. Only they
    /// are surveyed, so a build cache moving on every 11 minutes no longer
    /// walks every source, as it did with each move on 29 October.
    pub(super) fn produce(&mut self, tick: &Tick) -> io::Result<bool> {
        // What they said waits for the hold's end, kept as news.
        if self.produced.is_empty() || self.writers_held {
            return Ok(false);
        }
        let mut producers = self.config.clone();
        let names = std::mem::take(&mut self.produced);
        producers.sources.retain(|name, _| names.contains(name));
        // Told as at work from before its survey, as a clear is, so the
        // journal says a pass began however long its walk. Its news is
        // already taken, so a failed write would lose it.
        let paths: Vec<PathBuf> = producers
            .sources
            .values()
            .filter_map(|source| match source {
                Source::Producer { path, .. } => Some(path.clone()),
                _ => None,
            })
            .collect();
        let aimed = (Some(Band::Healthy), Why::Producers);
        if !self.tell_before_survey(tick, paths.iter().map(PathBuf::as_path), aimed)
            && let Err(error) = self.write_status(tick.wall)
        {
            say!("disk-guard: writing the status before a producer: {error}");
        }
        let (mut scan, offers, surveyed) = self
            .offers(tick, Some(&producers))
            .inspect_err(|_| self.stop_telling(tick))?;
        // Rested before any pass, on why its survey offered it nothing as
        // the survey ends: a pass may run the others' commands for
        // minutes, and a folder gone at the survey and back by then read
        // as kept.
        self.forget_offered(&offers);
        let unoffered = self.unoffered(&names, &offers);
        self.rest_unoffered(tick, unoffered);
        let produced = self.produce_on(tick, &offers, (Why::Producers, surveyed), &mut scan);
        // One that offered nothing ran no pass to end the telling.
        self.end_survey(tick, "producers", surveyed);
        produced.map(|()| true)
    }

    /// Each of `names` its survey offered nothing among `offers`, with
    /// why, as the survey found it: the keep that held it off, or what
    /// its folder was. One the survey has no word for is rested all the
    /// same, or the look would survey it each minute.
    fn unoffered(&mut self, names: &[String], offers: &[Offer]) -> Vec<(String, String)> {
        let offered = |name: &String| {
            offers.iter().any(|offer| match &offer.action {
                Action::Run { source, .. } => source == name,
                _ => false,
            })
        };
        let mut found = std::mem::take(&mut self.unoffered);
        names
            .iter()
            .filter(|name| !offered(name))
            .map(|name| {
                let why = found.remove(name);
                let why = why.unwrap_or_else(|| "its survey offering it nothing".to_owned());
                (name.clone(), why)
            })
            .collect()
    }

    /// Rests each producer its survey offered nothing, by name with why,
    /// so the owners' look hears it again only an hour on: news is spent
    /// only by a run, and the look a minute on would otherwise survey for
    /// nothing each minute. What it heard is kept rather than spent, so
    /// it runs on it once its folder is back and free of keeps, an hour
    /// on at most. Each survey that still offers it nothing rests it an
    /// hour more, and the log says so when why isn't what it last said.
    /// One a pass left untried is offered, so it isn't rested, and is
    /// heard again a minute on.
    fn rest_unoffered(&mut self, tick: &Tick, unoffered: Vec<(String, String)>) {
        self.forget_wont_run();
        for (name, why) in unoffered {
            self.memory.unrun.insert(name.clone(), tick.wall);
            if self.memory.unrun_why.get(&name) == Some(&why) {
                continue;
            }
            if let Some(Source::Producer { path, .. }) = self.config.sources.get(&name) {
                let path = path.display();
                say!(
                    "disk-guard: producer {name} on {path} didn't run, {why}; heard again an \
                     hour on"
                );
            }
            self.memory.unrun_why.insert(name, why);
        }
    }

    /// Ends the telling of a survey's passes, journalling its walk when a
    /// start it told has no pass line after it, its disk offering nothing
    /// or no pass running there: a start with neither was cut short.
    fn end_survey(&mut self, tick: &Tick, step: &'static str, surveyed: Walked) {
        if !self.started.is_empty() {
            // Stamped with the step, as its start and any pass are, so the
            // journal's stable sort keeps it after its start and before
            // the next step's lines.
            self.journal_walk(tick.wall, step, surveyed, None);
        }
        self.stop_telling(tick);
    }

    /// Tells a pass for `why` at work on the first watched disk any of
    /// `paths` lies on, before the survey of them walks, saying whether
    /// one was; in `band`, or else the disk's own. Disks are known by
    /// their pool, as a Btrfs subvolume's own device number names none of
    /// them.
    fn tell_before_survey<'a>(
        &mut self,
        tick: &Tick,
        paths: impl IntoIterator<Item = &'a Path>,
        (band, why): (Option<Band>, Why),
    ) -> bool {
        let first = paths.into_iter().find_map(|path| {
            let watched = self.watched.get(&self.lies(path).ok()?)?;
            Some((watched.path.clone(), band.unwrap_or(watched.band)))
        });
        let told = first.is_some();
        if let Some((path, band)) = first {
            self.tell_passing(tick, &path, band, why);
        }
        told
    }

    /// A pass over `offers` on each filesystem they span, planned as
    /// upkeep would, for `why`, from the survey `surveyed`.
    fn produce_on(
        &mut self,
        tick: &Tick,
        offers: &[Offer],
        (why, surveyed): (Why, Walked),
        scan: &mut Scan,
    ) -> io::Result<()> {
        let devices: BTreeSet<u64> = offers.iter().map(|offer| offer.device).collect();
        for device in devices {
            // A folder that came onto a disk of its own since the step's
            // start is watched from the next, which runs it: offered, it
            // isn't rested.
            let Some(watched) = self.watched.get(&device) else {
                continue;
            };
            let space = self.space(&watched.path)?;
            let thresholds = Thresholds::new(&self.config.bands, space.total);
            let here: Vec<Offer> = offers
                .iter()
                .filter(|offer| offer.device == device)
                .cloned()
                .collect();
            let aim = Aim {
                band: Band::Healthy,
                goal: Goal::Produce,
                why,
                surveyed: Some(surveyed),
            };
            self.pass_on(tick, device, &here, aim, thresholds, scan);
        }
        Ok(())
    }

    /// Takes what the trees whose owners ended since the last look left,
    /// at a spare moment, saying whether any were there. Only those trees
    /// are surveyed, each root walked within them: on 2 December each
    /// session's end brought a survey of every source, 12 GB read in
    /// minutes to free nothing, six of them in three hours, and kept the
    /// disk busy beside everything Joel ran. Like a producer's pass, it
    /// plans as upkeep would and leaves upkeep due when it was. While a
    /// quest says nothing, a tree nobody holds or an idle quest's stays
    /// noted and isn't surveyed: a survey then offers nothing of it,
    /// and taken from the note it would be owed no pass once every
    /// quest read. A finished quest's tree is spent whoever is unread,
    /// so its pass doesn't wait.
    pub(super) fn clear_ended(&mut self, tick: &Tick, spare: bool) -> io::Result<bool> {
        if self.memory.ended.is_empty() || self.writers_held || !spare {
            return Ok(false);
        }
        let unread = self.said.quests.any();
        let noted = std::mem::take(&mut self.memory.ended);
        let (offered, waits): (BTreeSet<PathBuf>, BTreeSet<PathBuf>) = noted
            .into_iter()
            .partition(|tree| self.said.quests.offers(tree));
        self.memory.ended = waits;
        // A tree gone since its owner ended holds nothing more to take.
        // One that leads, by now, above a folder walked for builds is
        // left to upkeep, whose survey reads what is spent afresh:
        // noted by a guard from before trees were held to those
        // folders, or put in a link's place since, it would have every
        // folder beneath it walked whole as an ended tree. A walked
        // folder itself is one a broker's record may name, and is one
        // folder's walk.
        let walked = super::quest_trees::walked(&self.config, false);
        let trees: Vec<PathBuf> = offered
            .iter()
            .filter_map(|tree| fs::canonicalize(tree).ok())
            .filter(|led| {
                !walked
                    .iter()
                    .any(|root| root != led && root.starts_with(led))
            })
            .collect();
        if trees.is_empty() {
            return Ok(false);
        }
        let cleared = self.clear_inside(tick, &trees);
        // A pass a stop cut short leaves them noted for the next guard,
        // which reads them from memory, saved now as a stop ends the step
        // before it saves; not over a damaged one, which the next full save
        // sets aside first. So does one whose own survey was the first to
        // find a quest saying nothing, which the step saves as it ends;
        // one that ran beside a quest already unread took a finished
        // quest's trees, which are owed nothing more.
        let stopped = (self.stop)();
        if stopped || (!unread && self.said.quests.any()) {
            self.memory.ended.extend(trees);
        }
        if stopped
            && !self.damaged
            && let Err(error) = crate::state::save(&self.memory_path, &self.memory)
        {
            say!("disk-guard: saving the trees whose owners ended: {error}");
        }
        // A failure is said rather than ending the step, so the passes the
        // bands ask for still come, and leaves the trees to upkeep, as one
        // that lasts would otherwise survey them again every step.
        match cleared {
            Err(error) if error.kind() != io::ErrorKind::Interrupted => {
                say!("disk-guard: clearing the trees whose owners ended, left to upkeep: {error}");
                Ok(false)
            }
            cleared => cleared.map(|()| true),
        }
    }

    /// The pass over what the survey of `trees` alone offers inside them.
    fn clear_inside(&mut self, tick: &Tick, trees: &[PathBuf]) -> io::Result<()> {
        // Told as at work from before its survey, as a clear is.
        let aimed = (Some(Band::Healthy), Why::Ended);
        if !self.tell_before_survey(tick, trees.iter().map(PathBuf::as_path), aimed)
            && let Err(error) = self.write_status(tick.wall)
        {
            say!("disk-guard: writing the status before an ended tree's pass: {error}");
        }
        let part = crate::survey::inside(&self.config, trees);
        let (mut scan, offers, surveyed) = self
            .offers_within(tick, Some(&part), Some(trees))
            .inspect_err(|_| self.stop_telling(tick))?;
        let inside: Vec<Offer> = offers
            .into_iter()
            .filter(|offer| {
                trees
                    .iter()
                    .any(|tree| lies_in(&offer.candidate.path, tree))
            })
            .collect();
        let cleared = self.produce_on(tick, &inside, (Why::Ended, surveyed), &mut scan);
        // A tree with no builds left is common, and runs no pass to end
        // the telling.
        self.end_survey(tick, "ended", surveyed);
        cleared
    }

    /// A clear's passes over `inside`, one on each filesystem it spans,
    /// offered by the survey `surveyed`.
    pub(super) fn clear_on(
        &mut self,
        tick: &Tick,
        inside: &[Offer],
        scan: &mut Scan,
        surveyed: Walked,
    ) -> io::Result<()> {
        let devices: BTreeSet<u64> = inside.iter().map(|offer| offer.device).collect();
        for device in devices {
            let Some(watched) = self.watched.get(&device) else {
                continue;
            };
            let band = watched.band;
            let space = self.space(&watched.path)?;
            let thresholds = Thresholds::new(&self.config.bands, space.total);
            let here: Vec<Offer> = inside
                .iter()
                .filter(|offer| offer.device == device)
                .cloned()
                .collect();
            let aim = Aim {
                band,
                goal: Goal::Clear,
                why: Why::Clear,
                surveyed: Some(surveyed),
            };
            self.pass_on(tick, device, &here, aim, thresholds, scan);
        }
        Ok(())
    }

    /// Answers each collect asked for since the last step.
    pub(super) fn collects(&mut self, tick: &Tick) {
        let asked: Vec<_> = match &self.hearing {
            Some(hearing) => hearing.collects.try_iter().collect(),
            None => return,
        };
        for (path, band, responder) in asked {
            let reply = match self.collect(tick, &path, band) {
                // One that ran out while the store is listed again may have
                // left garbage only that listing names: on 7 December an
                // asker told twice that the garbage ran out rested its
                // disk six hours.
                Ok(End::Exhausted) if self.relisting() => {
                    Reply::Collected(crate::pass::RELISTING.to_owned())
                }
                Ok(end) => Reply::Collected(ending(&end)),
                Err(why) => Reply::Error(why),
            };
            responder.send(&reply);
        }
    }

    /// A pass of only the system's share of the store on the filesystem
    /// holding `path`, its generations and its garbage, in `band`, for the
    /// user daemon driving its order.
    pub(super) fn collect(&mut self, tick: &Tick, path: &Path, band: Band) -> Result<End, String> {
        // Answered as the deletes' rest is, so the user daemon's pass waits
        // with the store's garbage rather than counting a failure and taking
        // dearer files.
        if held_off(self.writers_held, band) {
            return Ok(End::Waiting);
        }
        let device = self
            .lies(path)
            .map_err(|error| format!("{}: {error}", crate::quoted(path)))?;
        let mount = match (self.store(), self.watched.get(&device)) {
            (Some((_, store)), Some(watched)) if store == device => watched.path.clone(),
            _ => {
                return Err(format!(
                    "no garbage is collected on {}",
                    crate::quoted(path)
                ));
            }
        };
        let space = self.space(&mount).map_err(|error| error.to_string())?;
        let thresholds = Thresholds::new(&self.config.bands, space.total);
        let mut here = self.generation_offers(tick);
        here.extend(self.garbage_offers(tick));
        // Neither takes a process to judge, so the scan is never read.
        let me = std::process::id();
        let mut scan = Scan::new(&self.processes, Path::new("/proc/locks"), me, FRESH);
        Ok(self.pass_on(
            tick,
            device,
            &here,
            Aim {
                band,
                goal: Goal::Reach,
                why: Why::Collect,
                surveyed: None,
            },
            thresholds,
            &mut scan,
        ))
    }
}

/// Where `candidate` lies for a clear asked of a folder, which is
/// never named through a link: an entry where its path leads, a
/// source's root being named through one at times, and a command
/// under its mark in the folder it runs in, where that leads. The
/// name a command goes by is no file, so nothing at that very name
/// is followed: an entry there may be a link, and followed it put
/// the command where the link leads.
fn lies(candidate: &Candidate) -> PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let path = &candidate.path;
    if !candidate.class.command() {
        return fs::canonicalize(path).unwrap_or_else(|_| path.clone());
    }
    // A folder that can't be resolved leaves the name as spelled.
    let real = crate::holders::unnamed(path).and_then(|folder| {
        let mark = &path.as_os_str().as_bytes()[folder.as_os_str().len()..];
        let mut real = fs::canonicalize(&folder).ok()?.into_os_string().into_vec();
        real.extend_from_slice(mark);
        Some(PathBuf::from(std::ffi::OsString::from_vec(real)))
    });
    real.unwrap_or_else(|| path.clone())
}

/// Whether `path` lies in `tree`, with the folder holding it resolved but
/// not the path itself: a store root is a link into the store, which
/// lies in the tree that holds the link.
fn lies_in(path: &Path, tree: &Path) -> bool {
    super::surveying::where_it_lies(path).starts_with(tree)
}

#[cfg(test)]
mod tests {
    use crate::band::Band;
    use crate::clock::Tick;
    use crate::daemon::Guard;
    use crate::daemon::Why;
    use crate::daemon::tests::{looks_answered, watched_at, watching};
    use std::io;
    use std::path::PathBuf;

    // The disk a pass is told at work on before its survey walks
    // is looked for through the step's one door, each folder in
    // turn until one lies on a watched disk, and each held as out:
    // held by nothing, a folder that didn't answer held the step
    // there with its status stamped as at work. No folder behind
    // the one found is asked, and so none of them can hold it; a
    // folder that can't be looked up is passed over; and the pass
    // is told on that folder's disk, whichever is watched beside
    // it, in the band handed with it or else in the disk's own.
    #[test]
    fn the_disk_a_pass_is_told_on_before_its_survey_is_looked_for_held_as_out() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = watching(home.path());
        let (gone, alone) = (home.path().join("gone"), home.path().join("scratch"));
        let folders = [gone.clone(), alone.clone(), home.path().to_owned()];
        // A folder that can't be looked up, the scratch folder on a
        // disk of its own, all else on another.
        let looks = looks_answered(&mut guard, move |path| match path {
            path if path == gone => Err(io::Error::other("gone")),
            path if path == alone => Ok(1),
            _ => Ok(2),
        });
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        let took = || std::mem::take(&mut *looks.lock().unwrap());
        let told_in = |guard: &mut Guard, folders: &[PathBuf], band: Option<Band>| {
            let asked = folders.iter().map(PathBuf::as_path);
            let told = guard.tell_before_survey(&tick, asked, (band, Why::Clear));
            let on = guard.passing.as_ref();
            let on = on.map(|passing| (passing.path.clone(), passing.band));
            (told, on, took())
        };
        let told = |guard: &mut Guard, folders: &[PathBuf]| told_in(guard, folders, None);
        let unwatched = told(&mut guard, &folders);
        guard.watch(&tick);
        guard
            .watched
            .insert(2, watched_at("/two", Band::Filling, None));
        drop(took());
        let first = guard.watched.get_mut(&1).map(|watched| {
            watched.band = Band::Healthy;
            (watched.path.clone(), Band::Healthy)
        });
        let watched = told(&mut guard, &folders);
        let turned = [folders[0].clone(), folders[2].clone(), folders[1].clone()];
        let other = told(&mut guard, &turned);
        let handed = told_in(&mut guard, &turned, Some(Band::Healthy));
        let held = |folders: &[PathBuf]| -> Vec<(PathBuf, bool)> {
            folders
                .iter()
                .map(|folder| (folder.clone(), true))
                .collect()
        };
        assert_eq!(
            (unwatched, watched, other, handed),
            (
                (false, None, held(&folders)),
                (true, first, held(&folders[..2])),
                (
                    true,
                    Some((PathBuf::from("/two"), Band::Filling)),
                    held(&turned[..2])
                ),
                (
                    true,
                    Some((PathBuf::from("/two"), Band::Healthy)),
                    held(&turned[..2])
                )
            ),
            "a pass was told at work on a disk nothing watched; or wasn't told on \
             the disk of the first folder asked that could be looked up, whichever \
             of two watched disks that lay on, in that disk's band or in the one \
             handed with it; or a folder's disk wasn't looked for up to that one \
             and no further, or was with the step held as out by nothing; or the \
             status the telling writes, in the case's own folder, couldn't be \
             written, which leaves a pass told on none"
        );
    }

    // A collect's refusal is answered to its asker, whose pass says
    // it as why the ask failed. The folder is the asker's to name:
    // said as it is, one holding a line break wrote a line of that
    // guard's own.
    #[test]
    fn a_collect_refused_names_its_folder_quoted() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = watching(home.path());
        let tick = Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        let (here, gone) = (home.path().join("one\ntwo"), home.path().join("no\none"));
        std::fs::create_dir(&here).unwrap();
        let refused = [&here, &gone].map(|folder| {
            let refused = guard.collect(&tick, folder, Band::Filling).err();
            let named = refused
                .as_ref()
                .map(|why| why.contains(&crate::quoted(folder)));
            let broken = refused.as_ref().is_some_and(|why| why.contains('\n'));
            let storeless = refused.is_some_and(|why| why.starts_with("no garbage"));
            (named, broken, storeless)
        });
        assert_eq!(
            refused,
            [(Some(true), false, true), (Some(true), false, false)],
            "a collect for a folder that holds no store wasn't refused as one, or \
             one for a folder that isn't there wasn't refused for its lookup; or a \
             refusal named a folder whose name holds a line break as it is, the \
             break with it"
        );
    }
}
