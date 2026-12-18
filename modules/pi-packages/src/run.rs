//! One update of every package, each under its own lock, swapping at
//! most once an hour, and never while a hold stands (hold.rs).

use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::config::{Config, Package};
use crate::crossing::{self, Crossing};
use crate::environment;
use crate::follows::{self, Followed, Names};
use crate::guard::{self, Asked, Guard, Read, Swap};
use crate::hold::{self, Hold};
use crate::moves::{self, Move, What};
use crate::version::{self, Place};
use crate::{jiti, loaded, warm};

/// The least time between two swaps on this machine, across every package.
///
/// Each swap moves `current` under every running pi, and each pi follows
/// it at its next reload, which rewrites its whole prompt cache when the
/// new version declares a tool differently. On 8 November five installs
/// between 18:49 and 20:36 cost about $45 of rewritten cache in an hour,
/// across some 70 sessions, so what merges within the hour is swapped in
/// together.
pub const SPACING: Duration = Duration::from_hours(1);

/// Whether an update waits out [`SPACING`] before swapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// Swap only once an hour has passed since the last swap: the timer's
    /// way, and a hand run's unless it says otherwise.
    Spaced,
    /// Swap at once, for a fix that unblocks work or one somebody waits on.
    Now,
}

/// Why an update builds nothing for a package that has a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wait {
    /// The last swap was within [`SPACING`]; the next may come at this time.
    Spacing(SystemTime),
    /// Somebody holds swaps.
    Hold(Hold),
}

impl Wait {
    /// What an update did for a package whose `commit` waits so.
    fn of(&self, commit: String) -> Done {
        match self {
            Self::Spacing(until) => Done::Held {
                commit,
                until: *until,
            },
            Self::Hold(hold) => Done::OnHold {
                commit,
                hold: hold.clone(),
            },
        }
    }
}

/// What an update did for one package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// `current` already pointed at the commit asked for: the branch's
    /// head, the one the ref it follows names, or the one an update
    /// named.
    Current { commit: String },
    /// `current` stayed where it was, since the ref the package follows
    /// names a commit that isn't past it, or none yet (follows.rs).
    Stays {
        commit: String,
        /// The commit the ref names, when it names one, by where it
        /// sits against what is installed.
        names: Option<Names>,
    },
    /// `current` was moved, from the version it pointed at, if any.
    Moved { from: Option<String>, to: String },
    /// `current` stayed at the branch's head, but its version was built
    /// again and swapped in, since its dependencies resolved outside the
    /// root (version.rs, `links_elsewhere`).
    Rebuilt { commit: String },
    /// `current` stayed at the commit, but its version was made again
    /// and swapped in, since the settings turned the package between a
    /// whole repository and a folder of one (version.rs,
    /// `laid_otherwise`).
    Relaid { commit: String },
    /// Another update holds this package's lock, so this one left it.
    Busy,
    /// The branch has moved, but the last swap was within [`SPACING`], so
    /// `current` stays and nothing is built until `until`.
    Held { commit: String, until: SystemTime },
    /// The branch has moved, but a hold stands, so `current` stays and
    /// nothing is built until it ends.
    OnHold { commit: String, hold: Hold },
    /// The new commit's build failed, so `current` was left where it was.
    Failed { commit: String, why: String },
    /// The new commit was built, and the package's guard says its swap
    /// waits, so `current` stays and the version is kept for the run
    /// that finds nothing waiting (guard.rs).
    Waits {
        commit: String,
        why: String,
        /// Whether the swap restarts something its person meets.
        restarts: bool,
    },
    /// `current` moved to `commit`, and what read how the swap went
    /// turned it back to `to`, the commit it had left. The commit is
    /// kept as turned back (moves.rs).
    TurnedBack {
        commit: String,
        to: String,
        why: String,
    },
    /// `current` stays at `commit`, since `turned`, the commit an update
    /// would take, was turned back before, and nothing named it since.
    KeptFrom {
        commit: String,
        turned: String,
        why: String,
    },
    /// `current` moved from `from` to `to`, and what read how the swap
    /// went couldn't tell, so it stands, unread.
    Unread {
        from: String,
        to: String,
        why: String,
    },
}

