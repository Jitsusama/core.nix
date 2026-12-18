//! The quests in a folder of them, as each README's frontmatter says,
//! read whole between its two fences or not at all: what the guard
//! clears by, and what an account says an owner has ended by. A quest
//! that says nothing may be going and may list any tree, so the guard
//! clears nothing as nobody's or idle while one won't read.

use super::QUEST_ID;
use std::collections::HashSet;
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
            fields(frontmatter).any(|(field, value)| field == name && values.contains(&value))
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
/// quests that isn't there holds none, unless a quest is `known` to
/// have been made in it, as `readmes` tells them apart.
#[must_use]
pub fn standing(quests: &Path, known: bool) -> Stood {
    stood(quests, readmes(quests, known).0)
}

/// Why a folder of quests that isn't there lists none where a quest
/// was made in it, with what to do: its line asks for a hand, and
/// no quest's README reading again ends it.
const LOST: &str = "it isn't there, where a hypha was made once: mount what holds it, or make \
                    it again, empty, where its hyphae are gone for good";

/// The tree to clear by that `tree`, an entry a README lists, names,
/// if it names one: where it leads, which lies strictly inside one of
/// `roots`, the folders walked for builds as they are spelled and as
/// they resolve, and holds none of them. A README is text a session
/// wrote, and a build is a spent tree's by lying under it: an entry
/// left empty, the root, a home folder or a link to one would make
/// every build beneath it its quest's, and a tree whose owner ended
/// is walked whole. It is judged by where it leads and not as it is
/// spelled, which is how a build's checkout is named: a home reached
/// through a link has its roots resolve and its READMEs spell the
/// link, and held to its spelling every tree of such a home was
/// refused. One that won't say where it leads, as a link that loops
/// or a folder on its way that won't search, may lead anywhere, and
/// is no tree to clear by.
#[must_use]
pub fn cut_under(tree: &Path, roots: &[PathBuf]) -> Option<PathBuf> {
    let led = leads(tree, roots)?.ok()?;
    inside(&led, roots).then_some(led)
}

/// The tree that `tree`, one a session works in, keeps builds by, if
/// it names one: as `cut_under` holds it, but one that won't say
/// where it leads keeps as it is spelled, where that lies inside a
/// root. Refused, it kept nothing, and stood no more between its
/// builds and a finished quest's listing above it: a filesystem in
/// trouble then spent what a session was building.
#[must_use]
pub fn kept_under(tree: &Path, roots: &[PathBuf]) -> Option<PathBuf> {
    let led = leads(tree, roots)?.unwrap_or_else(|_| tree.to_owned());
    inside(&led, roots).then_some(led)
}

/// Whether `led` lies strictly inside one of `roots` and holds none.
fn inside(led: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| led.starts_with(root))
        && !roots.iter().any(|root| root.starts_with(led))
}

