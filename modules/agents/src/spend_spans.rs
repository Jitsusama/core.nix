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
//! Unknown is never said as nothing (B3QV1X's ruling, 2026-12-15): a
//! sum over cells the watch has read only some of is a floor, and one
//! over none read is unread, with a drawer that says why. A cell the
//! watch's book doesn't name is read as having spent nothing only of
//! a book that says it names
//! the month's spenders (`sessionsOverNames`, which a watch from before
//! 15 December doesn't write, and whose book named only the last seven
//! days'), and then only of a cell whose log the watch has surely read:
//! one on the watch's own machine, begun before the watch's last read
//! that passed over no log (`logsReadAt`), under a heartbeat that says
//! the watch still runs. That rule is `cell_spend.rs`'s `quiet`, which a
//! cell's own page reads too, so a cell a sum counts as nothing says
//! none there. A
//! sum over any other unnamed cell is short of it: a sum short of a cell
//! is never said as the whole. Today's sum on a page's AI Spend is
//! summed here too (`summed`), by the one rule. The watch names the machines whose
//! logs it looks at (`machinesRead`), which says where it looks and
//! not that a brought log had arrived, so a cell elsewhere that it
//! doesn't name leaves each sum short of it. So does a cell whose
//! address an earlier id held, over each span its id began inside: the
//! book says a figure of the id and none of the address
//! (`cell_spend.rs`'s `resumed`).

use std::collections::{HashMap, HashSet};

use ready_rows::money::{dollars, maybe_about};
use serde_json::{Value, json};

use crate::cell_spend::{self, Untrusted};
use crate::page::{self, Row};
use crate::ready;
use crate::realm::Realm;
use crate::spoken::Spoken;
use crate::survey::{Cell, SpendSeen, Survey};
use crate::surveyed;

/// Spend-watch's book of spans, and the cells it is trusted to have
/// left out for having spent nothing.
pub struct Book<'a> {
    /// The collection, none while the screen is shared.
    spend: Option<&'a Value>,
    /// Those cells, by pi's id for each.
    quiet: HashSet<&'a str>,
    /// Why it is trusted of none, where it is of none: the cause of a
    /// cell it leaves out being unread on its watch's own machine.
    untrusted: Option<Untrusted>,
    /// The machine its watch runs on, where the node names one: a cell
    /// it leaves out elsewhere is unread whatever the book earns.
    here: Option<&'a str>,
    /// The cells whose address an earlier id held, by pi's id for each,
    /// with when that id began, and the moment its spans are weighed
    /// against.
    resumed: HashMap<&'a str, i64>,
    now_ms: i64,
}

impl<'a> Book<'a> {
    /// The book in `spend` with no cell trusted to have spent nothing,
    /// and no cause said of that.
    #[must_use]
    pub fn bare(spend: Option<&'a Value>) -> Self {
        Self::trusting(spend, HashSet::new())
    }

    /// The book in `spend` trusted to have left `quiet` out for having
    /// spent nothing.
    #[must_use]
    pub fn trusting(spend: Option<&'a Value>, quiet: HashSet<&'a str>) -> Self {
        Self {
            spend,
            quiet,
            untrusted: None,
            here: None,
            resumed: HashMap::new(),
            now_ms: 0,
        }
    }

    /// The book in `spend` for `realm`, trusted of the cells a cell's
    /// own page takes as having spent nothing (`cell_spend.rs`'s
    /// `quiet`), which is of none where the collection earns no trust.
    #[must_use]
    pub fn of(realm: &Realm<'a>, spend: Option<&'a Value>) -> Self {
        let here = realm.inputs.measured.here();
        Self {
            untrusted: cell_spend::untrusted(realm),
            here: here.and_then(|machine| machine["name"].as_str()),
            resumed: cell_spend::resumed_in(realm),
            now_ms: realm.now_ms,
            ..Self::trusting(spend, cell_spend::quiet(realm))
        }
    }
}

