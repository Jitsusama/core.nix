//! What a worker socket holds a sprout to before it reads who asks:
//! its words, the cell its work comes from, the quest it names and
//! the taints it says its work tolerates. One refused here costs no
//! reading of a hold.

use super::asked::{Sprouting, a_quests_id};
use crate::sprout::{keys_refused, origin_cell};

/// The most bytes of words a sprout takes: a page of what to do, not a
/// file sent as one.
const WORDS_MOST: usize = 8192;

/// What a sprout says that its lane is told: its words, the cell its
/// work comes from and the quest it names.
type Said<'a> = (String, Option<&'a str>, Option<&'a str>);

/// What `asked` says that its lane is told, its words joined and
/// trimmed, each held to what a sprout may say at a socket of the
/// node of `realm`.
///
/// # Errors
///
/// When it says no words, more than [`WORDS_MOST`] bytes of them, a
/// cell that is none, a quest that is no id, or more taints or a
/// longer one than a sprout may name ([`keys_refused`]): in the
/// words its asker hears.
pub(super) fn judged<'a>(asked: &'a Sprouting, realm: &str) -> Result<Said<'a>, String> {
    let words = asked.words.join(" ");
    let words = words.trim();
    if words.is_empty() {
        return Err("a sprout of no words starts nothing: say what the lane is for".to_owned());
    }
    if words.len() > WORDS_MOST {
        return Err(format!(
            "a sprout's words may be {WORDS_MOST} bytes at most and these are {}, so nothing \
             was started: say what the lane is for in fewer, with `mycelium --realm {} sprout \
             -- WORDS`",
            words.len(),
            realm
        ));
    }
    // Told to the lane in a command it runs, so held to a cell's name.
    let from = asked.from.as_deref().map(origin_cell).transpose()?;
    let quest = asked.quest.as_deref();
    let quest = quest.map(|quest| a_quests_id(quest, realm)).transpose()?;
    keys_refused(&asked.tolerates, realm).map_or(Ok(()), Err)?;
    Ok((words.to_owned(), from, quest))
}
