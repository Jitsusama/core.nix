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
