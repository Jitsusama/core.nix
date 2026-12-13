//! His rows looked for from a talk's end, where a talk drawn again
//! has them nowhere near the line its top counts him to.
//!
//! Lines added above what he reads leave it as far from the talk's
//! end as it was, which no count from its top finds: a session's
//! record gains all the talk before the part he was shown at once,
//! and he was left that many rows up, on other words (Joel,
//! 2026-12-12: "start with newest first at the bottom of the page
//! and then newer records should go to the top offscreen where you
//! can scroll up to, like a normal terminal window"). The talk's
//! end isn't there until it's all drawn, so they're looked for at
//! each look.

use std::time::Instant;

use alacritty_terminal::term::Term;

use super::{Joined, Listener, REDRAWN, Stood};

impl Joined {
    /// Looks once more for the rows a talk drawn again had nowhere
    /// near the line its top counts him to, near the line he was on
    /// counted from its end, and says where that leaves him: on
    /// them, or as he `was` with them still sought or the wait run
    /// out.
    pub(super) fn finds_from_end(
        &self,
        screen: &mut Term<Listener>,
        was: Stood,
        seen: Stood,
        now: Instant,
    ) -> Result<Stood, Stood> {
        let waited = |cleared| now.saturating_duration_since(cleared) < REDRAWN;
        let Some((line, back, _)) = was.ended.filter(|ended| !seen.other && waited(ended.2)) else {
            return Err(Stood { ended: None, ..was });
        };
        if self.finds_near(screen, Stood { back, line, ..seen }, line) {
            return Ok(Stood::on(screen, &self.bare));
        }
        Err(was)
    }
}
