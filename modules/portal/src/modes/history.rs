//! The lines he ran on the command line, kept as his editor keeps
//! its own: every line Return was pressed on, one that named no
//! command or was refused too, since a long one that failed is the
//! one he wants back (Joel, 2026-12-10: "we should have an Ex
//! history like vi has"). Up goes to the one before that begins as
//! the line did when he first pressed it and Down to the one after,
//! past the newest of which is that line as he typed it; Ctrl+P and
//! Ctrl+N go the same two ways through every line, whatever it
//! begins with. A line run again is kept once, as the newest. They
//! are kept while the window lives and in no file.

/// How many lines are kept, the oldest let go first: more than he
/// goes back through by hand, and few enough to hold no count of.
const KEPT: usize = 100;

/// The lines run on the command line and which of them is written
/// there now.
#[derive(Debug, Default)]
pub(super) struct History {
    /// Each line run, the oldest first.
    ran: Vec<String>,
    /// What's being gone through, from the first key that recalls a
    /// line until any other.
    recalling: Option<Recalling>,
}

#[derive(Debug)]
struct Recalling {
    /// The line as he typed it before the first was written, which
    /// going on past the newest puts back.
    typed: String,
    /// Which of the lines is written, or how many there are where
    /// it's the line as typed.
    at: usize,
}

impl History {
    /// Keeps a line Return was pressed on as the newest, where it
    /// says anything.
    pub(super) fn keep(&mut self, line: &str) {
        self.recalling = None;
        if line.is_empty() {
            return;
        }
        self.ran.retain(|ran| ran != line);
        self.ran.push(line.to_owned());
        let over = self.ran.len().saturating_sub(KEPT);
        self.ran.drain(..over);
    }

    /// Whether a line is being gone through.
    pub(super) fn recalling(&self) -> bool {
        self.recalling.is_some()
    }

    /// Takes what's on the line as typed: the next key that recalls
    /// goes from there.
    pub(super) fn ends(&mut self) {
        self.recalling = None;
    }

    /// The line to write over `typed`: the one before the one
    /// written, or after it, among those that begin as the line
    /// first did, or among all of them where `every` is so. None
    /// where there's no such line that way, which leaves the line
    /// be.
    pub(super) fn recall(&mut self, typed: &str, back: bool, every: bool) -> Option<String> {
        let many = self.ran.len();
        let (typed, from) = match &self.recalling {
            Some(recalling) => (recalling.typed.clone(), recalling.at),
            None => (typed.to_owned(), many),
        };
        let begins = if every { "" } else { typed.as_str() };
        let fits = |at: &usize| self.ran[*at].starts_with(begins);
        let at = if back {
            (0..from).rev().find(fits)
        } else {
            let newer = (from + 1..many).find(fits);
            newer.or_else(|| (from < many).then_some(many))
        }?;
        let line = self.ran.get(at).unwrap_or(&typed).clone();
        self.recalling = Some(Recalling { typed, at });
        Some(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A history of the lines given, the oldest first.
    fn of(lines: &[&str]) -> History {
        let mut history = History::default();
        for line in lines {
            history.keep(line);
        }
        history
    }

    /// What each press in turn writes over a line typed as `typed`:
    /// `<` the one before and `>` the one after among those that
    /// begin as it does, `p` and `n` the same among every line.
    fn gone(history: &mut History, typed: &str, presses: &str) -> Vec<Option<String>> {
        let mut line = typed.to_owned();
        let press = |press: char| {
            let said = history.recall(&line, "<p".contains(press), "pn".contains(press));
            if let Some(said) = &said {
                line.clone_from(said);
            }
            said
        };
        presses.chars().map(press).collect()
    }

    fn lines(lines: &[&str]) -> Vec<Option<String>> {
        lines.iter().map(|line| Some((*line).to_owned())).collect()
    }

    #[test]
    fn the_lines_run_are_gone_back_through_from_the_newest_and_on_to_the_line_as_typed() {
        let mut history = of(&["b 2", "Sprout mend the gate", "b 3"]);
        assert_eq!(
            gone(&mut history, "", "<<<"),
            lines(&["b 3", "Sprout mend the gate", "b 2"])
        );
        assert!(history.recalling(), "a line written is being gone through");
        // Before the oldest there's none, and the line is left be.
        assert_eq!(gone(&mut history, "b 2", "<"), [None]);
        assert_eq!(
            gone(&mut history, "b 2", ">>>"),
            lines(&["Sprout mend the gate", "b 3", ""]),
            "past the newest is the line as he typed it"
        );
        assert_eq!(gone(&mut history, "", ">"), [None], "and nothing after it");
        history.ends();
        assert!(!history.recalling(), "any other key ends it");
    }

    #[test]
    fn up_and_down_keep_to_the_lines_that_begin_as_the_line_did() {
        let mut history = of(&["b 2", "Sprout mend the gate", "b 3", "bd 4"]);
        assert_eq!(gone(&mut history, "b ", "<<"), lines(&["b 3", "b 2"]));
        // What was typed is what they begin with, and not what's
        // written now: `b 2` begins none but itself.
        assert_eq!(gone(&mut history, "b 2", ">>"), lines(&["b 3", "b "]));
        history.ends();
        // Ctrl+P and Ctrl+N go through every one, whatever it begins
        // with, and to the line as typed after the newest.
        assert_eq!(
            gone(&mut history, "b ", "pp<nn"),
            lines(&["bd 4", "b 3", "b 2", "Sprout mend the gate", "b 3"])
        );
        assert_eq!(gone(&mut history, "b 3", "nn"), lines(&["bd 4", "b "]));
        history.ends();
        // Where none begins so, nothing is written and nothing is
        // being gone through: the next key starts from the line.
        assert_eq!(gone(&mut history, "q", "<>"), [None, None]);
        assert!(!history.recalling(), "nothing was written");
    }

    #[test]
    fn a_line_run_again_is_kept_once_as_the_newest_and_an_empty_one_not_at_all() {
        let mut history = of(&["b 2", "b 3", "", "b 2"]);
        assert_eq!(
            gone(&mut history, "", "<<<"),
            [lines(&["b 2", "b 3"]), vec![None]].concat()
        );
        // Keeping one ends the going through.
        history.keep("ls");
        assert!(!history.recalling(), "a line run is gone through no more");
        assert_eq!(gone(&mut history, "", "<"), lines(&["ls"]));
    }

    #[test]
    fn no_more_lines_are_kept_than_he_d_go_back_through() {
        let mut history = History::default();
        for nth in 0..=KEPT {
            history.keep(&format!("b {nth}"));
        }
        let all = gone(&mut history, "", &"<".repeat(KEPT + 1));
        assert_eq!(all[0], Some(format!("b {KEPT}")), "the newest is kept");
        assert_eq!(
            all[KEPT - 1],
            Some("b 1".to_owned()),
            "the oldest but one too"
        );
        assert_eq!(all[KEPT], None, "the oldest was let go");
    }
}
