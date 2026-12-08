//! What an opening of the launcher took from Joel, in the seconds he lost to
//! it, and which of a day's interactions slowed him most.
//!
//! Each kind of loss comes from how product research tells a struggle
//! from a visit that went well: the wait past what feels immediate (400 ms
//! to usable, a spec between the 0.3 s Doherty measured and the 1 s that
//! keeps a train of thought; 100 ms for a frame, where a response stops
//! feeling instant), the time to his pick past what that
//! pick usually takes him where he searched for it by typing (time on
//! task against his own baseline; time spent reading isn't), the
//! whole of an opening he left with nothing while his search was still
//! typed (an abandoned search; one he cleared to read the lists is
//! reading), and an opening he came straight back to (a u-turn or a
//! reformulated search: the first didn't get him there).
//!
//! Long because more than half of it is the cases beside it, each a worked
//! opening that pins one loss's charge; the losses themselves are under 500
//! lines and change together, since each is a share of the same opening.

use crate::trial::Trial;
use serde::Serialize;
use std::collections::HashMap;

/// Usable this long after the chord feels immediate.
pub const USABLE_MS: f64 = 400.0;
/// A gap before a frame longer than this is a stall he sees.
pub const STALL_MS: f64 = 100.0;
/// A key whose frame came later than this lags, the launcher's own bar.
pub const FELT_MS: f64 = 50.0;
/// The same row picked again this soon is a second go at it.
pub const AGAIN_MS: i64 = 30_000;
/// A search this soon after one he left with nothing is a second go at it.
/// Fitted from his own record: from 25 Oct to 11 Nov, searches came sooner
/// after a failed search than after a pick only up to about 90 s, and no
/// sooner after that.
pub const SEARCHED_AGAIN_MS: i64 = 90_000;
/// The most an abandoned opening is counted for, since one left open
/// while he looked away would otherwise outweigh every real struggle.
pub const GAVE_UP_MOST_MS: f64 = 120_000.0;
/// The most finding a pick is counted for, as much as giving up is: an
/// opening he acts in again and again keeps only its last pick, so its time
/// runs to that pick, as it ran 212 s to the third look he settled at 09:38
/// on 14 Nov, and one left open while he looked away runs on as well.
pub const HUNTING_MOST_MS: f64 = GAVE_UP_MOST_MS;
/// What a pick is expected to take before he has made it often enough to
/// have his own: about what the keystroke-level model gives a chord, a
/// few letters, a look and Return.
pub const SPEC_MS: f64 = 3_000.0;
/// How many of one kind of pick make his own usual time for it.
pub const USUAL_LEAST: usize = 3;
/// An interaction that lost him less than this isn't named.
pub const PAINFUL_MS: f64 = 1_000.0;
/// How many of a day's interactions the day file keeps.
pub const KEPT: usize = 10;

/// How long each kind of pick usually takes Joel: the median of the picks
/// of that kind he made without erasing, over the trials it's given.
/// Usability research sets a task's limit from its runs that went well,
/// and a kind he often struggles with would otherwise set its own bar:
/// finding a person took him 36 s at the median over two weeks, but 10 s
/// when he didn't erase.
pub struct Usual {
    clean: HashMap<String, Vec<i64>>,
    every: HashMap<String, Vec<i64>>,
}

impl Usual {
    pub fn of(trials: &[Trial]) -> Usual {
        let mut clean: HashMap<String, Vec<i64>> = HashMap::new();
        let mut every: HashMap<String, Vec<i64>> = HashMap::new();
        for trial in trials.iter().filter(|t| t.picked_one() && t.found() >= 0) {
            every.entry(trial.trying()).or_default().push(trial.found());
            if trial.keys.erased == 0 {
                clean.entry(trial.trying()).or_default().push(trial.found());
            }
        }
        for times in clean.values_mut().chain(every.values_mut()) {
            times.sort_unstable();
        }
        Usual { clean, every }
    }

    /// His usual time for this kind of pick, in milliseconds: from his
    /// clean picks where there are enough, else from all of them, else
    /// the spec where he hasn't made it often enough.
    pub fn ms(&self, kind: &str) -> f64 {
        let enough = |by: &HashMap<String, Vec<i64>>| {
            by.get(kind)
                .filter(|times| times.len() >= USUAL_LEAST)
                .map(|times| float(times[times.len() / 2]))
        };
        enough(&self.clean)
            .or_else(|| enough(&self.every))
            .unwrap_or(SPEC_MS)
    }
}