/// What an update did for one package, with what it removed and what it
/// could not fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub done: Done,
    /// `current` moved to a commit of a branch that doesn't hold the
    /// one it left, whether the package follows a ref or its branch's
    /// head: nothing says the move was forward (follows.rs).
    pub crossed: bool,
    /// Old versions removed, nothing using them.
    pub removed: usize,
    /// Why the mirror could not be fetched, when it could not; the last
    /// commit it saw was used.
    pub unfetched: Option<String>,
    /// Why each pi whose cache could not be warmed before the swap
    /// wasn't (warm.rs); the swap went ahead.
    pub unwarmed: Vec<String>,
    /// Why what became of the swap couldn't be kept among the package's
    /// lines (moves.rs), when it couldn't; the swap went as it says.
    pub unkept: Option<String>,
}

/// Update each package in turn; one failing never stops the next.
///
/// Whether the hour is up is decided once, before the first package, so
/// every package that moved swaps in the same run, and one swapping
/// doesn't hold the next. A hold stands whatever the pace, `--now`
/// included.
#[must_use]
pub fn update(
    config: &Config,
    now: SystemTime,
    pace: Pace,
) -> Vec<(Package, Result<Outcome, String>)> {
    let wait = waited(config, now, pace);
    config
        .packages
        .iter()
        .map(|package| {
            let outcome = update_one(config, package, now, wait.as_ref());
            (package.clone(), outcome)
        })
        .collect()
}

/// Update the one package whose key is `key` to `commit` rather than its
/// branch's head, leaving every other package as it is: `None` when no
/// package has that key. The hour and a hold are weighed as for
/// [`update`].
#[must_use]
pub fn update_at(
    config: &Config,
    now: SystemTime,
    pace: Pace,
    key: &Path,
    commit: &str,
) -> Option<(Package, Result<Outcome, String>)> {
    let package = config.packages.iter().find(|package| package.key == key)?;
    let wait = waited(config, now, pace);
    let outcome = update_to(config, package, now, wait.as_ref(), Some(commit));
    Some((package.clone(), outcome))
}

/// What an update waits on, decided once for every package it updates.
fn waited(config: &Config, now: SystemTime, pace: Pace) -> Option<Wait> {
    match (hold::standing(config, now), pace) {
        (Some(hold), _) => Some(Wait::Hold(hold)),
        (None, Pace::Spaced) => held_until(config, now).map(Wait::Spacing),
        (None, Pace::Now) => None,
    }
}

/// Where the time of the last swap on this machine is kept, as a file's
/// modification time under the root every package lives in.
#[must_use]
pub fn last_swap(config: &Config) -> PathBuf {
    config.root.join(".last-swap")
}

/// When the next swap may happen, if that is still to come.
fn held_until(config: &Config, now: SystemTime) -> Option<SystemTime> {
    let last = fs::metadata(last_swap(config))
        .and_then(|marker| marker.modified())
        .ok()?;
    let until = last + SPACING;
    (until > now).then_some(until)
}

fn mark_swap(config: &Config, now: SystemTime) -> Result<(), String> {
    let marker = last_swap(config);
    fs::create_dir_all(&config.root)
        .map_err(|error| format!("{}: {error}", config.root.display()))?;
    let file = File::create(&marker).map_err(|error| format!("{}: {error}", marker.display()))?;
    file.set_modified(now)
        .map_err(|error| format!("{}: {error}", marker.display()))
}

/// Update one package: fetch, build the branch's head when `current` is
/// elsewhere, or build it again when its dependencies resolve outside the
/// root, swap it in, and remove what nothing uses. Given a `wait`, a
/// package that already has a version keeps it and builds nothing; one
/// with none is installed anyway, since pi can't load it at all until it
/// is.
///
/// # Errors
///
/// Says why the package could not be updated at all, which leaves
/// `current` where it was.
pub fn update_one(
    config: &Config,
    package: &Package,
    now: SystemTime,
    wait: Option<&Wait>,
) -> Result<Outcome, String> {
    update_to(config, package, now, wait, None)
}

