//! What an end says beside a session's presence of its holds, which
//! only its machine's node knows: the holds it stood in before the
//! one it is held by now, and how bringing it back after a boot
//! stands.
//!
//! A window keeps the id of the hold it joined. On 10 December 2026
//! the person's buffers of sessions on another machine could not be
//! opened after that machine booted: each named a hold the boot had
//! ended, and only that machine's own row of the session said which
//! hold stood in its place. So the two cross beside the presence, as
//! fields of its frame and never of its body, since they are a
//! node's word and no session's. The hearing end lays them in the
//! body it keeps under the link's own names
//! ([`mesh::HELD_BEFORE_AS`], [`mesh::RETURNING_AS`]), in place of
//! anything the presence says of itself, as it lays the held id.
//!
//! What is heard is held to what a node says of its own machine.
//! The holds before are kept only of a session the frame says is
//! held, each an id a hold could have, the hold it is held by never
//! among them, none twice, and at most [`BEFORE_MOST`], the first
//! said being the newest. A return is kept without the sentence its
//! node's log has, which stays on its machine, and only where the
//! hold a boot ended it in is an id a hold could have; the hold
//! that resumes it is left out where it is none, and its reason
//! where it is no one line of [`WHY_MOST`] at most. Anything else
//! is read as none said: it costs the word and never the presence.
//!
//! What it grants: nothing. A machine names only holds of its own,
//! and a join of the hold a row names meets that machine's judge as
//! any join does, so a worker's word of them is kept as any end's
//! is, where its word of a starter is not. A return heard is drawn
//! and never weighed: no judge, look or placement here reads it.

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::hold;
use crate::mesh;
use crate::record::Returning;

/// The most holds kept of those a far end says a session stood in
/// before, which is the most a node says of its own
/// (`held_before::BEFORE_MOST` in [`crate::node`]).
pub(super) const BEFORE_MOST: usize = 8;

/// The longest reason kept of a return, in bytes: a line a person
/// reads cold.
pub(super) const WHY_MOST: usize = 240;

/// What a frame says of a session's holds beside its presence.
#[derive(Debug)]
pub(super) struct Before {
    /// The holds it stood in before, newest first.
    pub(super) held_before: Vec<String>,
    /// How bringing it back stands.
    pub(super) returning: Option<Box<Returning>>,
}

impl Before {
    /// Lays in `fields`, a presence's body, what this holds of a
    /// session the frame says is held as `held`, under the link's
    /// own names and in place of anything the body says under them,
    /// each held to what a node says (see the module).
    pub(super) fn laid(self, fields: &mut Map<String, Value>, held: Option<&str>) {
        fields.remove(mesh::HELD_BEFORE_AS);
        fields.remove(mesh::RETURNING_AS);
        let mut before: Vec<String> = Vec::new();
        for id in self.held_before {
            let stands = held.is_some_and(|held| held != id);
            if stands && hold::is_an_id(&id) && !before.contains(&id) && before.len() < BEFORE_MOST
            {
                before.push(id);
            }
        }
        if !before.is_empty() {
            let before = before.into_iter().map(Value::String).collect();
            fields.insert(mesh::HELD_BEFORE_AS.to_owned(), Value::Array(before));
        }
        let returning = self.returning.and_then(|returning| kept(*returning));
        let returning = returning.map(serde_json::to_value);
        if let Some(Ok(returning)) = returning {
            fields.insert(mesh::RETURNING_AS.to_owned(), returning);
        }
    }

    /// What the link laid in `body`, a presence it kept
    /// ([`Self::laid`]), to say again as it was.
    pub(super) fn stamped_in(body: &Value) -> Self {
        let held_before = body.get(mesh::HELD_BEFORE_AS).and_then(Value::as_array);
        let returning = body
            .get(mesh::RETURNING_AS)
            .and_then(|said| serde_json::from_value(said.clone()).ok());
        Self {
            held_before: held_before
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            returning,
        }
    }
}

/// `returning` as it is kept: without its node's own sentence, and
/// none where the hold a boot ended it in is no id a hold could
/// have. The hold that resumes it is left out where it is no such
/// id, and a reason that is no one line of [`WHY_MOST`] at most.
fn kept(returning: Returning) -> Option<Returning> {
    if !hold::is_an_id(&returning.was) {
        return None;
    }
    let read = |why: &String| why.len() <= WHY_MOST && !why.chars().any(char::is_control);
    Some(Returning {
        hold: returning.hold.filter(|id| hold::is_an_id(id)),
        why: returning.why.filter(read),
        said: None,
        ..returning
    })
}

/// The holds a frame says a session stood in before, read so that a
/// shape this build can't read costs the word and not the frame:
/// anything but a list is none, and anything in it but a string is
/// left out.
pub(super) fn ids_read<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    let Value::Array(ids) = Value::deserialize(from)? else {
        return Ok(Vec::new());
    };
    let said = |id| {
        if let Value::String(id) = id {
            Some(id)
        } else {
            None
        }
    };
    Ok(ids.into_iter().filter_map(said).collect())
}

/// How a frame says a session's return stands, read so that a shape
/// this build can't read is none said.
pub(super) fn returning_read<'de, D: serde::Deserializer<'de>>(
    from: D,
) -> Result<Option<Box<Returning>>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(from)?).ok())
}
