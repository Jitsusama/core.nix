//! What every kind of source but a cargo or installs one offers: a
//! producer's or podman's run, caches, Nix's store roots and kept builds,
//! scratch, snapshots, what git staged, quest workspaces, temporary files,
//! trashes, core dumps and logs.

use super::{
    Action, LedgerNote, Offer, World, command_device, device, named, news, resolved, since_ran,
    size, sized,
};
use crate::activity;
use crate::band::Band;
use crate::config::{CacheProtocol, Nix, Source};
use crate::git;
use crate::parks::Parks;
use crate::plan::{Candidate, Class};
use crate::shared::{Ledgers, Shared};
use crate::units::Span;
use crate::{
    age, caches, coredumps, logs, nix_builds, scratch, snapshots, store_roots, temp, trash,
    workspaces,
};
use std::cell::OnceCell;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How deep and how widely a workspace's writes are read.
const WRITE_DEPTH: usize = 4;
const WRITE_BUDGET: usize = 50_000;

/// A producer's run, offered whatever it would free, since that is
/// measured once it has run. Its folder is offered where it lives, as
/// a keep names its own: a pass opens the root of what it takes and
/// refuses a link, so a command whose folder was named through one was
/// offered, then failed at every pass.
pub(super) fn offer_producer(name: &str, source: &Source, world: &World, offers: &mut Vec<Offer>) {
    let Source::Producer {
        command,
        path,
        every,
        from,
        watch,
        timeout,
        ..
    } = source
    else {
        return;
    };
    let Some(device) = command_device(path, &[name], world) else {
        return;
    };
    let idle = if news(
        watch,
        world.ran.get(name).copied(),
        world.said.get(name).copied(),
        world.now,
    ) {
        f64::INFINITY
    } else {
        since_ran(world, name)
    };
    offers.push(Offer {
        candidate: Candidate {
            path: named(path, name),
            class: Class::Producer {
                every: every.map(|span| span.0.as_secs_f64()),
                from: *from,
            },
            idle,
            // What it frees is measured once it has run.
            size: 0,
            occupied: false,
            session_keeps: None,
            spent: false,
            checkout: None,
        },
        action: Action::Run {
            root: resolved(path),
            source: name.to_owned(),
            argv: command.clone(),
            timeout: timeout.0,
        },
        device,
    });
}

/// A cache's offer: each entry of a Go build cache, or else the whole cache.
pub(super) fn offer_cache(
    path: &Path,
    from: Band,
    protocol: Option<CacheProtocol>,
    rank: u8,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let Some(device) = device(path) else { return };
    match protocol {
        Some(CacheProtocol::GoBuild) => {
            for entry in caches::go_build(path) {
                let candidate = caches::go_entry(&entry, rank, from, world.awake, world.now);
                offers.push(Offer {
                    candidate,
                    action: Action::CacheEntry {
                        root: path.to_owned(),
                    },
                    device,
                });
            }
        }
        None => {
            let Some(parent) = path.parent() else {
                return;
            };
            // Idle since anything in it was last written, or not at all
            // where that can't be told, so only a band that takes it at
            // once does.
            let recent = world.now - crate::plan::CACHE_UNWRITTEN;
            let idle = caches::last_written(path, caches::WALKED, recent).map_or(0.0, |written| {
                world
                    .awake
                    .since(written.min(world.now), world.now)
                    .max(0.0)
            });
            let candidate = caches::whole(path, rank, from, size(path, world), idle);
            offers.push(Offer {
                candidate,
                action: Action::Entry {
                    root: parent.to_owned(),
                },
                device,
            });
        }
    }
}

/// The links under `roots` Nix's indirect roots name and `pattern` matches,
/// but for any in a tree a process works in. Where processes work is read
/// once, as there can be hundreds of links to ask of.
pub(super) fn offer_store_roots(
    roots: &[PathBuf],
    pattern: &str,
    unused: Span,
    nix: &Nix,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let Ok(pattern) = regex_lite::Regex::new(pattern) else {
        return;
    };
    let places = activity::Workplaces::new(world.processes, world.me);
    let auto = nix.roots.join("auto");
    let unused = unused.0.as_secs_f64();
    for root in roots {
        let Some(device) = device(root) else { continue };
        let root = resolved(root);
        for link in store_roots::found(&auto, &root, &pattern, &nix.store) {
            if places.work_in(&link.tree) {
                continue;
            }
            offers.push(Offer {
                candidate: store_roots::candidate(&link, unused, world.awake, world.now),
                action: Action::Entry { root: root.clone() },
                device,
            });
        }
    }
}

