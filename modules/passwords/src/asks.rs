//! Secret asks, answered by the daemon: secret-asks' engine over the
//! runtime folder's `secret-asks`, its rows served among Passwords' own
//! and its yes and no taken only from the shell, on the daemon's own
//! standard input, so no other program of the account can say yes.
//!
//! Long because what one releaser answers the engine is one trait, read
//! whole: what it refuses unseen, what it runs or seals and what it says
//! after are each other's reasons.
//!
//! What it may release is the `releases` its managers' file lists, each
//! read from the manager whose `references` prefix it starts with, as
//! Joel's own ask, so the manager releases only what its own setting
//! lists too. An ask for anything else, or to run a program root didn't
//! choose, every link and folder on the way to it root's or the store's,
//! is refused unseen; its PATH holds only folders root chose the same
//! way, so a project's own tools are asked for through its dev shell,
//! `direnv exec . <cmd>`. An ask is refused unseen too while the agent
//! fence's list of what it hides can't be read, since the command must
//! be kept from the same.
//!
//! The command runs in bubblewrap, in a process namespace of its own
//! that ends with the daemon, and given the value as its one variable,
//! never on a command line. It may write only its tree, the parts of
//! the tree's git folder git writes as it commits, and ~/.cache, as a
//! fenced agent may; everything else is read-only. /tmp, /dev/shm, the
//! runtime folder and pi's sessions are emptied, and so is all the
//! fence's list names, read at every ask and every release so the
//! harness's own update reaches it: each file, folder and link's target
//! it lists, ~/.ssh but for its settings and public keys, ~/.npmrc but
//! for its tokens, as `fence.ts` hides them, and each file it empties
//! where it holds a login, as Docker's settings, bound over with
//! settings saying nothing. Abstract sockets and
//! the network stay in its reach, as they do a fenced agent's.
//!
//! An ask from another machine was written by what reads that machine's
//! text, so its command is kept from more: it runs in an empty folder
//! made for it, its home too, with the account's home emptied whole
//! and nothing of it bound back, so it reads no settings, cache, key or
//! tree of this machine's. The folder goes once it's answered.

use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use regex_lite::Regex;
use secret_asks::ask::Ask;
use secret_asks::engine::{self, Releaser, Secret, Unread};
use serde::Deserialize;
use serde_json::json;

use crate::{Shared, ask_of, asking, lock};

mod apart;
mod emptied;
mod history;
mod npmrc;
mod own;
mod sweep;
mod words;

use history::history;
use sweep::Gits;
use words::{NO_READER, NOT_IN_A_PROFILE, NOT_LISTED, NOT_ROOTS, UNFENCED, UNREAD};

/// How long a release waits on its manager, which may be waiting on Joel
/// to let it in, as `let-in` does.
const RELEASE_PATIENCE: u64 = 120_000;

/// The most links a path is followed through, as the kernel's own limit
/// is 40, so a loop of links ends.
const MOST_LINKS: usize = 40;

/// The fence's list's forms this reads; any other is refused as unread,
/// since what it hides may have moved. Version 2 is version 1 naming
/// the files it empties, so a daemon from before those refuses a list
/// naming them, rather than releasing with them whole: a version 1 list
/// naming them, which such a daemon would read, is refused here too, and
/// a version 2 list naming none is a list gone wrong.
const FENCE_VERSIONS: std::ops::RangeInclusive<u32> = 1..=2;

/// The version that names the files the list empties.
const NAMES_EMPTIED: u32 = 2;

/// The caches outside ~/.cache the tools a release runs write as they
/// fetch and publish, bound writable: npm's, which checks what it holds
/// against its integrity as it reads it, but never npx's packages, which
/// later runs start.
const TOOL_CACHES: [&str; 2] = [".npm/_cacache", ".npm/_logs"];

/// The caches cargo and gem unpack sources into, which later builds and
/// runs outside the fence use unchecked, so a release writes a throwaway
/// layer over them that goes when it ends (ISXEG8, 14 November), or,
/// where bubblewrap lays none, reads them as they are.
const LAYERED_CACHES: [&str; 3] = [".cargo/registry", ".cargo/git", ".gem"];