/// When each opening became usable, from the launcher's journal: when the
/// line was logged, in milliseconds since the epoch, and how long after
/// the chord.
pub struct Usable(Vec<(i64, f64)>);

impl Usable {
    pub fn new(lines: Vec<(i64, f64)>) -> Usable {
        Usable(lines)
    }

    /// How long the opening at `at` took to be usable, where a line for it
    /// was logged.
    pub fn near(&self, at: i64) -> Option<f64> {
        // A line is logged once the opening is usable, so it follows the
        // opening by about its own time; a little either side allows for
        // when each is stamped.
        self.0
            .iter()
            .find(|&&(logged, ms)| logged >= at - 500 && float(logged) <= float(at) + ms + 3000.0)
            .map(|&(_, ms)| ms)
    }
}

/// How long after the chord an opening was usable, from its journal line
/// ("launcher: opening usable 422 ms from the chord, ...").
pub fn usable_of(message: &str) -> Option<f64> {
    let (_, rest) = message.split_once("opening usable ")?;
    let (ms, _) = rest.split_once(" ms from the chord")?;
    ms.trim().parse().ok()
}

/// What one opening lost him, in milliseconds, by where it went.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lost {
    /// Waiting for the launcher to be usable.
    pub opening: f64,
    /// Waiting for the shell to hear a key behind other work, once however
    /// many keys waited together.
    pub hearing: f64,
    /// Waiting on a key's search.
    pub search: f64,
    /// Waiting on frames: a key's drawing or a stall.
    pub drawing: f64,
    /// Finding his pick past his usual time for it.
    pub hunting: f64,
    /// An opening he left with nothing, his search still typed.
    pub gave_up: f64,
    /// A pick he made again at once, since the first didn't do it.
    pub again: f64,
}

impl Lost {
    pub fn waiting(&self) -> f64 {
        self.opening + self.hearing + self.search + self.drawing
    }

    pub fn total(&self) -> f64 {
        self.waiting() + self.hunting + self.gave_up + self.again
    }
}

/// What one opening lost him.
///
/// Hearing is charged in wall time, as the union of each key's wait to be
/// heard, from its press or the opening's being usable, whichever came
/// later, and no longer than the key's time past its bar. A key pressed
/// before the opening was usable waits in the queue until about then, and
/// that wait is the opening's, which `opening` already charges; keys typed
/// into one stall all wait behind it, and he waited for it once, not once a
/// key: an arrow pressed 200 ms into an opening usable at 900 and framed at
/// 920 was charged 670 ms of hearing beside the opening's 500, for a wait
/// of 920 from the chord. A key with no press time keeps its own hearing,
/// added apart, since when it waited is unknown.
pub fn lost(trial: &Trial, usable: Option<f64>, usual: &Usual) -> Lost {
    let mut it = Lost {
        opening: usable.map_or(0.0, |ms| (ms - USABLE_MS).max(0.0)),
        ..Lost::default()
    };
    let mut waits = Vec::new();
    for key in trial.timed.iter().flat_map(|t| &t.felt) {
        let over = (key.drawn - FELT_MS).max(0.0);
        // A key's time runs from its press, so one heard late waited behind
        // the shell's other work before its search began: that wait came
        // first and is neither searching nor drawing (#7087).
        let late = key.heard.max(0.0);
        let hearing = late.min(over);
        let after = key.drawn - late;
        let searching = if after > 0.0 {
            (key.searched / after).clamp(0.0, 1.0)
        } else {
            0.0
        };
        match key.press() {
            Some(pressed) => {
                let from = usable.map_or(pressed, |ms| ms.max(pressed));
                waits.push((from, (pressed + late).min(from + over)));
            }
            None => it.hearing += hearing,
        }
        it.search += (over - hearing) * searching;
        it.drawing += (over - hearing) * (1.0 - searching);
    }
    it.hearing += covered(waits);
    if let Some(frames) = trial.frames.as_ref().filter(|f| f.late > 0) {
        it.drawing += (frames.longest - STALL_MS).max(0.0);
    }
    // Time to a pick he searched for by typing is finding it; time to one
    // he arrowed his way to is reading what each row says, as a long
    // dwell on a page is, and isn't counted against him.
    if trial.picked_one() && trial.keys.letters > 0 {
        let past = float(trial.found()) - usual.ms(&trial.trying()) - it.waiting();
        it.hunting = past.clamp(0.0, HUNTING_MOST_MS);
    } else if trial.missed && trial.keys.letters > trial.keys.erased {
        // A search he cleared before leaving was set aside for reading the
        // lists, as he did at 13:36 on 12 Nov, so only one still typed
        // when he left is given up on.
        it.gave_up = float(trial.open.max(0)).min(GAVE_UP_MOST_MS);
    }
    it
}

