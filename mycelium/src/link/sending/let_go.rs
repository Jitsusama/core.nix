//! The line an outbox says of asks let go while the asks it keeps
//! are full, and how often it says it.

use tokio::time::Instant;

use crate::link::outbox::LET_GO_SAID_APART;

/// A line for asks let go while the asks kept are full: said as one is
/// let go, no sooner than [`LET_GO_SAID_APART`] after it was last said,
/// whether or not the asks kept were read in between. An end that asks
/// as fast as this one reads never has them all read, and its asks are
/// let go for as long as it does.
#[derive(Default)]
pub(in crate::link) struct LetGo {
    /// When it was last said.
    said: Option<Instant>,
    /// How many asks were let go unsaid since.
    unsaid: u64,
}

impl LetGo {
    /// What an ask let go now has said of those let go unsaid since the
    /// line before, where it is said, which this takes it to be; none
    /// where it goes unsaid, which this counts.
    pub(in crate::link) fn says(&mut self) -> Option<String> {
        let now = Instant::now();
        if self
            .said
            .is_some_and(|said| now.saturating_duration_since(said) < LET_GO_SAID_APART)
        {
            self.unsaid = self.unsaid.saturating_add(1);
            return None;
        }
        self.said = Some(now);
        Some(match std::mem::take(&mut self.unsaid) {
            0 => String::new(),
            1 => "; 1 ask was let go unsaid since this was last said".to_owned(),
            unsaid => format!("; {unsaid} asks were let go unsaid since this was last said"),
        })
    }
}
