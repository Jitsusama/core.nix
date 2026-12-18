//! What the menu's keys go through on the command line, and each of
//! what could finish it.

/// What the menu's keys are going through on the command line, as his
/// editor's completion does: each press writes the next on the line.
#[derive(Debug)]
pub(in crate::modes) struct Completing {
    /// What was typed before the first was written, which Ctrl+E
    /// puts back and the menu over the line lights in each.
    pub(in crate::modes) typed: String,
    /// How far into each line written the word being finished
    /// begins: what the menu over the line lists each by.
    pub(in crate::modes) from: usize,
    /// How much of each line written, at its end, stood after the
    /// caret as the first was written, and stands there still.
    pub(in crate::modes) tail: usize,
    pub(in crate::modes) offered: Vec<Offer>,
    pub(in crate::modes) at: usize,
}

/// One of what could finish the line.
#[derive(Debug)]
pub(in crate::modes) struct Offer {
    /// What it writes on the line in its turn.
    pub(in crate::modes) writes: String,
    /// What the line's right says while it's the one written, which
    /// is nothing for a command's name: the menu over the line has
    /// it chosen.
    pub(in crate::modes) says: Vec<String>,
    /// What the menu over the line says of it, after its word.
    pub(in crate::modes) about: String,
}
