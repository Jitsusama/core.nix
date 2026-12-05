//! What the hour measures, each against its target, read from text the
//! machine already keeps, so every rule here is tested without a machine.
//! Every target is a most: lower is better for each of them.
//!
//! Long because the rules every measure shares (which leads the hour,
//! which is held by a miss, how the asks list is read) sit with their
//! cases, as do the measures too small for a file of their own, and
//! splitting them would part each rule from its tests.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use serde_json::Value;

pub(crate) use owner::first_owner;
pub(crate) use promised::promised;

use crate::card::one_line;
use crate::tracking::{self, Tracking};

pub mod apps;
pub mod at_risk;
mod balanced;
mod broken;
mod card;
mod carried;
pub mod causes;
mod cells;
pub mod cited;
pub mod holds;
pub mod load;
pub mod locked;
mod misses;
mod owner;
mod pains;
pub mod parked;
pub mod promised;
pub mod queues;
mod reports;
pub mod rounds;
pub mod ruled;
pub mod site;
#[cfg(test)]
mod slipped;
mod slips;
pub mod spent;
pub mod told_late;
#[cfg(test)]
mod tracked;
pub mod unbilled;
pub mod unproven;
pub mod unresolved;
pub mod way_out;
pub mod wear;
pub mod wifi;

pub use balanced::balanced;
pub use broken::{Main, broken, failed_in};
pub use card::{
    CoreHold, HELD_BY_A_HOLD, Hold, LIFTED_FOR, card_if_fresh, card_median, commit_to_merge,
    hold_file_unread, hold_unread, merge_to_on,
};
pub use carried::{carried, world_here};
#[cfg(test)]
pub use cells::cells;
pub use cells::{Quest, cells_since, handed_on, mapped, mid_resume, quest, resuming};
pub(super) use cells::{UNTAKEN, parent_of_childless};
pub use locked::read as unlocked;
pub use misses::{
    BLIND, FINDINGS, HELD, Lives, SAID_FIXED, SAID_NONE, UNREAD, UNRUN, UNSEEN, UNTESTED,
    checked_beside, findings, forget_unfixed, held, held_for_good, held_unseen, hosts_resumed,
    hosts_started, ledger, live, said, said_fixed, said_none, spared, untested,
};
pub use pains::{keeper, pains, summary};
pub use parked::parked;
pub use reports::{REPORTS_SINCE, Report, report, unasked};
pub use slips::{SLIPS, slips};
pub use told_late::told_late;

const DAY: i64 = 86_400;

/// What a measure is about, in the order the drag is chosen from: how
/// his apps answer under load comes first, as Joel ranked it on 19
/// November, then a miss he found himself, then a date missed, then what
/// broke, then how fast things shipped, then how the cells doing it
/// stand, then how clean the code is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Apps,
    Miss,
    Slip,
    Functional,
    Ship,
    Cells,
    Clean,
    /// The queues the work waits in, which never lead the drag: the worst
    /// is asked apart, once a day (owing.rs).
    Queues,
    /// Joel's pains, last: the hearer routes each to its owner itself.
    Pains,
}

impl Class {
    /// The class as the card and the ledger name it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Apps => "his apps under load",
            Self::Miss => "his misses",
            Self::Slip => "slips",
            Self::Functional => "functional quality",
            Self::Ship => "ship",
            Self::Cells => "cell health",
            Self::Clean => "clean zones",
            Self::Queues => "queues",
            Self::Pains => "his pains",
        }
    }
}

/// One measure, its figure and target, and who owns moving it.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    /// What it's known by from one hour to the next.
    pub key: String,
    pub class: Class,
    /// What it measures, in a few plain words.
    pub says: String,
    pub now: f64,
    /// The most it may be, or none where no target is set yet, which the
    /// card shows as unjudged rather than in.
    pub target: Option<f64>,
    /// The mesh address that moves it.
    pub owner: String,
    /// The lines behind the figure, such as each open miss.
    pub behind: Vec<String>,
}

impl Measure {
    /// A measure that read nothing, unjudged and counting none, its
    /// `says` saying why.
    #[must_use]
    pub fn unjudged(key: &str, class: Class, says: String, owner: &str) -> Self {
        Self {
            key: key.to_owned(),
            class,
            says,
            now: 0.0,
            target: None,
            owner: owner.to_owned(),
            behind: Vec::new(),
        }
    }

    /// How far past its target it is, as a share of the target, a target
    /// of nought counting as one; none when it's in or unjudged.
    #[must_use]
    pub fn past(&self) -> Option<f64> {
        let target = self.target?;
        (self.now > target).then(|| (self.now - target) / target.max(1.0))
    }
}

/// `measure`, read from nothing since what it reads couldn't be read,
/// unjudged and saying `why`, so a file lost or torn isn't counted as
/// none past its target and closed as fixed.
#[must_use]
pub fn unread(mut measure: Measure, why: &str) -> Measure {
    measure.target = None;
    measure.says = format!("{} (unread: {why})", measure.says);
    measure
}

/// The measure to move this hour: the first class with one past its
/// target, and within it the one furthest past. A merge's rounds past five
/// can't move, so they are filed to its owner apart and never lead; nor
/// can a date already told late, which stays on the card for its day and
/// is filed to each owner apart, but never leads, since asking its owner
/// to steer it each hour moves nothing; nor do the queues, whose worst is
/// asked apart once a day, nor a cause found again and again, each class
/// of which is filed with its own owner apart; nor his asks unproven, each
/// asked of its own cell apart, so a week's backlog of them can't hold
/// every later class's drag unfiled. A claim of Joel's rule with nothing
/// behind it is asked of its sender apart, and never leads: only its
/// sender's answer, its sender replacing it, or its day passing, moves it.
/// Nor does the loop's own count of red lines, which only sums the others:
/// leading, it would hide the line that moves it. Nor does a count of the
/// way the calls go out (the relay, pi's calls and the path), filed to its
/// keeper apart each hour it is past, so it never takes the place of what
/// else drags. Nor does a count the card marks as asked of no one, slipped
/// dates or dates at risk or misses while their asks are off: leading, it
/// would name an owner and ask the orchestrator to steer a line no one is
/// asked of. Nor does a drive worn past its target: the share used only
/// rises, so it stays red on the card until the drive is replaced, months
/// off, and leading each hour it would push out every line a writer can
/// move. The day's writes, which a writer can, still lead.
#[must_use]
pub fn drag(measures: &[Measure]) -> Option<&Measure> {
    worst(measures, 1).into_iter().next()
}

