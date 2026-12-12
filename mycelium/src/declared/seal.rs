//! Whether a file is sealed: whether no account but those trusted to
//! declare it can change what its path names. The path's walk, which
//! waits on a disk, hands each entry it passes to its judge, which
//! doesn't.

use std::fs;
use std::path::{Path, PathBuf};

use super::STORE;

/// How many links a path may pass through before it is taken as a loop,
/// as Linux counts them.
const HOPS: usize = 40;

/// One entry a path's walk passed that is asked who may change it.
struct Step {
    /// The entry.
    entry: PathBuf,
    /// The account it belongs to.
    uid: u32,
    /// Its mode.
    mode: u32,
    /// Whether it is a link, whose own mode is never used.
    link: bool,
    /// Whether it is a folder, which may be sticky.
    folder: bool,
}

impl Step {
    /// `entry`, as `said` describes it.
    fn of(entry: &Path, said: &fs::Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;

        Self {
            entry: entry.to_owned(),
            uid: said.uid(),
            mode: said.mode(),
            link: said.file_type().is_symlink(),
            folder: said.is_dir(),
        }
    }

    /// Whether it lets others than its owner write it, whoever is
    /// trusted: a sticky folder doesn't, where nobody else may move
    /// what isn't theirs.
    fn open(&self) -> bool {
        let sticky = self.folder && self.mode & 0o1000 != 0;
        !self.link && self.mode & 0o022 != 0 && !sticky
    }

    /// Whether it belongs to one of `declarers` and lets no other
    /// write it.
    fn trusted(&self, declarers: &[u32]) -> Result<(), String> {
        if !declarers.contains(&self.uid) {
            return Err(format!(
                "{} belongs to account {}, which isn't trusted to declare it",
                self.entry.display(),
                self.uid
            ));
        }
        if self.open() {
            return Err(format!(
                "{} may be written by others than its owner",
                self.entry.display()
            ));
        }
        Ok(())
    }
}

/// Walks the path `file` names as given, link by link, handing `judged`
/// each entry on the way down from the root that is asked who may
/// change it, and ending where it refuses one. Within the Nix store
/// nothing changes, so nothing there is asked.
fn walked(file: &Path, mut judged: impl FnMut(Step) -> Result<(), String>) -> Result<(), String> {
    let given = std::path::absolute(file).map_err(|error| format!("it isn't there: {error}"))?;
    let mut at = PathBuf::from("/");
    let root = fs::symlink_metadata(&at).map_err(|error| error.to_string())?;
    judged(Step::of(&at, &root))?;
    let mut ahead = parts(&given);
    let mut hops = 0;
    while let Some(part) = ahead.pop() {
        if part == ".." {
            at.pop();
            continue;
        }
        let next = at.join(&part);
        let said = fs::symlink_metadata(&next)
            .map_err(|error| format!("{} can't be looked at: {error}", next.display()))?;
        if !(next.starts_with(STORE) && next != Path::new(STORE)) {
            judged(Step::of(&next, &said))?;
        }
        if said.file_type().is_symlink() {
            hops += 1;
            if hops > HOPS {
                return Err(format!("it passes through more than {HOPS} links"));
            }
            let target = fs::read_link(&next)
                .map_err(|error| format!("{} can't be read: {error}", next.display()))?;
            if target.is_absolute() {
                at = PathBuf::from("/");
            }
            ahead.extend(parts(&target));
        } else {
            at = next;
        }
    }
    Ok(())
}

/// Whether no account but `declarers` can change what `file` names. The
/// path is walked as given, link by link, since a link is only as sealed as
/// what holds it: one an agent may repoint seals nothing, even where it
/// points into the store. Each folder on the way down from the root and
/// each link passed through belongs to one of them and lets no other
/// write, but for a sticky folder, where nobody else may move what isn't
/// theirs. Within the Nix store nothing changes, so nothing there is asked.
/// The walk ends at the first entry that isn't theirs so, and looks at
/// nothing past it.
pub(crate) fn sealed(file: &Path, declarers: &[u32]) -> Result<(), String> {
    walked(file, |step| step.trusted(declarers))
}

/// The names `path` walks through, last first, so the next is popped.
fn parts(path: &Path) -> Vec<std::ffi::OsString> {
    use std::path::Component;

    path.components()
        .rev()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_owned()),
            Component::ParentDir => Some("..".into()),
            Component::RootDir | Component::CurDir | Component::Prefix(_) => None,
        })
        .collect()
}

/// Whether `entry`, as `said` describes it, belongs to one of `declarers`
/// and lets no other write it. A link's own mode is never used, so only
/// its owner is asked.
pub(crate) fn trusted(entry: &Path, said: &fs::Metadata, declarers: &[u32]) -> Result<(), String> {
    Step::of(entry, said).trusted(declarers)
}
