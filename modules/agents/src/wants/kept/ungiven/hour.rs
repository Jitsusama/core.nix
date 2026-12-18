//! What moved among the answers that reached nobody since the
//! journal last said it, and the line it says of that each hour.

use super::STAND_AT_MOST;

/// How many whys are counted apart in that time: the node's own name
/// sessions and machines, so they are without number.
const WHYS_AT_MOST: usize = 8;

/// What moved since the journal last said it. Held in memory alone:
/// a daemon started again counts anew, and serves each record that
/// stands as for the first time.
#[derive(Clone, Debug, Default)]
pub(super) struct Hour {
    /// When the counting began; none while nothing stands or moved.
    pub(super) since: Option<i64>,
    /// How many answers reached nobody for each why, `WHYS_AT_MOST`
    /// whys at the most, and how many for a why past those.
    whys: Vec<(String, u32)>,
    more: u32,
    /// How many records a making served for the first time.
    pub(super) served: u32,
    /// How many he cleared.
    pub(super) cleared: u32,
    /// How many were let go unread for the count: each is a wrong,
    /// and none is wanted.
    pub(super) dropped: u32,
}

impl Hour {
    /// Counts an answer that reached nobody for `why`.
    pub(super) fn counted(&mut self, why: &str) {
        if let Some((_, count)) = self.whys.iter_mut().find(|(known, _)| known == why) {
            *count += 1;
        } else if self.whys.len() < WHYS_AT_MOST {
            self.whys.push((why.to_owned(), 1));
        } else {
            self.more += 1;
        }
    }

    /// Whether anything was counted.
    pub(super) fn moved(&self) -> bool {
        let made = !self.whys.is_empty() || self.more > 0;
        made || self.served > 0 || self.cleared > 0 || self.dropped > 0
    }

    /// The journal's line of what was counted over `minutes`, with
    /// how many records `stand` unread at its end: how many answers
    /// reached nobody, by why, the most first.
    pub(super) fn line(mut self, minutes: i64, stand: usize) -> String {
        self.whys
            .sort_by(|(a, most), (b, fewer)| fewer.cmp(most).then_with(|| a.cmp(b)));
        let all: u32 = self.whys.iter().map(|(_, count)| count).sum::<u32>() + self.more;
        let mut by_why: Vec<String> = self
            .whys
            .iter()
            .map(|(why, count)| format!("{count} \"{why}\""))
            .collect();
        if self.more > 0 {
            by_why.push(format!("{} for other whys", self.more));
        }
        if by_why.is_empty() {
            by_why.push("none".to_owned());
        }
        // More stand than the count holds to only where none is left
        // that it may let go (`Records::bounded`).
        let over = if stand > STAND_AT_MOST {
            format!(
                ", more than the {STAND_AT_MOST} held to, each bearing words the person \
                 typed, which are let go for no count"
            )
        } else {
            String::new()
        };
        format!(
            "agents: answers of the person's that reached nobody, in {minutes} min: {all}, \
             by why: {}; served as a row: {}; cleared by the person: {}; standing unread: \
             {stand}{over}; let go unread for the count: {}",
            by_why.join(", "),
            self.served,
            self.cleared,
            self.dropped
        )
    }
}
