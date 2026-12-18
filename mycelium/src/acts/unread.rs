//! The rows of a machine's declared acts as its node reads them: the
//! acts, and each row left out for a cause the node says. A row whose
//! seconds apart are in no shape, or that holds a key no row does, is
//! no act. Read past, the first would run held by nothing, and so
//! would the second wherever its key was `apart_s` misspelt: an act
//! run unheld is worse than an act not run. So too a row whose
//! seconds since the person's line (`typed_within_s`) are in no
//! shape, which would run for an asker the person never wrote to,
//! and one whose most runs for such a line (`most_a_line`) are in
//! no shape or stand with no such seconds, which would run as often
//! as it is asked.
//!
//! An act that is only missing says nothing of why, so the cause is
//! kept beside the acts and said twice. On the node's log, for
//! whoever declared the row: once for what the row holds, again when
//! that changes and again where it was read in between, and not at
//! each read, since a node reads its declaration at every ask and
//! one row's fault would fill its log for as long as cells ask any
//! act there. And to whoever asks that act, in place of «declares no
//! act named», which is false of a name the machine declares. An
//! ask for a name it doesn't declare is told these rows' names too,
//! apart from the acts it may ask (`refused.rs`).
//!
//! A row left out for any other cause, as one whose `runs` are no
//! list of words, has nothing said of it here: its asker is told the
//! machine declares no act of that name, as before.
//!
//! Since a key no row holds makes its row no act, a new key reaches
//! rows in two steps: first the nodes that read it, and only once
//! every node that reads a machine's rows runs such a build, the rows
//! that say it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;

use super::{Act, TELLS, apart, most_a_line, named, typed_within};

/// The keys a row may hold, each one an [`Act`] reads.
const KEYS: [&str; 9] = [
    "runs",
    "does",
    "apart_s",
    "hyphae",
    "takes",
    "hands",
    "typed_within_s",
    "most_a_line",
    "beside",
];

/// [`KEYS`] as a line says them, each as JSON says it, so what a
/// row is read by and what a refusal and the log say it may hold
/// are one list.
fn keys_said() -> String {
    let quoted: Vec<String> = KEYS.iter().map(|key| format!("\"{key}\"")).collect();
    quoted
        .split_last()
        .map_or_else(String::new, |(last, rest)| {
            format!("{} and {last}", rest.join(", "))
        })
}

/// The one key of a machine's declaration this reads, beside all a
/// [`crate::declared::Declared`] holds, which it leaves unread.
#[derive(Deserialize)]
struct Said {
    #[serde(default)]
    acts: BTreeMap<String, Row>,
}

/// One row as the file says it, taken by the crate's one reader of a
/// heard word: a row that can't be read at all is null, which is no
/// act's row, and costs the rows beside it nothing.
#[derive(Deserialize)]
#[serde(transparent)]
struct Row {
    #[serde(deserialize_with = "crate::heard::word")]
    said: serde_json::Value,
}

/// Why a row is left out, where that is a cause the node says.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Cause {
    /// It holds this key, which no row does: the first such as they
    /// sort, as JSON says it, cut as [`apart::cut`] cuts.
    Key(String),
    /// Its `apart_s` holds this, which is no whole number of seconds
    /// from one to the most 32 bits hold ([`apart::unread`]).
    Apart(String),
    /// Its `typed_within_s` holds this, which is no such number
    /// either ([`typed_within::unread`]).
    Within(String),
    /// Its `most_a_line` holds this, which is no such number
    /// either ([`most_a_line::unread`]).
    Most(String),
    /// It says `most_a_line` and no `typed_within_s`
    /// ([`most_a_line::unlined`]).
    Unlined,
}

impl Cause {
    /// Why `row` is left out, where it is for a key no row holds or
    /// for its seconds apart or since the person's line, the key said
    /// before the seconds where it is for both, those apart before
    /// those since a line, and those before the most runs a line
    /// lets, its shape before its lack of such seconds: a row with
    /// such a key is no act's row at all.
    fn of(row: &serde_json::Value) -> Option<Self> {
        let stray = row
            .as_object()
            .and_then(|row| row.keys().filter(|key| !KEYS.contains(&key.as_str())).min());
        if let Some(key) = stray {
            let said = serde_json::Value::from(key.as_str()).to_string();
            return Some(Self::Key(apart::cut(said)));
        }
        let apart = apart::unread(row).map(Self::Apart);
        apart
            .or_else(|| typed_within::unread(row).map(Self::Within))
            .or_else(|| most_a_line::unread(row).map(Self::Most))
            .or_else(|| most_a_line::unlined(row).then_some(Self::Unlined))
    }