/// How many of the hour's worst red lines are their owners' first work.
pub const FIRST_WORK: usize = 3;

/// The `most` worst measures past their targets, worst first, ranked as
/// the drag is: by class, then by how far past. The first is the drag;
/// the first three are their owners' first work (1JQPPC's report of 26
/// November: the card's top three reds are their owners' first work).
#[must_use]
pub fn worst(measures: &[Measure], most: usize) -> Vec<&Measure> {
    let apart = [rounds::FRUITLESS, told_late::KEY, ruled::KEY];
    let mut past: Vec<(&Measure, f64)> = measures
        .iter()
        .filter(|m| !apart.iter().any(|key| m.key.starts_with(key)))
        .filter(|m| m.key != super::falling::KEY && m.key != causes::KEY)
        .filter(|m| m.key != super::stuck::A_WEEK_KEY && m.key != wear::WORN)
        .filter(|m| m.key != unproven::KEY && !way_out::on_the_way(&m.key))
        .filter(|m| m.class != Class::Queues)
        .filter(|m| !spared::unasked(m))
        .filter_map(|m| m.past().map(|past| (m, past)))
        .collect();
    // Stable, so of two alike the first listed leads, as `min_by` chose.
    past.sort_by(|(a, pa), (b, pb)| a.class.cmp(&b.class).then(pb.total_cmp(pa)));
    past.into_iter().take(most).map(|(m, _)| m).collect()
}

/// The measures read from the mesh's messages under `state_home`: the
/// holds no ask in `asks` dates, over the last two hours, and the claims
/// of Joel's rule with no word of his, judged over the last day from two
/// days read. Each reads the messages itself, since each reads a
/// different span; they're gathered in one call so the hour's gather
/// stays within clippy's hundred.
#[must_use]
pub fn from_mesh(state_home: &std::path::Path, asks: &str, now: i64) -> [Measure; 2] {
    [
        holds::read(state_home, asks, now),
        ruled::read(state_home, now),
    ]
}

fn lines(text: &str) -> impl Iterator<Item = Value> + '_ {
    text.lines()
        .filter_map(|line| serde_json::from_str(line).ok())
}

/// The asks list's lines, each read as its ask, but for a twin beside the
/// ask it copies, as `tracking::untwinned` leaves out.
fn asks(text: &str) -> impl Iterator<Item = Value> {
    tracking::untwinned(lines(text).collect()).into_iter()
}

fn seconds(value: &Value) -> Option<i64> {
    value
        .as_str()?
        .parse::<Timestamp>()
        .ok()
        .map(Timestamp::as_second)
}

/// `n` as a measure's figure, held at `u32::MAX`, which an `f64` holds
/// exactly, so no count needs a cast whose precision lint is put aside
/// (cadence's ask of 29 November on suppressions).
pub(super) fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// How long Joel's asks in the orchestrator's `asks.jsonl` took to put a
/// first piece he can use in front of him, as the median in hours over
/// every ask still open or first reached in the day before `now`. An
/// open ask counts the hours it has waited so far, so one can't hide by
/// staying open. A date moved is a new line for the same ask, known by
/// when it was asked and its words, so each ask counts once. Its first
/// slice is `first` where the orchestrator wrote one, else `landed`. Only
/// asks of the kind `which` count, and only his own are held to a target.
#[must_use]
pub fn to_first_slice(text: &str, now: i64, which: Tracking) -> Measure {
    // Each ask, by when and what was asked: its owner, first reaching, and
    // how its latest line tracks it, since the list re-marks or puts down
    // an ask by writing it again.
    type Ask = (String, Option<i64>, Option<Tracking>);
    let mut by_ask: BTreeMap<(i64, String), Ask> = BTreeMap::new();
    for ask in asks(text) {
        let Some(asked) = seconds(&ask["at"]) else {
            continue;
        };
        let reached = seconds(&ask["first"]).or_else(|| seconds(&ask["landed"]));
        let words = ask["words"].as_str().unwrap_or_default().to_owned();
        let owner = first_owner(ask["owner"].as_str().unwrap_or_default());
        let entry = by_ask.entry((asked, words)).or_insert((owner, None, None));
        entry.1 = match (entry.1, reached) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        entry.2 = tracking::of(&ask);
    }
    let counted: Vec<(i64, &str, &str, bool)> = by_ask
        .iter()
        .filter(|(_, (.., latest))| *latest == Some(which))
        .filter(|((asked, _), (_, reached, _))| {
            *asked <= now && reached.is_none_or(|reached| reached > now - DAY)
        })
        .map(|((asked, words), (owner, reached, _))| {
            let until = reached.map_or(now, |reached| reached.min(now));
            (
                until - asked,
                words.as_str(),
                owner.as_str(),
                reached.is_none(),
            )
        })
        .collect();
    let mut hours: Vec<f64> = counted
        .iter()
        .map(|(waited, ..)| hours_of(*waited))
        .collect();
    hours.sort_by(f64::total_cmp);
    let mut open: Vec<&(i64, &str, &str, bool)> =
        counted.iter().filter(|(.., open)| *open).collect();
    open.sort_by_key(|(waited, ..)| std::cmp::Reverse(*waited));
    let his = which == Tracking::His;
    Measure {
        key: which.key("ask-to-first-slice"),
        class: Class::Ship,
        says: if his {
            "median hours from his ask to a first piece he can use"
        } else {
            "median hours from an ask the list set itself to its first piece"
        }
        .to_owned(),
        now: median(&hours),
        target: his.then_some(4.0),
        owner: ASKS.to_owned(),
        behind: open
            .iter()
            .take(3)
            .map(|(waited, words, owner, _)| {
                format!(
                    "{} · {owner}, open {:.0} h",
                    short(words),
                    hours_of(*waited)
                )
            })
            .collect(),
    }
}

/// Who keeps the asks ledger, and so steers how fast asks reach him.
pub const ASKS: &str = "WCJQSG";

#[expect(clippy::cast_precision_loss, reason = "seconds stay far below 2^52")]
fn hours_of(seconds: i64) -> f64 {
    seconds as f64 / 3600.0
}

