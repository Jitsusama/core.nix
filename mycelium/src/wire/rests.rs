//! Which machines a node would let its link with rest, and what keeps
//! each link, as a socket answers an ask for its rests, with how many
//! looks its link with each made at what it shares.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// How many looks a link made, by a name of what each was.
type Looks = BTreeMap<String, u64>;

/// Which of the machines a node links itself it would let its link
/// with rest, as it judges now ([`super::Request::Rests`]). Nothing
/// rests by it: it is the judgement, said so it is read before
/// anything acts on it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rests {
    /// The whole in a line a person reads.
    pub says: String,
    /// What the node weighed of each machine, by the names
    /// [`Rest::keeps`] says them under. What a node doesn't name here
    /// it never asked of any machine, so a machine nothing keeps is
    /// one none of these keeps, and unknown in all else.
    #[serde(default)]
    pub weighs: Vec<String>,
    /// Each machine whose claim the node's own process holds now, in
    /// the order of their names, as [`super::Business::linked`] names
    /// them.
    pub machines: Vec<Rest>,
    /// How many looks the node's own link with each of those
    /// machines made at what the node shares, by the machine's
    /// name and, under it, by a name of what each look was
    /// ([`crate::share::exchange::Places::looks_linked`]): no more
    /// machines than the node links, and a handful of names each.
    /// They are counts, and weigh nothing of whether a link rests;
    /// they are kept in memory alone, so a node started again
    /// counts from nothing. A machine no such look was made with
    /// is left out, and the whole where no look was counted, as at
    /// a node that shares nothing. The names are open: one a later
    /// node says is kept as any other. Read whole or not at all
    /// ([`looks_read`]), so a judgement is never lost to a count.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "looks_read"
    )]
    pub link_looks: BTreeMap<String, Looks>,
}

/// Reads what an answer says of its links' looks, whatever its
/// shape: an object that holds, by each machine's name, an object
/// of counts, and anything else, misshapen in any part, as not
/// said. The counts ride on an answer whose cargo is a judgement,
/// so no shape of them costs a reader the rest of it.
fn looks_read<'de, D: Deserializer<'de>>(said: D) -> Result<BTreeMap<String, Looks>, D::Error> {
    let Value::Object(said) = crate::heard::word(said)? else {
        return Ok(BTreeMap::new());
    };
    let counts = |looks: &Value| -> Option<Looks> {
        let named = looks.as_object()?.iter();
        named
            .map(|(name, count)| Some((name.clone(), count.as_u64()?)))
            .collect()
    };
    let read: Option<BTreeMap<String, Looks>> = said
        .iter()
        .map(|(machine, looks)| Some((machine.clone(), counts(looks)?)))
        .collect();
    Ok(read.unwrap_or_default())
}

/// A machine a node links itself, and what keeps the node's link
/// with it from resting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rest {
    /// Its name.
    pub machine: String,
    /// What keeps its link, each by a name of [`Rest::WEIGHS`], in
    /// that order; left out where nothing weighed does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keeps: Vec<String>,
    /// Whether its link would rest by all that was weighed: said, and
    /// never read from `keeps` being left out, so a reader that loses
    /// a word of `keeps` reads no machine as one to rest. Left out
    /// where it wouldn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rests: bool,
    /// How many machines beside it name it as one their own link stands
    /// with ([`crate::facts::Machine::stands`]), counting only a
    /// worker of the node's that the node links itself and hears,
    /// and whose own link the node keeps for what is on it or as
    /// ground; left out where none does, and of a machine that is no
    /// worker of the node's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named_by: Option<usize>,
}

impl Rest {
    /// What this build weighs of a machine before its link would
    /// rest, by the names [`Rest::keeps`] says them under, in the
    /// order they are said: `lasting`, it is no worker of the node's;
    /// `sessions`, the node holds a session there that hasn't ended;
    /// `parked`, it holds one that ended and stands still; `unheard`,
    /// the machine's own word of itself isn't fresh; `holds`, its
    /// node holds a program running or hasn't said; `runs`, its
    /// harness has a heavy run running or waiting; `untold`, it says
    /// none of its harness's runs; `leaving`, it declares a leaving
    /// it means; `tells`, it tells the node of a session on a
    /// machine the node links none of; `starting`, a start the node
    /// placed is on its way there; `handed`, a run the node handed
    /// on runs there; `carries`, a carry the node asked has it in
    /// hand; `unnamed`, no machine beside it names it; `ground`, it is one
    /// of the few machines kept linked so that work has somewhere to land.
    pub const WEIGHS: [&'static str; 14] = [
        "lasting", "sessions", "parked", "unheard", "holds", "runs", "untold", "leaving", "tells",
        "starting", "handed", "carries", "unnamed", "ground",
    ];
}