/// The commit an update takes: the branch's head, or the one named once
/// it is on the branch's line and at or past what is installed. Either,
/// where the branch doesn't hold what is installed, is no step back to
/// guard, and crosses as a followed ref's commit does (follows.rs): a
/// head is said to cross only where git says the branch doesn't hold
/// it, so a mirror git can't read stops no update that follows none.
fn chosen(
    config: &Config,
    package: &Package,
    place: &Place,
    head: &str,
    named: Option<&str>,
    env: &[(String, String)],
) -> Result<Followed, String> {
    // Whether the branch holds what is installed.
    let on_branch = |installed: &str| version::reaches(config, place, installed, head, env);
    let Some(named) = named else {
        let crosses = place
            .current_commit()
            .is_some_and(|installed| !on_branch(&installed).unwrap_or(true));
        let head = head.to_owned();
        return Ok(if crosses {
            Followed::Crosses(head)
        } else {
            Followed::Takes(head)
        });
    };
    if !version::reaches(config, place, named, head, env)? {
        return Err(format!(
            "{named} is not on {}'s line, so nothing was built",
            package.branch
        ));
    }
    let Some(installed) = place.current_commit() else {
        return Ok(Followed::Takes(named.to_owned()));
    };
    if version::reaches(config, place, &installed, named, env)? {
        return Ok(Followed::Takes(named.to_owned()));
    }
    if !on_branch(&installed)? {
        return Ok(Followed::Crosses(named.to_owned()));
    }
    Err(
        if version::reaches(config, place, named, &installed, env)? {
            format!(
                "{named} is behind {installed}, which is installed, so nothing was built; \
             a step back is its own act"
            )
        } else {
            format!(
                "{named} neither holds {installed}, which is installed, nor is held by it, \
             so nothing was built; a step aside is its own act"
            )
        },
    )
}

/// Swap `folder` in as `current` and mark the swap. A move that is a
/// crossing, given as the commit left and the one taken, is noted
/// before the link moves and kept on file once `current` reads the
/// commit taken, whatever failed after the link moved: a crossing
/// that landed is kept though its update ends in an error and says
/// nothing of it, and one whose line can't be written stays noted,
/// for the next run to keep (crossing.rs).
fn swap_in(
    config: &Config,
    package: &Package,
    place: &Place,
    folder: &str,
    now: SystemTime,
    crossing: Option<(&str, &str)>,
) -> Result<(), String> {
    let across = |from: &str, to: &str| {
        format!(
            "from {from} to {to} of {}, which doesn't hold {from}",
            package.branch
        )
    };
    if let Some((from, to)) = crossing {
        crossing::owe(place, &Crossing::of(now, from, to, &package.branch)).map_err(|why| {
            format!(
                "it would move {}, and that couldn't be noted first, so nothing moved: {why}",
                across(from, to)
            )
        })?;
    }
    let swapped = version::swap(place, folder, now);
    if let Some((from, to)) = crossing {
        crossing::settle(place).map_err(|why| {
            format!(
                "its move {} couldn't be kept, and the next run keeps it if it landed: {why}",
                across(from, to)
            )
        })?;
    }
    swapped?;
    mark_swap(config, now)
}

/// What an update takes, by the name its version goes by: a commit, or
/// what is installed where the ref the package follows names nothing
/// past it, which is a version's name already. A commit named by hand
/// is taken over the ref, which is for a fix somebody cleared before
/// its gate said so.
fn taken(
    config: &Config,
    package: &Package,
    place: &Place,
    head: &str,
    named: Option<&str>,
    env: &[(String, String)],
) -> Result<Followed, String> {
    let took = match (&package.follows, named) {
        (Some(reference), None) => follows::followed(config, package, reference, place, head, env)?,
        _ => chosen(config, package, place, head, named, env)?,
    };
    let name = |commit: String| version::named_by(config, package, place, &commit, env);
    match took {
        Followed::Takes(commit) => name(commit).map(Followed::Takes),
        Followed::Crosses(commit) => name(commit).map(Followed::Crosses),
        stays @ Followed::Stays { .. } => Ok(stays),
    }
}

