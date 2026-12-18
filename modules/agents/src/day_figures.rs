//! The three figures spend-watch's book of today keeps of one session
//! by pi's id for it (`sessionsToday`), as a cell's page says them
//! under AI Spend (`cell_page.rs`): what its own calls cost (`own`),
//! what the runs it started cost (`runs`) and what its last answer
//! cost at list price (`turn`). The watch serves each as a figure in
//! its own words and leaves one out for a cause, which is read here
//! from what it does serve. A session's day always holds `own`, so a
//! day without it was written by a watch older than these figures.
//! Beside it `runs` is left out of a session of another machine, whose
//! runs are recorded there alone, and `turn` of one whose ledger holds
//! no answer.
//!
//! One rule holds each (B3QV1X's rulings, 2026-12-18): the mark only
//! of a figure that exists and can't be said, with its cause; never
//! none of one unknown; a floor where a part is known; and no figure
//! in hand hidden behind the mark. So a session the book doesn't name,
//! or a day nothing read, is told apart from one it names with nothing
//! spent, and is left to what the cell's Today says. And the watch's
//! older book of runs in words (`helpers`, "councils $4.00"), which a
//! cell's drawer says beside Spent Today (`drawer.rs`), still speaks
//! where no figure of its runs is served: a floor of a far cell, those
//! its brought logs name, and as it stands under an older watch, so a
//! page and a drawer say one thing of one reading. Each is the watch's
//! by the session's id alone: where that id began today after an
//! earlier one held the cell's address (`cell_spend.rs`), its own and
//! its runs are floors.

use serde_json::Value;

use crate::cell_spend;
use crate::clock;
use crate::drawer;

/// The words under `agents:spend` for why a figure is short or isn't
/// said: the watch is older than it; its log was forgotten and isn't
/// read again to its end; an earlier id's spend isn't counted; a far
/// cell's runs are recorded on its own machine alone, and those said
/// are the ones its brought logs name; a run still going is counted
/// nowhere yet; the ledger holds no turn of it; a turn as the ledger
/// holds it; the reading names no such figure; and no reading is
/// held.
const OLDER: &str = "watchOlder";
const FORGOTTEN: &str = "ownFloor";
const EARLIER: &str = "earlier";
const ELSEWHERE: &str = "runsElsewhere";
const BROUGHT: &str = "runsBrought";
const GOING: &str = "runsGoing";
const UNHELD: &str = "turnUnheld";
const LEDGER: &str = "turnKept";
const UNSAID: &str = "spanUnsaid";
const NO_READING: &str = "noReading";

/// What the book of today holds of one figure of a session.
enum Kept<'a> {
    /// The figure, as the watch serves it.
    Served(&'a Value),
    /// The session's day holds its own and leaves this one out.
    Left,
    /// The session's day holds no figure of its own: its watch is
    /// older than these.
    Older,
    /// The book names no such session.
    Unnamed,
    /// The collection read no day.
    Unread,
}

/// What the collection `spend` keeps under `key` of `session`'s day,
/// whatever the screen shows: what is said of it is its reader's.
fn kept<'a>(spend: Option<&'a Value>, session: &str, key: &str) -> Kept<'a> {
    let Some(watch) = cell_spend::seen(spend, false) else {
        return Kept::Unread;
    };
    let day = &watch["sessionsToday"][session];
    match (day.is_object(), day[key].is_object()) {
        (false, _) => Kept::Unnamed,
        (true, true) => Kept::Served(&day[key]),
        (true, false) if day["own"].is_object() => Kept::Left,
        (true, false) => Kept::Older,
    }
}

/// An amount the watch serves, as a page says it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Amount {
    /// Its words as the watch says them, a floor marked as one
    /// ("$4.00+"), with none under a cent.
    pub said: String,
    /// Whether it is a floor: more was spent than it says, so no
    /// words are no none.
    pub floor: bool,
    /// What it is made of, each part worded ("councils $7.00"),
    /// costliest first: its runs' kinds.
    pub parts: Vec<String>,
    /// What it is short of or leaves out, each a word under
    /// `agents:spend`, in the order its drawer says them.
    pub notes: Vec<&'static str>,
    /// When it was, in milliseconds since 1970: a turn's answer.
    pub at: Option<i64>,
}

