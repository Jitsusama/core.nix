//! What a wait tells of the shows it answered itself. No window is
//! there to say on its line that a cell was asked for from outside,
//! so whoever the wait is given to tell is the one place it is
//! said which process asked, for which cell, and what it heard.

use std::sync::Arc;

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
    },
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
        let show = |said: &Said| {
            let Said::Show {
                address, opening, ..
            } = said;
            (address.clone(), *opening)
        };
        told.iter().map(show).collect()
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
        };
        let asker = |said: &Said| {
            let Said::Show { by, .. } = said;
            *by
        };
        assert_eq!(told.first(), Some(&gate), "the cell it waits for");
        let askers: Vec<_> = told.iter().map(asker).collect();
        assert_eq!(askers, [Some(7), Some(7)], "who asked each");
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
