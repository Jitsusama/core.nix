//! Keeps the sets and the VPN pin current across table and cgroup replacements.

use std::time::{Duration, Instant};

/// The ruleset generation and the cgroup IDs nft resolved the paths to.
type Identity = (u32, Vec<u64>);

#[derive(Default)]
pub struct Loaded {
    checked: Option<Instant>,
    text: [String; 2],
    expected: Option<Identity>,
}

impl Loaded {
    /// A change goes in at once. Otherwise check every five seconds for
    /// a switch that emptied the table or a unit remade at the same path.
    /// An unreadable identity or failed write keeps the periodic reload.
    /// The pin goes separately so its refusal never rolls the sets back.
    pub fn apply(
        &mut self,
        now: Instant,
        text: [String; 2],
        identify: impl FnOnce() -> Option<Identity>,
        mut transact: impl FnMut(&str) -> bool,
    ) -> Option<bool> {
        let same = text == self.text;
        if same
            && self
                .checked
                .is_some_and(|at| now - at < Duration::from_secs(5))
        {
            return None;
        }
        self.checked = Some(now);
        let before = identify();
        if same && before.is_some() && before == self.expected {
            return None;
        }
        let sets = transact(&text[0]);
        let pin = transact(&text[1]);
        // Count only guaranteed commits. Flushing an empty chain does
        // not advance the generation. An extra commit (even one between
        // our writes) must force a refresh, not become the new baseline.
        self.expected = before.filter(|_| sets && pin).map(|(generation, ids)| {
            let sets = u32::from(text[0].contains("add element "));
            let rules = u32::from(text[1].contains("add rule "));
            (generation.wrapping_add(sets + rules), ids)
        });
        self.text = text;
        Some(pin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_rules_need_no_reload_but_a_switch_or_a_new_group_does() {
        let start = Instant::now();
        let mut loaded = Loaded::default();
        let text = || {
            [
                "add element sets".into(),
                "flush chain inet shaper pin\n".into(),
            ]
        };
        let mut step = |second, texts, generation: Option<u32>, id| {
            loaded.apply(
                start + Duration::from_secs(second),
                texts,
                || generation.map(|g| (g, vec![id])),
                |_| true,
            )
        };
        assert_eq!(step(0, text(), Some(10), 1), Some(true));
        assert_eq!(step(5, text(), Some(11), 1), None, "only our sets changed");
        assert_eq!(step(10, text(), Some(12), 1), Some(true), "switch");
        assert_eq!(step(15, text(), Some(13), 2), Some(true), "replacement");
        assert_eq!(step(20, text(), None, 2), Some(true), "unreadable");
        let mut call = text();
        call[0] = "calling".into();
        assert_eq!(step(21, call, Some(15), 2), Some(true), "call at once");
    }

    #[test]
    fn both_transactions_must_take_before_skipping_a_write() {
        let mut loaded = Loaded::default();
        let start = Instant::now();
        let mut step = |second, generation, refused| {
            loaded.apply(
                start + Duration::from_secs(second),
                [
                    "add element sets".into(),
                    "flush\nadd rule inet shaper pin ...\n".into(),
                ],
                || Some((generation, vec![1])),
                |text| !text.starts_with(refused),
            )
        };
        assert_eq!(
            step(0, 10, "add element"),
            Some(true),
            "pin independent of sets"
        );
        assert_eq!(step(5, 12, "flush"), Some(false), "pin refused");
        assert_eq!(step(10, 14, "none"), Some(true), "retry");
        assert_eq!(step(15, 16, "none"), None, "both commits counted");
        assert_eq!(step(20, 17, "none"), Some(true), "external change");
    }
}
