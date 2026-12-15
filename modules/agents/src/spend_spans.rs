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
//! A cell the watch's book doesn't name spent nothing this hour or this
//! week, but of the month that holds only of a book that says it names
//! the month's spenders (`sessionsOverNames`, which a watch from before
//! 15 December doesn't write, and whose book named only the last seven
//! days'), and then only of a cell whose log the watch has surely read:
//! one on the watch's own machine, begun before the watch's last read
//! that passed over no log (`logsReadAt`), under a heartbeat that says
//! the watch still runs. That rule is `cell_spend.rs`'s `quiet`, which a
//! cell's own page reads too, so a cell a sum counts as nothing says
//! none there. A
//! month over any other unnamed cell is unread: a sum short of a cell
//! is never said as the whole. The watch names the machines whose
//! logs it looks at (`machinesRead`), which says where it looks and
//! not that a brought log had arrived, so a cell elsewhere that it
//! doesn't name leaves the month unread.

use std::collections::HashSet;

use ready_rows::money::{dollars, maybe_about};
use serde_json::Value;

use crate::cell_spend;
use crate::page::{Row, figure};
use crate::ready;
use crate::realm::Realm;
use crate::survey::{Cell, SpendSeen, Survey};
use crate::surveyed;

/// Spend-watch's book of spans, and the cells it is trusted to have
/// left out for having spent nothing this month.
pub struct Book<'a> {
    /// The collection, none while the screen is shared.
    spend: Option<&'a Value>,
    /// Those cells, by pi's id for each.
    quiet: HashSet<&'a str>,
}

impl<'a> Book<'a> {
    /// The book in `spend` with no cell trusted to have spent nothing.
    #[must_use]
    pub fn bare(spend: Option<&'a Value>) -> Self {
        let quiet = HashSet::new();
        Self { spend, quiet }
    }

    /// The book in `spend` for `realm`, trusted of the cells a cell's
    /// own page takes as having spent nothing (`cell_spend.rs`'s
    /// `quiet`), which is of none where the collection earns no trust.
    #[must_use]
    pub fn of(realm: &Realm<'a>, spend: Option<&'a Value>) -> Self {
        let quiet = cell_spend::quiet(realm);
        Self { spend, quiet }
    }
}

/// The spans said, by spend-watch's name for each, which is the id each
/// row and its name in the vocabulary end with.
pub const SPANS: [&str; 3] = ["hour", "week", "month"];

/// The one span a cell the book doesn't name may leave unsaid.
const MONTH: &str = "month";

