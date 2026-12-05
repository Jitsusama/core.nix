//! Laying the records a machine follows, from a branch every machine
//! reaches.
//!
//! Whoever builds and signs the builds machines follow publishes a
//! kind's record as a file at the tip of a branch of its own on the
//! remote the builds are made from, `mycelium.json` and `harness.json`,
//! once the build a record names is signed and where machines fetch
//! builds. `mycelium records` fetches that branch's tip into a store
//! of its own and lays each record it holds in the folder the follower
//! reads ([`super::follow`]), so a machine comes to a build with
//! nothing between the builder and it but the remote: no machine that
//! must be awake to hand the record on, and no hand.
//!
//! A record is laid only where the follower's own reader reads it
//! ([`super::record`]), whole, and only where it differs from the one
//! laid. One the tip doesn't hold, can't be read as, or holds as other
//! than a plain file of a record's size, leaves what is laid as it is:
//! a branch that breaks stops machines where they are and takes none
//! back. A record of mycelium is laid only where the commit it names
//! is on the line its builds are made from, as this run fetched that
//! line, where the run is given one: a branch any hand could push so
//! names no commit that line never held. What the node takes of a path
//! laid is still the node's to judge ([`crate::take`]): a build signed
//! by its key and no older than the one it runs.
//!
//! A run given a file of signers fetches nothing more of, and lays
//! nothing from, a tip none of them signed ([`Branch::fetched`]),
//! holding it to what the file held as it was judged ([`Signers`]). A
//! hand that only pushes then lays nothing of its own making, so long
//! as the builder signs records with a key no other hand holds and
//! signs nothing else with it: the tip alone is held, to any commit
//! that key signed, so a pusher may still put back a tip signed
//! before, which a node refuses as a build older than the one it
//! runs ([`crate::take`]).
//!
//! The branch is any pusher's, so what a run keeps of it is small and
//! short: its tip alone, without its history, in a store made anew
//! each run. The line's history is kept from run to run in a store
//! beside, made anew where a fetch into it fails, since a git that was
//! stopped may leave what fails every fetch after. One run at a time
//! has the stores: a second waits two seconds, then ends saying so.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Serialize;

use super::Record;
use crate::store::folder::Folder;
use crate::take::Kind;

/// The most a record published may hold: one line of four words is a
/// few hundred bytes, and what it says more is read past.
pub const AT_MOST: u64 = 64 * 1024;

/// How long git has to fetch the branch's tip, and as long again its
/// line.
const FETCHES_WITHIN: Duration = Duration::from_secs(120);

/// How long a program asked to end has before it is killed, and a
/// run that holds the stores to let them go.
const ENDS_WITHIN: Duration = Duration::from_secs(2);

/// How long git has to answer of what it holds already.
const ANSWERS_WITHIN: Duration = Duration::from_secs(20);

/// How many links the way to a file of signers may go through.
const MOST_LINKS: usize = 8;

/// Where a run keeps the branch's tip, in the store of it.
const TIP: &str = "refs/records/tip";

/// Where a run keeps the line's tip, in the store of it.
const LINE: &str = "refs/records/line";

/// What a branch's tip holds of a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// Nothing of that name.
    Nothing,
    /// A plain file of a record's size, and what it holds.
    File(Vec<u8>),
    /// What is no such file, and why.
    Other(String),
}

/// The branch records are published on, as one run fetched it.
pub trait Published {
    /// What the branch's tip holds as the file `name`.
    ///
    /// # Errors
    ///
    /// Where its store doesn't answer.
    fn held(&mut self, name: &str) -> Result<Held, String>;

    /// Whether the run is given the line the builds are made from.
    fn lined(&self) -> bool;

    /// Whether the commit `sha`, a commit's whole name, is on the
    /// line the builds are made from, as this run fetched it.
    ///
    /// # Errors
    ///
    /// Where its store doesn't answer.
    fn on_line(&mut self, sha: &str) -> Result<bool, String>;
}

/// What a run lays with.
#[derive(Debug, Clone)]
pub struct Given {
    /// The folder the follower reads, a kind's record named
    /// `KIND.json`.
    pub into: PathBuf,
    /// A folder of this program's own, where a record is read as the
    /// follower will read it before it is laid.
    pub staged: PathBuf,
}