/// The middle of figures already sorted, the mean of the two middle ones
/// when there's an even count, and nought when there are none.
fn median(sorted: &[f64]) -> f64 {
    match sorted.len() {
        0 => 0.0,
        n if n % 2 == 1 => sorted[n / 2],
        n => f64::midpoint(sorted[n / 2 - 1], sorted[n / 2]),
    }
}

/// How many words [`short`] and [`short_from`] give.
const SHORT: usize = 9;

/// The first few words of an ask, enough to know it by.
fn short(words: &str) -> String {
    short_from(words, 0)
}

/// A few words of `words`, enough to know them by, from its word `from`,
/// or from nearer its start when fewer than [`SHORT`] words follow that,
/// so a window opened near the end still gives as many as it can. Three
/// dots stand for the words left out on either side.
fn short_from(words: &str, from: usize) -> String {
    let all: Vec<&str> = words.split_whitespace().collect();
    let from = from.min(all.len().saturating_sub(SHORT));
    let mut said: Vec<&str> = Vec::new();
    if from > 0 {
        said.push("...");
    }
    said.extend(all.iter().skip(from).take(SHORT));
    if all.len() > from + SHORT {
        said.push("...");
    }
    said.join(" ")
}

/// Said of the quarantine's measure when main's list didn't read.
pub const QUARANTINE_UNREAD: &str = " (main's quarantine list unread)";

/// The quarantined tests in the merge net's list with no owner or no date
/// to come back by, each of which counts as a slip. A list that didn't
/// read, none given, is judged against no target, as an unread ledger is,
/// rather than read as holding none and meeting it.
#[must_use]
pub fn undated(quarantine: Option<&str>, today: &str, owner: &str) -> Measure {
    let list: Vec<Value> = quarantine
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or_default();
    // An ISO date compares as its text, so one before today is past.
    let undated: Vec<&Value> = list
        .iter()
        .filter(|q| q["owner_pr"].is_null() || q["due"].as_str().is_none_or(|due| due < today))
        .collect();
    let tests: BTreeSet<String> = undated
        .iter()
        .map(|q| q["test"].as_str().unwrap_or_default().to_owned())
        .collect();
    let all = list.len();
    Measure {
        key: "quarantine-undated".to_owned(),
        class: Class::Slip,
        says: format!(
            "quarantined tests with no owner, or no date to come back or past it, of {all}{}",
            if quarantine.is_some() {
                ""
            } else {
                QUARANTINE_UNREAD
            }
        ),
        now: count(undated.len()),
        target: quarantine.map(|_| 0.0),
        owner: owner.to_owned(),
        behind: tests.into_iter().collect(),
    }
}

/// The merges the net reverted, or quarantined a test for when the revert
/// wouldn't apply, in the day before `now`, from cadence's `reverted.json`,
/// which keeps when each owner was told, by `ended-in:merge`.
#[must_use]
pub fn reverts(text: &str, now: i64, owner: &str) -> Measure {
    let kept: Value = serde_json::from_str(text).unwrap_or_default();
    let recent: Vec<String> = kept["reverts"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, at)| at.as_i64().is_some_and(|at| at > now - DAY && at <= now))
        .filter_map(|(key, _)| key.split(':').nth(1).map(|undone| format!("#{undone}")))
        .collect();
    Measure {
        key: "reverts".to_owned(),
        class: Class::Functional,
        says: "merges the net reverted or quarantined a test for, in the last day".to_owned(),
        now: count(recent.len()),
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: recent,
    }
}

/// The machines over their room while another of their realm has room,
/// from each realm's `mycelium machines` answer (`elsewhere.rs`): work
/// that could go elsewhere waits on the one machine instead.
#[must_use]
pub fn crowded(answers: &[String], owner: &str) -> Measure {
    let read: Vec<_> = answers
        .iter()
        .filter_map(|answer| crate::elsewhere::crowded(answer))
        .collect();
    // An hour no node named its machines in judged nothing, and a quiet 0
    // would read as met: that hid the builders' line for an hour on 16
    // November.
    if read.is_empty() {
        return Measure {
            key: "crowded".to_owned(),
            class: Class::Ship,
            says: "machines over their room while another has room \
                   (no realm's node named its machines)"
                .to_owned(),
            now: 0.0,
            target: None,
            owner: owner.to_owned(),
            behind: Vec::new(),
        };
    }
    let crowded: Vec<String> = read
        .into_iter()
        .flatten()
        .map(|m| {
            format!(
                "{} is over its room ({}) while {} has room",
                m.machine,
                m.over.join(", "),
                m.roomy.join(", ")
            )
        })
        .collect();
    Measure {
        key: "crowded".to_owned(),
        class: Class::Ship,
        says: "machines over their room while another has room".to_owned(),
        now: count(crowded.len()),
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: crowded,
    }
}

/// How many first-parent merges `log`, as `%H %ct %s` lines, holds from the hour before `now`.
#[must_use]
pub fn landed(log: &str, now: i64) -> usize {
    log.lines()
        .filter_map(|line| line.split(' ').nth(1)?.parse::<i64>().ok())
        .filter(|at| *at > now - 3600 && *at <= now)
        .count()
}

/// The code-health measures its hourly read writes, each with its
/// target, or none where no target is set yet; one naming no owner falls
/// to `HEALTH`, code-health's own. Where it says which owner
/// each gained file is, by folder, the files behind it are said with
/// theirs, so a drag reaches who owns the code rather than code-health.
#[must_use]
pub fn clean(text: &str) -> Vec<Measure> {
    // Code-health's owner since Y9XISP ended, as the machine's routes say.
    const HEALTH: &str = "CGFUHT";
    let read: Value = serde_json::from_str(text).unwrap_or_default();
    read["measures"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let repo = m["repo"].as_str()?;
            let measure = m["measure"].as_str()?;
            Some(Measure {
                key: format!("clean:{repo}:{measure}"),
                class: Class::Clean,
                says: format!("{measure} in {repo}"),
                now: m["now"].as_f64()?,
                target: m["target"].as_f64(),
                owner: m["owner"].as_str().unwrap_or(HEALTH).to_owned(),
                // With nothing gained, code-health gives no one anything, so the
                // measure's own files are said, for its own owner.
                behind: m["by_owner"]
                    .as_object()
                    .filter(|o| !o.is_empty())
                    .map_or_else(
                        || strings(&m["files"]).take(3).map(str::to_owned).collect(),
                        |owners| {
                            owners
                                .iter()
                                .flat_map(|(owner, files)| {
                                    strings(files)
                                        .take(3)
                                        .map(move |f| format!("{f} · {owner}"))
                                })
                                .collect()
                        },
                    ),
            })
        })
        .collect()
}

