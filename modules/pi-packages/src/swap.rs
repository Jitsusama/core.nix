//! One built version's swap: asked of its guard where the package names
//! one, warmed, made unless the guard or a hold says it waits, then read
//! and turned back where the reading says to (guard.rs), with that it
//! goes and how it comes back kept among the package's lines before it
//! is made, and what became of it after (moves.rs).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::config::{Config, Package};
use crate::guard::{self, Asked, Guard, Read, Swap};
use crate::hold;
use crate::moves::{self, Move, What};
use crate::owed;
use crate::run::{Done, swap_in};
use crate::version::{self, Place};
use crate::warm;

/// What `current` holds again, where a build is of the commit it names.
#[derive(Clone, Copy)]
pub(crate) enum Again {
    /// Its dependencies resolved outside the root.
    Rebuilt,
    /// It was made as the settings no longer say.
    Relaid,
}

impl Again {
    /// What a build is of: a version whose links are `stale`, one
    /// `installed` and made otherwise, or a commit `current` doesn't
    /// name, which is nothing again.
    pub(crate) fn of(stale: bool, installed: bool) -> Option<Self> {
        match (stale, installed) {
            (true, _) => Some(Self::Rebuilt),
            (false, true) => Some(Self::Relaid),
            (false, false) => None,
        }
    }
}

/// A version built, and what `current` names as it is about to move.
pub(crate) struct Built<'a> {
    pub(crate) commit: &'a str,
    /// The name its folder goes by among the versions.
    pub(crate) folder: &'a str,
    pub(crate) path: &'a Path,
    /// The commit `current` names, where it names one.
    pub(crate) from: Option<&'a str>,
    /// Whether the branch doesn't hold what `current` names.
    pub(crate) crosses: bool,
    pub(crate) again: Option<Again>,
    /// Whether this update fetched the mirror the commit was read in.
    pub(crate) fetched: bool,
}

/// What swapping a built version in came to.
pub(crate) struct Swapped {
    pub(crate) done: Done,
    pub(crate) unwarmed: Vec<String>,
    pub(crate) unkept: Option<String>,
    /// What the reading after said as it kept the swap.
    pub(crate) noted: Option<String>,
}

impl Swapped {
    /// A swap that came to `done` before any pi was warmed.
    fn unwarmed(done: Done, unkept: Option<String>) -> Self {
        Self {
            done,
            unwarmed: Vec::new(),
            unkept,
            noted: None,
        }
    }
}

/// What a guard said as its swap came up: that it goes, with whether it
/// restarts and the file its reading before was kept in, or what the
/// update did in its place, with why that couldn't be kept.
enum Gate {
    Goes {
        restarts: bool,
        before: Option<PathBuf>,
    },
    Waits(Done, Option<String>),
}

/// A swap between two versions of a package that names a guard.
struct Guarded<'a> {
    guard: &'a Guard,
    place: &'a Place,
    key: &'a Path,
    /// The folder `current` leads to, and the link's own words for it,
    /// which a turn back puts back: none where it leads nowhere.
    from: PathBuf,
    back: Option<PathBuf>,
    from_commit: &'a str,
    built: &'a Built<'a>,
    /// The folder of its repository the package is, where it is one.
    folder: Option<&'a str>,
    mirror: PathBuf,
    scratch: PathBuf,
}

impl<'a> Guarded<'a> {
    /// The guarded swap `built` makes, where the package names a guard
    /// and `current` names another commit: a first install is guarded by
    /// nothing, since pi can't load the package until it is made, and a
    /// version made again holds the code `current` already names. A
    /// `current` that leads nowhere is guarded all the same, by its own
    /// path: what is asked of a folder that isn't there can't tell, so
    /// waits, and there is nothing to turn back to.
    fn of(package: &'a Package, place: &'a Place, built: &'a Built<'a>) -> Option<Self> {
        let guard = package.guard.as_ref()?;
        let from_commit = built.from.filter(|_| built.again.is_none())?;
        let led = fs::canonicalize(place.current()).ok();
        let back = led.as_ref().and(fs::read_link(place.current()).ok());
        Some(Self {
            guard,
            place,
            key: &package.key,
            from: led.unwrap_or_else(|| place.current()),
            back,
            from_commit,
            built,
            folder: package.folder.as_deref(),
            mirror: place.mirror(),
            scratch: place.dir.join(".guard"),
        })
    }

