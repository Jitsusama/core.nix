//! The models a sprout's asker said the person named, laid in the
//! seed its start hands its session once that start is counted and
//! says how its asker stood.

use super::Stood;
use crate::wire::Start;

impl Stood {
    /// Lays the models this reading kept of its asker in the seed
    /// the command of `asked` hands its session, once `asked` says
    /// who asked it: only where it keeps how its asker stood, so of
    /// a cell's sprout that counts toward the cell this was read
    /// for, as what that asker said was typed is kept
    /// ([`Stood::of`], [`crate::wire::Asked::fit`]). The person's
    /// own keeps none, and says nothing of it. Where its command
    /// hands its session no seed of the shape that holds them
    /// ([`crate::sprout::Sprouted::names_models`]), the log says
    /// its session is told of none, and the start goes on.
    pub(super) fn hands_models(&self, asked: &mut Start) {
        let kept = asked
            .asked
            .as_ref()
            .is_some_and(|said| said.asker.is_some());
        if self.models.unsaid() || !kept {
            return;
        }
        if !crate::sprout::Sprouted::names_models(&mut asked.command, &self.models) {
            said!(
                "a sprout at the node's own socket said which models the person named, and \
                 its command hands its session no seed that holds them, so its session is \
                 told of none"
            );
        }
    }
}
