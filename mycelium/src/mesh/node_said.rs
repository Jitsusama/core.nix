//! What a presence carried from another machine says that
//! machine's node says of its session, as the link that sent it
//! wrote it there: how its return after a boot stands, and that it
//! is a rehearsal. Each is the node's word and never the session's,
//! so [`super::session`] reads them only of a presence that names
//! another machine.

use serde::Deserialize;
use serde_json::Value;

use super::words::{REHEARSAL_AS, RETURNING_AS};
use crate::record::Returning;

/// What `body`, a presence carried from another machine, says that
/// machine's node says of its session's return after a boot: none
/// where it reads as none, or the hold the boot ended it in is
/// shaped as no hold's id. The hold that resumes it is left out
/// where it is shaped as none, why is one line cut to
/// [`super::WHY_MOST`] bytes, and the node's own sentence is never
/// read: it is for a hand on that machine. Nor is who begins it, why
/// or the fence it ran in: those are for one that begins sessions on
/// that machine, and a presence another machine wrote is believed
/// of none. To be drawn and never weighed.
pub(super) fn returning(body: &Value) -> Option<Box<Returning>> {
    let said = Returning::deserialize(body.get(RETURNING_AS)?).ok()?;
    if !crate::hold::is_an_id(&said.was) {
        return None;
    }
    let why = said.why.map(|why| {
        let line: String = why.chars().filter(|letter| !letter.is_control()).collect();
        let most = super::WHY_MOST.min(line.len());
        let end = (0..=most).rev().find(|at| line.is_char_boundary(*at));
        line[..end.unwrap_or_default()].to_owned()
    });
    Some(Box::new(Returning {
        hold: said.hold.filter(|id| crate::hold::is_an_id(id)),
        why,
        said: None,
        begins: None,
        cause: None,
        ran: None,
        ..said
    }))
}

/// Whether `body`, a presence carried from another machine, says
/// that machine's node keeps its session as a rehearsal
/// ([`REHEARSAL_AS`]): only where it says `true`. Any other shape is
/// none said, so a word a link wrote wrong shows the session's
/// wants, and hides none.
pub(super) fn a_rehearsal(body: &Value) -> bool {
    body.get(REHEARSAL_AS) == Some(&Value::Bool(true))
}
