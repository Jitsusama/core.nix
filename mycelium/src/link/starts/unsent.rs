//! Why a machine asked through its link answered nothing, and
//! whether the ask went to the link first.

/// Why a machine asked through its link answered nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsent {
    /// Why, in words.
    pub why: String,
    /// Whether the ask went to the link first, so it may still have been
    /// done there.
    pub sent: bool,
}

impl From<Unsent> for String {
    fn from(unsent: Unsent) -> Self {
        unsent.why
    }
}

impl Unsent {
    /// What an end that got no answer is said as: why, and where it
    /// went to the link first, that it may still be under way there.
    #[must_use]
    pub fn of_an_end(self) -> String {
        if self.sent {
            format!(
                "{}; it went to the link, so it may still end there",
                self.why
            )
        } else {
            self.why
        }
    }
}
