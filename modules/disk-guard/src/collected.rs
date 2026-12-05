//! What a pass's deletes of Nix's garbage came to, as the reclaimer
//! counts it and the guard keeps it past the pass to rest the next.

/// What a pass's deletes of Nix's garbage came to. Nix ends each delete
/// it runs by reading every entry of its links folder, minutes whatever it
/// deleted, so short of nearly full a pass makes one and the guard rests
/// after it, and nearly full too once the last took too little.
#[derive(Clone, Copy, Debug, Default)]
pub struct Deletes {
    /// How long the last delete Nix ran this pass took, in seconds, or
    /// the last that took something once one had: the one a rest follows,
    /// as a pass nearly full runs them back to back and a sum of those
    /// would hold the next for hours, and a refusal in moments after one
    /// that took for minutes would cut it to seconds.
    pub last: Option<f64>,
    /// Whether garbage was kept for the rest after the last delete, so an
    /// account's ask that took none is answered waiting.
    pub rested: bool,
    /// Whether that rest was only for deletes that took too little nearly
    /// full, which an account's ask goes on past as this guard's own reach
    /// does: what else it takes is what the disk needs.
    pub little: bool,
    /// Whether garbage was kept for another process writing Nix's
    /// database, which ends a pass reaching for room whatever spaced it:
    /// the garbage waits for a lock, not for having taken too little.
    pub writer_kept: bool,
}

impl Deletes {
    /// Whether garbage was kept for the rest or for another process
    /// writing Nix's database, so it's looked at again once that's over:
    /// a pass of another kind may meet it, and nothing else would.
    pub fn again(&self) -> bool {
        self.rested || self.writer_kept
    }
}

/// What a pass's Nix deletes came to, as the guard keeps it past the pass.
#[derive(Clone, Debug, Default)]
pub struct Collected {
    pub deletes: Deletes,
    /// The store's paths they took, each as a delete names it, which the
    /// listing sizes.
    pub taken: Vec<String>,
    /// The store's paths the system refused to let go, which no later
    /// pass need try.
    pub refused: Vec<String>,
    /// The store's paths Nix called alive, which batches hold out a while
    /// and then offer last, paying nothing, until a listing says they died,
    /// apart from those of the delete that gave up.
    pub revived: Vec<String>,
    /// The store's paths Nix called alive in the delete that gave up at the
    /// fourth, held as the others are, and by name when it was the batch of
    /// what came alive before, which only a pass's offers can say.
    pub given_up: Vec<String>,
}
