//! What this node's worker socket counts as a difference between a
//! worker's session and one on a machine made for the person
//! ([`crate::unlike`]): each such refusal counted in the file of the
//! node's realm, and which kind a machine named and refused is.

use super::super::Shared;
use super::sprout::Asks;
use crate::store::Store;
use crate::unlike::Kind;

/// Counts a refusal of `kind`, made because its asker is a worker's
/// session, `by` where the refusal knows its name, as one a session on
/// a machine made for the person wouldn't meet: in the file of this
/// node's realm in its own folder, where it says one.
pub(super) fn counted<S: Store>(shared: &Shared<S>, kind: Kind, by: Option<&str>) {
    if let Ok(keeps) = &*shared.keeps {
        let kept = crate::unlike::kept_in(&keeps.state, &shared.realm);
        crate::unlike::count_in(&kept, kind, by);
    }
}

impl From<Asks> for Kind {
    /// The difference a machine named for `asks` and refused is: a
    /// session on a machine made for the person names any machine.
    fn from(asks: Asks) -> Self {
        match asks {
            Asks::Sprout => Self::SproutThere,
            Asks::Run => Self::RunThere,
        }
    }
}

/// How often each hold has said each kind today: a stand-in, so the
/// case below reads against the node as it is.
#[cfg(test)]
#[derive(Default)]
struct Says;

#[cfg(test)]
impl Says {
    /// Whether a hold's saying of a kind at a second is counted.
    fn takes(&mut self, _hold: &str, _kind: Kind, _now: i64) -> bool {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Midnight as 16 December 2026 began, in seconds.
    const MIDNIGHT: i64 = 1_797_379_200;

    // The bound is each hold's, each kind's and each UTC day's: one
    // kept for a machine, or for good, would have a busy machine or
    // an old hold count nothing it is refused.
    #[test]
    fn a_hold_is_taken_twice_a_day_for_a_kind_and_anew_the_day_after() {
        let mut says = Says::default();
        let mut takes = |hold: &str, kind, after| says.takes(hold, kind, MIDNIGHT + after);
        let first: Vec<bool> = (0..3).map(|n| takes("5e55", Kind::Steer, n)).collect();
        assert_eq!(first, [true, true, false], "twice, and no third");
        assert!(takes("5e55", Kind::RunThere, 3), "another kind is its own");
        assert!(takes("7e7e", Kind::Steer, 4), "another hold is its own");
        assert!(!takes("5e55", Kind::Steer, 86_399), "to the day's end");
        assert!(takes("5e55", Kind::Steer, 86_400), "and anew the day after");
    }
}
