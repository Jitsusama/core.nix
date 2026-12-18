//! How a cell stands, in the node's own words, and the word each
//! standing is said by where a row or a line says it.

/// How a cell stands, in the node's own words (mycelium's PROTOCOL.md,
/// the `cell` kind), but for one a list reads for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    NeedsYou,
    /// The node says it needs him, and it wants him only to have
    /// seen a look that asks nothing of him: a list's own reading
    /// (looks/shows.rs), which the node never says.
    Shows,
    /// The node says it needs him, and he has answered whole what
    /// it asks, the answer kept until its session takes it: a
    /// list's own reading too (window/waiting.rs).
    Answered,
    Stuck,
    Moving,
    Quiet,
    Dormant,
    /// The node hasn't heard from its machine for longer than a
    /// machine is silent in passing: it may be working, and
    /// nothing said to it reaches it.
    Unreachable,
    /// The node says no standing, or one the portal doesn't know.
    Unsaid,
}

impl Standing {
    pub fn of(said: Option<&str>) -> Self {
        match said {
            Some("needs-you") => Self::NeedsYou,
            Some("stuck") => Self::Stuck,
            Some("moving") => Self::Moving,
            Some("quiet") => Self::Quiet,
            Some("dormant") => Self::Dormant,
            Some("unreachable") => Self::Unreachable,
            _ => Self::Unsaid,
        }
    }

    /// The word the line says it in; none where the node said none.
    pub fn word(self) -> &'static str {
        match self {
            Self::NeedsYou => "needs you",
            Self::Shows => "shows you a look",
            Self::Answered => "has your answer",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "out of reach",
            Self::Unsaid => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::standing_mark;

    #[test]
    fn a_cell_whose_machine_the_node_cant_reach_says_so_and_is_marked_stopped() {
        // As the node says one whose machine it hasn't heard from.
        let unreachable = Standing::of(Some("unreachable"));
        assert_eq!(unreachable.word(), "out of reach", "what a row says");
        let stopped: (&[&str], &str) = (&["stopped"], "muted");
        assert_eq!(standing_mark(unreachable), stopped, "what it wears");
        // One that says nothing, or a word nothing here knows, is
        // neither: it says nothing and waits as a quiet one does.
        for unsaid in [None, Some("molting")] {
            let standing = Standing::of(unsaid);
            assert_eq!(standing.word(), "", "{unsaid:?} says a word");
            let pending: (&[&str], &str) = (&["pending"], "muted");
            assert_eq!(standing_mark(standing), pending, "{unsaid:?}'s mark");
            assert_ne!(standing, unreachable, "{unsaid:?} is out of reach");
        }
    }

    #[test]
    fn a_cell_whose_ask_he_answered_says_it_has_his_answer_and_waits_as_a_quiet_one_does() {
        let answered = Standing::Answered;
        assert_eq!(answered.word(), "has your answer", "what a row says");
        let pending: (&[&str], &str) = (&["pending"], "muted");
        assert_eq!(standing_mark(answered), pending, "what it wears");
    }
}
