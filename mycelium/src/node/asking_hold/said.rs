//! Which words of the person an asker said, as the lines of a
//! node's log name them where it keeps none of them.

/// Which words of the person an asker said: what was typed, that
/// the person is behind it, and which models the person named.
#[derive(Clone, Copy)]
pub(super) struct Said(pub(super) bool, pub(super) bool, pub(super) bool);

impl Said {
    /// Whether it said any.
    pub(super) fn any(self) -> bool {
        self.0 || self.1 || self.2
    }

    /// What it said, as a line says an asker said it.
    pub(super) fn what(self) -> &'static str {
        match self {
            Self(_, false, false) => "what was typed",
            Self(false, true, false) => "that the person is behind it",
            Self(true, true, false) => "what was typed and that the person is behind it",
            Self(false, false, true) => "which models the person named",
            Self(true, false, true) => "what was typed and which models the person named",
            Self(false, true, true) => {
                "that the person is behind it and which models the person named"
            }
            Self(true, true, true) => {
                "what was typed, that the person is behind it and which models the person \
                 named"
            }
        }
    }

    /// What a sprout that keeps none of it goes on as one that said.
    pub(super) fn nothing(self) -> &'static str {
        match self {
            Self(_, false, false) => "nothing typed",
            Self(false, true, false) => "nothing of who is behind it",
            Self(false, false, true) => "nothing of the models the person named",
            Self(true, true, true) => "none of them",
            Self(..) => "neither",
        }
    }

    /// What a line that keeps nothing of how a hold stood says
    /// after it of these words, which go with it.
    pub(super) fn nor(self) -> &'static str {
        match self {
            Self(false, false, false) => "",
            Self(true, false, false) => ", nor of what it said was typed",
            Self(false, true, false) => ", nor of its word that the person is behind it",
            Self(true, true, false) => {
                ", nor of what it said was typed or of its word that the person is behind it"
            }
            Self(false, false, true) => ", nor of the models it said the person named",
            Self(true, false, true) => {
                ", nor of what it said was typed or of the models it said the person named"
            }
            Self(false, true, true) => {
                ", nor of its word that the person is behind it or of the models it said the \
                 person named"
            }
            Self(true, true, true) => {
                ", nor of what it said was typed, of its word that the person is behind it or \
                 of the models it said the person named"
            }
        }
    }
}
