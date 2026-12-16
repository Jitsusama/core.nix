//! Who wrote each change landed, by what the mesh's notes say between
//! them, for asking a change's writer of it (`written`): the writer a
//! lander names, else the merger, unless that one merges for others.

use std::collections::BTreeMap;

use super::{Lines, Note, as_notes, heard, sent_back};
use crate::mesh::Mesh;

/// Who wrote the changes landed in a span, and of whom nothing says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// Each change's writer, by the change.
    pub by: BTreeMap<String, String>,
    /// The sessions taken to merge for others, each once, in order.
    pub gates: Vec<String>,
    /// How many changes of the span such a gate merged and nothing
    /// says the writer of.
    pub unsaid: usize,
}

impl Written {
    /// What the journal says of the gates, where there's one: who was
    /// taken for one, which no note undoes for the days read, and how
    /// many changes that left with no writer.
    #[must_use]
    pub fn journal(&self) -> Option<String> {
        (!self.gates.is_empty()).then(|| {
            format!(
                "cadence: taken to merge for others, by their own word of a change they \
                 merged: {}; changes they merged that nothing says the writer of, left to \
                 their folders' owners: {}",
                self.gates.join(", "),
                self.unsaid
            )
        })
    }
}

/// Who wrote each change landed at `since_ms` or later, from the
/// mesh's `notes`. It is the session a line names in the own words of
/// a session that landed it; else the one the mesh says merged it,
/// unless that session merges for others, which it is known to by its
/// own word alone: somewhere in `notes` it says, of a change it
/// merged, that it was another's. A word of the writer's, or of any
/// session but the merger, makes no gate: one note sent ahead of a
/// merge stripped the merger of every change it merged itself (round
/// 000522, F2, F15). A change such a gate merged has no writer here
/// where nothing says one, and where the gate names itself, which says
/// what the merge gave him and not who wrote it (F1); its landing
/// still counts to the gate ([`super::landings`]).
#[must_use]
pub fn written<'a>(notes: impl IntoIterator<Item = Note<'a>>, since_ms: i64) -> Written {
    let heard = heard(notes);
    let gave_away = |lines: &&Lines| {
        let merged = lines.merged.as_deref();
        merged.is_some_and(|merged| lines.given_by.iter().any(|by| by == merged))
    };
    let mut gates: Vec<String> = heard
        .values()
        .filter(gave_away)
        .filter_map(|lines| lines.merged.clone())
        .collect();
    gates.sort();
    gates.dedup();
    let mut written = Written::default();
    for (change, lines) in heard.iter().filter(|(_, lines)| lines.at >= since_ms) {
        let merged = lines.merged.as_deref();
        let for_others = merged.is_some_and(|merged| gates.iter().any(|gate| gate == merged));
        let whose = lines.whose.as_deref();
        let writer = if for_others {
            whose.filter(|whose| Some(*whose) != merged)
        } else {
            whose.or(merged)
        };
        match writer {
            Some(writer) => {
                written.by.insert(change.clone(), writer.to_owned());
            }
            None if for_others => written.unsaid += 1,
            None => {}
        }
    }
    written.gates = gates;
    written
}

/// Who wrote each change landed in the `back` seconds before `now`
/// ([`written`]), read as [`super::read`] reads a day's landings: from
/// the mesh's messages of then and of the day before it, so a longer
/// `back` opens as many more messages. A change behind a median can be
/// older than a day. The gates are said in the journal
/// ([`Written::journal`]).
///
/// # Errors
///
/// When the mesh's messages can't be listed or one can't be read, said
/// why, so a mesh unread is never a span in which no writer was said.
pub fn read(mesh: &Mesh, now: i64, back: i64) -> Result<BTreeMap<String, String>, String> {
    let sent = sent_back(mesh, now, back)?;
    let written = written(as_notes(&sent), (now - back) * 1000);
    if let Some(said) = written.journal() {
        eprintln!("{said}");
    }
    Ok(written.by)
}
