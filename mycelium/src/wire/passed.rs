//! A pick passed on, as the end of a node's link with the machine
//! the pick was made on hands it to that node, for a session that
//! lives on another machine again; and the words such a node opens
//! with where it handed the pick nowhere for reach.
//!
//! The ask is read as the person's marks are
//! ([`super::marked::Said`]): one of the wrong shape is still the
//! ask, refused in the words this file keeps, which the page of
//! the protocol says too, and never in a parser's.

use serde::Serialize;
use serde_json::{Map, Value};

use super::marked::{self, Shaped};

/// A link's end having its node pass on a pick it heard for a
/// session that lives on another machine than its own, one its
/// node told the other end of by a stub:
/// `{"from", "address", "steer", "on", "checked", "dialled",
/// "surface"}`. `from` is the machine the pick was made on, at
/// the link's other end; `address` is as
/// [`marked::WasSteered`] says it; `steer` is the pick whole, an
/// object kept as it was said under the name a steer gives its
/// words, and read by the node, never here; `on` is the machine
/// the session lives on; `checked` is whether the node of `from`
/// said it saw the person's own login make the pick; `dialled` is
/// whether this end dialled `from` itself, by a line of its node's
/// SSH file that names it; `surface` is as
/// [`marked::SteerCrossed`] says it, left out where none.
///
/// `checked` and `dialled` read as false wherever they aren't said
/// `true`, so one that leaves either out is read and refused by
/// the node as one that says it false is, in the node's words.
///
/// Each word is bounded, and one past its bound is refused whole:
/// `from` and `on` are a machine's name, safe as a folder's and of
/// at most [`marked::MACHINE_MOST`] bytes; `address` is at most
/// [`marked::ADDRESS_MOST`] letters and digits; `steer` is written
/// in at most [`STEER_MOST`] bytes, with nothing in it a record
/// says again to no reader ([`crate::heard::passed_on`]).
///
/// It is answered as a steer is, by the node that passes it on,
/// with the machine the session lives on and nothing more; or
/// refused in words. Where it was handed nowhere, its session's
/// machine out of that node's reach, the words open
/// [`PASSED_NOWHERE`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SteerPassed {
    /// The machine the pick was made on.
    pub from: String,
    /// The address the pick is for.
    pub address: String,
    /// The pick, as a steer says its words.
    pub steer: Map<String, Value>,
    /// The machine its session lives on.
    pub on: String,
    /// Whether the node of `from` saw the person's login make it.
    pub checked: bool,
    /// Whether the end dialled `from` by a line that names it.
    pub dialled: bool,
    /// The surface the node of `from` proved made it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
}

/// The most bytes a passed pick's `steer` is written in, as JSON: a
/// pick says an act, the ask or look it answers, a choice that
/// was shown and who made it, and nothing a person typed.
pub const STEER_MOST: usize = 16 * 1024;

/// What a node opens its refusal of a pick passed on to it with,
/// where it handed the pick nowhere because the machine its
/// session lives on is out of its reach: nothing of the pick was
/// written anywhere, so whoever made it may keep it and make it
/// again as it stands. Why follows. No other refusal of a passed
/// pick opens so, and an end sends its node's words back as they
/// came.
pub const PASSED_NOWHERE: &str = "passed nowhere: ";

/// Why `refused`, a passed pick's refusal as the node that was
/// to pass it on worded it, says it was handed nowhere for reach
/// ([`PASSED_NOWHERE`]), or nothing where it says anything else.
#[must_use]
pub fn passed_nowhere(refused: &str) -> Option<&str> {
    refused.strip_prefix(PASSED_NOWHERE)
}

impl SteerPassed {
    /// Why one that names less than its four words is refused.
    pub const FIELDS: &'static str = "`SteerPassed` names where a pick was made, the address \
                                      and the machine it is for, and the pick, and this \
                                      doesn't: say all four";

    /// Why a `steer` is refused.
    pub const STEER: &'static str = "`steer` is the pick as it was said, an object written in \
                                     at most 16384 bytes, and this isn't one: say the pick the \
                                     link's other end said";

    /// Why an `on` is refused.
    pub const ON: &'static str = "`on` is the machine a passed pick is for, by its name, and \
                                  this is no machine's name: say the machine the session's \
                                  stub names";

    /// The pick `said` is, where it is an object a record says
    /// again, written in no more than [`STEER_MOST`] bytes.
    fn pick(said: &Value) -> Option<Map<String, Value>> {
        let fits = || serde_json::to_vec(said).is_ok_and(|written| written.len() <= STEER_MOST);
        let pick = said.as_object()?;
        (crate::heard::passed_on(said) && fits()).then(|| pick.clone())
    }
}

impl Shaped for SteerPassed {
    fn shaped(said: &Value) -> Result<Self, &'static str> {
        let all = ["from", "address", "steer", "on"];
        let said = marked::all_of(said, &all).ok_or(Self::FIELDS)?;
        let machine = |word: &str| marked::machine(&said[word]);
        let so = |word: &str| said.get(word).and_then(Value::as_bool).unwrap_or(false);
        Ok(Self {
            from: machine("from").ok_or(marked::FROM)?,
            address: marked::address(&said["address"]).ok_or(marked::ADDRESS)?,
            steer: Self::pick(&said["steer"]).ok_or(Self::STEER)?,
            on: machine("on").ok_or(Self::ON)?,
            checked: so("checked"),
            dialled: so("dialled"),
            surface: marked::surface(said.get("surface"))?,
        })
    }
}
