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
//! this and git's run is still obeyed, in all but the three settings
//! seen to run a program and shut at each run ([`closed`]). A fence
//! holds no folder a link
//! leads to, so a clone whose folder lies in a link is refused whole:
//! one standing where cadence's state goes lets a fenced command take it
//! away and lay a folder and a clone of its own (NILMP2 5e03c924).
//!
//! The sweep goes by the folder's path, so the folder is asked again once
//! its lock is held: one moved aside while the lock was waited for, with
//! a link laid under its name, would else send the sweep through the link
//! to a folder of Joel's (round 20261216T050446, F17). What can't be
//! removed as it stands is given its owner's bits and tried once more,
//! and what still stays fails the start naming its path, since git would
//! else run in a folder not swept.

use std::fs::{self, File, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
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

/// The clone's settings, cadence's own: none names a program or a path,
/// and a fetch names its origin by address. The origin is named all the
/// same, for a cadence from before the sweep: switched back to, it
/// fetches `origin` by name and keeps a clone it finds, so without the
/// name its every fetch failed and core's main stood still with a line
/// to the journal and none on the card (F25).
fn settings(origin: &str) -> String {
    format!(
        "[core]\n\trepositoryformatversion = 0\n\tbare = true\n\
         [remote \"origin\"]\n\turl = {origin}\n"
    )
}

/// What an origin's address may not hold, as git's config would read
/// each as more than the address: a second line, a comment, a quote.
const NO_ADDRESS: [char; 6] = ['\n', '\r', '#', ';', '"', '\\'];

/// How many folders down a clone's refs are read: git's own lie three or
/// four down, and one deeper than this is no ref of a fetch here, so it
/// goes whole.
const REFS_DEEP: u32 = 16;

/// The longest a `HEAD` git reads is taken to be: a ref's name or a
/// commit's, never a file of any size laid there.
const HEAD_AT_MOST: u64 = 512;

/// Where a clone is made, inside the folder it goes into, so a fence that
/// holds the folder holds this too.
const MAKING: &str = "making";

/// How long a start waits for another's sweep or clone to end.
const WAIT: Duration = Duration::from_secs(20);

/// Whether a wait for the folder's lock ran out in this run. The hour
/// keeps the clone once for each change and round it weighs, so with the
/// lock held by another it waited the whole wait at each, toward the
/// hour unit's own end with no card (F21): once one wait has run out,
/// whoever held the lock is taken to hold it still, and each later ask
/// of the run tries the lock once and reads on.
static WAITED_OUT: AtomicBool = AtomicBool::new(false);

/// How long an ask waits for the lock, by whether a wait ran `out`.
fn wait(out: &AtomicBool) -> Duration {
    if out.load(Ordering::Relaxed) {
        Duration::ZERO
    } else {
        WAIT
    }
}

/// Leaves a clone of `origin` standing at `dir`, holding nothing git
/// would obey but what cadence put there, for the tick and the hour
/// alike. One of them at a time sweeps and makes, by a lock on the folder
/// itself, which nothing can plant.
///
/// A session can hold that lock too, as reading the folder is all it
/// takes. So where another holds it past the wait, a clone that stands is
/// swept all the same, without the lock, with a line to the journal:
/// read unswept, whatever a session planted there was obeyed for as long
/// as it held the lock, and failing would let any session stop the card.
/// A sweep beside another's is the same removals twice. Only the making
/// needs the lock, so none is made without it.
///
/// # Errors
///
/// When `dir` isn't a folder of its own named as a bare clone, in a
/// folder that is itself no link, as sweeping any other would remove
/// what isn't cadence's; when no clone stands and none can be made; and
/// when the disk refuses.
pub fn kept(dir: &Path, origin: &str) -> io::Result<()> {
    within(dir, origin, wait(&WAITED_OUT), &WAITED_OUT)
}

/// Git on the clone at `dir`, named as the repository itself, so git
/// looks for none in it or above it and no `GIT_DIR` it was started with
/// outranks it; with no account or system config, so no setting of Joel's
/// turns what it does; and reading each commit as itself: a replace ref
/// or a commit graph left in the clone, which the sweep keeps as refs and
/// objects, would else have a full commit name read as other content
/// (F19). What a config written into the clone since its sweep would
/// have it run is shut as [`closed`] shuts it.
pub fn git(dir: &Path) -> Command {
    let mut git = closed();
    git.arg("--git-dir")
        .arg(dir)
        .args(["-c", "core.commitGraph=false"])
        .env("GIT_NO_REPLACE_OBJECTS", "1");
    git
}

/// Git for the clone, its making and its reads alike: with no account
/// or system config, never asking for a password ([`unasked::git`]), and
/// shut to the three settings a config in the clone was seen to run a
/// program by, each of which a command writing there after the sweep
/// could lay. A fetch moves a ref, and git runs a hook at each from the
/// folder the config names, so it's told a folder that holds none. A
/// log shows signatures where the config says so, by the program the
/// config names, and core's commits are signed, so it's told to show
/// none. And an address is rewritten by the config before git picks a
/// way to reach it, one of which is a program to run, so git is told
/// the ways it may take ([`transports`]). What else a config can turn
/// stays turned: only a fence holding the folder ends that.
fn closed() -> Command {
    let mut git = unasked::git();
    git.args(["-c", "core.hooksPath=/dev/null"])
        .args(["-c", "log.showSignature=false"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_ALLOW_PROTOCOL", transports(cfg!(test)));
    git
}

/// The ways git may reach an address, by whether it runs for the `cases`:
/// core is reached by one, and the cases clone folders of their own.
/// Named to git, no other way is taken whatever a config allows, so an
/// address a config turns into a program to run is refused as one.
fn transports(cases: bool) -> &'static str {
    if cases { "https:file" } else { "https" }
}

/// [`kept`], waiting `wait` for the folder's lock, and saying in `out`
/// when that wait ran out.
fn within(dir: &Path, origin: &str, wait: Duration, out: &AtomicBool) -> io::Result<()> {
    let refused = |why: &str| io::Error::other(format!("{} {why}", dir.display()));
    if dir.extension().is_none_or(|end| end != "git") {
        return Err(refused("isn't named as a bare clone, so it isn't swept"));
    }
    if origin.contains(NO_ADDRESS) {
        return Err(refused(
            "is asked a clone of an address its config can't name",
        ));
    }
    if through(dir) {
        return Err(refused(
            "lies in a folder that is a link, so nothing is made or swept in it",
        ));
    }
    fs::create_dir_all(dir)?;
    if !is(dir, true) {
        return Err(refused("is a link to a folder, so it isn't swept"));
    }
    // Held until this returns, by the open folder itself.
    let folder = File::open(dir)?;
    let locked = held(&folder, wait);
    if !locked {
        out.store(true, Ordering::Relaxed);
        if !stands(dir) {
            return Err(refused("is held by another, and no clone stands in it"));
        }
        eprintln!(
            "cadence: clone: {} is held by another past the wait, so it's swept without its lock",
            dir.display()
        );
    }
    if !same(&folder, dir) {
        return Err(refused(
            "was moved or replaced while its lock was waited for, so it isn't swept",
        ));
    }
    swept(dir, origin)
        .map_err(|err| io::Error::other(format!("sweeping {}: {err}", dir.display())))?;
    // Never without the lock: another may be making one in here.
    if locked && !stands(dir) {
        made(dir, origin)?;
    }
    if stands(dir) {
        Ok(())
    } else {
        Err(refused("holds no clone after it was swept and made"))
    }
}

/// Whether the folder `dir` lies in is there and no folder of its own: a
/// link to one, which a fence holds nothing behind. It is asked before
/// anything is made, so no folder is made through the link either. One
/// not there yet is made with the clone's own folder, itself.
fn through(dir: &Path) -> bool {
    let Some(above) = dir.parent().filter(|above| !above.as_os_str().is_empty()) else {
        return false;
    };
    // One that can't be asked isn't there to be a link.
    fs::symlink_metadata(above).is_ok_and(|kind| !kind.is_dir())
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

/// Whether the folder `dir` names is still the one `folder` holds open,
/// and so the one whose lock is held: the same file on the same disk,
/// itself and no link.
fn same(folder: &File, dir: &Path) -> bool {
    // One that can't be asked isn't known to be the one held.
    let (Ok(held), Ok(named)) = (folder.metadata(), fs::symlink_metadata(dir)) else {
        return false;
    };
    named.is_dir() && held.dev() == named.dev() && held.ino() == named.ino()
}

/// Whether a clone finished stands at `dir`: its `HEAD`, which [`made`]
/// moves in last, and the two folders git won't read a repository
/// without. A folder lacking one is no clone: an empty one is what a
/// fence that names the place leaves.
fn stands(dir: &Path) -> bool {
    heads(&dir.join(HEAD)) && is(&dir.join("objects"), true) && is(&dir.join("refs"), true)
}

/// Whether `at` is a `HEAD` git reads as one: a file of its own naming a
/// ref or a commit. Git takes a folder whose `HEAD` says anything else
/// as no repository, so a clone standing on such a one was never made
/// again and never read (F18).
fn heads(at: &Path) -> bool {
    let short =
        fs::symlink_metadata(at).is_ok_and(|kind| kind.is_file() && kind.len() <= HEAD_AT_MOST);
    if !short {
        return false;
    }
    // One that can't be read is none git reads either.
    let Ok(text) = fs::read_to_string(at) else {
        return false;
    };
    let text = text.trim_end();
    let named = text
        .strip_prefix("ref: refs/")
        .is_some_and(|name| !name.is_empty() && !name.contains(char::is_whitespace));
    named || (matches!(text.len(), 40 | 64) && text.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// `err` naming `at`, as the disk's own words name no path.
fn at_path(err: &io::Error, at: &Path) -> io::Error {
    io::Error::new(err.kind(), format!("{}: {err}", at.display()))
}

/// Removes what stands at `at`, a link itself and never what it leads to.
/// What is gone already is removed: git running beside this takes its own
/// leavings away between the look and the removal. A folder that won't
/// go as it stands, one inside it barred, is given its owner's bits and
/// tried once more.
fn removed(at: &Path) -> io::Result<()> {
    let gone = |done: io::Result<()>| match done {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        done => done.map_err(|err| at_path(&err, at)),
    };
    match fs::symlink_metadata(at) {
        Ok(kind) if kind.is_dir() => gone(fs::remove_dir_all(at).or_else(|_| {
            unbarred(at);
            fs::remove_dir_all(at)
        })),
        Ok(_) => gone(fs::remove_file(at)),
        // What isn't there to ask is gone already.
        Err(_) => Ok(()),
    }
}

/// Gives the folder `at` and each folder under it its owner's bits, by a
/// list and through no link, so a removal a barred one stopped can go.
/// Bits are set and a folder listed by its path, which follows a link,
/// so each is asked again just before: one exchanged for a link since it
/// was listed gets no bits and is listed through by none, where it once
/// gave a folder of Joel's, and those under it, the owner's bits alone
/// (HBZALA 97d04827).
fn unbarred(at: &Path) {
    let mut left = vec![at.to_path_buf()];
    while let Some(folder) = left.pop() {
        if !is(&folder, true) {
            continue;
        }
        // One that keeps its bits, or can't be listed, is what the
        // removal after this says, naming it.
        let _ = fs::set_permissions(&folder, fs::Permissions::from_mode(0o700));
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                left.push(entry.path());
            }
        }
    }
}

/// Clears from `at` and its folders, `deeper` levels down, what git
/// would follow out of the clone or wait on for good: each link, and
/// whatever is neither a file nor a folder, as git opens a pipe laid as a
/// ref and never returns. With `refs`, a lock left among them goes too,
/// since git clears none it didn't make and one left pins its ref for
/// good, and a folder deeper than `deeper` goes whole; elsewhere such a
/// folder is left unread.
///
/// It goes by a list, so no folder stays open while those under it are
/// read, and each folder is asked again by its path just before it's
/// read: one exchanged for a link since it was listed is removed and
/// never read through.
fn cleared(at: &Path, deeper: u32, refs: bool) -> io::Result<()> {
    let mut left = vec![(at.to_path_buf(), deeper)];
    while let Some((folder, deeper)) = left.pop() {
        if !is(&folder, true) {
            removed(&folder)?;
            continue;
        }
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            // Gone since it was listed, as git prunes beside this.
            Err(err) if err.kind() == ErrorKind::NotFound => continue,
            // A barred folder is none git made: it goes, and the part
            // itself is made again where it was the one barred.
            Err(err) if err.kind() == ErrorKind::PermissionDenied => {
                removed(&folder)?;
                continue;
            }
            Err(err) => return Err(at_path(&err, &folder)),
        };
        for entry in entries {
            let entry = entry.map_err(|err| at_path(&err, &folder))?;
            let path = entry.path();
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                // Gone since it was listed.
                Err(err) if err.kind() == ErrorKind::NotFound => continue,
                Err(err) => return Err(at_path(&err, &path)),
            };
            let lock = refs && path.extension().is_some_and(|end| end == "lock");
            // A lock goes whatever it is: a folder under a lock's name
            // pins its ref as a file does, and no ref ends as one.
            if lock || !(kind.is_file() || kind.is_dir()) {
                removed(&path)?;
            } else if kind.is_dir() && deeper > 0 {
                left.push((path, deeper - 1));
            } else if kind.is_dir() && refs {
                removed(&path)?;
            }
        }
    }
    Ok(())
}

/// Removes from `dir` all but what [`KEPT`] names, each kept only as the
/// kind git makes it, and writes the config afresh, naming `origin`.
/// Git's own leavings go too, a `FETCH_HEAD` or a lock: one in use by a
/// fetch running beside this fails that fetch once, and the next mends
/// it. The agents' daemon listens for `FETCH_HEAD` in this folder to
/// learn of a fetch (modules/agents/src/sources.rs), so the folder is
/// never replaced and the tick's fetch goes on writing the file.
fn swept(dir: &Path, origin: &str) -> io::Result<()> {
    let config = dir.join("config");
    let ours = settings(origin);
    for entry in fs::read_dir(dir).map_err(|err| at_path(&err, dir))? {
        let at = entry.map_err(|err| at_path(&err, dir))?.path();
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
        // files naming other stores lie. The links go first: a linked
        // `info` left standing would send the removals below to another
        // folder's files of those names (F8).
        cleared(&objects, 1, false)?;
        for other in ["alternates", "http-alternates"] {
            removed(&objects.join("info").join(other))?;
        }
    }
    let refs = dir.join("refs");
    if is(&refs, true) {
        cleared(&refs, REFS_DEEP, true)?;
    }
    // One that can't be read isn't known to be cadence's, so it goes too.
    if !is(&config, false) || fs::read(&config).ok().as_deref() != Some(ours.as_bytes()) {
        // Made anew, never written through: a file planted there may be
        // another's under a second name.
        removed(&config)?;
        File::options()
            .write(true)
            .create_new(true)
            .open(&config)
            .and_then(|mut made| made.write_all(ours.as_bytes()))
            .map_err(|err| at_path(&err, &config))?;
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
    let out = closed()
        .current_dir(dir)
        .args(["-c", "http.lowSpeedLimit=1000"])
        .args(["-c", "http.lowSpeedTime=30"])
        .args(["clone", "--bare", "--quiet", "--no-tags"])
        .args(["--ref-format=files", origin, MAKING])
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
