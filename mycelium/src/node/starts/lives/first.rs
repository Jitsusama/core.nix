//! The hold a session named first, which a later naming gives way to.
//!
//! A presence is its writer's word, and the hold found of it is the
//! one whose process or wake file it names, so a presence written
//! under a session's id could name any hold on its machine. Kept on
//! each hold so named, a session would read by the strictest start
//! among them for good, on the word of whoever wrote the presence.
//! So a session is kept on the starts of the hold it named first,
//! and on a start of another hold only where that start says itself
//! that it brought the session in or back: the book wrote that word
//! as it took the start, and no presence can.

use std::collections::{BTreeMap, BTreeSet};

use super::Hold;
use crate::node::starts::Kept;

/// The holds whose starts keep each session the node holds a
/// presence of, as one judgement finds them and adds to them.
pub(super) struct NamedFirst<'a>(BTreeMap<&'a str, Vec<Hold>>);

impl<'a> NamedFirst<'a> {
    /// The holds of the starts among `lines` that keep each of
    /// `present`.
    pub(super) fn of<'b>(
        lines: impl Iterator<Item = &'b Kept>,
        present: &BTreeSet<&'a str>,
    ) -> Self {
        let mut first: BTreeMap<&'a str, Vec<Hold>> = BTreeMap::new();
        for start in lines {
            let Some(hold) = super::hold_of(start) else {
                continue;
            };
            for kept in &start.session {
                let Some(&session) = present.get(kept.as_str()) else {
                    continue;
                };
                let holds = first.entry(session).or_default();
                if !holds.contains(&hold) {
                    holds.push(hold.clone());
                }
            }
        }
        Self(first)
    }

    /// The hold `session` named before `hold`, where it named one: a
    /// hold whose start keeps it, while no start of `hold` does.
    pub(super) fn before(&self, session: &str, hold: (&str, &str)) -> Option<&Hold> {
        let holds = self.0.get(session)?;
        let this = |kept: &Hold| (kept.0.as_str(), kept.1.as_str()) == hold;
        if holds.iter().any(this) {
            return None;
        }
        holds.first()
    }

    /// Notes that a start of `hold` keeps `session` from now.
    pub(super) fn keeps(&mut self, session: &'a str, hold: (&str, &str)) {
        let hold = (hold.0.to_owned(), hold.1.to_owned());
        self.0.entry(session).or_default().push(hold);
    }
}

/// Whether `start` says itself that it brought `session` in or
/// back: by a carry, a resume or a reopening the book kept with it.
pub(super) fn brought(start: &Kept, session: &str) -> bool {
    let said = [&start.carried, &start.resumes, &start.reopens];
    said.into_iter().any(|one| one.as_deref() == Some(session))
}
