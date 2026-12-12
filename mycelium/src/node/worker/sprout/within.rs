//! Where a lane sprouted below its asker's hold begins on this
//! machine: a folder within that hold's tree, or no repository where
//! its ask says the word for none.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Whether `asked` is the word that asks for no repository
/// ([`crate::sprout::NONE`]), in any case and nothing more, where the
/// hold's tree `tree` holds nothing so named. A folder so named there,
/// a link or a file, is meant before the word, as the person's own
/// sprout means one, and is judged as any folder named
/// ([`folder_within`]); so is a path that only ends in the word, and
/// the word where what the tree holds by that name can't be told.
pub(super) fn asks_none(tree: &Path, asked: Option<&Path>) -> bool {
    let word = asked.and_then(Path::to_str);
    word.is_some_and(|word| word.eq_ignore_ascii_case(crate::sprout::NONE))
        && asked.is_some_and(|word| {
            fs::symlink_metadata(tree.join(word))
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        })
}

/// Why no lane begins where a sprout below its asker's hold asked
/// ([`folder_within`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outside {
    /// The asking hold's own tree can't be found, so no folder is
    /// within it and none named would be.
    Tree(String),
    /// What the ask names is no folder within that tree.
    Named(String),
}

impl Outside {
    /// The refusal `hold` is answered in a node of `realm`. A folder
    /// named wrongly ends on the call that works from where its asker
    /// stands, a sprout of its words alone after two dashes, which
    /// begins in the tree itself; a tree that is gone ends by saying
    /// that no call from there begins a lane, since that one would
    /// find it gone too, and who to tell.
    pub(super) fn said_to(self, hold: &str, realm: &str) -> String {
        match self {
            Self::Tree(why) => format!(
                "{why}, so {hold} sprouts nothing there: no call from here begins a lane while \
                 that tree is gone: tell your orchestrator, as a finding"
            ),
            Self::Named(why) => format!(
                "{why}, so {hold} sprouts nothing there: a lane begins in a folder within its \
                 asker's tree, named with --in, or in that tree itself, with `mycelium --realm \
                 {realm} sprout -- WORDS`"
            ),
        }
    }
}

/// The folder a sprout from a hold whose tree is `tree` begins in, as
/// `asked` names it from the tree or whole, or the tree where it names
/// none: each found as the disk has it, every link followed, so a link
/// within the tree can't lead out of it. One that isn't a folder, or
/// isn't the tree or within it, is refused.
pub(super) fn folder_within(tree: &Path, asked: Option<&Path>) -> Result<PathBuf, Outside> {
    let tree = fs::canonicalize(tree).map_err(|error| {
        Outside::Tree(format!(
            "its hold's tree {} isn't there: {error}",
            tree.display()
        ))
    })?;
    let Some(asked) = asked else {
        return Ok(tree);
    };
    let named = tree.join(asked);
    let found = fs::canonicalize(&named)
        .map_err(|error| Outside::Named(format!("{} isn't there: {error}", named.display())))?;
    if !found.is_dir() {
        return Err(Outside::Named(format!(
            "{} isn't a folder",
            found.display()
        )));
    }
    if !found.starts_with(&tree) {
        return Err(Outside::Named(format!(
            "{} isn't within its hold's tree, {}",
            found.display(),
            tree.display()
        )));
    }
    Ok(found)
}
