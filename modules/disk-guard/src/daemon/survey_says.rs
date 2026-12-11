//! What a daemon's own whole survey says once it ends: what it walked
//! and read, in the journal, and in the log what it noted of the ledgers
//! and why a command it offered nothing won't run.

use super::Guard;
use crate::journal::Line;
use crate::survey::World;

/// What the survey of `world`, begun at `at`, has to say in the journal,
/// taking from it what it read and couldn't.
pub(super) fn line(world: &mut World, at: f64) -> Line {
    Line::Survey {
        at,
        walked: world.walked,
        spared: world.spared,
        reads: std::mem::take(&mut world.reads),
        unread: std::mem::take(&mut world.unread),
        parked: std::mem::take(&mut world.parked),
        unkept: None,
    }
}

impl Guard {
    /// Journals what the last whole survey did, once: the roots it
    /// walked, the folders it spared and what it read of what. Only a
    /// daemon's own survey for its passes says so; a plan's, an
    /// explanation's and a status's say nothing. One that walked no root
    /// and read nothing it can tell of has nothing to say, unless a
    /// marker of a parked session told less than it should: that is said
    /// whatever was walked, since nothing else says it. So is what a
    /// guard's first whole survey counted of sizes the guard before it
    /// never kept, none among them.
    pub(super) fn say_survey(&mut self) {
        let Some(mut said) = self.survey_said.take() else {
            return;
        };
        if let Line::Survey { unkept, .. } = &mut said {
            *unkept = self.sizes.unkept_walked();
        }
        if let Line::Survey {
            walked,
            reads,
            parked,
            unkept,
            ..
        } = &said
            && (*walked > 0 || !reads.none() || !parked.1.is_empty() || unkept.is_some())
            && let Err(error) = self.journal.write(&said)
        {
            say!("disk-guard: journalling a survey: {error}");
        }
    }

    /// Says why each command the whole survey just ended offered nothing
    /// has none, by the name its offer goes by, when that isn't what was
    /// last said of it, and keeps it as `unrun_why`: a whole survey left
    /// a command unoffered without a word, and a producer run only from
    /// a band, or podman, is heard by no other. It isn't rested, no
    /// look hearing it; and it says won't run, not didn't, since it says
    /// so whether or not a band would have run it. A whole survey judges
    /// every command configured, so what it has no word for is offered
    /// or gone from the configuration, and what was said of it goes, its
    /// rest too: only an offer dropped the words, so a command held by a
    /// keep let go since, and unoffered now for its folder, stayed held
    /// by that keep.
    pub(super) fn say_unoffered(&mut self) {
        self.forget_wont_run();
        let unoffered = std::mem::take(&mut self.unoffered);
        let memory = &mut self.memory;
        memory
            .unrun
            .retain(|source, _| unoffered.contains_key(source));
        memory
            .unrun_why
            .retain(|source, _| unoffered.contains_key(source));
        for (source, why) in unoffered {
            if self.memory.unrun_why.get(&source) == Some(&why) {
                continue;
            }
            say!("disk-guard: {source}'s command won't run, {why}");
            self.memory.unrun_why.insert(source, why);
        }
    }

    /// Says what the last whole survey noted of mycelium's ledgers that is
    /// new, as `LedgerNotes::anew` judges it: a quest kept whole for a
    /// ledger that can't be read stays until someone sees why, and nothing
    /// but the guard's log would show it. Only the daemon's own surveys say
    /// them; a plan or an explain surveys with a guard of its own, which
    /// would say every note each run, a level mark and all, to a terminal.
    /// What's said is kept only in memory, so a daemon's start says each
    /// again.
    pub(super) fn say_ledgers(&mut self) {
        let notes = std::mem::take(&mut self.ledgers_noted);
        for (path, note) in notes.anew(&mut self.ledgers_said) {
            say!("{}", note.line(&path));
        }
    }
}
