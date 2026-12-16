//! What the machines rented for the work cost, as spend-watch says it
//! (`rent` in its collection.json): the whole's rate in spend-watch's
//! own words, each listed machine's rate, today and month, whom it was
//! made for and since when, the loose disks' rate, and the notes of
//! what the figures leave out. Machines, a machine's page and Footprint
//! say it; nothing here judges it, but for whether a machine's rate
//! may be said beside what the node says of it (`node_runs`).
//!
//! The file bears no stamp of spend-watch's pass. A watch that has
//! stopped is told by its status's heartbeat (`spend_beat.rs`), and
//! what it left is rent lapsed (`Rent::left`). A watch that runs and
//! whose samples of the cloud's list have stopped leaves its last rate
//! standing, so rent is read only while the last sample (`seen`) is
//! within the hour spend-watch itself holds a rate to; past that, or
//! with no sample
//! read, no figure of rent is said anywhere, and never a zero: only
//! its notes are kept, for Machines to fold under the mark. Every
//! figure is priced by a table and read from no bill, so each is said
//! as about, and one under half a cent is not said, as spend-watch
//! says its own, but for the rate of a machine that runs or is marked
//! short, which says the unread mark (`Rented::unsaid`).

use ready_rows::money::{dollars, maybe_about};
use serde_json::Value;

use crate::clock;
use crate::spoken::Spoken;
use crate::survey::{self, Survey};

/// How old the last sample may be for rent to be a reading of now: the
/// longest spend-watch lets two samples lie apart and still say a rate.
const FRESH_MS: i64 = 3_600_000;

/// How far ahead of this clock the last sample may be stamped, as
/// spend-watch allows a sample: two clocks never agree to the second.
const AHEAD_MS: i64 = 300_000;

/// The least an amount is said from: under half a cent rounds to none.
const LEAST: f64 = 0.005;

/// The most notes said, and the most letters of one: spend-watch writes
/// a handful of a sentence or two each, and one that ends with a path
/// or a reason runs longer.
const NOTES: usize = 12;
const NOTE: usize = 600;

/// Rent as spend-watch last said it, where that is a reading of now.
#[derive(Debug, Clone, Copy)]
pub struct Rent<'a>(&'a Value);

/// One machine's rent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rented<'a> {
    /// Dollars an hour as it is listed: its shape while it runs, and
    /// its disks either way.
    pub rate: f64,
    pub today: f64,
    pub month: f64,
    /// Whether the cloud says it runs.
    pub running: bool,
    /// Whether spend-watch says the rate leaves out something its
    /// table has no rate for, the shape it runs on or a disk it holds:
    /// the rate is then a floor. A key left out proves nothing, since
    /// a build from before the key writes none.
    pub unpriced: bool,
    /// The word its name says it was made for, where it says one: a
    /// cell's address where a cell made it, and none otherwise.
    pub made_for: &'a str,
    /// When the cloud made it, in milliseconds since 1970, where its
    /// time reads.
    pub since: Option<i64>,
}

impl<'a> Rent<'a> {
    /// The rent in `spend`, spend-watch's collection, where its last
    /// sample is within the hour of `now_ms`.
    #[must_use]
    pub fn read(spend: Option<&'a Value>, now_ms: i64) -> Option<Self> {
        let rent = held(spend)?;
        of_now(rent, now_ms).then_some(Self(rent))
    }

    /// What spend-watch says its figures leave out, where it holds
    /// rent that is no reading of now: the notes alone, which say why
    /// while spend-watch still runs, and none where it holds no rent
    /// at all. A pass that writes no rent rents nothing, and so does a
    /// watch on hold that says so (`rents` false). Any other hold that
    /// writes no rent doesn't say whether there is rent to read: a
    /// build from before unread rent was written wrote none on hold
    /// whatever its config rented, and one from before the key wrote
    /// none where it rented nothing, the two alike to a reader; and
    /// one that says `rents` true owes rent it left out. So it is
    /// rent unread with no note, the side chosen over an account that
    /// rents nothing (modules/spend-watch/AGENTS.md, Rent).
    #[must_use]
    pub fn lapsed(spend: Option<&Value>, now_ms: i64) -> Option<Vec<String>> {
        let Some(rent) = held(spend) else {
            let unsaid = spend.is_some_and(|spend| on_hold(spend) && spend["rents"] != false);
            return unsaid.then(Vec::new);
        };
        (!of_now(rent, now_ms)).then(|| notes(rent))
    }

