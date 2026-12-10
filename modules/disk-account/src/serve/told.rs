//! What of the guard's account a record tells: its sizes, its days and
//! the words the machine's config or the guard itself chose, and no
//! path and no folder's name. The command is run by an account that
//! could list those folders itself. A record is read by whoever may
//! open the socket and by any page a feed hands it to, and a folder
//! beneath a home is named after the work in it.
//!
//! So a record is built from the answer field by field, by name, rather
//! than by taking out what is known to name a place: a field the guard
//! adds to its answer reaches no reader here until `ACCOUNT` names it.

use serde_json::{Map, Value};

/// How one field of the answer is told.
pub(super) enum Told {
    /// As the answer says it, where that's a number, a word or nothing.
    /// A list or an object is told by `Each` or `Fields` alone, so none
    /// passes whole with whatever it holds.
    Said,
    /// An object, by the fields named here and no other.
    Fields(&'static [(&'static str, Told)]),
    /// A list, each of its members told alike.
    Each(&'static Told),
    /// A list, as how many it holds.
    Count,
    /// As whether the answer says it at all, and so as no where it
    /// leaves the field out.
    Whether,
}

use Told::{Count, Each, Fields, Said, Whether};

/// One kind of Btrfs chunk.
const CHUNKS: Told = Fields(&[
    ("chunks_bytes", Said),
    ("stored_bytes", Said),
    ("empty_bytes", Said),
]);

/// A class: its name and who makes it and what for are the machine's
/// own declared words. Its roots are paths, and each folder counted
/// apart is told by its sizes, largest first as the answer has them,
/// without its name.
const CLASS: Told = Fields(&[
    ("name", Said),
    ("own_bytes", Said),
    ("shared_bytes", Said),
    ("made_by", Said),
    ("for", Said),
    (
        "items",
        Each(&Fields(&[("own_bytes", Said), ("shared_bytes", Said)])),
    ),
]);

/// A day's writing, each drive by the kernel's name for it.
const DAY: Told = Fields(&[
    ("day", Said),
    ("swapped_out_bytes", Said),
    (
        "disks",
        Each(&Fields(&[
            ("name", Said),
            ("written_bytes", Said),
            ("discarded_bytes", Said),
            ("used_percent", Said),
            ("written_in_life_bytes", Said),
            ("hours_on", Said),
        ])),
    ),
]);

/// What keeps the store: a kind by its declared name, and a root no
/// kind names, which is a link's path, by what it keeps alone. Where
/// the store is goes untold.
const STORE: Told = Fields(&[
    ("at", Said),
    ("paths", Said),
    ("bytes", Said),
    (
        "kinds",
        Each(&Fields(&[
            ("name", Said),
            ("roots", Said),
            ("alone_bytes", Said),
            ("shared_bytes", Said),
            ("made_by", Said),
            ("for", Said),
        ])),
    ),
    (
        "other_roots",
        Each(&Fields(&[
            ("roots", Said),
            ("alone_bytes", Said),
            ("shared_bytes", Said),
        ])),
    ),
    ("more_roots", Said),
    ("more_alone_bytes", Said),
    ("unrooted_paths", Said),
    ("unrooted_bytes", Said),
    ("shared_bytes", Said),
    ("keeps_outputs", Said),
]);

/// One thing held to a budget: what it is on and its class, and for a
/// folder past what each of its class may hold, not which folder.
const BUDGET: Told = Fields(&[
    ("on", Said),
    ("class", Said),
    ("bytes", Said),
    ("budget_bytes", Said),
    ("over_bytes", Said),
    ("last_within", Said),
    ("days_past_since", Said),
    ("days_past", Said),
    ("past_each_day_since", Said),
    ("oldest_day_kept", Said),
]);

/// The account as a record tells it. The disk's own path goes untold,
/// since the record's key says where it's mounted. A count's notes are
/// sentences that name folders, so they're told as how many there are,
/// and why the budgets weren't read opens with the config's path, so
/// it's told as whether they weren't: the command says each in full.
pub(super) const ACCOUNT: Told = Fields(&[
    ("schema", Said),
    ("size_bytes", Said),
    ("free_bytes", Said),
    ("used_bytes", Said),
    ("lines", Each(&Fields(&[("name", Said), ("bytes", Said)]))),
    (
        "btrfs",
        Fields(&[
            ("devices_bytes", Said),
            ("unallocated_bytes", Said),
            ("data", CHUNKS),
            ("metadata", CHUNKS),
            ("system", CHUNKS),
        ]),
    ),
    ("divided_bytes", Said),
    ("classes", Each(&CLASS)),
    ("counted_at", Said),
    ("count_notes", Count),
    ("shared_between_classes_bytes", Said),
    ("uncounted_bytes", Said),
    (
        "swap_files",
        Each(&Fields(&[("bytes", Said), ("used_bytes", Said)])),
    ),
    (
        "swap_peaks",
        Each(&Fields(&[
            ("day", Said),
            ("used_bytes", Said),
            ("on_disk_bytes", Said),
            ("programs_bytes", Said),
        ])),
    ),
    ("written", Each(&DAY)),
    ("store", STORE),
    ("budgets", Each(&BUDGET)),
    ("budgets_unread", Whether),
]);

/// What a record tells of `answer`, told as `how` says. What the answer
/// says in another shape than `how` names is told as nothing.
pub(super) fn told(answer: &Value, how: &Told) -> Value {
    match (how, answer) {
        (Said, Value::Array(_) | Value::Object(_)) => Value::Null,
        (Said, said) => said.clone(),
        (Fields(named), Value::Object(fields)) => {
            let mut tells = Map::new();
            for (name, how) in *named {
                let said = match (fields.get(*name), how) {
                    (Some(said), _) => told(said, how),
                    (None, Whether) => Value::Bool(false),
                    (None, _) => continue,
                };
                tells.insert((*name).to_owned(), said);
            }
            Value::Object(tells)
        }
        (Each(how), Value::Array(members)) => {
            members.iter().map(|member| told(member, how)).collect()
        }
        (Count, Value::Array(members)) => members.len().into(),
        (Whether, said) => (!said.is_null()).into(),
        (Fields(_) | Each(_) | Count, _) => Value::Null,
    }
}
