//! Which node empties a machine, as the machine's own node says it:
//! how the word is read.
//!
//! A machine that nodes ask to empty takes one of them and says its
//! machine's name here, for as long as that node asks and is heard
//! (`crate::node::stops_starts::emptied_by`). Every node that would
//! empty the machine, or stop it, reads the word in the machine's
//! own record, which each of them is told by its own link with the
//! machine: so two that don't hear each other still read one name,
//! and only the node named moves the machine's sessions. It is the
//! machine's own word, as all it says of itself is, and holds
//! nodes back and nothing else: no node acts on a machine because
//! it is named, only where it would have acted and is. Measuring
//! leaves it unsaid, and so does a node too old to say.

use crate::node::demand::names_a_machine;

/// Which machine's node one takes as its emptier, as its own node
/// said it ([`super::Machine::emptied_by`]), or none where the word
/// could be no machine's name: so a newer node's word costs its
/// record only this, and what can't be read is never taken as a
/// name.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    Ok(match crate::heard::misread::word("emptied_by", said)? {
        serde_json::Value::String(name) if names_a_machine(&name) => Some(name),
        other => {
            crate::heard::misread::lost("emptied_by", &other);
            None
        }
    })
}
