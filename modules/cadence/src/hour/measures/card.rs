//! What the hour reads off the tick's card: whether it is fresh enough to
//! be the truth, the medians its lines print, and merge to on from them,
//! less the time a hold on core's switches kept merges off his machine.
//! The card changes with the tick's wording, not with any one measure.

use serde::{Deserialize, Serialize};

use super::{Class, Measure, median};

/// The key of the minutes merges waited while a hold on core's switches
/// stood, charged to whoever holds it.
pub const HELD_BY_A_HOLD: &str = "held-by-a-switch-hold";

/// How much of a hold's reason a measure's line says.
const WHY_AT_MOST: usize = 120;

/// A hold on core's switches, as the switches' owner writes it while it
/// stands, as one JSON object: core kept at `rev` on purpose by `by`, for
/// `why`, since `since` in RFC 3339, such as `{"rev": "48cbfcc2", "by":
/// "16V6F4", "why": "held until #8037 relands it", "since":
/// "2026-12-04T04:47:29-05:00"}`. Removing the file lifts it, and so does
/// a switch moving core off `rev`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreHold {
    pub rev: String,
    pub by: String,
    #[serde(default)]
    pub why: String,
    pub since: String,
}

impl CoreHold {
    /// The hold `text` writes, or none when it names no hold, or one whose
    /// holder doesn't read as an address or whose start doesn't read as a
    /// moment, since its time would be charged to nobody, or from nowhere.
    /// The merges then keep their whole wait, as before holds were read.
    /// Its holder is read as the mesh reads an address, with any `@` and
    /// spaces around it dropped; its `rev` must be a commit's hex, so it
    /// can't carry a line of its own into the card, and at least as long
    /// as git abbreviates one, so a switch to some other commit sharing its
    /// first letters isn't read as keeping core where it was held.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let mut hold: Self = serde_json::from_str(text).ok()?;
        hold.by = hold.by.trim().trim_start_matches('@').to_owned();
        let rev = (REV_AT_LEAST..=REV_AT_MOST).contains(&hold.rev.len())
            && hold.rev.chars().all(|c| c.is_ascii_hexdigit());
        if rev && crate::hour::owing::address(&hold.by) && hold.since_at().is_some() {
            return Some(hold);
        }
        None
    }

    /// Whether `other` is this hold written again, perhaps with another
    /// reason or its start in another offset, so what was charged to it
    /// stands.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        self.rev.eq_ignore_ascii_case(&other.rev)
            && self.by == other.by
            && self.since_at() == other.since_at()
    }

    /// When a switch the `switches` journal names first moved core off
    /// `rev` since the hold began, in seconds: the switch that carried core
    /// past it. A switch from before it began, or one that kept core at
    /// `rev`, moved nothing it held.
    #[must_use]
    pub fn moved(&self, switches: &str) -> Option<i64> {
        let since = self.since_at()?;
        let rev = self.rev.to_ascii_lowercase();
        switches
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter_map(|switch| {
                let core = switch["revs"]["core"].as_str()?.to_ascii_lowercase();
                let moment = switch["at"].as_str()?.parse::<jiff::Timestamp>().ok()?;
                let kept = core.is_empty() || core.starts_with(&rev) || rev.starts_with(&core);
                Some(moment.as_second()).filter(|at| !kept && *at >= since)
            })
            .min()
    }

    /// When it began, in seconds.
    fn since_at(&self) -> Option<i64> {
        self.since
            .parse::<jiff::Timestamp>()
            .ok()
            .map(jiff::Timestamp::as_second)
    }

    /// What a measure's line says of it, its reason on one line and cut.
    fn said(&self) -> String {
        let why: String = self
            .why
            .replace(char::is_control, " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace(['"', '`'], "'")
            .chars()
            .take(WHY_AT_MOST)
            .collect();
        format!(
            "core held at {} by {} since {}: \"{why}\"",
            self.rev.chars().take(12).collect::<String>(),
            self.by,
            self.since
        )
    }
}

/// The longest `rev` a hold names: a whole commit id.
const REV_AT_MOST: usize = 40;

/// The shortest `rev` a hold names: git's shortest abbreviation.
const REV_AT_LEAST: usize = 7;

/// How long past its lift a hold may still be behind the card: the card
/// names a merge not on yet for [`crate::card::NOT_ON_FOR`] after it
/// lands, so a merge the hold kept back that a switch past it didn't
/// carry still waits there, its share the holder's, until then. A merge
/// it kept back landed by its lift, so this is the most it can be.
pub const LIFTED_FOR: i64 = crate::card::NOT_ON_FOR;

/// How far back the card's merge to on reads: the merges of its hour.
const CARD_HOUR: i64 = 60 * 60;

/// How long past its lift a card drawn may show the switch that carried
/// core past a hold: one drawn later reads the merges of an hour after
/// it, which the hold kept back from none of them.
const CARRIED_FOR: i64 = CARD_HOUR + CARD_FRESH_FOR;

/// A hold on core's switches as the hour remembers it from one hour to
/// the next, so the switch that carries core past it is charged to it
/// whether that switch lands before its file goes or within the hour
/// after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    /// The hold as its file last said it.
    pub file: CoreHold,
    /// When it was lifted, in seconds: whichever came first of the switch
    /// that moved core off its `rev` and the hour that first found its file
    /// gone; none while it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifted: Option<i64>,
    /// When the switch that moved core off its `rev` landed, in seconds,
    /// kept once seen, so an hour that reads the journal as empty doesn't
    /// stand the hold again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<i64>,
    /// Whether that switch's median has been charged to it, so no later
    /// switch is, nor it again.
    #[serde(default)]
    pub carried: bool,
}

impl Hold {
    /// A hold standing now.
    #[must_use]
    pub fn standing(file: CoreHold) -> Self {
        Self {
            file,
            lifted: None,
            moved: None,
            carried: false,
        }
    }

    /// Whether the switch that moved core off its `rev` landed within the
    /// hour the card drawn at `at` reads.
    fn moved_within(&self, at: i64) -> bool {
        self.moved
            .is_some_and(|moved| (0..=CARD_HOUR).contains(&(at - moved)))
    }

    /// Whether the median the card drawn at `at` shows is the switch that
    /// carried core past this hold, not yet charged to it. A median from
    /// before it began, or of a switch that kept core where it was held,
    /// isn't.
    #[must_use]
    pub fn carried_by(&self, at: i64) -> bool {
        let lifted_since = self.lifted.is_none_or(|lifted| at - lifted <= CARRIED_FOR);
        !self.carried && lifted_since && self.moved_within(at)
    }

    /// Whether a card drawn at `at` may still hold merges it kept back:
    /// while it stands, and for `LIFTED_FOR` past its lift. The hour
    /// remembers it as long, which takes in every card that may show the
    /// switch charged to it, since only one within `CARRIED_FOR` of its
    /// lift is.
    #[must_use]
    pub fn applies(&self, at: i64) -> bool {
        self.lifted.is_none_or(|lifted| at - lifted <= LIFTED_FOR)
    }

    /// Its holder's line in an hour it is remembered but charged nothing,
    /// as a long quiet hold's, a lifted one's, or one whose card or file the
    /// hour couldn't read, as `card_read` and `file_read` say: unjudged, so
    /// the holder's ask neither closes nor comes back in, and goes only once
    /// the hold is forgotten. Its sentence names the holder, the rev as its
    /// file's line does, whether it lifted and what the hour couldn't read,
    /// since the card prints an unjudged hold line's sentence alone.
    #[must_use]
    pub fn unjudged(&self, card_read: bool, file_read: bool) -> Measure {
        let what = match (file_read, card_read) {
            (false, _) => "its file unread, so it stands as last seen",
            (true, true) => "holding no wait the card names this hour",
            (true, false) => "its card too old, or missing, to say what it holds",
        };
        let lifted = if self.lifted.is_some() {
            "lifted, "
        } else {
            ""
        };
        let rev: String = self.file.rev.chars().take(12).collect();
        Measure {
            key: HELD_BY_A_HOLD.to_owned(),
            class: Class::Ship,
            says: format!(
                "a switch hold by {} on core {rev}, {lifted}remembered: {what}",
                self.file.by
            ),
            now: 0.0,
            target: None,
            owner: self.file.by.clone(),
            behind: vec![self.file.said()],
        }
    }
}

/// The line of an hour whose hold file didn't read, for `why`, with no
/// hold kept within its window to stand for it: owned by no one and unjudged, so the card
/// says it whatever merge to on reads, and no holder's ask closes on it.
/// It names the file and that past holders' asks wait on it, so whoever
/// reads the card sees what holds them open.
#[must_use]
pub fn hold_file_unread(why: &str) -> Measure {
    let why = why.replace(char::is_control, " ");
    Measure {
        says: format!(
            "a switch hold's file, {}, unread this hour ({why}), with no hold kept within its \
             window to stand for it, so past holders' asks wait on it",
            crate::hour::CORE_HELD
        ),
        ..hold_unread(false)
    }
}

/// The holder's line of an hour that couldn't read the hold the last hour
/// kept, if it kept one: owned by no one and unjudged, so no holder's ask
/// closes on the hold taken for forgotten. It says which way the kept file
/// failed, as one the disk wouldn't give is `left` and so stays unread,
/// every holder's ask open, the side to err on, while one that didn't
/// parse is written anew this hour; the journal says why.
#[must_use]
pub fn hold_unread(left: bool) -> Measure {
    let how = if left {
        "the disk wouldn't give the hour's kept file, so it stands till it reads"
    } else {
        "the hour's kept file didn't parse, so this hour writes it anew"
    };
    Measure {
        key: HELD_BY_A_HOLD.to_owned(),
        class: Class::Ship,
        says: format!(
            "a switch hold the last hour kept, if any, unread this hour, as {how}; the \
             journal says why"
        ),
        now: 0.0,
        target: None,
        owner: String::new(),
        behind: Vec::new(),
    }
}

/// Whole minutes in `seconds`, none when it is negative.
fn minutes(seconds: i64) -> f64 {
    f64::from(i32::try_from((seconds / 60).max(0)).unwrap_or(i32::MAX))
}

/// How long a card stays the truth: three of the tick's five-minute runs.
pub const CARD_FRESH_FOR: i64 = 15 * 60;

/// The tick's `card`, drawn at `drawn` in seconds, if drawn within
/// [`CARD_FRESH_FOR`] of `now`, else nothing, so the hour leaves out what
/// it measures rather than repeat it. On 18 November, the tick stopped,
/// the hour said at 05:10 that three merges a 04:21 switch carried weren't on.
#[must_use]
pub fn card_if_fresh(card: String, drawn: Option<i64>, now: i64) -> String {
    match drawn {
        Some(at) if (0..=CARD_FRESH_FOR).contains(&(now - at)) => card,
        _ => String::new(),
    }
}

/// The median the tick's card gives on the line opening with `label`,
/// such as `Merge to on (target median 18): median 37.9, ...`, and the
/// target it names.
#[must_use]
pub fn card_median(card: &str, label: &str) -> Option<(f64, f64)> {
    let line = card.lines().find(|line| line.starts_with(label))?;
    Some((
        card_number(line, "): median ")?,
        card_number(line, "target median ")?,
    ))
}

/// The card's median minutes from a change's last commit to its merge,
/// held to the card's own target and owned by `owner`, or none when the
/// card has no such row.
#[must_use]
pub fn commit_to_merge(card: &str, owner: &str) -> Option<Measure> {
    let (median, target) = card_median(card, "Last commit to merge")?;
    Some(Measure {
        key: "commit-to-merge".to_owned(),
        class: Class::Ship,
        says: "median minutes from last commit to merge".to_owned(),
        now: median,
        target: Some(target),
        owner: owner.to_owned(),
        behind: Vec::new(),
    })
}

/// The number a card's `line` prints right after `after`.
fn card_number(line: &str, after: &str) -> Option<f64> {
    let rest = &line[line.find(after)? + after.len()..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// The merges the card names not on yet, each by its number and its wait
/// so far in minutes, longest first.
fn waits(card: &str) -> Vec<(&str, f64)> {
    // The card prints `#4534 2 min, #4533 14 min, ...`, shortest first.
    let mut waits: Vec<(&str, f64)> = card
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("not on yet: "))
        .into_iter()
        .flat_map(|list| list.split(", "))
        .filter_map(|wait| {
            let (pr, minutes) = wait.split_once(' ')?;
            Some((pr, minutes.strip_suffix(" min")?.parse().ok()?))
        })
        .collect();
    waits.sort_by(|a, b| b.1.total_cmp(&a.1));
    waits
}

