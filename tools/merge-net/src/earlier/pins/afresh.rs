//! Nix's prefetch asked afresh: with a fetcher cache made for the one
//! ask. On 6 December nix 2.35.6, having evaluated a lock that named a
//! commit with another source's hash, gave that hash for the commit on
//! every prefetch after, with `--refresh` too, and the commit's own only
//! when its cache was an empty folder. It reads `NIX_CACHE_HOME` before
//! the variable that names that folder, and so asked gave the other hash
//! still, leaving the folder empty: that variable is dropped, and an
//! answer that left no fetcher cache in the folder is refused, since Nix
//! keeps one there on every prefetch.
//!
//! The caches are made in a folder of merge-net's own in its state
//! folder, `pin-caches`, so every ask sweeps the one folder whichever
//! shell `ready` runs from: the temporary folder is whichever one that
//! shell names, and is read by every user of the machine. The one
//! folder is one user's: it is closed to every other, so a second user
//! told the same state folder is refused there and sweeps nothing. The
//! state folder is named whole before the caches' is, since Nix refuses
//! a cache named from the folder it runs in and a shell may name its
//! state so.
//!
//! What an ask ended early left is removed by the next ask and by the
//! watch's round, an hour on, whichever comes first: nothing else ages
//! the state folder, and a pin ask may be days after the one killed.
//!
//! Only `asked` is given out, so nothing beside this file can build the
//! command without the folder made for it.

use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::process::{self, Command};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The folder in merge-net's state folder the caches are made in.
const KEPT_IN: &str = "pin-caches";

/// What every cache folder's name begins with.
const NAMED: &str = "merge-net-prefetch-";

/// How long a cache folder is left before a later ask removes it. No ask
/// runs longer than the two minutes its `timeout` gives it, and Nix
/// makes its `nix` folder in the cache as it starts, which is the last
/// the folder itself changes, so one this old is no ask's still running.
const LEFT_AFTER: Duration = Duration::from_hours(1);

// A longer limit on an ask would have one ask's sweep take the cache of
// another still running.
const _: () = assert!(
    super::LIMIT.as_secs() * 10 <= LEFT_AFTER.as_secs(),
    "a cache is swept while an ask may still run in it"
);

/// What a sweep of the caches' folder did: how many leftovers it
/// removed, and of each it couldn't, where it is and why.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Swept {
    /// How many cache folders went.
    pub removed: usize,
    /// What is said of each that stayed.
    pub stuck: Vec<String>,
}

/// Sweeps the caches kept in `state`, merge-net's state folder, of what
/// asks ended early left there over `LEFT_AFTER` ago, as the watch's
/// round does: a pin ask may be days after the one that was killed.
/// A state folder no ask has made the caches' folder in is left as it
/// is, and a link where that folder would be is never followed.
pub fn swept(state: &Path) -> Swept {
    let kept = state.join(KEPT_IN);
    let ours = fs::symlink_metadata(&kept).is_ok_and(|own| own.is_dir());
    if ours { sweep(&kept) } else { Swept::default() }
}

/// What `run` says of Nix's prefetch of `rev` of `repo`, the command it
/// is handed carrying a cache made for this one ask in `KEPT_IN` of
/// `state`, merge-net's state folder: the one place the folder made
/// meets the command run. `state` is named whole first, from the folder
/// the process runs in where it is named from there: handed a cache so
/// named, nix 2.35.6 made its `nix` folder in it and failed, "not an
/// absolute path".
pub(super) fn asked(
    state: &Path,
    repo: &str,
    rev: &str,
    within: Duration,
    run: impl FnOnce(Command) -> Result<String, String>,
) -> Result<String, String> {
    let whole = std::path::absolute(state).map_err(|why| {
        format!(
            "merge-net's state folder, {}, couldn't be named whole for Nix's cache: {why}",
            state.display()
        )
    })?;
    with_its_own_cache(&whole.join(KEPT_IN), |cache| {
        run(prefetch(repo, rev, within, cache))
    })
}