/// The most of a note told, in characters, so one long note can't grow
/// every card it's told on.
const NOTE_MOST: usize = 300;

/// Each measure code-health read this hour, by what the card calls it
/// ("suppressions in core"), with the note its machine gave it, saying why
/// its target is what it is, such as one held where the count stands
/// rather than lowered, or none. Each note is one line, so nothing in it
/// reads as the card's own, and cut at [`NOTE_MOST`]. A measure not read
/// this hour, as one with nothing merged or of a repository left out, isn't
/// here at all, so it's no note taken away; and nothing is when
/// code-health's hour can't be read.
#[must_use]
pub fn notes(text: &str) -> Option<BTreeMap<String, Option<String>>> {
    let read: Value = serde_json::from_str(text).ok()?;
    Some(
        read["measures"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| {
                let note = m["note"].as_str().map(|note| {
                    let note = one_line(note);
                    let cut = note.chars().count() > NOTE_MOST;
                    let note: String = note.chars().take(NOTE_MOST).collect();
                    if cut {
                        format!("{note} (cut short)")
                    } else {
                        note
                    }
                });
                Some((
                    format!("{} in {}", m["measure"].as_str()?, m["repo"].as_str()?),
                    note,
                ))
            })
            .collect(),
    )
}

/// The strings in a JSON list, none where it isn't one.
fn strings(list: &Value) -> impl Iterator<Item = &str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// The measure under `key` among those a source gave, for its tests to
/// read one by one.
#[cfg(test)]
fn by_key<'a>(measures: &'a [Measure], key: &str) -> &'a Measure {
    measures
        .iter()
        .find(|m| m.key == key)
        .unwrap_or_else(|| panic!("no {key}"))
}

#[cfg(test)]
mod tests {
    use super::card::{CARD_FRESH_FOR, card_median};
    use super::*;

    const NOW: i64 = 1_794_700_000;

    fn open_ask() -> Value {
        serde_json::json!({"id": "0a1b2c3d", "at": super::slipped::at(NOW - 3 * 3600),
            "words": "fold", "owner": "F"})
    }

    #[test]
    fn a_long_note_is_cut_short_and_says_so() {
        let long = "held ".repeat(100);
        let text = serde_json::json!({"measures": [
            {"repo": "core", "measure": "suppressions", "note": long},
            {"repo": "core", "measure": "lints-off", "note": "held"}]})
        .to_string();
        let notes = notes(&text).expect("code-health's hour read");
        let cut = notes["suppressions in core"].as_deref().unwrap_or_default();
        assert!(
            cut.chars().count() == NOTE_MOST + " (cut short)".len()
                && cut.ends_with(" (cut short)")
                && notes["lints-off in core"].as_deref() == Some("held"),
            "a long note wasn't cut short, or a short one was: {notes:?}"
        );
    }

    #[test]
    fn a_twin_folded_into_an_ask_doesnt_take_its_wait_off_the_median() {
        use super::slipped::{list, twin};
        let open = open_ask();
        let waited = to_first_slice(
            &list(&[open.clone(), twin(&open, NOW - 60)]),
            NOW,
            Tracking::His,
        );
        assert!(
            (waited.now - 3.0).abs() < 0.01,
            "a twin closing an open ask took its wait off the median: {waited:?}"
        );
    }

    #[test]
    fn a_twin_folded_into_a_parked_ask_doesnt_unpark_it() {
        use super::slipped::{list, twin};
        let mut ruled = open_ask();
        ruled["parked"] = "a ruling".into();
        let held = parked(
            &list(&[ruled.clone(), twin(&ruled, NOW - 60)]),
            Tracking::His,
        );
        assert!(
            (held.now - 1.0).abs() < 0.01,
            "a twin closing a parked ask took it off the parked: {held:?}"
        );
    }