    /// As `lapsed`, of the collection a spend-watch that has stopped
    /// left (`spend_beat.rs`): whatever its last sample's stamp says,
    /// the rent it holds is no reading of now, and where it holds none
    /// it says what a collection of now would of that.
    #[must_use]
    pub fn left(spend: Option<&Value>) -> Option<Vec<String>> {
        held(spend).map_or_else(|| Self::lapsed(spend, 0), |rent| Some(notes(rent)))
    }

    /// One of the whole's figures in spend-watch's own words, where it
    /// says any: `rate`, `today` or `month`. They are another program's
    /// words, so each is held to one line as any from outside is.
    #[must_use]
    pub fn said(&self, figure: &str) -> Option<String> {
        let said = crate::drawer::one_line(self.0["said"][figure].as_str()?);
        (!said.is_empty()).then_some(said)
    }

    /// The rent of the machine the cloud lists as `name`: none where
    /// its rate or its day is no amount, as one under nothing isn't,
    /// which would lower a sum it joined.
    #[must_use]
    pub fn machine(&self, name: &str) -> Option<Rented<'a>> {
        let listed = self.0["machines"].get(name)?;
        let amount = |figure: &str| listed[figure].as_f64().filter(|amount| *amount >= 0.0);
        Some(Rented {
            rate: amount("rate")?,
            today: amount("today")?,
            month: amount("month").unwrap_or(0.0),
            running: listed["running"] == true,
            unpriced: listed["unpriced"] == true,
            made_for: listed["askedBy"].as_str().unwrap_or_default(),
            since: listed["since"]
                .as_str()
                .and_then(|_| clock::ms_of(&listed["since"])),
        })
    }

    /// Whether what a machine cost over `span`, `today` or `month`,
    /// is a floor: every figure but one spend-watch says is whole, by
    /// counting under a minute of the span up to its last sample that
    /// lies in no span counted (`uncounted`, in whole minutes, which
    /// a watch before 15 December wrote with a fraction). A key left out, as a build from before
    /// the key leaves it, and one that is no count, is a floor of
    /// unknown size, as the watch's own words say it.
    #[must_use]
    pub fn short(&self, span: &str) -> bool {
        let minutes = self.0["uncounted"][span].as_f64();
        !minutes.is_some_and(|minutes| minutes < 1.0)
    }

    /// Whether spend-watch says the whole's rate leaves out something
    /// its table has no rate for, a loose disk's kind too: every rate
    /// summed from it is then a floor.
    #[must_use]
    pub fn unpriced(&self) -> bool {
        self.0["unpriced"] == true
    }

    /// The whole's rate as the headline says it: spend-watch's own
    /// words, or the figure as a floor where it is short, never the
    /// bare words of a rate that leaves something out.
    #[must_use]
    pub fn rate_said(&self, spoken: &Spoken) -> Option<String> {
        if self.unpriced() {
            return at_least(spoken, self.0["rate"].as_f64()?);
        }
        self.said("rate")
    }

    /// Whether the cloud lists a machine as `name` at all, its figures
    /// reading or not: one listed is rented, whatever else is known of
    /// it.
    #[must_use]
    pub fn lists(&self, name: &str) -> bool {
        self.0["machines"].get(name).is_some()
    }

    /// What the disks no machine uses cost an hour, in dollars.
    #[must_use]
    pub fn loose(&self) -> Option<f64> {
        self.0["loose"].as_f64()
    }

    /// What spend-watch says the figures leave out, each on one line.
    #[must_use]
    pub fn notes(&self) -> Vec<String> {
        notes(self.0)
    }
}

/// The rent `spend` holds, spend-watch's collection, where it holds any.
fn held(spend: Option<&Value>) -> Option<&Value> {
    spend?.get("rent").filter(|rent| rent.is_object())
}