/// bubblewrap's arguments for the caches every command may write in
/// `home`, whatever tree it was asked from, a throwaway layer laid
/// over each layered one where `overlays`. Apart from the daemon, so
/// the guard over the rows the build refuses reads what is bound here
/// and not a list of names (own.rs's tests).
fn caches_of(home: &Path, overlays: bool) -> Vec<OsString> {
    let mut args = Vec::new();
    let cache = home.join(".cache");
    if is_folder(&cache) {
        bound(&mut args, "--bind", &cache);
        // Nix's fetcher cache says which store path each address
        // fetched to, and Joel's later unfenced runs trust it.
        let nix = cache.join("nix");
        if is_folder(&nix) {
            bound(&mut args, "--ro-bind", &nix);
        } else {
            args.extend(["--tmpfs".into(), nix.clone().into()]);
            args.extend(["--remount-ro".into(), nix.into()]);
        }
    }
    for written in TOOL_CACHES {
        let written = home.join(written);
        if is_folder(&written) {
            bound(&mut args, "--bind", &written);
        }
    }
    for layered in LAYERED_CACHES {
        let layered = home.join(layered);
        if overlays && is_folder(&layered) {
            args.extend(["--overlay-src".into(), layered.clone().into()]);
            args.extend(["--tmp-overlay".into(), layered.into()]);
        }
    }
    args
}

/// The agent fence's list of what it hides, as the harness publishes it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FenceList {
    version: u32,
    /// Paths from home, a folder's ending in `/`.
    home: Vec<String>,
    /// What a file in ~/.ssh may be named to be kept.
    ssh_kept: Vec<String>,
    /// npm's settings, from home.
    npmrc: Option<String>,
    /// Files emptied only where they hold a credential, such as
    /// Docker's settings, named from version 2 on.
    emptied: Option<Vec<emptied::Emptied>>,
}

/// A list's version alone, read before its shape, since a version this
/// daemon doesn't know may say its fields another way.
#[derive(Deserialize)]
struct Versioned {
    version: u32,
}

/// The fence's list, read and its patterns made.
struct Fence {
    home: Vec<String>,
    ssh_kept: Vec<Regex>,
    npmrc: Option<String>,
    emptied: Vec<emptied::Emptied>,
}