/// [`update_one`], to `named` in place of the branch's head when given.
fn update_to(
    config: &Config,
    package: &Package,
    now: SystemTime,
    wait: Option<&Wait>,
    named: Option<&str>,
) -> Result<Outcome, String> {
    let place = Place::of(config, package);
    let Some(_held) = hold(&place)? else {
        return Ok(Outcome {
            done: Done::Busy,
            crossed: false,
            removed: 0,
            unfetched: None,
            unwarmed: Vec::new(),
            unkept: None,
        });
    };
    // A crossing a run before this noted and didn't keep, as one stopped
    // once the link had moved, is kept before anything moves again.
    crossing::settle(&place)
        .map_err(|why| format!("a crossing noted before this run couldn't be kept: {why}"))?;
    let env = environment::build_env(config);
    let by_hand = named.is_some();
    let (head, unfetched) = version::fetch(config, package, &place, &env)?;
    // A refusal says the fetch that failed beside it: what was refused
    // may be there and unfetched, as a ref that names nothing may.
    let chosen =
        taken(config, package, &place, &head, named, &env).map_err(|why| match &unfetched {
            Some(fetch) => format!("{why}; its fetch failed too: {fetch}"),
            None => why,
        })?;
    let (commit, stays, crosses) = match chosen {
        Followed::Takes(commit) => (commit, None, false),
        Followed::Crosses(commit) => (commit, None, true),
        Followed::Stays {
            installed,
            names: told,
        } => (installed, Some(told), false),
    };
    let from = place.current_commit();
    let mut unwarmed = Vec::new();
    let mut unkept = None;
    let installed = from.as_deref() == Some(commit.as_str());
    // A commit turned back is taken again only where an update names
    // it, which is somebody's word that it may be (moves.rs).
    let turned_back = match &from {
        Some(_) if by_hand => moves::take_again(&place, &commit).map(|_| None)?,
        Some(_) if !installed => moves::turned_back(&place, &commit),
        _ => None,
    };
    // A version that stays is made again, for its links or as its
    // settings turned it, only where its commit can be laid so: one of
    // a repository the package left stays as it is until the ref names
    // a commit of this one.
    let relays = stays.is_none() || follows::relays(config, package, &place, &commit, &head, &env);
    let stale = installed && relays && version::links_elsewhere(config, &place.current());
    // What already goes by the commit's name, which a build would hand
    // back as it is: `current`, or a version kept from before.
    let named = if installed {
        place.current()
    } else {
        place.versions().join(&commit)
    };
    let turned = relays && version::laid_otherwise(package, &named);
    let done = if let (Some(why), Some(stays)) = (turned_back, &from) {
        Done::KeptFrom {
            commit: stays.clone(),
            turned: commit,
            why,
        }
    } else if installed && !stale && !turned {
        match stays {
            Some(told) => Done::Stays {
                commit,
                names: told,
            },
            None => Done::Current { commit },
        }
    } else if let (Some(_), Some(wait)) = (&from, wait) {
        wait.of(commit)
    } else {
        let built = if stale || turned {
            version::rebuild(config, package, &place, &commit, now, &env)
        } else {
            version::build(config, package, &place, &commit, &env)
                .map(|built| (built, commit.clone()))
        };
        match built {
            Ok((path, folder)) => {
                let again = Again::of(stale, installed);
                let built = Built {
                    commit: &commit,
                    folder: &folder,
                    path: &path,
                    from: from.as_deref(),
                    crosses,
                    again,
                };
                let swapped = swap_built(config, package, &place, &built, now, &env)?;
                unwarmed = swapped.unwarmed;
                unkept = swapped.unkept;
                swapped.done
            }
            Err(why) => Done::Failed { commit, why },
        }
    };
    let removed = version::sweep(&place, first_pi_started(config), &caches(config))?;
    Ok(Outcome {
        crossed: crosses && matches!(done, Done::Moved { .. }),
        done,
        removed,
        unfetched,
        unwarmed,
        unkept,
    })
}