/// The machines the rent `spend` holds lists, whether or not it is a
/// reading of now: one it last listed was rented, and stays so in
/// Idle's eyes while its figures can't be read. None where it says
/// nothing of which machines are rented, so that none is ruled out:
/// rent written unread or with no hour that lists no machine, as a
/// watch on hold writes it; rent that says no moment it was sampled
/// (`sampled`), as a watch yet to sample writes it over twenty hours
/// of nothing, and one whose last sample is ahead of the clock or
/// doesn't read; and a hold that leaves rent out without saying it
/// rents nothing (`lapsed`). Rent that summed its hours at a moment
/// it says and lists no machine is a list of none, however old.
#[must_use]
pub fn listed(spend: Option<&Value>) -> Option<Vec<&str>> {
    let Some(rent) = held(spend) else {
        return Rent::lapsed(spend, 0).is_none().then(Vec::new);
    };
    let machines = rent["machines"].as_object().into_iter().flatten();
    let names: Vec<&str> = machines.map(|(name, _)| name.as_str()).collect();
    let unsaid = names.is_empty() && !(summed(rent) && sampled(rent).is_some());
    (!unsaid).then_some(names)
}

/// The moment `rent` says its machines were last sampled, in the
/// wall's milliseconds, or none where it says none that reads: an
/// empty one is no sample at all (modules/spend-watch/AGENTS.md, Rent).
fn sampled(rent: &Value) -> Option<i64> {
    rent["seen"]
        .as_str()
        .and_then(|_| clock::ms_of(&rent["seen"]))
}

/// Whether `rent` holds hours it summed and doesn't say itself unread:
/// on hold, or with hours it couldn't sum, spend-watch writes `unread`
/// over figures that say nothing, and a build from before the mark
/// wrote such rent with no hours and no mark
/// (modules/spend-watch/AGENTS.md, Rent).
fn summed(rent: &Value) -> bool {
    let hours = rent["hours"].as_array();
    rent["unread"] != true && hours.is_some_and(|hours| !hours.is_empty())
}

/// Whether `spend` is the collection a spend-watch on hold writes: it
/// says `hold` true at its top, which a pass's leaves out, or its
/// findings hold the one line keyed `held`, the only sign a build from
/// before the key gives and one a machine can still boot
/// (modules/spend-watch/src/collection.rs). Such a one read no day, so
/// the spend it leaves unsaid is unread; rent it says unread it marks so
/// itself, and what rent it leaves out altogether means is `lapsed`'s
/// to tell.
pub fn on_hold(spend: &Value) -> bool {
    let findings = spend["findings"].as_array();
    spend["hold"] == true
        || findings.is_some_and(|said| said.iter().any(|one| one["key"] == "held"))
}

/// Whether `rent`'s last sample is within the hour of `now_ms`, and
/// it is rent spend-watch summed and doesn't say unread (`summed`).
fn of_now(rent: &Value, now_ms: i64) -> bool {
    if !summed(rent) {
        return false;
    }
    let old = sampled(rent).and_then(|seen| now_ms.checked_sub(seen));
    old.is_some_and(|old| (-AHEAD_MS..=FRESH_MS).contains(&old))
}

/// The notes `rent` holds, each on one line, the most a drawer holds.
fn notes(rent: &Value) -> Vec<String> {
    let notes = rent["notes"].as_array().into_iter().flatten();
    let notes = notes.filter_map(Value::as_str).map(note);
    notes.filter(|note| !note.is_empty()).take(NOTES).collect()
}

/// A note on one line, cut where it runs past what a drawer would hold.
fn note(said: &str) -> String {
    let whole = terminal_kit::layout::spaced(said);
    match whole.char_indices().nth(NOTE) {
        Some((cut, _)) => format!("{}\u{2026}", whole[..cut].trim_end()),
        None => whole,
    }
}