    #[test]
    fn a_machine_crowded_beside_one_with_room_is_past_its_target() {
        let answer = r#"{"Ok":{"Machines":[
            {"name":"laptop","room":{"over":["memory","cpu"],"takes":{"builds":0}}},
            {"name":"mac","room":{"over":[],"takes":{"builds":10,"vm_tests":6}}}
        ]}}"#;
        let m = crowded(&[answer.to_owned()], "OWNER");
        assert_eq!(
            (m.now, m.target, m.behind),
            (
                1.0,
                Some(0.0),
                vec!["laptop is over its room (memory, cpu) while mac has room".to_owned()]
            ),
            "a machine over its room beside one with room wasn't counted and named"
        );
    }

    #[test]
    fn an_hour_no_node_named_its_machines_in_is_unjudged_and_says_so() {
        let builders_only = r#"{"Ok":{"Builders":[{"name":"lent"}]}}"#;
        let m = crowded(&[builders_only.to_owned(), "not json".to_owned()], "OWNER");
        assert_eq!(
            (
                m.target,
                m.says.contains("no realm's node named its machines")
            ),
            (None, true),
            "an hour with no machines read passed as none crowded: {} at {:?}",
            m.says,
            m.target
        );
    }

    fn at(seconds: i64) -> String {
        Timestamp::from_second(seconds)
            .map(|t| t.to_string())
            .unwrap_or_default()
    }

    fn measure(key: &str, class: Class, now: f64, target: Option<f64>) -> Measure {
        Measure {
            key: key.to_owned(),
            class,
            says: key.to_owned(),
            now,
            target,
            owner: "OWNER".to_owned(),
            behind: Vec::new(),
        }
    }

    #[test]
    fn the_three_worst_rank_as_the_drag_does_and_the_first_is_the_drag() {
        let measures = [
            measure("ship", Class::Ship, 90.0, Some(18.0)),
            measure("near", Class::Ship, 19.0, Some(18.0)),
            measure(
                super::super::stuck::A_WEEK_KEY,
                Class::Functional,
                9.0,
                Some(5.0),
            ),
            measure("misses", Class::Miss, 1.0, Some(0.0)),
            measure("in", Class::Functional, 1.0, Some(4.0)),
            measure("broken", Class::Functional, 4.0, Some(0.0)),
            measure("tie", Class::Functional, 4.0, Some(0.0)),
        ];
        let keys = |most| -> Vec<&str> {
            worst(&measures, most)
                .into_iter()
                .map(|m| m.key.as_str())
                .collect()
        };
        assert_eq!(
            keys(FIRST_WORK),
            ["misses", "broken", "tie"],
            "the three worst weren't ranked by class then by how far past, the first listed of \
             two alike first; or the count of those out a week ranked among them"
        );
        assert_eq!(
            keys(9),
            ["misses", "broken", "tie", "ship", "near"],
            "one in its target was ranked, or one past was left out"
        );
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("misses"),
            "the drag isn't the worst"
        );
    }

    #[test]
    fn an_open_miss_of_joels_outranks_everything_past_its_target() {
        let measures = [
            measure("ship", Class::Ship, 90.0, Some(18.0)),
            measure("misses", Class::Miss, 1.0, Some(0.0)),
            measure("broken", Class::Functional, 4.0, Some(0.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("misses"),
            "a miss comes first"
        );
    }

    #[test]
    fn within_a_class_the_drag_is_the_one_furthest_past_and_unjudged_ones_never_are() {
        let measures = [
            measure("near", Class::Clean, 11.0, Some(10.0)),
            measure("far", Class::Clean, 30.0, Some(10.0)),
            measure("unjudged", Class::Clean, 900.0, None),
            measure("in", Class::Slip, 0.0, Some(0.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("far"),
            "furthest past wins"
        );
        assert_eq!(
            drag(&measures[2..]),
            None,
            "nothing past its target is no drag"
        );
    }

    #[test]
    fn a_worn_drive_never_leads_and_a_days_writes_past_still_do() {
        let measures = [
            // Further past than the day's writes, so only leaving it out
            // lets them lead.
            measure(wear::WORN, Class::Functional, 200.0, Some(80.0)),
            measure(wear::WRITTEN, Class::Functional, 1.2, Some(0.9)),
            measure("far", Class::Clean, 30.0, Some(10.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some(wear::WRITTEN),
            "a worn drive, which no one can move but by replacing it, led the hour, \
             or the day's writes didn't"
        );
        assert_eq!(
            drag(&[measures[0].clone(), measures[2].clone()]).map(|m| m.key.as_str()),
            Some("far"),
            "a worn drive led the hour"
        );
    }

    #[test]
    fn a_date_told_late_never_leads_however_far_past_it_is() {
        let measures = [
            measure(told_late::KEY, Class::Slip, 3.0, Some(0.0)),
            measure("dates-told-late-derived", Class::Slip, 5.0, Some(0.0)),
            measure("far", Class::Clean, 30.0, Some(10.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("far"),
            "a date told late, which no one can move now, led the hour"
        );
    }

    #[test]
    fn his_asks_unproven_never_lead_so_a_broken_main_is_still_filed() {
        let measures = [
            measure(unproven::KEY, Class::Functional, 300.0, Some(0.0)),
            measure("broken-on-main", Class::Functional, 1.0, Some(0.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("broken-on-main"),
            "his asks unproven, filed apart already, took the drag from a broken main"
        );
    }

    #[test]
    fn the_count_of_red_lines_never_leads_over_the_lines_it_counts() {
        let measures = [
            measure(
                super::super::falling::KEY,
                Class::Functional,
                9.0,
                Some(4.0),
            ),
            measure("far", Class::Clean, 30.0, Some(10.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("far"),
            "the loop's own count of red lines led the hour over a line it counts"
        );
    }

    #[test]
    fn a_count_of_the_way_out_never_leads_however_far_past_it_is() {
        let measures = [
            measure("relay:answered-502", Class::Functional, 704.0, Some(50.0)),
            measure("path:tls:forge.example", Class::Functional, 20.0, Some(1.0)),
            measure("broken", Class::Functional, 4.0, Some(0.0)),
        ];
        assert_eq!(
            drag(&measures).map(|m| m.key.as_str()),
            Some("broken"),
            "the relay, filed apart, took broken main's place as the lead"
        );
    }

    #[test]
    fn an_ask_counts_until_its_first_slice_and_an_open_one_counts_its_age() {
        let ask = |words: &str, asked: i64, first: Option<i64>, landed: Option<i64>| {
            serde_json::json!({
                "at": at(asked), "words": words, "owner": "Y2YBTS (H6EDLC)",
                "expected": at(NOW + 3600), "first": first.map(at),
                "landed": landed.map(at),
            })
            .to_string()
        };
        let text = [
            ask("landed whole", NOW - 2 * 3600, None, Some(NOW - 3600)),
            ask(
                "a slice first",
                NOW - 10 * 3600,
                Some(NOW - 7 * 3600),
                Some(NOW - 60),
            ),
            ask("still open", NOW - 30 * 3600, None, None),
            ask("still open", NOW - 30 * 3600, None, None), // its date moved
            ask("long done", NOW - 3 * DAY, None, Some(NOW - 2 * DAY)),
        ]
        .join("\n");
        let m = to_first_slice(&text, NOW, Tracking::His);
        assert!(
            (m.now - 3.0).abs() < 0.01,
            "the median of 1, 3 and 30 hours, got {}",
            m.now
        );
        assert_eq!(m.target, Some(4.0), "within hours");
        assert_eq!(m.class, Class::Ship, "it's how fast things ship");
        assert_eq!(m.owner, "WCJQSG", "the asks ledger's keeper steers it");
        assert_eq!(
            m.behind,
            ["still open · Y2YBTS, open 30 h"],
            "the oldest open asks, each once"
        );
    }

    #[test]
    fn a_quarantine_without_a_date_to_come_back_counts() {
        let text = r#"[{"test":"a","owner_pr":1,"due":"2026-11-20"},{"test":"b","owner_pr":2},
            {"test":"c","due":"2026-11-20"},{"test":"d","owner_pr":3,"due":"2026-11-13"},
            {"test":"e","owner_pr":4,"due":"2026-11-14"}]"#;
        let m = undated(Some(text), "2026-11-14", "80ECO2");
        assert!(
            (m.now - 3.0).abs() < 0.5,
            "undated, unowned and past, got {}",
            m.now
        );
        assert_eq!(
            m.behind,
            ["b", "c", "d"],
            "named by test; due today isn't past"
        );
        let unread = undated(None, "2026-11-14", "80ECO2");
        assert_eq!(unread.target, None, "an unread list was held to its target");
        assert!(unread.says.ends_with(QUARANTINE_UNREAD), "{}", unread.says);
    }

    #[test]
    fn reverts_count_from_the_last_day_only() {
        let text = format!(
            r#"{{"reverts":{{"4459:4426":{},"4000:3999":{}}}}}"#,
            NOW - 60,
            NOW - 2 * DAY
        );
        let m = reverts(&text, NOW, "80ECO2");
        assert_eq!(m.behind, ["#4426"], "the undone merge, from today");
    }

    #[test]
    fn the_cards_median_and_target_are_read_as_it_prints_them() {
        let card = "Card at 18:05\nMerge to on (target median 18): median 37.9, p90 47.7, max \
                    47.7 min (n 6).\n";
        assert_eq!(
            card_median(card, "Merge to on"),
            Some((37.9, 18.0)),
            "median and target"
        );
        assert_eq!(card_median(card, "Last commit"), None, "a line it lacks");
    }

    #[test]
    fn a_card_the_tick_stopped_drawing_measures_nothing() {
        let card = "Merge to on (target median 18): none.\n  not on yet: #5452 133 min\n";
        assert_eq!(
            card_if_fresh(card.to_owned(), Some(1_000), 1_000 + CARD_FRESH_FOR),
            card,
            "a card three ticks old is still read"
        );
        let stale = card_if_fresh(card.to_owned(), Some(1_000), 1_001 + CARD_FRESH_FOR);
        assert!(
            merge_to_on(&stale, "80ECO2", None, NOW).is_empty(),
            "one older says nothing of merges, rather than its old waits"
        );
        assert!(
            card_if_fresh(card.to_owned(), None, 1_000).is_empty()
                && card_if_fresh(card.to_owned(), Some(1_001), 1_000).is_empty(),
            "nor one with no time drawn, or drawn after now"
        );
    }

    #[test]
    fn with_no_switch_merge_to_on_reads_the_merges_still_waiting() {
        let card = "Card at 21:55\nMerge to on (target median 18): none.\n  not on yet: #4534 2 \
                    min, #4533 14 min, #4518 27 min, #4495 144 min, #4356 145 min\n  \
                    switches: 0, last at none\n";
        let [measure] = merge_to_on(card, "80ECO2", None, NOW)
            .try_into()
            .expect("waits are read, and no hold");
        assert_eq!(
            (measure.now, measure.target),
            (27.0, Some(18.0)),
            "the waits' median, against the card's target"
        );
        assert_eq!(
            measure.behind,
            [
                "#4356 waiting 145 min",
                "#4495 waiting 144 min",
                "#4518 waiting 27 min"
            ],
            "the three longest waits"
        );
        let switched = "Merge to on (target median 18): median 37.9, p90 47.7, max 47.7 min \
                        (n 6).\n  not on yet: #4534 2 min\n";
        let [measure] = merge_to_on(switched, "80ECO2", None, NOW)
            .try_into()
            .expect("a median is read, and no hold");
        assert_eq!(
            (measure.now, measure.target),
            (37.9, Some(18.0)),
            "the card's own median where a switch landed"
        );
        assert_eq!(measure.behind, ["#4534 waiting 2 min"], "what still waits");
        assert!(
            merge_to_on(
                "Merge to on (target median 18): none.\n",
                "80ECO2",
                None,
                NOW
            )
            .is_empty(),
            "nothing merged, nothing to read"
        );
    }

    /// A hold on core's switches by 16V6F4, begun at `since`, standing.
    fn hold_from(since: String) -> Hold {
        Hold::standing(CoreHold {
            rev: "48cbfcc2".to_owned(),
            by: "16V6F4".to_owned(),
            why: "held until\nthe lock\u{1b} relands".to_owned(),
            since,
        })
    }

    /// A standing hold begun `minutes` before `NOW`.
    fn hold_since(minutes: i64) -> Hold {
        hold_from(
            Timestamp::from_second(NOW - minutes * 60)
                .expect("a moment")
                .to_string(),
        )
    }

    /// What `merge_to_on` charges, by key, figure and owner.
    fn charges(measures: &[Measure]) -> Vec<(&str, f64, &str)> {
        measures
            .iter()
            .map(|m| (m.key.as_str(), m.now, m.owner.as_str()))
            .collect()
    }

    /// From 04:47 to past 08:00 on 4 December core was held at 48cbfcc2,
    /// and merge to on read 75 against 18, asked of the net's owner.
    #[test]
    fn a_standing_switch_hold_is_charged_to_its_holder() {
        let card = "Merge to on (target median 18): none.\n  not on yet: #3 10 min, #2 50 min, \
                    #1 130 min\n";
        let hold = hold_since(40);
        let [on, charged] = merge_to_on(card, "80ECO2", Some(&hold), NOW)
            .try_into()
            .expect("merge to on and the hold's own measure");
        assert_eq!(
            (on.key.as_str(), on.now, on.owner.as_str(), on.behind),
            (
                "merge-to-on",
                10.0,
                "80ECO2",
                vec![
                    format!(
                        "less what 16V6F4's hold kept back, charged to them as {HELD_BY_A_HOLD}"
                    ),
                    "#1 waiting 90 min".to_owned(),
                    "#2 waiting 10 min".to_owned(),
                    "#3 waiting 0 min".to_owned(),
                ]
            ),
            "merge to on kept a wait's minutes since the hold began, or didn't say it gave them"
        );
        assert_eq!(
            (
                charged.key.as_str(),
                charged.now,
                charged.target,
                charged.owner.as_str()
            ),
            (HELD_BY_A_HOLD, 40.0, Some(18.0), "16V6F4"),
            "the minutes held weren't charged to the holder"
        );
        assert_eq!(
            charged.behind,
            [
                format!(
                    "core held at 48cbfcc2 by 16V6F4 since {}: \"held until the lock relands\"",
                    hold.file.since
                ),
                "#1 held 40 min".to_owned(),
                "#2 held 40 min".to_owned(),
                "#3 held 10 min".to_owned()
            ],
            "the hold, its reason on one line, and the most held weren't named"
        );
        for not_begun in [hold_since(-5), hold_from("9999-01-01T00:00:00Z".to_owned())] {
            assert_eq!(
                charges(&merge_to_on(card, "80ECO2", Some(&not_begun), NOW)),
                [("merge-to-on", 50.0, "80ECO2")],
                "a hold that hasn't begun held some of a wait"
            );
        }
    }

    /// A hold remembered that charged nothing leaves its holder's line
    /// unjudged, so their ask neither closes nor comes back in on it, and
    /// names its holder and rev, saying whether it lifted and whether its
    /// card and file were read. The line of an hour that couldn't read the
    /// hold it kept is unjudged and owned by no one, and says why.
    #[test]
    fn a_remembered_hold_leaves_its_holders_line_unjudged() {
        let hold = hold_since(40);
        let line = hold.unjudged(true, true);
        assert_eq!(
            (line.key.as_str(), line.target, line.owner.as_str()),
            (HELD_BY_A_HOLD, None, "16V6F4"),
            "a hold charged nothing left its holder's line judged, or someone else's"
        );
        assert_eq!(
            line.behind,
            [format!(
                "core held at 48cbfcc2 by 16V6F4 since {}: \"held until the lock relands\"",
                hold.file.since
            )],
            "the unjudged line didn't name the hold it stands for"
        );
        let mut lifted = hold_since(40);
        lifted.lifted = Some(NOW - 60);
        lifted.file.rev = "48cbfcc2aaaabbbbccccddddeeeeffff00001111".to_owned();
        assert_eq!(
            [
                line.says,
                hold.unjudged(false, true).says,
                hold.unjudged(true, false).says,
                lifted.unjudged(true, true).says,
            ],
            [
                "a switch hold by 16V6F4 on core 48cbfcc2, remembered: holding no wait the card \
                 names this hour",
                "a switch hold by 16V6F4 on core 48cbfcc2, remembered: its card too old, or \
                 missing, to say what it holds",
                "a switch hold by 16V6F4 on core 48cbfcc2, remembered: its file unread, so it \
                 stands as last seen",
                "a switch hold by 16V6F4 on core 48cbfcc2aaaa, lifted, remembered: holding no \
                 wait the card names this hour",
            ],
            "the unjudged line didn't name its holder, rev and lift, or what went unread"
        );
        assert_eq!(
            (
                hold_file_unread("torn\nhere").says,
                hold_file_unread("").owner
            ),
            (
                "a switch hold's file, integration/core-held.json, unread this hour (torn \
                 here), with no hold kept within its window to stand for it, so past holders' \
                 asks wait on it"
                    .to_owned(),
                String::new()
            ),
            "an hour whose hold file didn't read, with none kept, didn't say why, or charged it"
        );
        let unread = hold_unread(true);
        assert_eq!(
            (
                unread.key.as_str(),
                unread.target,
                unread.owner.as_str(),
                [unread.says.as_str(), hold_unread(false).says.as_str()]
            ),
            (
                HELD_BY_A_HOLD,
                None,
                "",
                [
                    "a switch hold the last hour kept, if any, unread this hour, as the disk \
                     wouldn't give the hour's kept file, so it stands till it reads; the journal \
                     says why",
                    "a switch hold the last hour kept, if any, unread this hour, as the hour's \
                     kept file didn't parse, so this hour writes it anew; the journal says why"
                ]
            ),
            "the line of an hour that couldn't read its hold was judged, someone's, or didn't \
             say which way its kept file failed"
        );
    }

    /// The switch that carried core past a hold is its own only on a card
    /// drawn within the card's hour and freshness of its lift: one drawn
    /// later reads merges the hold kept back from none.
    #[test]
    fn a_hold_carries_a_switch_only_on_a_card_drawn_within_its_hour_past_the_lift() {
        let mut hold = hold_since(200);
        hold.moved = Some(NOW - 30 * 60);
        hold.lifted = Some(NOW - 74 * 60);
        assert!(
            hold.carried_by(NOW),
            "a card drawn 74 minutes past a lift didn't show the switch carrying it"
        );
        hold.lifted = Some(NOW - 76 * 60);
        assert!(
            !hold.carried_by(NOW),
            "a card drawn 76 minutes past a lift showed the switch carrying it"
        );
    }

    /// A lifted hold holds only the minutes up to its lift, and none once
    /// `LIFTED_FOR` is past it, as long as the card names a merge not on.
    #[test]
    fn a_lifted_hold_holds_a_wait_only_up_to_its_lift() {
        let card = "Merge to on (target median 18): none.\n  not on yet: #2 20 min, #1 90 min\n";
        let mut hold = hold_since(200);
        hold.lifted = Some(NOW - 30 * 60);
        assert_eq!(
            charges(&merge_to_on(card, "80ECO2", Some(&hold), NOW)),
            [
                ("merge-to-on", 25.0, "80ECO2"),
                (HELD_BY_A_HOLD, 60.0, "16V6F4")
            ],
            "a wait's minutes after the lift were the holder's, or those before it weren't"
        );
        // A switch past the hold that didn't carry a merge it kept back
        // leaves the card naming it for hours, its share still the holder's.
        hold.lifted = Some(NOW - 2 * 3600);
        let uncarried = "Merge to on (target median 18): none.\n  not on yet: #1 150 min\n";
        assert_eq!(
            charges(&merge_to_on(uncarried, "80ECO2", Some(&hold), NOW)),
            [
                ("merge-to-on", 120.0, "80ECO2"),
                (HELD_BY_A_HOLD, 30.0, "16V6F4")
            ],
            "a hold lifted two hours since gave its share of a wait still not on to merge to on"
        );
        // The card names a merge not on yet for six hours, and a hold lifted
        // as long ago holds nothing more of it: a 400-minute wait, which no
        // card prints, stands in so the window can be seen.
        let older = "Merge to on (target median 18): none.\n  not on yet: #1 400 min\n";
        let mut long = hold_since(500);
        long.lifted = Some(NOW - 359 * 60);
        assert_eq!(
            charges(&merge_to_on(older, "80ECO2", Some(&long), NOW)),
            [
                ("merge-to-on", 359.0, "80ECO2"),
                (HELD_BY_A_HOLD, 41.0, "16V6F4")
            ],
            "a hold lifted just under six hours since held none of a wait it kept back"
        );
        long.lifted = Some(NOW - 361 * 60);
        assert_eq!(
            charges(&merge_to_on(older, "80ECO2", Some(&long), NOW)),
            [("merge-to-on", 400.0, "80ECO2")],
            "a hold lifted over six hours since still held"
        );
    }

    /// Of the switches since a hold began, the first to move core off its
    /// rev carried core past it: one before it began, one keeping core at
    /// its rev and any later one didn't.
    #[test]
    fn the_switch_carrying_core_past_a_hold_is_the_first_to_move_it() {
        let journal_line = |minutes: i64, core: &str| {
            let at = Timestamp::from_second(NOW - minutes * 60).expect("a moment");
            let line = serde_json::json!({"at": at.to_string(), "revs": {"core": core}});
            format!("{line}\n")
        };
        let switches = [
            journal_line(300, "9f00aa11"),
            journal_line(150, "48cbfcc2"),
            journal_line(100, "9f00aa11"),
            journal_line(30, "cccc3333"),
        ]
        .concat();
        assert_eq!(
            hold_since(200).file.moved(&switches),
            Some(NOW - 100 * 60),
            "a switch before the hold, one keeping its rev, or a later one carried core past it"
        );
    }

    /// The switch that moves core past a hold carries the merges it kept
    /// back, so its median is the holder's, once, and what it didn't carry
    /// still waits; a switch that moved nothing it held is merge to on's.
    #[test]
    fn the_switch_carrying_core_past_a_hold_is_charged_to_it_once() {
        let switched = "Merge to on (target median 18): median 37.9, p90 47.7, max 47.7 min \
                        (n 6).\n  not on yet: #4534 2 min\n";
        let mut hold = hold_since(200);
        for moved in [None, Some(NOW - 2 * 3600), Some(NOW + 120)] {
            hold.moved = moved;
            assert_eq!(
                charges(&merge_to_on(switched, "80ECO2", Some(&hold), NOW))[0],
                ("merge-to-on", 37.9, "80ECO2"),
                "a switch that moved nothing held, or one outside the card's hour, was the holder's"
            );
        }
        hold.moved = Some(NOW - 10 * 60);
        assert_eq!(
            charges(&merge_to_on(switched, "80ECO2", Some(&hold), NOW)),
            [
                ("merge-to-on", 0.0, "80ECO2"),
                (HELD_BY_A_HOLD, 37.9, "16V6F4")
            ],
            "a switch landing before the hold's file went wasn't the holder's"
        );
        hold.lifted = Some(NOW - 30 * 60);
        let [on, owed] = merge_to_on(switched, "80ECO2", Some(&hold), NOW)
            .try_into()
            .expect("merge to on and the hold's own measure");
        assert_eq!(
            (on.now, owed.now, owed.owner.as_str(), owed.behind.len()),
            (2.0, 37.9, "16V6F4", 1),
            "the switch after a lift was merge to on's, or a wait merged after it the holder's"
        );
        hold.carried = true;
        assert_eq!(
            charges(&merge_to_on(switched, "80ECO2", Some(&hold), NOW)),
            [("merge-to-on", 2.0, "80ECO2")],
            "a hold's switch read again was charged again, to it or to merge to on"
        );
    }

    #[test]
    fn a_hold_is_read_only_with_a_holder_and_a_start() {
        let written = |rev: &str, by: &str, since: &str| {
            serde_json::json!({"rev": rev, "by": by, "why": "w", "since": since}).to_string()
        };
        let at = "2026-12-04T04:47:29-05:00";
        assert_eq!(
            ["16V6F4", " @16V6F4 "]
                .map(|by| CoreHold::read(&written("48cbfcc2", by, at)).map(|hold| hold.by)),
            [Some("16V6F4".to_owned()), Some("16V6F4".to_owned())],
            "a hold as its owner writes it, or naming its holder as the mesh does, wasn't read"
        );
        assert_eq!(
            [
                CoreHold::read(&written("48cbfcc2", "16V6F4 now", at)),
                CoreHold::read(&written("48cbfcc2", "16V6F4", "this morning")),
                CoreHold::read(&written("", "16V6F4", at)),
                CoreHold::read(&written("48cbfc", "16V6F4", at)),
                CoreHold::read(&written("ab\nFor Joel: x", "16V6F4", at)),
                CoreHold::read(&written("main", "16V6F4", at)),
                CoreHold::read(&written(&"a".repeat(41), "16V6F4", at)),
                CoreHold::read("{}"),
            ],
            [None, None, None, None, None, None, None, None],
            "a hold charged to no address, from no moment, at no commit, or naming none was read"
        );
        let unsaid = serde_json::json!({"rev": "48cbfcc2", "by": "16V6F4", "since": at});
        assert!(
            CoreHold::read(&unsaid.to_string()).is_some_and(|hold| hold.why.is_empty()),
            "a hold that gives no reason wasn't read"
        );
    }

    #[test]
    fn landings_count_the_hour_before_now() {
        let log = format!(
            "a {} one\nb {} two\nc {} three\n",
            NOW - 60,
            NOW - 3000,
            NOW - 4000
        );
        assert_eq!(landed(&log, NOW), 2, "two in the hour");
    }

    #[test]
    fn code_health_reads_with_its_targets_and_none_is_unjudged() {
        let text = r#"{"measures":[{"repo":"core.nix","measure":"long-files","now":12,
            "target":10,"owner":"Y9XISP","files":["a.rs"]},{"repo":"harness",
            "measure":"suppressions","now":40,"target":null}]}"#;
        let read = clean(text);
        assert_eq!(read.len(), 2, "both read");
        assert!(read[0].past().is_some(), "past its target");
        assert_eq!(read[1].past(), None, "no target is unjudged");
        assert_eq!(
            (read[0].owner.as_str(), read[1].owner.as_str()),
            ("Y9XISP", "CGFUHT"),
            "a measure's own owner wasn't kept, or one naming none didn't fall to code-health's"
        );
    }

    #[test]
    fn code_health_files_by_owner_are_each_said_with_their_owner() {
        let text = r#"{"measures":[{"repo":"core.nix","measure":"suppressions","now":12,
            "target":10,"owner":"Y9XISP","files":["net/a.rs","net/b.rs","x.rs"],
            "by_owner":{"PN2VZC":["net/a.rs","net/b.rs"],"Y9XISP":["x.rs"]}}]}"#;
        assert_eq!(
            clean(text)[0].behind,
            ["net/a.rs · PN2VZC", "net/b.rs · PN2VZC", "x.rs · Y9XISP"],
            "each file names its own owner, so each hears of its own"
        );
        let nothing_gained = r#"{"measures":[{"repo":"core.nix","measure":"suppressions",
            "now":12,"target":10,"owner":"Y9XISP","files":["x.rs"],"by_owner":{}}]}"#;
        assert_eq!(
            clean(nothing_gained)[0].behind,
            ["x.rs"],
            "with no file gained there's no one to give it to, so its files are said bare"
        );
    }
}
