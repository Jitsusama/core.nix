//! The quests in a folder of them, as each README's frontmatter says:
//! what the guard clears by, read as far as a README goes, and what an
//! account says an owner has ended by, read whole or not at all.

use super::{FIELD, QUEST_ID};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// What a quest's README says of it: whether the quest is over, and
/// the trees it lists.
pub type Standing = (bool, Vec<PathBuf>);

/// A quest as an account reads it: its id, and what its README says
/// of it, or why it says nothing, which names the path that wouldn't
/// read.
pub struct Quest {
    pub id: String,
    pub said: Result<Standing, String>,
}

/// Each quest with whether it's over and the trees its README lists,
/// or why it says neither where its README won't read as one, whole
/// between its two fences: what says whether the owner of a store's
/// roots has ended (`crate::cli::store`). A folder of quests that
/// isn't there holds none.
///
/// # Errors
///
/// Why the folder, or an entry of it, couldn't be listed, where it is
/// there and couldn't: the quests in it may be going and may list any
/// tree.
pub fn standing(quests: &Path) -> io::Result<Vec<Quest>> {
    stood(readmes(quests))
}

/// What `standing` says of a folder as it listed.
fn stood(folder: Folder) -> io::Result<Vec<Quest>> {
    if let Some(error) = folder.unlisted {
        return Err(error);
    }
    let said = |readme: Readme| match (readme.frontmatter, readme.whole) {
        (Err(why), _) => Err(why),
        (Ok(_), Some(whole)) => Ok((ended(&whole), listed(&whole))),
        // One cut short as it was written says nothing yet: read as
        // far as it goes, a going quest would list fewer trees than
        // it has.
        (Ok(_), None) => Err(format!(
            "{} has a frontmatter that never closes",
            crate::quoted(&readme.path)
        )),
    };
    let quests = folder.quests.into_iter();
    Ok(quests
        .map(|(id, readme)| Quest {
            id,
            said: said(readme),
        })
        .collect())
}

/// Each quest, by its id, with its README's frontmatter and whether it's
/// over: concluded or retired. One whose README won't read as one is
/// left out, so nothing of it is taken and no tree waits on it. What
/// the guard clears by takes a frontmatter with no closing fence as
/// far as it goes, and a folder by what of it listed: held to the
/// whole, a going quest caught mid-write would keep none of its trees.
pub(super) fn frontmatters(quests: &Path) -> Vec<(String, String, bool)> {
    as_far_as_each_goes(readmes(quests))
}

/// What `frontmatters` says of a folder as it listed.
fn as_far_as_each_goes(folder: Folder) -> Vec<(String, String, bool)> {
    folder
        .quests
        .into_iter()
        .filter_map(|(id, readme)| {
            let frontmatter = readme.frontmatter.ok()?;
            let over = ended(&frontmatter);
            Some((id, frontmatter, over))
        })
        .collect()
}

/// Each concluded or retired quest, by its id, with its README's
/// frontmatter. A README that can't be read is no quest's.
pub fn finished(quests: &Path) -> Vec<(String, String)> {
    frontmatters(quests)
        .into_iter()
        .filter(|(_, _, over)| *over)
        .map(|(id, frontmatter, _)| (id, frontmatter))
        .collect()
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

/// Whether a README's frontmatter says its quest is concluded or
/// retired.
fn ended(frontmatter: &str) -> bool {
    FIELD
        .captures_iter(frontmatter)
        .any(|field| &field[1] == "status" && matches!(&field[2], "concluded" | "retired"))
}

/// A quest's README as it read.
struct Readme {
    /// Where it is, or where the quest's folder is where that
    /// wouldn't read.
    path: PathBuf,
    /// Its frontmatter as far as it goes, which is what the guard
    /// clears by, or why it has none: its path, quoted, and what
    /// reading it said.
    frontmatter: Result<String, String>,
    /// Its frontmatter between its two fences, which is what an
    /// account reads, and none where the second never comes.
    whole: Option<String>,
}

impl Readme {
    /// One that says nothing, for `why`.
    fn unread(path: PathBuf, why: &dyn std::fmt::Display) -> Readme {
        let frontmatter = Err(format!("{}{why}", crate::quoted(&path)));
        Readme {
            path,
            frontmatter,
            whole: None,
        }
    }

    /// The README of the quest whose folder is `quest`.
    fn of(quest: &Path) -> Readme {
        let path = quest.join("README.md");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => return Readme::unread(path, &format_args!(": {error}")),
        };
        let Some(rest) = text.strip_prefix("---\n") else {
            return Readme::unread(path, &" opens with no frontmatter");
        };
        let closed = rest.split_once("\n---").map(|(frontmatter, _)| frontmatter);
        // A frontmatter of no lines closes where it opens, and its
        // body says nothing of the quest. Only an account takes it
        // so: what the guard clears by goes on past that fence as far
        // as the next, as it does where none closes, since the trees
        // a going quest lists there are kept by being read.
        let empty = rest == "---" || rest.starts_with("---\n");
        let whole = if empty { Some("") } else { closed };
        Readme {
            path,
            frontmatter: Ok(closed.unwrap_or(rest).to_owned()),
            whole: whole.map(str::to_owned),
        }
    }
}

/// A folder of quests as it listed.
#[derive(Default)]
struct Folder {
    /// Each quest, by its id, with its README.
    quests: Vec<(String, Readme)>,
    /// Why the folder, or the first entry of it that wouldn't,
    /// couldn't be listed, where it is there and couldn't.
    unlisted: Option<io::Error>,
}

/// The quests in a folder of them. A folder of quests that isn't
/// there holds none, and a link to one that is gone is there and
/// won't list: what it held may be going.
fn readmes(quests: &Path) -> Folder {
    match fs::read_dir(quests) {
        Ok(entries) => {
            among(entries.map(|entry| entry.map(|entry| (entry.file_name(), entry.path()))))
        }
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && fs::symlink_metadata(quests).is_err() =>
        {
            Folder::default()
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
        let readme = match fs::metadata(&path) {
            Ok(entry) if entry.is_dir() => Readme::of(&path),
            Ok(_) => continue,
            Err(error) => Readme::unread(path, &format_args!(": {error}")),
        };
        found.quests.push((id.to_owned(), readme));
    }
    found
}

#[cfg(test)]
mod tests;