impl Fence {
    /// The list at `path`, or why an ask is refused: none where it isn't
    /// there, and unread where it can't be read, isn't a list, is of a
    /// version this doesn't know, isn't that version's form or a pattern
    /// won't make, the journal saying which.
    fn read(path: &Path) -> Result<Fence, &'static str> {
        let unread = |why: String| {
            eprintln!("<3>passwords: {} {why}", path.display());
            UNREAD
        };
        let text = std::fs::read_to_string(path).map_err(|why| {
            if why.kind() == std::io::ErrorKind::NotFound {
                return UNFENCED;
            }
            unread(format!("can't be read: {why}"))
        })?;
        let Versioned { version } = serde_json::from_str(&text)
            .map_err(|why| unread(format!("isn't a fence list: {why}")))?;
        if !FENCE_VERSIONS.contains(&version) {
            return Err(unread(format!(
                "is version {version}, not {} to {}",
                FENCE_VERSIONS.start(),
                FENCE_VERSIONS.end()
            )));
        }
        let list: FenceList = serde_json::from_str(&text)
            .map_err(|why| unread(format!("isn't version {version}'s form: {why}")))?;
        let emptied = match (list.version >= NAMES_EMPTIED, list.emptied) {
            (true, Some(emptied)) => emptied,
            (false, None) => Vec::new(),
            (true, None) => {
                return Err(unread(format!(
                    "names no emptied files at version {}",
                    list.version
                )));
            }
            (false, Some(_)) => {
                return Err(unread(format!(
                    "names emptied files at version {}, which a daemon from before them ignores",
                    list.version
                )));
            }
        };
        let ssh_kept = list
            .ssh_kept
            .iter()
            .map(|pattern| {
                Regex::new(pattern).map_err(|why| unread(format!("can't make {pattern}: {why}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Fence {
            home: list.home,
            ssh_kept,
            npmrc: list.npmrc,
            emptied,
        })
    }
}

/// What the daemon releases, and how.
pub struct Passwords {
    pub shared: Shared,
    /// The references that may be released.
    pub releases: Vec<String>,
    /// Each manager's name and the prefix its references start with.
    pub references: Vec<(String, String)>,
    pub bwrap: PathBuf,
    /// Where the session's lock is asked; none says it's never locked,
    /// as where the daemon runs with no logind, as in its tests.
    pub loginctl: Option<PathBuf>,
    /// The account's runtime folder and home, hidden from the command
    /// where they hold what it mustn't read.
    pub runtime: PathBuf,
    pub home: PathBuf,
    /// The folders a bare program's name is found in, in order, and the
    /// command's PATH, each used only where root alone chose where it
    /// comes to.
    pub profiles: Vec<PathBuf>,
    /// The agent fence's list of what it hides; none hides by nothing,
    /// so every ask is refused.
    pub hidden: Option<PathBuf>,
    /// The rows this machine hides of its own beside the list's.
    pub also_hidden: Vec<String>,
    /// Those of them the journal last said name nothing that is there.
    pub unhidden: Mutex<Vec<String>>,
    /// Whether bubblewrap can lay a throwaway layer over a folder.
    pub overlays: bool,
    /// What of each `.git` in an ask's tree later git runs read, by the
    /// ask, as it was before its command ran; none where the tree was too
    /// large to look through.
    pub seen: Mutex<HashMap<String, Option<Gits>>>,
}

impl Passwords {
    /// The manager that reads a reference, or why none does: it isn't
    /// listed, or it is and no manager reads references of its kind.
    fn manager_of(&self, item: &str) -> Result<&str, &'static str> {
        if !self.releases.iter().any(|listed| listed == item) {
            return Err(NOT_LISTED);
        }
        self.references
            .iter()
            .find(|(_, prefix)| item.starts_with(prefix.as_str()))
            .map(|(manager, _)| manager.as_str())
            .ok_or(NO_READER)
    }

    /// The program an ask's command names, resolved: a bare name the
    /// first profile holding it, where root alone chose every step to
    /// the file it comes to. An absolute path counts only where it comes
    /// to what some profile's entry of its name comes to, since a store
    /// path alone is no choice of root's: an agent can build a program,
    /// or add one to the store, itself. What it isn't, it says why.
    fn program(&self, named: &str) -> Result<PathBuf, &'static str> {
        let held = |name: &std::ffi::OsStr| {
            self.profiles
                .iter()
                .filter_map(|folder| chosen_by_root(&folder.join(name)))
                .filter(|program| program.is_file())
                .collect::<Vec<_>>()
        };
        if !named.contains('/') {
            return held(named.as_ref())
                .into_iter()
                .next()
                .ok_or(NOT_IN_A_PROFILE);
        }
        let program = chosen_by_root(Path::new(named)).ok_or(NOT_ROOTS)?;
        let name = Path::new(named).file_name().ok_or(NOT_ROOTS)?;
        if held(name).contains(&program) {
            Ok(program)
        } else {
            Err(NOT_IN_A_PROFILE)
        }
    }

    /// The fence's list as it stands now, or why an ask is refused: the
    /// list's own reasons, or a row of the machine's own that is no path.
    fn fence(&self) -> Result<Fence, String> {
        let fence = Fence::read(self.hidden.as_deref().ok_or(UNFENCED)?)?;
        own::rows(&self.also_hidden)?;
        Ok(fence)
    }

    /// bubblewrap's arguments for what the command may write: its tree,
    /// its repository's history, ~/.cache but Nix's, and the tools'
    /// caches beside it.
    fn writable(&self, tree: &Path) -> Vec<OsString> {
        let mut args = of_the_tree(tree);
        args.extend(caches_of(&self.home, self.overlays));
        args
    }

