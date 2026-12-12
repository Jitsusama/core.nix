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

/// The folder a sprout from a hold whose tree is `tree` begins in, as
/// `asked` names it from the tree or whole, or the tree where it names
/// none: each found as the disk has it, every link followed, so a link
/// within the tree can't lead out of it. One that isn't a folder, or
/// isn't the tree or within it, is refused.
pub(super) fn folder_within(tree: &Path, asked: Option<&Path>) -> Result<PathBuf, String> {
    let tree = fs::canonicalize(tree)
        .map_err(|error| format!("its hold's tree {} isn't there: {error}", tree.display()))?;
    let Some(asked) = asked else {
        return Ok(tree);
    };
    let named = tree.join(asked);
    let found = fs::canonicalize(&named)
        .map_err(|error| format!("{} isn't there: {error}", named.display()))?;
    if !found.is_dir() {
        return Err(format!("{} isn't a folder", found.display()));
    }
    if !found.starts_with(&tree) {
        return Err(format!(
            "{} isn't within its hold's tree, {}",
            found.display(),
            tree.display()
        ));
    }
    Ok(found)
}