/// What `cells` spent together over `span`, and whether any of it is an
/// estimate; none where that can't be said: no book is held, or it is
/// the month's and the book neither names one of them nor is trusted
/// to have left it out.
fn summed(book: &Book, cells: &[&Cell], span: &str) -> Option<(f64, bool)> {
    let spans = book.spend?.get("sessionsOver")?;
    let known = |cell: &&Cell| spans[cell.session].is_object() || book.quiet.contains(cell.session);
    if span == MONTH && !cells.iter().all(known) {
        return None;
    }
    let each = cells
        .iter()
        .filter_map(|cell| surveyed::spent_over(book.spend, cell.session, span));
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
        let said = match (seen, summed(&survey.spans, cells, span)) {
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

    use std::collections::HashSet;

    use super::{Book, rows};
    use crate::contract;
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

    /// What Month says on harbour's page, the watch's own machine, and
    /// on dory's, where the presence of each cell the book doesn't name
    /// says `begun` of its owner and its host, the book says it names
    /// `names`, and a heartbeat vouches for the watch or none was ever
    /// read.
    fn months(names: &str, vouched: bool, begun: &Value) -> [Value; 2] {
        let unnamed = ["s-void01", "s-chan01", "s-skif01", "s-hlog01", "s-dory01"];
        let mut inputs = contract::inputs_but(|realm| {
            realm["spend"]["sessionsOverNames"] = json!(names);
            for id in unnamed {
                let presence = &mut realm["session"][id]["presence"];
                presence["owner"] = begun["owner"].clone();
                presence["hosted"] = begun["hosted"].clone();
            }
        });
        if vouched {
            contract::vouching(&mut inputs);
        }
        ["harbour", "dory"].map(|machine| {
            let place = format!("machine/{machine}");
            let made = contract::made_of(&inputs, &place, &[]);
            made[&format!("row:{place}:spend:month")]["row"]["side"].clone()
        })
    }

    #[test]
    fn a_cell_the_book_leaves_out_spent_nothing_only_where_its_log_was_surely_read() {
        let (now, minute) = (contract::now_ms(), 60_000);
        let own = |ago: i64| json!({"owner": {"startedAt": now - ago}});
        let host = own(600 * minute)["owner"].clone();
        let hosted = |ago: i64| json!({"owner": host, "hosted": {"openedAt": now - ago}});
        let (unread, lamps) = (json!([{"said": "\u{2026}"}]), json!([{"said": "$95"}]));
        // The contract's watch says its last whole read began a minute
        // and a half before now.
        let read = 90_000;
        for (why, begun) in [
            ("a cell begun an hour ago", own(60 * minute)),
            ("one begun a moment before that read", own(read + 1)),
            ("one its host opened an hour ago", hosted(60 * minute)),
        ] {
            assert_eq!(
                months("month", true, &begun),
                [lamps.clone(), unread.clone()],
                "{why}: on the watch's own machine the month is LAMP01's alone, and unread \
                 on another, whose logs the watch may not be brought"
            );
        }
        for (why, said) in [
            (
                "a book that names some other span's spenders",
                months("week", true, &own(60 * minute)),
            ),
            (
                "a watch no heartbeat vouches for",
                months("month", false, &own(60 * minute)),
            ),
            (
                "a cell begun as the watch's last whole read did",
                months("month", true, &own(read)),
            ),
            (
                "a cell begun since that read",
                months("month", true, &own(minute)),
            ),
            (
                "a cell a host that began long ago opened a minute ago",
                months("month", true, &hosted(minute)),
            ),
            (
                "a hosted cell that names no opening",
                months("month", true, &json!({"owner": host, "hosted": true})),
            ),
            (
                "a cell whose presence says no start",
                months("month", true, &json!({})),
            ),
            (
                "a start ahead of now, as a clock stepped back leaves",
                months("month", true, &own(-60 * minute)),
            ),
        ] {
            assert_eq!(said, [unread.clone(), unread.clone()], "{why}");
        }
    }

    // The stamp is the watch's word for how lately it read every log: an
    // old one means a log was passed over since, and none or one that
    // reads as no instant says nothing.
    #[test]
    fn a_book_is_trusted_only_under_a_whole_read_begun_in_the_last_quarter_hour() {
        let month = |stamp: Value| {
            let mut inputs = contract::inputs_but(|realm| {
                realm["spend"]["logsReadAt"] = stamp.clone();
                for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
                    let began = contract::now_ms() - 3_600_000;
                    realm["session"][id]["presence"]["owner"]["startedAt"] = json!(began);
                }
            });
            contract::vouching(&mut inputs);
            let made = contract::made_of(&inputs, "machine/harbour", &[]);
            made["row:machine/harbour:spend:month"]["row"]["side"][0]["said"].clone()
        };
        let said = [
            json!("2026-12-14T12:00:00Z"),
            json!("2026-12-14T11:45:00Z"),
            json!("2026-12-14T11:44:59Z"),
            json!("2026-12-14T12:00:01Z"),
            json!("soon"),
            json!(contract::now_ms()),
            Value::Null,
        ]
        .map(month);
        let unread = "\u{2026}";
        assert_eq!(
            said,
            ["$95", "$95", unread, unread, unread, unread, unread],
            "a read begun now or a quarter hour ago is trusted of cells begun an hour ago; \
             one a second older, one a second ahead of now, one that is no instant, a \
             count of milliseconds where text is meant and none at all are trusted of \
             nothing"
        );
    }

    // Trust is kept by pi's id, so a cell that says none must put none
    // in: every other cell with no id would be trusted on its word.
    #[test]
    fn a_cell_that_says_no_id_of_its_own_is_trusted_of_nothing() {
        let now = contract::now_ms();
        let mut inputs = contract::inputs_but(|realm| {
            realm["spend"]["sessionsOverNames"] = json!("month");
            for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
                let presence = &mut realm["session"][id]["presence"];
                presence["owner"]["startedAt"] = json!(now - 3_600_000);
            }
            for id in ["s-void01", "s-chan01"] {
                realm["session"][id]["presence"]["session"] = Value::Null;
            }
        });
        contract::vouching(&mut inputs);
        let made = contract::made_of(&inputs, "machine/harbour", &[]);
        assert_eq!(
            made["row:machine/harbour:spend:month"]["row"]["side"],
            json!([{"said": "\u{2026}"}]),
            "two cells that say no id leave the month unread, though each began an hour \
             ago on the watch's machine: nothing looks them up in the book"
        );
    }

    // The book names a session by its id alone, so an id two cells say
    // is trusted only where both earn it.
    #[test]
    fn an_id_a_cell_elsewhere_says_too_is_trusted_of_nothing() {
        let now = contract::now_ms();
        let mut inputs = contract::inputs_but(|realm| {
            realm["spend"]["sessionsOverNames"] = json!("month");
            for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01", "s-dory01"] {
                realm["session"][id]["presence"]["owner"]["startedAt"] = json!(now - 3_600_000);
            }
            realm["session"]["s-dory01"]["presence"]["session"] = json!("s-void01");
        });
        contract::vouching(&mut inputs);
        let made = contract::made_of(&inputs, "machine/harbour", &[]);
        assert_eq!(
            made["row:machine/harbour:spend:month"]["row"]["side"],
            json!([{"said": "\u{2026}"}]),
            "VOID01's id is said by a cell on dory too, whose log the watch may not be \
             brought, so harbour's month is unread"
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
            spans: Book::bare(None),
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
            spans: Book::bare(Some(&unnamed)),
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
        let trusted = Survey {
            spans: Book {
                spend: Some(&unnamed),
                quiet: HashSet::from(["s-nets01"]),
            },
            ..read.survey()
        };
        assert_eq!(
            said(&trusted, SpendSeen::Read)[2],
            ("Month".to_owned(), json!([{"said": "about $1,350"}]), 1),
            "and adds nothing to a month where the book is trusted to have left it out"
        );
        let quieter = Survey {
            spans: Book::bare(Some(&quiet)),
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
