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
//! each look, and still once found: a record that says his lines
//! twice, the same command run again, has the earlier saying where
//! his would be while it's drawn only that far, and he was left on
//! it with all the talk after it under him. The nearest that line
//! are his, so the look that finds the talk whole puts him on his
//! own. The wait for a talk drawn again ends the looking, and a
//! key of his, which goes from where a look put him.

use std::time::Instant;

use alacritty_terminal::term::Term;

use super::{Joined, Listener, REDRAWN, Stood};

impl Joined {
    /// Puts him on his rows in a talk drawn again, by the count from
    /// its top or, where none near that read as his, near the line
    /// he was on counted from its end, and says what is still sought
    /// from its end: nothing where the count found them.
    pub(super) fn seeks_from_end(
        &self,
        screen: &mut Term<Listener>,
        was: Stood,
        cleared: Instant,
    ) -> Option<(i32, usize, Instant)> {
        let counted = self.finds(screen, was);
        if !counted {
            self.finds_near(screen, was, was.line);
        }
        (!counted).then_some((was.line, was.back, cleared))
    }

    /// Looks once more for the rows a talk drawn again had nowhere
    /// near the line its top counts him to, near the line he was on
    /// counted from its end, and says where that leaves him: on
    /// them and still sought, or as he `was` with them still sought
    /// or the wait run out.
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
            let on = Stood::on(screen, &self.bare);
            return Ok(Stood {
                ended: was.ended,
                ..on
            });
        }
        Err(was)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::super::tests::{shown, stood, told_until};
    use crate::modes::Motion;

    /// Looks at a talk that says his thirty lines twice, far apart,
    /// as a record does the same command run again, while it is
    /// drawn as far as the first saying, and again once it is whole.
    /// The first saying is then as far from the talk's end as his
    /// rows were and reads as they did; once the end is there, his
    /// own are the ones that far from it. `earlier` has it looked at
    /// before that too, drawn only as far as the lines over the
    /// first saying, where no rows read as his.
    fn looked_at_on_his_lines_said_before(earlier: bool) {
        let script = "stty -echo; lines() { i=1; while [ $i -le 30 ]; do echo line $i; \
                      i=$((i+1)); done; }; lines; printf end; read -r go; \
                      printf '\\033[2J\\033[H\\033[3J'; i=0; while [ $i -lt 3000 ]; do \
                      echo more $i; i=$((i+1)); done; printf part; read -r go; \
                      printf '\\r'; lines; printf half; read -r go; \
                      printf '\\r'; i=0; while [ $i -lt 500 ]; do echo other $i; \
                      i=$((i+1)); done; lines; printf again; sleep 30";
        let (joined, _, _) = shown(script, "end");
        joined.stand(true);
        joined.go(Motion::Up, 8);
        let was = (stood(&joined), joined.back());
        assert_eq!(was, (((3, 2), "line 23".into()), 5), "where he stood");
        told_until(&joined, "part");
        if earlier {
            joined.keep(Instant::now());
        }
        told_until(&joined, "half");
        joined.keep(Instant::now());
        let on = (stood(&joined), joined.back());
        assert_eq!(on, was, "on the first saying, the only one drawn yet");
        told_until(&joined, "again");
        joined.keep(Instant::now());
        let on = (stood(&joined), joined.back());
        assert_eq!(
            on, was,
            "he was left on the first saying of his lines, all the talk after it under him"
        );
    }

    #[test]
    fn a_talk_first_looked_at_drawn_as_far_as_his_lines_said_before_leaves_him_on_his_own() {
        // The first look since the talk was cleared finds the first
        // saying where his rows would be, counted from its end.
        looked_at_on_his_lines_said_before(false);
    }

    #[test]
    fn a_talk_looked_at_again_drawn_as_far_as_his_lines_said_before_leaves_him_on_his_own() {
        // A look before found no rows that read as his, so they were
        // still looked for from the talk's end when the first saying
        // was drawn.
        looked_at_on_his_lines_said_before(true);
    }
}