    /// What the row holds and what a row may, as the log's line and
    /// a refusal both say it: each key as JSON says it, in double
    /// quotes, since a refusal holds backticks only round a whole
    /// call that runs.
    fn why(&self) -> String {
        match self {
            Self::Key(key) => format!(
                "its row holds the key {key}, and a row holds {} and no other",
                keys_said()
            ),
            Self::Apart(held) => format!(
                "its \"apart_s\" holds {held}, and the seconds its runs are held apart are \
                 a whole number from 1 to 4294967295, or the key is left out"
            ),
            Self::Within(held) => format!(
                "its \"typed_within_s\" holds {held}, and the seconds since the person's \
                 line that it runs within are a whole number from 1 to 4294967295, or the \
                 key is left out"
            ),
            Self::Most(held) => format!(
                "its \"most_a_line\" holds {held}, and the runs it begins for one line of \
                 the person's are a whole number from 1 to 4294967295, or the key is left out"
            ),
            Self::Unlined => "its row holds \"most_a_line\" and no \"typed_within_s\", and its \
                              runs are counted for a line of the person's only where the row \
                              says the seconds since that line"
                .to_owned(),
        }
    }

    /// What would mend it on `machine`: its configuration, and for a
    /// key also a node there that reads it, since the key may be one
    /// a newer build knows.
    fn mends(&self, machine: &str) -> String {
        match self {
            Self::Key(_) => format!(
                "{machine}'s configuration declaring it by those keys alone, or a build \
                 of mycelium there that reads that one"
            ),
            Self::Apart(_) | Self::Within(_) | Self::Most(_) | Self::Unlined => {
                format!("{machine}'s configuration declaring it so")
            }
        }
    }
}

/// What a machine's declaration says of its acts, as its node reads
/// it ([`rows`]).
#[derive(Debug)]
pub(super) struct Rows {
    /// The acts read, by name.
    pub(super) acts: BTreeMap<String, Act>,
    /// Why each row left out for a cause the node says was, by name.
    unread: BTreeMap<String, Cause>,
}

impl Rows {
    /// What refuses the act `name` on `machine` where its row is left
    /// out for a cause the node says, and none where it isn't: that
    /// the name is declared and its row unread, what the row holds,
    /// what would mend it, whose that is to bring about and who is
    /// told ([`TELLS`]). No ask mends it, so it names none to make.
    pub(super) fn refuses(&self, machine: &str, name: &str) -> Option<String> {
        let cause = self.unread.get(name)?;
        Some(format!(
            "{machine} declares an act named {name} that its node doesn't read, so it \
             isn't run: {}. What mends it is {}, which is for whoever keeps {machine} to \
             bring about. No ask runs {name} there until then: {TELLS}",
            cause.why(),
            cause.mends(machine)
        ))
    }

    /// The names of the rows left out for a cause the node says, as
    /// they sort: what an ask for a name the machine doesn't declare
    /// is told it declares beside the acts read.
    pub(super) fn left_out(&self) -> Vec<&str> {
        self.unread.keys().map(String::as_str).collect()
    }
}

/// What this node's log was last told of the rows left out of each
/// declaration it read, by the file and then by the row's name. A
/// node reads one file, so it holds as many rows as that file leaves
/// out; nothing of it is kept past the node, so one started again
/// says each row once more.
static TOLD: Mutex<BTreeMap<PathBuf, BTreeMap<String, Cause>>> = Mutex::new(BTreeMap::new());

/// Says on the node's log each row of `unread`, those `file` leaves
/// out now, that it didn't say so at the read before, and keeps
/// `unread` as what was last said of `file`: a row is said once for
/// what it holds, again when that changes, and again where it was
/// read, or gone, in between.
fn told(file: &Path, unread: &BTreeMap<String, Cause>) {
    let mut told = TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    let before = told.entry(file.to_owned()).or_default();
    for (name, cause) in unread {
        if before.get(name) != Some(cause) {
            said!(
                "the act {name} isn't read, so it's left out: {}",
                cause.why()
            );
        }
    }
    before.clone_from(unread);
}

/// The rows of the acts the configuration at `file` declares, as
/// [`super::declared`] says them, with why each left out for a cause
/// the node says was, each such row said on the node's log where it
/// wasn't at the read before ([`told`]).
///
/// # Errors
///
/// When the file isn't sealed by `declarers`, can't be read or has
/// given the node no answer yet, saying why.
pub(super) fn rows(file: &Path, declarers: &[u32]) -> Result<Rows, String> {
    let text = crate::declared::text_sealed(file, declarers)?;
    let said =
        serde_json::from_slice::<Said>(&text).map_or_else(|_| BTreeMap::new(), |said| said.acts);
    let mut rows = Rows {
        acts: BTreeMap::new(),
        unread: BTreeMap::new(),
    };
    for (name, Row { said: row }) in said.into_iter().filter(|(name, _)| named(name)) {
        if let Some(cause) = Cause::of(&row) {
            rows.unread.insert(name, cause);
            continue;
        }
        let act = serde_json::from_value::<Act>(row).ok();
        if let Some(act) = act.filter(|act| !act.runs.is_empty()) {
            rows.acts.insert(name, act);
        }
    }
    told(file, &rows.unread);
    Ok(rows)
}
