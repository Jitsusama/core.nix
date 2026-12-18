//! An update a session asks through the worker socket, of the machine
//! it runs on: an ask of that machine's follower
//! ([`crate::follow::asked`]), never a take of the node's own. The
//! record the follower laid names the build and the node judges it at
//! the take, as at any pass; the session names none. A machine with
//! no follower, another machine, and a hold that has said strict
//! since it connected are each refused, in words that name the
//! machine first and end on a way that works.

use serde_json::Value;

use super::super::super::Shared;
use super::{still, told};
use crate::declared::Kind;
use crate::follow::asked::{laid, stands};
use crate::store::Store;
use crate::take::pointed;

/// The longest a refusal is, a tail cut to it.
const MOST: usize = 239;

/// What the session in `held`, a hold judged to run in the fence
/// `kind` as it connected, is answered for asking `machine`'s update:
/// what its follower was asked of the judged build, or why nothing
/// was asked.
pub(super) fn asked<S: Store>(
    shared: &Shared<S>,
    (held, kind): (&str, Kind),
    machine: &str,
) -> Result<Value, String> {
    let here = &shared.machine;
    if machine != here {
        return Err(format!(
            "{machine} is asked no update through {here}'s worker socket, which asks its own \
             machine's follower alone: ask it in a session on {machine}"
        ));
    }
    if !still(shared, held, kind) {
        return Err(format!(
            "{here} takes no update from {held}, which has run strictly fenced since it \
             connected: say what the work needs to the cell that started this session, or to \
             the person where none did"
        ));
    }
    let follower = shared
        .follower
        .as_deref()
        .filter(|follower| follower.stands());
    let Some(follower) = follower else {
        return Err(format!(
            "{here} has no follower a session's ask reaches, so nothing is updated here: ask \
             `mycelium update {here}` from a session there outside every fence, or at the \
             person's own login"
        ));
    };
    let record = follower.judged().map_err(|why| {
        told(format!(
            "{held} asked {here}'s update, and {here}'s follower laid no record: {why}"
        ));
        let refused = format!(
            "{here} has no record of a judged build to take, so its follower is asked nothing: \
             ask again once its next pass has laid one. Its follower said: "
        );
        within(refused, &why)
    })?;
    let builds = &shared.builds;
    let runs = pointed::named(&builds.links)
        .or_else(|| builds.own.clone())
        .or_else(|| crate::follow::build(&builds.runs));
    if runs.as_deref() == Some(record.path.as_path()) {
        return Ok(serde_json::json!(stands(&record)));
    }
    let (ask, sha) = (follower.ask.display(), &record.sha);
    let now = jiff::Timestamp::now().as_second();
    follower.ask(held, now).map_err(|error| {
        told(format!(
            "{held} asked {here}'s update, and its ask wasn't laid at {ask}: {error}"
        ));
        let refused = format!(
            "{here} couldn't lay its ask, so its follower goes at its own pace: ask again, and \
             where it fails the same way tell this session's starter, or else the person. It \
             failed: "
        );
        within(refused, &error.to_string())
    })?;
    told(format!(
        "{held} asked {here}'s follower to take {sha} now, its ask laid at {ask}"
    ));
    let why = format!(
        "{here}'s follower is asked to take it at its next pass, past its waits; {here}'s \
         `taken` fact says how that ends"
    );
    Ok(serde_json::json!(laid(&record, why)))
}

/// `refused` with as much of `tail` after it as leaves the whole no
/// longer than a refusal is ([`MOST`]), cut between two letters.
fn within(mut refused: String, tail: &str) -> String {
    for letter in tail.chars() {
        if refused.len() + letter.len_utf8() > MOST {
            break;
        }
        refused.push(letter);
    }
    refused
}