/// A scratch directory's entries.
pub(super) fn offer_scratch(
    path: &Path,
    healthy: Option<Span>,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let Some(device) = device(path) else { return };
    let healthy = healthy.map(|span| span.0.as_secs_f64());
    for entry in scratch::entries(path) {
        let size = size(&entry.path, world);
        let candidate = scratch::candidate(&entry, healthy, size, world.awake, world.now);
        offers.push(Offer {
            candidate,
            action: Action::Entry {
                root: path.to_owned(),
            },
            device,
        });
    }
}

/// The snapshots matching `pattern` that no process running `command` keeps.
pub(super) fn offer_snapshots(
    path: &Path,
    pattern: &str,
    command: &str,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let (Some(device), Ok(pattern)) = (device(path), regex_lite::Regex::new(pattern)) else {
        return;
    };
    for snapshot in snapshots::entries(path, &pattern) {
        if snapshots::orphaned(&snapshot, world.processes, &[command], world.boot) {
            let candidate = snapshots::candidate(
                &snapshot,
                size(&snapshot.path, world),
                world.awake,
                world.now,
            );
            offers.push(Offer {
                candidate,
                action: Action::Entry {
                    root: path.to_owned(),
                },
                device,
            });
        }
    }
}

/// What git staged in the repository whose git directory is `repo`, once
/// no git works on it. Each goes whole, on the next pass, however young:
/// git removes them as it exits, so one still there with no git at work
/// is one a killed git left, and waiting on its age only keeps it.
pub(super) fn offer_git(repo: &Path, world: &World, offers: &mut Vec<Offer>) {
    let Some(device) = device(repo) else { return };
    if git::busy(&git::places(repo), world.processes, world.uid) {
        return;
    }
    let root = repo.join("objects");
    for path in git::temporaries(repo) {
        let size = size(&path, world);
        offers.push(Offer {
            candidate: git::candidate(path, size),
            action: Action::Entry { root: root.clone() },
            device,
        });
    }
}

/// Which quests live sessions work on, as a survey of workspaces knows it.
pub(super) enum Worked {
    /// No session records are named, so each entry goes by its own age.
    Unknown,
    /// They're named but can't be read, so any quest may be.
    Any,
    These(HashSet<String>),
}

impl Worked {
    /// Reads the sessions' records in `sessions` and the hosts' rosters,
    /// with what the markers of parked sessions said as the survey began,
    /// `parks`, where the source names them, counting in `world` what
    /// they held and which told less. A source that names markers and no
    /// records still holds the quests the markers name, and those its
    /// hosts' rosters do, as one whose records' folder isn't there.
    pub(super) fn read(
        sessions: Option<&Path>,
        (rosters, parks): (Option<&Path>, Option<&Parks>),
        world: &mut World,
    ) -> Self {
        let none = Parks::default();
        let named = parks.is_some();
        let parks = parks.unwrap_or(&none);
        world.parked.0 += parks.quests.len();
        world.parked.1.extend(parks.untold.iter().cloned());
        let Some(sessions) = sessions else {
            return if named {
                let mut live = rosters.map_or_default(workspaces::hosted);
                live.extend(parks.quests.iter().cloned());
                Worked::These(live)
            } else {
                Worked::Unknown
            };
        };
        workspaces::worked_on(sessions, (rosters, parks), world.processes, &world.boot)
            .map_or(Worked::Any, Worked::These)
    }
}

/// Offers each of a quest's browser `profiles` at rest in its `tmp`.
fn offer_profiles(
    profiles: &[temp::Entry],
    tmp: &Path,
    device: u64,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    for entry in profiles {
        offers.push(Offer {
            candidate: temp::profile_candidate(entry, world.awake, world.now),
            action: Action::Entry {
                root: resolved(tmp),
            },
            device,
        });
    }
}

/// The ledgers in each of `folders` of the quest whose workspace is
/// `workspace`: none where its folder isn't named as a quest's could be,
/// since mycelium names a ledger as it names the scratch.
fn ledgers_of(folders: &[PathBuf], workspace: &Path) -> Ledgers {
    match workspace.file_name().and_then(OsStr::to_str) {
        Some(quest) => Ledgers {
            folders: folders.to_vec(),
            quest: quest.to_owned(),
        },
        None => Ledgers {
            folders: Vec::new(),
            quest: String::new(),
        },
    }
}

