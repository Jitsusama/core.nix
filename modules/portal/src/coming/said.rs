//! What a wait tells of the shows it answered itself. No window is
//! there to say on its line that a cell was asked for from outside,
//! so whoever the wait is given to tell is the one place it is
//! said which process asked, for which cell, and what it heard.
//!
//! Any program of his account can ask a waiting portal without
//! end, so a show is told once a minute at most, those answered as
//! opening apart from those let go, and the next like it says how
//! many went untold meanwhile. A wait that ends says how many it
//! never came to say.

use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long after one show is told the next like it is.
const EVERY: Duration = Duration::from_secs(60);

/// What a wait did that is worth telling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// A show asked of it from outside, which it answered itself.
    Show {
        /// The cell asked for.
        address: String,
        /// The process that asked, where the socket said which.
        by: Option<u32>,
        /// Whether its caller was told the cell is opening here, as
        /// one that asks for the very cell waited for is; any other
        /// was let go, to ask elsewhere.
        opening: bool,
        /// How many like it went untold since the last that was.
        unsaid: u64,
    },
    /// It ended with this many shows untold, each inside a minute
    /// of one like it that it told.
    Left(u64),
    /// A line asked of it from outside, which its own thread said
    /// where it says what it waits on, or heard too late to say.
    Line {
        /// The process that asked, where the socket said which.
        by: Option<u32>,
        /// What it said, the mark and the caller's words: none
        /// where it heard the line only once its caller had been
        /// told nothing answered, and so said it nowhere.
        said: Option<String>,
    },
}

/// When a show answered as opening, and one let go, was each last
/// told, and how many like it went untold since.
#[derive(Debug, Default)]
pub(super) struct Paced([(Option<Instant>, u64); 2]);

impl Paced {
    /// What is told of a show of `address` that `by` asked at `now`
    /// and heard was `opening`, or didn't: the show, with how many
    /// like it went untold since the last, or nothing, counted,
    /// where one like it was told less than a minute before.
    pub(super) fn show(
        &mut self,
        address: String,
        by: Option<u32>,
        opening: bool,
        now: Instant,
    ) -> Option<Said> {
        let (last, untold) = &mut self.0[usize::from(opening)];
        let inside = |last: Instant| now.saturating_duration_since(last) < EVERY;
        if last.is_some_and(inside) {
            *untold += 1;
            return None;
        }
        *last = Some(now);
        let unsaid = std::mem::take(untold);
        Some(Said::Show {
            address,
            by,
            opening,
            unsaid,
        })
    }

    /// What a wait that ends tells of the shows that went untold,
    /// answered or let go: how many, where there are any.
    pub(super) fn left(&self) -> Option<Said> {
        let untold: u64 = self.0.iter().map(|(_, untold)| untold).sum();
        (untold > 0).then_some(Said::Left(untold))
    }
}

/// Whom a wait tells, from whichever thread heard the show.
pub(super) type Tells = Arc<dyn Fn(Said) + Send + Sync>;

#[cfg(test)]
mod tests {
    use std::sync::{Mutex, mpsc};
    use std::time::{Duration, Instant};

    use super::*;
    use crate::coming::Wait;
    use crate::door::Asked;

    /// What a wait has told so far.
    type Told = Arc<Mutex<Vec<Said>>>;

    /// A wait for the gate, and what it tells.
    fn telling() -> (Wait, Told) {
        let told = Told::default();
        let tells = Arc::clone(&told);
        let wait = Wait::telling(true, Some("gate01"), move |said| {
            tells.lock().expect("what it told").push(said);
        });
        (wait, told)
    }

    /// Asks `wait` to show the cell at `address` at the moment `at`,
    /// as process 7 would.
    fn asks(wait: &Wait, address: &str, at: Instant) {
        let (answer, _answered) = mpsc::channel();
        let asked = Asked {
            address: address.to_owned(),
            by: Some(7),
            at,
            answer,
        };
        assert!(wait.hears(asked).is_none(), "{address} was handed on");
    }

    /// The cells `told` of, each with whether its caller heard that
    /// it is opening.
    fn shows(told: &Told) -> Vec<(String, bool)> {
        let told = told.lock().expect("what it told");
        let show = |said: &Said| match said {
            Said::Show {
                address, opening, ..
            } => Some((address.clone(), *opening)),
            Said::Left(_) | Said::Line { .. } => None,
        };
        told.iter().filter_map(show).collect()
    }

