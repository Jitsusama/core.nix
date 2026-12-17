//! The minute's line of the loop's turns (turns.rs), as the journal
//! hears it: kept apart from the counting, which it only reads.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Duration;

use super::{FIELDS_SAID, PARTS, Turns, named};

impl Turns {
    /// The minute's line, the turns having taken `took` of `over`: how
    /// many turns and what share of the thread they took; the makings,
    /// those that were whole and those of the rows alone with what
    /// making them took, those that moved no record, those ahead of
    /// the floor, which source called for how many, what lifted the
    /// floor for those ahead of it and what the whole ones were made
    /// for; what was heard of each source and how often it moved;
    /// which fields of the sessions moved, and which of them say more
    /// than how a session does; which files landed and what watches
    /// asked of the places; the records that moved by kind; and what
    /// each part took.
    pub(super) fn line(&self, over: Duration, took: Duration) -> String {
        let mut line = format!(
            "agents: {} turns in {} s took {:.1}% of its thread; {} makings, {} whole in \
             {} ms, {} of the rows in {} ms, {} moved no record, {} ahead of the floor",
            self.count,
            over.as_secs(),
            100.0 * took.as_secs_f64() / over.as_secs_f64(),
            self.makings,
            self.whole.0,
            self.whole.1.as_millis(),
            self.rows.0,
            self.rows.1.as_millis(),
            self.idle,
            self.ahead,
        );
        let pairs = |counts: &BTreeMap<&'static str, (u32, u32)>, word: &str| {
            let mut most: Vec<_> = counts.iter().collect();
            most.sort_by(|one, other| other.1.0.cmp(&one.1.0).then_with(|| one.0.cmp(other.0)));
            let each = most
                .iter()
                .map(|(name, (count, of_them))| format!("{name} {count} ({of_them} {word})"));
            each.collect::<Vec<_>>().join(", ")
        };
        let singles = |counts: Vec<(&str, u32)>, at_most: usize| {
            let mut most = counts;
            most.sort_by(|one, other| other.1.cmp(&one.1).then_with(|| one.0.cmp(other.0)));
            let each = most.iter().take(at_most);
            let each = each.map(|(name, count)| format!("{name} {count}"));
            each.collect::<Vec<_>>().join(", ")
        };
        let plain = |counts: &BTreeMap<&'static str, u32>| {
            let each = counts.iter().map(|(name, count)| (*name, *count));
            singles(each.collect(), usize::MAX)
        };
        let mut part = |named: &str, said: String| {
            if !said.is_empty() {
                let _ = write!(line, "; {named} {said}");
            }
        };
        part("called for by", pairs(&self.called, "ahead"));
        part("ahead by", plain(&self.lifts));
        part("whole for", plain(&self.whole_for));
        part("heard", pairs(&self.heard, "moved"));
        let waits = if self.waits > 0 {
            format!("{}", self.waits)
        } else {
            String::new()
        };
        part("waits ended", waits);
        part(
            "sessions moved by",
            singles(named(&self.fields), FIELDS_SAID),
        );
        part(
            "by more than how they do",
            singles(named(&self.beyond), FIELDS_SAID),
        );
        part("files", singles(named(&self.files), FIELDS_SAID));
        part(
            "watches asked of",
            singles(named(&self.stepped), FIELDS_SAID),
        );
        part("records moved", singles(named(&self.records), usize::MAX));
        let parts = PARTS.iter().zip(&self.took);
        let parts = parts.map(|((_, word), took)| format!("{word} {}", took.as_millis()));
        part("ms", parts.collect::<Vec<_>>().join(", "));
        let (after, told, alone) = self.places;
        part(
            "places made",
            format!("{after} after a making ({told} told), {alone} alone"),
        );
        line
    }
}
