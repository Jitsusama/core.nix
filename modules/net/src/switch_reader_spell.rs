//! When the switch last answered and since when it hasn't, as its reader
//! keeps it in its state folder: each report says both, so net tells how
//! long a silence has lasted across the reader's restarts and the
//! machine's boots, and the journal says once what mends a long one
//! (AGENTS.md, The Switch's Reader).

use std::fs;

use serde::{Deserialize, Serialize};
use terminal_kit::time::span;

use super::Kept;
use crate::model::SourceState;
use crate::record::Record;
use crate::sources::switch::{self, Report};

/// The file in the service's state folder keeping when the switch last
/// served its status and since when it hasn't, so a restart or a boot
/// goes on with the silence it's in rather than one begun at its start.
pub(super) const SPELL: &str = "spell.json";

/// A round more than this after the one before by the wall clock, as a
/// suspend, a boot or a long stop leave it, begins a silence anew, so its
/// hour is of rounds the reader made rather than time it slept through:
/// a trip away ending in one failed round at home isn't a silence there.
pub(super) const GAP: u64 = 5 * 60;

/// When the switch last answered, and where it isn't answering, how, since
/// which round, and when the last was, as the reader keeps it between
/// rounds and restarts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Spell {
    answered_at: Option<u64>,
    state: Option<SourceState>,
    /// Whether its pages are what went unanswered (`switch::quiet`), so a
    /// stranger or a password held back turning into one begins anew.
    quiet: bool,
    since: Option<u64>,
    round_at: Option<u64>,
    /// Whether the journal has said what mends a silence this long.
    told: bool,
}

impl Spell {
    /// The spell after a round that read `said`, and the journal's one line
    /// once the switch's pages haven't answered for `switch::SILENT_FOR`:
    /// each change of state is journalled already, so a silence that stays
    /// goes unsaid after its first round, as it did from 9 to 15 Dec. A
    /// stranger at its address or a password held back isn't one hands at
    /// the switch mend, so it's never told so. A silence begins anew on a
    /// change of kind, after a `GAP`, or kept from ahead of the clock, as
    /// one stepped back leaves it.
    fn after(self, said: &Report) -> (Self, Option<String>) {
        let now = said.read_at;
        if said.state == SourceState::Answering {
            let answered = Self {
                answered_at: Some(now),
                round_at: Some(now),
                ..Self::default()
            };
            return (answered, None);
        }
        let quiet = switch::quiet(said);
        let gap = (self.round_at).is_none_or(|at| at > now || now - at > GAP);
        let fresh = gap || self.state != Some(said.state) || self.quiet != quiet;
        let since = self
            .since
            .filter(|since| !fresh && *since <= now)
            .unwrap_or(now);
        let silent = now.saturating_sub(since);
        let told = self.told && !fresh;
        let due = !told && quiet && silent >= switch::SILENT_FOR;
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
            answered_at: self.answered_at.filter(|at| *at <= now),
            state: Some(said.state),
            quiet,
            since: Some(since),
            round_at: Some(now),
            told: told || due,
        };
        (spell, line)
    }

    /// What of it is written down: when the switch last answered changes
    /// each round it answers, so it's written once an hour while it does,
    /// and a restart into a silence says it last answered within the hour.
    /// The last round is written twice a `GAP` through a silence, so a
    /// restart within half of one goes on with it; an answering switch
    /// begins one anew whatever it's written.
    fn kept(self) -> Self {
        Self {
            answered_at: self.answered_at.map(|at| at / switch::SILENT_FOR),
            round_at: (self.round_at)
                .filter(|_| self.state.is_some())
                .map(|at| at / (GAP / 2)),
            ..self
        }
    }
}

/// Gives the report of a round whose pages didn't answer the hardware
/// address kept for the switch and the address read, so net can say where
/// eero lists that box when the switch has taken another address. No other
/// report holds them, as nothing else reads them.
pub(super) fn located(said: &mut Report, known: Kept<&str>, address: &str) {
    if !switch::quiet(said) {
        return;
    }
    if let Kept::Is(known) = known {
        said.hardware = Some(known.to_owned());
    }
    said.address = address.split(':').next().map(str::to_owned);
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
            && self.written.map(Spell::kept) != Some(Spell::kept(spell))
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
