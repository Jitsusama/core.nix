//! What a worker socket holds a sprout to before it reads who asks:
//! its words, the cell its work comes from, the quest it names and
//! the taints it says its work tolerates. One refused here costs no
//! reading of a hold, and the node's log says a line of it, since no
//! line after would.

use super::asked::{STRICT, Sprouting, a_quests_id};
use crate::sprout::{RefusedAt, keys_refused, origin_cell};

/// The most bytes of words a sprout takes: a page of what to do, not a
/// file sent as one.
const WORDS_MOST: usize = 8192;

/// What a sprout says that its lane is told: its words, the cell its
/// work comes from and the quest it names.
type Said<'a> = (String, Option<&'a str>, Option<&'a str>);

/// What `asked` says that its lane is told, its words joined and
/// trimmed, each held to what a sprout may say at a socket of the
/// node of `realm` on `machine`.
///
/// # Errors
///
/// When it says no words, more than [`WORDS_MOST`] bytes of them, an
/// asker, a fence other than the strict one, a cell that is none, a
/// quest that is no id, or more taints or a
/// longer one than a sprout may name ([`keys_refused`]): in the
/// words its asker hears, of which the log says its line
/// ([`RefusedAt::said`]).
pub(super) fn judged<'a>(
    asked: &'a Sprouting,
    realm: &str,
    machine: &str,
) -> Result<Said<'a>, String> {
    read(asked, realm, machine).map_err(|(why, in_its_place)| {
        RefusedAt::Worker.say(in_its_place.unwrap_or(&why));
        why
    })
}

/// A refusal as its asker hears it, beside the clause the log says
/// in its place where it says a typed word back.
type Refused = (String, Option<&'static str>);

/// As [`judged`] reads it, or what refuses it.
fn read<'a>(asked: &'a Sprouting, realm: &str, machine: &str) -> Result<Said<'a>, Refused> {
    let words = asked.words.join(" ");
    let words = words.trim();
    if words.is_empty() {
        let none = "a sprout of no words starts nothing: say what the lane is for";
        return Err((none.to_owned(), None));
    }
    if words.len() > WORDS_MOST {
        let long = format!(
            "a sprout's words may be {WORDS_MOST} bytes at most and these are {}, so nothing \
             was started: say what the lane is for in fewer, with `mycelium --realm {} sprout \
             -- WORDS`",
            words.len(),
            realm
        );
        return Err((long, None));
    }
    // Who asks here is the hold's to prove, never a key's to say.
    if asked.asker.is_some() {
        let said = format!(
            "a sprout at a worker socket names no asker, since the node here knows who asks \
             by its hold, so nothing was started: ask again without it, as `mycelium --realm \
             {realm} sprout -- WORDS`"
        );
        return Err((said, None));
    }
    // A word that could loosen a lane is no word a sprout says.
    if asked.fence.as_deref().is_some_and(|fence| fence != STRICT) {
        let other = format!(
            "{machine} starts a sprout in the strict fence or in its asker's, never a \
             looser one, so nothing was started: ask again with --fence strict or without \
             the option"
        );
        return Err((other, None));
    }
    // Told to the lane in a command it runs, so held to a cell's name.
    let from = asked.from.as_deref().map(origin_cell).transpose();
    let from = from.map_err(|why| (why, Some(RefusedAt::NO_CELL)))?;
    let quest = asked.quest.as_deref();
    let quest = quest.map(|quest| a_quests_id(quest, realm)).transpose();
    let quest = quest.map_err(|why| (why, Some(RefusedAt::NO_QUEST)))?;
    keys_refused(&asked.tolerates, realm).map_or(Ok(()), |why| Err((why, None)))?;
    Ok((words.to_owned(), from, quest))
}
