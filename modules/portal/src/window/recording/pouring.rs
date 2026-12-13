//! A record's page as it comes: the window draws no frame of it
//! until all of it has.
//!
//! The program that writes a record writes each page as one update
//! of its terminal, and the screen that reads it holds an update no
//! longer than a moment and no larger than a few megabytes: past
//! either it takes the rest as it comes, and says that it changed
//! at each read. Drawn at each, a long record came down the window
//! from its first row to its last before he could read where the
//! talk is. So a frame waits while a record's screen still says it
//! changes: until it has said nothing for a quiet, and no longer
//! than the most a page is waited for, so a record that follows a
//! session which never pauses is drawn all the same.

use std::time::{Duration, Instant};

/// How long a record's screen says nothing before its page is taken
/// to have come: longer than the gap between two reads of a page
/// still coming, and shorter than he would see.
const QUIET: Duration = Duration::from_millis(25);

/// The longest a frame waits for a page, from when its screen first
/// said it changed.
const MOST: Duration = Duration::from_secs(1);

/// The page a record's screen is taking, where it is taking one.
pub(in crate::window) struct Pouring {
    /// How long its screen says nothing before the page has come.
    pub(in crate::window) quiet: Duration,
    /// The longest a frame waits for it.
    pub(in crate::window) most: Duration,
    /// When its screen first said that it changed, and last.
    said: Option<(Instant, Instant)>,
}

impl Default for Pouring {
    fn default() -> Self {
        Self {
            quiet: QUIET,
            most: MOST,
            said: None,
        }
    }
}

impl Pouring {
    /// Takes that the screen said at `now` that it changed: more of
    /// the page it was taking where the quiet hasn't passed since it
    /// last said so, and the start of another where it has.
    pub(super) fn came(&mut self, now: Instant) {
        let coming = self.said.filter(|(_, last)| now < *last + self.quiet);
        let began = coming.map_or(now, |(began, _)| began);
        self.said = Some((began, now));
    }

    /// When a frame may be drawn, while a page is still coming at
    /// `now`; none once it has come, or was waited for the most.
    pub(super) fn until(&self, now: Instant) -> Option<Instant> {
        let (began, last) = self.said?;
        let at = (last + self.quiet).min(began + self.most);
        (now < at).then_some(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_has_come_once_its_screen_is_quiet_or_it_was_waited_for_the_most() {
        let mut pouring = Pouring::default();
        let began = Instant::now();
        assert_eq!(pouring.until(began), None, "a screen that said nothing");
        // Each read of a page still coming puts the frame off.
        pouring.came(began);
        assert_eq!(pouring.until(began), Some(began + QUIET), "the first read");
        let step = QUIET / 2;
        pouring.came(began + step);
        let after = Some(began + step + QUIET);
        assert_eq!(pouring.until(began + step), after, "the read after it");
        assert_eq!(
            pouring.until(began + step + QUIET),
            None,
            "once it is quiet"
        );
        // A page that never stops coming is drawn all the same.
        let mut now = began + step;
        while now < began + MOST {
            now += step;
            pouring.came(now);
        }
        assert_eq!(pouring.until(now), None, "waited for the most");
        pouring.came(now + step);
        assert_eq!(pouring.until(now + step), None, "and as it goes on");
        // What its screen says after a quiet is another page.
        let next = now + step + QUIET;
        pouring.came(next);
        assert_eq!(pouring.until(next), Some(next + QUIET), "the page after");
    }
}
