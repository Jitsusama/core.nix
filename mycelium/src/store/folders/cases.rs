//! What the folders' store asks of the crate's own cases, on every
//! machine, where one machine's read alone would refuse them.
//!
//! The gate that weighs a change is a Linux's, so a case that only a
//! Mac's read refuses merges, and is red first on the Mac that builds
//! its node's check: that Mac then moves its node to nothing until a
//! Mac has built the mend.

/// Refuses a case that asks the store for its changes with no
/// runtime standing; in a node's build it does nothing.
///
/// A Mac, where no process can be watched, judges the sessions from a
/// task as the changes are read, and refuses the read where no
/// runtime stands. A Linux's read needs none.
pub(super) fn run_in_a_runtime() {
    #[cfg(test)]
    assert!(
        tokio::runtime::Handle::try_current().is_ok(),
        "a case that asks a store for its changes runs in a runtime, which a Mac's read needs"
    );
}
