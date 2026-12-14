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
//! The guard's suite and this one read one list of the answer's fields
//! (../../../disk-guard/tests/guard/account_fields.txt), so a field
//! added there at any depth fails a case until it's decided here. The
//! list marks how each is told: this suite holds `ACCOUNT` to the
//! marks, and the guard's holds what its answer says to them.

use disk_guard::accounting::names_no_place;
use disk_guard::least::dated;
use serde_json::{Map, Value};

/// How one field of the answer is told.
pub(super) enum Told {
    /// A number, a yes or no, or nothing, as the answer says it: a size,
    /// a count or a time. Text said in its place is told as nothing, so
    /// no sentence passes under a size's name.
    Figure,
    /// A word the machine declared, the guard chose or the kernel gave,
    /// or nothing, as the answer says it. One holding a `/` is told as
    /// nothing: none of those words is a path, and a path that came to
    /// stand under a word's name would be. The rule is the guard's own
    /// (`names_no_place`), which its config check refuses a declared
    /// word by, so the two can't part. A list or an object is told by
    /// `Each` or `Fields` alone, so none passes whole.
    Word,
    /// A day written as `2026-12-09`, or nothing. A day is a key of a
    /// file a guard keeps, and the account's guard keeps its own where
    /// any of its programs may write: text in a day's place is told as
    /// nothing, so no sentence reaches a page under a day's name. The
    /// rule is the guard's own (`least::dated`), by which it reads the
    /// days it counts.
    Day,
    /// An object, by the fields named here and no other.
    Fields(&'static [(&'static str, Told)]),
    /// A list, each of its members told alike.
    Each(&'static Told),
    /// A list, as how many it holds.
    Count,
    /// As whether the answer says it at all, and so as no where it
    /// leaves the field out, says nothing, says no, says no words or
    /// lists none.
    Whether,
}

use Told::{Count, Day, Each, Fields, Figure, Whether, Word};

/// One kind of Btrfs chunk.
const CHUNKS: Told = Fields(&[
    ("chunks_bytes", Figure),
    ("stored_bytes", Figure),
    ("empty_bytes", Figure),
]);

/// A class: its name and who makes it and what for are the machine's
/// own declared words. Its roots are paths, and each folder counted
/// apart is told by its sizes, largest first as the answer has them,
/// without its name. What a class or a folder keeps that nothing reads
/// is a size as the others are, and is told where the answer says it:
/// a count from before a guard read it says none, and neither does the
/// record.
const CLASS: Told = Fields(&[
    ("name", Word),
    ("own_bytes", Figure),
    ("shared_bytes", Figure),
    ("kept_unread_bytes", Figure),
    ("made_by", Word),
    ("for", Word),
    (
        "items",
        Each(&Fields(&[
            ("own_bytes", Figure),
            ("shared_bytes", Figure),
            ("kept_unread_bytes", Figure),
        ])),
    ),
]);

/// A day's writing, each drive by the kernel's name for it.
const WRITTEN: Told = Fields(&[
    ("day", Day),
    ("swapped_out_bytes", Figure),
    (
        "disks",
        Each(&Fields(&[
            ("name", Word),
            ("written_bytes", Figure),
            ("discarded_bytes", Figure),
            ("used_percent", Figure),
            ("written_in_life_bytes", Figure),
            ("hours_on", Figure),
        ])),
    ),
]);

/// What keeps the store: a kind by its declared name, a root no kind
/// names, which is a link's path, by what it keeps alone, and an owner
/// of such roots, which is a quest's id or a folder's path, by its
/// shape and whether it has ended. Where the store is goes untold,
/// and what of the quests went unread, sentences that name a config
/// or a folder, is told as whether any did.
const STORE: Told = Fields(&[
    ("at", Figure),
    ("paths", Figure),
    ("bytes", Figure),
    (
        "kinds",
        Each(&Fields(&[
            ("name", Word),
            ("roots", Figure),
            ("alone_bytes", Figure),
            ("shared_bytes", Figure),
            ("made_by", Word),
            ("for", Word),
        ])),
    ),
    (
        "other_roots",
        Each(&Fields(&[
            ("roots", Figure),
            ("alone_bytes", Figure),
            ("shared_bytes", Figure),
        ])),
    ),
    ("more_roots", Figure),
    ("more_alone_bytes", Figure),
    (
        "owners",
        Each(&Fields(&[
            ("shape", Word),
            ("roots", Figure),
            ("alone_bytes", Figure),
            ("shared_bytes", Figure),
            ("ended", Word),
        ])),
    ),
    ("quests_unread", Whether),
    ("trees_unread", Whether),
    ("unrooted_paths", Figure),
    ("unrooted_bytes", Figure),
    ("shared_bytes", Figure),
    ("keeps_outputs", Figure),
]);