    /// What to tell the agent of the `.git`s its command made in its tree,
    /// once set aside, and of those set aside long ago, once removed.
    fn sweep(&self, ask: &Ask) -> Vec<String> {
        let before = self
            .seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&ask.id);
        // None where its command never started, so nothing was marked.
        let Some(before) = before else {
            return Vec::new();
        };
        sweep::sweep(Path::new(&ask.tree), &ask.id, before)
    }

    /// bubblewrap's arguments emptying all the fence's list names that is
    /// there, as `fence.ts` does: a file bound over with /dev/null, a
    /// folder with an empty one made read-only, and a link's target
    /// rather than the link, since bubblewrap won't mount on a link and
    /// the link would still lead to it. The machine's own rows are judged
    /// again first, against the tree the ask is made from, since what
    /// they come to may have changed since the ask was drawn.
    fn hiding(&self, fence: &Fence, tree: &Path) -> Result<Vec<OsString>, String> {
        let places = self.kept(tree)?;
        let mut args: Vec<OsString> = Vec::new();
        for listed in &fence.home {
            let (named, folder) = match listed.strip_suffix('/') {
                Some(named) => (named, true),
                None => (listed.as_str(), false),
            };
            let path = self.home.join(named);
            let Some(over) = real(&path) else { continue };
            if folder && is_folder(&over) {
                args.extend(["--tmpfs".into(), over.clone().into()]);
                args.extend(["--remount-ro".into(), over.into()]);
            } else if !folder && is_file(&over) {
                args.extend(["--ro-bind".into(), "/dev/null".into(), over.into()]);
            }
        }
        // One listing of ~/.ssh says both what's bound back in it and what
        // may be bound over there, so the two never differ.
        let ssh = self.ssh_kept(fence);
        args.extend(Self::ssh(ssh.as_ref()));
        args.extend(self.npmrc(fence));
        let laid = self.laid(fence, ssh.as_ref());
        args.extend(self.emptied(fence, &laid));
        // The machine's own rows come last, over all the list binds back.
        args.extend(self.hides(places, laid));
        Ok(args)
    }

    /// bubblewrap's arguments emptying each file the list empties, where
    /// it holds a credential the entry names or can't be read to tell. A
    /// link's target is emptied rather than the link.
    ///
    /// Each is bound over with settings saying nothing, `{}`, since
    /// Podman, the docker command here, refuses a file of no bytes. Where
    /// that file can't be written, /dev/null is bound instead, so a login
    /// is never left readable for want of it.
    ///
    /// A file a folder already made empty hides, one the list hides or
    /// ~/.ssh but for the files it binds back, is left alone: the folder
    /// hides it, and bubblewrap can't make a file to bind over inside it.
    /// ~/.ssh is made empty again after the list's folders, so only its
    /// own emptying says what it hides, the list naming it or not.
    fn emptied(&self, fence: &Fence, laid: &own::Laid) -> Vec<OsString> {
        let (hidden, ssh) = (&laid.folders, &laid.ssh);
        let mut args: Vec<OsString> = Vec::new();
        let mut empty: Option<Result<PathBuf, String>> = None;
        for listed in &fence.emptied {
            let Some(over) = real(&self.home.join(&listed.path)) else {
                continue;
            };
            if !is_file(&over)
                || hidden.iter().any(|folder| over.starts_with(folder))
                || ssh
                    .as_ref()
                    .is_some_and(|(ssh, kept)| over.starts_with(ssh) && !kept.contains(&over))
            {
                continue;
            }
            let holds = std::fs::read_to_string(&over)
                .map_or(true, |text| emptied::empties(&text, &listed.when));
            if holds {
                let written = empty.get_or_insert_with(|| {
                    self.written("emptied.json", "{}\n")
                        .map_err(|why| why.to_string())
                });
                let source: OsString = match written {
                    Ok(path) => path.clone().into(),
                    Err(why) => {
                        // Podman refuses /dev/null, so the journal says,
                        // for each file, why Docker then fails.
                        eprintln!(
                            "<4>passwords: emptying {} with /dev/null, unwritten: {why}",
                            over.display()
                        );
                        "/dev/null".into()
                    }
                };
                args.extend(["--ro-bind".into(), source, over.into()]);
            }
        }
        args
    }

    /// bubblewrap's arguments for ~/.ssh: emptied, with only the files
    /// the fence keeps bound back read-only, so no private key or TPM
    /// key's handle can be read.
    fn ssh(listed: Option<&(PathBuf, Vec<PathBuf>)>) -> Vec<OsString> {
        let Some((ssh, kept)) = listed else {
            return Vec::new();
        };
        let mut args: Vec<OsString> = vec!["--tmpfs".into(), ssh.clone().into()];
        for path in kept {
            args.extend(["--ro-bind".into(), path.clone().into(), path.clone().into()]);
        }
        args.extend(["--remount-ro".into(), ssh.clone().into()]);
        args
    }

    /// ~/.ssh where it's a folder itself, bubblewrap mounting on no link,
    /// and the files directly in it the fence keeps, each a file itself,
    /// in order: what `ssh` binds back, and all `emptied` may bind over
    /// inside it, listed once a release for both so the two never differ.
    fn ssh_kept(&self, fence: &Fence) -> Option<(PathBuf, Vec<PathBuf>)> {
        let ssh = self.home.join(".ssh");
        if !is_folder(&ssh) {
            return None;
        }
        let mut entries: Vec<String> = std::fs::read_dir(&ssh)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        entries.sort();
        let kept = entries
            .into_iter()
            .filter(|entry| fence.ssh_kept.iter().any(|kept| kept.is_match(entry)))
            .map(|entry| ssh.join(entry))
            .filter(|path| is_file(path))
            .collect();
        Some((ssh, kept))
    }

    /// Writes `kept` as `name` where only the account reads it, in the
    /// daemon's own folder in the runtime folder, whole or not at all, as
    /// npm's settings without their credentials are.
    fn written(&self, name: &str, kept: &str) -> std::io::Result<PathBuf> {
        use std::io::Write;
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        use std::sync::atomic::{AtomicU64, Ordering};
        // Releases run at once, so each writes under a name of its own and
        // none renames another's file away or binds it half written.
        static WRITES: AtomicU64 = AtomicU64::new(0);
        let folder = self.runtime.join("passwords");
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder)?;
        let copy = folder.join(name);
        let write = WRITES.fetch_add(1, Ordering::Relaxed);
        let writing = folder.join(format!("{name}.{}.{write}", std::process::id()));
        // A daemon stopped mid-write before may have left this name, under
        // a pid since given to this one.
        let _ = std::fs::remove_file(&writing);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&writing)?;
        let written = file
            .write_all(kept.as_bytes())
            .and_then(|()| file.sync_all())
            .and_then(|()| std::fs::rename(&writing, &copy));
        if let Err(why) = written {
            let _ = std::fs::remove_file(&writing);
            return Err(why);
        }
        Ok(copy)
    }

    /// The command's PATH: the profiles root alone chose, each where it
    /// comes to, so none can be repointed while the command runs.
    fn path(&self) -> Vec<PathBuf> {
        self.profiles
            .iter()
            .filter_map(|folder| chosen_by_root(folder))
            .filter(|folder| folder.is_dir())
            .collect()
    }
}