    fn swap(&self) -> Swap<'_> {
        Swap {
            key: self.key,
            from: &self.from,
            to: self.built.path,
            from_commit: self.from_commit,
            to_commit: self.built.commit,
            mirror: &self.mirror,
            folder: self.folder,
            fetched: self.built.fetched,
            scratch: &self.scratch,
        }
    }

    /// A line of what became of the swap, timed as it is made: an
    /// update's own time is when it began, and a build, a warm and a
    /// reading of minutes lie between that and its lines, so one timed
    /// by it said a swap went minutes before `current` moved.
    fn line(&self, what: What, restarts: bool) -> Move {
        let now = SystemTime::now();
        Move::of(now, what, Some(self.from_commit), self.built.commit).restarting(Some(restarts))
    }

    /// The swap waiting for `why`, kept among the package's lines.
    fn waits(&self, restarts: bool, why: String) -> Gate {
        let line = self.line(What::Waits, restarts).because(&why);
        let unkept = moves::keep(self.place, &line).err();
        let done = Done::Waits {
            commit: self.built.commit.to_owned(),
            why,
            restarts,
        };
        Gate::Waits(done, unkept)
    }

    /// Ask the guard whether the swap goes.
    fn asked(&self) -> Gate {
        match guard::asked(self.guard, &self.swap()) {
            Asked::Goes { restarts } => Gate::Goes {
                restarts,
                before: None,
            },
            Asked::Waits { restarts, why } => self.waits(restarts, why),
        }
    }

    /// Ask the guard again, as the last thing before the swap, and make
    /// its reading before: the warm between the first asking and here
    /// takes minutes, and what the swap waited on may have come back.
    fn ready(&self) -> Gate {
        let restarts = match self.asked() {
            Gate::Goes { restarts, .. } => restarts,
            waits @ Gate::Waits(..) => return waits,
        };
        let before = match &self.guard.after {
            None => None,
            Some(after) => match guard::before(after, &self.swap(), restarts) {
                Ok(file) => Some(file),
                Err(why) => {
                    let why = format!("its reading before the swap couldn't be made: {why}");
                    return self.waits(restarts, why);
                }
            },
        };
        Gate::Goes { restarts, before }
    }

    /// Note, before `current` moves, that the swap is to be read: a
    /// run that ends between the two leaves the note, and the next run
    /// keeps the swap as one that went unread (owed.rs).
    fn owe(&self, restarts: bool) -> Result<(), String> {
        let line = self
            .line(What::Unread, restarts)
            .because("the update ended before its reading after was made");
        owed::owe(self.place, &line).map_err(|why| {
            format!("that it is to be read couldn't be noted first, so nothing moved: {why}")
        })
    }

    /// How the swap comes back, as it is said before `current` moves: by
    /// itself where a reading after stands behind it, which `read` says,
    /// and the link it leaves can be put back, and otherwise that
    /// nothing turns it back.
    fn comes_back(&self, read: bool) -> &'static str {
        match (read, &self.back) {
            (false, _) => "nothing reads it after, so nothing turns it back by itself",
            (true, None) => "what current led to is gone, so nothing can turn it back",
            (true, Some(_)) => {
                "it comes back by itself: where its reading after says to, current is turned \
                 back to what it left"
            }
        }
    }

    /// Keep, as the last thing before `current` moves, that the swap
    /// goes and how it comes back. It is kept once the guard was asked
    /// the last time and no hold stands, so a swap that waits is never
    /// said to go, and one whose line can't be kept isn't made: a swap
    /// that may end sessions says so first or doesn't go. The note that
    /// it is to be read is taken away with it, nothing having moved.
    fn goes(&self, restarts: bool, read: bool) -> Result<(), String> {
        let line = self
            .line(What::Goes, restarts)
            .because(self.comes_back(read));
        moves::keep(self.place, &line).map_err(|why| {
            owed::read(self.place);
            format!("that it goes couldn't be kept first, so nothing moved: {why}")
        })
    }

    /// Keep that the swap said to go wasn't made, where `current` still
    /// doesn't name the version built: left as it was, the line that it
    /// goes would stand as the newest, and status would say a swap was
    /// going, with a turn back behind it, that never moved. Where the
    /// link did move before `error`, the note stands and the next run
    /// keeps the swap as unread (owed.rs).
    fn unmade(&self, restarts: bool, error: &str) {
        if self.place.current_commit().as_deref() == Some(self.built.commit) {
            return;
        }
        let why = format!("it was to go, and current couldn't be moved: {error}");
        // Its own failure is said by the error the update ends on.
        let _ = moves::keep(self.place, &self.line(What::Waits, restarts).because(&why));
        owed::read(self.place);
    }

    /// Turn `current` back to the link `back`, with `to` kept as
    /// turned back first: a run stopped between the two takes the
    /// commit no second time. A link that can't be moved takes the
    /// mark away again, since the package stays on the commit, and one
    /// marked there would keep every later commit from it.
    fn turn_back(&self, back: &Path, to: &str, why: &str, now: SystemTime) -> Result<(), String> {
        moves::turn_back(self.place, to, why, now)
            .map_err(|error| format!("it couldn't be kept as turned back: {error}"))?;
        version::swap(self.place, back, now).map_err(|error| {
            match moves::take_again(self.place, to) {
                Ok(_) => error,
                Err(stays) => format!("{error}; and its mark stays: {stays}"),
            }
        })
    }

    /// Read how the swap went, now that `current` has moved, and turn
    /// it back where the reading says to: what it came to, why that
    /// couldn't be kept and what the reading said as it kept the swap.
    fn read(
        &self,
        now: SystemTime,
        restarts: bool,
        before: Option<&Path>,
    ) -> (Done, Option<String>, Option<String>) {
        let from = self.from_commit.to_owned();
        let to = self.built.commit.to_owned();
        let read = match (&self.guard.after, before) {
            (Some(after), Some(before)) => guard::after(after, &self.swap(), restarts, before),
            _ => Read::Kept(None),
        };
        let kept = |what, why: Option<&str>| {
            let line = self.line(what, restarts);
            let line = why.map_or(line.clone(), |why| line.because(why));
            moves::keep(self.place, &line).err()
        };
        let unread = |from, to, why: String| {
            let unkept = kept(What::Unread, Some(&why));
            (Done::Unread { from, to, why }, unkept, None)
        };
        let came = match (read, self.back.as_deref()) {
            (Read::Kept(said), _) => {
                let unkept = kept(What::Moved, said.as_deref());
                let from = Some(from);
                (Done::Moved { from, to }, unkept, said)
            }
            (Read::Unread(why), _) => unread(from, to, why),
            (Read::TurnBack(why), None) => {
                let why = format!("it was to be turned back, and what it left is gone: {why}");
                unread(from, to, why)
            }
            (Read::TurnBack(why), Some(back)) => match self.turn_back(back, &to, &why, now) {
                Ok(()) => {
                    let unkept = kept(What::TurnedBack, Some(&why));
                    let done = Done::TurnedBack {
                        commit: to,
                        to: from,
                        why,
                    };
                    (done, unkept, None)
                }
                Err(error) => {
                    let why = format!("it was to be turned back ({why}), and wasn't: {error}");
                    unread(from, to, why)
                }
            },
        };
        owed::read(self.place);
        came
    }
}