/// How long the spans `(from, to)` cover between them, each moment once;
/// a span that ends before it starts covers nothing.
fn covered(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.retain(|(from, to)| to > from);
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut length = 0.0;
    let mut reached = f64::MIN;
    for (from, to) in spans {
        let start = from.max(reached);
        if to > start {
            length += to - start;
            reached = to;
        }
    }
    length
}

/// Whether `next` was a second go at what `was` failed to do: a search
/// within `SEARCHED_AGAIN_MS` of a search he left with nothing, or the
/// very row picked again within `AGAIN_MS`, which didn't do what he
/// wanted. A glance after a failed search isn't searching again, and a
/// different row of the same kind is working down a list. The rows are
/// compared here and never kept.
fn again(was: &Trial, next: &Trial) -> bool {
    let gap = next.at - was.closed();
    (was.missed && next.sought() && gap <= SEARCHED_AGAIN_MS)
        || (was.picked_one() && was.picked == next.picked && gap <= AGAIN_MS)
}

/// What an interaction showed, by kind and timing alone, as its place
/// tells it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Signs {
    Launcher(LauncherSigns),
    Pi(PiSigns),
    Chrome(ChromeSigns),
}

/// What a go in Chrome showed: which profile, by its place among the
/// profiles and never its name, and how many reloads and visits back or
/// forward it held.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ChromeSigns {
    pub profile: u32,
    pub reloads: u32,
    pub backs: u32,
}

/// What a go at the launcher showed.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LauncherSigns {
    pub usable_ms: u32,
    pub stall_ms: u32,
    pub slow_keys: u32,
    pub letters: u32,
    pub erased: u32,
    pub arrows: u32,
    pub backs: u32,
}

/// What a go in pi showed: the longest wait for a reply to begin and for
/// a message to reach a busy session; its last message's time by cause,
/// the model's (no fault), the provider's and pi's own (tools, preparing
/// calls, the queue); and how many errors, stopped turns, corrections and
/// status questions it held.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PiSigns {
    pub waited_ms: u32,
    pub queued_ms: u32,
    pub model_ms: u32,
    pub provider_ms: u32,
    pub pi_ms: u32,
    pub tools_ms: u32,
    pub errors: u32,
    pub stopped: u32,
    pub corrections: u32,
    pub status: u32,
}

/// One interaction that slowed him, as the day file says it: when it began
/// (seconds since the epoch), what he was doing as a kind, how long it
/// took against his usual, what it lost him, and what slowed it. One in
/// pi names the session it was typed in, by the id its log opens with,
/// so whoever answers for that session can be found from the day file;
/// the launcher's and Chrome's are no session's, and say none.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Painful {
    pub at: i64,
    pub place: &'static str,
    pub trying: String,
    pub seconds: f64,
    pub usual_seconds: f64,
    pub lost_seconds: f64,
    pub rank: usize,
    pub slowed: &'static str,
    pub part: &'static str,
    pub openings: usize,
    pub signs: Signs,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

/// The day's interactions that lost him at least a second, worst first:
/// each an opening, or openings in a row where each came straight back to
/// one that failed him. `ranked` keeps the day's worst of every place.
pub fn painful(day: &[Trial], usable: &Usable, usual: &Usual) -> Vec<Painful> {
    let mut day = day.to_vec();
    day.sort_by_key(|t| t.at);
    let mut goes: Vec<Vec<Trial>> = Vec::new();
    for trial in day {
        match goes.last_mut() {
            Some(go) if go.last().is_some_and(|was| again(was, &trial)) => go.push(trial),
            _ => goes.push(vec![trial]),
        }
    }
    worst_first(
        goes.iter()
            .map(|go| interaction(go, usable, usual))
            .filter(|p| p.lost_seconds * 1000.0 >= PAINFUL_MS)
            .collect(),
    )
}

