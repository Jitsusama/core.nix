//! What Health's checks read of what another program already judges,
//! each by that program's own judgement and never a second rule: the
//! node's receptors by the state it says of each, the budgets by the
//! two lines spend-watch's own rows of them are made by, and Spec and
//! Asked For by the counts cadence's own headlines say. A source
//! that is silent, too old to be a reading of now, or says a word this
//! doesn't know gives no reading, and its check says "…".

use serde_json::Value;
use system::record::Health;

use crate::clock;
use crate::drawer;
use crate::health::Reading;
use crate::ready;
use crate::spoken::Spoken;

/// How old spend-watch's budgets may be and still be a reading of now:
/// the age `spend-watch budgets` holds its own file to (its
/// `daemon::FAILING`, two of its five-minute passes and a minute). That
/// command asks too that its daemon still listens, which this doesn't,
/// so a spend-watch that stops is read as now for up to this long.
const BUDGETS_STALE_MS: i64 = 11 * 60 * 1000;

/// The version of spend-watch's budgets this reads.
const BUDGETS_VERSION: u64 = 1;

/// How old open work's count may be and still be a reading of now: past
/// this the Open Work page's own row says its count stopped coming
/// (OpenWork.qml), the pass that writes it running each quarter hour.
pub const OPEN_WORK_STALE_MS: i64 = 40 * 60 * 1000;

/// Receptors, by the state the node says of each (`receptor` records,
/// mycelium's receptors.md): one `failing` is bad, one `off` is worth a
/// look, and `reading` and `quiet` are well. A state this doesn't know
/// is not read, so with nothing ill and one such the check isn't read
/// either: all are not known to take in. Nor is it read where the node
/// says no receptor at all, which it says alike of a machine with none
/// and of a folder of them it couldn't read.
#[must_use]
pub fn receptors<'a>(
    spoken: &Spoken,
    receptors: impl Iterator<Item = &'a Value>,
) -> Option<Reading> {
    let (mut failing, mut off, mut unknown, mut well) = (0_usize, 0_usize, 0_usize, 0_usize);
    for receptor in receptors {
        match receptor["state"].as_str() {
            Some("failing") => failing += 1,
            Some("off") => off += 1,
            Some("reading" | "quiet") => well += 1,
            _ => unknown += 1,
        }
    }
    let ill = failing + off;
    if ill > 0 {
        let health = if failing > 0 {
            Health::Bad
        } else {
            Health::Watch
        };
        let count = spoken.whole(ill);
        let said = spoken.say("agents:health:receptors/bad", &[("count", &count)]);
        return Some(Reading::new(health, said));
    }
    if unknown > 0 || well == 0 {
        return None;
    }
    let said = spoken.word("agents:health:receptors/good");
    Some(Reading::new(Health::Good, said))
}

/// How one allowance stands, as spend-watch's own row of it is coloured
/// (its standing.rs `over` and collection.rs `allowance_role`): over
/// where its feed refuses or its share has reached the whole, past its
/// warning where its share is at its `warn` or beyond. A plan's window
/// that spend-watch says runs out before it resets (`runsOut`, which it
/// writes of no window that lasts) is worth a look however little of it
/// is used: what it warns of is the same end, come at another way, and
/// AI Spend's row of it says so in the warning's hue too. One with no
/// share read is neither. How a budget's feed reads is not judged
/// here: spend-watch judges that as a finding of its own, only once it
/// has stood a while, which its file doesn't say.
fn allowance(allowance: &Value) -> Health {
    let share = allowance["nearest"].as_f64();
    let warn = allowance["warn"].as_f64();
    if allowance["state"] == "refused" || share.is_some_and(|share| share >= 1.0) {
        Health::Bad
    } else if share.zip(warn).is_some_and(|(share, warn)| share >= warn) || runs_out(allowance) {
        Health::Watch
    } else {
        Health::Good
    }
}

/// Whether spend-watch says an allowance runs out before it resets: it
/// writes `runsOut` with the words for it, `brief`, only of one that
/// does. One from a watch that says no such words is not read as
/// running out, since the check would have none to say it in.
fn runs_out(allowance: &Value) -> bool {
    let brief = allowance["runsOut"]["brief"].as_str();
    brief.is_some_and(|brief| !brief.trim().is_empty())
}

