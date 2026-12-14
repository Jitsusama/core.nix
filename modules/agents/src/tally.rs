//! How many cells of a list stand each way, and how that is said: on a
//! part's side, in a headline, on a fold, and as the strip a row draws.
//! Every count of cells is one of these, taken from the one judgement
//! (realm.rs), so the top, a lens, a network and a machine say the same
//! cells the same way and their counts sum.

use serde_json::{Value, json};

use crate::realm::Cell;
use crate::said::Said;
use crate::standing::{STANDINGS, Standing};

/// How many readings a strip holds at the most. A strip is drawn in a
/// row's graph column, ten characters of two readings each, and the
/// shell draws the first twenty of what it's given, so more would ride
/// every answer and never be seen (B3QV1X's ruling, 2026-12-14); a
/// longer list is read at even steps, which keeps its shape, the most
/// urgent first.
pub const STRIP_MOST: usize = 20;

/// The cells of a list, counted by how they stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    counts: [usize; STANDINGS.len()],
}

impl Tally {
    /// The count of `cells`.
    pub fn of<'a, 'c: 'a>(cells: impl IntoIterator<Item = &'a Cell<'c>>) -> Self {
        Self::standing(cells.into_iter().map(|cell| cell.stands))
    }

    /// The count of cells standing as each of `stands` says one does, for
    /// a list held by how its cells stand alone (survey.rs).
    pub fn standing(stands: impl IntoIterator<Item = Standing>) -> Self {
        let mut tally = Self::default();
        for stands in stands {
            tally.counts[at(stands)] += 1;
        }
        tally
    }

    /// How many stand as `stands`.
    pub fn count(&self, stands: Standing) -> usize {
        self.counts[at(stands)]
    }

    /// How many there are that haven't ended.
    pub fn live(&self) -> usize {
        STANDINGS
            .into_iter()
            .filter(|stands| stands.lives())
            .map(|stands| self.count(stands))
            .sum()
    }

    /// How many there are, ended ones too.
    pub fn all(&self) -> usize {
        self.counts.iter().sum()
    }

    /// How many stand as `stands`, as the launcher counts them ("1 needs
    /// you", "3 moving"), or none where none does.
    pub fn counted(&self, stands: Standing, words: &Said) -> Option<String> {
        let count = self.count(stands);
        let key = match stands {
            Standing::Needs if count == 1 => "needsCount",
            Standing::Needs => "needCount",
            Standing::Stuck => "stuckCount",
            Standing::Paused => "pausedCount",
            Standing::Moving => "movingCount",
            Standing::Quiet => "quietCount",
            Standing::Dormant => "dormantCount",
            Standing::Unreachable => "unreachableCount",
            Standing::Ended => "endedCount",
        };
        (count > 0).then(|| words.fill(key, &[("count", &count.to_string())]))
    }

    /// How many are moving of the live, "3 of 12 moving".
    pub fn moving_of(&self, words: &Said) -> String {
        let moving = self.count(Standing::Moving).to_string();
        let live = self.live().to_string();
        words.fill("movingOf", &[("count", &moving), ("all", &live)])
    }

    /// What a row of the list says at its right: how many need Joel and
    /// how many are stuck, each only where some do and in its role, then
    /// how many of the live are moving, which gives way first. A list
    /// whose cells all stand one way at rest says that count alone, since
    /// none of them moving says nothing of them, and a list of no cell
    /// says none.
    pub fn side(&self, words: &Said) -> Vec<Value> {
        if self.all() == 0 {
            return vec![json!({"said": words.word("none"), "keep": 1})];
        }
        let alike = STANDINGS
            .into_iter()
            .find(|stands| self.count(*stands) == self.all() && self.all() > 0)
            .filter(|stands| *stands != Standing::Moving);
        if let Some(said) = alike.and_then(|stands| self.counted(stands, words)) {
            let mut item = json!({"said": said, "keep": 1});
            if let Some(hue) = alike.and_then(wrong) {
                item["hue"] = json!(hue);
            }
            return vec![item];
        }
        let wrong: Vec<Value> = [Standing::Needs, Standing::Stuck]
            .into_iter()
            .filter_map(|stands| {
                Some(json!({"said": self.counted(stands, words)?, "hue": stands.hue()}))
            })
            .collect();
        let moving = json!({"said": self.moving_of(words)});
        let mut side: Vec<Value> = wrong.into_iter().chain([moving]).collect();
        let most = side.len();
        for (at, item) in side.iter_mut().enumerate() {
            item["keep"] = json!(most - at);
        }
        side
    }

    /// What a fold of the list says: each standing some of them have, in
    /// the one order, with no role of its own on a row already muted.
    pub fn each(&self, words: &Said) -> Vec<Value> {
        STANDINGS
            .into_iter()
            .filter_map(|stands| Some(json!({"said": self.counted(stands, words)?})))
            .collect()
    }

    /// A side as one line, its parts in the order said.
    pub fn said(side: &[Value]) -> String {
        let parts: Vec<&str> = side
            .iter()
            .filter_map(|item| item["said"].as_str())
            .collect();
        parts.join(" \u{b7} ")
    }

    /// The strip a row of the list draws: a reading a live cell, the
    /// most urgent first and tallest, `STRIP_MOST` at the most, warning
    /// where one needs Joel.
    pub fn strip(&self) -> Value {
        let readings: Vec<f64> = STANDINGS
            .into_iter()
            .filter_map(|stands| Some((stands.strip()?, self.count(stands))))
            .flat_map(|(height, count)| std::iter::repeat_n(height, count))
            .collect();
        let values: Vec<f64> = if readings.len() > STRIP_MOST {
            (0..STRIP_MOST)
                .map(|step| readings[step * readings.len() / STRIP_MOST])
                .collect()
        } else {
            readings
        };
        json!({"shape": "strip", "values": values, "warn": self.count(Standing::Needs) > 0})
    }
}

