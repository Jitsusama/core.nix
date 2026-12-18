//! What the history's turns say of a session that no hour's sum does:
//! its last answer, with when and what it cost at list, and whether its
//! turns are out of the hours. The hours a picture is made from keep
//! what each session spent and nothing of a single turn, so the one
//! thing a turn's cost can be had from is the turns themselves, which
//! are kept eight days (`aged`).
//!
//! The logs aren't read again for it. Each session that spent today is
//! asked of once a pass, by one seek of the index that keeps a turn from
//! being counted twice (`turns_once`), which begins with the session
//! and its time: the seek lands on its latest turn, and walks back only
//! over what came after its last answer, a compaction or a side call.
//! Over the history `examples/pass_reads.rs` makes, of 65,242 pages,
//! a steady pass counted 25 more statements for it on 18 December, 470
//! more steps of 4,182,731 and 185 more pages asked of the cache of
//! 136,134, 32 of them from the file.

use crate::history::{History, sql as fail};
use rusqlite::OptionalExtension;
use std::collections::{HashMap, HashSet};

/// A session's last turn of kind agent: when, and what it cost at list.
pub(crate) const LAST: &str = "SELECT at, cost FROM turns WHERE session = ?1 AND kind = 'agent' \
                               ORDER BY at DESC LIMIT 1";

/// What the history's turns say of the sessions a picture asks of.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Turns {
    /// Each session's last answer held: when, and its cost at list. A
    /// session the history holds no answer of isn't named.
    pub last: HashMap<String, (f64, f64)>,
    /// The sessions whose turns are out of the hours until their
    /// forgotten log is read again to its end (`aged::short`).
    pub short: HashSet<String>,
}

impl Turns {
    /// What the history's turns say of each of `sessions`, each asked
    /// of once however often it is named.
    ///
    /// # Errors
    ///
    /// When the history can't be read.
    pub fn read<'a>(
        history: &History,
        sessions: impl Iterator<Item = &'a str>,
    ) -> Result<Turns, String> {
        let mut asked = history.db.prepare_cached(LAST).map_err(fail)?;
        let mut seen = HashSet::new();
        let mut last = HashMap::new();
        for session in sessions {
            if !seen.insert(session) {
                continue;
            }
            let held = asked
                .query_row([session], |row| Ok((row.get(0)?, row.get(1)?)))
                .optional()
                .map_err(fail)?;
            if let Some(held) = held {
                last.insert(session.to_owned(), held);
            }
        }
        Ok(Turns {
            last,
            short: crate::aged::short(history)?,
        })
    }
}