/// Whether an allowance that could be near its limit has no share read.
/// The one kind that couldn't is a cap in dollars with no amount
/// allowed: it says only what was spent, limits nothing, and so never
/// has a share. Any other with none, one of a unit this doesn't know
/// among them, isn't known to be short of its limit.
fn unweighed(allowance: &Value) -> bool {
    let limitless = allowance["unit"] == "dollars" && !allowance["allowance"].is_number();
    !limitless && !allowance["nearest"].is_number()
}

/// What an ill allowance's row says, in spend-watch's file's own words:
/// its budget's label, how it stands, what its feed says of it and, of
/// one that runs out before it resets, when (`runsOut.brief`, the words
/// AI Spend's own row of it says). How
/// it stands is the budget's own where this is the allowance the budget
/// is named by, its first with a share read, and the allowance's
/// otherwise; and is left out while the screen is `sharing`, since it
/// may say an amount. Each is a config's or a feed's word, from outside,
/// so it is held to one line as a drawer's are.
fn said_of(budget: &Value, ill: &Value, sharing: bool) -> String {
    let text = |said: &Value| drawer::one_line(said.as_str().unwrap_or_default());
    let allowances = budget["allowances"].as_array();
    let mut read = allowances.into_iter().flatten();
    let nearest = read.find(|one| one["nearest"].is_number());
    let stands = match nearest {
        _ if sharing => String::new(),
        Some(nearest) if std::ptr::eq(nearest, ill) => text(&budget["standing"]),
        _ => text(&ill["standing"]),
    };
    let named = [text(&budget["label"]), stands].join(" ");
    Spoken::dotted(&[
        named.trim().to_owned(),
        text(&ill["said"]["state"]),
        text(&ill["runsOut"]["brief"]),
    ])
}

/// Budgets, from spend-watch's `budgets.json` as it stands at `now_ms`:
/// the worst of its allowances, and the first of those, since the file
/// lists budgets and allowances nearest first. It steps in to that
/// allowance's budget. No reading where the file is of another
/// version, stamped other than with a time, older than
/// [`BUDGETS_STALE_MS`] or ahead of the clock, or where no allowance is
/// ill and one with a limit has no share read: that one isn't known to
/// be short of its own, and a well not known isn't said.
#[must_use]
pub fn budgets(spoken: &Spoken, budgets: &Value, sharing: bool, now_ms: i64) -> Option<Reading> {
    if budgets["v"].as_u64() != Some(BUDGETS_VERSION) {
        return None;
    }
    // Text alone: a bare count would be read as milliseconds, whatever
    // it counted.
    let at = budgets["at"].as_str().map(Value::from);
    let age = now_ms.checked_sub(clock::ms_of(&at?)?)?;
    if !(0..=BUDGETS_STALE_MS).contains(&age) {
        return None;
    }
    let all: Vec<(&Value, &Value)> = budgets["budgets"]
        .as_array()?
        .iter()
        .flat_map(|budget| {
            let allowances = budget["allowances"].as_array();
            let allowances = allowances.into_iter().flatten();
            allowances.map(move |allowance| (budget, allowance))
        })
        .collect();
    let Some(worst) = all.iter().map(|(_, one)| allowance(one)).max() else {
        return Some(Reading::new(Health::Good, spoken.none()));
    };
    if worst == Health::Good {
        let read = !all.iter().any(|(_, one)| unweighed(one));
        let said = spoken.word("agents:health:budgets/good");
        return read.then(|| Reading::new(Health::Good, said));
    }
    let (budget, ill) = all.iter().find(|(_, one)| allowance(one) == worst)?;
    let name = budget["name"].as_str().filter(|name| !name.is_empty());
    Some(Reading {
        to: name.map(|name| ready::named(&["budget", name])),
        ..Reading::new(worst, said_of(budget, ill, sharing))
    })
}

/// A count a headline of cadence's says, where the headline is a
/// reading of now: cadence says `unread` false on one it read, and true
/// on one it couldn't, one it kept over a read that failed and one
/// nobody watched as its rows went stale, each of which may still bear
/// its last counts. A headline that says neither is an older cadence's,
/// which says nothing of whether it was read. One past the
/// second cadence let it stand until never comes here: each making
/// leaves it out first ([`crate::heads::Headline::of_now`]).
#[must_use]
pub fn counted(head: Option<&Value>, count: &str) -> Option<usize> {
    let head = head.filter(|head| head["unread"] == false)?;
    usize::try_from(head[count].as_u64()?).ok()
}

