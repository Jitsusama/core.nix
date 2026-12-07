//! What a link's log says of the sessions living elsewhere that its
//! other end is left untold of.
//!
//! A node that tells stubs tells one link no more than
//! [`MOST_FROM`](super::stubs::MOST_FROM) sessions of a machine and
//! [`MOST`](super::stubs::MOST) in all ([`super::stubs`]), and each
//! past them was said in a line of its own, once a link. With some
//! fifty rooms linked, every link is at its most in all, so about a
//! hundred sessions a link are left out: one home's node said 5,480
//! such lines in the minute it dialled its rooms again on 7 December
//! 2026 and 879 in the ten minutes after, over a third of its log,
//! each naming no session and all but alike.
//!
//! So they are counted, and one line says how many and why: at the
//! link's first keep after any is left out, then at a keep once
//! [`SAID_EVERY`] has passed since the last line, and as the link
//! ends, however it ends. The first waits for a keep since a link
//! made again meets its most a few sessions a pass, as the links
//! beside it come back: a line at the first pass counted a handful
//! and the rest waited ten minutes. A session is counted once for as
//! long as its link stands, as it was said once, so each line after
//! a link's first says how many more.

use std::collections::BTreeMap;

use tokio::time::Instant;

use super::set_aside::SAID_EVERY;

/// How many causes one line counts apart: a cause names a machine,
/// and no more machines are told of over a link than this.
const WHYS_COUNTED: usize = super::stubs::MOST;

/// How many causes a line says, those of the most sessions first.
const WHYS_SAID: usize = 3;

/// The sessions living elsewhere a link left its other end untold of
/// since its log last said so.
#[derive(Debug, Default)]
pub(super) struct Gathered {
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
    pub(super) fn add(&mut self, why: &str) {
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
    pub(super) fn owed(&mut self, other: &str, at: Instant) -> Option<String> {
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
    /// line before. It reads no clock, so a link dropped off its
    /// runtime says it too.
    pub(super) fn left(&mut self, other: &str) -> Option<String> {
        let whys = std::mem::take(&mut self.whys);
        let uncounted = std::mem::take(&mut self.uncounted);
        let count = whys.values().sum::<usize>() + uncounted;
        if count == 0 {
            return None;
        }
        let mut most: Vec<(&String, &usize)> = whys.iter().collect();
        most.sort_by(|(a, left), (b, other)| other.cmp(left).then(a.cmp(b)));
        let mut said: Vec<String> = (most.iter().take(WHYS_SAID))
            .map(|(why, left)| format!("{left} as {}", crate::declared::controls_escaped(why)))
            .collect();
        let rest = most.iter().skip(WHYS_SAID);
        let more = rest.map(|(_, left)| **left).sum::<usize>() + uncounted;
        if more > 0 {
            let others = most.len().saturating_sub(WHYS_SAID) + usize::from(uncounted > 0);
            let causes = if others == 1 { "cause" } else { "causes" };
            said.push(format!("and {more} for {others} other {causes}"));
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
}
