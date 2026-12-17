//! The judges a yes kept past a move of main is let go for.
//!
//! A yes GitHub holds stands where main has since moved no path of
//! the head's but pages (`still.rs`), and main's other moves were
//! asked nothing. Some of them judge. A pass made before main moved
//! a judge was made by another judge than the one its head lands
//! under, and the harness's list of what its gate reads of main
//! says a landing that changes one voids the passes made before it
//! (`harness/scripts/judged-by-main.txt`). So a kept yes is let go,
//! and its head weighed, where main has since moved:
//!
//! - a path that list names, read from main's copy as every reader
//!   of it reads it (`ready/harness/met.rs`), whatever the head
//!   moves. Where the list can't say, main keeping none, one that
//!   names no path or one with a line that names no file, a head
//!   that moves a path under `harness/` is let go where the list
//!   may hide a judge among main's moves. A head that moves none
//!   holds no pass of that gate for a judge to void.
//! - one of merge-net's own lists ([`listed`]): what a head must
//!   run before it merges, which files are the person's side, which
//!   tests main keeps out, and how a merge gate is asked.
//!
//! A move under `tests/rules/` alone lets no yes go. A held figure
//! moves with every fold, so a stop there would let go nearly every
//! kept yes; main's own run says a red there after the merge, and
//! one revert cures it. Nor does a script at the top of
//! `harness/scripts/` the list doesn't name, which a weighing that
//! stands within one ask stops for (`ready/harness/met.rs`).

use std::path::Path;

use crate::ready::harness::{self, met};
use crate::ready::plainly;

/// The lists of merge-net's own that say what a head must run and
/// which files are the person's side.
const LISTS: [&str; 2] = [
    "tools/merge-net/must-run.txt",
    "tools/merge-net/his-side.txt",
];

/// The folder of the tests main keeps out, an entry a file.
const KEPT_OUT: &str = "tools/merge-net/quarantine/";

/// How the name of a file that says how a merge gate is asked
/// opens, at the top of the folder a harness reads its settings
/// from.
const GATE: &str = ".pi/merge-gate";

/// What `file` is, where it is one of merge-net's own lists a head
/// is judged by: nothing where it is none.
fn listed(file: &str) -> Option<&'static str> {
    let json = Path::new(file)
        .extension()
        .is_some_and(|kind| kind == "json");
    let entry = |folder: &str| {
        file.strip_prefix(folder)
            .is_some_and(|name| json && !name.contains('/'))
    };
    if LISTS.contains(&file) {
        Some("a list merge-net judges a head by")
    } else if entry(KEPT_OUT) {
        Some("an entry of the tests main keeps out")
    } else if entry(GATE) {
        Some("which says how a merge gate is asked")
    } else {
        None
    }
}

/// Why the yes of a head that moves `files` isn't kept past the
/// move of origin's main from `at` to `is` in the repository at
/// `repo`, which moved `since`: main moved a judge. Nothing where
/// it moved none this can name. A list of judges that can't be
/// read is a why too, since it may hide one.
pub(super) fn moved(
    repo: &Path,
    (at, is): (&str, &str),
    since: &[String],
    files: &[String],
) -> Option<String> {
    if !at.is_empty() {
        return None;
    }
    let own = since.iter().find_map(|file| Some((file, listed(file)?)));
    if let Some((file, what)) = own {
        return Some(format!("main has since moved {}, {what}", plainly(file)));
    }
    if since.is_empty() {
        return None;
    }
    let met = match met::by_list(repo, (at, is), since) {
        Ok(met) => met?,
        Err(unread) => {
            return Some(format!(
                "whether main has since moved a file the harness's gate judges by wasn't \
                 read: {}",
                plainly(&unread)
            ));
        }
    };
    match met {
        met::Met::Judge(file) => Some(format!(
            "main has since moved {}, which the harness's gate judges by",
            plainly(&file)
        )),
        other => harness::asked_of(files).map(|_| other.said()),
    }
}
