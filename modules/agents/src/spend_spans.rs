//! What the cells of a network or a machine spent over the spans of
//! spend-watch's that aren't today: the last hour, the week and the
//! month, each a figure under the page's AI Spend. Spend-watch says a
//! span by session and never by network or machine
//! (`sessionsOver`), so each is summed here over the cells the page
//! holds now: a cell that left it, or ended, since the span began is
//! not in the sum, as it is not in today's.
//!
//! Each says what the page's own AI Spend would of a day: an amount
//! where its cells spent a cent, none where the watch read a day and
//! they didn't, the mark of a figure unread where it read none, and
//! nothing while the screen is shared, the row keeping its place.
//!
//! The watch's book names only sessions that spent in the last seven
//! days. One it doesn't name spent nothing this hour or this week, but
//! what it spent earlier in the month nothing says, so a month over any
//! such cell is unread: a sum short of a cell is never said as the whole.

use ready_rows::money::{dollars, maybe_about};
use serde_json::Value;

use crate::page::{Row, figure};
use crate::ready;
use crate::survey::{Cell, SpendSeen, Survey};
use crate::surveyed;

/// The spans said, by spend-watch's name for each, which is the id each
/// row and its name in the vocabulary end with.
pub const SPANS: [&str; 3] = ["hour", "week", "month"];

/// The one span a cell the book doesn't name leaves unsaid.
const MONTH: &str = "month";

/// What `cells` spent together over `span`, and whether any of it is an
/// estimate; none where that can't be said: no book is held, or it is
/// the month's and the book names one of them nowhere.
fn summed(spend: Option<&Value>, cells: &[&Cell], span: &str) -> Option<(f64, bool)> {
    let book = spend?.get("sessionsOver")?;
    let named = |cell: &&Cell| book[cell.session].is_object();
    if span == MONTH && !cells.iter().all(named) {
        return None;
    }
    let each = cells
        .iter()
        .filter_map(|cell| surveyed::spent_over(spend, cell.session, span));
    Some(each.fold((0.0, false), |(sum, about), (spent, estimated)| {
        (sum + spent, about || estimated)
    }))
}

