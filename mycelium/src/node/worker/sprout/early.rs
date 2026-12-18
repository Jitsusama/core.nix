//! What a worker socket holds a sprout to before it reads who asks:
//! its words, the cell its work comes from, the quest it names, the
//! id it names for its quest to be made under, the gift it asks of
//! that quest, why it says its session stays beside a quest, and the
//! taints it says its work tolerates. One refused here costs no
//! reading of a hold, and the node's log says a line of it, since no
//! line after would.

use super::asked::{Named, Sprouting, a_quests_id};
use crate::sprout::{RefusedAt, keys_refused, made_as, origin_cell};

/// The most bytes of words a sprout takes: a page of what to do, not a
/// file sent as one.
const WORDS_MOST: usize = 8192;

/// What a sprout says that its lane is told: its words, and what it
/// names beside them ([`Named`]).
type Said<'a> = (String, Named<'a>);

/// What `asked` says that its lane is told, its words joined and
/// trimmed, each held to what a sprout may say at a socket of the
/// node of the realm and the machine `at` names.
///
/// # Errors
///
/// When it says no words, more than [`WORDS_MOST`] bytes of them, an
/// asker, a fence other than the strict one, a cell that is none, a
/// quest that is no id, an id for its quest to be made under that it
/// may not name ([`made_as`]), a gift of no quest ([`gives_unnamed`]),
/// why its session stays beside a quest ([`stays_unseeded`]),
/// or more taints or a longer one than a
/// sprout may name ([`keys_refused`]): in the words its asker hears,
/// of which the log says its line ([`RefusedAt::said`]).
pub(super) fn judged<'a>(asked: &'a Sprouting, at: (&str, &str)) -> Result<Said<'a>, String> {
    read(asked, at).map_err(|(why, in_its_place)| {
        RefusedAt::Worker.say(in_its_place.unwrap_or(&why));
        why
    })
}

/// What refuses a sprout on `here` that asks a gift, `give`, and
/// names no `quest` to give: the word asks that the machine its
/// lane lands on be given the hypha `quest` names, and means
/// nothing without one.
fn gives_unnamed(quest: Option<&str>, give: bool, here: &str) -> Option<String> {
    (give && quest.is_none()).then(|| {
        format!(
            "{here} takes `give` on a sprout only with `quest`, the hypha it gives, so nothing \
             was started: name the hypha or leave `give` out"
        )
    })
}

/// What refuses a sprout on `here` that says why its session
/// `stays` and names the `quest` its lane works: such a lane makes
/// no hypha, so it is handed no seed, and a seed alone carries the
/// why. Started all the same, its session would be carried off its
/// machine as any other is, which is what the word is said to
/// prevent.
fn stays_unseeded(quest: Option<&str>, stays: bool, here: &str) -> Option<String> {
    (stays && quest.is_some()).then(|| {
        format!(
            "{here} hands a lane that names the hypha it works on no seed, and only a seed \
             says why its session stays, so nothing was started: leave `quest` out, its \
             session making a hypha of its own, or leave `stays` out"
        )
    })
}

/// A refusal as its asker hears it, beside the clause the log says
/// in its place where it says a typed word back.
type Refused = (String, Option<&'static str>);

/// As [`judged`] reads it, or what refuses it.
fn read<'a>(asked: &'a Sprouting, (realm, here): (&str, &str)) -> Result<Said<'a>, Refused> {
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
    if let Some(other) = crate::node::sprouted::looser_refused(asked.fence.as_deref(), here) {
        return Err((other, None));
    }
    // Told to the lane in a command it runs, so held to a cell's name.
    let from = asked.from.as_deref().map(origin_cell).transpose();
    let from = from.map_err(|why| (why, Some(RefusedAt::NO_CELL)))?;
    let quest = asked.quest.as_deref();
    let quest = quest.map(|quest| a_quests_id(quest, realm)).transpose();
    let quest = quest.map_err(|why| (why, Some(RefusedAt::NO_QUEST)))?;
    // Laid in the seed its lane is handed, so held as the node's own
    // socket holds it, and refused in that socket's words.
    let under = made_as(quest, asked.quest_as.as_deref(), here);
    let under = under.map_err(|why| (why, Some(RefusedAt::NOT_MADE_AS)))?;
    gives_unnamed(quest, asked.give, here).map_or(Ok(()), |why| Err((why, None)))?;
    let unseeded = stays_unseeded(quest, asked.stays.is_some(), here);
    unseeded.map_or(Ok(()), |why| Err((why, None)))?;
    keys_refused(&asked.tolerates, realm).map_or(Ok(()), |why| Err((why, None)))?;
    Ok((words.to_owned(), (from, quest, under)))
}
