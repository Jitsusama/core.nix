//! What a link's log says of the sessions living elsewhere that its
//! other end is left untold of.
//!
//! A node that tells stubs tells one link no more than
//! [`MOST_FROM`](super::stubs::MOST_FROM) sessions of a machine and
//! [`TOLD_MOST`](super::stubs::TOLD_MOST) in all ([`super::stubs`]),
//! and each past them was said in a line of its own, once a link.
//! With some fifty rooms linked and 256 told in all, every link was
//! at its most in all, so about a hundred sessions a link were left
//! out: one home's node said 5,480 such lines in the minute it
//! dialled its rooms again on 7 December 2026 and 879 in the ten
//! minutes after, over a third of its log, each naming no session
//! and all but alike.
//!
//! So they are counted, and one line says how many and why: at the
//! link's first keep after any is left out, then at a keep once
//! [`SAID_EVERY`] has passed since the last line, and as the link
//! ends, left or dropped: every end but a node killed outright,
//! whose links' counts since their last lines are lost, all of them
//! where it falls inside a link's first minute. The first waits for
//! a keep since a link
//! made again meets its most a few sessions a pass, as the links
//! beside it come back: a line at the first pass counted a handful
//! and the rest waited ten minutes. A session is counted once for as
//! long as its link stands, as it was said once, so each line after
//! a link's first says how many more: a link's lines add up to the
//! sessions it ever left out, not to those its other end lacks now.

use std::collections::BTreeMap;

use tokio::time::Instant;

use super::set_aside::SAID_EVERY;

/// How many causes one line counts apart. A cause is a cap's own
/// words, most of them with a machine's name, and few machines are
/// at their most of one link at once, so this only bounds what a
/// link holds between two lines: past these a session is counted
/// with no cause, and the line says the rest are of more causes than
/// it counted.
const WHYS_COUNTED: usize = super::stubs::MOST;

/// How many causes a line says, those of the most sessions first.
const WHYS_SAID: usize = 3;

/// The sessions living elsewhere a link left its other end untold of
/// since its log last said so.
#[derive(Debug, Default)]
pub(in crate::link) struct Gathered {
    /// How many were left out for each cause, in the words that say
    /// it.
    whys: BTreeMap<String, usize>,
    /// How many were left out for a cause past [`WHYS_COUNTED`].
    uncounted: usize,
    /// When the last line was said, by the link's clock.
    said: Option<Instant>,
}

impl Gathered {
    /// Counts one session left out because of `why`.
    pub(in crate::link) fn add(&mut self, why: &str) {
        if let Some(count) = self.whys.get_mut(why) {
            *count += 1;
        } else if self.whys.len() < WHYS_COUNTED {
            self.whys.insert(why.to_owned(), 1);
        } else {
            self.uncounted += 1;
        }
    }

    /// What the log says at a keep, at `at`, of those gathered, left
    /// untold to `other`, and then none is gathered: nothing where
    /// none was, or where a line was said within [`SAID_EVERY`].
    pub(in crate::link) fn owed(&mut self, other: &str, at: Instant) -> Option<String> {
        let lately = |said: Instant| at.saturating_duration_since(said) < SAID_EVERY;
        if self.said.is_some_and(lately) {
            return None;
        }
        let line = self.left(other)?;
        self.said = Some(at);
        Some(line)
    }