/// What `current` holds again, where a build is of the commit it names.
#[derive(Clone, Copy)]
enum Again {
    /// Its dependencies resolved outside the root.
    Rebuilt,
    /// It was made as the settings no longer say.
    Relaid,
}

impl Again {
    /// What a build is of: a version whose links are `stale`, one
    /// `installed` and made otherwise, or a commit `current` doesn't
    /// name, which is nothing again.
    fn of(stale: bool, installed: bool) -> Option<Self> {
        match (stale, installed) {
            (true, _) => Some(Self::Rebuilt),
            (false, true) => Some(Self::Relaid),
            (false, false) => None,
        }
    }
}

/// A version built, and what `current` names as it is about to move.
struct Built<'a> {
    commit: &'a str,
    /// The name its folder goes by among the versions.
    folder: &'a str,
    path: &'a Path,
    /// The commit `current` names, where it names one.
    from: Option<&'a str>,
    /// Whether the branch doesn't hold what `current` names.
    crosses: bool,
    again: Option<Again>,
}

/// What swapping a built version in came to.
struct Swapped {
    done: Done,
    unwarmed: Vec<String>,
    unkept: Option<String>,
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
    /// The folder `current` leads to, and its name among the versions.
    from: PathBuf,
    from_folder: String,
    from_commit: &'a str,
    built: &'a Built<'a>,
    mirror: PathBuf,
    scratch: PathBuf,
}

