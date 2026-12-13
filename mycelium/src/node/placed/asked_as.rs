//! The work of a start as this node places it, beyond what the
//! start asks itself.

use super::super::{cut, no_repository};
use crate::placement::{Need, Work};
use crate::wire::Start;

/// `asked`'s work as this node places it: where it carries a zone a cut
/// may be given ([`cut::is_a_zone`]), rather a machine that cuts trees
/// ([`Need::Trees`]), after all it prefers itself, so a start never goes
/// to one it didn't choose for that alone, and still goes where none
/// cuts one; and where it says nobody attends its session, needing a
/// machine that has said its node keeps that word
/// ([`Need::KeepsUnattended`]), so it is asked of no node that would
/// start it as one somebody attends. Only this node weighs either;
/// none it asks hears it.
pub(in crate::node) fn placed_as(asked: &Start) -> std::borrow::Cow<'_, Work> {
    let (cutter, kept) = (rather_a_cutter(asked), asked.unattended.said());
    if !cutter && !kept {
        return std::borrow::Cow::Borrowed(&asked.work);
    }
    let mut work = asked.work.clone();
    if cutter {
        work.prefers.push(Need::Trees);
    }
    if kept {
        work.needs.push(Need::KeepsUnattended);
    }
    std::borrow::Cow::Owned(work)
}

/// Whether this node would rather `asked` went to a machine cutting
/// trees, beyond what `asked` prefers itself: where `asked` carries a
/// zone a cut may be given, which the word that asks for no repository
/// isn't ([`no_repository::is_the_word`]), and doesn't prefer such a
/// machine already, which this node weighs where `asked` names it.
/// Among offers to make, what this node would rather is weighed after
/// the price ([`crate::placement::to_make`]).
pub(in crate::node) fn rather_a_cutter(asked: &Start) -> bool {
    let zone = asked.zone.as_deref();
    zone.is_some_and(cut::is_a_zone)
        && !no_repository::is_the_word(zone)
        && !asked.work.prefers.contains(&Need::Trees)
}
