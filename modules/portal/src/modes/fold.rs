//! What's asked of the folds of a cell's screen, by the second key
//! of a pair begun by `z`.

/// What's asked of the folds of a cell's screen, each by Vim's own
/// key for it: of the one the cursor is in, or of every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Close,
    Open,
    Toggle,
    CloseAll,
    OpenAll,
}

impl Fold {
    /// What the second key of a pair begun by `z` asks, if anything.
    pub(super) fn by(letter: char) -> Option<Self> {
        match letter {
            'c' => Some(Self::Close),
            'o' => Some(Self::Open),
            'a' => Some(Self::Toggle),
            'M' => Some(Self::CloseAll),
            'R' => Some(Self::OpenAll),
            _ => None,
        }
    }
}
