//! Nix's prefetch asked afresh: with a fetcher cache made for the one
//! ask. On 6 December nix 2.35.6, having evaluated a lock that named a
//! commit with another source's hash, gave that hash for the commit on
//! every prefetch after, with `--refresh` too, and the commit's own only
//! when its cache was an empty folder. It reads `NIX_CACHE_HOME` before
//! the variable that names that folder, and so asked gave the other hash
//! still, leaving the folder empty.
//!
//! Only `asked` is given out, so nothing beside this file can build the
//! command without the folder made for it.

use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{self, Command};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What every cache folder's name begins with.
const NAMED: &str = "merge-net-prefetch-";

/// What `run` says of Nix's prefetch of `rev` of `repo`, the command it
/// is handed carrying a cache made under `parent` for this one ask: the
/// one place the folder made meets the command run.
pub(super) fn asked(
    parent: &Path,
    repo: &str,
    rev: &str,
    within: Duration,
    run: impl FnOnce(Command) -> Result<String, String>,
) -> Result<String, String> {
    with_its_own_cache(parent, |cache| run(prefetch(repo, rev, within, cache)))
}

/// Nix asked to prefetch `rev` of `repo` `within`, its caches under
/// `cache` and not the user's. The user's fetcher cache ties a commit to
/// the source a lock evaluated here named for it, right or wrong, and
/// Nix answers from that tie without fetching; `--refresh` doesn't make
/// it fetch, so none is passed. Nix reads `NIX_CACHE_HOME` before
/// `XDG_CACHE_HOME`, so it goes: left set, it sends Nix back to the
/// user's cache. With an empty cache Nix would also fetch its global
/// flake registry from another host on every ask, which a ref naming its
/// repo never reads, so none is named.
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
/// later process of its number.
fn with_its_own_cache(
    parent: &Path,
    ask: impl FnOnce(&Path) -> Result<String, String>,
) -> Result<String, String> {
    static MADE: AtomicU32 = AtomicU32::new(0);
    sweep(parent);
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

/// A stand-in that sweeps nothing from `parent`.
fn sweep(parent: &Path) {
    let _ = parent;
}

/// What `ask` says, given the folder `cache`, made for it, its user's
/// alone, and removed after. Each way it can't be held to that folder is
/// a refusal that says why, never an answer:
/// - one that can't be made, a folder or link already at its name
///   included, since an ask without it is answered from the user's cache
///   or from whatever was planted there;
/// - one `ask` answered from and left empty, since Nix writes its cache
///   on every prefetch, so it kept its cache elsewhere and answered from
///   there;
/// - one that can't be removed, since it holds a copy of the pinned repo
///   and every ask after would leave another unseen. A later ask is never
///   served from it, as its name isn't made again.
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
    let used = fs::read_dir(cache).is_ok_and(|mut held| held.next().is_some());
    let left = fs::remove_dir_all(cache).err().map(|why| {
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
            "Nix answered without using the cache made for it at {}, so what it said may be \
             the user's cache's",
            cache.display()
        )),
        (Ok(said), None) => Ok(said),
    }
}

#[cfg(test)]
mod tests;