#[cfg(test)]
impl<'a> Book<'a> {
    /// A book that names none of `cells` and is trusted to have left
    /// each out, `nothing` being a collection whose cut by session is
    /// empty: a case's page whose cells are all read and spent nothing.
    pub(crate) fn unspent(nothing: &'a Value, cells: &[Cell<'a>]) -> Self {
        Self::trusting(
            Some(nothing),
            cells.iter().map(|cell| cell.session).collect(),
        )
    }
}

/// What a page's cells spent together over a span, as far as the book
/// says: unknown is never said as nothing (B3QV1X's ruling, 2026-12-15).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sum {
    /// What the cells the book says a figure of spent together.
    spent: f64,
    /// Whether any of that is an estimate.
    about: bool,
    /// How many of the cells the book says a figure of, or is trusted
    /// to have left out for having spent nothing.
    read: usize,
    /// How many cells there are.
    of: usize,
    /// Why the book is trusted of none, where a cell it leaves out is
    /// unread on its watch's own machine.
    cause: Option<Untrusted>,
    /// Whether a cell it leaves out is unread on another machine.
    elsewhere: bool,
    /// Whether a cell's id began inside the span after an earlier one
    /// held its address, whose spend the book says under that id alone.
    earlier: bool,
}

impl Sum {
    /// Whether it is over every cell.
    #[must_use]
    pub fn whole(&self) -> bool {
        self.read == self.of && !self.earlier
    }

    /// The amount, where there is one to say: the whole's as the book
    /// says it, and a floor, "$95+", where it is short of a cell. A
    /// floor of nothing is no amount.
    #[must_use]
    pub fn amount(&self) -> Option<String> {
        let amount = (self.spent >= 0.005).then(|| maybe_about(dollars(self.spent), self.about))?;
        Some(if self.whole() {
            amount
        } else {
            format!("{amount}+")
        })
    }

    /// What it says: its amount; none where every cell is read and
    /// none spent; and the mark of a figure unread where it is short of
    /// a cell with no amount to say as a floor.
    #[must_use]
    pub fn said(&self, spoken: &Spoken) -> String {
        match self.amount() {
            Some(amount) => amount,
            None if self.whole() => spoken.word("agents/none"),
            None => spoken.unread(),
        }
    }

    /// Why it is short of a cell, where it is: how many of the cells
    /// the watch has read; why its book is trusted of none, where it
    /// leaves a cell on its own machine out; and that it vouches for
    /// no cell elsewhere, where it leaves one there out. A cell it
    /// names with no figure over the span is counted and has no cause
    /// here to say. Last, that an earlier id's spend isn't counted,
    /// where a cell's id began inside the span.
    #[must_use]
    pub fn why(&self, spoken: &Spoken) -> Option<String> {
        if self.whole() {
            return None;
        }
        let (read, count) = (self.read.to_string(), self.of.to_string());
        let short = (self.read != self.of)
            .then(|| spoken.say("agents:spend/readOf", &[("read", &read), ("count", &count)]));
        let cause = self.cause.map(|cause| spoken.word(cause));
        let said = |held: bool, word: &str| held.then(|| spoken.word(word));
        let elsewhere = said(self.elsewhere, "agents:spend/elsewhere");
        let earlier = said(self.earlier, cell_spend::EARLIER);
        let causes = [short, cause, elsewhere, earlier].map(Option::unwrap_or_default);
        Some(Spoken::dotted(&causes))
    }
}

/// The spans said, by spend-watch's name for each, which is the id each
/// row and its name in the vocabulary end with.
pub const SPANS: [&str; 3] = ["hour", "week", "month"];

