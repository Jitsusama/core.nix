//! A to-do he said is done whose session turned that back. The node
//! hands his Done on and its session may still refuse it, as where
//! what it waits on him for isn't done by its own reading. The line
//! said so once (taken.rs) and the to-do stayed listed as it was, so
//! a press of his had a fate nothing on its row told: he came back
//! to a to-do that read as one he had never answered.
//!
//! Its row says it now, over all else it says: that its Done was
//! turned back and when, or how many times and when the first was,
//! and under that what its session said of the newest, in the words
//! his launcher says the same of an answer in (quickshell's
//! launcher/words/on.json, `turnedBack`, `turnedWhy`, `turnedTimes`),
//! so one press reads alike wherever he meets it. When is its
//! session's own instant of the refusal, as his machine's clock
//! reads it, and is left unsaid where its record says none.
//!
//! It is kept by this window alone, while it runs, for the to-dos
//! whose Done went from it: a window begun since says nothing of
//! one, and neither does one for a Done pressed in his launcher.
//! One whose Done its session takes later is kept no more.

use terminal_kit::layout::one_line;
use terminal_kit::local::Local;

use crate::looks::Look;

/// How many to-dos are kept at once: the oldest gives way.
const MOST: usize = 32;

/// The most letters said of why, as a to-do's own why is held to.
const WHY_MOST: usize = 400;

/// What the row says first, as his launcher names the fact.
const TURNED: &str = "Turned Back";

/// What opens the line of what its session said of it.
const SAID: &str = "Its Session Said";

/// One Done of his that a session turned back.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Turn {
    /// The to-do it was said of, by its key.
    pub(super) key: String,
    /// When its session turned it back, in seconds since 1970,
    /// where its record says when.
    pub(super) at: Option<i64>,
    /// What its session said of it, as it said it.
    pub(super) why: String,
}

/// What is kept of one to-do so turned back.
#[derive(Debug)]
struct Kept {
    key: String,
    /// When the first was.
    first: Option<i64>,
    times: u32,
    /// What its session said of the newest, on one line.
    why: String,
}

impl Kept {
    /// The lines its row says of it, `clock` reading an instant as
    /// his machine does.
    fn says(&self, clock: &impl Fn(i64) -> Option<Local>) -> Vec<String> {
        let first = self.first.and_then(clock);
        let first = first.map(|at| format!("{:02}:{:02}", at.hour, at.minute));
        let turned = match (self.times, first) {
            (2.., Some(first)) => format!("{TURNED}: {} times, first at {first}", self.times),
            (2.., None) => format!("{TURNED}: {} times", self.times),
            (_, Some(first)) => format!("{TURNED}: {first}"),
            (_, None) => TURNED.to_owned(),
        };
        let why = (!self.why.is_empty()).then(|| format!("{SAID}: {}", self.why));
        [Some(turned), why].into_iter().flatten().collect()
    }
}

/// The to-dos whose Done, said from this window, their sessions
/// turned back.
#[derive(Debug, Default)]
pub(in crate::window) struct Turned(Vec<Kept>);

impl Turned {
    /// Keeps a Done turned back: the first of its to-do says when,
    /// and each after it counts one more and says why anew.
    pub(super) fn turns(&mut self, turn: Turn) {
        let Turn { key, at, why } = turn;
        let why: String = one_line(&why).trim().chars().take(WHY_MOST).collect();
        if let Some(kept) = self.0.iter_mut().find(|kept| kept.key == key) {
            kept.times = kept.times.saturating_add(1);
            kept.why = why;
            return;
        }
        if self.0.len() == MOST {
            self.0.remove(0);
        }
        let (first, times) = (at, 1);
        self.0.push(Kept {
            key,
            first,
            times,
            why,
        });
    }

    /// Keeps no more of the to-do under `key`, whose Done its
    /// session took.
    pub(super) fn took(&mut self, key: &str) {
        self.0.retain(|kept| kept.key != key);
    }

