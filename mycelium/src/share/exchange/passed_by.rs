//! A quest whose ledger here is there and can't be read, as a link's
//! looks meet it: each passes the quest by and stands, walking
//! nothing of it and saying it to the other end as the last look
//! that stood said it, or by its id alone, as a quest above others,
//! until a look finds its ledger read.

use std::io;

use super::ended_here::unread;
use super::failed_named::said_doing;
use super::quest_looked::Gathered;
use super::{Exchange, Ledgers, Told};

impl Exchange {
    /// Looks at quest `id` as [`Self::looks_at_quest`] does, and
    /// passes it by where its ledger is there and can't be read: a
    /// look that fails at the quest asks its ledger again, and where
    /// that is why, the fault is that ledger's, said once a wait
    /// ([`Self::says_passed_by`]), and the look goes on to the quests
    /// after it. A quest passed by is looked at by no look until its
    /// ledger reads ([`Self::reads_again`]), and is said meanwhile as
    /// [`Self::carries_over`] says it.
    ///
    /// # Errors
    ///
    /// As [`Self::looks_at_quest`] fails, where the quest's ledger
    /// reads or is there no longer: the failure is the look's, which
    /// fails whole as before. So it fails where no look of the link
    /// has said the quest and the other end is sent no quest above
    /// others, a worker or one not yet known for a lasting machine:
    /// nothing may be said of the quest there.
    pub(super) fn looks_past(
        &mut self,
        ledgers: &Ledgers,
        id: String,
        decide: bool,
        look: &mut Gathered,
    ) -> io::Result<()> {
        if self.passed_by.contains_key(&id) {
            self.carries_over(&id, look);
            return Ok(());
        }
        let Err(failed) = self.looks_at_quest(ledgers, id.clone(), decide, look) else {
            return Ok(());
        };
        let failed = said_doing(&format!("looking at {id}"), &failed);
        let Some(error) = unread_at(ledgers, &id) else {
            return Err(failed);
        };
        let said = self.told.contains_key(&id) || self.passed_over.contains(&id);
        // Nothing may be said of a quest no look has said to an end
        // that is sent no quest above others, as a worker is: named
        // so, it would be told of a quest withheld from it.
        if !said && self.above_withheld() {
            return Err(failed);
        }
        self.says_passed_by(ledgers, &id, &error);
        self.carries_over(&id, look);
        self.passed_by.insert(id, said);
        Ok(())
    }

    /// Why a machine about to leave doesn't say it has handed over
    /// ([`Self::keeps_unsaid`]) while this link's looks pass a quest
    /// by: a look that passes one by stands and says nothing it
    /// holds of it, so what was written of it since is here alone.
    /// None where no quest is passed by.
    pub(super) fn passed_by_unsaid(&self) -> Option<String> {
        let first = self.passed_by.keys().next()?;
        Some(match self.passed_by.len() - 1 {
            0 => format!(
                "its looks pass {first} by, whose ledger can't be read, so what it holds \
                 of it is unsaid"
            ),
            more => format!(
                "its looks pass {first} and {more} more by, whose ledgers can't be read, so \
                 what it holds of them is unsaid"
            ),
        })
    }

    /// Finds, before a look decides what it looks at, which of the
    /// quests passed by are so no longer: one whose ledger reads, or
    /// isn't there, one this look doesn't serve, of the `quests` it
    /// does, and one no look has said where the other end is sent
    /// no quest above others any more, of which nothing may be said
    /// there: the look fails at it, as where it first met it
    /// ([`Self::looks_past`]). The log says each but that last as
    /// it leaves ([`Self::says_passed_by_no_longer`]). Each is walked
    /// whole by the look that next looks at it, as one a look failed
    /// at is ([`Self::walks`]), since what the watch heard meanwhile
    /// says nothing of what the ledger read now holds; one named by
    /// its id alone until now is said as it is, as one newly said,
    /// or is left out of the quests the look says are shared, which
    /// it then says whatever else it gathers; and the quests above
    /// others are decided anew, the ledger having counted as one
    /// that may name any above it ([`Self::spent_here`]).
    pub(super) fn reads_again(&mut self, ledgers: &Ledgers, quests: &[String]) {
        let withheld = self.above_withheld();
        for (id, said) in std::mem::take(&mut self.passed_by) {
            let fault = ledgers.look(&id).err();
            let waits = fault.as_ref().is_some_and(|error| unread(&id, error));
            let served = quests.contains(&id);
            if waits && served && (said || !withheld) {
                self.passed_by.insert(id, said);
                continue;
            }
            self.says_passed_by_no_longer(ledgers, &id, served, waits);
            if !said {
                self.told.remove(&id);
                self.named_alone.insert(id.clone());
            }
            self.above_again = true;
            self.unlooked.insert(id);
        }
    }

