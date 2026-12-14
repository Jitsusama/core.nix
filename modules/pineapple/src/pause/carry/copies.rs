//! The two scripts a machine that takes a run is given for a stop a
//! reader here heard: one to hold its copy and one to drop it. Each
//! is a file of its own (`copies/keep.sh`, `copies/drop.sh`), so that
//! it is linted and read as the shell it is, and says there what it
//! does and why; each run's own words go ahead of it as assignments.
//! Each goes whole, its comments with it, as the script that stops
//! a machine's agents does, in the one word `sh -c` is given: about
//! two thousand characters ahead of a record for a copy held and a
//! thousand for one dropped, where the strings these took the place
//! of ran to a few hundred. So a record within that much of the
//! longest word a machine passes is refused where it was not, and
//! its stop held back as one too long is.

use serde_json::{Value, json};

use super::super::file_of;
use super::super::reach::BEGUN;
use super::super::words::assigned;

/// What a machine runs to hold a copy, after the assignments
/// [`script`] writes for each run.
const KEEP: &str = include_str!("copies/keep.sh");

/// What a machine runs to drop a copy, after the assignments
/// [`taken_away`] writes for each run.
const DROP: &str = include_str!("copies/drop.sh");

/// The script a machine runs to hold the stop `record` under `name`,
/// given it from the machine `from`, which the copy names in
/// `carried_from`, in the `realm` the run is asked in: what `keep.sh`
/// reads of this run, each as one word for sh, and then the script,
/// which says what it does with each. `name` is one a record is
/// kept under, of letters, digits, dots and dashes, as the one
/// caller gives it: a word for sh keeps it from being read as more
/// than a name, and not from being a path, which one holding a
/// slash would be there.
#[must_use]
pub fn script(name: &str, record: &Value, from: &str, realm: Option<&str>) -> String {
    let mut copy = record.clone();
    copy["carried_from"] = json!(from);
    let place = realm.map_or_else(String::new, |realm| format!(".{}", file_of(realm)));
    let named = [
        ("begun", BEGUN.to_owned()),
        ("name", name.to_owned()),
        ("place", place),
        ("record", copy.to_string()),
    ];
    assigned(&named, KEEP)
}

/// The script a machine runs to drop the stop it was given under
/// `name`: what `drop.sh` reads of this run, each as one word for sh,
/// and then the script, which drops only a copy that names where it
/// was carried from. `name` is as [`script`] takes it.
#[must_use]
pub fn taken_away(name: &str) -> String {
    let named = [("begun", BEGUN.to_owned()), ("name", name.to_owned())];
    assigned(&named, DROP)
}