    /// What the log says of those gathered as the link ends, however
    /// lately a line was said, and then none is gathered: nothing
    /// where none was. It says how many more where the link said a
    /// line before, and of how many causes the rest past those named
    /// are, or of more than it counted apart where some went
    /// uncounted: how many causes those were of nothing kept. It
    /// reads no clock, so a link dropped off its runtime says it too.
    pub(in crate::link) fn left(&mut self, other: &str) -> Option<String> {
        let whys = std::mem::take(&mut self.whys);
        let uncounted = std::mem::take(&mut self.uncounted);
        let count = whys.values().sum::<usize>() + uncounted;
        if count == 0 {
            return None;
        }
        let mut most: Vec<(&String, &usize)> = whys.iter().collect();
        most.sort_by(|(a, mine), (b, theirs)| theirs.cmp(mine).then(a.cmp(b)));
        let mut said: Vec<String> = (most.iter().take(WHYS_SAID))
            .map(|(why, left)| format!("{left} as {}", crate::declared::controls_escaped(why)))
            .collect();
        let rest = most.iter().skip(WHYS_SAID);
        let more = rest.map(|(_, left)| **left).sum::<usize>() + uncounted;
        if more > 0 {
            let others = most.len().saturating_sub(WHYS_SAID);
            said.push(if uncounted > 0 {
                format!("and {more} for more than {others} other causes")
            } else if others == 1 {
                format!("and {more} for 1 other cause")
            } else {
                format!("and {more} for {others} other causes")
            });
        }
        let sessions = if count == 1 { "session" } else { "sessions" };
        let since = if self.said.is_some() { " more" } else { "" };
        Some(format!(
            "{other} isn't told of {count}{since} {sessions} living elsewhere, each counted \
             once a link: {}",
            said.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    // Past the causes a line counts apart, how many causes the rest
    // were of is not known (the round on this line, 000099 F33): the
    // line said them as one cause more, so nine sessions of nine
    // causes read as nine of one.
    #[test]
    fn those_of_causes_past_the_most_counted_apart_are_said_as_of_more_than_it_counted() {
        let mut gathered = Gathered::default();
        for nth in 0..WHYS_COUNTED + 2 {
            gathered.add(&format!("wren{nth:03} already has 64 told"));
        }

        let line = gathered.left("kestrel").expect("a line of those gathered");

        let rest = WHYS_COUNTED - WHYS_SAID;
        let ending = format!(", and {} for more than {rest} other causes", rest + 2);
        assert!(
            line.ends_with(&ending),
            "the rest are of more causes than were counted: {line}"
        );
    }

    // The rounds on this line (000098 F2, 000099 F20 and F26, 000100
    // F38) found the counter proved only through a link, which can't
    // reach these edges or can't tell them apart. A keep with none
    // gathered says nothing and marks no line said, so the first
    // left out after it is said at the next keep, whole.
    #[test]
    fn a_keep_with_none_gathered_says_nothing_and_holds_nothing_back_after() {
        let mut gathered = Gathered::default();
        let at = Instant::now();
        assert_eq!(gathered.owed("kestrel", at), None, "none is gathered");

        gathered.add("wren already has 64 told");
        let line = gathered.owed("kestrel", at + Duration::from_secs(60));

        assert_eq!(
            line.as_deref(),
            Some(
                "kestrel isn't told of 1 session living elsewhere, each counted once a link: 1 \
                 as wren already has 64 told"
            ),
            "the quiet keep before it held nothing back"
        );
    }

    // A keep says those gathered since a line once ten minutes have
    // passed since it, and none a moment sooner; the ten minutes run
    // from the last line, whatever keeps came between.
    #[test]
    fn a_keep_says_those_gathered_since_a_line_at_ten_minutes_and_no_sooner() {
        let mut gathered = Gathered::default();
        let at = Instant::now();
        gathered.add("wren already has 64 told");
        assert!(gathered.owed("kestrel", at).is_some(), "the first is said");
        gathered.add("wren already has 64 told");
        gathered.add("gull already has 64 told");

        let short = at + SAID_EVERY.saturating_sub(Duration::from_millis(1));
        assert_eq!(gathered.owed("kestrel", short), None, "a moment short");
        let line = gathered.owed("kestrel", at + SAID_EVERY);

        assert_eq!(
            line.as_deref(),
            Some(
                "kestrel isn't told of 2 more sessions living elsewhere, each counted once a \
                 link: 1 as gull already has 64 told, 1 as wren already has 64 told"
            ),
            "those gathered meanwhile are said at ten minutes, and as more"
        );
        assert_eq!(
            gathered.owed("kestrel", at + SAID_EVERY * 2),
            None,
            "none since"
        );
    }

    // As a link ends its line waits for no ten minutes, and says
    // nothing where none is gathered.
    #[test]
    fn a_link_that_ends_says_those_gathered_however_lately_a_line_was_said() {
        let mut gathered = Gathered::default();
        assert_eq!(gathered.left("kestrel"), None, "none is gathered");
        gathered.add("wren already has 64 told");
        assert!(
            gathered.owed("kestrel", Instant::now()).is_some(),
            "the first"
        );
        gathered.add("4096 are told in all");

        let line = gathered.left("kestrel").expect("a line of the one since");

        assert!(
            line.starts_with("kestrel isn't told of 1 more session living"),
            "{line}"
        );
        assert_eq!(gathered.left("kestrel"), None, "and it is said once");
    }

    // The rest past the three causes named are counted together with
    // how many causes they are of, and a cause is said with what
    // could start a line of its own escaped.
    #[test]
    fn the_rest_are_said_with_how_many_causes_they_are_of_and_a_cause_escaped() {
        let mut gathered = Gathered::default();
        for (why, left) in [
            ("gull", 4),
            ("heron", 3),
            ("wr\nen", 2),
            ("osprey", 1),
            ("tern", 1),
        ] {
            for _ in 0..left {
                gathered.add(&format!("{why} already has 64 told"));
            }
        }

        let line = gathered.left("kestrel").expect("a line of those gathered");

        assert_eq!(
            line,
            "kestrel isn't told of 11 sessions living elsewhere, each counted once a link: 4 \
             as gull already has 64 told, 3 as heron already has 64 told, 2 as wr\\nen \
             already has 64 told, and 2 for 2 other causes"
        );
    }
}
