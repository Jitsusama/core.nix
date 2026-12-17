//! The words a worker socket refuses an ask it can't read with.

/// What a worker socket's refusal opens with where its node doesn't
/// take the ask: one it can't read as any it knows, as a node started
/// before an ask was added reads it. What the node made of the line
/// follows, after `: `. An asker of a later build knows an older node
/// by these words, so they stay as they are.
pub const NO_SUCH_ASK: &str = "not an ask of the worker socket";