/// What one of the three says on a cell's page.
#[derive(Debug, Clone, PartialEq)]
pub enum Figure {
    /// The watch's figure.
    Said(Amount),
    /// It exists and the watch can't say it, for the cause this word
    /// under `agents:spend` gives.
    Waits(&'static str),
    /// The book of today says nothing of the session: as its Today
    /// says.
    Unnamed,
}

/// A figure's words, marked once as a floor where `floor`, whichever
/// cause makes it one: the watch marks its own, and no words stay
/// none.
fn said(figure: &Value, floor: bool) -> String {
    let said = figure["said"].as_str().unwrap_or_default();
    let said = said.trim_end_matches('+');
    if floor && !said.is_empty() {
        cell_spend::floored(said)
    } else {
        said.to_owned()
    }
}

/// The notes that hold, in order.
fn notes<const N: usize>(held: [Option<&'static str>; N]) -> Vec<&'static str> {
    held.into_iter().flatten().collect()
}

/// What `session`'s own calls cost today: a floor where the watch
/// forgot its log and hasn't read it again to its end (`floor`), and
/// where `short`, its id having begun today after an earlier one.
#[must_use]
pub fn own(spend: Option<&Value>, session: &str, short: bool) -> Figure {
    match kept(spend, session, "own") {
        Kept::Served(own) => {
            let forgotten = own["floor"] == true;
            Figure::Said(Amount {
                said: said(own, forgotten || short),
                floor: forgotten || short,
                notes: notes([forgotten.then_some(FORGOTTEN), short.then_some(EARLIER)]),
                ..Amount::default()
            })
        }
        Kept::Left | Kept::Older => Figure::Waits(OLDER),
        Kept::Unnamed | Kept::Unread => Figure::Unnamed,
    }
}

/// Each kind of run `session` started that spent today, worded as
/// the watch names and says it ("councils $7.00"), costliest first,
/// each a floor where `short`; nothing where the collection `watch`
/// serves no figure of its runs. A cell's drawer says these beside
/// Spent Today (`drawer.rs`) in place of the book of runs in words,
/// which names a swarm's agent's own turns as a run of its own where
/// this counts them its own.
pub(crate) fn kinds(watch: Option<&Value>, session: &str, short: bool) -> Option<Vec<String>> {
    let served = watch?["sessionsToday"][session]["runs"]["kinds"].as_object()?;
    let mut kinds: Vec<(f64, String)> = served
        .iter()
        .filter_map(|(kind, figure)| {
            let spent = said(figure, short);
            let dollars = figure["dollars"].as_f64().unwrap_or(0.0);
            (!spent.is_empty()).then(|| (dollars, format!("{kind} {spent}")))
        })
        .collect();
    kinds.sort_by(|one, other| other.0.total_cmp(&one.0));
    Some(kinds.into_iter().map(|(_, kind)| kind).collect())
}

/// What the runs `session` started cost today, with each kind that
/// spent as the watch names it; a floor where `short`. A run still
/// going is in it only once its agents end, which it always notes.
///
/// Where the watch serves no such figure its book of runs in words
/// speaks (`worded`): a floor of a far cell, as it stands under an
/// older watch that keeps one, and of a session the book of today
/// doesn't name where it says anything.
#[must_use]
pub fn runs(spend: Option<&Value>, session: &str, short: bool) -> Figure {
    let watch = cell_spend::seen(spend, false);
    let worded = |floor: bool| drawer::helpers(watch, session, floor);
    let keeps = watch.is_some_and(|watch| watch["helpers"].is_object());
    match kept(spend, session, "runs") {
        Kept::Served(runs) => Figure::Said(Amount {
            said: said(runs, short),
            floor: short,
            parts: kinds(watch, session, short).unwrap_or_default(),
            notes: notes([short.then_some(EARLIER), Some(GOING)]),
            at: None,
        }),
        // What its brought logs name is a part of them, never the
        // whole.
        Kept::Left if worded(true).is_empty() => Figure::Waits(ELSEWHERE),
        Kept::Left => Figure::Said(Amount {
            said: worded(true),
            floor: true,
            notes: notes([Some(BROUGHT), short.then_some(EARLIER)]),
            ..Amount::default()
        }),
        Kept::Older if !keeps => Figure::Waits(OLDER),
        Kept::Unnamed if worded(short).is_empty() => Figure::Unnamed,
        Kept::Older | Kept::Unnamed => Figure::Said(Amount {
            said: worded(short),
            floor: short,
            notes: notes([short.then_some(EARLIER)]),
            ..Amount::default()
        }),
        Kept::Unread => Figure::Unnamed,
    }
}

/// What `session`'s last answer cost at list price, as the watch's
/// ledger holds it, with when it answered. A turn is of one session's
/// log, so one the watch says none of always says why.
#[must_use]
pub fn turn(spend: Option<&Value>, session: &str) -> Figure {
    match kept(spend, session, "turn") {
        Kept::Served(turn) => Figure::Said(Amount {
            said: said(turn, false),
            notes: vec![LEDGER],
            at: clock::ms_of(&turn["at"]),
            ..Amount::default()
        }),
        Kept::Left => Figure::Waits(UNHELD),
        Kept::Older => Figure::Waits(OLDER),
        Kept::Unnamed => Figure::Waits(UNSAID),
        Kept::Unread => Figure::Waits(NO_READING),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Amount, Figure, own, runs, turn};

    /// A collection that read a day, whose book of today says `day` of
    /// the session `s-1`.
    fn watch(day: Value) -> Value {
        json!({"v": 2, "sessionsOver": {}, "sessionsToday": {"s-1": day}})
    }

    /// The same, its book of runs in words saying two of `s-1`.
    fn worded(day: Value) -> Value {
        let mut watch = watch(day);
        watch["helpers"] = json!({"s-1": [
            {"on": "councils", "spent": "$4.00"}, {"on": "fleets", "spent": "$1.00"}]});
        watch
    }

    /// What a figure says, whether it is a floor, and its notes.
    fn floor(figure: &Figure) -> (String, bool, Vec<&'static str>) {
        match figure {
            Figure::Said(amount) => (amount.said.clone(), amount.floor, amount.notes.clone()),
            _ => (String::new(), false, Vec::new()),
        }
    }

    /// A day as the watch serves it: its own, its runs by kind and its
    /// last answer.
    fn served() -> Value {
        json!({
            "own": {"dollars": 10.0, "estimated": false, "floor": false, "said": "$10"},
            "runs": {"dollars": 9.5, "estimated": true, "said": "about $9.50", "kinds": {
                "councils": {"dollars": 2.5, "estimated": false, "said": "$2.50"},
                "fleets": {"dollars": 7.0, "estimated": true, "said": "about $7.00"},
                "judges": {"dollars": 0.001, "estimated": false, "said": ""}}},
            "turn": {"at": "2026-12-14T11:45:00Z", "list": 0.1637, "said": "$0.16"},
        })
    }

    /// The three of `s-1` as `spend` keeps them, floors where `short`.
    fn three(spend: &Value, short: bool) -> [Figure; 3] {
        let spend = Some(spend);
        [
            own(spend, "s-1", short),
            runs(spend, "s-1", short),
            turn(spend, "s-1"),
        ]
    }

    #[test]
    fn each_figure_the_watch_serves_is_said_in_its_words() {
        let amount = |said: &str, parts: &[&str], notes: &[&'static str], at: Option<i64>| {
            Figure::Said(Amount {
                said: said.to_owned(),
                floor: false,
                parts: parts.iter().map(|part| (*part).to_owned()).collect(),
                notes: notes.to_vec(),
                at,
            })
        };
        assert_eq!(
            three(&watch(served()), false),
            [
                amount("$10", &[], &[], None),
                amount(
                    "about $9.50",
                    &["fleets about $7.00", "councils $2.50"],
                    &["runsGoing"],
                    None
                ),
                amount("$0.16", &[], &["turnKept"], Some(1_797_248_700_000)),
            ],
            "its own whole; its runs with each kind that spent a cent, costliest first, \
             and that a run still going isn't in them; its turn with when it answered"
        );
    }

    #[test]
    fn a_figure_left_out_says_its_cause_and_never_none() {
        let mut far = served();
        far["runs"] = Value::Null;
        far["turn"] = Value::Null;
        let older = json!({"graph": {"shape": "spark"}, "rebuilt": "$1.20"});
        let waits = |words: [&'static str; 3]| words.map(Figure::Waits);
        assert_eq!(
            three(&watch(far), false)[1..],
            waits(["", "runsElsewhere", "turnUnheld"])[1..],
            "a day with its own and no runs is a far cell's, and one with no turn is of \
             a ledger that holds none"
        );
        assert_eq!(
            three(&watch(older), false),
            waits(["watchOlder"; 3]),
            "a day with no figure of its own was written by a watch older than the three"
        );
        let unnamed = json!({"v": 2, "sessionsOver": {}, "sessionsToday": {}});
        let held = json!({"v": 2, "hold": true, "sessionsOver": {}, "sessionsToday": {}});
        assert_eq!(
            [three(&unnamed, false), three(&held, false)],
            [
                [
                    Figure::Unnamed,
                    Figure::Unnamed,
                    Figure::Waits("spanUnsaid")
                ],
                [Figure::Unnamed, Figure::Unnamed, Figure::Waits("noReading")],
            ],
            "a session the book doesn't name, and a day nothing read, leave its own and \
             its runs to what its Today says, and its turn says which"
        );
    }

    #[test]
    fn a_log_read_short_and_an_id_begun_today_are_floors_marked_once() {
        let mut forgotten = served();
        forgotten["own"] = json!({"dollars": 4.0, "estimated": false, "floor": true,
            "said": "$4.00+"});
        let (whole, short) = (
            three(&watch(forgotten.clone()), false),
            three(&watch(forgotten), true),
        );
        assert_eq!(
            [floor(&whole[0]), floor(&short[0])],
            [
                ("$4.00+".to_owned(), true, vec!["ownFloor"]),
                ("$4.00+".to_owned(), true, vec!["ownFloor", "earlier"]),
            ],
            "a log forgotten and not read again to its end is a floor, marked once \
             whichever cause makes it one, and an id begun today adds its own cause"
        );
        assert_eq!(
            (floor(&short[1]), floor(&short[2])),
            (
                (
                    "about $9.50+".to_owned(),
                    true,
                    vec!["earlier", "runsGoing"]
                ),
                ("$0.16".to_owned(), false, vec!["turnKept"]),
            ),
            "its runs are a floor of such an id too, and a turn is one answer, never one"
        );
        let Figure::Said(runs) = &short[1] else {
            panic!("runs that are served are said");
        };
        assert_eq!(
            runs.parts,
            ["fleets about $7.00+", "councils $2.50+"],
            "each kind a floor with them"
        );
    }

    // No figure in hand is hidden behind the mark, and a page and a
    // drawer say one thing of one reading: the drawer says these words
    // beside Spent Today.
    #[test]
    fn the_book_of_runs_in_words_speaks_where_no_figure_of_them_is_served() {
        let mut far = served();
        far["runs"] = Value::Null;
        let older = json!({"rebuilt": "$1.20"});
        let said = |spend: &Value, short: bool| floor(&runs(Some(spend), "s-1", short));
        assert_eq!(
            [said(&worded(far.clone()), false), said(&worded(far), true)],
            [
                (
                    "councils $4.00+ \u{b7} fleets $1.00+".to_owned(),
                    true,
                    vec!["runsBrought"]
                ),
                (
                    "councils $4.00+ \u{b7} fleets $1.00+".to_owned(),
                    true,
                    vec!["runsBrought", "earlier"]
                ),
            ],
            "a far cell's runs are a floor of those its brought logs name, each marked"
        );
        assert_eq!(
            [
                said(&worded(older.clone()), false),
                said(&worded(older), true)
            ],
            [
                (
                    "councils $4.00 \u{b7} fleets $1.00".to_owned(),
                    false,
                    vec![]
                ),
                (
                    "councils $4.00+ \u{b7} fleets $1.00+".to_owned(),
                    true,
                    vec!["earlier"]
                ),
            ],
            "under an older watch they are said as that watch words them, floors of an id \
             begun today"
        );
        let mut bookless = worded(json!({"rebuilt": "$1.20"}));
        bookless["helpers"] = json!({});
        assert_eq!(
            said(&bookless, false),
            (String::new(), false, vec![]),
            "and none where its book of runs names none of the session"
        );
        let mut unnamed = worded(json!(null));
        assert_eq!(
            said(&unnamed, false).0,
            "councils $4.00 \u{b7} fleets $1.00",
            "a session the book of today doesn't name says what the book of runs does"
        );
        unnamed["helpers"] = json!({});
        assert_eq!(
            runs(Some(&unnamed), "s-1", false),
            Figure::Unnamed,
            "and is left to its Today where that says nothing of it"
        );
    }
}