/// What the quest's `ledgers` say it shares now, as `Ledgers::read` does,
/// noting in `world` each ledger that couldn't be read, and why, and each
/// read whole or not there, for the daemon to say what's new of them.
fn read_noting(ledgers: &Ledgers, world: &World) -> Shared {
    ledgers.read_seeing(|folder, one| {
        let mut notes = world.ledger_notes.borrow_mut();
        if let Some(unread) = one.unread() {
            let tail = format!(
                "can't be read ({}), so all its quest left is kept until it can",
                unread.why
            );
            let place = unread.at.map_or_else(String::new, |(line, column)| {
                format!("; its reader stopped at line {line} column {column}")
            });
            let note = LedgerNote {
                keeps: true,
                tail,
                place,
            };
            notes.noted.insert(unread.ledger.clone(), note);
        } else {
            notes.mended.insert(Shared::ledger(folder, &ledgers.quest));
        }
    })
}

/// Notes in `world` each folder of `ledgers` that isn't there, for the
/// daemon to say: a node keeping its ledgers elsewhere reads to the guard
/// as one sharing nothing, so what it shares would go by age unsaid.
fn note_missing(ledgers: &[PathBuf], world: &World) {
    for folder in ledgers {
        let mut notes = world.ledger_notes.borrow_mut();
        // Only a folder plainly not there is said: one that can't be
        // read has each of its ledgers fail too, which keeps their quests.
        if fs::metadata(folder).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
            let tail = "isn't there, so no quest is read as shared through it".to_owned();
            let note = LedgerNote {
                keeps: false,
                tail,
                place: String::new(),
            };
            notes.noted.insert(folder.clone(), note);
        } else {
            notes.mended.insert(folder.clone());
        }
    }
}

/// Dates `entry` by what was heard opened or run in it, as a write does:
/// a script a timer runs a minute at a time is in use, though nothing
/// writes it and no survey meets it running.
fn heard(world: &World, entry: &mut scratch::Entry) {
    if let Some(opened) = world.uses.scratch_opened(&entry.path) {
        entry.written = entry.written.max(opened);
    }
}

/// Whether `entry` was written, or heard opened, within `unwritten` awake
/// seconds, which the survey's record keeps: found so, it's too young to
/// offer until that long after, whatever is written to it since.
fn young(entry: &scratch::Entry, unwritten: f64, world: &World) -> bool {
    let young = scratch::idle(entry, world.awake, world.now) < unwritten;
    if young {
        world.sizes.borrow_mut().young.found(entry, world.now);
    }
    young
}

/// How long from the write a survey found an entry of a quest's scratch
/// with, on `device` and of `class`, it's dated again: `shortest`, the
/// plan's shortest window for one, where a pass may reach past filling,
/// and on a calm disk as long as such a disk waits for its kind. On 9
/// December a laptop's guard, its disk filling, read 1.7 to 3.6 GB of
/// quests' scratch at each of five surveys in three hours: of 79,693
/// entries in 315 quests' `tmp/`, 60,496 were between six hours and a
/// week unwritten, each dated four levels down and read whole where a
/// session lived, every time, though no pass there takes one under a
/// week.
fn dated_after(shortest: f64, class: Class, device: u64, world: &World) -> f64 {
    if !world.calm.contains(&device) {
        return shortest;
    }
    crate::plan::calm_window(class).map_or(shortest, |calm| calm.max(shortest))
}

/// Whether `entry` is too young to offer, `shortest` awake seconds not
/// yet gone since its last write, keeping that write in the survey's
/// record while it's within `window` of it, the longer.
fn too_young(entry: &scratch::Entry, shortest: f64, window: f64, world: &World) -> bool {
    young(entry, window, world) && scratch::idle(entry, world.awake, world.now) < shortest
}