/// What a run did with a kind's record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Did {
    /// The branch holds none: what is laid is left.
    Nothing,
    /// The branch holds the record that is laid already.
    Same,
    /// It laid the branch's record.
    Laid,
    /// What the branch holds couldn't be read as a record: what is
    /// laid is left.
    Unread,
    /// The record names a commit that isn't on the line its builds
    /// are made from: what is laid is left.
    Refused,
}

/// What a run did with a kind, as the line it prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    /// Which build it is.
    pub kind: Kind,
    /// What the run did.
    pub did: Did,
    /// The commit the record names, where one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha: Option<String>,
    /// The path the record names, where one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// Why it wasn't laid, where it couldn't be read or was refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Line {
    /// Whether the run should end badly for this line: a record the
    /// branch holds that wasn't one to lay.
    #[must_use]
    pub fn failed(&self) -> bool {
        matches!(self.did, Did::Unread | Did::Refused)
    }
}

/// Lays in `given`'s folder each kind's record `published` holds,
/// mycelium's before the harness's, and says what it did with each: a
/// line, or why this machine couldn't tell or lay it, which is a fault
/// of the machine's and says nothing of the record.
pub fn lay(given: &Given, published: &mut dyn Published) -> Vec<Result<Line, String>> {
    [Kind::Mycelium, Kind::Harness]
        .into_iter()
        .map(|kind| laid(given, published, kind))
        .collect()
}

/// What laying `kind`'s record did, or why this machine couldn't tell
/// or lay it.
fn laid(given: &Given, published: &mut dyn Published, kind: Kind) -> Result<Line, String> {
    let name = format!("{kind}.json");
    let line = |did, record: Option<&Record>, why| Line {
        kind,
        did,
        sha: record.map(|record| record.sha.clone()),
        path: record.map(|record| record.path.clone()),
        why,
    };
    let held = match published.held(&name)? {
        Held::Nothing => return Ok(line(Did::Nothing, None, None)),
        Held::Other(why) => return Ok(line(Did::Unread, None, Some(why))),
        Held::File(held) => held,
    };
    // Read as the follower will read it, by the follower's own reader,
    // from a folder only this program writes.
    own(&given.staged)
        .and_then(|staged| staged.write_whole(&name, &held))
        .map_err(|error| format!("{} can't hold {name}: {error}", given.staged.display()))?;
    let record = match super::record(&given.staged, kind) {
        Ok(Some(record)) => record,
        Ok(None) => return Err(format!("{name} went from {}", given.staged.display())),
        Err(why) => {
            let why = format!("the branch's {name} is no record: {why}");
            return Ok(line(Did::Unread, None, Some(why)));
        }
    };
    if kind == Kind::Mycelium && published.lined() {
        let whole = matches!(record.sha.len(), 40 | 64);
        let commit = whole && record.sha.bytes().all(|b| b.is_ascii_hexdigit());
        // A name that is no commit's whole name is never asked of git.
        if !(commit && published.on_line(&record.sha)?) {
            let why = format!(
                "{:?} isn't a commit on the line its builds are made from",
                record.sha
            );
            return Ok(line(Did::Refused, Some(&record), Some(why)));
        }
    }
    let unlaid = |error: io::Error| {
        format!(
            "{name}, naming {:?}, isn't laid in {}: {error}",
            record.sha,
            given.into.display()
        )
    };
    let into = own(&given.into).map_err(unlaid)?;
    if into.read(&name).map_err(unlaid)?.as_deref() == Some(held.as_slice()) {
        return Ok(line(Did::Same, Some(&record), None));
    }
    into.write_whole(&name, &held).map_err(unlaid)?;
    Ok(line(Did::Laid, Some(&record), None))
}

/// The folder at `path`, made where it isn't there as this account's
/// alone.
fn own(path: &Path) -> io::Result<Folder> {
    DirBuilder::new().recursive(true).mode(0o700).create(path)?;
    Folder::open(path, &[])
}

