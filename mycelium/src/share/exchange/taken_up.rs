//! A quest taken up as the other end shares it, and this machine's
//! own record of it: whether that record waits to move aside for that
//! end's copy, which the record of a quest reopened where it ended
//! never does, and what refuses a share or a carry of one that waits.

use std::io;
use std::sync::Arc;

use super::{Exchange, Ledger, Ledgers, Quest, content, has_ended, readme_at, shared_of};

impl Exchange {
    /// Whether quest `id` ended on this machine, which stopped sharing
    /// it, and is live here again: what its README stood at as its
    /// sharing stopped is kept ([`Ledgers::stopped_at`]), and its
    /// README here, read as text, says it hasn't ended and is not the
    /// one kept. A README that stands as it stopped was live as the
    /// share stopped, as that of a quest shared only for those under
    /// it is, so its quest is none such; nor is one whose README
    /// isn't there or can't be read.
    fn reopened_here(&self, id: &str) -> bool {
        let Ok(Some(readme)) = readme_at(&self.places.record(id).join("README.md")) else {
            return false;
        };
        if has_ended(&readme) {
            return false;
        }
        let here = content(readme.as_bytes()).hash;
        let kept = self.places.ledgers().stopped_at(id);
        kept.is_some_and(|kept| kept.readme.hash.as_deref() != Some(here.as_str()))
    }

    /// Begins `ledger`, quest `id`'s, as the quest is taken up from the
    /// other end, and answers what the log says of it once the ledger
    /// is kept. Where this machine holds no record of the quest, or
    /// the other end is a worker beside this one, which sends nothing
    /// of the record, nothing waits and nothing is said. A quest
    /// reopened here where it ended ([`Self::reopened_here`]) is this
    /// machine's to share again: its files start from what each stood
    /// at as its sharing stopped, as a share of it by name starts them
    /// ([`Self::starts_again`]), and each is then judged by its version
    /// as any shared file is, so a copy that holds no change this
    /// machine's lacks moves nothing here aside and is written over
    /// no file changed here since. Any other record waits, neither
    /// read nor said, to move aside as the other end's copy first
    /// comes.
    pub(super) fn begins_taken_up(&self, id: &str, ledger: &mut Ledger) -> Option<String> {
        ledger.aside = false;
        ledger.waits_for = None;
        if self.sibling() || !self.places.record(id).exists() {
            return None;
        }
        let from = &self.other;
        if self.reopened_here(id) {
            self.starts_again(id, ledger);
            return Some(shared_again(id, from));
        }
        ledger.aside = true;
        ledger.waits_for = Some(from.clone());
        Some(format!(
            "{id} is shared by {from}, and this machine holds a record of it that it \
             doesn't share, so that record waits, neither read nor sent from here, and \
             moves aside as the first file of {from}'s copy is written here"
        ))
    }

    /// Shares again a quest reopened here where it ended
    /// ([`Self::reopened_here`]) whose record a look finds waiting for
    /// another machine's copy, as a take-up that weighed nothing set
    /// it: under the ledger's hold the wait is lifted and its files
    /// start from what was kept, the log says so, and this link walks
    /// the quest and says it whole, as one newly shared. Answers the
    /// ledger as it stands after; one that doesn't wait, or is no such
    /// quest's, is answered as it was looked at.
    pub(super) fn waits_no_longer(
        &mut self,
        ledgers: &Ledgers,
        id: &str,
        looked: Arc<Ledger>,
    ) -> io::Result<Arc<Ledger>> {
        if !looked.aside || !self.reopened_here(id) {
            return Ok(looked);
        }
        let Some(mut held) = ledgers.hold_shared(id)? else {
            return Ok(looked);
        };
        if held.ledger.aside {
            let from = awaited(&held.ledger).to_owned();
            held.ledger.aside = false;
            held.ledger.waits_for = None;
            self.starts_again(id, &mut held.ledger);
            held.keep()?;
            said!("{}", shared_again(id, &from));
        }
        drop(held);
        self.told.remove(id);
        ledgers.look(id)
    }

    /// Starts `ledger`, quest `id`'s, live here again or shared again
    /// as ended ([`Self::shares_ended_again`]), from what was
    /// kept as this machine stopped sharing the quest: its README, and
    /// every other file of its record that is here still, but for a
    /// ledger shared only for the quests under it, which names its
    /// README alone.
    pub(super) fn starts_again(&self, id: &str, ledger: &mut Ledger) {
        let ledgers = self.places.ledgers();
        ledgers.start_from_stopped(id, ledger, true);
        if !ledger.above {
            let now = self.places.quest_as(id, ledger, false);
            ledgers.start_others_from_stopped(id, ledger, here_now(&now));
        }
    }
}

/// Says of a file a ledger names, by its key, whether `quest` holds
/// it on this machine now.
pub(super) fn here_now(quest: &Quest) -> impl Fn(&str) -> bool {
    move |key: &str| {
        let seen = shared_of(key).map(|shared| quest.seen_of(&shared));
        matches!(seen, Some(Ok(Some(_))))
    }
}

/// What the log says as quest `id`, reopened here where it ended, is
/// shared from here again and waits for no copy of `from`'s.
fn shared_again(id: &str, from: &str) -> String {
    format!(
        "{id} ended here, where its sharing stopped, and is live here again, so this \
         machine shares it again from what its README stood at as it stopped: its record \
         stays where it is and waits for no copy of {from}'s"
    )
}

/// Refuses sharing `quest` from here while `ledger` says its record waits
/// for the copy of the machine it was heard from, naming it, since a
/// share or carry from here would be one of a record about to move aside,
/// and ends with the finding to tell where that copy never comes.
pub(super) fn waits(quest: &str, ledger: &Ledger) -> io::Result<()> {
    if !ledger.aside {
        return Ok(());
    }
    let from = awaited(ledger);
    Err(io::Error::other(format!(
        "{quest} is shared from {from}, so the copy here moves aside as {from}'s comes, and \
         nothing shares or carries it from here until then: ask the same again once the \
         first file of {from}'s copy of its record is written here. Where none comes while \
         {from} is linked, tell your orchestrator, as a finding, that {quest} here waits \
         for {from}'s copy"
    )))
}

/// The machine whose copy `ledger`'s record waits for, as a refusal
/// names it.
fn awaited(ledger: &Ledger) -> &str {
    ledger.waits_for.as_deref().unwrap_or("another machine")
}