/// Merge to on from the card, as a measure owned by `owner`: the card's
/// median where a switch landed in its hour, else the median of the merges
/// not on yet, each at its wait so far, which each has taken at least; so
/// an hour with no switch reads its waits rather than nothing. The three
/// longest waits are named behind it either way.
///
/// A `hold` on core's switches, while it applies to the card drawn at
/// `at`, is charged to its holder, not to `owner`, as [`HELD_BY_A_HOLD`]:
/// each wait's minutes between the hold's start and its lift are held,
/// and merge to on reads only the rest. The switch that moved core off
/// the held rev carried core past it, so its median, while the card's
/// hour holds it, is the holder's too, once, and read again by a second
/// run it is no one's; it may take in other merges on within the card's
/// hour. A switch from before the hold began is merge to on's. From 04:47
/// to past 08:00 on 4 December core was held at 48cbfcc2 until mycelium's
/// lock relanded, and merge to on read 75 against 18, asked of the net's
/// owner, whose train had merged on time.
#[must_use]
pub fn merge_to_on(card: &str, owner: &str, hold: Option<&Hold>, at: i64) -> Vec<Measure> {
    let label = "Merge to on";
    let Some(line) = card.lines().find(|line| line.starts_with(label)) else {
        return Vec::new();
    };
    let Some(target) = card_number(line, "target median ") else {
        return Vec::new();
    };
    let waits = waits(card);
    let remembered = hold;
    let hold = hold.filter(|hold| hold.applies(at));
    // A wait runs from its merge to the card, and the hold from its start
    // to its lift: the minutes the two share are the holder's.
    let (since, lift) = hold
        .and_then(|hold| Some((hold.file.since_at()?, hold.lifted.unwrap_or(at))))
        .map_or((0.0, 0.0), |(since, lifted)| {
            (minutes(at - since), minutes(at - lifted))
        });
    let kept_back: Vec<(&str, f64)> = waits
        .iter()
        .map(|(pr, m)| (*pr, (m.min(since) - lift).max(0.0)))
        .collect();
    let mut rest: Vec<(&str, f64)> = waits
        .iter()
        .zip(&kept_back)
        .map(|((pr, m), (_, share))| (*pr, m - share))
        .collect();
    rest.sort_by(|a, b| b.1.total_cmp(&a.1));
    let middle = |waits: &[(&str, f64)]| {
        let mut sorted: Vec<f64> = waits.iter().map(|(_, m)| *m).collect();
        sorted.sort_by(f64::total_cmp);
        median(&sorted)
    };
    let switched = card_median(card, label).map(|(switch, _)| switch);
    let (on, carried_held) = match (switched, hold) {
        (Some(switch), Some(hold)) if hold.carried_by(at) => (None, Some(switch)),
        (Some(_), _) if remembered.is_some_and(|seen| seen.carried && seen.moved_within(at)) => {
            (None, None)
        }
        (on, _) => (on, None),
    };
    let mut measures = Vec::new();
    let now_on = match on {
        Some(switch) => Some(switch),
        None if rest.is_empty() => None,
        None => Some(middle(&rest)),
    };
    if let Some(now_on) = now_on {
        measures.push(Measure {
            key: "merge-to-on".to_owned(),
            class: Class::Ship,
            says: "median minutes from merge to on his machine, those not on yet at their wait \
                   so far, less a switch hold's"
                .to_owned(),
            now: now_on,
            target: Some(target),
            owner: owner.to_owned(),
            behind: rest
                .iter()
                .take(3)
                .map(|(pr, minutes)| format!("{pr} waiting {minutes} min"))
                .collect(),
        });
    }
    let mut most_held: Vec<(&str, f64)> = kept_back
        .iter()
        .copied()
        .filter(|(_, share)| *share > 0.0)
        .collect();
    let holder = match hold {
        Some(hold) if carried_held.is_some() || !most_held.is_empty() => &hold.file,
        _ => return measures,
    };
    most_held.sort_by(|a, b| b.1.total_cmp(&a.1));
    // Merge to on's owner sees what was moved off it, and to whom, first,
    // since the card names only a measure's first three lines.
    if let Some(on) = measures.first_mut() {
        on.behind.insert(
            0,
            format!(
                "less what {}'s hold kept back, charged to them as {HELD_BY_A_HOLD}",
                holder.by
            ),
        );
    }
    measures.push(Measure {
        key: HELD_BY_A_HOLD.to_owned(),
        class: Class::Ship,
        says: "median minutes merges not on yet waited while a switch hold stood, or those \
               of the switch carrying core past it"
            .to_owned(),
        now: carried_held.unwrap_or_else(|| middle(&most_held)),
        target: Some(target),
        owner: holder.by.clone(),
        behind: std::iter::once(holder.said())
            .chain(
                most_held
                    .iter()
                    .take(3)
                    .map(|(pr, minutes)| format!("{pr} held {minutes} min")),
            )
            .collect(),
    });
    measures
}