/// Swap a built version in: ask its guard where it has one, warm each
/// pi's cache, and move `current` unless the guard or a hold says it
/// waits; then read how it went and turn it back where that says to.
pub(crate) fn swap_built(
    config: &Config,
    package: &Package,
    place: &Place,
    built: &Built,
    now: SystemTime,
    env: &[(String, String)],
) -> Result<Swapped, String> {
    let commit = built.commit.to_owned();
    let guarded = Guarded::of(package, place, built);
    // Asked before the warm, so a swap that waits costs each run that
    // finds it waiting a few reads and no pi.
    if let Some(Gate::Waits(done, unkept)) = guarded.as_ref().map(Guarded::asked) {
        return Ok(Swapped::unwarmed(done, unkept));
    }
    let unwarmed = warm::warm(config, package, built.path, &warm::pis(config), env);
    let gate = guarded.as_ref().map(|guarded| (guarded, guarded.ready()));
    let read = match gate {
        Some((_, Gate::Waits(done, unkept))) => {
            return Ok(Swapped {
                done,
                unwarmed,
                unkept,
                noted: None,
            });
        }
        Some((guarded, Gate::Goes { restarts, before })) => Some((guarded, restarts, before)),
        None => None,
    };
    // A hold put while the warm ran, or while the guard was asked
    // again, stands too: it is the last thing read before the link
    // moves. A package with no version is installed whatever holds.
    if let Some(hold) = hold::standing(config, now).filter(|_| built.from.is_some()) {
        return Ok(Swapped {
            done: Done::OnHold { commit, hold },
            unwarmed,
            unkept: None,
            noted: None,
        });
    }
    if let Some((guarded, restarts, before)) = &read {
        guarded.owe(*restarts)?;
        guarded.goes(*restarts, before.is_some())?;
    }
    let crossing = built
        .from
        .filter(|_| built.crosses && built.again.is_none())
        .map(|from| (from, built.commit));
    let target = Path::new("versions").join(built.folder);
    if let Err(error) = swap_in(config, package, place, &target, now, crossing) {
        if let Some((guarded, restarts, _)) = &read {
            guarded.unmade(*restarts, &error);
        }
        return Err(error);
    }
    let (done, unkept, noted) = match (read, built.again) {
        (Some((guarded, restarts, before)), _) => guarded.read(now, restarts, before.as_deref()),
        (None, Some(Again::Rebuilt)) => (Done::Rebuilt { commit }, None, None),
        (None, Some(Again::Relaid)) => (Done::Relaid { commit }, None, None),
        (None, None) => {
            let line = Move::of(now, What::Moved, built.from, built.commit);
            let done = Done::Moved {
                from: built.from.map(str::to_owned),
                to: commit,
            };
            (done, moves::keep(place, &line).err(), None)
        }
    };
    Ok(Swapped {
        done,
        unwarmed,
        unkept,
        noted,
    })
}