/// bubblewrap's arguments for what a command may write of the tree it
/// was asked from: the tree and its repository's history.
fn of_the_tree(tree: &Path) -> Vec<OsString> {
    let mut args = Vec::new();
    bound(&mut args, "--bind", tree);
    args.extend(history(tree));
    args
}

/// Adds to `steps` a path's parts still to take, the next one last.
fn stepped(steps: &mut Vec<OsString>, path: &Path) {
    for part in path.components().rev() {
        match part {
            Component::Normal(name) => steps.push(name.to_owned()),
            Component::ParentDir => steps.push(OsString::from("..")),
            Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
        }
    }
}

/// Adds bubblewrap's argument `how` binding a path where it is.
fn bound(args: &mut Vec<OsString>, how: &str, path: &Path) {
    args.extend([how.into(), path.into(), path.into()]);
}

/// Where a path really is, its links followed, or none where it isn't
/// there.
fn real(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

/// Whether a path is a folder itself, not a link to one.
fn is_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

/// Whether a path is a file itself, not a link to one.
fn is_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

/// Where a path comes to, followed one entry at a time, when only root
/// chose each step: every folder and link on the way is root's, and no
/// folder is writable by a group or anybody else unless it's sticky, as
/// /nix/store is. The store's own folders, and everything in a store
/// path, count too, since nothing changes them once they're built; in a
/// build's sandbox they show as nobody's. A step through a folder or a
/// link the account owns, as `~/.nix-profile` is, comes to nothing: an
/// agent could repoint it at a program it built, in the store too.
fn chosen_by_root(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let store = Path::new("/nix/store");
    // The steps still to take, the next one last.
    let mut steps: Vec<OsString> = Vec::new();
    stepped(&mut steps, path);
    let mut at = PathBuf::from("/");
    let mut links = 0;
    while let Some(step) = steps.pop() {
        if step == ".." {
            at.pop();
            continue;
        }
        let next = at.join(&step);
        let meta = std::fs::symlink_metadata(&next).ok()?;
        let fixed = next.starts_with(store) || store.starts_with(&next);
        if meta.file_type().is_symlink() {
            links += 1;
            if links > MOST_LINKS || (!fixed && meta.uid() != 0) {
                return None;
            }
            let target = std::fs::read_link(&next).ok()?;
            if target.is_absolute() {
                at = PathBuf::from("/");
            }
            stepped(&mut steps, &target);
            continue;
        }
        let sticky = meta.is_dir() && meta.mode() & 0o1000 != 0;
        let shared = meta.mode() & 0o022 != 0 && !sticky;
        if !fixed && (meta.uid() != 0 || shared) {
            return None;
        }
        at = next;
    }
    Some(at)
}

impl Releaser for Passwords {
    fn refused(&self, ask: &Ask) -> Option<String> {
        let manager = match self.manager_of(&ask.item) {
            Ok(manager) => manager,
            Err(why) => return Some(why.to_owned()),
        };
        // One whose manager can't be started is refused before a row
        // asks the person for a yes that could only fail.
        if let Some(stuck) = lock(&self.shared).stuck.get(manager) {
            return Some(stuck.to_session(manager));
        }
        // An ask whose command runs on the machine it was asked on
        // runs nothing here: it names no program of this machine's, and
        // no fence or tree of this machine's is its to be kept from.
        // Whether its reference is listed is all that's asked of it.
        if ask.sealed().is_some() {
            return None;
        }
        let named = ask.argv.first().map_or("", String::as_str);
        if let Err(why) = self.program(named) {
            return Some(why.to_owned());
        }
        if let Err(why) = self.fence() {
            return Some(why);
        }
        // An ask from another machine has no tree, and its command is
        // given nothing of the home to write.
        if ask.from.is_none()
            && let Err(why) = self.kept(Path::new(&ask.tree))
        {
            return Some(why);
        }
        None
    }

    /// The program as `program` resolves it, root's choice alone, so a
    /// standing yes covers the same file and never one a later profile or
    /// link would come to. None for an ask whose command runs on the
    /// machine it was asked on, whose program is that machine's.
    fn program(&self, ask: &Ask) -> Option<PathBuf> {
        if ask.sealed().is_some() {
            return None;
        }
        self.program(ask.argv.first()?).ok()
    }

    fn locked(&self) -> bool {
        self.loginctl.as_deref().is_some_and(engine::session_locked)
    }

    /// An ask from another machine runs in a folder made for it, with
    /// the home emptied whole (`command`).
    fn keeps_apart(&self) -> bool {
        true
    }

    /// A listed reference's value goes to the machine an ask was asked
    /// on, sealed to the session that asked, on the person's yes to a
    /// line naming that machine and the tree its command runs in there.
    fn seals(&self) -> bool {
        true
    }

    /// The value, asked of its manager as Joel's own ask, which has the
    /// manager ask him through its app where it must. A manager lost
    /// is said to the session as what it can do, on his row as what came
    /// of his yes, and to the journal as the machine's fault where it's one.
    fn read_value(&self, ask: &Ask) -> Result<Secret, Unread> {
        let manager = self
            .manager_of(&ask.item)
            .map_err(|why| Unread::from(why.to_owned()))?;
        let asked = asking(
            "release",
            &[("reference", json!(ask.item)), ("asked", json!(true))],
        );
        let mut answer =
            ask_of(&self.shared, manager, asked, RELEASE_PATIENCE).map_err(|(_, lost)| Unread {
                session: lost.to_session(manager),
                person: lost.on_his_row(manager),
                fault: lost.fault(),
            })?;
        match answer.remove("value") {
            Some(serde_json::Value::String(value)) => Ok(Secret::new(value)),
            _ => Err(Unread {
                fault: Some("its password manager answered with no value"),
                ..Unread::from(format!("{manager} gave no value"))
            }),
        }
    }

    /// Bubblewrap running the program, with the value as the variable the
    /// ask names and nothing else of the daemon's own.
    fn command(&self, ask: &Ask, value: &Secret) -> Result<Command, String> {
        let (named, rest) = ask.argv.split_first().ok_or("it names no program")?;
        let program = self.program(named)?;
        let fence = self.fence()?;
        let path = std::env::join_paths(self.path()).map_err(|why| why.to_string())?;
        // An ask from another machine was written by what reads that
        // machine's text, so its command gets nothing of this account's:
        // a folder made for it is its home and where it runs, and the
        // home itself is emptied whole (ISXEG8, 2 December).
        let apart = match &ask.from {
            Some(_) => Some(apart::made(&self.runtime, &ask.id).map_err(|why| why.to_string())?),
            None => None,
        };
        let mut command = Command::new(&self.bwrap);
        command
            .env_clear()
            .env("PATH", path)
            .env("HOME", apart.as_deref().unwrap_or(&self.home))
            .env(&ask.given, value.reveal());
        if let Some(lang) = std::env::var_os("LANG") {
            command.env("LANG", lang);
        }
        command.args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"]);
        let hidden = [
            PathBuf::from("/tmp"),
            PathBuf::from("/dev/shm"),
            self.runtime.clone(),
            match &apart {
                Some(_) => self.home.clone(),
                None => self.home.join(".pi/agent/sessions"),
            },
        ];
        for folder in hidden.iter().filter(|folder| folder.is_dir()) {
            command.arg("--tmpfs").arg(folder);
        }
        let runs_in = if let Some(folder) = &apart {
            // Its one folder comes after what's emptied, the runtime
            // folder it lies in among it, and nothing of the home is
            // bound back: no tree, no cache, no settings.
            let mut args = Vec::new();
            bound(&mut args, "--bind", folder);
            command.args(args);
            let rows = [fence.home.as_slice(), self.also_hidden.as_slice()].concat();
            command.args(apart::hiding_outside(&self.home, &rows));
            folder.clone()
        } else {
            // What it may write comes after what's emptied, so a tree in
            // /tmp is still its own, and what's hidden comes last, so no
            // tree or cache binds it back.
            let tree = Path::new(&ask.tree);
            command.args(self.writable(tree));
            command.args(self.hiding(&fence, tree)?);
            // Taken last, as the command is about to start, so what's
            // swept after is what it made.
            self.seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(ask.id.clone(), sweep::seen(tree));
            tree.to_owned()
        };
        command
            .arg("--chdir")
            .arg(runs_in)
            .args(["--unshare-pid", "--die-with-parent", "--new-session", "--"])
            .arg(program)
            .args(rest);
        Ok(command)
    }

    /// Sets aside each `.git` the command made in its tree, or one it
    /// changed the settings or hooks of, since it wrote the tree with no
    /// fence's eye on what git would later read there (ISXEG8, 14
    /// November). An ask from another machine had no tree: the folder
    /// made for it goes, with all its command left there.
    fn after(&self, ask: &Ask) -> Vec<String> {
        // An ask that ran on the machine it was asked on left nothing
        // here to remove or sweep.
        if ask.sealed().is_some() {
            return Vec::new();
        }
        if ask.from.is_some() {
            apart::removed(&self.runtime, &ask.id);
            return Vec::new();
        }
        self.sweep(ask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the store's that holds bash, as the tests' PATH has.
    fn stored_folder() -> PathBuf {
        std::env::var_os("PATH")
            .into_iter()
            .flat_map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
            .filter_map(|folder| std::fs::canonicalize(folder.join("bash")).ok())
            .find(|bash| bash.starts_with("/nix/store"))
            .and_then(|bash| bash.parent().map(Path::to_path_buf))
            .expect("no bash in the store on PATH")
    }

    #[test]
    fn a_folder_in_the_store_comes_to_itself_and_up_and_back_again() {
        let folder = stored_folder();
        assert_eq!(chosen_by_root(&folder), Some(folder.clone()));
        let name = folder.file_name().unwrap();
        assert_eq!(chosen_by_root(&folder.join("..").join(name)), Some(folder));
    }

    #[test]
    fn a_link_the_account_owns_comes_to_nothing_though_it_points_at_the_store() {
        let mine = std::env::temp_dir().join(format!("chosen-by-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&mine);
        std::fs::create_dir_all(&mine).unwrap();
        let link = mine.join("bin");
        std::os::unix::fs::symlink(stored_folder(), &link).unwrap();
        assert_eq!(chosen_by_root(&link), None);
        assert_eq!(chosen_by_root(&link.join("bash")), None);
        std::fs::remove_dir_all(&mine).unwrap();
    }

    #[test]
    fn a_relative_path_or_one_not_there_comes_to_nothing() {
        assert_eq!(chosen_by_root(Path::new("bin/bash")), None);
        assert_eq!(
            chosen_by_root(&stored_folder().join("no-such-program")),
            None
        );
    }
}