/// One thing held to a budget: what it is on and its class, and for a
/// folder past what each of its class may hold, not which folder.
const BUDGET: Told = Fields(&[
    ("on", Word),
    ("class", Word),
    ("bytes", Figure),
    ("budget_bytes", Figure),
    ("over_bytes", Figure),
    ("last_within", Day),
    ("days_past_since", Figure),
    ("days_past", Figure),
    ("past_each_day_since", Day),
    ("oldest_day_kept", Day),
]);

/// The account as a record tells it. The disk's own path goes untold,
/// since the record's key says where it's mounted, and so does the
/// command's schema word: a record is known by its kind, and two of its
/// fields are of another type than that schema's. A count's notes are
/// sentences that name folders, so they're told as how many there are,
/// and why the budgets weren't read opens with the config's path, so
/// it's told as whether they weren't, as is why a night's word of a
/// disk short of room in no chunk wasn't, which opens with its file's:
/// the command says each in full.
pub(super) const ACCOUNT: Told = Fields(&[
    ("size_bytes", Figure),
    ("free_bytes", Figure),
    ("used_bytes", Figure),
    ("lines", Each(&Fields(&[("name", Word), ("bytes", Figure)]))),
    (
        "btrfs",
        Fields(&[
            ("devices_bytes", Figure),
            ("unallocated_bytes", Figure),
            ("data", CHUNKS),
            ("metadata", CHUNKS),
            ("system", CHUNKS),
        ]),
    ),
    ("divided_bytes", Figure),
    ("classes", Each(&CLASS)),
    ("counted_at", Figure),
    ("count_notes", Count),
    ("shared_between_classes_bytes", Figure),
    ("kept_unread_bytes", Figure),
    ("uncounted_bytes", Figure),
    (
        "swap_files",
        Each(&Fields(&[("bytes", Figure), ("used_bytes", Figure)])),
    ),
    (
        "swap_peaks",
        Each(&Fields(&[
            ("day", Day),
            ("used_bytes", Figure),
            ("on_disk_bytes", Figure),
            ("programs_bytes", Figure),
        ])),
    ),
    ("written", Each(&WRITTEN)),
    ("store", STORE),
    ("budgets", Each(&BUDGET)),
    ("budgets_unread", Whether),
    ("quests_unread_long", Whether),
    ("holders_measured_at", Figure),
    ("holders_owed_since", Figure),
    (
        "chunks_short",
        Fields(&[
            ("ended_at", Figure),
            ("unallocated_bytes", Figure),
            ("floor_bytes", Figure),
            ("unread", Whether),
        ]),
    ),
]);

/// What a record tells of `answer`, told as `how` says. What the answer
/// says in another shape than `how` names is told as nothing.
pub(super) fn told(answer: &Value, how: &Told) -> Value {
    match (how, answer) {
        (Figure, Value::Number(_) | Value::Bool(_)) => answer.clone(),
        (Word, Value::String(word)) if names_no_place(word) => answer.clone(),
        (Day, Value::String(day)) if dated(day) => answer.clone(),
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
        (Whether, Value::Null | Value::Bool(false)) => false.into(),
        (Whether, Value::String(why)) => (!why.is_empty()).into(),
        (Whether, Value::Array(whys)) => (!whys.is_empty()).into(),
        (Whether, _) => true.into(),
        (Figure | Word | Day | Fields(_) | Each(_) | Count, _) => Value::Null,
    }
}
