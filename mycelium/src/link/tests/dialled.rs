//! How an end starts on a link another machine dialled, apart from
//! its node, for the tests that start one so.

use super::*;

/// How kestrel's end starts on a link skiff dialled, apart from
/// kestrel's node on `node`, as SSH starts it.
pub(super) fn dialled_starting(dir: &std::path::Path, node: PathBuf) -> Starting {
    Starting {
        guarded: Guarded::of(&[]).into(),
        node,
        held: dir.join("held"),
        asking: Some(Asking::Dialled),
        steers: dir.join("steer"),
        parked: dir.join("parked"),
        health: None,
        sources: None,
        measure: None,
        lender: None,
        gates: None,
        relays: false,
        shown: None,
    }
}