/// Spec, by cadence's own count of his readings out of spec (`out` on
/// `head:spec`): worth a look while any is, and never bad. All being in
/// spec is known only where cadence read each of his readings that has
/// a source (`read` of `of`), where it says how many it did: one whose
/// source failed has no figure and drops out of `out` unsaid. Where
/// each was read and none is out, and cadence says some readings are
/// counted by nothing yet (`uncounted`, written as 0 too; one that is
/// no count says nothing), the check says how many and no more: well,
/// since none is out, and short of the whole, with cadence's phrase.
#[must_use]
pub fn spec(spoken: &Spoken, head: Option<&Value>) -> Option<Reading> {
    let out = counted(head, "out")?;
    if out > 0 {
        let count = spoken.whole(out);
        let said = spoken.say("agents:health:spec/out", &[("count", &count)]);
        return Some(Reading::new(Health::Watch, said));
    }
    let head = head?;
    let said_how_many = head.get("read").is_some() || head.get("of").is_some();
    let each_read = match (head["read"].as_u64(), head["of"].as_u64()) {
        (Some(read), Some(of)) => read == of,
        _ => !said_how_many,
    };
    if !each_read || head.get("uncounted").is_some_and(|count| !count.is_u64()) {
        return None;
    }
    let uncounted = head["uncounted"].as_u64().filter(|count| *count > 0);
    let Some(uncounted) = uncounted.and_then(|count| usize::try_from(count).ok()) else {
        let good = spoken.word("agents:health:spec/good");
        return Some(Reading::new(Health::Good, good));
    };
    let count = spoken.whole(uncounted);
    let said = spoken.say("agents:health:spec/uncounted", &[("count", &count)]);
    let whole = crate::drawer::one_line(head["said"].as_str().unwrap_or_default());
    Some(Reading {
        short: Some(whole),
        ..Reading::new(Health::Good, said)
    })
}

/// How much open work should be moving with no live session on it, as
/// the Open Work page's pass counts it (`active` in its `count.json`):
/// none where the pass says its record stopped coming, where the pass
/// itself last ran over [`OPEN_WORK_STALE_MS`] before `now_ms` or ahead
/// of it, or where it wrote no such count, each as the page's own row
/// holds its figure unread.
#[must_use]
pub fn open_work(count: Option<&Value>, now_ms: i64) -> Option<usize> {
    let count = count.filter(|count| count["stopped"] == false)?;
    let ran = count["heartbeat"].as_i64()?.checked_mul(1000)?;
    let age = now_ms.checked_sub(ran)?;
    if !(0..=OPEN_WORK_STALE_MS).contains(&age) {
        return None;
    }
    usize::try_from(count["active"].as_u64()?).ok()
}

/// One of Asked For's two counts, cadence's or open work's, as its
/// source stands: not on this machine at all, so it counts for
/// nothing and the other's count is the whole; here and not a reading
/// of now; or read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Half {
    Absent,
    Unread,
    Read(usize),
}

impl Half {
    /// A source that is `here` or not, and its `count` where read.
    #[must_use]
    pub fn of(here: bool, count: Option<usize>) -> Self {
        match count {
            Some(count) => Self::Read(count),
            None if here => Self::Unread,
            None => Self::Absent,
        }
    }
}

/// What Asked For makes of its two halves: its reading, none where it
/// is unread, and whether it is `unsure` of a well, a half here and
/// unread with no count over none beside it, so that Health can't say
/// all is well.
#[derive(Debug, Default, PartialEq)]
pub struct Asked {
    pub reading: Option<Reading>,
    pub unsure: bool,
}