/// One go at something, an opening or openings each straight after one
/// that failed him, as the day file says it.
fn interaction(go: &[Trial], usable: &Usable, usual: &Usual) -> Painful {
    let first = &go[0];
    let last = &go[go.len() - 1];
    let mut sum = Lost::default();
    let mut signs = LauncherSigns::default();
    for (n, trial) in go.iter().enumerate() {
        let ready = usable.near(trial.at);
        let it = lost(trial, ready, usual);
        sum.opening += it.opening;
        sum.hearing += it.hearing;
        sum.search += it.search;
        sum.drawing += it.drawing;
        sum.hunting += it.hunting;
        sum.gave_up += it.gave_up;
        // A pick made again at once didn't do it the first time, so the
        // first's whole time went for nothing.
        if n + 1 < go.len() && trial.picked_one() {
            sum.again += float(trial.ms.max(0));
        }
        signs.usable_ms = signs.usable_ms.max(whole(ready.unwrap_or(0.0)));
        if let Some(frames) = trial.frames.as_ref().filter(|f| f.late > 0) {
            signs.stall_ms = signs.stall_ms.max(whole(frames.longest));
        }
        let slow = trial
            .timed
            .iter()
            .flat_map(|t| &t.felt)
            .filter(|k| k.drawn > FELT_MS)
            .count();
        signs.slow_keys += u32::try_from(slow).unwrap_or(u32::MAX);
        signs.letters += trial.keys.letters;
        signs.erased += trial.keys.erased;
        signs.arrows += trial.keys.arrows;
        signs.backs += trial.keys.backs;
    }
    let trying = go
        .iter()
        .rev()
        .map(Trial::trying)
        .find(|kind| kind != "glanced")
        .unwrap_or_else(|| "glanced".to_string());
    let finding = sum.hunting + sum.gave_up + sum.again;
    let slowed = if go.len() > 1 {
        "tried again"
    } else if sum.waiting() >= sum.hunting.max(sum.gave_up) {
        "waiting"
    } else if sum.hunting >= sum.gave_up {
        "hunting"
    } else {
        "gave up"
    };
    let part = [
        (sum.opening, "opening"),
        (sum.hearing, "hearing"),
        (sum.search, "search"),
        (sum.drawing, "drawing"),
        (finding, "finding"),
    ]
    .into_iter()
    .fold(
        (f64::MIN, "finding"),
        |best, it| if it.0 > best.0 { it } else { best },
    )
    .1;
    Painful {
        at: first.at / 1000,
        place: "launcher",
        usual_seconds: tenths(usual.ms(&trying)),
        trying,
        seconds: tenths(float(last.closed() - first.at)),
        lost_seconds: tenths(sum.total()),
        rank: 0,
        slowed,
        part,
        openings: go.len(),
        signs: Signs::Launcher(signs),
        session: None,
    }
}

/// Every place's named interactions as one day: worst first, at most
/// `KEPT`, ranked afresh.
pub fn ranked(named: Vec<Painful>) -> Vec<Painful> {
    let mut named = worst_first(named);
    named.truncate(KEPT);
    named
}

/// Interactions sorted and ranked by what they lost him, the earlier
/// first where two lost the same.
fn worst_first(mut named: Vec<Painful>) -> Vec<Painful> {
    named.sort_by(|a, b| {
        b.lost_seconds
            .total_cmp(&a.lost_seconds)
            .then(a.at.cmp(&b.at))
    });
    for (n, p) in named.iter_mut().enumerate() {
        p.rank = n + 1;
    }
    named
}

/// Milliseconds as seconds, to a tenth.
pub fn tenths(ms: f64) -> f64 {
    (ms / 100.0).round() / 10.0
}

/// Milliseconds as a whole number of them.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to what a u32 holds first"
)]
pub fn whole(ms: f64) -> u32 {
    ms.round().clamp(0.0, f64::from(u32::MAX)) as u32
}

