//! When the switch last answered, since when it hasn't, and how long its
//! reader has heard its pages unanswered, as the reader keeps it in its
//! state folder: each report says all three, so net tells how long a
//! silence has lasted across the reader's restarts and the machine's
//! boots, and the journal says once what mends a long one (AGENTS.md, The
//! Switch's Reader).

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

/// The most by the wall clock between two rounds whose pages didn't answer
/// that counts as heard: the reader's rounds come 90 to 190 seconds apart,
/// and more is a suspend, a boot or a stop, which pauses the count rather
/// than adding to it, so a trip away ending in one failed round at home
/// adds a round, and a laptop that sleeps between sittings goes on with
/// the count it had. A round not of its pages, as a stranger at the
/// address gives, more than this after the last that was ends the count.
pub(super) const GAP: u64 = 5 * 60;

/// When the switch last answered, and where it isn't answering, how, since
/// which round, and how long of it the reader heard its pages unanswered,
/// as the reader keeps it between rounds and restarts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Spell {
    answered_at: Option<u64>,
    state: Option<SourceState>,
    since: Option<u64>,
    /// Whether the last round was of its pages unanswered (`switch::quiet`),
    /// and when the last such round was.
    quiet: bool,
    quiet_at: Option<u64>,
    /// The seconds between two such rounds no more than a `GAP` apart,
    /// summed over this silence: the hour the concern and the journal wait.
    silent_for: u64,
    /// Whether the journal has said what mends a silence this long.
    told: bool,
}

impl Spell {
    /// The spell after a round that read `said`, and the journal's one line
    /// once the switch's pages haven't answered for `switch::SILENT_FOR`:
    /// each change of state is journalled already, so a silence that stays
    /// goes unsaid after its first round, as it did from 9 to 15 Dec. A
    /// stranger at its address or a password held back isn't one hands at
    /// the switch mend, so it's never told so, nor counted. A silence begins
    /// anew, its count with it, on a change of state; one kept from ahead
    /// of the clock, as one stepped back leaves it, is dated anew, and its
    /// count paused as `GAP` says.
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
        let quiet = switch::quiet(said);
        let lately = self.quiet_at.filter(|at| *at <= now && now - at <= GAP);
        let ended = fresh || (!quiet && lately.is_none());
        let heard = lately.filter(|_| quiet && self.quiet && !fresh);
        let counted = if ended { 0 } else { self.silent_for };
        let silent_for = counted + heard.map_or(0, |at| now - at);
        let told = self.told && !ended;
        let due = !told && quiet && silent_for >= switch::SILENT_FOR;
        let last = self.answered_at.map_or_else(String::new, |at| {
            format!(", and last answered {} ago", span(now.saturating_sub(at)))
        });
        let line = due.then(|| {
            format!(
                "the switch hasn't answered for {}{last}; at home, turning it off and on at its \
                 plug mends that, as its pages can stop while it still switches",
                span(silent_for)
            )
        });
        let spell = Self {
            answered_at: self.answered_at.filter(|at| *at <= now),
            state: Some(said.state),
            since: Some(since),
            quiet,
            quiet_at: if quiet { Some(now) } else { self.quiet_at },
            silent_for,
            told: told || due,
        };
        (spell, line)
    }

    /// What of it is written down: when the switch last answered changes
    /// each round it answers, so it's written once an hour while it does,
    /// and a restart into a silence says it last answered within the hour.
    /// The count is written each quarter of an hour, with the round that
    /// made it, so a restart loses at most that of it and goes on, and a
    /// switch signed out, whose count never grows, writes nothing past its
    /// first round.
    fn kept(self) -> Self {
        Self {
            answered_at: self.answered_at.map(|at| at / switch::SILENT_FOR),
            quiet_at: None,
            silent_for: self.silent_for / (switch::SILENT_FOR / 4),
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
/// where what's kept of it changes and at a restart's first round, so a
/// reader that restarts each round still counts on from the last, and
/// tried again until it's made.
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
            written: None,
        }
    }

    /// Puts the spell after `said` on it, keeping it, and answers with what
    /// to journal.
    pub(super) fn after(&mut self, said: &mut Report) -> Vec<String> {
        let (spell, line) = self.spell.after(said);
        self.spell = spell;
        said.answered_at = spell.answered_at;
        said.since = spell.since;
        said.silent_for = spell.since.map(|_| spell.silent_for);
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