/// A branch's tip, and the line the builds are made from where one
/// is named, fetched by git into stores of this program's own.
#[derive(Debug)]
pub struct Branch {
    /// The store of the branch's tip.
    tip: PathBuf,
    /// The store of the line, where the run is given one.
    line: Option<PathBuf>,
    /// Held for as long as the stores are read.
    _held: File,
}

impl Branch {
    /// Fetches into `own`, a folder of this program's, the tip of the
    /// branch `branch` of `remote`, and the branch `line` the builds
    /// are made from, where one is named. The tip's store is made anew
    /// and holds the tip without its history; the line's is kept from
    /// run to run, and removed where a fetch into it fails, so the
    /// next run makes it anew. Nothing a run before fetched is read
    /// where this fetch fails. Given `signers`, a file naming a signer
    /// a line as ssh names those allowed, the tip is held to them
    /// ([`Branch::signed_by`]) before its line is fetched, and the
    /// file is judged and read, and the program that checks by it
    /// found ([`Signers::read`]), before anything is.
    ///
    /// # Errors
    ///
    /// Where a name could be read as one of git's own words, the file
    /// of signers is none to go by or this machine has nothing to
    /// check by it, another run holds the folder, a store can't be
    /// made, git doesn't fetch each within two minutes, saying what
    /// git said, or the tip is signed by no signer named.
    pub fn fetched(
        own: &Path,
        remote: &str,
        branch: &str,
        line: Option<&str>,
        signers: Option<&Path>,
    ) -> Result<Self, String> {
        let named = |what: &str, name: &str| {
            let plain = !name.is_empty()
                && !name.starts_with('-')
                && !name.contains("..")
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._/-".contains(&b));
            plain.then_some(()).ok_or_else(|| {
                format!("{name:?} is no name for {what}: letters, digits, `.`, `_`, `/` and `-`, and it starts with no `-`")
            })
        };
        named("the records' branch", branch)?;
        line.map_or(Ok(()), |line| named("the builds' line", line))?;
        if remote.is_empty() || remote.starts_with('-') {
            return Err(format!("{remote:?} is no remote to fetch from"));
        }
        let from = shown(remote);
        let unsigned = |why| format!("{branch} of {from} isn't read: {why}");
        // Judged, read and its checker found before anything is
        // fetched: nothing a remote sends bears on any of them.
        let signers = signers.map(Signers::read).transpose()?;
        let signers = signers.map(|read| read.map_err(unsigned)).transpose()?;
        let held = alone(own)?;
        let fetched = Self {
            tip: own.join("tip"),
            line: line.map(|_| own.join("line")),
            _held: held,
        };
        let unfetched = |what: &str, why: String| format!("{what} of {from} isn't fetched: {why}");
        // What a branch any hand could push made a run before bring is
        // gone before this run brings its own.
        remove(&fetched.tip)
            .map_err(|error| format!("{} can't be removed: {error}", fetched.tip.display()))?;
        let tip = format!("refs/heads/{branch}:{TIP}");
        fetch(&fetched.tip, &["--depth", "1", remote, &tip])
            .map_err(|why| unfetched(branch, why))?;
        if let Some(signers) = &signers {
            fetched.signed_by(signers).map_err(unsigned)?;
        }
        if let (Some(store), Some(line)) = (&fetched.line, line) {
            let its_line = format!("+refs/heads/{line}:{LINE}");
            fetch(store, &[remote, &its_line]).map_err(|why| {
                // A git that was stopped may leave what fails every
                // fetch after it: the next run starts from none.
                let _ = remove(store);
                unfetched(line, why)
            })?;
        }
        Ok(fetched)
    }

