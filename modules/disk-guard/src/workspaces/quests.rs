//! The quests in a folder of them, as each README's frontmatter says,
//! read whole between its two fences or not at all: what the guard
//! clears by, and what an account says an owner has ended by. A quest
//! that says nothing may be going and may list any tree, so the guard
//! clears nothing as nobody's or idle while one won't read.

use super::{FIELD, QUEST_ID};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What a quest's README says of it.
pub struct Standing {
    /// Whether the quest is over: concluded or retired.
    pub over: bool,
    /// Whether it is parked, on the bench or for someday.
    pub parked: bool,
    /// The trees it lists.
    pub trees: Vec<PathBuf>,
}

impl Standing {
    /// What a README's `frontmatter` says.
    fn of(frontmatter: &str) -> Standing {
        let says = |name: &str, values: &[&str]| {
            FIELD
                .captures_iter(frontmatter)
                .any(|field| &field[1] == name && values.contains(&&field[2]))
        };
        Standing {
            over: says("status", &["concluded", "retired"]),
            parked: says("priority", &["bench", "someday"]),
            trees: listed(frontmatter),
        }
    }
}

/// Why a quest's README says nothing of it, or a folder of quests
/// lists none.
#[derive(Clone, Debug)]
pub struct Unread {
    /// The quest's folder, or the folder of quests that wouldn't
    /// list: what a guard dates it by from one look to the next.
    pub at: PathBuf,
    /// Why, opened by the path that wouldn't read.
    pub why: String,
    /// When what wouldn't read was last written, in the wall clock's
    /// seconds: since when at the latest its quest has said nothing.
    /// None where nothing dates it.
    pub since: Option<f64>,
}

/// A quest as its README read: its id, and what its README says of
/// it, or why it says nothing.
pub struct Quest {
    pub id: String,
    pub said: Result<Standing, Unread>,
}

/// A folder of quests as an account reads it.
pub struct Stood {
    /// Each quest that listed, with what its README says of it, or
    /// why it says nothing where its README won't read as one, whole
    /// between its two fences.
    pub quests: Vec<Quest>,
    /// Why the folder, or an entry of it, couldn't be listed, where
    /// it is there and couldn't: the quests in it may be going and
    /// may list any tree, so those that did list end no owner.
    pub unlisted: Option<Unread>,
}

/// The quests of the folder `quests`: what says whether the owner of
/// a store's roots has ended (`crate::cli::store`). A folder of
/// quests that isn't there holds none, unless its parent is gone too
/// where the harness has `worked`, as `readmes` tells them apart.
#[must_use]
pub fn standing(quests: &Path, worked: bool) -> Stood {
    stood(quests, readmes(quests, worked))
}

/// Whether the harness has worked on this machine, by a folder of a
/// broker's `records` or of `sessions` being there: what a quest
/// could keep. An account that never ran it has neither, and its
/// folder of quests was never made rather than lost.
#[must_use]
pub fn worked(records: Option<&Path>, sessions: Option<&Path>) -> bool {
    let there = |folder: &Path| fs::symlink_metadata(folder).is_ok();
    records.is_some_and(there) || sessions.is_some_and(there)
}

/// Whether `tree`, an entry a README lists, is one to clear by: it
/// lies strictly inside one of `roots`, the folders walked for
/// builds as they resolve, and holds none of them, as it is spelled
/// and as it leads where it is there. A README is text a session
/// wrote, and a build is a spent tree's by lying under it: an entry
/// left empty, the root, a home folder or a link to one would make
/// every build beneath it its quest's, and a tree whose owner ended
/// is walked whole.
#[must_use]
pub fn cut_under(tree: &Path, roots: &[PathBuf]) -> bool {
    use std::path::Component;
    let named = |part: Component| matches!(part, Component::RootDir | Component::Normal(_));
    let within = |tree: &Path| {
        roots.iter().any(|root| tree.starts_with(root))
            && !roots.iter().any(|root| root.starts_with(tree))
    };
    // A tree that is gone leads nowhere, and holds no build to take.
    let leads = || fs::canonicalize(tree).map_or(true, |led| within(&led));
    tree.components().all(named) && within(tree) && leads()
}

/// What `standing` says of the folder at `path` as it listed.
fn stood(path: &Path, folder: Folder) -> Stood {
    Stood {
        quests: folder.quests,
        unlisted: folder.unlisted.map(|error| unlisted(path, &error)),
    }
}

/// Why the folder of quests at `path` lists none, by the `error` it
/// or an entry of it gave, dated as a quest is.
fn unlisted(path: &Path, error: &io::Error) -> Unread {
    Unread {
        at: path.to_owned(),
        why: format!("{}: {error}", crate::quoted(path)),
        since: written(path),
    }
}

/// The quests of a folder as the guard clears by them: those whose
/// READMEs read whole, and why each other said nothing. One cut
/// short as it was written, read as far as it went, would list fewer
/// trees than its quest has, and one over would end trees its last
/// lines keep; so each is unread, and held to be going.
#[derive(Default)]
pub struct Quests {
    /// Each quest that read, by its id.
    pub(super) read: Vec<(String, Standing)>,
    /// Why each quest that said nothing did, and why the folder or an
    /// entry of it wouldn't list where one wouldn't.
    pub(super) unread: Vec<Unread>,
}

impl Quests {
    /// The quests in the folder `quests`, on a machine the harness
    /// has `worked` on or hasn't, as `readmes` takes it.
    #[must_use]
    pub fn read(quests: &Path, worked: bool) -> Quests {
        Quests::of(quests, readmes(quests, worked))
    }