/// The scratch entry at `path`, dated by its last write and what was
/// heard of it, once it has gone `shortest` awake seconds without
/// either; none while an earlier survey's finding says it can't have,
/// which costs no read of it, or this one's dating does. With it,
/// whether it's as an earlier survey found it and not as this one did:
/// one found less than `window` ago, the longer, that has gone
/// `shortest` since and was offered with that very write, as its size
/// kept at it says. Such a one is offered again by that write, and no
/// pass a calm disk has takes it before it's dated again.
fn old_enough(
    path: PathBuf,
    (shortest, window): (f64, f64),
    world: &World,
) -> Option<(scratch::Entry, bool)> {
    let found = (world.sizes.borrow_mut().young).since(&path, window, world.awake, world.now);
    if let Some(written) = found {
        let mut entry = scratch::Entry { path, written };
        heard(world, &mut entry);
        if scratch::idle(&entry, world.awake, world.now) < shortest {
            return None;
        }
        // One never offered as found, or heard opened since, is dated.
        if world.sizes.borrow().sized_at(&entry.path, entry.written) {
            return Some((entry, true));
        }
        return dated_old_enough(entry.path, shortest, world);
    }
    dated_old_enough(path, shortest, world)
}

/// As [`old_enough`], of an entry it must date.
fn dated_old_enough(path: PathBuf, shortest: f64, world: &World) -> Option<(scratch::Entry, bool)> {
    let mut entry = scratch::dated(path);
    heard(world, &mut entry);
    (!young(&entry, shortest, world)).then_some((entry, false))
}

/// The quest workspaces in `path`, judged by their quests' READMEs in
/// `quests`, and in each one still at work the browser profiles its `tmp/`
/// holds at rest and what else it left there unwritten, but for what a
/// process works in. Use is judged only of an entry old enough to offer,
/// and before it's sized, which walks all of it; where processes work is
/// read once, as there can be tens of thousands of entries to ask of.
/// A quest a live session works on, as `worked` says, or every quest when
/// that can't be told, keeps all it left beside `tmp/`, and in `tmp/` what
/// was written within `scratch::LIVE_QUEST_UNWRITTEN` anywhere in it or
/// holds work, as `scratch::live_reading` reads it; what goes is read
/// again just before it does. One a carry took a session of to another
/// machine (`carried::holds`) keeps all it left beside `tmp/` and no
/// more. Nothing a quest shares through mycelium, as
/// its ledger in any of `ledgers`, a folder of them for each realm, names
/// it, is offered beside `tmp/`, nor its whole workspace once it's over,
/// and each is asked again just before it goes. A quest at work has its
/// ledgers read only once an entry beside `tmp/` is old enough to offer,
/// as one can run to megabytes.
pub(super) fn offer_workspaces(
    path: &Path,
    quests: &Path,
    worked: &Worked,
    ledgers: &[PathBuf],
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let Some(device) = device(path) else { return };
    note_missing(ledgers, world);
    let places = activity::Workplaces::new(world.processes, world.me);
    let worked_in = |path: &Path| places.work_in(path);
    let (over, working): (Vec<_>, Vec<_>) = workspaces::find(path, quests)
        .into_iter()
        .partition(workspaces::over);
    let mut left = scratch::LIVE_SURVEY_BUDGET;
    for workspace in working {
        let tmp = workspace.path.join("tmp");
        let profiles = temp::profiles(&tmp, world.uid, world.now);
        offer_profiles(&profiles, &tmp, device, world, offers);
        let id = workspace.path.file_name().and_then(|name| name.to_str());
        let live = match worked {
            Worked::Unknown => false,
            Worked::Any => true,
            Worked::These(quests) => id.is_some_and(|id| quests.contains(id)),
        };
        // A quest a live session works on keeps what it wrote lately, what
        // may be found nowhere else, its build roots and all beside tmp/:
        // only what it left two days unwritten in tmp/ goes.
        let unwritten = if live {
            scratch::LIVE_QUEST_UNWRITTEN
        } else {
            scratch::QUEST_UNWRITTEN
        };
        let a_profile = |path: &Path| profiles.iter().any(|profile| profile.path == path);
        for (path, link) in scratch::listed_links(&tmp) {
            // A link is dated by itself, which reads next to nothing, and
            // a build's root goes sooner than what lies beside it.
            let kind = if link {
                Class::QuestRoot
            } else {
                Class::QuestTemp
            };
            let window = dated_after(unwritten, kind, device, world);
            let Some((mut entry, kept)) = old_enough(path, (unwritten, window), world) else {
                continue;
            };
            if a_profile(&entry.path) || worked_in(&entry.path) {
                continue;
            }
            // The shallow date can miss a live session's edit far down, so
            // what passes it is read whole, and dated again by that.
            let whole =
                live && !kept && !(world.stop)() && scratch::dated_whole(&mut entry, &mut left);
            // Read whole, it's dated by its writes alone again.
            heard(world, &mut entry);
            if !kept && ((live && !whole) || too_young(&entry, unwritten, window, world)) {
                continue;
            }
            let size = || sized(&entry.path, entry.written, world);
            let candidate = scratch::quest_candidate((&entry, link), size, world.awake, world.now);
            if let Some(candidate) =
                candidate.filter(|found| !live || found.class == Class::QuestTemp)
            {
                let root = resolved(&tmp);
                // One offered as an earlier survey found it is read
                // again before it goes, as a live quest's is.
                let action = if live || kept {
                    Action::LiveEntry {
                        root,
                        written: entry.written,
                    }
                } else {
                    Action::Entry { root }
                };
                offers.push(Offer {
                    candidate,
                    action,
                    device,
                });
            }
        }
        // A carried session writes its mark before it ends, so the
        // marks are never read ahead of the sessions, which `worked`
        // read: read first, a carry between the two left its quest
        // with neither. Its `tmp/` goes as nobody's: held as a live
        // quest's, its build roots never went and its old entries were
        // read whole at each survey, for as long as the mark stood.
        if !live && !crate::carried::holds(&workspace.path) {
            offer_beside_tmp(&workspace.path, ledgers, &worked_in, device, world, offers);
        }
    }
    offer_over(over, path, ledgers, device, world, offers);
}