/// The three figures under AI Spend on the page at `place`, of the
/// `cells` it holds, where `seen` is how the collection stands as that
/// page's own AI Spend reads it.
#[must_use]
pub fn rows(survey: &Survey, place: &str, cells: &[&Cell], seen: SpendSeen) -> Vec<Row> {
    let spoken = survey.spoken;
    let parent = ready::key(place, "spend");
    let row = |span: &&str| {
        let id = format!("spend:{span}");
        let name = spoken.name(&format!("agents:{id}"));
        let said = match (seen, summed(survey.spend, cells, span)) {
            (SpendSeen::Hidden, _) => None,
            (SpendSeen::Unread, _) | (SpendSeen::Read, None) => Some(spoken.unread()),
            (SpendSeen::Read, Some((sum, about))) if sum >= 0.005 => {
                Some(maybe_about(dollars(sum), about))
            }
            (SpendSeen::Read, Some(_)) => Some(spoken.word("agents/none")),
        };
        let row = match said {
            Some(said) => figure(place, &id, &name, &said),
            None => Row::new(place, &id, "figure", &name)
                .side(Vec::new())
                .acts(Vec::new()),
        };
        row.under(&parent)
    };
    SPANS.iter().map(row).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::rows;
    use crate::page::Row;
    use crate::survey::fixture::Read;
    use crate::survey::{SpendSeen, Survey};

    /// What each span's row says on a page of the fixture's cells on
    /// heron, by its name, and whether Return does anything on it.
    fn said(survey: &Survey, seen: SpendSeen) -> Vec<(String, Value, usize)> {
        let cells = survey.held_by("heron");
        let made = rows(survey, "machine/heron", &cells, seen);
        made.into_iter()
            .map(|row| {
                let row = row.made();
                let acts = row["acts"].as_array().map_or(0, Vec::len);
                let name = row["name"].as_str().unwrap_or_default().to_owned();
                (name, row["side"].clone(), acts)
            })
            .collect()
    }

    #[test]
    fn each_span_sums_what_the_pages_cells_spent_over_it() {
        let read = Read::new();
        let survey = read.survey();
        let rows = rows(
            &survey,
            "machine/heron",
            &survey.held_by("heron"),
            SpendSeen::Read,
        );
        let made: Vec<Value> = rows.into_iter().map(Row::made).collect();
        let keys: Vec<&str> = made.iter().filter_map(|row| row["key"].as_str()).collect();
        assert_eq!(
            keys,
            [
                "row:machine/heron:spend:hour",
                "row:machine/heron:spend:week",
                "row:machine/heron:spend:month"
            ],
            "a row a span, keyed by the page and the span"
        );
        assert!(
            made.iter()
                .all(|row| row["parent"] == "row:machine/heron:spend" && row["depth"] == 1),
            "each under the page's AI Spend"
        );
        assert_eq!(
            said(&survey, SpendSeen::Read),
            [
                ("This Hour".to_owned(), json!([{"said": "$6.15"}]), 1),
                ("Week".to_owned(), json!([{"said": "$380"}]), 1),
                ("Month".to_owned(), json!([{"said": "$1,590"}]), 1),
            ],
            "TIDE01's, REEF02's and NETS01's together, which Return copies"
        );
    }

    #[test]
    fn a_span_says_none_unread_or_nothing_as_the_pages_own_spend_would() {
        let read = Read::new();
        let survey = read.survey();
        let all = |side: Value, acts: usize| -> Vec<(String, Value, usize)> {
            ["This Hour", "Week", "Month"]
                .into_iter()
                .map(|name| (name.to_owned(), side.clone(), acts))
                .collect()
        };
        assert_eq!(
            said(&survey, SpendSeen::Unread),
            all(json!([{"said": "\u{2026}"}]), 1),
            "a collection that read no day says no amount, whatever it holds"
        );
        assert_eq!(
            said(&survey, SpendSeen::Hidden),
            all(json!([]), 0),
            "a shared screen is told nothing, and each row keeps its place"
        );
        let unbooked = Survey {
            spend: None,
            ..read.survey()
        };
        assert_eq!(
            said(&unbooked, SpendSeen::Read),
            all(json!([{"said": "\u{2026}"}]), 1),
            "with no book of spans held, no amount and no none is said"
        );
        let mut quiet = read.spend().clone();
        for session in ["s-tide01", "s-reef02", "s-nets01"] {
            quiet["sessionsOver"][session]["week"]["dollars"] = json!(0.001);
        }
        quiet["sessionsOver"]["s-tide01"]["month"]["estimated"] = json!(true);
        quiet["sessionsOver"]["s-reef02"]["hour"] = Value::Null;
        let mut unnamed = quiet.clone();
        unnamed["sessionsOver"]["s-nets01"] = Value::Null;
        let short = Survey {
            spend: Some(&unnamed),
            ..read.survey()
        };
        assert_eq!(
            said(&short, SpendSeen::Read),
            [
                ("This Hour".to_owned(), json!([{"said": "$4.10"}]), 1),
                ("Week".to_owned(), json!([{"said": "none"}]), 1),
                ("Month".to_owned(), json!([{"said": "\u{2026}"}]), 1),
            ],
            "a cell the book names nowhere spent nothing this hour or week, and leaves \
             the month unread: what it spent before the book's week nothing says"
        );
        let quieter = Survey {
            spend: Some(&quiet),
            ..read.survey()
        };
        assert_eq!(
            said(&quieter, SpendSeen::Read),
            [
                ("This Hour".to_owned(), json!([{"said": "$4.10"}]), 1),
                ("Week".to_owned(), json!([{"said": "none"}]), 1),
                ("Month".to_owned(), json!([{"said": "about $1,590"}]), 1),
            ],
            "a cell with no such span adds nothing, under a cent is none, and one \
             estimate makes the sum about"
        );
    }
}
