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
//!   run before it merges, which tests main keeps out, and how a
//!   merge gate is asked.
//! - the list of the person's side, where a line main added names a
//!   path the head moves (`pull/his_side/added.rs`): a read may be
//!   owed for it that the yes was said without. Any other move of
//!   that list lets no yes go, since it makes no read owed.
//! - what a gate of mycelium's crate is made of ([`GATES`]), for a
//!   head that moves a path under the crate's folders and for no
//!   other: such a head merges on main's copy of those gates, and
//!   no other head holds a pass of theirs.
//!
//! A move under `tests/rules/` alone lets no yes go. A held figure
//! moves with every fold, so a stop there would let go nearly every
//! kept yes; main's own run says a red there after the merge, and
//! one revert cures it. Nor does a script at the top of
//! `harness/scripts/` the list doesn't name, which a weighing that
//! stands within one ask stops for (`ready/harness/met.rs`). Nor
//! does merge-net's own source, though a newer `ready` may refuse
//! what an older one passed: it moves many times a day, and a stop
//! there would let go nearly every kept yes too.

use std::path::Path;

use crate::ready::harness::{self, met};
use crate::ready::plainly;
use crate::ready::pull::his_side;

/// The list of merge-net's own that says what a head must run.
const MUST_RUN: &str = "tools/merge-net/must-run.txt";

/// The list of merge-net's own that says which files are the
/// person's side.
const HIS_SIDE: &str = "tools/merge-net/his-side.txt";

/// The folder of the tests main keeps out, an entry a file.
const KEPT_OUT: &str = "tools/merge-net/quarantine/";

/// How the name of a file that says how a merge gate is asked
/// opens, at the top of the folder a harness reads its settings
/// from.
const GATE: &str = ".pi/merge-gate";

/// The folders of mycelium's crate: a head that moves a path under
/// either merges on the crate's own gates and holds their passes.
const CRATE: [&str; 2] = ["mycelium/", "modules/mycelium/"];

/// What those gates are made of, as the tree keeps it and main's
/// copy judges: the script that judges a head's counts and the
/// rule it reads them by, the writers' gate and its parts, and the
/// checks changed-checks leaves to the writers' gate. A head that
/// adds a script to a gate adds it here.
const GATES: [&str; 8] = [
    "mycelium/scripts/merge-gate.sh",
    "mycelium/nix/counts.sh",
    "mycelium/scripts/writers-gate.sh",
    "mycelium/scripts/writers-gate-address.sh",
    "mycelium/scripts/writers-gate-watched.sh",
    "mycelium/scripts/writers-gate-held.sh",
    "mycelium/scripts/writers-gate-left.sh",
    "tools/merge-net/left-to-the-gate.txt",
];

/// The first of `since`, what main moved, that a gate of mycelium's
/// crate is made of, where `files`, a head's change, moves a path
/// under the crate's folders: nothing for any other head.
fn gate<'a>(since: &'a [String], files: &[String]) -> Option<&'a String> {
    let judged = |file: &String| CRATE.iter().any(|folder| file.starts_with(*folder));
    let asked = files.iter().any(judged);
    since
        .iter()
        .find(|file| asked && GATES.contains(&file.as_str()))
}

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
    if file == MUST_RUN {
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
    let own = since.iter().find_map(|file| Some((file, listed(file)?)));
    if let Some((file, what)) = own {
        return Some(format!("main has since moved {}, {what}", plainly(file)));
    }
    if since.iter().any(|file| file == HIS_SIDE) {
        match his_side::added::names(repo, (at, is), files) {
            Ok(None) => {}
            Ok(Some(file)) => {
                return Some(format!(
                    "main has since added a line to {HIS_SIDE} that names {}, which the \
                     head moves",
                    plainly(&file)
                ));
            }
            Err(unread) => {
                return Some(format!(
                    "what main has since added to {HIS_SIDE} wasn't read: {}",
                    plainly(&unread)
                ));
            }
        }
    }
    if let Some(file) = gate(since, files) {
        return Some(format!(
            "main has since moved {}, which a gate of the crate under mycelium/ is made of",
            plainly(file)
        ));
    }
    if since.is_empty() {
        return None;
    }
    let found = match met::by_list(repo, (at, is), since) {
        Ok(found) => found?,
        Err(unread) => {
            return Some(format!(
                "whether main has since moved a file the harness's gate judges by wasn't \
                 read: {}",
                plainly(&unread)
            ));
        }
    };
    if let met::Met::Judge(file) = &found {
        return Some(format!(
            "main has since moved {}, which the harness's gate judges by",
            plainly(file)
        ));
    }
    harness::asked_of(files).map(|_| found.said())
}