/// Where `tree` leads, or why it won't say: none where it is no entry
/// to ask the disk of. The disk is asked only of a whole path under
/// one of `roots` as written: a README is text a session wrote, and
/// resolved wherever it pointed, one entry under a mount that hangs
/// stopped the guard's step at every look. A tree that is gone holds
/// no build to take, and leads where what is left of its way does:
/// held to its spelling, each tree removed from a home reached
/// through a link was refused, and said as one to mend.
fn leads(tree: &Path, roots: &[PathBuf]) -> Option<io::Result<PathBuf>> {
    use std::path::Component;
    let named = |part: Component| matches!(part, Component::RootDir | Component::Normal(_));
    let fenced = roots.iter().any(|root| tree.starts_with(root));
    if !tree.is_absolute() || !tree.components().all(named) || !fenced {
        return None;
    }
    let mut there = tree;
    loop {
        match fs::canonicalize(there) {
            Ok(led) if there == tree => return Some(Ok(led)),
            Ok(led) => return Some(Ok(led.join(tree.strip_prefix(there).ok()?))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => there = there.parent()?,
            Err(error) => return Some(Err(error)),
        }
    }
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
    /// Whether the folder was there to list.
    listed: bool,
}

impl Quests {
    /// The quests in the folder `quests`, where a quest is `known`
    /// to have been made or isn't, as `readmes` takes it.
    #[must_use]
    pub fn read(quests: &Path, known: bool) -> Quests {
        let (folder, listed) = readmes(quests, known);
        Quests {
            listed,
            ..Quests::of(quests, folder)
        }
    }

    /// Whether the folder was there to list.
    #[must_use]
    pub fn listed(&self) -> bool {
        self.listed
    }

    /// Whether the folder listed a quest, read or not, which a guard
    /// notes: one a quest was made in that isn't there later was
    /// lost. One that listed none says nothing of the kind: noted,
    /// a folder made ahead and taken away again on an account that
    /// never had a quest waited on a hand, by a line that said a
    /// quest was made there once.
    #[must_use]
    pub fn held_a_quest(&self) -> bool {
        self.listed && !(self.read.is_empty() && self.unread.is_empty())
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

    /// Whether a session lives on a quest that says nothing, by the
    /// quests `live` says are lived on, or by none where the
    /// sessions' records wouldn't list, which rules no quest out. A
    /// quest's folder is named by its id; what else is unread is a
    /// folder of quests, any of whose quests a session may live on.
    pub(super) fn unsaid_to(&self, live: Option<&HashSet<String>>) -> bool {
        self.unread.iter().any(|unread| {
            let name = unread.at.file_name().and_then(|name| name.to_str());
            match (live, name.filter(|name| QUEST_ID.is_match(name))) {
                (None, _) => true,
                (Some(live), Some(id)) => live.contains(id),
                (Some(live), None) => !live.is_empty(),
            }
        })
    }

    /// Why each quest that said nothing did. While any is named, no
    /// tree is cleared as nobody's or as an idle quest's.
    #[must_use]
    pub fn unread(&self) -> &[Unread] {
        &self.unread
    }
}

/// What a README's `frontmatter` says of how its quest stands, each
/// field's name and its value: a line that opens `status:`, `updated:`
/// or `priority:` and holds one word after it, with nothing but spaces
/// and tabs around the word. Read a line at a time and by no pattern:
/// a guard reads every quest's frontmatter at each look for an owner
/// that has ended, a minute apart, and a pattern run over 2,653 of
/// them was most of what that reading cost.
pub(super) fn fields(frontmatter: &str) -> impl Iterator<Item = (&str, &str)> {
    const NAMES: [&str; 3] = ["status", "updated", "priority"];
    // The vertical tab is a space to the pattern this was, and none
    // to `is_ascii_whitespace`.
    let spaces = |byte: u8| byte.is_ascii_whitespace() || byte == 0x0b;
    frontmatter.split('\n').filter_map(move |line| {
        let (name, value) = line.split_once(':')?;
        let value = value.trim_matches([' ', '\t']);
        let word = !value.is_empty() && !value.bytes().any(spaces);
        (NAMES.contains(&name) && word).then_some((name, value))
    })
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

/// The quests in a folder of them, and whether it was there to list.
/// A folder of quests that isn't there holds none, and a link to one
/// that is gone, or a folder past such a link (`parks::there`), is
/// there and won't list: what it held may be going.
/// So may what one held that isn't there where a quest is `known` to
/// have been made in it, as a volume that didn't mount or a folder
/// taken away leaves it: there it was lost, not never made. Whether
/// its parent stands says neither: the harness makes the path whole
/// with an account's first quest, so an account that never had one
/// has no parent either, and a volume mounts over a folder that
/// stays.
fn readmes(quests: &Path, known: bool) -> (Folder, bool) {
    let folder = match fs::read_dir(quests) {
        Ok(entries) => {
            let entries = entries.map(|entry| entry.map(|entry| (entry.file_name(), entry.path())));
            return (among(entries), true);
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound && !crate::parks::there(quests) => {
            Folder {
                unlisted: known.then(|| io::Error::other(LOST)),
                ..Folder::default()
            }
        }
        Err(error) => Folder {
            unlisted: Some(error),
            ..Folder::default()
        },
    };
    (folder, false)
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