/// Milliseconds, or a time in them, as a float to reckon with.
#[expect(
    clippy::cast_precision_loss,
    reason = "epoch milliseconds fit well inside f64's 52 bits until the year 144,000"
)]
pub fn float(ms: i64) -> f64 {
    ms as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trial::{Felt, Frames, Keys, Timed};

    const AT: i64 = 1_794_455_000_000;

    fn pick(at: i64, picked: &str, ms: i64) -> Trial {
        Trial {
            at,
            keys: Keys {
                letters: 3,
                returns: 1,
                ..Keys::default()
            },
            picked: picked.to_string(),
            ms,
            open: ms,
            ..Trial::default()
        }
    }

    fn miss(at: i64, open: i64) -> Trial {
        Trial {
            at,
            keys: Keys {
                letters: 5,
                erased: 2,
                ..Keys::default()
            },
            open,
            missed: true,
            ..Trial::default()
        }
    }

    fn usual_of(kind: &str, ms: &[i64]) -> Usual {
        let trials: Vec<Trial> = ms
            .iter()
            .map(|&ms| pick(AT - 86_400_000, kind, ms))
            .collect();
        Usual::of(&trials)
    }

    #[test]
    fn an_opening_s_usable_time_reads_from_its_journal_line() {
        let line = "launcher: opening usable 422 ms from the chord, its longest stall 198 ms";
        assert_eq!(usable_of(line), Some(422.0));
        assert_eq!(
            usable_of("launcher: opening presented 261 ms from the chord"),
            None
        );
    }

    #[test]
    fn an_opening_takes_the_usable_line_logged_just_after_it() {
        let usable = Usable::new(vec![
            (AT - 60_000, 300.0),
            (AT + 450, 422.0),
            (AT + 90_000, 500.0),
        ]);
        assert_eq!(usable.near(AT), Some(422.0));
        assert_eq!(
            usable.near(AT + 30_000),
            None,
            "no line within its time is none"
        );
    }

    #[test]
    fn his_usual_is_the_median_of_his_picks_of_that_kind() {
        let usual = usual_of("program:slack", &[1000, 9000, 2000]);
        assert_eq!(usual.ms("program:slack"), 2000.0);
        assert_eq!(
            usual_of("program:slack", &[1000, 9000]).ms("program:slack"),
            SPEC_MS
        );
        assert_eq!(usual.ms("capture:window"), SPEC_MS);
    }

    #[test]
    fn his_usual_comes_from_the_picks_he_made_without_erasing() {
        let struggled = |ms| Trial {
            keys: Keys {
                letters: 9,
                erased: 6,
                ..Keys::default()
            },
            ..pick(AT - 86_400_000, "verb:person", ms)
        };
        let clean = |ms| pick(AT - 86_400_000, "verb:person", ms);
        let trials = [
            clean(9000),
            clean(10_000),
            clean(11_000),
            struggled(40_000),
            struggled(50_000),
            struggled(60_000),
        ];
        assert_eq!(
            Usual::of(&trials).ms("verb:person"),
            10_000.0,
            "a kind he often struggles with can't set its own bar"
        );
        assert_eq!(
            Usual::of(&trials[2..]).ms("verb:person"),
            50_000.0,
            "with too few clean picks, every pick makes his usual"
        );
    }

    #[test]
    fn a_quick_pick_with_nothing_slow_loses_nothing() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let quick = pick(AT, "program:slack", 1500);
        assert_eq!(lost(&quick, Some(120.0), &usual).total(), 0.0);
        assert!(
            painful(&[quick], &Usable::new(vec![]), &usual).is_empty(),
            "nothing is named"
        );
    }

    #[test]
    fn a_slow_opening_loses_what_it_took_past_usable() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let slow = pick(AT, "program:slack", 2000);
        let it = lost(&slow, Some(1400.0), &usual);
        assert_eq!(it.opening, 1000.0);
        let named = painful(&[slow], &Usable::new(vec![(AT + 1400, 1400.0)]), &usual);
        assert_eq!(named.len(), 1, "a second lost is named");
        assert_eq!((named[0].slowed, named[0].part), ("waiting", "opening"));
        let Signs::Launcher(signs) = &named[0].signs else {
            panic!("a launcher moment carries the launcher's signs");
        };
        assert_eq!(signs.usable_ms, 1400);
    }

    #[test]
    fn a_pick_past_his_usual_loses_the_difference_less_its_waits() {
        let usual = usual_of("program:slack", &[4000, 4000, 4000]);
        let hunted = pick(AT, "program:slack", 20_000);
        let it = lost(&hunted, Some(1400.0), &usual);
        assert_eq!(
            it.hunting, 15_000.0,
            "20 s against 4 s, less the 1 s waited"
        );
        let named = painful(&[hunted], &Usable::new(vec![(AT + 1400, 1400.0)]), &usual);
        assert_eq!((named[0].slowed, named[0].part), ("hunting", "finding"));
        assert_eq!((named[0].seconds, named[0].usual_seconds), (20.0, 4.0));
    }

    #[test]
    fn finding_a_pick_loses_two_minutes_at_most() {
        let usual = usual_of("on:look", &[4000, 4000, 4000]);
        let long = pick(AT, "on:look", 212_000);
        assert_eq!(
            lost(&long, None, &usual).hunting,
            HUNTING_MOST_MS,
            "one opening can't outweigh a day's struggles"
        );
        let settled = Trial {
            first_ms: 9000,
            ..long
        };
        assert_eq!(
            lost(&settled, None, &usual).hunting,
            5000.0,
            "found at the first"
        );
    }

    #[test]
    fn a_pick_read_his_way_to_without_typing_is_reading_not_hunting() {
        let usual = usual_of("on:look", &[4000, 4000, 4000]);
        let read = Trial {
            keys: Keys {
                arrows: 15,
                returns: 3,
                ..Keys::default()
            },
            ..pick(AT, "on:look", 58_000)
        };
        assert_eq!(lost(&read, None, &usual).hunting, 0.0);
    }

    #[test]
    fn an_abandoned_search_loses_all_its_time_up_to_two_minutes() {
        let usual = Usual::of(&[]);
        assert_eq!(lost(&miss(AT, 9000), None, &usual).gave_up, 9000.0);
        assert_eq!(
            lost(&miss(AT, 600_000), None, &usual).gave_up,
            GAVE_UP_MOST_MS
        );
        let named = painful(&[miss(AT, 9000)], &Usable::new(vec![]), &usual);
        assert_eq!(named[0].slowed, "gave up");
        assert_eq!(named[0].trying, "looked for something");
    }

    #[test]
    fn a_search_he_cleared_and_then_read_his_way_through_is_reading() {
        let usual = Usual::of(&[]);
        let browsed = Trial {
            keys: Keys {
                letters: 2,
                erased: 2,
                arrows: 64,
                returns: 4,
                ..Keys::default()
            },
            ..miss(AT, 75_000)
        };
        assert_eq!(
            lost(&browsed, None, &usual).gave_up,
            0.0,
            "he cleared the box and read the lists, as at 13:36 on 12 Nov"
        );
        let named = painful(&[browsed], &Usable::new(vec![]), &usual);
        assert!(named.is_empty(), "reading isn't named: {named:?}");
    }

    #[test]
    fn a_glance_pains_only_when_the_launcher_was_slow() {
        let usual = Usual::of(&[]);
        let glance = Trial {
            at: AT,
            open: 20_000,
            ..Trial::default()
        };
        assert_eq!(lost(&glance, Some(300.0), &usual).total(), 0.0);
        assert_eq!(lost(&glance, Some(2400.0), &usual).total(), 2000.0);
    }

    #[test]
    fn a_miss_then_a_pick_straight_after_is_one_interaction_tried_again() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let day = [
            miss(AT, 9000),
            pick(AT + 9000 + 5000, "program:slack", 2000),
        ];
        let named = painful(&day, &Usable::new(vec![]), &usual);
        assert_eq!(named.len(), 1, "both openings are one go at it");
        assert_eq!(named[0].openings, 2);
        assert_eq!(named[0].slowed, "tried again");
        assert_eq!(named[0].trying, "program:slack");
        assert_eq!(named[0].lost_seconds, 9.0);
        assert_eq!(named[0].seconds, 16.0);
    }

    #[test]
    fn the_same_pick_again_at_once_counts_the_first_as_lost() {
        let usual = usual_of("verb:agents", &[2000, 2000, 2000]);
        let day = [
            pick(AT, "verb:agents", 2000),
            pick(AT + 4000, "verb:agents", 2000),
        ];
        let named = painful(&day, &Usable::new(vec![]), &usual);
        assert_eq!(named[0].openings, 2);
        assert_eq!(named[0].slowed, "tried again");
        assert_eq!(named[0].lost_seconds, 2.0);
    }

    #[test]
    fn working_down_a_list_one_row_at_a_time_is_not_trying_again() {
        let usual = usual_of("on:look", &[2000, 2000, 2000]);
        let day = [
            pick(AT, "on:look:546a", 2000),
            pick(AT + 4000, "on:look:686d", 2000),
        ];
        let named = painful(&day, &Usable::new(vec![]), &usual);
        assert!(
            named.is_empty(),
            "two different rows, each at his pace: {named:?}"
        );
    }

    #[test]
    fn openings_apart_are_apart() {
        let usual = Usual::of(&[]);
        let day = [
            miss(AT, 9000),
            miss(AT + 9000 + SEARCHED_AGAIN_MS + 1, 4000),
        ];
        assert_eq!(painful(&day, &Usable::new(vec![]), &usual).len(), 2);
    }

    #[test]
    fn a_search_a_minute_after_one_that_failed_is_a_second_go() {
        let usual = Usual::of(&[]);
        let day = [miss(AT, 47_000), miss(AT + 47_000 + 55_000, 38_000)];
        let named = painful(&day, &Usable::new(vec![]), &usual);
        assert_eq!(named.len(), 1, "a failed search, then another 55 s on");
        assert_eq!(named[0].openings, 2);
        assert_eq!(named[0].slowed, "tried again");
    }

    #[test]
    fn a_glance_after_a_failed_search_is_not_a_second_go() {
        let usual = Usual::of(&[]);
        let glance = Trial {
            at: AT + 9000 + 10_000,
            open: 3000,
            ..Trial::default()
        };
        let day = [miss(AT, 9000), glance];
        let named = painful(&day, &Usable::new(vec![]), &usual);
        assert_eq!(named.len(), 1, "the glance loses nothing: {named:?}");
        assert_eq!(
            named[0].openings, 1,
            "opening the look list isn't searching"
        );
    }

    #[test]
    fn the_same_row_again_after_half_a_minute_is_apart() {
        let usual = usual_of("verb:agents", &[2000, 2000, 2000]);
        let day = [
            pick(AT, "verb:agents", 2000),
            pick(AT + 2000 + AGAIN_MS + 1, "verb:agents", 2000),
        ];
        let named = painful(&day, &Usable::new(vec![]), &usual);
        assert!(named.is_empty(), "two picks at his pace, apart: {named:?}");
    }

    #[test]
    fn a_slow_key_s_wait_splits_between_its_search_and_its_drawing() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let trial = Trial {
            timed: Some(Timed {
                felt: vec![Felt {
                    searched: 150.0,
                    drawn: 250.0,
                    ..Felt::default()
                }],
            }),
            frames: Some(Frames {
                drawn: 100,
                late: 2,
                longest: 300.0,
            }),
            ..pick(AT, "program:slack", 1000)
        };
        let it = lost(&trial, None, &usual);
        assert_eq!(it.search, 120.0, "three fifths of the 200 ms past 50");
        assert_eq!(
            it.drawing,
            80.0 + 200.0,
            "the rest, and the stall past 100 ms"
        );
    }

    fn keyed(searched: f64, drawn: f64, heard: f64) -> Trial {
        Trial {
            timed: Some(Timed {
                felt: vec![Felt {
                    searched,
                    drawn,
                    heard,
                    pressed: None,
                }],
            }),
            ..pick(AT, "program:slack", 1000)
        }
    }

    /// An opening whose felt keys were each pressed at a time from its
    /// start, as `(pressed, drawn, heard)`, each searching 2 ms.
    fn pressed_at(keys: &[(f64, f64, f64)]) -> Trial {
        Trial {
            timed: Some(Timed {
                felt: keys
                    .iter()
                    .map(|&(pressed, drawn, heard)| Felt {
                        searched: 2.0,
                        drawn,
                        heard,
                        pressed: Some(pressed),
                    })
                    .collect(),
            }),
            ..pick(AT, "program:slack", 1000)
        }
    }

    #[test]
    fn a_key_pressed_before_usable_waits_on_the_opening_alone() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let arrow = pressed_at(&[(200.0, 720.0, 700.0)]);
        let it = lost(&arrow, Some(900.0), &usual);
        assert_eq!(
            (it.opening, it.hearing, it.search, it.drawing),
            (500.0, 0.0, 0.0, 0.0),
            "an arrow pressed 200 ms in, heard as the opening was usable at 900 and framed at \
             920, waited on the opening, which charges its 500 ms past 400 once: {it:?}"
        );
    }

    #[test]
    fn keys_queued_behind_one_stall_charge_it_once() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let typed = pressed_at(&[
            (100.0, 820.0, 800.0),
            (150.0, 770.0, 750.0),
            (200.0, 720.0, 700.0),
        ]);
        let it = lost(&typed, None, &usual);
        assert_eq!(
            it.hearing, 770.0,
            "three keys pressed at 100, 150 and 200 and all heard at 900 waited 770 ms past \
             the first's bar together, not 2160 ms between them: {it:?}"
        );
    }

    #[test]
    fn a_key_pressed_after_usable_and_heard_late_charges_its_late_part() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let late = lost(&pressed_at(&[(1000.0, 400.0, 300.0)]), Some(500.0), &usual);
        assert_eq!(
            late.hearing, 300.0,
            "a key pressed 1000 ms in, after usable at 500, and heard 300 ms late waited \
             that long to be heard: {late:?}"
        );
        let over = lost(&pressed_at(&[(1000.0, 95.0, 87.0)]), Some(500.0), &usual);
        assert_eq!(
            over.hearing, 45.0,
            "a key heard 87 ms late and framed at 95 charges hearing only to its 45 ms \
             past 50: {over:?}"
        );
    }

    #[test]
    fn a_key_with_no_press_time_keeps_its_own_hearing() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let mut trial = pressed_at(&[(200.0, 720.0, 700.0), (-1.0, 720.0, 700.0)]);
        if let Some(timed) = trial.timed.as_mut() {
            let unsaid = Felt {
                pressed: None,
                ..timed.felt[1].clone()
            };
            timed.felt.push(unsaid);
        }
        let it = lost(&trial, Some(900.0), &usual);
        assert_eq!(
            (it.opening, it.hearing),
            (500.0, 670.0 + 670.0),
            "a key written with no press and one kept before presses were said each charge \
             their 670 ms past 50 to hearing, as before, beside the stamped key's none: {it:?}"
        );
    }

    #[test]
    fn a_key_heard_late_loses_its_hearing_before_its_search_and_drawing() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let it = lost(&keyed(100.0, 250.0, 50.0), None, &usual);
        assert_eq!(
            (it.hearing, it.search, it.drawing),
            (50.0, 75.0, 75.0),
            "50 of the 200 ms past 50 heard late, the rest split by the 100 ms searched \
             of the 200 after it was heard"
        );
        let named = painful(&[keyed(2.0, 1500.0, 1200.0)], &Usable::new(vec![]), &usual);
        assert_eq!(
            (named[0].slowed, named[0].part),
            ("waiting", "hearing"),
            "a key heard more than a second late was slowed by its hearing: {named:?}"
        );
    }

    #[test]
    fn a_key_heard_later_than_it_was_over_loses_only_its_hearing() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let it = lost(&keyed(2.0, 45.0, 37.0), None, &usual);
        assert_eq!(
            it.total(),
            0.0,
            "45 ms, 37 of them heard late, is within the 50 ms bar"
        );
        let it = lost(&keyed(2.0, 95.0, 87.0), None, &usual);
        assert_eq!(
            (it.hearing, it.search, it.drawing),
            (45.0, 0.0, 0.0),
            "all 45 ms past 50 of a key heard 87 ms late were its hearing, none its drawing"
        );
    }

    #[test]
    fn a_key_kept_before_hearing_was_said_splits_as_before() {
        let usual = usual_of("program:slack", &[2000, 2000, 2000]);
        let trials = crate::trial::read(r#"{"timed":{"felt":[{"searched":150,"drawn":250}]}}"#);
        let it = lost(&trials[0], None, &usual);
        assert_eq!(
            (it.hearing, it.search, it.drawing),
            (0.0, 120.0, 80.0),
            "a trial file with no heard reads it as heard on time"
        );
    }

    #[test]
    fn the_worst_come_first_and_no_more_than_are_kept() {
        let usual = Usual::of(&[]);
        let day: Vec<Trial> = (0..i64::try_from(KEPT).expect("KEPT is small") + 3)
            .map(|n| miss(AT + n * 200_000, 2000 + n * 1000))
            .collect();
        let every = painful(&day, &Usable::new(vec![]), &usual);
        assert_eq!(
            every.len(),
            day.len(),
            "every opening that lost him a second is counted"
        );
        let named = ranked(every);
        assert_eq!(named.len(), KEPT);
        assert_eq!(named[0].rank, 1);
        assert_eq!(
            named[0].lost_seconds,
            2.0 + f64::from(u32::try_from(KEPT).expect("KEPT is small") + 2)
        );
        assert!(
            named
                .windows(2)
                .all(|w| w[0].lost_seconds >= w[1].lost_seconds),
            "worst first"
        );
    }
}