/// Asked For: what he asked for that no one is on, by cadence's own
/// count of it (`off` on `head:asked`) and open work's, summed. Worth
/// a look while the two say any, and never bad. A sum short of a half
/// that is here and unread is never said as the sum, as the top's
/// first making said open work's 19 of 257 before cadence had answered
/// (2026-12-14): while cadence is `awaited` nothing is said of it, so
/// no count flashes and grows; after, a half that counts over none is
/// said as the floor it is, the count and a plus, since an ill known
/// and unsaid is an ill hidden, and with none counted, or no half read
/// at all, nothing is said and the well is unsure: knowing less never
/// reads better than knowing one half is none.
#[must_use]
pub fn asked(spoken: &Spoken, cadence: Half, open_work: Half, awaited: bool) -> Asked {
    let halves = [cadence, open_work];
    let read = |half: &Half| match half {
        Half::Read(count) => Some(*count),
        Half::Absent | Half::Unread => None,
    };
    let counts: Vec<usize> = halves.iter().filter_map(read).collect();
    let short = halves.contains(&Half::Unread);
    let unowned = counts
        .iter()
        .fold(0_usize, |sum, count| sum.saturating_add(*count));
    if short && (awaited || unowned == 0) {
        return Asked {
            reading: None,
            unsure: true,
        };
    }
    if counts.is_empty() {
        return Asked::default();
    }
    let reading = if unowned == 0 {
        Reading::new(Health::Good, spoken.word("agents:health:asked-for/good"))
    } else {
        let plus = if short { "+" } else { "" };
        let count = format!("{}{plus}", spoken.whole(unowned));
        let said = spoken.say("agents:health:asked-for/bad", &[("count", &count)]);
        Reading::new(Health::Watch, said)
    };
    Asked {
        reading: Some(reading),
        unsure: false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::spoken::spoken;
    use crate::survey::fixture::NOW;

    fn stood(states: &[&str]) -> Option<Reading> {
        let records: Vec<Value> = states.iter().map(|state| json!({"state": state})).collect();
        receptors(&spoken(), records.iter())
    }

    #[test]
    fn receptors_read_by_the_state_the_node_says_of_each() {
        assert_eq!(
            stood(&["reading", "quiet"]),
            Some(Reading::new(Health::Good, "all taking in")),
            "one quiet is taking in, with nothing to take"
        );
        assert_eq!(
            stood(&["reading", "off"]),
            Some(Reading::new(Health::Watch, "1 not taking in")),
            "one switched off is worth a look"
        );
        assert_eq!(
            stood(&["failing", "off", "quiet"]),
            Some(Reading::new(Health::Bad, "2 not taking in")),
            "one failing is bad, and both are counted"
        );
        assert_eq!(
            stood(&[]),
            None,
            "no receptor is what a node says too where it couldn't read them, so it is no \
             reading that all is well"
        );
    }

    #[test]
    fn a_receptor_standing_a_way_unknown_is_not_read_as_well() {
        assert_eq!(
            stood(&["reading", "dozing"]),
            None,
            "all are not known to take in"
        );
        assert_eq!(
            stood(&["failing", "dozing"]),
            Some(Reading::new(Health::Bad, "1 not taking in")),
            "one known to fail is bad whatever else is unknown"
        );
    }

    /// Spend-watch's budgets a minute old, holding `budgets`.
    fn file(budgets: &Value) -> Value {
        json!({"v": 1, "at": "2026-12-14T11:59:00Z", "budgets": budgets})
    }

    fn read(budgets: &Value) -> Option<Reading> {
        super::budgets(&spoken(), &file(budgets), false, NOW)
    }

    /// A plan with the one allowance, listed ahead of a proxy's money
    /// well short of its own.
    fn plan(allowance: &Value) -> Value {
        json!([
            {"name": "plan", "label": "Your plan", "standing": "85% of 5 hours", "health": "fine",
                "allowances": [allowance]},
            {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000",
                "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
        ])
    }

    /// A reading that steps in to the plan.
    fn of_plan(health: Health, said: &str) -> Reading {
        Reading {
            to: Some("budget/plan".to_owned()),
            ..Reading::new(health, said)
        }
    }

    #[test]
    fn budgets_read_as_spend_watchs_own_rows_judge_them() {
        assert_eq!(
            read(&plan(&json!({"nearest": 0.5, "warn": 0.8}))),
            Some(Reading::new(Health::Good, "none near its allowance"))
        );
        let warned = json!({"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"}});
        assert_eq!(
            read(&plan(&warned)),
            Some(of_plan(
                Health::Watch,
                "Your plan 85% of 5 hours \u{b7} warned"
            )),
            "past where it warns, in its own words, stepping in to it"
        );
        assert_eq!(
            read(&plan(&json!({"nearest": 0.8, "warn": 0.8}))).map(|reading| reading.health),
            Some(Health::Watch),
            "at its warning is past it, as spend-watch's row has it"
        );
        assert_eq!(
            read(&plan(&json!({"nearest": 1.0, "warn": 0.8}))),
            Some(of_plan(Health::Bad, "Your plan 85% of 5 hours")),
            "one reached is bad though its feed refuses nothing, as the row draws it"
        );
        assert_eq!(
            read(&plan(&json!({"unit": "share", "warn": 0.8}))),
            None,
            "an allowance with no reading isn't known to be short of its own, so the one \
             read and well beside it doesn't say all are"
        );
        let spent = json!({"unit": "dollars", "standing": "$40 spent", "warn": 0.9});
        assert_eq!(
            read(&plan(&spent)),
            Some(Reading::new(Health::Good, "none near its allowance")),
            "a cap with no amount allowed limits nothing, so it never has a share and \
             holds nothing back"
        );
        let allowed = json!({"unit": "dollars", "allowance": 200.0, "warn": 0.9});
        assert_eq!(
            read(&plan(&allowed)),
            None,
            "dollars against an amount allowed, with no share read"
        );
        assert_eq!(
            [json!({"unit": "tokens", "warn": 0.9}), json!({"warn": 0.9})]
                .map(|unknown| read(&plan(&unknown))),
            [None, None],
            "one of a unit this doesn't know, or that says none, isn't known to limit nothing"
        );
        assert_eq!(
            read(&plan(&json!({"nearest": 0.5, "warn": 0.8}))),
            read(&json!([{"label": "Your plan", "health": "signed-out",
                "allowances": [{"nearest": 0.5, "warn": 0.8}]}])),
            "how a feed reads is spend-watch's own finding, and no judgement here"
        );
    }

    #[test]
    fn the_worst_allowance_is_said_wherever_the_file_lists_it() {
        let later = json!([
            {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000",
                "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
            {"name": "plan", "label": "Your plan", "standing": "50% of 5 hours",
                "allowances": [
                    {"nearest": 0.5, "warn": 0.8, "standing": "50% of 5 h"},
                    {"nearest": 0.4, "warn": 0.8, "state": "refused", "standing": "40% of a week",
                        "said": {"state": "refusing requests"}},
                ]},
        ]);
        assert_eq!(
            read(&later),
            Some(of_plan(
                Health::Bad,
                "Your plan 40% of a week \u{b7} refusing requests"
            )),
            "one its feed refuses is bad whatever share it says, and the row says that \
             allowance's standing, not the one its budget is named by"
        );
        let alike = json!([
            {"name": "plan", "label": "Your plan", "standing": "85% of 5 hours",
                "allowances": [{"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"}}]},
            {"name": "team/a:b", "label": "The team's\nplan", "standing": "82% of a week",
                "allowances": [{"nearest": 0.82, "warn": 0.8, "said": {"state": "warned"}}]},
        ]);
        assert_eq!(
            read(&alike),
            Some(of_plan(
                Health::Watch,
                "Your plan 85% of 5 hours \u{b7} warned"
            )),
            "of two as ill the first as the file lists them, which lists the nearest first"
        );
        let second = json!([alike[1]]);
        let second = read(&second).expect("a warned allowance is read");
        assert_eq!(
            (second.said.as_str(), second.to.as_deref()),
            (
                "The team's plan 82% of a week \u{b7} warned",
                Some("budget/team%2Fa%3Ab")
            ),
            "a label is held to one line, and a name is written as a place's part is, so \
             neither names another place nor breaks its row"
        );
    }

    #[test]
    fn budgets_with_nothing_weighed_are_not_read_as_well() {
        let unread = json!([{"name": "plan", "label": "Your plan", "standing": "",
            "allowances": [{"unit": "share", "warn": 0.8, "said": {"state": ""}}]}]);
        assert_eq!(
            read(&unread),
            None,
            "no allowance has a share read, so none is known to be short of its own"
        );
        assert_eq!(
            read(&json!([{"name": "plan", "label": "Your plan", "allowances": []}])),
            Some(Reading::new(Health::Good, "none")),
            "a budget with no allowance declared has none to be near"
        );
        assert_eq!(
            read(&json!([])),
            Some(Reading::new(Health::Good, "none")),
            "as no budget at all has"
        );
    }

    #[test]
    fn budgets_too_old_ahead_of_the_clock_or_of_another_version_are_not_read() {
        let spoken = spoken();
        let budgets = json!([{"label": "Your plan", "allowances": []}]);
        let at = |at: Value, v: u64| json!({"v": v, "at": at, "budgets": budgets});
        let read = |file: &Value| super::budgets(&spoken, file, false, NOW);
        assert!(
            read(&at(json!("2026-12-14T11:49:00Z"), 1)).is_some(),
            "eleven minutes old is still a reading"
        );
        assert_eq!(
            read(&at(json!("2026-12-14T11:48:59Z"), 1)),
            None,
            "older, a stopped daemon's file is no reading of now"
        );
        assert_eq!(read(&at(json!("2026-12-14T12:00:01Z"), 1)), None, "ahead");
        assert_eq!(
            read(&at(json!("2026-12-14T11:59:00Z"), 2)),
            None,
            "a version"
        );
        assert_eq!(read(&at(json!(NOW - 1000), 1)), None, "a count is no time");
        assert_eq!(read(&json!({"v": 1, "budgets": budgets})), None, "no time");
    }

    #[test]
    fn a_window_that_runs_out_before_it_resets_is_worth_a_look_and_says_when() {
        let out = |level: &str, brief: &str| {
            json!({"at": "2026-12-14T14:58:00Z",
            "level": level, "said": format!("{brief} at this rate; resets 16:20"),
            "brief": brief})
        };
        let rising = json!({"nearest": 0.62, "warn": 0.8, "said": {"state": ""},
            "runsOut": out("hour", "runs out about 14:58")});
        assert_eq!(
            read(&plan(&rising)),
            Some(of_plan(
                Health::Watch,
                "Your plan 85% of 5 hours \u{b7} runs out about 14:58"
            )),
            "short of where it warns, a window that won't last until it resets is said, in \
             the words AI Spend's row of it says"
        );
        let minutes = json!({"nearest": 0.62, "warn": 0.8,
            "runsOut": out("minutes", "runs out about 14:58")});
        assert_eq!(
            read(&plan(&minutes)).map(|reading| reading.health),
            Some(Health::Watch),
            "however soon, it still has some left: only one refused or all used is bad"
        );
        let warned = json!({"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"},
            "runsOut": out("hours", "runs out about 15:40")});
        assert_eq!(
            read(&plan(&warned)).map(|reading| reading.said),
            Some("Your plan 85% of 5 hours \u{b7} warned \u{b7} runs out about 15:40".to_owned()),
            "one past where it warns says when it runs out after what its feed says"
        );
        let used = json!({"nearest": 1.0, "warn": 0.8, "state": "refused",
            "said": {"state": "refusing requests"},
            "runsOut": {"at": "2026-12-14T11:30:00Z", "level": "out",
                "said": "ran out at 11:30; resets 16:20", "brief": "ran out at 11:30"}});
        assert_eq!(
            read(&plan(&used)),
            Some(of_plan(
                Health::Bad,
                "Your plan 85% of 5 hours \u{b7} refusing requests \u{b7} ran out at 11:30"
            )),
            "one that ran out is bad as it was, and says when"
        );
        for unsaid in [
            json!({"nearest": 0.5, "warn": 0.8}),
            json!({"nearest": 0.5, "warn": 0.8, "runsOut": null}),
            json!({"nearest": 0.5, "warn": 0.8,
                "runsOut": {"at": "2026-12-14T14:58:00Z", "level": "hour",
                    "said": "runs out about 14:58 at this rate; resets 16:20"}}),
            json!({"nearest": 0.5, "warn": 0.8, "runsOut": {"brief": " "}}),
        ] {
            assert_eq!(
                read(&plan(&unsaid)),
                Some(Reading::new(Health::Good, "none near its allowance")),
                "a window that says no run-out, or one with no words for it, lasts: {unsaid}"
            );
        }
        let shared = super::budgets(&spoken(), &file(&plan(&rising)), true, NOW);
        assert_eq!(
            shared.map(|reading| reading.said),
            Some("Your plan \u{b7} runs out about 14:58".to_owned()),
            "a moment is no amount, so a shared screen is told it"
        );
    }

    #[test]
    fn a_shared_screen_is_told_which_budget_and_not_how_it_stands() {
        let budgets = json!([{"name": "proxy", "label": "Your AI proxy token",
            "standing": "$39,000 of $40,000",
            "allowances": [{"nearest": 0.97, "warn": 0.9, "said": {"state": "warned"}}]}]);
        let shared = super::budgets(&spoken(), &file(&budgets), true, NOW);
        assert_eq!(
            shared.map(|reading| reading.said),
            Some("Your AI proxy token \u{b7} warned".to_owned()),
            "an amount is said on no shared screen"
        );
        let own = json!([{"name": "proxy", "label": "Your AI proxy token",
        "standing": "$24,349 of $40,000",
        "allowances": [
            {"nearest": 0.61, "warn": 0.9, "standing": "$24,349 of $40,000"},
            {"nearest": 0.2, "warn": 0.9, "state": "refused", "standing": "$40 of $200",
                "said": {"state": "refusing requests"}},
        ]}]);
        let shared = super::budgets(&spoken(), &file(&own), true, NOW);
        assert_eq!(
            shared.map(|reading| reading.said),
            Some("Your AI proxy token \u{b7} refusing requests".to_owned()),
            "nor is an allowance's own standing, where it isn't the one its budget is named by"
        );
    }

    #[test]
    fn spec_says_how_many_readings_nothing_counts_only_where_all_counted_are_in_spec() {
        let spoken = spoken();
        let whole = "all counted in spec, 3 not counted yet";
        let head = |out: u64, read: u64, said: Value| {
            let head = json!({"out": out, "read": read, "of": 5, "uncounted": 3,
                "unread": false, "said": said});
            super::spec(&spoken, Some(&head))
        };
        assert_eq!(
            head(0, 5, json!(whole)),
            Some(Reading {
                short: Some(whole.to_owned()),
                ..Reading::new(Health::Good, "3 not counted yet")
            }),
            "well, since none is out, in the launcher's words, with cadence's own phrase \
             of the whole kept for its drawer"
        );
        assert_eq!(
            head(0, 5, Value::Null).and_then(|reading| reading.short),
            Some(String::new()),
            "a headline with no words is still short of the whole"
        );
        assert_eq!(
            head(2, 5, json!("2 out of spec")),
            Some(Reading::new(Health::Watch, "2 out of spec")),
            "what is out is said first, as cadence's own headline does"
        );
        assert_eq!(
            head(0, 4, json!("4 of 5 read")),
            None,
            "and one that couldn't be read leaves the check unread, as it did"
        );
    }

    #[test]
    fn spec_reads_cadences_own_count_of_what_is_out() {
        let spoken = spoken();
        let spec = |head: Value| super::spec(&spoken, Some(&head));
        assert_eq!(
            spec(json!({"out": 0, "unread": false})),
            Some(Reading::new(Health::Good, "all in spec"))
        );
        assert_eq!(
            spec(json!({"out": 2, "unread": false, "said": "2 out"})),
            Some(Reading::new(Health::Watch, "2 out of spec")),
            "worth a look, in the launcher's words and never the headline's"
        );
        assert_eq!(
            spec(json!({"out": 2, "unread": true})),
            None,
            "a headline kept over a read that failed bears its last count, which is no \
             reading of now"
        );
        assert_eq!(
            spec(json!({"out": 2})),
            None,
            "an older cadence says nothing of whether it was read"
        );
        assert_eq!(spec(json!({"unread": false})), None, "no count");
        assert_eq!(
            spec(json!({"out": 0, "read": 5, "of": 5, "uncounted": 0, "unread": false})),
            Some(Reading::new(Health::Good, "all in spec")),
            "cadence writes how many nothing counts where that is none too"
        );
        let some =
            |out: u64, read: u64| json!({"out": out, "read": read, "of": 5, "unread": false});
        assert_eq!(
            spec(some(0, 5)),
            Some(Reading::new(Health::Good, "all in spec")),
            "each of his readings that has a source was read"
        );
        assert_eq!(
            spec(some(0, 4)),
            None,
            "one whose source failed drops out of the count unsaid, so all being in spec \
             isn't known"
        );
        assert_eq!(
            spec(some(1, 4)),
            Some(Reading::new(Health::Watch, "1 out of spec")),
            "an ill known is said though another is unread"
        );
        assert_eq!(
            spec(json!({"out": 0, "read": "all", "unread": false})),
            None,
            "how many were read said in a way this doesn't know"
        );
        assert_eq!(super::spec(&spoken, None), None, "no headline");
    }

    #[test]
    fn open_work_is_read_as_its_own_row_holds_it() {
        let secs = NOW / 1000;
        let count = |beat: i64, active: Value, stopped: bool| {
            let count =
                json!({"heartbeat": beat, "items": 111, "active": active, "stopped": stopped});
            open_work(Some(&count), NOW)
        };
        assert_eq!(count(secs - 600, json!(19), false), Some(19));
        assert_eq!(
            count(secs - 600, json!(19), true),
            None,
            "a record that stopped coming vouches for no figure"
        );
        assert_eq!(
            count(secs - 40 * 60 - 1, json!(19), false),
            None,
            "the pass itself stopped"
        );
        assert_eq!(
            count(secs - 40 * 60, json!(19), false),
            Some(19),
            "forty minutes old is still a reading"
        );
        assert_eq!(
            count(secs + 1, json!(19), false),
            None,
            "ahead of the clock"
        );
        assert_eq!(
            count(secs - 600, Value::Null, false),
            None,
            "a record whose own words give no such count"
        );
        let older = json!({"heartbeat": secs - 600, "items": 111, "stopped": false});
        assert_eq!(
            open_work(Some(&older), NOW),
            None,
            "an older pass writes all that is open, which is never judged"
        );
        assert_eq!(open_work(None, NOW), None, "no file");
    }

    #[test]
    fn asked_for_sums_what_cadence_and_open_work_say_no_one_is_on() {
        use Half::{Absent, Read, Unread};
        let spoken = spoken();
        let asked =
            |cadence, open_work, awaited| super::asked(&spoken, cadence, open_work, awaited);
        let said = |health, said: &str| Asked {
            reading: Some(Reading::new(health, said)),
            unsure: false,
        };
        assert_eq!(
            asked(Read(1), Read(2), false),
            said(Health::Watch, "3 with no one on it"),
            "both read: the two in the one count"
        );
        assert_eq!(
            asked(Read(0), Read(0), false),
            said(Health::Good, "all with someone on it"),
            "well only where both say none"
        );
        assert_eq!(
            [
                asked(Unread, Read(19), false),
                asked(Read(4), Unread, false)
            ],
            [
                said(Health::Watch, "19+ with no one on it"),
                said(Health::Watch, "4+ with no one on it")
            ],
            "once the wait is over, one half read over none beside one unread is said as \
             the floor it is, never as the sum: an ill known isn't hidden"
        );
        let unsure = || Asked {
            reading: None,
            unsure: true,
        };
        assert_eq!(
            [asked(Unread, Read(19), true), asked(Unread, Read(0), true)],
            [unsure(), unsure()],
            "inside the wait nothing short is said, so no count flashes and grows"
        );
        assert_eq!(
            [asked(Unread, Read(0), false), asked(Read(0), Unread, false)],
            [unsure(), unsure()],
            "a half that reads none beside one unread says nothing, and the well is unsure"
        );
        assert_eq!(
            [asked(Absent, Read(19), false), asked(Read(0), Absent, true)],
            [
                said(Health::Watch, "19 with no one on it"),
                said(Health::Good, "all with someone on it")
            ],
            "a source not on this machine counts for nothing: the other's count is the whole"
        );
        assert_eq!(
            [
                asked(Unread, Unread, false),
                asked(Unread, Absent, false),
                asked(Absent, Unread, false)
            ],
            [unsure(), unsure(), unsure()],
            "a half here and unread with no other read is no well known either: knowing \
             less never reads better than knowing one half is none"
        );
        assert_eq!(
            asked(Absent, Absent, false),
            Asked::default(),
            "with neither source on this machine nothing is said, and nothing holds a \
             well back"
        );
    }

    #[test]
    fn a_headline_cadence_says_is_unread_counts_for_nothing() {
        let kept = json!({"open": 7, "off": 4, "unread": true});
        let read = json!({"open": 7, "off": 4, "unread": false});
        assert_eq!(
            [&kept, &read].map(|head| counted(Some(head), "off")),
            [None, Some(4)],
            "its last count stands on it, and is no reading of now"
        );
        assert_eq!(
            [
                Half::of(true, None),
                Half::of(false, None),
                Half::of(false, Some(4))
            ],
            [Half::Unread, Half::Absent, Half::Read(4)],
            "a count read is read wherever its source is said to be"
        );
    }
}
