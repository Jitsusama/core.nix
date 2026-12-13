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
//!
//! The screen says that it changed on a thread of its own, and the
//! window hears so only at its next turn. A frame begun between
//! the two showed a page part come. So each read is counted where
//! the screen says it (`Reads`), and one the window is yet to hear
//! puts a frame off as one heard now would.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::window::Said;

/// How long a record's screen says nothing before its page is taken
/// to have come: longer than the gap between two reads of a page
/// still coming, and shorter than he would see.
const QUIET: Duration = Duration::from_millis(25);

/// The longest a frame waits for a page, from when its screen first
/// said it changed.
const MOST: Duration = Duration::from_secs(1);

/// The reads a record's screen has said it made, counted as it
/// says so, and how many of them the window has heard.
#[derive(Default)]
pub(super) struct Reads {
    said: Arc<AtomicU64>,
    heard: u64,
}

impl Reads {
    /// Has `hear` told all the screen says, each read it says
    /// counted first, so none is ever heard that wasn't counted.
    pub(super) fn counted(
        &self,
        hear: impl Fn(Said) + Send + Sync + 'static,
    ) -> impl Fn(Said) + Send + Sync + 'static {
        let said = Arc::clone(&self.said);
        move |event| {
            if matches!(event, Said::Wakeup) {
                said.fetch_add(1, Ordering::SeqCst);
            }
            hear(event);
        }
    }

    /// Takes that the window heard one of them.
    pub(super) fn heard(&mut self) {
        self.heard += 1;
    }

    /// Whether the screen has said a read the window is yet to
    /// hear.
    pub(super) fn waits(&self) -> bool {
        self.said.load(Ordering::SeqCst) > self.heard
    }
}

/// The page a record's screen is taking, where it is taking one.
#[derive(Clone, Copy)]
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

    /// When a frame may be drawn where the screen has said a read
    /// the window is yet to hear: as once that read is heard, at
    /// `now`, so a page waited for the most is drawn all the same.
    pub(super) fn until_heard(&self, now: Instant) -> Option<Instant> {
        let mut heard = *self;
        heard.came(now);
        heard.until(now)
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

    #[test]
    fn a_read_said_and_not_yet_heard_puts_a_frame_off_as_one_heard_now() {
        let mut pouring = Pouring::default();
        let began = Instant::now();
        let quiet = Some(began + QUIET);
        assert_eq!(pouring.until_heard(began), quiet, "a page's first read");
        assert_eq!(pouring.until(began), None, "asking took it as heard");
        // It is more of a page still coming, under that page's most.
        pouring.came(began);
        let step = QUIET / 2;
        let more = Some(began + step + QUIET);
        assert_eq!(pouring.until_heard(began + step), more, "more of it");
        let mut now = began;
        while now < began + MOST {
            now += step;
            pouring.came(now);
        }
        assert_eq!(pouring.until_heard(now + step), None, "past the most");
        // After a quiet it is the start of another.
        let next = now + QUIET;
        let after = Some(next + QUIET);
        assert_eq!(pouring.until_heard(next), after, "the page after");
    }

    #[test]
    fn a_read_is_counted_as_the_screen_says_it_and_waits_until_it_is_heard() {
        let (tell, told) = std::sync::mpsc::channel();
        let mut reads = Reads::default();
        let says = reads.counted(move |said| tell.send(said).expect("it listens"));
        assert!(!reads.waits(), "a screen that said nothing");
        // Only a read is counted, and all it says is told on.
        says(Said::Bell);
        assert!(!reads.waits(), "a bell was counted as a read");
        says(Said::Wakeup);
        says(Said::Wakeup);
        let heard: Vec<Said> = told.try_iter().collect();
        let kinds = [Said::Bell, Said::Wakeup, Said::Wakeup].map(|said| format!("{said:?}"));
        let told: Vec<String> = heard.iter().map(|said| format!("{said:?}")).collect();
        assert_eq!(told, kinds, "what the screen said wasn't told on");
        assert!(reads.waits(), "two reads said, none heard");
        reads.heard();
        assert!(reads.waits(), "one of two heard");
        reads.heard();
        assert!(!reads.waits(), "both heard");
        // A read heard that no screen said leaves none waiting.
        reads.heard();
        assert!(!reads.waits(), "one more heard than said");
    }
}