    /// Holds the tip to `signers`: the tip is a commit one of them
    /// signed with an ssh key, as git has `ssh-keygen` check one by
    /// what the file held, written beside the tip's store as this
    /// account's alone, and signed no other way besides.
    ///
    /// # Errors
    ///
    /// Where the tip is signed by none the file names, saying what git
    /// said of it, or this machine couldn't tell, which is said apart.
    fn signed_by(&self, signers: &Signers) -> Result<(), String> {
        let unsigned = |why: &str| signers.signed_by_none(why);
        let unheld = |why: String| signers.unheld(&why);
        let commit = git(&self.tip, &["cat-file", "commit", TIP], ANSWERS_WITHIN);
        let commit = commit.map_err(unheld)?;
        let commit = String::from_utf8_lossy(&commit);
        // Git reads the signature of a commit from a header named for
        // how its store names commits, and checks one that begins as
        // another kind against keys this account holds, which the
        // file doesn't name: so each header of either name is ssh's.
        let headers = commit.split("\n\n").next().unwrap_or_default();
        let mut signatures = headers
            .lines()
            .filter_map(|line| line.strip_prefix("gpgsig"))
            .map(|line| line.split_once(' ').map_or(line, |(_, begins)| begins))
            .peekable();
        if signatures.peek().is_none() {
            return Err(unsigned("nobody signed it"));
        }
        if signatures.any(|begins| begins != "-----BEGIN SSH SIGNATURE-----") {
            return Err(unsigned("it is signed, by no ssh key alone"));
        }
        // Git reads the file by a name, long after it was judged: so
        // it is given what was read then, under a name of this run's.
        let read = self.tip.with_file_name("signers");
        let unwritten = |error: io::Error| unheld(format!("{}: {error}", read.display()));
        match fs::remove_file(&read) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(unwritten(error)),
            _ => Ok(()),
        }?;
        let mut written = OpenOptions::new();
        written.write(true).create_new(true).mode(0o600);
        let written = written
            .open(&read)
            .and_then(|mut it| it.write_all(&signers.held));
        written.map_err(unwritten)?;
        let Some(read) = read.to_str() else {
            return Err(unheld("the name of its own folder is no text".to_owned()));
        };
        let allowed = format!("gpg.ssh.allowedSignersFile={read}");
        let program = format!("gpg.ssh.program={}", signers.checker);
        let mut verify = vec!["-c", &allowed, "-c", &program];
        verify.extend(["-c", "gpg.minTrustLevel=fully", "verify-commit", TIP]);
        let said = asked(&self.tip, &verify, ANSWERS_WITHIN).map_err(unheld)?;
        if said.status.success() {
            return Ok(());
        }
        Err(unsigned(&why(&said)))
    }
}

/// The signers a tip is held to: what their file held as it was
/// judged, and the program this machine checks a signature by.
struct Signers {
    /// The file, as the run named it.
    named: String,
    /// What it held.
    held: Vec<u8>,
    /// Where `ssh-keygen` is.
    checker: String,
}

impl Signers {
    /// The signers the file `path` names, read once as it is judged
    /// ([`kept`], [`held_by`]), and the first `ssh-keygen` this
    /// account may run in a folder PATH names whole. The outer error
    /// is a file that is none to go by; the inner, a machine with
    /// nothing to check by, which is no word on any tip.
    fn read(path: &Path) -> Result<Result<Self, String>, String> {
        let held = held_by(&kept(path)?, path)?;
        let read = Self {
            named: path.display().to_string(),
            held,
            checker: String::new(),
        };
        let checker = on_path("ssh-keygen");
        let Some(checker) = checker.as_deref().and_then(Path::to_str) else {
            let none = "`ssh-keygen`, which git checks a signature by, is a program in no \
                        folder of PATH";
            return Ok(Err(read.unheld(none)));
        };
        let checker = checker.to_owned();
        Ok(Ok(Self { checker, ..read }))
    }

    /// That this machine couldn't hold a tip to them, for `why`.
    fn unheld(&self, why: &str) -> String {
        let named = &self.named;
        format!("its tip isn't held to the signers {named} names: {why}")
    }

    /// That none of them signed a tip, by `why`.
    fn signed_by_none(&self, why: &str) -> String {
        let named = &self.named;
        format!("its tip is signed by no signer {named} names: {why}")
    }
}

/// Where the program `name` is, by the folders PATH names whole: the
/// first that holds it as a file some account may run, as a shell
/// passes over one none may.
fn on_path(name: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt as _;

    let runs = |at: &PathBuf| {
        let found = fs::metadata(at);
        found.is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
    };
    let folders = std::env::var_os("PATH")?;
    std::env::split_paths(&folders)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(name))
        .find(runs)
}