/// Nix asked to prefetch `rev` of `repo` `within`, its caches under
/// `cache` and not the user's. The user's fetcher cache ties a commit to
/// the source a lock evaluated here named for it, right or wrong, and
/// Nix answers from that tie without fetching; `--refresh` doesn't make
/// it fetch, so none is passed. Nix reads `NIX_CACHE_HOME` before
/// `XDG_CACHE_HOME`, so it goes: left set, it sends Nix back to the
/// user's cache. With an empty cache Nix would also fetch its global
/// flake registry from another host on every ask; its entries are names,
/// which a ref naming its repo is never one of, so none is named. The
/// user's and the machine's registries are read still and can send such
/// a ref elsewhere, which the answer shows and `vouched` refuses.
fn prefetch(repo: &str, rev: &str, within: Duration, cache: &Path) -> Command {
    let mut nix = Command::new("timeout");
    nix.arg(super::seconds(within))
        .args(["nix", "flake", "prefetch", "--json"])
        .args(["--option", "flake-registry", ""])
        .arg(format!("github:{repo}/{rev}"))
        .env("XDG_CACHE_HOME", cache)
        .env_remove("NIX_CACHE_HOME");
    nix
}

/// What `ask` says, given an empty folder made under `parent` for it
/// alone and removed after (`in_a_cache_at`). Its name holds the time as
/// well as the process, so a folder a killed run left is never met by a
/// later process of its number. `parent` is first made its user's alone
/// (`its_users_alone`) and swept, a leftover that stays said on standard
/// error: it stops no ask, but is a copy of a pinned repo that nothing
/// else would show.
fn with_its_own_cache(
    parent: &Path,
    ask: impl FnOnce(&Path) -> Result<String, String>,
) -> Result<String, String> {
    static MADE: AtomicU32 = AtomicU32::new(0);
    its_users_alone(parent)?;
    for stuck in sweep(parent).stuck {
        eprintln!("merge-net: {stuck}");
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let cache = parent.join(format!(
        "{NAMED}{}-{}-{now}",
        process::id(),
        MADE.fetch_add(1, Ordering::Relaxed)
    ));
    in_a_cache_at(&cache, ask)
}

/// Makes `parent`, the folder the caches are made in, where it isn't
/// there, as on a machine's first ask, and holds it to its user alone,
/// since the caches in it hold copies of the repos pinned and whoever
/// can write in it can put another cache in an ask's place. The folders
/// above it are made as anything else makes them: they aren't
/// merge-net's to close. One already there is closed to others where
/// it is open to them, and refused where that can't be done, or where
/// it is a link or a file: what a link leads to is another's to fill.
fn its_users_alone(parent: &Path) -> Result<(), String> {
    let unmade = |why: io::Error| {
        format!(
            "the folder its fetcher caches are made in couldn't be made at {}: {why}",
            parent.display()
        )
    };
    if let Some(above) = parent.parent() {
        fs::create_dir_all(above).map_err(unmade)?;
    }
    match DirBuilder::new().mode(0o700).create(parent) {
        Err(why) if why.kind() != io::ErrorKind::AlreadyExists => return Err(unmade(why)),
        _ => {}
    }
    // The entry's own, never what a link there leads to.
    let own = fs::symlink_metadata(parent).map_err(unmade)?;
    if !own.is_dir() {
        return Err(format!(
            "the folder its fetcher caches are made in, {}, is a link or a file, no folder of \
             merge-net's own",
            parent.display()
        ));
    }
    if own.permissions().mode() & 0o077 != 0 {
        fs::set_permissions(parent, fs::Permissions::from_mode(0o700)).map_err(|why| {
            format!(
                "the folder its fetcher caches are made in, {}, is open to others than its \
                 user and couldn't be closed to them: {why}",
                parent.display()
            )
        })?;
    }
    Ok(())
}

/// Removes the cache folders under `parent` last changed longer ago than
/// `LEFT_AFTER`: an ask ended while Nix fetched leaves its folder, a
/// copy of the pinned repo in it, and nothing else would remove it. A
/// link of a cache's name is neither followed nor removed. One that
/// can't be removed is said and left for a later sweep to try: the ask
/// this runs before is given a folder of another name either way. A
/// folder that can't be read is swept of nothing, as a second user's
/// ask finds the first's, and that ask is refused its own cache there.
fn sweep(parent: &Path) -> Swept {
    let mut swept = Swept::default();
    let Ok(under) = fs::read_dir(parent) else {
        return swept;
    };
    for entry in under.flatten() {
        // Only a cache's name is looked at further, whatever else the
        // folder holds.
        if !entry.file_name().to_string_lossy().starts_with(NAMED) {
            continue;
        }
        // An entry's metadata is the link's own, never what it leads to.
        let left = entry.metadata().is_ok_and(|folder| {
            let changed = folder.modified().ok().and_then(|at| at.elapsed().ok());
            folder.is_dir() && changed.is_some_and(|ago| ago > LEFT_AFTER)
        });
        if !left {
            continue;
        }
        match fs::remove_dir_all(entry.path()) {
            Ok(()) => swept.removed += 1,
            Err(why) => swept.stuck.push(format!(
                "a fetcher cache an ask left at {} over an hour ago couldn't be removed: {why}",
                entry.path().display()
            )),
        }
    }
    swept
}

/// Whether Nix kept a fetcher cache in `cache`, as nix 2.35.6 does on
/// every prefetch, in `nix/fetcher-cache-v4.sqlite`. Anything else left
/// there, by Nix or by whatever ran beside it, says nothing of where the
/// tie between a commit and its source was read from.
fn kept_a_fetcher_cache(cache: &Path) -> bool {
    fs::read_dir(cache.join("nix")).is_ok_and(|held| {
        held.flatten().any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("fetcher-cache-")
        })
    })
}

