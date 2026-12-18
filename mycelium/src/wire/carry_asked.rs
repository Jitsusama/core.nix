//! A carry of a machine's sessions that a program asks, or the cell
//! that started them, and who asks it, which `../wire.rs` keeps apart
//! from itself for its length.

use serde::{Deserialize, Deserializer, Serialize};

/// Who asks a carry the person didn't, and why: a program on the
/// machine that made an agents' machine, or the one a machine names
/// as its emptier, by the unit it runs in; or, where `starter` is
/// said, the cell that started the lane carried.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByAProgram {
    /// The unit the program runs in, as its machine's node told it:
    /// of a starter, the hold its cell asks from, which is the unit
    /// that cell runs in, as its node read it of the kernel.
    pub unit: String,
    /// Why it asks, in its own words.
    pub why: String,
    /// How long its order stands, or that it takes one back. A
    /// starter's says neither: one that does is refused whole.
    #[serde(flatten)]
    pub standing: crate::carry::Standing,
    /// The cell that started the lane and asks its carry, where one
    /// does. It says by whose word the carry is asked, so it is left
    /// out by every other asker and never read as left out where it
    /// is said in another shape: `null` is refused as any other is.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "a_starter"
    )]
    pub starter: Option<Starter>,
}

/// The cell that asks the carry of a lane it started
/// ([`ByAProgram::starter`]), and the hold that lane stands in on
/// the machine asked. A key it doesn't know is refused, since one
/// could change by whose word the carry is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Starter {
    /// The cell's address: 1 to [`super::marked::ADDRESS_MOST`]
    /// letters and digits.
    pub cell: String,
    /// The hold the lane stands in, by its id, as the asking node
    /// followed it: one a holder could have
    /// ([`crate::hold::is_an_id`]), 1 to 64 letters and digits.
    pub held: String,
}

/// Reads a `starter` that is said: an object of its two words, whole
/// and within their bounds, or the ask is refused; a list of the two
/// is no object. The key left out never comes here.
fn a_starter<'de, D: Deserializer<'de>>(said: D) -> Result<Option<Starter>, D::Error> {
    let said = crate::heard::word(said)?;
    let starter = said
        .is_object()
        .then(|| Starter::deserialize(&said).ok())
        .flatten();
    let within = |one: &Starter| {
        let cell = serde_json::Value::String(one.cell.clone());
        super::marked::address(&cell).is_some() && crate::hold::is_an_id(&one.held)
    };
    let Some(starter) = starter.filter(within) else {
        let most = super::marked::ADDRESS_MOST;
        return Err(serde::de::Error::custom(format!(
            "`starter` names the cell that asks, 1 to {most} letters and digits, and the hold \
             its lane stands in, 1 to 64, and this names neither so"
        )));
    };
    Ok(Some(starter))
}

impl ByAProgram {
    /// Why the machine `here` takes none of this as a program's
    /// carry ([`super::Request::CarryAsked`]), if it takes none: it
    /// names a starter, whose carry is a request of its own
    /// ([`CarryStart`]), so the word reaches no node under a request
    /// that would carry it on its maker's word.
    #[must_use]
    pub fn no_programs(&self, here: &str) -> Option<String> {
        self.starter.as_ref()?;
        Some(format!(
            "{here} was asked a program's carry that names a lane's starter, which is no \
             program's, so nothing was asked: that session's node asks it over its link, as \
             `CarryStart`"
        ))
    }
}

/// A carry a program on this machine's maker asks
/// ([`super::Request::CarryAsked`]): carry the one session of a
/// hypha that stands on this machine to a machine beside it. A
/// machine takes this only from the machine that made it, over a
/// link its key proved: the end of that link hands it to the
/// machine's node, saying which machine asked as `from`, and the
/// node believes that word as it believes a mark asked laid or
/// lifted ([`super::Request::Stays`]). The node tells the session,
/// keeps the carry as ordered by its own name and carries it on, or
/// refuses it with the session told nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarryAsked {
    /// The quest whose session is carried.
    pub quest: String,
    /// The machine beside this one it goes to.
    pub to: String,
    /// The machine whose program asks, as its link's end here says.
    pub from: String,
    /// The unit that program runs in, why it asks and for how long.
    #[serde(flatten)]
    pub asked: ByAProgram,
}

/// The carry of a lane here that the cell that started it asks
/// ([`super::Request::CarryStart`]), as the end of the link from the
/// machine that cell stands on hands it to this machine's node. It
/// says no order that stands and takes none back: a key it doesn't
/// know is refused, those two among them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarryStart {
    /// The hypha the lane's session works, as the asking node
    /// hears it: carried only where this machine's own reading of
    /// the hold named says the same.
    pub quest: String,
    /// The machine beside this one it goes to.
    pub to: String,
    /// The machine the cell asks from, as its link's end here says.
    pub from: String,
    /// The hold that cell asks from, the unit it runs in.
    pub unit: String,
    /// Why it asks, in its own words.
    pub why: String,
    /// The cell, and the hold its lane stands in here.
    #[serde(deserialize_with = "a_starter_said")]
    pub starter: Starter,
}

/// Reads the `starter` a [`CarryStart`] must say, within its bounds.
fn a_starter_said<'de, D: Deserializer<'de>>(said: D) -> Result<Starter, D::Error> {
    a_starter(said)?.ok_or_else(|| serde::de::Error::missing_field("starter"))
}