/// What the file of signers at `at` holds, a name [`kept`] judged of
/// the file the run named `named`: read once, through no link, from
/// a file that is itself plain and no other account's to write. A tip
/// is so held to what was judged, whatever the name is by the time it
/// is fetched.
///
/// # Errors
///
/// Where it isn't read, or is by now another file than was judged.
fn held_by(at: &str, named: &Path) -> Result<Vec<u8>, String> {
    use rustix::fs::{Mode, OFlags};
    use std::os::unix::fs::MetadataExt as _;

    let unkept = |why: String| format!("{} is no file of signers: {why}", named.display());
    let unread = |error: io::Error| unkept(format!("{at} isn't read: {error}"));
    // Never waiting on what is no file, should one take its name.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let opened = rustix::fs::open(at, flags, Mode::empty());
    let mut opened = File::from(opened.map_err(|error| unread(error.into()))?);
    let found = opened.metadata().map_err(unread)?;
    let me = rustix::process::geteuid().as_raw();
    if !found.is_file() || written_by_others(found.mode(), found.uid(), me) {
        return Err(unkept(format!("{at} changed as it was read")));
    }
    let mut held = Vec::new();
    opened.read_to_end(&mut held).map_err(unread)?;
    Ok(held)
}

/// Whether an account other than `me` and root could put another
/// name in place of one `owner` owns, in a folder of the mode and
/// owner `held`: the folder is another's, or one a group or anyone
/// writes in, but for a name of ours in a folder that lets only a
/// name's owner move it.
fn moved_by_others((mode, held_by): (u32, u32), owner: u32, me: u32) -> bool {
    let ours = |owner: u32| owner == me || owner == 0;
    let owners_alone = mode & 0o1000 != 0 && ours(owner);
    !ours(held_by) || (mode & 0o022 != 0 && !owners_alone)
}

/// Whether an account other than `me` and root may write a file of
/// the mode `mode` that `owner` owns.
fn written_by_others(mode: u32, owner: u32, me: u32) -> bool {
    !(owner == me || owner == 0) || mode & 0o022 != 0
}

/// The file of signers `path` names, by a name no link is the last
/// of: a plain file of this account's or root's that no other may
/// write, in a folder of theirs no other account could put another
/// file in, reached and opened as a folder of the mesh's is
/// ([`Folder::open`]): through folders no group and no other writes
/// in, and one this account may list. A link is
/// followed where the same holds of the folder it is in, since a
/// system lays its own files as links; a file of several names is
/// read, since a store of builds keeps one so.
///
/// # Errors
///
/// Where it is no such file, saying which name another could move or
/// write: of the way to its folder, the folder at fault.
fn kept(path: &Path) -> Result<String, String> {
    use std::os::unix::fs::MetadataExt as _;

    let unkept = |why: String| format!("{} is no file of signers: {why}", path.display());
    let me = rustix::process::geteuid().as_raw();
    let mut at = std::path::absolute(path).map_err(|error| unkept(error.to_string()))?;
    for _ in 0..=MOST_LINKS {
        let unread = |error: io::Error| unkept(format!("{}: {error}", at.display()));
        let moved = || {
            format!(
                "another account may put something in place of {}",
                at.display()
            )
        };
        let Some(holding) = at.parent() else {
            return Err(unkept("it names no file".to_owned()));
        };
        Folder::open(holding, &[]).map_err(|error| {
            // The way's own refusal names the folder at fault, and
            // then the mesh, which this is none of. A folder that
            // isn't opened is said as that.
            let said = error.to_string();
            let moved = said.split(", so the mesh").next().unwrap_or(&said);
            match (error.kind(), error.raw_os_error()) {
                (io::ErrorKind::PermissionDenied, None) => unkept(moved.to_owned()),
                _ => unkept(format!("{}: {error}", holding.display())),
            }
        })?;
        let held = fs::metadata(holding).map_err(unread)?;
        let found = fs::symlink_metadata(&at).map_err(unread)?;
        if moved_by_others((held.mode(), held.uid()), found.uid(), me) {
            return Err(unkept(moved()));
        }
        if found.file_type().is_symlink() {
            at = holding.join(fs::read_link(&at).map_err(unread)?);
            continue;
        }
        if !found.is_file() {
            return Err(unkept(format!("{} is no plain file", at.display())));
        }
        if written_by_others(found.mode(), found.uid(), me) {
            let written = format!("another account may write {}", at.display());
            return Err(unkept(written));
        }
        let named = at.to_str().map(str::to_owned);
        return named.ok_or_else(|| unkept("its name is no text".to_owned()));
    }
    Err(unkept(format!(
        "it goes through more than {MOST_LINKS} links"
    )))
}

