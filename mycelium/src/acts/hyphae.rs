//! The hyphae an act runs for, where its machine names any
//! (`hyphae`): the ids a row may name, whether a session's hypha is
//! one of them, and what refuses a session of any other.
//!
//! The steward's term on the acts that read the
//! person's things for cells on other machines: only the cells named
//! may ask. The hypha judged is the one the declaring machine's node
//! holds of the asking session, which is what that session's own
//! node says of it. So this is a filter and no proof: it keeps an
//! act from the sessions it wasn't declared for, and holds nothing
//! against a node that says otherwise of its own session. No act is
//! declared whose harm depends on who asked.

use crate::share::ledger::is_quest;

/// The two words a hypha's id opens with: the one its tool says, and
/// the older one a session's presence may still say.
const OPENS: [&str; 2] = ["HYPH", "QEST"];

/// What follows the word `id` opens with, where it opens with one a
/// hypha's id does: its date and its six letters, by which two ids
/// are the same hypha's whichever word each opens with.
fn rest(id: &str) -> Option<&str> {
    let (opens, rest) = id.split_once('-')?;
    OPENS.contains(&opens).then_some(rest)
}

/// Whether `id` is a hypha's: one of the words such an id opens
/// with, a date and six letters or digits.
#[must_use]
pub fn is_id(id: &str) -> bool {
    rest(id).is_some_and(|rest| is_quest(&format!("QEST-{rest}")))
}

/// Whether `named`, the hyphae a row names, are none or hold what is
/// no hypha's id: such a row runs for no one.
pub(super) fn unnamed(named: &[String]) -> bool {
    named.is_empty() || !named.iter().all(|id| is_id(id))
}

/// What refuses the act `name` on `machine` whose row names the
/// hyphae it runs for and names none, or what is no id ([`unnamed`]):
/// what would mend it, whose that is and who is told.
pub(super) fn refuses_all(machine: &str, name: &str) -> String {
    format!(
        "{machine}'s act {name} names the hyphae it runs for, and what it names is none \
         or no hypha's id, so it is run for no one. What mends it is its declaration \
         naming each by its id, as QEST-20261216-AAAAAA, or leaving \"hyphae\" out, in \
         {machine}'s configuration, which is for whoever keeps {machine} to bring about. \
         No ask runs {name} there until then: {}",
        super::TELLS
    )
}

/// The first of `named` as a refusal says them, and how many more
/// there are: a long declaration fills no refusal.
fn listed(named: &[String]) -> String {
    match named {
        [] => "none".to_owned(),
        [one] => one.clone(),
        [first, more @ ..] => format!("{first} and {} more", more.len()),
    }
}

/// Lets a session of the hypha `theirs` ask the act `name` that
/// `machine` declares for the hyphae `named`, where it is one of
/// them, an id the same under either word it opens with.
///
/// # Errors
///
/// Where it is none of them, or no hypha's id, or the node holds
/// none of that session (`theirs` is nothing): machine first, the
/// hyphae the act runs for, the session's own where one is held, and
/// what mends it.
pub fn lets(
    machine: &str,
    name: &str,
    named: &[String],
    theirs: Option<&str>,
) -> Result<(), String> {
    let theirs = theirs.filter(|id| is_id(id));
    let same = |id: &String| rest(id).is_some() && rest(id) == theirs.and_then(rest);
    if named.iter().any(same) {
        return Ok(());
    }
    let only = format!(
        "{machine} runs {name} only for sessions of {}",
        listed(named)
    );
    Err(match theirs {
        Some(theirs) => format!(
            "{only}, and yours is of {theirs}. Ask it from a session of one of those, or \
             have its declaration there name yours"
        ),
        None => format!(
            "{only}, and its node holds no hypha of yours. Ask it from a session of one \
             of those"
        ),
    })
}
