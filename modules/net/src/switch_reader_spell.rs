//! When the switch last answered and since when it hasn't, as its reader
//! keeps it in its state folder: each report says both, so net tells how
//! long a silence has lasted across the reader's restarts and the
//! machine's boots, and the journal says once what mends a long one
//! (AGENTS.md, The Switch's Reader).

use std::fs;

use serde::{Deserialize, Serialize};
use terminal_kit::time::span;

use crate::model::SourceState;
use crate::record::Record;
use crate::sources::switch::{self, Report};

/// The file in the service's state folder keeping when the switch last
/// served its status and since when it hasn't, so a restart or a boot
/// goes on with the silence it's in rather than one begun at its start.
pub(super) const SPELL: &str = "spell.json";

/// When the switch last answered, and where it isn't answering, how and
/// since which round, as the reader keeps it between rounds and restarts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
struct Spell {
    answered_at: Option<u64>,
    state: Option<SourceState>,
    since: Option<u64>,
    /// Whether the journal has said what mends a silence this long.
    told: bool,
}

impl Spell {
    /// The spell after a round that read `said`, and the journal's one line
    /// once the switch's pages haven't answered for `switch::SILENT_FOR`:
    /// each change of state is journalled already, so a silence that stays
    /// goes unsaid after its first round, as it did from 9 to 15 Dec. A
    /// stranger at its address or a password held back isn't one hands at
    /// the switch mend, so it's never told so. A silence kept from ahead
    /// of the clock, as one stepped back leaves it, begins anew.
    fn after(self, said: &Report) -> (Self, Option<String>) {
        let now = said.read_at;
        if said.state == SourceState::Answering {
            let answered = Self {
                answered_at: Some(now),
                ..Self::default()
            };
            return (answered, None);
        }
        let fresh = self.state != Some(said.state);
        let since = self
            .since
            .filter(|since| !fresh && *since <= now)
            .unwrap_or(now);
        let silent = now.saturating_sub(since);
        let told = self.told && !fresh;
        let due = !told && switch::quiet(said) && silent >= switch::SILENT_FOR;
        let last = self.answered_at.map_or_else(String::new, |at| {
            format!(", and last answered {} ago", span(now.saturating_sub(at)))
        });
        let line = due.then(|| {
            format!(
                "the switch hasn't answered for {}{last}; at home, turning it off and on at its \
                 plug mends that, as its pages can stop while it still switches",
                span(silent)
            )
        });
        let spell = Self {
            answered_at: self.answered_at,
            state: Some(said.state),
            since: Some(since),
            told: told || due,
        };
        (spell, line)
    }

    /// What of it is written down: when the switch last answered changes
    /// each round it answers, so it's written once an hour while it does,
    /// and a restart into a silence says it last answered within the hour.
    fn kept(self) -> (Option<u64>, Option<SourceState>, Option<u64>, bool) {
        let hour = self.answered_at.map(|at| at / switch::SILENT_FOR);
        (hour, self.state, self.since, self.told)
    }
}

/// The spell as the reader holds it, and the file keeping it, written
/// only where what's kept of it changes, and tried again until it's made.
pub(super) struct Spelled {
    spell: Spell,
    file: Option<Record>,
    written: Option<Spell>,
}

impl Spelled {
    /// What `file` keeps now: one missing or unreadable keeps nothing, so
    /// the reader begins the silence it finds at its first round. Run with
    /// no state folder, by hand, it keeps nothing past the run.
    pub(super) fn read(file: Option<Record>) -> Self {
        let spell = file
            .as_ref()
            // Not there, or unreadable, it holds no silence: the worst that
            // costs is one said as begun at the first round, which no
            // password or status rides on, and the journal dates anyway.
            .and_then(|file| fs::read_to_string(file.file()).ok())
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        Self {
            spell,
            file,
            written: Some(spell),
        }
    }

    /// Puts the spell after `said` on it, keeping it, and answers with what
    /// to journal.
    pub(super) fn after(&mut self, said: &mut Report) -> Vec<String> {
        let (spell, line) = self.spell.after(said);
        self.spell = spell;
        said.answered_at = spell.answered_at;
        said.since = spell.since;
        let mut journal: Vec<String> = line.into_iter().collect();
        if let Some(file) = self.file.as_mut()
            && self.written.map(Spell::kept) != Some(spell.kept())
        {
            let written = serde_json::to_string(&spell).unwrap_or_default() + "\n";
            journal.extend(file.keep_durably(&written));
            self.written = (!file.failing()).then_some(spell);
        }
        journal
    }
}

#[cfg(test)]
#[path = "switch_reader_spell_tests.rs"]
mod tests;
