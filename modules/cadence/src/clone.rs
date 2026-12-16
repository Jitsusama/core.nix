//! The bare clone of core cadence keeps, made cadence's own before git
//! runs in it. Git obeys what stands in a repository's folder: a hook
//! there is run, its `config` names programs to run, a `commondir` or a
//! `.git` sends git to another repository's, and an alternates file or a
//! link opens another store. A session's command could once write there,
//! so what it left would run as Joel, outside any fence, at the next
//! fetch. Each start therefore keeps only what a bare clone is read by,
//! each as the kind git makes it, writes the config afresh, and makes the
//! clone where none stands.
//!
//! A fence may hold the folder read-only for the sessions running, in
//! mounts of their own, so the folder itself is never renamed over or
//! removed, which would take that hold off without a word. Such a hold
//! keeps out only what comes after it began; this is what clears the
//! rest. Where no fence holds the folder, a command writing there between
//! this and git's run is still obeyed.

use std::fs::{self, File, TryLockError};
use std::io::{self, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::unasked;

/// What marks a clone finished: moved in last, removed first.
const HEAD: &str = "HEAD";

/// What of a bare clone git reads and fetches into, and whether each is
/// a folder, in the order a clone made is moved in.
const KEPT: [(&str, bool); 4] = [
    ("objects", true),
    ("refs", true),
    ("packed-refs", false),
    (HEAD, false),
];

/// The clone's settings, cadence's own: none names a program, a path or
/// a remote, so a fetch names its origin by address.
const CONFIG: &str = "[core]\n\trepositoryformatversion = 0\n\tbare = true\n";

/// Where a clone is made, inside the folder it goes into, so a fence that
/// holds the folder holds this too.
const MAKING: &str = "making";

/// How long a start waits for another's sweep or clone to end.
const WAIT: Duration = Duration::from_secs(20);

/// Leaves a clone of `origin` standing at `dir`, holding nothing git
/// would obey but what cadence put there, for the tick and the hour
/// alike. One of them at a time sweeps and makes, by a lock on the folder
/// itself, which nothing can plant.
///
/// A session can hold that lock too, as reading the folder is all it
/// takes. So where another holds it past the wait, a clone that stands is
/// read as it stands, unswept, with a line to the journal: failing would
/// let any session stop the card.
///
/// # Errors
///
/// When `dir` isn't a folder of its own named as a bare clone, as
/// sweeping any other would remove what isn't cadence's; when no clone
/// stands and none can be made; and when the disk refuses.
pub fn kept(dir: &Path, origin: &str) -> io::Result<()> {
    within(dir, origin, WAIT)
}

/// [`kept`], waiting `wait` for the folder's lock.
fn within(dir: &Path, origin: &str, wait: Duration) -> io::Result<()> {
    let refused = |why: &str| io::Error::other(format!("{} {why}", dir.display()));
    if dir.extension().is_none_or(|end| end != "git") {
        return Err(refused("isn't named as a bare clone, so it isn't swept"));
    }
    fs::create_dir_all(dir)?;
    if !is(dir, true) {
        return Err(refused("is a link to a folder, so it isn't swept"));
    }
    // Held until this returns, by the open folder itself.
    let folder = File::open(dir)?;
    if !held(&folder, wait) {
        if stands(dir) {
            eprintln!(
                "cadence: clone: {} is held by another, so it's read unswept",
                dir.display()
            );
            return Ok(());
        }
        return Err(refused("is held by another, and no clone stands in it"));
    }
    swept(dir)?;
    if !stands(dir) {
        made(dir, origin)?;
    }
    if stands(dir) {
        Ok(())
    } else {
        Err(refused("holds no clone after one was made in it"))
    }
}

/// Whether the lock on `folder` was taken within `wait`. A disk that
/// keeps no locks is no reason to read nothing, so there it counts as
/// taken, with a line to the journal.
fn held(folder: &File, wait: Duration) -> bool {
    let until = Instant::now() + wait;
    loop {
        match folder.try_lock() {
            Ok(()) => return true,
            Err(TryLockError::Error(err)) => {
                eprintln!("cadence: clone: its folder takes no lock, so none is held: {err}");
                return true;
            }
            Err(TryLockError::WouldBlock) if Instant::now() >= until => return false,
            Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// Whether `at` is the kind git makes it, itself and no link to one.
fn is(at: &Path, folder: bool) -> bool {
    fs::symlink_metadata(at).is_ok_and(|kind| {
        if folder {
            kind.is_dir()
        } else {
            kind.is_file()
        }
    })
}

/// Whether a clone finished stands at `dir`: its `HEAD`, which [`made`]
/// moves in last, and the two folders git won't read a repository
/// without. A folder lacking one is no clone: an empty one is what a
/// fence that names the place leaves.
fn stands(dir: &Path) -> bool {
    is(&dir.join(HEAD), false) && is(&dir.join("objects"), true) && is(&dir.join("refs"), true)
}

/// Removes what stands at `at`, a link itself and never what it leads to.
fn removed(at: &Path) -> io::Result<()> {
    match fs::symlink_metadata(at) {
        Ok(kind) if kind.is_dir() => fs::remove_dir_all(at),
        Ok(_) => fs::remove_file(at),
        Err(_) => Ok(()),
    }
}

/// Removes each link in `at` and, `deeper` levels down, in its folders,
/// as git would follow one out of the clone.
fn unlinked(at: &Path, deeper: u32) -> io::Result<()> {
    for entry in fs::read_dir(at)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            fs::remove_file(entry.path())?;
        } else if kind.is_dir() && deeper > 0 {
            unlinked(&entry.path(), deeper - 1)?;
        }
    }
    Ok(())
}

/// Removes from `dir` all but what [`KEPT`] names, each kept only as the
/// kind git makes it, and writes the config afresh. Git's own leavings
/// go too, a `FETCH_HEAD` or a lock: one in use by a fetch running beside
/// this fails that fetch once, and the next mends it.
fn swept(dir: &Path) -> io::Result<()> {
    let config = dir.join("config");
    for entry in fs::read_dir(dir)? {
        let at = entry?.path();
        let kept = KEPT
            .iter()
            .any(|(name, folder)| at.ends_with(name) && is(&at, *folder));
        if !kept && at != config {
            removed(&at)?;
        }
    }
    let objects = dir.join("objects");
    if is(&objects, true) {
        // Its own names and one level down, where its packs and the
        // files naming other stores lie.
        unlinked(&objects, 1)?;
        for other in ["alternates", "http-alternates"] {
            removed(&objects.join("info").join(other))?;
        }
    }
    let refs = dir.join("refs");
    if is(&refs, true) {
        unlinked(&refs, u32::MAX)?;
    }
    // One that can't be read isn't known to be cadence's, so it goes too.
    if !is(&config, false) || fs::read(&config).ok().as_deref() != Some(CONFIG.as_bytes()) {
        // Made anew, never written through: a file planted there may be
        // another's under a second name.
        removed(&config)?;
        File::options()
            .write(true)
            .create_new(true)
            .open(&config)?
            .write_all(CONFIG.as_bytes())?;
    }
    Ok(())
}

/// Clones `origin` bare into `dir`, already swept, by way of a folder
/// inside it, and moves what [`KEPT`] names up a part at a time over
/// whatever of that name is there. `HEAD` goes first and comes last, so
/// one killed part way leaves nothing that reads as a clone, and the next
/// start's sweep clears it. The rest git made, its sample hooks and its
/// config, is left behind and removed.
fn made(dir: &Path, origin: &str) -> io::Result<()> {
    let making = dir.join(MAKING);
    let out = unasked::git()
        .current_dir(dir)
        .args(["-c", "http.lowSpeedLimit=1000"])
        .args(["-c", "http.lowSpeedTime=30"])
        .args(["clone", "--bare", "--quiet", "--no-tags"])
        .args(["--ref-format=files", origin, MAKING])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // No repository a folder above holds is this one's to read.
        .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap_or(dir))
        .output()
        .map_err(|err| io::Error::other(format!("git didn't start: {err}")))?;
    if !out.status.success() {
        removed(&making)?;
        return Err(io::Error::other(format!(
            "cloning {origin} into {} failed: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    removed(&dir.join(HEAD))?;
    for (name, _) in KEPT {
        let from = making.join(name);
        if fs::symlink_metadata(&from).is_ok() {
            removed(&dir.join(name))?;
            fs::rename(from, dir.join(name))?;
        }
    }
    fs::remove_dir_all(&making)
}

#[cfg(test)]
mod tests;