/// What `cells` spent together over `span`, one of the book's names
/// for a span, `today` among them; none where no book of spans is
/// held. A cell is read where the book says a figure of it over the
/// span, or names it in neither book and is trusted to have left it
/// out, which is what its own page reads as none (`cell_spend.rs`).
#[must_use]
pub fn summed(book: &Book, cells: &[&Cell], span: &str) -> Option<Sum> {
    let watch = book
        .spend
        .filter(|watch| watch.get("sessionsOver").is_some())?;
    let mut sum = Sum {
        spent: 0.0,
        about: false,
        read: 0,
        of: cells.len(),
        cause: None,
        elsewhere: false,
        earlier: false,
    };
    for cell in cells {
        let began = book.resumed.get(cell.session);
        sum.earlier |= began.is_some_and(|at| cell_spend::inside(*at, book.now_ms, span));
        let quiet =
            || book.quiet.contains(cell.session) && cell_spend::unnamed(watch, cell.session);
        // A figure under nothing is none the watch counted.
        let figure = surveyed::spent_over(book.spend, cell.session, span);
        if let Some((spent, estimated)) = figure.filter(|(spent, _)| *spent >= 0.0) {
            sum.spent += spent;
            sum.about |= estimated;
            sum.read += 1;
        } else if quiet() {
            sum.read += 1;
        } else if cell_spend::unnamed(watch, cell.session) {
            match book.here {
                Some(here) if here == cell.machine => sum.cause = sum.cause.or(book.untrusted),
                Some(_) => sum.elsewhere = true,
                None => {}
            }
        }
    }
    Some(sum)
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
        let unread = || (spoken.unread(), Some(spoken.word("agents:spend/noReading")));
        let said = match (seen, summed(&survey.spans, cells, span)) {
            (SpendSeen::Hidden, _) => None,
            // A page of no cells spent none, whatever was read, as its
            // own AI Spend says.
            (SpendSeen::Read, None) if cells.is_empty() => Some((spoken.word("agents/none"), None)),
            (SpendSeen::Unread, _) | (SpendSeen::Read, None) => Some(unread()),
            (SpendSeen::Read, Some(sum)) => Some((sum.said(spoken), sum.why(spoken))),
        };
        let Some((said, why)) = said else {
            let bare = Row::new(place, &id, "figure", &name);
            return bare.side(Vec::new()).acts(Vec::new()).under(&parent);
        };
        // A figure short of a cell is else a dead end: its drawer says
        // what stands between it and the whole.
        let mut acts = vec![json!({"key": "verb:copy", "copy": said})];
        let drawer = why.map(|why| {
            acts.push(page::peek());
            json!({"title": name, "facts": [{"name": name, "said": why}]})
        });
        Row::new(place, &id, "figure", &name)
            .side(vec![page::said(&said)])
            .acts(acts)
            .with_some("drawer", drawer)
            .under(&parent)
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
        let floor = json!([{"said": "$95+"}]);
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
            assert_eq!(
                said,
                [floor.clone(), unread.clone()],
                "{why}: the month is a floor, LAMP01's alone, on the watch's own machine"
            );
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
        let floor = "$95+";
        assert_eq!(
            said,
            ["$95", "$95", floor, floor, floor, floor, floor],
            "a read begun now or a quarter hour ago is trusted of cells begun an hour ago; \
             one a second older, one a second ahead of now, one that is no instant, a \
             count of milliseconds where text is meant and none at all are trusted of \
             nothing, and the month is a floor"
        );
    }

    /// What a case changes of the contract's realm.
    type Change = fn(&mut Value);

    /// A case of Month's drawer: what it is, its change, whether a
    /// heartbeat vouches, the machine whose page it is, and what the
    /// drawer's fact says, null where there is no drawer.
    type Short = (&'static str, Change, bool, &'static str, Value);

    /// Holds each of `cases` to what Month's drawer says on its page,
    /// where the cells the book leaves out on harbour began an hour ago.
    fn holds(cases: Vec<Short>) {
        for (case, change, vouched, machine, said) in cases {
            let mut inputs = contract::inputs_but(|realm| {
                for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
                    let began = contract::now_ms() - 3_600_000;
                    realm["session"][id]["presence"]["owner"]["startedAt"] = json!(began);
                }
                change(realm);
            });
            if vouched {
                contract::vouching(&mut inputs);
            }
            let place = format!("machine/{machine}");
            let made = contract::made_of(&inputs, &place, &[]);
            let row = &made[&format!("row:{place}:spend:month")]["row"];
            let acts = row["acts"].as_array().map_or(0, Vec::len);
            let peeks = if said.is_null() { 1 } else { 2 };
            assert_eq!(
                (&row["drawer"]["facts"][0]["said"], acts),
                (&said, peeks),
                "{case}: Month's drawer on {machine}'s page, and Peek beside Copy only \
                 where it has one"
            );
        }
    }

    // A sum counted each cell by its current id, so a cell whose address
    // an earlier id held left its sum short of that id, said as whole.
    #[test]
    fn a_sum_over_a_cell_an_earlier_id_held_the_address_of_is_a_floor_that_says_so() {
        let earlier = "what a cell spent before its session began isn't counted";
        holds(vec![
            (
                "an id begun half an hour ago on a quest of the 3rd",
                |realm| {
                    contract::resumed(realm, "s-tide01", contract::now_ms() - 30 * 60 * 1000);
                },
                true,
                "heron",
                json!(earlier),
            ),
            (
                "an id begun last week",
                |realm| {
                    let day = 24 * 60 * 60 * 1000;
                    contract::resumed(realm, "s-tide01", contract::now_ms() - 4 * day);
                },
                true,
                "heron",
                json!(earlier),
            ),
            (
                "an id begun last month",
                |realm| {
                    let day = 24 * 60 * 60 * 1000;
                    contract::resumed(realm, "s-tide01", contract::now_ms() - 20 * day);
                },
                true,
                "heron",
                Value::Null,
            ),
            (
                "an id begun today beside cells the watch hasn't read",
                |realm| {
                    contract::resumed(realm, "s-lamp01", contract::now_ms() - 30 * 60 * 1000);
                },
                false,
                "harbour",
                json!(format!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} nothing says it \
                     still runs \u{b7} {earlier}"
                )),
            ),
        ]);
        let inputs = contract::inputs_but(|realm| {
            contract::resumed(realm, "s-tide01", contract::now_ms() - 30 * 60 * 1000);
        });
        let made = contract::made_of(&inputs, "machine/heron", &[]);
        let said = |id: &str| made[&format!("row:machine/heron:{id}")]["row"]["side"].clone();
        assert_eq!(
            [said("spend:hour"), said("spend:week"), said("spend:month")],
            [
                json!([{"said": "$6.15+"}]),
                json!([{"said": "$380+"}]),
                json!([{"said": "$1,590+"}])
            ],
            "each sum over the cell is a floor"
        );
        let spend = said("spend");
        let last = spend.as_array().and_then(|side| side.last()).cloned();
        assert_eq!(
            last.map(|item| item["said"].clone()),
            Some(json!("its cells $31+")),
            "and so is what its cells spent today"
        );
    }

    // A figure short of a cell was a dead end: a mark, or a floor, with
    // nothing to say what stood between it and the whole.
    #[test]
    fn a_span_short_of_a_cell_on_the_watchs_machine_says_why_its_book_is_untrusted() {
        holds(vec![
            ("every cell read", |_| {}, true, "harbour", Value::Null),
            (
                "a watch no heartbeat vouches for",
                |_| {},
                false,
                "harbour",
                json!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} nothing says it \
                     still runs"
                ),
            ),
            (
                "a book that names the week's spenders",
                |realm| realm["spend"]["sessionsOverNames"] = json!("week"),
                true,
                "harbour",
                json!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} its book doesn't \
                     say it names the month's spenders"
                ),
            ),
            (
                "a watch that says no whole read",
                |realm| realm["spend"]["logsReadAt"] = Value::Null,
                true,
                "harbour",
                json!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} it says no read \
                     of every log yet"
                ),
            ),
            (
                "a whole read an hour old",
                |realm| realm["spend"]["logsReadAt"] = json!("2026-12-14T11:00:00Z"),
                true,
                "harbour",
                json!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} its last read \
                     of every log isn't of the last 15 minutes"
                ),
            ),
        ]);
    }

    // The README promises the first cause that holds, and a cause only
    // of a cell the trust is about.
    #[test]
    fn the_first_cause_is_said_and_none_of_a_cell_the_book_names() {
        holds(vec![
            (
                "no heartbeat and a book of the week's: the heartbeat is said first",
                |realm| realm["spend"]["sessionsOverNames"] = json!("week"),
                false,
                "harbour",
                json!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} nothing says it \
                     still runs"
                ),
            ),
            (
                "a book of the week's and no whole read: the book is said first",
                |realm| {
                    realm["spend"]["sessionsOverNames"] = json!("week");
                    realm["spend"]["logsReadAt"] = Value::Null;
                },
                true,
                "harbour",
                json!(
                    "of the cells here, the spend watch has read 1 of 5 \u{b7} its book doesn't \
                     say it names the month's spenders"
                ),
            ),
            (
                "a span the book leaves out of a cell it names, which no trust is about",
                |realm| realm["spend"]["sessionsOver"]["s-tide01"]["month"] = Value::Null,
                false,
                "heron",
                json!("of the cells here, the spend watch has read 2 of 3"),
            ),
        ]);
    }

    #[test]
    fn a_cell_unread_elsewhere_or_begun_since_the_read_says_so_and_no_book_says_that() {
        holds(vec![
            (
                "a cell begun since the read under a book that is trusted",
                |realm| {
                    let began = contract::now_ms() - 60_000;
                    realm["session"]["s-skif01"]["presence"]["owner"]["startedAt"] = json!(began);
                },
                true,
                "harbour",
                json!("of the cells here, the spend watch has read 4 of 5"),
            ),
            (
                "a cell elsewhere, which is unread whatever the book earns",
                |_| {},
                false,
                "dory",
                json!(
                    "of the cells here, the spend watch has read 0 of 1 \u{b7} it vouches only \
                     for cells on its own machine"
                ),
            ),
            (
                "no collection held",
                |realm| realm["spend"] = Value::Null,
                true,
                "harbour",
                json!("the spend watch has no reading now"),
            ),
        ]);
    }

    #[test]
    fn the_trust_reads_a_cell_over_every_span_and_today() {
        // The trust reads a cell over every span, not the month alone.
        let spans = |vouched: bool| {
            let mut inputs = contract::inputs_but(|realm| {
                for id in ["s-void01", "s-chan01", "s-skif01", "s-hlog01"] {
                    let began = contract::now_ms() - 3_600_000;
                    realm["session"][id]["presence"]["owner"]["startedAt"] = json!(began);
                }
            });
            if vouched {
                contract::vouching(&mut inputs);
            }
            let made =
                contract::made_of(&inputs, "machine/harbour", &["row:machine/harbour:spend"]);
            let said = |id: &str| {
                made[&format!("row:machine/harbour:{id}")]["row"]["side"][0]["said"].clone()
            };
            ["spend", "spend:hour", "spend:week", "spend:month"].map(said)
        };
        assert_eq!(
            [spans(true), spans(false)],
            [
                ["its cells $4.50", "$0.90", "$31", "$95"],
                ["its cells $4.50+", "$0.90+", "$31+", "$95+"]
            ],
            "harbour's today, hour, week and month are LAMP01's whole where the book is \
             trusted to have left the rest out, and floors where it isn't"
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
            json!([{"said": "$95+"}]),
            "two cells that say no id leave the month a floor, though each began an hour \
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
            json!([{"said": "$95+"}]),
            "VOID01's id is said by a cell on dory too, whose log the watch may not be \
             brought, so harbour's month is a floor"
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
            all(json!([{"said": "\u{2026}"}]), 2),
            "a collection that read no day says no amount, whatever it holds, and its \
             drawer says why"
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
            all(json!([{"said": "\u{2026}"}]), 2),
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
                ("This Hour".to_owned(), json!([{"said": "$4.10+"}]), 2),
                ("Week".to_owned(), json!([{"said": "\u{2026}"}]), 2),
                ("Month".to_owned(), json!([{"said": "about $1,350+"}]), 2),
            ],
            "a cell the book names nowhere is unread over every span: what the others \
             spent is a floor, and under a cent of it is no floor to say"
        );
        let trusted = Survey {
            spans: Book::trusting(Some(&unnamed), HashSet::from(["s-nets01"])),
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
                ("This Hour".to_owned(), json!([{"said": "$4.10+"}]), 2),
                ("Week".to_owned(), json!([{"said": "none"}]), 1),
                ("Month".to_owned(), json!([{"said": "about $1,590"}]), 1),
            ],
            "a span the book leaves out of a cell it names is that cell unread, under \
             a cent over cells all read is none, and one estimate makes the sum about"
        );
    }
}
