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
    /// for; how many turns left what the sessions said to a watch's
    /// pace; what was heard of each source and how often it moved;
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
        let some = |count: u32| {
            if count > 0 {
                format!("{count}")
            } else {
                String::new()
            }
        };
        part("left to a watch's pace", some(self.left));
        part("heard", pairs(&self.heard, "moved"));
        part("waits ended", some(self.waits));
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use crate::turns::{SAID_EVERY, Turns, Weighing};

    // A turn that lets no making run is in no count of the makings,
    // so a cut that leaves most turns to a watch's pace would show
    // only as makings gone, with nothing to say they were spared.
    #[test]
    fn a_minute_says_how_many_turns_were_left_to_a_watchs_pace() {
        let start = Instant::now();
        let mut turns = Turns::from(start);
        let footer = Weighing {
            heard: vec![("sessions", true)],
            fields: vec!["presence.footer.right".to_owned()],
            left: true,
            ..Weighing::default()
        };
        for second in [0, 1] {
            let began = turns.turned(start + Duration::from_secs(second));
            turns.weighed(&footer, began + Duration::from_millis(700));
            turns.places_alone(false, began + Duration::from_millis(700));
        }
        let line = turns.said(start + SAID_EVERY).unwrap_or_default();
        assert!(
            line.contains("0 ahead of the floor; left to a watch's pace 2; heard sessions 2"),
            "the two turns a footer moved are said left, after the makings: {line}"
        );
    }
}