    #[test]
    fn a_show_answered_and_one_let_go_are_each_told_with_who_asked() {
        let (wait, told) = telling();
        let now = Instant::now();
        asks(&wait, "GATE01", now);
        asks(&wait, "MIRROR", now);
        let told = told.lock().expect("what it told");
        let gate = Said::Show {
            address: "GATE01".to_owned(),
            by: Some(7),
            opening: true,
            unsaid: 0,
        };
        let mirror = Said::Show {
            address: "MIRROR".to_owned(),
            by: Some(7),
            opening: false,
            unsaid: 0,
        };
        assert_eq!(*told, [gate, mirror], "each with who asked");
    }

    // Any program of his account can ask a waiting portal without
    // end, and a line for each would crowd the journal's others out.
    #[test]
    fn shows_asked_inside_a_minute_of_one_like_it_are_told_once() {
        let (wait, told) = telling();
        let began = Instant::now();
        let after = |seconds| began + Duration::from_secs(seconds);
        for (address, second) in [
            ("GATE01", 0),
            ("GATE01", 1),
            ("MIRROR", 2),
            ("REEF02", 3),
            ("GATE01", 59),
        ] {
            asks(&wait, address, after(second));
        }
        let once = [("GATE01".to_owned(), true), ("MIRROR".to_owned(), false)];
        assert_eq!(shows(&told), once, "one answered and one let go");
        // A minute after the last that was said, the next is.
        asks(&wait, "GATE01", after(60));
        asks(&wait, "REEF02", after(61));
        assert_eq!(shows(&told).len(), 3, "a minute on: {:?}", shows(&told));
        asks(&wait, "REEF02", after(62));
        let last = shows(&told).pop();
        let reef = ("REEF02".to_owned(), false);
        assert_eq!(last, Some(reef), "one let go a minute on");
    }

    #[test]
    fn the_next_show_told_says_how_many_like_it_went_untold() {
        let (wait, told) = telling();
        let began = Instant::now();
        let after = |seconds| began + Duration::from_secs(seconds);
        for second in [0, 1, 2, 60] {
            asks(&wait, "GATE01", after(second));
        }
        asks(&wait, "MIRROR", after(60));
        let counts = |told: &Told| -> Vec<u64> {
            let told = told.lock().expect("what it told");
            let count = |said: &Said| match said {
                Said::Show { unsaid, .. } | Said::Left(unsaid) => *unsaid,
                Said::Line { .. } => 0,
            };
            told.iter().map(count).collect()
        };
        // Two of the gate went untold; none of a cell let go did.
        assert_eq!(counts(&told), [0, 2, 0], "how many each says");
        // What one show counted, neither the next nor the end does.
        asks(&wait, "GATE01", after(120));
        wait.over();
        assert_eq!(counts(&told), [0, 2, 0, 0], "a count said once");
    }

    #[test]
    fn a_wait_that_ends_tells_how_many_shows_it_never_came_to_say() {
        let (wait, told) = telling();
        let now = Instant::now();
        for address in ["GATE01", "GATE01", "MIRROR", "MIRROR", "REEF02"] {
            asks(&wait, address, now);
        }
        wait.over();
        let last = told.lock().expect("what it told").last().cloned();
        assert_eq!(last, Some(Said::Left(3)), "what its end says");
        // One that left nothing untold says nothing as it ends.
        let (wait, told) = telling();
        asks(&wait, "GATE01", now);
        wait.over();
        let told = told.lock().expect("what it told");
        assert_eq!(told.len(), 1, "a wait with nothing untold: {told:?}");
    }

    #[test]
    fn a_show_handed_to_its_window_is_told_by_no_wait() {
        let (wait, told) = telling();
        wait.over();
        let (answer, _answered) = mpsc::channel();
        let asked = Asked {
            address: "GATE01".to_owned(),
            by: Some(7),
            at: Instant::now(),
            answer,
        };
        assert!(wait.hears(asked).is_some(), "its window wasn't handed it");
        assert_eq!(shows(&told), [], "a show that is the window's to say");
    }
}
