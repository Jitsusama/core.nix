//! Stand-ins for the links of a home's node to its workers, each
//! doing to the ledgers what a link does: it looks at every shared
//! hypha and keeps each ledger as it found it, marks the copy of a
//! changed file it sends its worker, and enters the worker's word
//! that it holds that copy. The calls are the ledger's own that a
//! link makes; the talk between the two ends is left out, and no
//! file is read or sent.

use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

use mycelium::share::ledger::{Ledger, Ledgers};

use crate::laid::{self, HOME};

/// The home's ledgers and the hyphae they are of.
pub struct Home {
    /// Where its ledgers are kept.
    pub ledgers: Ledgers,
    /// Every hypha it shares.
    pub quests: Vec<String>,
}

/// A file of a hypha changed at home.
pub struct Changed {
    quest: String,
    key: String,
}

impl Home {
    /// Changes one file of `quest` at home, the `pick`th of those its
    /// ledger holds, as a look that finds a file written does: the
    /// ledger is held, the file entered under a new hash and one
    /// change more of this machine's, and the ledger kept. Nothing
    /// where the ledger holds no file.
    ///
    /// # Errors
    ///
    /// When the ledger can't be held or kept.
    pub fn changes(&self, quest: &str, pick: u64) -> io::Result<Option<Changed>> {
        let mut held = self.ledgers.hold(quest)?;
        let files = u64::try_from(held.ledger.files.len()).unwrap_or(u64::MAX);
        let nth = usize::try_from(pick % files.max(1)).unwrap_or(0);
        let Some(key) = held.ledger.files.keys().nth(nth).cloned() else {
            return Ok(None);
        };
        if let Some(entry) = held.ledger.files.get_mut(&key) {
            entry.hash = Some(laid::hash(pick));
            entry.version = entry.version.changed_on(HOME);
        }
        held.keep()?;
        let quest = quest.to_owned();
        Ok(Some(Changed { quest, key }))
    }
}

/// One link's part: its worker, each hypha's ledger as its last look
/// found it, and the files it sent since that the worker has yet to
/// say it holds.
pub struct Link {
    worker: String,
    looked_at: BTreeMap<String, Arc<Ledger>>,
    sent: Vec<Changed>,
}

impl Link {
    /// The link to the `nth` worker.
    pub fn to(nth: usize) -> Self {
        Self {
            worker: laid::worker(nth),
            looked_at: BTreeMap::new(),
            sent: Vec::new(),
        }
    }

    /// One turn of the link: its worker says it holds what the turn
    /// before sent it, the link looks at every hypha, and it sends
    /// each of the files `changed` since whose hypha its worker
    /// reads. It answers how many ledgers its look found to be
    /// another than its last look kept.
    ///
    /// # Errors
    ///
    /// When a ledger can't be read, held or kept.
    pub fn turn(&mut self, home: &Home, changed: &[Changed]) -> io::Result<usize> {
        home.ledgers.write_due();
        for held in std::mem::take(&mut self.sent) {
            self.hears(home, &held)?;
        }
        let mut moved = 0;
        for quest in &home.quests {
            let ledger = home.ledgers.look(quest)?;
            let before = self.looked_at.insert(quest.clone(), Arc::clone(&ledger));
            if before.is_some_and(|before| !Arc::ptr_eq(&before, &ledger)) {
                moved += 1;
            }
        }
        for file in changed {
            self.sends(home, file)?;
        }
        Ok(moved)
    }

    /// Enters the worker's word that it holds `file` as home does,
    /// as a link hearing it does: held to look, copied only where
    /// the word changes the ledger, and kept soon.
    fn hears(&self, home: &Home, file: &Changed) -> io::Result<()> {
        let looked = home.ledgers.hold_to_look(&file.quest)?;
        let Some(ours) = looked.ledger.files.get(&file.key) else {
            return Ok(());
        };
        let said = BTreeMap::from([(file.key.clone(), ours.state())]);
        if !looked.ledger.would_read_by(&self.worker, &said) {
            return Ok(());
        }
        let mut held = looked.to_change();
        let again = held.ledger.read_again(&self.worker, &said);
        if held.ledger.read_by(&self.worker, said) {
            held.keep_soon(again)?;
        }
        Ok(())
    }

    /// Marks that the worker is sent home's copy of `file`, where it
    /// reads the file's hypha, as a link sending it does, and keeps
    /// it to be said held on the next turn.
    fn sends(&mut self, home: &Home, file: &Changed) -> io::Result<()> {
        let looked = home.ledgers.hold_to_look(&file.quest)?;
        if !looked.ledger.read.contains_key(&self.worker) {
            return Ok(());
        }
        let mut held = looked.to_change();
        if held.ledger.sends(&self.worker, &file.key) {
            held.keep_soon(held.ledger.sent_again(&self.worker, &file.key))?;
            let (quest, key) = (file.quest.clone(), file.key.clone());
            self.sent.push(Changed { quest, key });
        }
        Ok(())
    }
}
