//! A start's line as it is first written, of what its ask says.

use super::Kept;
use crate::wire::By;

impl Kept {
    /// A line for `asked`, asked by `by` at `at`, keeping what its ask
    /// says of itself and nothing of what the node judged of it: no
    /// starter, quest, session it brings back or outcome yet, and
    /// nothing of who a relaying node says asked it, which only the
    /// node that judged that relay may keep.
    #[must_use]
    pub fn asked(at: i64, by: By, asked: &crate::wire::Start) -> Self {
        Self {
            at,
            by,
            started_by: None,
            folder: asked.folder.clone(),
            program: asked.command.first().cloned(),
            resumes: None,
            reopens: None,
            carried: None,
            left_started_by: None,
            left_with_no_starter: None,
            arrival_matched_no_carry: None,
            arrival: false.into(),
            arrives: crate::carry::arrives(&asked.command).is_some(),
            machine: None,
            held: None,
            failed: None,
            refused: None,
            once: None,
            joined: 0,
            again: false,
            declared: asked.work.fence,
            relayed_from: None,
            relay_proven: false,
            title: asked.title.clone(),
            owner: asked.owner.clone(),
            quest: None,
            sprouted_from: None,
            made_by: asked.made_by.clone(),
            asked: None,
            unattended: asked.unattended,
            rehearsal: asked.rehearsal,
            fed: None,
            session: Vec::new(),
            first_session: None,
            ended: None,
        }
    }
}