/// Offers what a quest at work, but not by a live session, left beside
/// its `workspace`'s `tmp/` and no longer writes, but for what a process
/// is `worked_in` or the quest shares, by its ledger in any of `ledgers`.
/// On a calm disk what a survey offered is offered as found until a week
/// from its write, as an entry of `tmp/` is ([`dated_after`]): on 9
/// December 4,723 such folders of quests no session worked on were dated
/// four levels down at every survey, most of the 2.3 GB one read of
/// quests' scratch when little of it was cached.
fn offer_beside_tmp(
    workspace: &Path,
    ledgers: &[PathBuf],
    worked_in: &dyn Fn(&Path) -> bool,
    device: u64,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let quest_ledgers = ledgers_of(ledgers, workspace);
    let ledger = OnceCell::new();
    let read = || read_noting(&quest_ledgers, world);
    let in_ledger = |name: &OsStr| ledger.get_or_init(read).holds(name);
    for path in scratch::listed_beside_tmp(workspace) {
        let unwritten = scratch::QUEST_SCRATCH_UNWRITTEN;
        let window = dated_after(unwritten, Class::QuestScratch, device, world);
        let Some((entry, kept)) = old_enough(path, (unwritten, window), world) else {
            continue;
        };
        let shared = || entry.path.file_name().is_none_or(in_ledger);
        if shared() || worked_in(&entry.path) {
            continue;
        }
        // Kept by its write while within the window of it, so the next
        // survey offers it as this one found it.
        if !kept && too_young(&entry, unwritten, window, world) {
            continue;
        }
        let size = || sized(&entry.path, entry.written, world);
        if let Some(candidate) =
            scratch::quest_scratch_candidate(&entry, size, world.awake, world.now)
        {
            offers.push(Offer {
                candidate,
                action: Action::Scratch {
                    root: resolved(workspace),
                    ledgers: quest_ledgers.clone(),
                    written: kept.then_some(entry.written),
                },
                device,
            });
        }
    }
}

/// Offers each workspace in `root` whose quest is `over`, whole, but for
/// one sharing any of its scratch: the share takes that away itself once
/// the quest has ended on every machine holding it.
fn offer_over(
    over: Vec<workspaces::Workspace>,
    root: &Path,
    ledgers: &[PathBuf],
    device: u64,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    for workspace in over {
        let quest_ledgers = ledgers_of(ledgers, &workspace.path);
        if read_noting(&quest_ledgers, world).any() {
            continue;
        }
        let written = age::last_write(&workspace.path, WRITE_DEPTH, WRITE_BUDGET);
        let size = sized(&workspace.path, written, world);
        if let Some(candidate) =
            workspaces::candidate(&workspace, written, size, world.awake, world.now)
        {
            offers.push(Offer {
                candidate,
                action: Action::Workspace {
                    root: root.to_owned(),
                    ledgers: quest_ledgers,
                },
                device,
            });
        }
    }
}