/// `remote` as it may be said: without the name and password a URL
/// carries before its host, which git leaves out of what it says too.
fn shown(remote: &str) -> String {
    let Some((scheme, rest)) = remote.split_once("://") else {
        return remote.to_owned();
    };
    let host = rest.split('/').next().unwrap_or(rest);
    match host.rsplit_once('@') {
        Some((_, named)) => format!("{scheme}://{named}{}", &rest[host.len()..]),
        None => remote.to_owned(),
    }
}

/// The folder `dir`, made where it isn't there as this account's
/// alone, held for this run alone by the lock the file answered is. A
/// run that holds it is waited for two seconds: one just ended may
/// still be letting go.
fn alone(dir: &Path) -> Result<File, String> {
    let unmade = |error: io::Error| format!("{} can't be made: {error}", dir.display());
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(unmade)?;
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(dir.join("lock"))
        .map_err(unmade)?;
    let began = Instant::now();
    loop {
        match rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => return Ok(lock),
            Err(rustix::io::Errno::WOULDBLOCK) if began.elapsed() < ENDS_WITHIN => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(rustix::io::Errno::WOULDBLOCK) => {
                let held = "is held by another run of `records`";
                return Err(format!("{} {held}", dir.display()));
            }
            Err(error) => return Err(unmade(error.into())),
        }
    }
}

