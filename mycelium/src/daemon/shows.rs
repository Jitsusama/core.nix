//! What a program that draws for a viewer says it shows (`shows`):
//! the sessions on its viewers' screens now, whole each time, in
//! place of all its connection said before, and for as long as that
//! connection stands.
//!
//! The interface only reads the ask, counts it and holds whose it
//! is; what is done with it is the daemon's own ([`Shows`]). A
//! machine's node names each session shown to the machine that runs
//! it, which tells one nobody is shown less often. A daemon that is
//! no machine's node answers that it doesn't know the ask.
//!
//! An ask names keys as a watch does. Those of the kind `session`
//! are taken, once each, whether or not the daemon holds such a
//! session yet; a key of another kind, and one that is no string,
//! is passed over. The ask is counted as said, every key of it, and
//! one past [`SHOWS_MOST`] is refused whole, what the connection
//! said before standing.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use super::Refusal;

/// The most keys one `shows` names. A launcher draws fifty rows of
/// a place and the cell that is open; this holds five such windows
/// a program, and bounds what a program can have the node hold and
/// name for it.
pub const SHOWS_MOST: usize = 256;

/// The kind a key of a `shows` names a session by.
const SESSION: &str = "session:";

/// What a `shows` said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// How many keys it named, as said.
    pub keys: usize,
    /// The ids of the sessions among them, once each.
    pub sessions: BTreeSet<String>,
}

impl Shown {
    /// What an ask naming `keys` shows.
    #[must_use]
    pub fn read(keys: &[Value]) -> Self {
        let sessions = (keys.iter().filter_map(Value::as_str))
            .filter_map(|key| key.strip_prefix(SESSION))
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect();
        Self {
            keys: keys.len(),
            sessions,
        }
    }
}

/// What a daemon does with what its clients' viewers show.
pub trait Shows: Send + Sync + 'static {
    /// Takes `shown` as all that the viewers the client on connection
    /// `program` draws for show now, in place of what it said before,
    /// or, `None`, as nothing once that connection has ended.
    /// Answers how many sessions it took.
    ///
    /// # Errors
    ///
    /// A daemon that takes no such word says it doesn't know the
    /// ask, which this does; one that takes it refuses an ask past
    /// [`SHOWS_MOST`], in its own words.
    fn shows(&self, program: u64, shown: Option<Shown>) -> Result<usize, Refusal> {
        let _ = (program, shown);
        Err(Refusal::UnknownAsk("shows".to_owned()))
    }
}

/// How many connections have been numbered, so each is another's
/// to the daemon for as long as the process runs.
static NUMBERED: AtomicU64 = AtomicU64::new(0);

/// One connection's word of what it shows, held for as long as the
/// connection is spoken with: let go, it takes back what it said.
pub(super) struct Showing<H: Shows> {
    holds: Arc<H>,
    program: u64,
    said: bool,
}

impl<H: Shows> Showing<H> {
    /// A connection `holds` answers, which has said nothing yet.
    pub(super) fn of(holds: &Arc<H>) -> Self {
        Self {
            holds: Arc::clone(holds),
            program: NUMBERED.fetch_add(1, Ordering::Relaxed),
            said: false,
        }
    }

    /// The answer to the ask `id` that its connection shows `shown`:
    /// how many sessions were taken, or why none was.
    pub(super) fn says(&mut self, id: &Value, shown: Shown) -> Result<Value, Refusal> {
        let taken = self.holds.shows(self.program, Some(shown))?;
        self.said = true;
        Ok(json!({"id": id, "shows": taken}))
    }
}

impl<H: Shows> Drop for Showing<H> {
    fn drop(&mut self) {
        if self.said {
            // Nothing hears an answer: the connection is gone.
            let _ = self.holds.shows(self.program, None);
        }
    }
}
