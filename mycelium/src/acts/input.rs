//! The input an act is fed of whoever asks it, where its machine
//! says it is fed any (`takes.input`): the most bytes a row may
//! name, what holds an ask's count to them, and what refuses every
//! other.
//!
//! Cloud machines are to have the same access as the person's own. A
//! session on a worker machine posts a review through the machine
//! that holds the sign-in, and a review is no one word
//! ([`super::takes`]): it goes as the act's standard input, by the
//! road a fed run's input takes ([`crate::run::fed`]). The node that
//! declares the row judges the count its ask says before anything
//! runs or a byte is read. Input is never dropped: an act that is
//! fed none refuses the ask that says some follows, and a node from
//! before the key runs a row that says it for no ask.

use super::TELLS;
use super::takes::Takes;
use crate::run::fed::INPUT_MOST;

/// What [`Takes::input`] holds of a row that says the key in no
/// shape ([`most`]): no count a row may name, so it is told from
/// every one that may be.
pub(super) const UNNAMED: u64 = 0;

/// What refuses input from an asker its own node judges strictly
/// fenced: such an asker reads what is not the person's, and an act
/// that is fed acts with it as the person.
pub const STRICT_FEEDS_NONE: &str = "this node judges its asker strictly fenced, and such \
                                     an asker feeds an act no input, since the act may do \
                                     with it what is the person's to do, so nothing is \
                                     asked: ask it from a session fenced looser than strict";

/// What a node from before an act's input refuses a run that says
/// an act and that it is fed with, before anything starts.
const UNFED: &str = "an act takes no input, so nothing was started";

/// The most bytes `said` names, where it is a whole number from 1
/// to the most any run is fed ([`INPUT_MOST`]); none in any other
/// shape.
pub(super) fn most(said: &serde_json::Value) -> Option<u64> {
    said.as_u64().filter(|most| (1..=INPUT_MOST).contains(most))
}

/// What refuses the act `name` on `machine` whose row says the most
/// input it is fed in no shape ([`most`]): what would mend it, whose
/// that is and who is told.
pub(super) fn refuses_all(machine: &str, name: &str) -> String {
    format!(
        "{machine}'s act {name} names the most bytes of input it is fed, and what it \
         names is no whole number from 1 to {INPUT_MOST}, so it is run for no ask. What \
         mends it is its declaration naming one, or leaving \"input\" out of \"takes\", \
         in {machine}'s configuration, which is for whoever keeps {machine} to bring \
         about. No ask runs {name} there until then: {TELLS}"
    )
}

/// Holds the bytes an ask says follow it, `fed`, for the act `name`
/// on `machine`, to what its row `takes`: none for an act that is
/// fed none, and its row's most for one that is. An act that is fed
/// and asked with none reads an empty input: whether to feed it is
/// its asker's.
///
/// # Errors
///
/// Where an ask says input follows for an act that is fed none, or
/// more than its row's most, each ending with the ask that works.
pub fn held(
    machine: &str,
    name: &str,
    takes: Option<&Takes>,
    fed: Option<u64>,
) -> Result<(), String> {
    match (takes.and_then(|takes| takes.input), fed) {
        (_, None) => Ok(()),
        (None, Some(_)) => Err(format!(
            "{machine}'s act {name} takes no input, and this ask says input follows, so \
             nothing is run: ask it without `--input`"
        )),
        (Some(most), Some(bytes)) if bytes <= most => Ok(()),
        (Some(most), Some(bytes)) => Err(format!(
            "{machine}'s act {name} takes {most} bytes of input at most, and this ask's \
             is {bytes}, so nothing is run: feed it {most} bytes or fewer"
        )),
    }
}

/// What refuses a fed act asked on the machine `here` of the machine
/// `to`, where the one judge of what leaves a machine keeps its
/// asker's words on `here`: the run's own refusal with an act's way,
/// since the act is declared on `to` alone and nothing runs it on
/// `here` instead. A person reads it at a terminal.
#[must_use]
pub fn stays(here: &str, to: &str) -> String {
    format!(
        "{here} sends {to} no input of this session: its node finds it on no hypha its \
         realm shares, so its words stay and nothing is asked: ask the act without \
         `--input`",
        to = to.escape_debug()
    )
}

/// What `machine` answers a fed act where its node is from before
/// an act's input, as the link that asked it hands the refusal on.
#[must_use]
pub fn unfed_by(machine: &str) -> String {
    format!("{machine} refused the run: {UNFED}: {TELLS}")
}

/// What an asker reads in place of that refusal ([`unfed_by`]): no
/// ask mends it, so it says what would, whose that is to bring
/// about, and who is told.
#[must_use]
pub fn older(machine: &str) -> String {
    format!(
        "{machine}'s node is from before an act's input, so nothing ran there. What \
         mends it is a build of mycelium there that feeds an act its input, which is for \
         whoever keeps {machine} to bring about. No ask feeds an act there until then: \
         {TELLS}"
    )
}