/// Removes the store at `store`, if one is there.
fn remove(store: &Path) -> io::Result<()> {
    match fs::remove_dir_all(store) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Fetches by `words` into the bare store at `store`, made where it
/// isn't there, checking what comes as git checks what it is pushed.
/// A store another account could have put there is refused: git runs
/// what a store's own settings name.
fn fetch(store: &Path, words: &[&str]) -> Result<(), String> {
    own(store).map_err(|error| {
        let alone = "is no store of this account's alone";
        format!("{} {alone}: {error}", store.display())
    })?;
    if !store.join("HEAD").exists() {
        git(store, &["init", "--quiet", "--bare"], ANSWERS_WITHIN)?;
    }
    let mut fetch = vec!["-c", "fetch.fsckObjects=true", "fetch", "--quiet"];
    fetch.extend(["--no-tags", "--no-write-fetch-head"]);
    fetch.extend(words);
    git(store, &fetch, FETCHES_WITHIN).map(drop)
}

/// What git printed of the store at `store` when asked `words`, where
/// it ended well within `within`; what it said of why, where it
/// didn't.
fn git(store: &Path, words: &[&str], within: Duration) -> Result<Vec<u8>, String> {
    let said = asked(store, words, within)?;
    if said.status.success() {
        return Ok(said.stdout);
    }
    Err(why(&said))
}

/// Why a git that ended badly says it did: the first line it calls
/// fatal or an error, since what follows the cause is advice, after
/// the line before it where that is no warning or hint, since what
/// git runs to reach a remote says its cause there; else its last.
fn why(said: &Output) -> String {
    let words = String::from_utf8_lossy(&said.stderr);
    let lines: Vec<&str> = words
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let aside = |line: &&str| line.starts_with("warning:") || line.starts_with("hint:");
    let cause = lines
        .iter()
        .position(|line| line.starts_with("fatal:") || line.starts_with("error:"));
    let Some(cause) = cause else {
        return lines.last().map_or_else(
            || format!("git ended by {}", said.status),
            |last| (*last).to_owned(),
        );
    };
    let before = cause.checked_sub(1).and_then(|before| lines.get(before));
    let before = before.filter(|line| !aside(line));
    before
        .into_iter()
        .chain(lines.get(cause))
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// How git ended when asked `words` of the store at `store`, and what
/// it printed and said.
fn asked(store: &Path, words: &[&str], within: Duration) -> Result<Output, String> {
    let mut git = Command::new("git");
    git.arg("--git-dir")
        .arg(store)
        .args(words)
        // A fetch needing a password fails rather than waiting on one
        // nobody is there to give.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS");
    let word = words
        .iter()
        .find(|word| !word.starts_with('-') && !word.contains('='))
        .unwrap_or(&"git");
    ended(git, within).map_err(|why| format!("git {word} {why}"))
}

/// How `program` ended within `within`, and what it printed and said.
/// One that hasn't ended by then is asked to end with all it started,
/// which lets it take down what it was writing, killed two seconds on
/// if it hasn't, and is an error.
fn ended(mut program: Command, within: Duration) -> Result<Output, String> {
    let program = program
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // A group of its own, so what it started ends with it.
        .process_group(0)
        .spawn()
        .map_err(|error| format!("doesn't start: {error}"))?;
    let group = rustix::process::Pid::from_child(&program);
    let (read, reading) = mpsc::channel();
    // Waited for beside, so one that never ends holds no run.
    let waiter = std::thread::Builder::new().spawn(move || {
        let _ = read.send(program.wait_with_output());
    });
    let answer = waiter
        .map_err(|error| error.to_string())
        .and_then(|_| reading.recv_timeout(within).map_err(|_| String::new()));
    match answer {
        Ok(Ok(said)) => Ok(said),
        Ok(Err(error)) => Err(format!("wasn't waited for: {error}")),
        Err(_) => {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::TERM);
            let _ = reading.recv_timeout(ENDS_WITHIN);
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
            Err(format!("didn't end within {within:?}"))
        }
    }
}

impl Published for Branch {
    fn held(&mut self, name: &str) -> Result<Held, String> {
        let tip = self.tip.clone();
        let unsaid = |why: String| format!("{} doesn't say what {name} is: {why}", tip.display());
        let git = |words: &[&str]| git(&tip, words, ANSWERS_WITHIN).map_err(unsaid);
        let listed = git(&["ls-tree", TIP, "--", name])?;
        let listed = String::from_utf8_lossy(&listed);
        let Some(entry) = listed.lines().next() else {
            return Ok(Held::Nothing);
        };
        // `MODE TYPE OBJECT<tab>NAME`: a record is a plain file, never a
        // link, a folder or a program.
        let mut words = entry.split_whitespace();
        let (mode, kind, object) = (words.next(), words.next(), words.next());
        let (Some("100644"), Some("blob"), Some(object)) = (mode, kind, object) else {
            let why = format!("{name} at the branch's tip is no plain file");
            return Ok(Held::Other(why));
        };
        let size = git(&["cat-file", "-s", object])?;
        let size = String::from_utf8_lossy(&size).trim().parse::<u64>().ok();
        if size.is_none_or(|size| size > AT_MOST) {
            let why =
                format!("{name} at the branch's tip is past the {AT_MOST} bytes a record may be");
            return Ok(Held::Other(why));
        }
        git(&["cat-file", "blob", object]).map(Held::File)
    }

    fn lined(&self) -> bool {
        self.line.is_some()
    }

    fn on_line(&mut self, sha: &str) -> Result<bool, String> {
        let Some(store) = &self.line else {
            return Ok(false);
        };
        // Git says no by ending with one, and ends otherwise where it
        // can't tell, which is no word on the commit.
        let told = |words: &[&str]| {
            let said = asked(store, words, ANSWERS_WITHIN)?;
            match said.status.code() {
                Some(0) => Ok(true),
                Some(1) => Ok(false),
                _ => Err(format!("{} doesn't say: {}", store.display(), why(&said))),
            }
        };
        // A commit the line's store never fetched is on no line.
        let commit = format!("{sha}^{{commit}}");
        Ok(told(&["rev-parse", "--verify", "--quiet", &commit])?
            && told(&["merge-base", "--is-ancestor", sha, LINE])?)
    }
}

#[cfg(test)]
mod tests;