/// What's left in a temporary directory, but for any a process names as its
/// `TMPDIR`.
pub(super) fn offer_temp(path: &Path, world: &World, offers: &mut Vec<Offer>) {
    let path = &resolved(path);
    let Some(device) = device(path) else { return };
    let tmpdirs: Vec<PathBuf> = world
        .processes
        .iter()
        .flat_map(|process| &process.env)
        .filter(|(name, _)| name == "TMPDIR")
        .map(|(_, value)| PathBuf::from(value))
        .collect();
    let boot = world.boot.wall;
    for entry in temp::leftovers(temp::survey(path), world.uid, &tmpdirs, boot) {
        let candidate = temp::candidate(&entry, world.awake, world.now, boot);
        offers.push(Offer {
            candidate,
            action: Action::Entry {
                root: path.to_owned(),
            },
            device,
        });
    }
}

/// A desktop trash's items.
pub(super) fn offer_trash(path: &Path, world: &World, offers: &mut Vec<Offer>) {
    let Some(device) = device(path) else { return };
    for item in trash::items(path) {
        let candidate = trash::candidate(&item, world.awake, world.now);
        offers.push(Offer {
            candidate,
            action: Action::Trash {
                trash: path.to_owned(),
            },
            device,
        });
    }
}

/// The core dumps kept in `path`.
pub(super) fn offer_coredumps(path: &Path, world: &World, offers: &mut Vec<Offer>) {
    let Some(device) = device(path) else { return };
    for dump in coredumps::find(path) {
        let candidate = coredumps::candidate(&dump, world.awake, world.now);
        offers.push(Offer {
            candidate,
            action: Action::Entry {
                root: path.to_owned(),
            },
            device,
        });
    }
}

/// The build directories Nix kept in `path` whose builder is gone.
pub(super) fn offer_nix_builds(path: &Path, world: &World, offers: &mut Vec<Offer>) {
    let Some(device) = device(path) else { return };
    for build in nix_builds::find(path) {
        if nix_builds::orphaned(&build, world.processes, world.boot) {
            let size = size(&build.snapshot.path, world);
            let candidate = nix_builds::candidate(&build, size, world.awake, world.now);
            offers.push(Offer {
                candidate,
                action: Action::Entry {
                    root: path.to_owned(),
                },
                device,
            });
        }
    }
}

/// The logs beneath `path` past their limit, each offering what trimming it
/// drops.
pub(super) fn offer_logs(path: &Path, offers: &mut Vec<Offer>) {
    let Some(device) = device(path) else { return };
    for log in logs::oversized(path, logs::LIMIT) {
        let Ok(meta) = fs::symlink_metadata(&log) else {
            continue;
        };
        let candidate = Candidate {
            path: log,
            class: Class::Log,
            idle: 0.0,
            size: meta.len().saturating_sub(logs::KEEP),
            occupied: false,
            session_keeps: None,
            spent: false,
            checkout: None,
        };
        offers.push(Offer {
            candidate,
            action: Action::Trim {
                root: path.to_owned(),
            },
            device,
        });
    }
}

/// Podman's two prunes: its build cache, and every image no container uses.
pub(super) fn offer_podman(
    name: &str,
    command: &Path,
    path: &Path,
    world: &World,
    offers: &mut Vec<Offer>,
) {
    let unused = format!("{name}:unused");
    let Some(device) = command_device(path, &[name, &unused], world) else {
        return;
    };
    let program = command.to_string_lossy().into_owned();
    for (unused, source, how) in [
        (false, name.to_owned(), "--build-cache"),
        (true, unused, "--all"),
    ] {
        let argv = [&program, "image", "prune", "--force", how];
        offers.push(Offer {
            candidate: Candidate {
                path: named(path, &source),
                class: Class::Podman { unused },
                idle: since_ran(world, &source),
                size: 0,
                occupied: false,
                session_keeps: None,
                spent: false,
                checkout: None,
            },
            action: Action::Run {
                root: resolved(path),
                source,
                argv: argv.map(str::to_owned).to_vec(),
                timeout: PODMAN_TIMEOUT,
            },
            device,
        });
    }
}

/// How long podman's prunes may take.
const PODMAN_TIMEOUT: Duration = Duration::from_secs(300);
