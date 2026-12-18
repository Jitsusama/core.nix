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
//! under an older watch, as it stands, so a page and a drawer say one
//! thing of one reading. It says nothing of a far cell's runs: the
//! watch reads runs from its own machine's table alone, so what that
//! book words of a far session is its own turns as a swarm's agent,
//! which `own` counts, and its runs stay the mark. Each is the watch's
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
/// cell's runs are recorded on its own machine alone, as are those a
/// cell carried there started since; a run still going is counted
/// nowhere yet; the ledger holds no turn of it; a
/// turn as the ledger holds it; the reading names no such figure; and
/// no reading is held.
const OLDER: &str = "watchOlder";
const FORGOTTEN: &str = "ownFloor";
const EARLIER: &str = "earlier";
pub const ELSEWHERE: &str = "runsElsewhere";
const CARRIED: &str = "runsCarried";
pub const GOING: &str = "runsGoing";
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

/// Whether the watch marked a figure's words as a floor itself.
fn marked(figure: &Value) -> bool {
    figure["said"]
        .as_str()
        .is_some_and(|said| said.ends_with('+'))
}

/// A figure's words and whether they are a floor: one where `floor`
/// or where the watch marked them so, marked once whichever cause
/// makes it one, and no words stay none. Nothing where the figure
/// holds no words at all, which is no figure under a cent: that one
/// the watch says in empty words.
fn said(figure: &Value, floor: bool) -> Option<(String, bool)> {
    let floor = floor || marked(figure);
    let said = figure["said"].as_str()?.trim_end_matches('+');
    let said = if floor && !said.is_empty() {
        cell_spend::floored(said)
    } else {
        said.to_owned()
    };
    Some((said, floor))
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
            let forgotten = own["floor"] == true || marked(own);
            let Some((said, floor)) = said(own, forgotten || short) else {
                return Figure::Waits(UNSAID);
            };
            Figure::Said(Amount {
                said,
                floor,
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
/// is older than these figures or names no such session. A cell's
/// drawer says these beside Spent Today (`drawer.rs`) in place of the
/// book of runs in words, which names a swarm's agent's own turns as
/// a run of its own where this counts them its own. So of a far
/// cell, whose day holds its own and no runs, there is no kind to
/// say: that book words none of the runs it started.
pub(crate) fn kinds(watch: Option<&Value>, session: &str, short: bool) -> Option<Vec<String>> {
    let day = &watch?["sessionsToday"][session];
    let Some(served) = day["runs"]["kinds"].as_object() else {
        return day["own"].is_object().then(Vec::new);
    };
    let mut kinds: Vec<(f64, String)> = served
        .iter()
        .filter_map(|(kind, figure)| {
            let (spent, _) = said(figure, short)?;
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
/// A floor too where `carried`: the cell runs on another machine than
/// the watch's, so a figure the watch serves of it is of a session
/// carried there, which keeps the watch's machine's name in its books
/// and holds only the runs recorded on that machine.
///
/// A far cell's are the mark: they are recorded on its own machine
/// alone. Under an older watch its book of runs in words speaks as
/// it stands (`worded`), where it keeps one, as it does of a session
/// the book of today doesn't name where it says anything.
#[must_use]
pub fn runs(spend: Option<&Value>, session: &str, short: bool, carried: bool) -> Figure {
    let watch = cell_spend::seen(spend, false);
    let worded = |floor: bool| drawer::helpers(watch, session, floor, false);
    let part = short || carried;
    let keeps = watch.is_some_and(|watch| watch["helpers"].is_object());
    match kept(spend, session, "runs") {
        Kept::Served(runs) => said(runs, part).map_or(Figure::Waits(UNSAID), |(said, floor)| {
            let carried = carried.then_some(CARRIED);
            Figure::Said(Amount {
                said,
                floor,
                parts: kinds(watch, session, part).unwrap_or_default(),
                notes: notes([carried, short.then_some(EARLIER), Some(GOING)]),
                at: None,
            })
        }),
        Kept::Left => Figure::Waits(ELSEWHERE),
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
/// log, so one the watch says none of always says why, as the word
/// under `agents:spend` for it: no Today of the cell's stands in for
/// one answer's cost.
///
/// # Errors
///
/// The cause the watch says no turn of the session for.
pub fn turn(spend: Option<&Value>, session: &str) -> Result<Amount, &'static str> {
    match kept(spend, session, "turn") {
        Kept::Served(turn) => {
            let (said, floor) = said(turn, false).ok_or(UNSAID)?;
            Ok(Amount {
                said,
                floor,
                notes: vec![LEDGER],
                at: clock::ms_of(&turn["at"]),
                ..Amount::default()
            })
        }
        Kept::Left => Err(UNHELD),
        Kept::Older => Err(OLDER),
        Kept::Unnamed => Err(UNSAID),
        Kept::Unread => Err(NO_READING),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{Amount, Figure, own, runs, turn};

    /// A collection that read a day, whose book of today says `day` of
    /// the session `s-1`.
    fn watch(day: Value) -> Value {
        let mut watch = json!({"v": 2, "sessionsOver": {}, "sessionsToday": {}});
        watch["sessionsToday"]["s-1"] = day;
        watch
    }

    /// The same, its book of runs in words saying two of `s-1`.
    fn worded(day: Value) -> Value {
        let mut watch = watch(day);
        watch["helpers"] = json!({"s-1": [
            {"on": "councils", "spent": "$4.00"}, {"on": "fleets", "spent": "$1.00"}]});
        watch
    }

    /// What a figure that is said says, whether it is a floor, and
    /// its notes. One that isn't said is no amount under a cent, so
    /// it is none of these.
    fn floor(figure: &Figure) -> (String, bool, Vec<&'static str>) {
        match figure {
            Figure::Said(amount) => (amount.said.clone(), amount.floor, amount.notes.clone()),
            other => panic!("{other:?} says no amount"),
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
            runs(spend, "s-1", short, false),
            turn(spend, "s-1").map_or_else(Figure::Waits, Figure::Said),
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

    // The watch's own example of one pass, which a case of its own
    // holds to what a pass writes: read here, so this reader and that
    // writer can't come apart unseen.
    #[test]
    fn each_session_of_the_watchs_own_example_says_its_three_figures() {
        let example = include_str!("../../spend-watch/contract/collection/sessions-today.json");
        let mut pass: Value = serde_json::from_str(example).expect("the example is JSON");
        // The example is three keys of a pass; a collection that read
        // a day holds its book of spans too.
        pass["sessionsOver"] = json!({});
        let brief = |figure: Figure| match figure {
            Figure::Said(amount) if amount.parts.is_empty() => amount.said,
            Figure::Said(amount) => format!("{} of {}", amount.said, amount.parts.join(", ")),
            Figure::Waits(cause) => format!("\u{2026} {cause}"),
            Figure::Unnamed => "unnamed".to_owned(),
        };
        let said = |session: &str| {
            let (spend, id) = (Some(&pass), format!("01a1271f-{session}"));
            let turn = turn(spend, &id).map_or_else(Figure::Waits, Figure::Said);
            [own(spend, &id, false), runs(spend, &id, false, false), turn].map(brief)
        };
        assert_eq!(
            ["aaaa", "owed", "runs", "swrm", "teal"].map(said),
            [
                ["$10", "$9.50 of councils $7.00, fleets $2.50", "$0.25"],
                ["$4.00+", "", "$4.00"],
                ["", "$4.00 of councils $4.00", "\u{2026} turnUnheld"],
                ["$5.00", "", "$5.00"],
                ["$6.00", "\u{2026} runsElsewhere", "$6.00"],
            ]
            .map(|three| three.map(str::to_owned)),
            "one with two councils and a fleet; one owed its turns, a floor; one whose \
             day is a council alone, with no answer of its own; a swarm's agent, whose \
             turns are its own and no run; and one of another machine"
        );
        let kinds =
            |session: &str| super::kinds(Some(&pass), &format!("01a1271f-{session}"), false);
        assert_eq!(
            [kinds("swrm"), kinds("teal")],
            [Some(Vec::new()), Some(Vec::new())],
            "and a drawer names no kind of run of the agent, whose turns the book of \
             runs in words calls a swarm, nor of the far one"
        );
    }

    // The watch says a figure under a cent in empty words, so one it
    // serves with no words at all is unknown, and a floor it marked
    // itself stays one whatever else it says of it.
    #[test]
    fn a_figure_served_without_words_is_unsaid_and_a_floor_the_watch_marked_is_kept() {
        let mut wordless = served();
        for key in ["own", "runs", "turn"] {
            wordless[key]["said"] = Value::Null;
        }
        assert_eq!(
            three(&watch(wordless), false),
            ["spanUnsaid"; 3].map(Figure::Waits),
            "a figure with no words is one the reading doesn't say, never none"
        );
        let mut marked = served();
        marked["own"]["said"] = json!("$4.00+");
        marked["runs"]["said"] = json!("$9.50+");
        marked["runs"]["kinds"]["councils"]["said"] = json!("$2.50+");
        let [own, runs, _] = three(&watch(marked), false);
        assert_eq!(
            [floor(&own), floor(&runs)],
            [
                ("$4.00+".to_owned(), true, vec!["ownFloor"]),
                ("$9.50+".to_owned(), true, vec!["runsGoing"]),
            ],
            "a + the watch wrote is a floor though it says `floor` of none: its own for \
             a log read short, the only cause it marks one for"
        );
        let Figure::Said(runs) = runs else {
            panic!("runs that are served are said");
        };
        assert_eq!(
            runs.parts,
            ["fleets about $7.00", "councils $2.50+"],
            "and a kind it marked keeps its mark beside one it didn't"
        );
    }

    // A session carried to another machine and gone on there keeps
    // the watch's machine's name in its books: its runs are served,
    // and hold only those recorded on the watch's machine.
    #[test]
    fn runs_served_of_a_cell_on_another_machine_are_a_floor_of_those_recorded_here() {
        let figure = runs(Some(&watch(served())), "s-1", false, true);
        assert_eq!(
            floor(&figure),
            (
                "about $9.50+".to_owned(),
                true,
                vec!["runsCarried", "runsGoing"]
            ),
            "a floor that says the runs it started there are recorded there alone"
        );
        let Figure::Said(runs) = figure else {
            panic!("runs that are served are said");
        };
        assert_eq!(
            runs.parts,
            ["fleets about $7.00+", "councils $2.50+"],
            "each kind a floor with them"
        );
    }

    // A floor of nothing is no none: an earlier id of the address may
    // have spent.
    #[test]
    fn an_id_begun_today_that_spent_under_a_cent_is_a_floor_of_nothing() {
        let mut idle = served();
        idle["own"] = json!({"dollars": 0.0, "estimated": false, "floor": false, "said": ""});
        idle["runs"] = json!({"dollars": 0.0, "estimated": false, "said": "", "kinds": {}});
        let [own, runs, _] = three(&watch(idle), true);
        assert_eq!(
            [floor(&own), floor(&runs)],
            [
                (String::new(), true, vec!["earlier"]),
                (String::new(), true, vec!["earlier", "runsGoing"]),
            ],
            "each says no words and that it is a floor, which a page says as the mark"
        );
    }

    // No figure in hand is hidden behind the mark, and a page and a
    // drawer say one thing of one reading: the drawer says these words
    // beside Spent Today. The watch reads runs from its own machine's
    // table alone, so what that book words of a far session is its
    // own turns as a swarm's agent, never a run it started.
    #[test]
    fn the_book_of_runs_in_words_speaks_under_an_older_watch_and_never_of_a_far_cell() {
        let mut far = served();
        far["runs"] = Value::Null;
        let older = json!({"rebuilt": "$1.20"});
        let said = |spend: &Value, short: bool| floor(&runs(Some(spend), "s-1", short, false));
        assert_eq!(
            [false, true].map(|short| runs(Some(&worded(far.clone())), "s-1", short, false)),
            [
                Figure::Waits("runsElsewhere"),
                Figure::Waits("runsElsewhere")
            ],
            "a far cell's runs are the mark whatever that book words of its session"
        );
        assert_eq!(
            super::kinds(Some(&worded(far)), "s-1", false),
            Some(Vec::new()),
            "and its drawer has no kind of them to say beside Spent Today"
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
            runs(Some(&bookless), "s-1", false, false),
            Figure::Said(Amount::default()),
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
            runs(Some(&unnamed), "s-1", false, false),
            Figure::Unnamed,
            "and is left to its Today where that says nothing of it"
        );
    }
}
