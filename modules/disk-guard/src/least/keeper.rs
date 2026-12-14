//! The keeper of each day's least and most, as a guard's heartbeat
//! calls it: what it reads of the file once, what it writes and when.
//!
//! Apart from the days themselves so each stays read whole: the days
//! say what a reading changes, and the keeper when that is written.

use super::{Days, Due, FAR, FILE, Least, PLACES, Place, SAVE_EVERY, UNREAD, note, read, room};
use crate::state;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Each place's most by the day, as a file that holds `least` does.
fn filed(least: &Least) -> BTreeMap<String, Days> {
    let places = least.places.iter();
    places
        .map(|(path, place)| (path.clone(), place.most.clone()))
        .collect()
}

/// What hears each line a keeper says, where it isn't the guard's log.
pub type Hears = Box<dyn Fn(&str) + Send>;

/// A place a guard watches at a beat and, where both were read of one
/// disk, the disk it is on and what it has in use.
pub type Watched = (PathBuf, Option<(u64, u64)>);

/// Keeps each day's least as a guard's heartbeat calls it.
pub struct Keeper {
    state: PathBuf,
    /// Whether the file is for any account to read, as the machine's
    /// is: an account's guard keeps its own to its account.
    shared: bool,
    /// What the last guard kept and this one has since: none until a
    /// beat with a disk has read the file.
    least: Option<Least>,
    /// When what it holds and the file doesn't is to be written, or
    /// none where the file holds it all. Due now, a write that failed
    /// is tried again at the next beat, changed or not.
    owed: Option<Due>,
    /// When a write was last tried: a day's most that rose waits
    /// `SAVE_EVERY` from then, so a disk too full to take it isn't
    /// asked at every beat.
    tried: Option<f64>,
    /// Each place's most by the day as the file holds it, from the
    /// read or the last write that landed: a rise `FAR` over it is
    /// written at its beat, while the last write tried landed.
    filed: BTreeMap<String, Days>,
    /// The places it has said keep a most this guard can't read.
    odd: BTreeSet<String>,
    /// What last failed, the read or the write, why, and the day it
    /// was said: said once a day for as long as both stand.
    failed: Option<(String, String, String)>,
    /// The day the file first failed to read, while it does.
    unread_since: Option<String>,
    /// Whether it has said that more places are watched than are kept.
    crowded: bool,
    hears: Option<Hears>,
}

impl Keeper {
    /// A keeper writing to the state folder `state`, going on from what
    /// the last guard kept, for any account to read where `shared` and
    /// for its owner alone where not. The file is read at the first
    /// beat with a disk, so a guard that watches none touches nothing.
    #[must_use]
    pub fn new(state: PathBuf, shared: bool) -> Keeper {
        Keeper {
            state,
            shared,
            least: None,
            owed: None,
            tried: None,
            filed: BTreeMap::new(),
            odd: BTreeSet::new(),
            failed: None,
            unread_since: None,
            crowded: false,
            hears: None,
        }
    }

    /// Has each line it says go to `hears` and not the guard's log.
    pub fn heard_by(&mut self, hears: Hears) {
        self.hears = Some(hears);
    }

    /// Whether the most `least` holds of `place` today stands `FAR`
    /// or more over what the file holds of it, or the file holds none.
    fn far(&self, least: &Least, now: f64, place: &str) -> bool {
        let today = crate::swap::day(now);
        let most = |days: &Days| days.get(&today).copied();
        let Some(risen) = least.places.get(place).and_then(|kept| most(&kept.most)) else {
            return false;
        };
        (self.filed.get(place).and_then(most)).is_none_or(|held| risen >= held.saturating_add(FAR))
    }

    fn say(&self, line: &str) {
        match &self.hears {
            Some(hears) => hears(line),
            None => say!("{line}"),
        }
    }

    /// Says that `doing`, the read or the write, failed for `why`, once
    /// a day for as long as it fails so: a disk that is full fails
    /// every beat, a write that fails as the read before it did is
    /// said as its own, and one that fails for weeks stands in each
    /// day's log, not only in the day's the guard started on.
    fn fails(&mut self, now: f64, doing: &str, why: String) {
        let failed = (doing.to_owned(), why, crate::swap::day(now));
        if self.failed.as_ref() != Some(&failed) {
            self.say(&format!("disk-guard: {doing}: {}", failed.1));
            self.failed = Some(failed);
        }
    }

    /// What the last guard kept, or nothing where there is no file. One
    /// that isn't what a guard keeps is said and set aside as `UNREAD`,
    /// whatever was set aside before, and the days start again. One
    /// that can't be read for another reason, as a disk's error, is
    /// left as it is and said, and none: nothing is kept or written
    /// until a beat can read it, since a write would take its days.
    /// Whether such an error passes isn't the guard's to tell: one may
    /// at the next beat, as a guard out of handles for one, so the day
    /// it begins it is said as tried again, and only on a day after is
    /// it said with the way out, which costs the days the file holds:
    /// its owner moves it aside. That it fails no longer is said too,
    /// whether the file reads or is gone.
    fn kept(&mut self, now: f64) -> Option<Least> {
        let file = self.state.join(FILE);
        let error = match read(&self.state) {
            Ok(least) => {
                if self.unread_since.take().is_some() {
                    let reads = format!("disk-guard: reading {} fails", file.display());
                    self.say(&format!(
                        "{reads} no longer, so each disk's days are kept again"
                    ));
                }
                return Some(least);
            }
            Err(error) => error,
        };
        if error.kind() != std::io::ErrorKind::InvalidData {
            let today = crate::swap::day(now);
            let since = self.unread_since.get_or_insert_with(|| today.clone());
            let unread = if *since == today {
                format!(
                    "reading {}, so no day is kept until it reads, which is tried again \
                     at each beat",
                    file.display()
                )
            } else {
                format!(
                    "reading {}, as since {since}, so no day is kept until it reads, or \
                     is moved aside for the days to start again",
                    file.display()
                )
            };
            self.fails(now, &unread, error.to_string());
            return None;
        }
        let aside = self.state.join(UNREAD);
        let set_aside = match std::fs::rename(&file, &aside) {
            Ok(()) => format!("set aside as {}", aside.display()),
            Err(error) => format!("written over, since it can't be set aside: {error}"),
        };
        self.say(&format!(
            "disk-guard: {} won't read, so each disk's days start again and it's \
             {set_aside}: {error}",
            file.display()
        ));
        Some(Least::default())
    }