/// What `ask` says, given the folder `cache`, made for it, its user's
/// alone, and removed after. Each way it can't be held to that folder is
/// a refusal that says why, never an answer:
/// - one that can't be made, a folder or link already at its name
///   included, since an ask without it is answered from the user's cache
///   or from whatever was planted there;
/// - one `ask` answered from and left with no fetcher cache in it, since
///   Nix keeps one on every prefetch, so it kept it elsewhere and
///   answered from there;
/// - one that can't be removed, since it holds a copy of the pinned repo
///   and every ask after would leave another unseen. A later ask is never
///   served from it, as its name isn't made again;
/// - one gone before the ask ended, which an ask stopped or asleep past
///   `LEFT_AFTER` has done to it by the next ask's sweep. Nothing holds
///   what it said to a cache, and asking again is the cure, so that is
///   said.
fn in_a_cache_at(
    cache: &Path,
    ask: impl FnOnce(&Path) -> Result<String, String>,
) -> Result<String, String> {
    // Others may not write a cache into it before Nix opens it.
    DirBuilder::new().mode(0o700).create(cache).map_err(|why| {
        format!(
            "a fetcher cache of its own couldn't be made at {}: {why}",
            cache.display()
        )
    })?;
    let said = ask(cache);
    let used = kept_a_fetcher_cache(cache);
    let left = fs::remove_dir_all(cache).err().map(|why| {
        if why.kind() == io::ErrorKind::NotFound {
            return format!(
                "its own fetcher cache at {} was gone before its ask ended, which another \
                 ask's sweep may have done, as it removes one last changed over an hour ago: \
                 ask again",
                cache.display()
            );
        }
        format!(
            "its own fetcher cache at {} couldn't be removed: {why}",
            cache.display()
        )
    });
    match (said, left) {
        (Err(why), Some(left)) => Err(format!("{why}; and {left}")),
        (Err(why), None) => Err(why),
        (Ok(_), Some(left)) => Err(left),
        (Ok(_), None) if !used => Err(format!(
            "Nix answered without using the cache made for it at {}: it kept no fetcher cache \
             there, no `nix/fetcher-cache-*`, so what it said may be the user's cache's",
            cache.display()
        )),
        (Ok(said), None) => Ok(said),
    }
}

#[cfg(test)]
mod tests;