    /// Has `look` say quest `id`, passed by, as the last look that
    /// stood said it: what it told of the quest, whole or its README
    /// alone, but for the machines given it, which each look that
    /// names them names as they stand; or that it passed it over.
    /// One no look of this link has said is named by its id alone,
    /// as a quest shared only for those under it: the least that
    /// can be true of it, which is all that may be said without its
    /// ledger. Named as shared in its own right, an end that didn't
    /// share it would take it up so for good, and carry its whole
    /// record. Left out, it would read there as shared here no
    /// longer, on a link made anew too, and an end made there would
    /// stop the quest and never cross.
    fn carries_over(&self, id: &str, look: &mut Gathered) {
        if self.passed_over.contains(id) {
            look.passed_over.insert(id.to_owned());
            return;
        }
        let unsaid = || Told {
            above: true,
            ..Told::default()
        };
        let mut told = self.told.get(id).cloned().unwrap_or_else(unsaid);
        // The machines given it, and those that reach it, are named
        // anew, as of any quest: kept as last told, one whose gift
        // was taken back would stay named to a worker for as long as
        // the ledger can't be read.
        told.given.clear();
        told.reaches.clear();
        look.shares.insert(id.to_owned(), told);
        if self.whole.contains(id) {
            look.whole.insert(id.to_owned());
        }
    }

    /// Says in the log that this link's looks pass quest `id` by, as
    /// `error` failed the read of its ledger, with where the ledger
    /// lies unless `error` names that itself: once a wait, from the
    /// look that first finds it so to the one that finds it read.
    fn says_passed_by(&self, ledgers: &Ledgers, id: &str, error: &io::Error) {
        let lies = ledgers.lies(id).display().to_string();
        let why = error.to_string();
        let at = if why.contains(&lies) {
            String::new()
        } else {
            format!(" at {lies}")
        };
        said!(
            "{id}'s ledger{at} is there and can't be read, so the look of what is shared \
             with {} passes it by and says nothing new of it until it reads: {why}",
            self.other
        );
    }

    /// Says in the log, once as it happens, why this link's looks
    /// pass quest `id` by no longer: its ledger is there no longer,
    /// which its read doesn't say, an empty ledger standing for
    /// none; or the quest isn't among those `served` on this link;
    /// or its ledger reads, and `waits` on nothing. Nothing is said
    /// of one that leaves because the other end is sent no quest
    /// above others now: the look fails at it, which the link says.
    fn says_passed_by_no_longer(&self, ledgers: &Ledgers, id: &str, served: bool, waits: bool) {
        let other = &self.other;
        let looks = format!("the look of what is shared with {other}");
        if !waits && matches!(ledgers.lies(id).try_exists(), Ok(false)) {
            said!("{id}'s ledger is there no longer, so {looks} passes it by no longer");
        } else if !served {
            said!(
                "{id} isn't among what is shared with {other} now, so {looks} leaves it out, \
                 where it passed it by"
            );
        } else if !waits {
            said!("{id}'s ledger reads again, so {looks} passes it by no longer");
        }
    }
}

/// What fails the read of the ledger of quest `id` where it is there
/// and can't be read ([`unread`]); none where it reads, or isn't
/// there.
fn unread_at(ledgers: &Ledgers, id: &str) -> Option<io::Error> {
    let error = ledgers.look(id).err()?;
    unread(id, &error).then_some(error)
}