    /// What `read` says of the folder at `path` as it listed.
    fn of(path: &Path, folder: Folder) -> Quests {
        let mut found = Quests::default();
        for quest in folder.quests {
            match quest.said {
                Ok(standing) => found.read.push((quest.id, standing)),
                Err(unread) => found.unread.push(unread),
            }
        }
        if let Some(error) = folder.unlisted {
            found.unread.push(unlisted(path, &error));
        }
        found
    }

    /// Why each quest that said nothing did. While any is named, no
    /// tree is cleared as nobody's or as an idle quest's.
    #[must_use]
    pub fn unread(&self) -> &[Unread] {
        &self.unread
    }
}

/// The trees a README's frontmatter lists.
pub(super) fn listed(frontmatter: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut listing = false;
    for line in frontmatter.lines() {
        if !line.starts_with(' ') {
            listing = line.trim_end() == "trees:";
        } else if listing && let Some(path) = line.trim_start().strip_prefix("- path:") {
            found.push(PathBuf::from(path.trim()));
        }
    }
    found
}

/// The frontmatter of a README's `text`, whole between its two
/// fences, or why it has none, as words to follow its path. One of no
/// lines says nothing of its quest, and what follows it is a body,
/// which says nothing of its quest either: only the frontmatter is
/// held to being text, so a byte no text has, far down a body a
/// session pasted a tool's output into, leaves its quest read.
pub(super) fn whole(text: &[u8]) -> Result<&str, &'static str> {
    let Some(rest) = text.strip_prefix(b"---\n") else {
        return Err(" opens with no frontmatter");
    };
    if rest == b"---" || rest.starts_with(b"---\n") {
        return Err(" has a frontmatter of no lines");
    }
    let Some(closes) = rest.windows(4).position(|fence| fence == b"\n---") else {
        return Err(" has a frontmatter that never closes");
    };
    std::str::from_utf8(&rest[..closes]).map_err(|_| " has a frontmatter that isn't text")
}

/// What the README of the quest whose folder is `quest` says, or why
/// it says nothing.
fn said(quest: &Path) -> Result<Standing, Unread> {
    let path = quest.join("README.md");
    let unread = |why: &dyn std::fmt::Display| Unread {
        at: quest.to_owned(),
        why: format!("{}{why}", crate::quoted(&path)),
        since: written(&path).or_else(|| written(quest)),
    };
    let text = fs::read(&path).map_err(|error| unread(&format_args!(": {error}")))?;
    whole(&text).map(Standing::of).map_err(|why| unread(&why))
}

/// When the file or folder at `path` was last written, by the wall
/// clock's seconds, a link to nothing by when it was made. None where
/// it won't say, as one that isn't there doesn't: its quest is then
/// dated by its folder, or by nothing.
fn written(path: &Path) -> Option<f64> {
    let dated = fs::metadata(path).or_else(|_| fs::symlink_metadata(path));
    let written = dated.ok()?.modified().ok()?;
    let since = written.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(since.as_secs_f64())
}

/// A folder of quests as it listed.
#[derive(Default)]
struct Folder {
    /// Each quest, with what its README says.
    quests: Vec<Quest>,
    /// Why the folder, or the first entry of it that wouldn't,
    /// couldn't be listed, where it is there and couldn't.
    unlisted: Option<io::Error>,
}

/// The quests in a folder of them. A folder of quests that isn't
/// there holds none, and a link to one that is gone is there and
/// won't list: what it held may be going. So may what one held whose
/// parent is gone too on a machine the harness has `worked` on, as a
/// volume that didn't mount leaves it: the harness makes the folder
/// with its first quest, so there it was lost, not never made.
fn readmes(quests: &Path, worked: bool) -> Folder {
    let lost = || {
        let parent = quests.parent().filter(|_| worked);
        parent.is_some_and(|parent| fs::symlink_metadata(parent).is_err())
    };
    match fs::read_dir(quests) {
        Ok(entries) => {
            among(entries.map(|entry| entry.map(|entry| (entry.file_name(), entry.path()))))
        }
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && fs::symlink_metadata(quests).is_err() =>
        {
            let unlisted = lost().then(|| io::Error::other("its parent isn't there"));
            Folder {
                unlisted,
                ..Folder::default()
            }
        }
        Err(error) => Folder {
            unlisted: Some(error),
            ..Folder::default()
        },
    }
}

/// The quests among a folder's `entries`, each its name and its path.
/// Only a folder, or a link to one, is a quest: a file named as one is
/// none. A quest whose folder or README can't be read is kept by its
/// id with why, since whoever asks decides what a quest that said
/// nothing means.
fn among(entries: impl Iterator<Item = io::Result<(OsString, PathBuf)>>) -> Folder {
    let mut found = Folder::default();
    for entry in entries {
        let (name, path) = match entry {
            Ok(entry) => entry,
            Err(error) => {
                found.unlisted.get_or_insert(error);
                continue;
            }
        };
        let Some(id) = name.to_str().filter(|name| QUEST_ID.is_match(name)) else {
            continue;
        };
        // Asked through the entry, a quest's folder may be a link to
        // one, and a link to nothing is a quest that can't be read.
        let said = match fs::metadata(&path) {
            Ok(entry) if entry.is_dir() => said(&path),
            Ok(_) => continue,
            Err(error) => Err(Unread {
                at: path.clone(),
                why: format!("{}: {error}", crate::quoted(&path)),
                since: written(&path),
            }),
        };
        let id = id.to_owned();
        found.quests.push(Quest { id, said });
    }
    found
}

#[cfg(test)]
mod tests;