    /// Keeps what each of `disks` had in use at `now`, each given as the
    /// place watched and, where both were read, its disk and its bytes,
    /// where it's a day's least. A place that wasn't read is watched
    /// all the same, so it keeps its room. A place whose path isn't
    /// text has no days kept, since the file names each by its path,
    /// nor one past the `PLACES` a guard may watch at once, which is
    /// said once.
    pub fn beat(&mut self, now: f64, disks: impl IntoIterator<Item = Watched>) {
        let disks: Vec<(String, Option<(u64, u64)>)> = disks
            .into_iter()
            .filter_map(|(place, read)| Some((place.to_str()?.to_owned(), read)))
            .collect();
        if self.least.is_none() && disks.iter().any(|(_, read)| read.is_some()) {
            self.least = self.kept(now);
            self.filed = self.least.as_ref().map(filed).unwrap_or_default();
        }
        // Taken out for the beat, so what it says can be said beside.
        if let Some(mut least) = self.least.take() {
            self.keep(&mut least, now, &disks);
            self.least = Some(least);
        }
    }

    /// Says once of `place` that the file keeps a most of it this
    /// guard can't read, where it does: the place then gains no most
    /// for as long as that one stands, and nothing else would say why.
    fn says_odd(&mut self, least: &Least, place: &str) {
        let odd = least.places.get(place).is_some_and(Place::most_unread);
        if odd && self.odd.insert(place.to_owned()) {
            self.say(&format!(
                "disk-guard: {} keeps a most of {place} in a shape this guard doesn't \
                 read, so it keeps no day's most of that place while that one stands",
                self.state.join(FILE).display()
            ));
        }
    }

    /// Keeps what `disks` say at `now` in `least`, and writes it where
    /// a least, a day or a disk changed or the last such write failed,
    /// and a most that rose with it, `SAVE_EVERY` from the last write
    /// tried, or at its beat where it rose `FAR` over what the file
    /// holds and the last write tried didn't fail.
    fn keep(&mut self, least: &mut Least, now: f64, disks: &[(String, Option<(u64, u64)>)]) {
        let watched = |path: &str| disks.iter().any(|(place, _)| place == path);
        let mut unkept = Vec::new();
        let mut far = false;
        // Whether a place with no day kept went unread: where it would
        // have had no room, it is one past those kept, and the guard is
        // as crowded as it was.
        let mut unread = false;
        for (place, read) in disks {
            let Some((disk, used)) = read else {
                unread |= !least.places.contains_key(place);
                continue;
            };
            if room(least, now, place, &watched) {
                let due = note(least, now, place, *disk, *used);
                far |= due == Some(Due::Soon) && self.far(least, now, place);
                self.owed = self.owed.max(due);
                self.says_odd(least, place);
            } else {
                unkept.push(place);
            }
        }
        if let Some(place) = unkept.first().filter(|_| !self.crowded) {
            self.say(&format!(
                "disk-guard: more than {PLACES} places are watched at once, so no day's \
                 least is kept of {} of them, {place} the first",
                unkept.len()
            ));
        }
        // No room: each place kept is watched still.
        let full = least.places.keys().all(|path| watched(path));
        self.crowded = !unkept.is_empty() || (self.crowded && unread && full);
        // A clock set back writes too, rather than wait out the time
        // it was set back by.
        let waited = self
            .tried
            .is_none_or(|at| now - at >= SAVE_EVERY || now < at);
        // A rise far over the file doesn't wait, unless the last write
        // tried failed: a disk that fills until it has no room is one
        // whose most stands far over its file, and it isn't asked at
        // every beat for a most.
        let due = match self.owed {
            Some(Due::Now) => true,
            Some(Due::Soon) => waited || (far && self.failed.is_none()),
            None => false,
        };
        if !due {
            return;
        }
        self.tried = Some(now);
        // Unflushed: this is the heartbeat's thread, and a flush on a
        // disk that's filling waits behind whatever fills it. A least
        // a machine that stops takes with it is read again at the next
        // beat, for today, and a most it takes is the day's most less
        // what rose since the last write, under `FAR`; a file it
        // leaves that won't read is said.
        let file = self.state.join(FILE);
        let written = if self.shared {
            state::share_unflushed(&file, least)
        } else {
            state::save_unflushed(&file, least)
        };
        match written {
            Ok(()) => {
                self.owed = None;
                self.failed = None;
                self.filed = filed(least);
            }
            Err(error) => self.fails(now, "keeping each disk's least use", error.to_string()),
        }
    }
}