impl<'a> Guarded<'a> {
    /// The guarded swap `built` makes, where the package names a guard
    /// and `current` names another commit: a first install is guarded by
    /// nothing, since pi can't load the package until it is made, and a
    /// version made again holds the code `current` already names.
    fn of(package: &'a Package, place: &'a Place, built: &'a Built<'a>) -> Option<Self> {
        let guard = package.guard.as_ref()?;
        let from_commit = built.from.filter(|_| built.again.is_none())?;
        let from_folder = place.current_folder()?;
        Some(Self {
            guard,
            place,
            key: &package.key,
            from: fs::canonicalize(place.current()).ok()?,
            from_folder,
            from_commit,
            built,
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
            scratch: &self.scratch,
        }
    }

    /// A line of what became of the swap at `now`.
    fn line(&self, now: SystemTime, what: What, restarts: bool) -> Move {
        Move::of(now, what, Some(self.from_commit), self.built.commit).restarting(Some(restarts))
    }

    /// The swap waiting for `why`, kept among the package's lines.
    fn waits(&self, now: SystemTime, restarts: bool, why: String) -> Gate {
        let line = self.line(now, What::Waits, restarts).because(&why);
        let unkept = moves::keep(self.place, &line).err();
        let done = Done::Waits {
            commit: self.built.commit.to_owned(),
            why,
            restarts,
        };
        Gate::Waits(done, unkept)
    }

    /// Ask the guard whether the swap goes.
    fn asked(&self, now: SystemTime) -> Gate {
        match guard::asked(self.guard, &self.swap()) {
            Asked::Goes { restarts } => Gate::Goes {
                restarts,
                before: None,
            },
            Asked::Waits { restarts, why } => self.waits(now, restarts, why),
        }
    }

    /// Ask the guard again, as the last thing before the swap, and make
    /// its reading before: the warm between the first asking and here
    /// takes minutes, and what the swap waited on may have come back.
    fn ready(&self, now: SystemTime) -> Gate {
        let restarts = match self.asked(now) {
            Gate::Goes { restarts, .. } => restarts,
            waits @ Gate::Waits(..) => return waits,
        };
        let before = match &self.guard.after {
            None => None,
            Some(after) => match guard::before(after, &self.swap(), restarts) {
                Ok(file) => Some(file),
                Err(why) => {
                    let why = format!("its reading before the swap couldn't be made: {why}");
                    return self.waits(now, restarts, why);
                }
            },
        };
        Gate::Goes { restarts, before }
    }

    /// Read how the swap went, now that `current` has moved, and turn
    /// it back where the reading says to.
    fn read(
        &self,
        now: SystemTime,
        restarts: bool,
        before: Option<&Path>,
    ) -> Result<(Done, Option<String>), String> {
        let from = self.from_commit.to_owned();
        let to = self.built.commit.to_owned();
        let read = match (&self.guard.after, before) {
            (Some(after), Some(before)) => guard::after(after, &self.swap(), restarts, before),
            _ => Read::Kept,
        };
        let kept = |what, why: Option<&str>| {
            let line = self.line(now, what, restarts);
            let line = why.map_or(line.clone(), |why| line.because(why));
            moves::keep(self.place, &line).err()
        };
        match read {
            Read::Kept => Ok((
                Done::Moved {
                    from: Some(from),
                    to,
                },
                kept(What::Moved, None),
            )),
            Read::Unread(why) => {
                let unkept = kept(What::Unread, Some(&why));
                Ok((Done::Unread { from, to, why }, unkept))
            }
            Read::TurnBack(why) => {
                // Kept as turned back first: a run stopped between the
                // two takes the commit no second time.
                moves::turn_back(self.place, &to, &why, now).map_err(|error| {
                    format!(
                        "it was to be turned back to {from} ({why}), and that couldn't be \
                         kept, so it stays: {error}"
                    )
                })?;
                version::swap(self.place, &self.from_folder, now).map_err(|error| {
                    format!("it was to be turned back to {from} ({why}), and couldn't be: {error}")
                })?;
                let unkept = kept(What::TurnedBack, Some(&why));
                Ok((
                    Done::TurnedBack {
                        commit: to,
                        to: from,
                        why,
                    },
                    unkept,
                ))
            }
        }
    }
}

/// Swap a built version in: ask its guard where it has one, warm each
/// pi's cache, and move `current` unless the guard or a hold says it
/// waits; then read how it went and turn it back where that says to.
fn swap_built(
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
    if let Some(Gate::Waits(done, unkept)) = guarded.as_ref().map(|guarded| guarded.asked(now)) {
        return Ok(Swapped {
            done,
            unwarmed: Vec::new(),
            unkept,
        });
    }
    let unwarmed = warm::warm(config, package, built.path, &warm::pis(config), env);
    // A hold put while the warm ran stands too; a package with no
    // version is installed whatever holds, as before.
    if let Some(hold) = hold::standing(config, now).filter(|_| built.from.is_some()) {
        return Ok(Swapped {
            done: Done::OnHold { commit, hold },
            unwarmed,
            unkept: None,
        });
    }
    let gate = guarded
        .as_ref()
        .map(|guarded| (guarded, guarded.ready(now)));
    let read = match gate {
        Some((_, Gate::Waits(done, unkept))) => {
            return Ok(Swapped {
                done,
                unwarmed,
                unkept,
            });
        }
        Some((guarded, Gate::Goes { restarts, before })) => Some((guarded, restarts, before)),
        None => None,
    };
    let crossing = built
        .from
        .filter(|_| built.crosses && built.again.is_none())
        .map(|from| (from, built.commit));
    swap_in(config, package, place, built.folder, now, crossing)?;
    let (done, unkept) = match (read, built.again) {
        (Some((guarded, restarts, before)), _) => guarded.read(now, restarts, before.as_deref())?,
        (None, Some(Again::Rebuilt)) => (Done::Rebuilt { commit }, None),
        (None, Some(Again::Relaid)) => (Done::Relaid { commit }, None),
        (None, None) => {
            let line = Move::of(now, What::Moved, built.from, built.commit);
            let done = Done::Moved {
                from: built.from.map(str::to_owned),
                to: commit,
            };
            (done, moves::keep(place, &line).err())
        }
    };
    Ok(Swapped {
        done,
        unwarmed,
        unkept,
    })
}

/// Remove what nothing uses of each package, with no fetch or build: run
/// when a pi starts or ends, so a version goes with the last pi running
/// it. A package an update holds is left to it, since its update removes
/// too: `None`.
#[must_use]
pub fn sweep(config: &Config) -> Vec<(Package, Result<Option<usize>, String>)> {
    let first_pi = first_pi_started(config);
    config
        .packages
        .iter()
        .map(|package| {
            let place = Place::of(config, package);
            let removed = hold(&place).and_then(|held| match held {
                Some(_held) => version::sweep(&place, first_pi, &caches(config)).map(Some),
                None => Ok(None),
            });
            (package.clone(), removed)
        })
        .collect()
}

/// When the longest-running pi started, of those that said what they
/// loaded of any package: a pi that loads one package resolves through
/// another's `current` too, though only some packages are said.
fn first_pi_started(config: &Config) -> Option<SystemTime> {
    config
        .packages
        .iter()
        .filter_map(|package| loaded::read(&Place::of(config, package)).earliest())
        .min()
}

/// How long jiti's entries that no kept version wrote are left: a week,
/// so a tree in use now and then keeps its entries warm.
pub const JITI_KEEPS: Duration = Duration::from_hours(24 * 7);

/// The least time between two age-outs. Entries age by the week, so a
/// day loses nothing, and each 15-minute run is spared listing every
/// kept version's files (191,099 on 12 November, 0.2 s).
pub const JITI_AGES_EVERY: Duration = Duration::from_hours(24);

/// Age out of every jiti cache the entries no version kept here wrote,
/// once they are older than [`JITI_KEEPS`] (jiti.rs), at most once each
/// [`JITI_AGES_EVERY`]: `None` when it isn't due.
#[must_use]
pub fn age_jiti(config: &Config, now: SystemTime) -> Option<jiti::Aged> {
    let marker = config.root.join(".last-jiti-age");
    let last = fs::metadata(&marker).and_then(|marker| marker.modified());
    if last.is_ok_and(|last| last + JITI_AGES_EVERY > now) {
        return None;
    }
    let kept: Vec<PathBuf> = config
        .packages
        .iter()
        .flat_map(|package| {
            let place = Place::of(config, package);
            [place.versions(), place.former_versions()]
        })
        .filter_map(|folder| fs::read_dir(folder).ok())
        .flat_map(|entries| entries.flatten().map(|entry| entry.path()))
        .collect();
    let aged = jiti::age_out(&kept, &caches(config), now - JITI_KEEPS);
    // Failing, the next run ages out again, which costs only the listing.
    let _ = File::create(&marker).and_then(|file| file.set_modified(now));
    Some(aged)
}

/// Each jiti cache a removed version's entries may be in: every live pi's,
/// and this process's own temporary folder's, the one a pi that set no
/// temporary folder used.
fn caches(config: &Config) -> Vec<PathBuf> {
    let mut caches: Vec<PathBuf> = warm::pis(config)
        .iter()
        .map(|pi| jiti::cache_of(&pi.tmp))
        .chain([jiti::cache_of(&std::env::temp_dir())])
        .collect();
    caches.sort();
    caches.dedup();
    caches
}

/// The package's lock, or nothing when another run holds it.
fn hold(place: &Place) -> Result<Option<Held>, String> {
    fs::create_dir_all(&place.dir).map_err(|error| format!("{}: {error}", place.dir.display()))?;
    let lock_path = place.dir.join(".lock");
    let lock =
        File::create(&lock_path).map_err(|error| format!("{}: {error}", lock_path.display()))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(Held(lock))),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(format!("{}: {error}", lock_path.display())),
    }
}

/// A package's lock, given back the moment the update is done with it.
///
/// Closing the file isn't enough: a child another thread forked keeps a
/// copy of it until it runs its program, and the lock lasts while any copy
/// is open, so the next update would find it still held. Unlocking frees
/// it for every copy at once.
struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        // Failing, the lock goes when the last copy closes, as it did before.
        let _ = self.0.unlock();
    }
}