    /// Says on each to-do among `looks` whose Done was turned back
    /// that it was, over what else it says of itself and a line
    /// apart from it.
    pub(super) fn said_on(&self, looks: &mut [Look], clock: impl Fn(i64) -> Option<Local>) {
        // No look's key is a to-do's (looks/todos.rs, `named`).
        for look in looks {
            let Some(kept) = self.0.iter().find(|kept| kept.key == look.key) else {
                continue;
            };
            let told = &mut look.offers.told;
            let apart = (!told.is_empty()).then(String::new);
            told.splice(0..0, kept.says(&clock).into_iter().chain(apart));
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A clock that reads seconds since 1970 as a time of the day
    /// they began, whatever zone the machine is in.
    #[expect(clippy::unnecessary_wraps, reason = "a clock may read none")]
    fn clock(seconds: i64) -> Option<Local> {
        let of_day = u32::try_from(seconds.rem_euclid(86_400)).expect("a day's seconds");
        Some(Local {
            year: 2026,
            month: 12,
            day: 8,
            weekday: 2,
            hour: of_day / 3_600,
            minute: of_day % 3_600 / 60,
            second: of_day % 60,
        })
    }

    /// 11:42 and nine seconds of a day, in seconds.
    const AT: i64 = 11 * 3_600 + 42 * 60 + 9;

    /// The to-dos of one session, to sign in and to pick a zone,
    /// and a look beside them.
    fn listed() -> Vec<Look> {
        let sign = json!({"quest": "QEST-1", "id": "sign-in", "done": "person",
            "title": "Sign in to the registry", "why": "The push waits on your key."});
        let zone = json!({"quest": "QEST-1", "id": "zone", "done": "person",
            "title": "Pick a zone"});
        let tracker = json!({"id": "L3", "title": "The tracker", "kind": "page",
            "target": "https://tern.example/plan", "at": "2026-12-08T11:58:00Z"});
        let presence = json!({"quest": "QEST-1", "toDos": [sign, zone], "looks": [tracker]});
        let session = json!({"key": "session:s2", "state": "working", "presence": presence});
        let cell = |_: &str| Some(("MIRROR".to_owned(), "The Mirror Builds".to_owned()));
        let looks = crate::looks::among(std::slice::from_ref(&session), 0, cell);
        crate::looks::todos::beside(looks, &[session], 0, cell)
    }

    /// What each row says of itself, by its key.
    fn told(turned: &Turned) -> Vec<(String, Vec<String>)> {
        let mut looks = listed();
        turned.said_on(&mut looks, clock);
        let told = |look: Look| (look.key, look.offers.told);
        looks.into_iter().map(told).collect()
    }

    fn turn(key: &str, at: Option<i64>, why: &str) -> Turn {
        let (key, why) = (key.to_owned(), why.to_owned());
        Turn { key, at, why }
    }

    const SIGN: &str = "to-do:QEST-1:sign-in";
    const ZONE: &str = "to-do:QEST-1:zone";

    #[test]
    fn a_done_turned_back_is_said_on_its_to_do_s_row_with_when_and_why_and_on_no_other() {
        let untouched = told(&Turned::default());
        let mut turned = Turned::default();
        turned.turns(turn(SIGN, Some(AT), "the key\nisn't on the ring  "));
        let said = told(&turned);
        let sign = [
            "Turned Back: 11:42",
            "Its Session Said: the key isn't on the ring",
            "",
            "The push waits on your key.",
        ];
        let row = |said: &[(String, Vec<String>)], key: &str| {
            let of = said.iter().find(|(of, _)| of == key);
            of.map(|(_, told)| told.clone()).expect("it is listed")
        };
        assert_eq!(row(&said, SIGN), sign, "over what else it says");
        // The to-do beside it and the look say what they said.
        let others = |said: &[(String, Vec<String>)]| -> Vec<(String, Vec<String>)> {
            let other = said.iter().filter(|(key, _)| key != SIGN);
            other.cloned().collect()
        };
        assert_eq!(others(&said).len(), 2, "the two beside it: {said:?}");
        assert_eq!(others(&said), others(&untouched), "another row says it");
        // One that said nothing of itself says it with no line apart.
        turned.turns(turn(ZONE, Some(AT + 60), ""));
        assert_eq!(row(&told(&turned), ZONE), ["Turned Back: 11:43"], "no why");
    }

    #[test]
    fn each_done_turned_back_again_counts_one_more_and_says_the_newest_why() {
        let mut turned = Turned::default();
        turned.turns(turn(SIGN, Some(AT), "not yet"));
        turned.turns(turn(SIGN, Some(AT + 600), "still not"));
        turned.turns(turn(SIGN, None, "no"));
        let lines = turned.0[0].says(&clock);
        let said = [
            "Turned Back: 3 times, first at 11:42",
            "Its Session Said: no",
        ];
        assert_eq!(lines, said, "the first's when, the newest's why");
        // One whose first said no when says none, however many
        // after it did; and a clock that reads none says none.
        let mut undated = Turned::default();
        undated.turns(turn(ZONE, None, ""));
        assert_eq!(undated.0[0].says(&clock), ["Turned Back"], "once, undated");
        undated.turns(turn(ZONE, Some(AT), ""));
        let twice = ["Turned Back: 2 times"];
        assert_eq!(undated.0[0].says(&clock), twice, "the second's when");
        assert_eq!(turned.0[0].says(&|_| None)[0], "Turned Back: 3 times");
    }

    #[test]
    fn a_done_its_session_took_is_kept_no_more_and_the_oldest_gives_way_past_the_most() {
        let mut turned = Turned::default();
        turned.turns(turn(SIGN, Some(AT), "not yet"));
        turned.turns(turn(ZONE, Some(AT), "not yet"));
        turned.took(SIGN);
        let keys = |turned: &Turned| -> Vec<String> {
            let kept = turned.0.iter();
            kept.map(|kept| kept.key.clone()).collect()
        };
        assert_eq!(keys(&turned), [ZONE], "the one taken alone is let go");
        for nth in 0..MOST {
            turned.turns(turn(&format!("to-do:QEST-1:{nth}"), None, ""));
        }
        assert_eq!(turned.0.len(), MOST, "more are kept than the most");
        assert_eq!(keys(&turned)[0], "to-do:QEST-1:0", "the oldest stayed");
        // A why longer than is said is cut.
        turned.turns(turn(SIGN, None, &"y".repeat(WHY_MOST + 1)));
        let why = &turned.0[MOST - 1].why;
        assert_eq!(why.chars().count(), WHY_MOST, "said whole");
    }
}