/// What the node says of whether `machine` runs, as rent's last sample
/// is weighed against it (`Rented::withheld`): yes of one it reaches,
/// and nothing of one out of reach. Of one it says is stopped or
/// released it is no only while rent's last sample is older than the
/// daemon's first hearing of the stop (`survey.stopped`): the two then
/// can't yet agree. Once rent has sampled since, the node's word says
/// nothing against it, and a machine rent still sees running goes on
/// costing what rent says, which Machines is there to show (B3QV1X's
/// ruling, 2026-12-15). Where no hearing is known, none has been
/// sampled since.
#[must_use]
pub fn node_runs(survey: &Survey, machine: &Value) -> Option<bool> {
    if survey::runs(machine)? {
        return Some(true);
    }
    let heard = survey.stopped.get(survey::name_of(machine));
    let seen = survey.rent.and_then(|rent| sampled(rent.0));
    let since = heard.zip(seen).is_some_and(|(heard, seen)| seen > *heard);
    (!since).then_some(false)
}

/// An amount of rent as it is said, "about $41": none under half a
/// cent, or where it is no amount at all.
#[must_use]
pub fn about(amount: f64) -> Option<String> {
    (amount.is_finite() && amount >= LEAST).then(|| maybe_about(dollars(amount), true))
}

/// The same as a floor, "about $41+", where the span it was counted
/// over is `short` of minutes nothing counted: the plus spend-watch's
/// own words for the whole wear then.
#[must_use]
pub fn at_least_about(amount: f64, short: bool) -> Option<String> {
    let said = about(amount)?;
    Some(if short { format!("{said}+") } else { said })
}

impl Rented<'_> {
    /// Whether its rate is withheld of a machine the node says `runs`
    /// or not (`node_runs`): where the node and rent's last sample
    /// say otherwise of whether it runs. One rent saw stopped that the
    /// node reaches has started since, and the rate listed is its
    /// disks' alone, for as long as rent says stopped; one the node
    /// says is stopped that rent saw running before the stop is listed
    /// at the rate of a machine that runs. A rate is said only of a
    /// machine the node and rent agree on, as Idle's sum is withheld
    /// over the first (B3QV1X's ruling, 2026-12-15). Where the node
    /// says neither, rent's word stands.
    #[must_use]
    pub fn withheld(&self, runs: Option<bool>) -> bool {
        runs.is_some_and(|runs| runs != self.running)
    }

    /// Whether rent lists a rate too small to say where one must
    /// stand: of a machine it lists running, which none costs so
    /// little, or of one it marks as leaving something out, whose
    /// floor that small says nothing of what it costs. A rate stands
    /// there that can't be said, so each place says the unread mark
    /// for it, as Idle's sum does over it, and none says nothing,
    /// which would read as free. A stopped machine priced whole may
    /// cost that little, and says nothing.
    #[must_use]
    pub fn unsaid(&self) -> bool {
        (self.running || self.unpriced) && about(self.rate).is_none()
    }

    /// Whether the unread mark stands for its rate: `withheld`, or
    /// `unsaid`.
    #[must_use]
    pub fn marked(&self, runs: Option<bool>) -> bool {
        self.withheld(runs) || self.unsaid()
    }

    /// Its rate as it is said of a machine the node says `runs` or
    /// not: the unread mark where it is `marked`, and a floor where
    /// spend-watch says it leaves something out.
    #[must_use]
    pub fn an_hour(&self, spoken: &Spoken, runs: Option<bool>) -> Option<String> {
        if self.marked(runs) {
            Some(spoken.unread())
        } else if self.unpriced {
            at_least(spoken, self.rate)
        } else {
            an_hour(spoken, self.rate)
        }
    }
}

/// A rate that leaves out what the table can't price, said as a floor,
/// "about $2.05+ an hour": the plus is this daemon's sign, as the one
/// Asked For's floor wears.
#[must_use]
pub fn at_least(spoken: &Spoken, rate: f64) -> Option<String> {
    let rate = format!("{}+", about(rate)?);
    Some(spoken.say("agents:spend/anHour", &[("rate", &rate)]))
}

