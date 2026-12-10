//! The tree a hold's runs are cut, as its node says it beside the hold.
//!
//! A start that carries a zone, on a machine that cuts trees, goes
//! within words that cut a tree of a name its node made and enter it
//! before each run of its command. Those words went to the holder
//! alone, and a hold's record keeps its command and the folder its
//! launcher began in, so nothing said which tree its session ran in:
//! after a boot it was begun again where its launcher stood, and pi
//! asked, of a terminal nobody was at, whether to fork it there. So
//! the node says the tree's name and its zone beside the hold,
//! `<id>.tree`, before the holder starts, and reads them back into
//! the line it keeps of that hold past a boot.
//!
//! The node alone writes and reads the file, so no holder's build
//! matters to it, and a holder never takes it away. It goes when the
//! hold is ended by an ask ([`super::end`]), and one left beside no
//! record, as by a holder whose program ended by itself, goes at a
//! later tree said ([`say_tree`]). An id is made anew for each start
//! ([`super::new_id`]), so one left says no other hold's tree.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::open_small;

/// The tree the runs of a hold are cut, as its node gave it to the
/// program that cuts one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    /// The tree's name, which the node made for the hold's first
    /// start or kept from the hold its session stood in before.
    pub name: String,
    /// The zone checked out in it, a path within its checkout.
    pub zone: PathBuf,
}

/// The most bytes read of what is said of a tree: a name and a zone
/// of plain parts, with room to spare.
const TREE_MOST: u64 = 8 << 10;

/// How long a tree said beside no record is left where it lies: far
/// longer than a holder is given to hold, since a tree is said before
/// its holder starts and its record comes only once that holds.
const UNHELD_SPARED: Duration = Duration::from_secs(600);

/// The file the node writes for the hold `id` in `dir` before its
/// holder starts, naming the tree its runs are cut ([`say_tree`]).
#[must_use]
pub fn tree(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.tree"))
}

/// Says the runs of the hold `id` in `dir` are cut `cut`, for
/// [`tree_of`] to read back for as long as it is held: over nothing,
/// through no link, its owner's alone to read and write whatever the
/// node's mask. One that can't be written whole is taken away, so a
/// part of it never names a tree. The folder is made first where it
/// isn't there, as a watch of it makes it ([`super::watch`]), since
/// a tree is said before any holder writes there. Each tree said
/// first takes away any other left beside no record for ten minutes
/// or more.
///
/// What it gives: the node knows which tree a hold's session runs
/// in from before its holder starts, by its own word and no
/// session's.
///
/// # Errors
///
/// When its file can't be written, so nothing says which tree it is.
pub fn say_tree(dir: &Path, id: &str, cut: &Tree) -> io::Result<()> {
    use rustix::fs::{Mode, OFlags};
    use std::io::Write as _;
    use std::os::unix::fs::DirBuilderExt as _;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    forget_gone(dir, id);
    let said = serde_json::to_vec(cut)?;
    let file = tree(dir, id);
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let own = Mode::RUSR | Mode::WUSR;
    let made = rustix::fs::open(&file, flags, own)
        .and_then(|made| rustix::fs::fchmod(&made, own).map(|()| made))?;
    let written = fs::File::from(made).write_all(&said);
    if written.is_err() {
        let _ = fs::remove_file(&file);
    }
    written
}

/// Takes away what [`say_tree`] said of the hold `id` in `dir`, as
/// where its holder never held.
pub fn unsay_tree(dir: &Path, id: &str) {
    let _ = fs::remove_file(tree(dir, id));
}

/// The tree the node said the runs of the hold `id` in `dir` are cut
/// ([`say_tree`]); none where it said none, as of a hold cut no tree
/// or one held before nodes said it, or where what lies there is no
/// plain file of at most [`TREE_MOST`] bytes that reads as one.
#[must_use]
pub fn tree_of(dir: &Path, id: &str) -> Option<Tree> {
    use std::io::Read as _;
    let file = open_small(&tree(dir, id)).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut said = String::new();
    file.take(TREE_MOST).read_to_string(&mut said).ok()?;
    serde_json::from_str(said.trim()).ok()
}

/// Takes away each tree said in `dir` of a hold whose record has
/// gone and that was said [`UNHELD_SPARED`] ago or longer, but that
/// of `id`, the hold being said. A younger one may be of a start
/// whose holder has yet to write its record, and one whose record
/// or age can't be looked at is left, as it may stand.
fn forget_gone(dir: &Path, id: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let own = tree(dir, id);
    let old = |said: &Path| {
        let written = fs::symlink_metadata(said).and_then(|about| about.modified());
        written
            .ok()
            .and_then(|at| at.elapsed().ok())
            .is_some_and(|age| age >= UNHELD_SPARED)
    };
    for said in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        let left = said != own
            && said.extension().is_some_and(|kind| kind == "tree")
            && matches!(said.with_extension("json").try_exists(), Ok(false))
            && old(&said);
        if left {
            let _ = fs::remove_file(&said);
        }
    }
}
