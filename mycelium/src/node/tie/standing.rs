//! A fold's talk kept once its records are made, so a message that
//! comes after the last one folded is heard by it and the day is not
//! read again.
//!
//! A fold reads every message of the day. One sent after the last of
//! them changes its sender's talk, the talk of each cell it ties its
//! sender to, and those ties, and nothing else. So the talk is kept
//! as it stood ([`Standing`]), with its records and the messages it
//! was folded of, which say who a later answer answers, and a message
//! come since is heard as a fold of the day would hear it last.
//!
//! Three things a fold of the day would say otherwise, so none is
//! heard and the day is folded again ([`Standing::follows`]): a
//! message that came sent before the last folded, as one caught up
//! over a link is, since every message after it would be heard in
//! another order; one the node let go of inside its day, which is
//! counted here still; and one a message folded before answers, which
//! ties that one's sender to its own.
//!
//! What a message counts toward its cell's hour and its ties' is
//! judged as it is heard. One folded before stands as it was counted
//! then, until the day is folded again, which a node does within a
//! minute ([`super::folded`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::BuildHasher;
use std::sync::Arc;

use super::{LIVES_FOR, Quick, Talk, folding};
use crate::daemon;
use crate::node::millis_at;
use crate::state::{Taken, Wordless};

/// The talk of a fold, kept to hear what comes after it.
pub struct Standing {
    /// The talk, as its records say it.
    talk: Talk,
    /// Its records, by key.
    records: BTreeMap<String, daemon::Record>,
    /// Every message the node held as the talk last heard one, in the
    /// order they were sent, each without its words.
    folded: Vec<Arc<Wordless>>,
    /// How many messages the node had kept in all by then.
    came: u64,
    /// The id of each message one of them answers that none bears.
    unfound: HashSet<String, Quick>,
}

impl Standing {
    /// The talk of the day before `now` that `taken` holds, each cell
    /// named as `aliases` says.
    pub fn of<S: BuildHasher>(
        taken: Taken,
        aliases: &HashMap<String, String, S>,
        now: i64,
    ) -> Self {
        let messages: Vec<&Wordless> = taken.messages.iter().map(AsRef::as_ref).collect();
        let (mut talk, unfound) = folding(&messages, aliases, now);
        let unfound = unfound.into_iter().map(str::to_owned).collect();
        Self {
            records: talk.records(),
            talk,
            folded: taken.messages,
            came: taken.came,
            unfound,
        }
    }

    /// Its records, by key ([`super::records`]).
    pub fn records(&self) -> &BTreeMap<String, daemon::Record> {
        &self.records
    }

    /// The last message it heard, which the next are taken after.
    pub fn last(&self) -> Option<&Wordless> {
        self.folded.last().map(AsRef::as_ref)
    }

    /// Whether `taken`, the messages the node holds after
    /// [`Self::last`], are all that came since, each to be heard as a
    /// fold of the day at `now` would hear it: none came that was
    /// sent before it, none the node let go of since was sent within
    /// the day, and none is one a message heard before answers.
    pub fn follows(&self, taken: &Taken, now: i64) -> bool {
        let news = u64::try_from(taken.messages.len()).ok();
        let came = news.and_then(|news| self.came.checked_add(news));
        let gone = (self.folded.len() + taken.messages.len()).checked_sub(taken.held);
        let in_its_day = |held: &Arc<Wordless>| now - millis_at(&held.at) < LIVES_FOR;
        let answered = |new: &Arc<Wordless>| self.unfound.contains(&new.id);
        came == Some(taken.came)
            && gone.is_some_and(|gone| !self.folded.iter().take(gone).any(in_its_day))
            && !taken.messages.iter().any(answered)
    }

    /// Hears `taken`, which [`Self::follows`], as `now` stands, each
    /// cell named as `aliases` says, and gives the key of each cell's
    /// record of talk that a message of it changed.
    pub fn hear<S: BuildHasher>(
        &mut self,
        taken: Taken,
        aliases: &HashMap<String, String, S>,
        now: i64,
    ) -> Vec<String> {
        let news = taken.messages.len();
        let gone = (self.folded.len() + news).saturating_sub(taken.held);
        self.folded.drain(..gone.min(self.folded.len()));
        self.folded.extend(taken.messages);
        self.came = taken.came;
        let (folded, unfound) = (&self.folded, &self.unfound);
        // Every message held names who an answer answers, those come
        // with it too, as a fold of the day finds them: the newest
        // first, since most answer what was said lately. One that no
        // message bore before bears none now, or the day is folded.
        let sender = |re: &str| {
            let known = !unfound.contains(re);
            let said = known.then(|| folded.iter().rev().find(|held| held.id == re));
            said.flatten().map(|held| held.from.as_str())
        };
        let come = &folded[folded.len() - news..];
        let (mut cells, mut pairs) = (Vec::new(), Vec::new());
        let touched = |from: u32, others: &[u32]| {
            cells.push(from);
            cells.extend(others);
            pairs.extend(
                others
                    .iter()
                    .map(|other| (from.min(*other), from.max(*other))),
            );
        };
        let heard = come.iter().map(AsRef::as_ref);
        self.talk.hear(heard, sender, (aliases, now), touched);
        let unanswered =
            |new: &&Arc<Wordless>| new.re.as_deref().is_some_and(|re| sender(re).is_none());
        let unfound: Vec<String> = come
            .iter()
            .filter(unanswered)
            .filter_map(|new| new.re.clone())
            .collect();
        self.unfound.extend(unfound);
        cells.sort_unstable();
        cells.dedup();
        pairs.sort_unstable();
        pairs.dedup();
        self.talk.lay(&cells, &pairs, &mut self.records)
    }
}