/// A rate of rent as it is said, "about $2.05 an hour".
#[must_use]
pub fn an_hour(spoken: &Spoken, rate: f64) -> Option<String> {
    let rate = about(rate)?;
    Some(spoken.say("agents:spend/anHour", &[("rate", &rate)]))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Noon UTC on 14 December 2026, in milliseconds.
    const NOW: i64 = 1_797_249_600_000;

    fn spend(seen: &str) -> Value {
        json!({"rent": {
            "rate": 4.94, "today": 72.1, "month": 1404.0, "loose": 0.8, "seen": seen,
            "hours": [4.94],
            "said": {"rate": "about $4.94 an hour", "today": "about $72", "month": ""},
            "machines": {
                "heron": {"rate": 2.05, "today": 41.0, "month": 310.5, "running": true,
                    "askedBy": "TIDE01", "since": "2026-12-11T08:30:00Z"},
                "skiff": {"rate": 0.04, "today": 0.96, "running": false, "askedBy": "",
                    "since": "three days ago", "unpriced": true},
                "wreck": {"rate": "dear", "today": 3.0},
                "hulk": {"rate": 1.0},
                "shoal": {"rate": -2.05, "today": 3.0},
            },
            "notes": ["Priced by a table of rates,\n  so every figure is about.", " ", 7],
        }})
    }

    #[test]
    fn rent_is_read_only_while_its_last_sample_is_within_the_hour() {
        let read = |seen: &str| Rent::read(Some(&spend(seen)), NOW).is_some();
        assert_eq!(
            [
                "2026-12-14T11:48:10Z",
                "2026-12-14T11:00:00Z",
                "2026-12-14T12:05:00Z",
            ]
            .map(read),
            [true, true, true],
            "twelve minutes old, an hour old to the second, and five minutes ahead"
        );
        assert_eq!(
            ["2026-12-14T10:59:59Z", "2026-12-14T12:05:01Z", "", "lately",].map(read),
            [false, false, false, false],
            "over an hour old, as a watch that stopped leaves it; further ahead than two \
             clocks differ; no sample read; a time that doesn't read"
        );
        let stamped = json!({"rent": {"seen": NOW, "hours": [4.94]}});
        assert!(
            Rent::read(Some(&stamped), NOW).is_none() && Rent::read(None, NOW).is_none(),
            "a count where spend-watch writes a time is no time, and no file is no rent"
        );
        assert!(
            Rent::read(Some(&json!({"today": "$612"})), NOW).is_none(),
            "a collection that says no rent, as where the config names none"
        );
    }

    #[test]
    fn no_rent_written_is_none_rented_but_under_a_hold_that_says_not_whether_it_rents() {
        let lapsed = |spend: &Value| Rent::lapsed(Some(spend), NOW);
        // A watch on hold whose config rents nothing writes no rent and
        // says so; a pass that writes none rents nothing either.
        let renting_none = json!({"findings": [{"key": "cap", "name": "Day's cap"}]});
        let held_none = json!({"hold": true, "rents": false});
        assert_eq!(
            [
                lapsed(&held_none),
                lapsed(&renting_none),
                lapsed(&json!({"today": "$612"})),
                lapsed(&json!({"hold": false})),
                lapsed(&json!({"hold": "true"}))
            ],
            [None, None, None, None, None],
            "a watch that writes no rent and says it rents nothing, or passes, rents \
             nothing: no rent is said unread for an account with none to read, and \
             only the key as spend-watch writes it, a true, says a hold"
        );
        // An older build's hold wrote no rent whatever it rented, and
        // says no `rents`: by its one finding, or by the key alone.
        let older = json!({"findings": [{"key": "held", "name": "Watch on hold"}]});
        for unknown in [
            older,
            json!({"hold": true}),
            json!({"hold": true, "rents": "no"}),
            json!({"hold": true, "rents": true}),
        ] {
            assert_eq!(
                lapsed(&unknown),
                Some(Vec::new()),
                "a hold that doesn't say it rents nothing and writes no rent leaves \
                 rent unread, never none: {unknown}"
            );
        }
    }

    #[test]
    fn rent_that_is_no_reading_of_now_keeps_its_notes_alone() {
        let lapsed = |spend: &Value| Rent::lapsed(Some(spend), NOW);
        assert_eq!(
            lapsed(&spend("2026-12-14T10:59:59Z")),
            Some(vec![
                "Priced by a table of rates, so every figure is about.".to_owned()
            ]),
            "over an hour old, its notes are kept though no figure is said"
        );
        let mut marked = spend("2026-12-14T11:48:10Z");
        marked["rent"]["unread"] = json!(true);
        assert!(
            Rent::read(Some(&marked), NOW).is_none() && lapsed(&marked).is_some(),
            "rent spend-watch marks unread is no reading of now, however lately sampled"
        );
        marked["rent"]["unread"] = json!("true");
        assert!(
            Rent::read(Some(&marked), NOW).is_some(),
            "only the mark as spend-watch writes it, a true, says so"
        );
        // Rent as spend-watch writes it on hold and where its hours can't
        // be summed (modules/spend-watch/src/rent_kept.rs's `none_read`).
        let unsummed = json!({"rent": {
            "unread": true, "rate": null, "today": 0.0, "month": 0.0, "hours": [],
            "machines": {}, "loose": 0.0, "seen": "", "from": "",
            "said": {"rate": "", "today": "", "month": ""},
            "notes": ["spend-watch is on hold while a newer one keeps its history."],
        }});
        assert_eq!(
            (
                Rent::read(Some(&unsummed), NOW).is_some(),
                lapsed(&unsummed)
            ),
            (
                false,
                Some(vec![
                    "spend-watch is on hold while a newer one keeps its history.".to_owned()
                ])
            ),
            "unread rent as spend-watch writes it is no figure, and its note says why"
        );
        for hours in [json!([]), json!(null), json!(4.94)] {
            let mut bare = spend("2026-12-14T11:48:10Z");
            bare["rent"]["hours"] = hours.clone();
            assert!(
                Rent::read(Some(&bare), NOW).is_none() && lapsed(&bare).is_some(),
                "rent holding no hour is unread though no mark says so, as an older \
                 spend-watch wrote it: {hours}"
            );
        }
        let all = [
            "2026-12-14T11:48:10Z",
            "2026-12-14T11:00:00Z",
            "2026-12-14T12:05:00Z",
            "2026-12-14T10:59:59Z",
            "2026-12-14T12:05:01Z",
            "",
            "lately",
        ];
        for seen in all {
            let spend = spend(seen);
            assert_ne!(
                Rent::read(Some(&spend), NOW).is_some(),
                lapsed(&spend).is_some(),
                "rent held is read or lapsed, never both and never neither, seen {seen:?}"
            );
        }
        assert_eq!(
            lapsed(&json!({"rent": {"seen": ""}})),
            Some(Vec::new()),
            "rent with no sample read and no note is held all the same"
        );
        assert_eq!(
            [
                lapsed(&spend("2026-12-14T11:48:10Z")),
                lapsed(&json!({"today": "$612"})),
                lapsed(&json!({"rent": null})),
                Rent::lapsed(None, NOW),
            ],
            [None, None, None, None],
            "a reading of now has not lapsed, and no rent at all is nothing to say of"
        );
        let noted = json!({"rent": {"seen": "2026-12-14T11:48:10Z", "notes": ["a note"]}});
        assert_eq!(
            [
                Rent::left(Some(&noted)),
                Rent::left(Some(&json!({"today": "$612"}))),
                Rent::left(None),
                Rent::left(Some(&json!({"hold": true}))),
                Rent::left(Some(&json!({"hold": true, "rents": false})))
            ],
            [
                Some(vec!["a note".to_owned()]),
                None,
                None,
                Some(Vec::new()),
                None
            ],
            "what a stopped watch left is rent lapsed with its notes, though its sample \
             is of now; with no rent in it, nothing to say of; and a hold's with no rent \
             is what a hold of now says: unread, but where it says it rents nothing"
        );
    }

    #[test]
    fn the_wholes_figures_are_spend_watchs_own_words_and_none_where_it_says_none() {
        let spend = spend("2026-12-14T11:48:10Z");
        let rent = Rent::read(Some(&spend), NOW).expect("rent read");
        assert_eq!(
            ["rate", "today", "month", "week"].map(|figure| rent.said(figure)),
            [
                Some("about $4.94 an hour".to_owned()),
                Some("about $72".to_owned()),
                None,
                None
            ],
            "an empty figure is spend-watch saying none, never a zero to say"
        );
        let wordy = json!({"rent": {"seen": "2026-12-14T11:48:10Z", "hours": [5.0],
            "said": {"rate": format!("about\n  $5 {}", "an hour ".repeat(60)), "today": " \n"}}});
        let wordy = Rent::read(Some(&wordy), NOW).expect("rent read");
        let rate = wordy.said("rate").expect("a rate said");
        assert!(
            rate.starts_with("about $5 an hour") && rate.chars().count() <= 201,
            "another program's words are held to one line of a line's length: {rate}"
        );
        assert_eq!(wordy.said("today"), None, "and spaces alone say nothing");
        assert_eq!(
            rent.loose(),
            Some(0.8),
            "the loose disks' rate, as a figure"
        );
        assert_eq!(
            rent.notes(),
            ["Priced by a table of rates, so every figure is about."],
            "each note on one line, and one that is no words or says nothing left out"
        );
    }

    #[test]
    fn a_machine_is_read_by_the_name_the_cloud_lists_it_by() {
        let spend = spend("2026-12-14T11:48:10Z");
        let rent = Rent::read(Some(&spend), NOW).expect("rent read");
        assert_eq!(
            rent.machine("heron"),
            Some(Rented {
                rate: 2.05,
                today: 41.0,
                month: 310.5,
                running: true,
                unpriced: false,
                made_for: "TIDE01",
                since: Some(1_796_977_800_000),
            }),
            "one that runs, with whom it was made for and when"
        );
        assert_eq!(
            rent.machine("skiff"),
            Some(Rented {
                rate: 0.04,
                today: 0.96,
                month: 0.0,
                running: false,
                unpriced: true,
                made_for: "",
                since: None,
            }),
            "one stopped still pays for its disks, here with one the table has no rate \
             for; a making time that doesn't read is none"
        );
        assert_eq!(
            ["wreck", "hulk", "shoal", "Heron", "harbour"].map(|name| rent.machine(name)),
            [None, None, None, None, None],
            "one whose rate is no figure, one with no day, one costing less than nothing, \
             a name in other letters, one the cloud doesn't list"
        );
    }

    #[test]
    fn an_amount_is_said_as_about_and_not_at_all_under_half_a_cent() {
        let spoken = crate::spoken::spoken();
        assert_eq!(
            [2.05, 41.0, 1404.2, 0.005].map(about),
            [
                Some("about $2.05".to_owned()),
                Some("about $41".to_owned()),
                Some("about $1,404".to_owned()),
                Some("about $0.01".to_owned())
            ],
            "to cents under ten dollars and whole above, as spend-watch says its own"
        );
        assert_eq!(
            [0.004, 0.0, -1.0, f64::NAN].map(about),
            [None, None, None, None],
            "nothing where it rounds to none or is no amount"
        );
        assert_eq!(
            [an_hour(&spoken, 2.05), an_hour(&spoken, 0.0)],
            [Some("about $2.05 an hour".to_owned()), None],
            "a rate in the launcher's own words for one"
        );
        assert_eq!(
            [at_least(&spoken, 2.05), at_least(&spoken, 0.0)],
            [Some("about $2.05+ an hour".to_owned()), None],
            "and one that leaves something out as a floor, none where it comes to nothing"
        );
    }

    #[test]
    fn a_note_past_what_a_drawer_holds_is_cut_with_the_mark_of_one() {
        // Letters of two bytes, as spend-watch's own notes hold: a cut
        // by bytes would keep half as many.
        let long = "\u{e9}".repeat(NOTE + 40);
        let spend = json!({"rent": {"seen": "2026-12-14T11:48:10Z", "hours": [5.0],
            "notes": (0..NOTES + 3).map(|_| long.clone()).collect::<Vec<_>>()}});
        let notes = Rent::read(Some(&spend), NOW).expect("rent read").notes();
        assert_eq!(notes.len(), NOTES, "no more notes than a drawer would hold");
        assert_eq!(
            notes[0].chars().count(),
            NOTE + 1,
            "and each cut to its most letters, then the mark"
        );
    }
}
