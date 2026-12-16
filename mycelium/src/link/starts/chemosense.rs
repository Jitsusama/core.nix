//! The asking of a chemosense of another machine, through the link
//! reaching it, and the bounds its answer is held to: the other end
//! chooses what it says, and a session reads it as that machine's
//! own records.

use std::time::Duration;

use super::{Asked, Asks};
use crate::declared::escaped;
use crate::forage;
pub use crate::link::asks::chemosense::Sought;
use crate::link::hyphae::chemosense::MOST_WRITTEN;
use crate::wire::{Chemosense, OneMachine, OneSaid, Reply, Response, Row};

/// How many letters of why a machine answered no chemosense its
/// asker is shown.
const WHY_SHOWN: usize = 200;

/// The most bytes a document's name holds, as a file's does.
const NAME_BYTES: usize = 255;

impl Asks {
    /// Asks `machine` which of its quests say the words `sought`
    /// says, through the link reaching it, waiting `within` and no
    /// longer: what its node said of its own records, where that is
    /// an answer to the ask and inside its bounds ([`held_to`]).
    /// It is asked once and of no other machine.
    ///
    /// # Errors
    ///
    /// Why `machine` said nothing, on one line of at most
    /// [`WHY_SHOWN`] letters: no link reaches it, its end is from
    /// before the ask, it refused, it gave no answer `within`, or
    /// its answer was past a bound, which is never cut.
    pub async fn chemosense_within(
        &self,
        machine: &str,
        sought: Sought,
        within: Duration,
    ) -> Result<OneSaid, String> {
        let asked = sought.asked.clone();
        let sent = self
            .send(machine, Asked::Chemosense(sought), Some(within))
            .await;
        let said = sent
            .map_err(|unsent| unsent.why)
            .and_then(|said| held_to(machine, &asked, said));
        said.map_err(|why| forage::one_line(&why).chars().take(WHY_SHOWN).collect())
    }
}

/// What `machine` said of its own records in `said`, its answer to
/// `asked`, where it keeps every bound: one machine's answer and no
/// more, which says what it said and no why beside it, at most the
/// rows asked, each row's quest shaped as an id,
/// its title, document and passage on one line with no letter a
/// node writes as a blank and no longer than a node writes them, as
/// many counts of words as words were asked at the most, every
/// count one a `u32` holds, and the whole no longer written
/// than a link answers it in ([`MOST_WRITTEN`]).
///
/// # Errors
///
/// Its refusal as it said it, or that its answer was none to the ask
/// or past a bound: the answer is then left out whole.
fn held_to(machine: &str, asked: &Chemosense, said: Reply) -> Result<OneSaid, String> {
    let said = match said {
        Ok(Response::Chemosense(said)) => said,
        Ok(_) => {
            return Err(format!(
                "{machine} answered a chemosense as none is answered"
            ));
        }
        Err(why) => return Err(why),
    };
    let past = || format!("{machine} answered a chemosense past its bounds, so none of it is said");
    let written = serde_json::to_string(&said).map_or(usize::MAX, |written| written.len());
    let mut machines = said.machines;
    let Some(own) = machines.pop().and_then(OneMachine::only_said) else {
        return Err(past());
    };
    let counts = [own.more, own.kept_home, own.unread, own.quests];
    let counted = (counts.iter().chain(&own.saying)).all(|count| u32::try_from(*count).is_ok());
    let most = usize::try_from(asked.most).unwrap_or(usize::MAX);
    let kept = machines.is_empty()
        && written <= MOST_WRITTEN
        && own.rows.len() <= most
        && own.rows.iter().all(bounded)
        && own.saying.len() <= asked.words.len()
        && counted;
    if kept { Ok(own) } else { Err(past()) }
}

/// Whether `row` is one a node of this build could have written.
fn bounded(row: &Row) -> bool {
    let line = |text: &str, most: usize| text.chars().count() <= most && !text.chars().any(escaped);
    forage::is_quest_id(&row.quest)
        && (row.title.as_deref()).is_none_or(|title| line(title, Row::TITLE))
        && !row.document.is_empty()
        && row.document.len() <= NAME_BYTES
        && line(&row.document, NAME_BYTES)
        && line(&row.passage, Row::PASSAGE)
}