/// Where a standing's count is kept.
fn at(stands: Standing) -> usize {
    STANDINGS
        .into_iter()
        .position(|one| one == stands)
        .unwrap_or(0)
}

/// The role a standing is counted in where it says something is wrong.
fn wrong(stands: Standing) -> Option<&'static str> {
    stands.hue().filter(|hue| *hue != "muted")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;

    fn words() -> Said {
        Said::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read")
    }

    /// A tally of this many cells standing each way.
    fn of(counts: &[(Standing, usize)]) -> Tally {
        let record = json!({});
        let cells: Vec<Cell> = counts
            .iter()
            .flat_map(|(stands, count)| {
                std::iter::repeat_n(
                    Cell {
                        session: Session(&record),
                        stands: *stands,
                    },
                    *count,
                )
            })
            .collect();
        Tally::of(&cells)
    }

    #[test]
    fn a_list_says_what_is_wrong_first_then_how_many_of_the_live_move() {
        let words = words();
        let tally = of(&[
            (Standing::Needs, 1),
            (Standing::Stuck, 1),
            (Standing::Moving, 3),
            (Standing::Quiet, 1),
            (Standing::Unreachable, 1),
            (Standing::Ended, 4),
        ]);
        assert_eq!(
            json!(tally.side(&words)),
            json!([
                {"said": "1 needs you", "hue": "alert", "keep": 3},
                {"said": "1 stuck", "hue": "warning", "keep": 2},
                {"said": "3 of 7 moving", "keep": 1},
            ]),
            "the ended are counted in no share of the live"
        );
        assert_eq!(
            Tally::said(&tally.side(&words)),
            "1 needs you \u{b7} 1 stuck \u{b7} 3 of 7 moving"
        );
        let calm = of(&[(Standing::Moving, 3)]);
        assert_eq!(Tally::said(&calm.side(&words)), "3 of 3 moving");
        let needing = of(&[(Standing::Needs, 2), (Standing::Quiet, 1)]);
        assert_eq!(
            Tally::said(&needing.side(&words)),
            "2 need you \u{b7} 0 of 3 moving"
        );
    }

    #[test]
    fn a_list_at_rest_one_way_says_that_count_alone() {
        let words = words();
        let quiet = of(&[(Standing::Quiet, 300)]);
        assert_eq!(
            json!(quiet.side(&words)),
            json!([{"said": "300 quiet", "keep": 1}])
        );
        let stuck = of(&[(Standing::Stuck, 2)]);
        assert_eq!(
            json!(stuck.side(&words)),
            json!([{"said": "2 stuck", "hue": "warning", "keep": 1}]),
            "what is wrong keeps its role"
        );
        assert_eq!(
            json!(of(&[]).side(&words)),
            json!([{"said": "none", "keep": 1}]),
            "a list of none says none, as every count of none does"
        );
    }

    #[test]
    fn a_fold_counts_each_standing_it_holds_in_the_one_order() {
        let tally = of(&[(Standing::Unreachable, 1), (Standing::Quiet, 2)]);
        assert_eq!(
            json!(tally.each(&words())),
            json!([{"said": "2 quiet"}, {"said": "1 out of reach"}])
        );
    }

    #[test]
    fn a_strip_reads_each_live_cell_and_never_more_than_its_most() {
        let tally = of(&[
            (Standing::Quiet, 1),
            (Standing::Needs, 1),
            (Standing::Paused, 1),
            (Standing::Moving, 2),
            (Standing::Ended, 9),
        ]);
        assert_eq!(
            tally.strip(),
            json!({"shape": "strip", "values": [1.0, 0.3, 0.6, 0.6, 0.2], "warn": true}),
            "in the order of the standings, an ended cell drawn nowhere"
        );
        let many = of(&[(Standing::Stuck, 10), (Standing::Quiet, 4_990)]);
        let strip = many.strip();
        let values = strip["values"].as_array().expect("a strip has values");
        assert_eq!(values.len(), STRIP_MOST, "five thousand cells draw twenty");
        assert_eq!(values[0], 0.85, "the most urgent still lead");
        assert_eq!(
            strip["warn"], false,
            "stuck alone warns of nothing to answer"
        );
    }
}
