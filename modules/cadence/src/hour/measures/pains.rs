//! How many of Joel's pains are still open, from the pain-points hearer's
//! hourly summary. Joel asked on 11 November that we learn from every pain
//! point he has, and the card measured only what our own ledgers held, so a
//! pain he said aloud and nobody took up never reached it.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{Class, Measure, count};

/// The measure's key. Its row names what is behind it whatever its figure
/// (lines.rs), since a pain said in the void and left unanswered counts in
/// none, so a row within its target can still hold an owner gone quiet.
pub const PAINS_OPEN: &str = "pains-open";

/// What the measure counts, as the card says it. The measure of claims
/// of his rule reads it out of a card passed on, since its "Joel said"
/// is cadence's own words.
pub const SAYS: &str = "pains Joel said that nobody has taken up";

/// The key of the measure of pains he had to say again.
pub const SAID_AGAIN: &str = "pains-said-again";

/// What that measure counts, as the card says it.
const AGAIN_SAYS: &str = "pains of the last day Joel had to say again";

/// The oldest the hearer's summary may be, in seconds: it writes every five
/// minutes, so three missed writes mean it has stopped.
const STALE_AFTER: i64 = 15 * 60;

/// How far ahead of the hour's clock a summary may be dated, in seconds,
/// for clocks a moment apart; one later than that would read fresh forever.
const AHEAD_AT_MOST: i64 = 60;

/// The most characters of the worst pain's words the card quotes.
const QUOTED: usize = 120;

/// The most cells one line names before it counts the rest, and the most
/// characters of a cell's address it says: the summary's keys are what
/// the hearer kept of where each pain went, which nothing bounds.
const CELLS: usize = 8;
const ADDRESS: usize = 12;

/// `words` on one line, cut at a word boundary to at most `QUOTED`
/// characters, his own double quotes made single so they can't close the
/// card's.
fn quoted(words: &str) -> String {
    let words = words
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('"', "'");
    if words.chars().count() <= QUOTED {
        return words;
    }
    // One character past the cut says whether it fell inside a word.
    let cut: String = words.chars().take(QUOTED + 1).collect();
    let kept = cut.rsplit_once(' ').map_or(&cut[..0], |(kept, _)| kept);
    format!("{kept} ...")
}

/// How many times, in words.
fn times(hits: u64) -> String {
    match hits {
        1 => "once".to_owned(),
        n => format!("{n} times"),
    }
}

/// The hearer's summary, its `hour.json` under `hearer` when it can be
/// read, with the clock in seconds as it was read, to judge its age by:
/// the hour can run for many minutes before it reads it, and a summary
/// written since the hour began would read as dated ahead of the hour's
/// own clock, as one did by 15 minutes at 03:10 on 26 November.
#[must_use]
pub fn summary(hearer: &Path) -> (Option<String>, i64) {
    // A summary unread is not taken as no pain: `pains` leaves its measure
    // unjudged when none comes.
    let text = fs::read_to_string(hearer.join("hour.json")).ok();
    (text, crate::now_ms() / 1000)
}

/// The keeper of Joel's ledgers, from the hearer's `routes.json`, who
/// carries a pain into them.
#[must_use]
pub fn keeper(routes: Option<&str>) -> Option<String> {
    let routes: Value = serde_json::from_str(routes?).ok()?;
    routes.get("ledgers")?.as_str().map(str::to_owned)
}

/// The cells the summary `read` counts under `named`, each with its
/// count, the most first: empty where it names none, as a summary from a
/// hearer that doesn't count by cell yet names none. At most [`CELLS`]
/// are named and the rest counted, each by the letters and digits of its
/// address, cut to [`ADDRESS`], so a key that is no address can't say
/// anything on the card or run it long.
fn by_cell(read: &Value, named: &str) -> String {
    let mut cells: Vec<(String, u64)> = read
        .get(named)
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(cell, count)| {
            let address = cell.chars().filter(char::is_ascii_alphanumeric);
            Some((address.take(ADDRESS).collect(), count.as_u64()?))
        })
        .collect();
    cells.retain(|(cell, _)| !cell.is_empty());
    cells.sort_by(|(cell, count), (other, more)| more.cmp(count).then_with(|| cell.cmp(other)));
    let mut said: Vec<String> = cells
        .iter()
        .take(CELLS)
        .map(|(cell, count)| format!("{cell} {count}"))
        .collect();
    if cells.len() > CELLS {
        said.push(format!("and {} more cells", cells.len() - CELLS));
    }
    said.join(", ")
}

/// Why the summary `read` says nothing at `now`, if it doesn't.
fn unread(read: &Value, now: i64) -> Option<String> {
    if read.get("open").and_then(Value::as_u64).is_none() {
        return Some("the pain-points summary names no count".to_owned());
    }
    match read.get("at").and_then(Value::as_i64).map(|ms| ms / 1000) {
        None => Some("the pain-points summary isn't dated".to_owned()),
        Some(at) if now - at > STALE_AFTER => Some(format!(
            "the pain-points summary is {} min old",
            (now - at) / 60
        )),
        Some(at) if at - now > AHEAD_AT_MOST => Some(format!(
            "the pain-points summary is dated {} min ahead",
            (at - now) / 60
        )),
        Some(_) => None,
    }
}

/// The measure from `summary`, the hearer's `hour.json` (none when it
/// can't be read), at `now` in seconds, steered by `owner`: unjudged when
/// the summary is missing, torn, uncounted, undated, stale or ahead, since
/// a count from a hearer that isn't hearing says nothing. Its own troubles
/// are all of routing, so they're named beside a count that still holds.
/// A pain is open until someone takes it up, however old, unless the
/// ledgers carry it, as the hearer counts it; one it calls lost, past a
/// day with its question's thread never seen, counts with them. Its
/// class comes last, so it takes the drag only once the rest are in:
/// the hearer routes each pain to its owner itself, and a drag every
/// hour would keep broken checks and slow merges from theirs. The hearer
/// sends its keeper no note of a pain an owner was sent, so the first
/// thing behind the row names each cell sent one over an hour ago that
/// hasn't taken it up, which is how an owner gone quiet reaches whoever
/// steers the row, and the next which cells were sent one in the hour.
/// Both are said only of a summary fresh enough to judge, since a cell
/// may have answered since an older one was written, and neither in the
/// row's own words, which the hour keeps to tell one hour's drag and ask
/// from the next's.
#[must_use]
pub fn pains(summary: Option<&str>, now: i64, owner: &str) -> Measure {
    let mut measure = Measure {
        key: PAINS_OPEN.to_owned(),
        class: Class::Pains,
        says: SAYS.to_owned(),
        now: 0.0,
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: Vec::new(),
    };
    let read: Option<Value> = summary.and_then(|text| serde_json::from_str(text).ok());
    let Some(read) = read else {
        measure.target = None;
        measure
            .says
            .push_str(" (unjudged: the pain-points summary couldn't be read)");
        return measure;
    };
    let open = read.get("open").and_then(Value::as_u64).unwrap_or_default();
    let lost = read.get("lost").and_then(Value::as_u64).unwrap_or_default();
    measure.now = count(usize::try_from(open.saturating_add(lost)).unwrap_or(usize::MAX));
    let (sent, unanswered) = (by_cell(&read, "sent_to"), by_cell(&read, "unanswered"));
    if let Some(why) = unread(&read, now) {
        measure.target = None;
        measure.says = format!("{} (unjudged: {why})", measure.says);
    } else {
        if !unanswered.is_empty() {
            measure.behind.push(format!(
                "unanswered past an hour, by who was sent it: {unanswered}"
            ));
        }
        if !sent.is_empty() {
            measure.behind.push(format!("sent this hour: {sent}"));
        }
    }
    if lost > 0 {
        measure.behind.push(format!(
            "{lost} lost: past a day, no thread of theirs seen, so only a landing naming its \
             entry closes one, its owner's test --none on its misses line, or pain-points \
             aside for one sent before that ledger began"
        ));
    }
    let troubles: Vec<&str> = read
        .get("troubles")
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if !troubles.is_empty() {
        measure.says = format!(
            "{} (the hearer couldn't route: {})",
            measure.says,
            troubles.join("; ")
        );
    }
    if let Some(worst) = read.get("worst").and_then(Value::as_str) {
        let hits = read.get("worst_hits").and_then(Value::as_u64).unwrap_or(1);
        measure.behind.push(format!(
            "the worst, said {}: \"{}\"",
            times(hits),
            quoted(worst)
        ));
    }
    measure
}

/// The measure of pains he had to say again, from `summary`, the
/// hearer's `hour.json`, at `now` in seconds, steered by `owner`: those
/// of the last day that say the same as a pain told closed before he
/// said it, so the closing didn't hold, or that say in his own words he
/// has said it before, as the hearer counts them (its again.rs). The
/// target is none, since a thing mended or ruled is said once. It is a
/// floor: the hearer knows two pains as one by their words, and hears
/// only the logs of the machine it runs on. Unjudged where the summary
/// can't be read or is stale, as `pains` is, and where it counts none
/// yet, as one written by a hearer older than the count: nought read
/// from a key that isn't there would be a clean hour nobody counted.
/// Behind the row: the week's count, the cells that answer for them (the
/// cell whose closing didn't hold, or the one the pain went to), and
/// the latest in his words.
#[must_use]
pub fn said_again(summary: Option<&str>, now: i64, owner: &str) -> Measure {
    let mut measure = Measure {
        key: SAID_AGAIN.to_owned(),
        class: Class::Pains,
        says: AGAIN_SAYS.to_owned(),
        now: 0.0,
        target: Some(0.0),
        owner: owner.to_owned(),
        behind: Vec::new(),
    };
    let read: Option<Value> = summary.and_then(|text| serde_json::from_str(text).ok());
    let counted = |key: &str| read.as_ref()?.get(key)?.as_u64();
    let uncounted = || {
        let why = "the pain-points summary doesn't count them yet";
        counted("again").is_none().then(|| why.to_owned())
    };
    let why = match &read {
        None => Some("the pain-points summary couldn't be read".to_owned()),
        Some(read) => unread(read, now).or_else(uncounted),
    };
    if let Some(why) = why {
        measure.target = None;
        measure.says = format!("{AGAIN_SAYS} (unjudged: {why})");
        return measure;
    }
    let day = counted("again").unwrap_or_default();
    measure.now = count(usize::try_from(day).unwrap_or(usize::MAX));
    let week = counted("again_week").unwrap_or_default();
    if week > 0 {
        measure.behind.push(format!("{week} in the week"));
    }
    let cells = read.as_ref().map(|read| by_cell(read, "again_of"));
    if let Some(cells) = cells.filter(|cells| !cells.is_empty()) {
        measure.behind.push(format!(
            "by whose closing didn't hold, or who was sent it: {cells}"
        ));
    }
    let latest = read
        .as_ref()
        .and_then(|read| read.get("again_latest")?.as_str());
    if let Some(latest) = latest {
        measure
            .behind
            .push(format!("the latest: \"{}\"", quoted(latest)));
    }
    measure
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::drag;
    use super::*;

    const NOW: i64 = 1_794_944_760;

    const WORST: &str = "i am not able to show launcher when screen sharing over tuple. this \
        sucks. we need to make it work so I can show people my UI";

    fn summary(at: i64, troubles: &str) -> String {
        format!(
            r#"{{"at":{},"heard":0,"routed":0,"open":20,"worst":"{WORST}","worst_hits":2,"stalled":0,"troubles":[{troubles}]}}"#,
            at * 1000
        )
    }

    fn worst_of(worst: &str, hits: u64) -> Vec<String> {
        let text = json!({"at": (NOW - 60) * 1000, "open": 1, "worst": worst, "worst_hits": hits})
            .to_string();
        pains(Some(&text), NOW, "WCJQSG").behind
    }

    #[test]
    fn a_broken_main_keeps_the_drag_from_open_pains() {
        let broken = Measure {
            key: "broken".to_owned(),
            class: Class::Functional,
            says: "checks broken on main".to_owned(),
            now: 1.0,
            target: Some(0.0),
            owner: "net".to_owned(),
            behind: Vec::new(),
        };
        let open = pains(Some(&summary(NOW - 60, "")), NOW, "WCJQSG");
        let hour = [open, broken];
        assert_eq!(
            drag(&hour).map(|m| m.key.as_str()),
            Some("broken"),
            "twenty open pains took the drag from a broken main, which the hearer's own \
             routing already moves"
        );
    }

    #[test]
    fn the_count_says_what_open_means() {
        let m = pains(Some(&summary(NOW - 60, "")), NOW, "WCJQSG");
        assert!(
            !m.says.contains("in the last day") && m.says.contains("nobody has taken up"),
            "the row didn't say a pain counts until taken up, however old: {m:?}"
        );
    }

    #[test]
    fn a_lost_pain_counts_open_and_says_how_it_closes() {
        let text = json!({"at": (NOW - 60) * 1000, "open": 2, "lost": 3}).to_string();
        let m = pains(Some(&text), NOW, "WCJQSG");
        assert!(
            m.now > 4.9 && m.now < 5.1,
            "open and lost both count: {m:?}"
        );
        assert!(
            m.behind
                .iter()
                .any(|b| b.starts_with("3 lost") && b.contains("naming its entry")),
            "the lost weren't said with how they close: {m:?}"
        );
    }

    #[test]
    fn the_worst_is_cut_only_inside_a_word_and_said_plainly() {
        let aaa = "aaa ".repeat(29);
        assert_eq!(
            worst_of(&format!("{aaa}bbbb tail"), 2),
            [format!("the worst, said 2 times: \"{aaa}bbbb ...\"")],
            "a word ending at the cut was dropped"
        );
        assert_eq!(
            worst_of(&format!("{aaa}bbbbbb tail"), 2),
            [format!("the worst, said 2 times: \"{aaa}...\"")],
            "a word the cut fell inside was kept in part"
        );
        assert_eq!(
            worst_of("the \"launcher\" hides", 1),
            ["the worst, said once: \"the 'launcher' hides\""],
            "his own quotes closed the card's, or one time read as 1 times"
        );
    }

    /// The hearer's keeper is sent no note of a pain an owner was sent,
    /// so the row is where an owner gone quiet is seen.
    #[test]
    fn the_row_names_who_the_hours_pains_went_to_and_who_left_one_unanswered_past_an_hour() {
        let summed = |at: i64| {
            json!({"at": at * 1000, "open": 4,
                "sent_to": {"ABC123": 1, "GHI789": 3},
                "unanswered": {"GHI789": 1, "DEF456": 2, "ABC123": 1}})
            .to_string()
        };
        let m = pains(Some(&summed(NOW - 60)), NOW, "WCJQSG");
        assert_eq!(
            m.says, SAYS,
            "the row's own words, which the hour keeps as its drag's, changed with the sends"
        );
        assert_eq!(
            m.behind,
            [
                "unanswered past an hour, by who was sent it: DEF456 2, ABC123 1, GHI789 1",
                "sent this hour: GHI789 3, ABC123 1",
            ],
            "the cells that left a pain unanswered past an hour weren't named first behind \
             it, or those the hour's pains went to next, the most first"
        );
        let stale = pains(Some(&summed(NOW - STALE_AFTER - 1)), NOW, "WCJQSG");
        assert!(
            stale.behind.is_empty(),
            "a stale summary's sends were said as this hour's, or a cell that may have \
             answered since was named as unanswered: {stale:?}"
        );
    }

    /// A pain said in the void counts in none, so the count can read 0
    /// while an owner sits on one.
    #[test]
    fn a_row_within_its_target_still_shows_who_left_a_pain_unanswered() {
        let text = json!({"at": (NOW - 60) * 1000, "open": 0, "lost": 2, "worst": "the bar",
            "unanswered": {"FIT002": 1}})
        .to_string();
        let m = pains(Some(&text), NOW, "WCJQSG");
        assert_eq!(
            m.behind[0], "unanswered past an hour, by who was sent it: FIT002 1",
            "the lost or the worst came before the cells gone quiet: {m:?}"
        );
        let quiet = json!({"at": (NOW - 60) * 1000, "open": 0, "unanswered": {"FIT002": 1}});
        let within = pains(Some(&quiet.to_string()), NOW, "WCJQSG");
        assert_eq!(
            crate::hour::lines::shown_lines(Class::Pains, &[&within]),
            [
                format!("✓ {SAYS}: 0, at most 0"),
                "  unanswered past an hour, by who was sent it: FIT002 1".to_owned(),
            ],
            "a count within its target hid the cell that left a void's pain unanswered"
        );
        let mut unjudged = within;
        unjudged.target = None;
        assert_eq!(
            crate::hour::lines::shown_lines(Class::Pains, &[&unjudged]).len(),
            1,
            "a summary too old to judge still named who hadn't answered"
        );
    }

    /// The row has up to four things behind it, each for another reader:
    /// joined three to a line and the rest counted, as other rows are,
    /// the worst pain's words would be the one counted away.
    #[test]
    fn everything_behind_the_row_is_shown_on_a_line_of_its_own() {
        let text = json!({"at": (NOW - 60) * 1000, "open": 1, "lost": 1, "worst": "the bar",
            "sent_to": {"ABC123": 1}, "unanswered": {"FIT002": 1}})
        .to_string();
        let m = pains(Some(&text), NOW, "WCJQSG");
        let shown = crate::hour::lines::shown_lines(Class::Pains, &[&m]);
        let behind: Vec<String> = m.behind.iter().map(|line| format!("  {line}")).collect();
        assert_eq!(
            (
                m.behind.len(),
                &shown[1..],
                shown.last().map(String::as_str)
            ),
            (
                4,
                behind.as_slice(),
                Some("  the worst, said once: \"the bar\"")
            ),
            "the cells unanswered, those sent, the lost and the worst weren't each shown \
             on a line of its own: {shown:?}"
        );
    }

    /// The summary's keys are whatever the hearer kept, so a line names
    /// a few by their address's letters and counts the rest.
    #[test]
    fn the_cells_a_line_names_are_bounded_and_said_by_address_alone() {
        let many: serde_json::Map<String, Value> = (0..10)
            .map(|n| (format!("CELL{n:02}"), json!(10 - n)))
            .chain([("x\n✕ a line of its own; ".repeat(9), json!(99))])
            .collect();
        let text = json!({"at": (NOW - 60) * 1000, "open": 1, "sent_to": many}).to_string();
        let m = pains(Some(&text), NOW, "WCJQSG");
        assert_eq!(
            m.behind,
            [
                "sent this hour: xalineofitso 99, CELL00 10, CELL01 9, CELL02 8, CELL03 7, \
              CELL04 6, CELL05 5, CELL06 4, and 3 more cells"
            ],
            "a key that is no address said its own words, or every cell was named"
        );
    }

    #[test]
    fn a_routing_trouble_leaves_the_count_judged_and_names_it() {
        let m = pains(
            Some(&summary(NOW - 60, "\"3 sends failed\"")),
            NOW,
            "WCJQSG",
        );
        assert!(
            m.target.is_some() && m.says.contains("the hearer couldn't route: 3 sends failed"),
            "a hearer that heard but couldn't route hid what it heard: {m:?}"
        );
    }

    #[test]
    fn the_summary_is_fresh_to_fifteen_minutes_and_never_ahead() {
        let fresh = pains(Some(&summary(NOW - STALE_AFTER, "")), NOW, "WCJQSG");
        assert!(
            fresh.target.is_some(),
            "a summary 15 min old went stale: {fresh:?}"
        );
        let stale = pains(Some(&summary(NOW - STALE_AFTER - 1, "")), NOW, "WCJQSG");
        assert!(
            stale.target.is_none(),
            "a summary past 15 min was judged: {stale:?}"
        );
    }

    #[test]
    fn a_summary_written_after_the_hour_began_is_judged_by_the_clock_it_was_read_at() {
        let hearer = tempfile::tempdir().expect("a hearer's folder");
        let begun = crate::now_ms() / 1000 - 15 * 60;
        let written = crate::now_ms() / 1000;
        fs::write(hearer.path().join("hour.json"), summary(written, ""))
            .expect("a summary written");
        let (text, read_at) = super::summary(hearer.path());
        let m = pains(text.as_deref(), read_at, "WCJQSG");
        assert!(
            read_at >= written && m.target.is_some(),
            "a summary written a quarter hour into the hour read as dated ahead: {m:?}"
        );
        let by_the_start = pains(text.as_deref(), begun, "WCJQSG");
        assert!(
            by_the_start.says.contains("dated 15 min ahead"),
            "the hour's start no longer stands in for the stale clock: {by_the_start:?}"
        );
    }

    #[test]
    fn the_ledgers_keeper_comes_from_the_hearers_routes() {
        assert_eq!(
            keeper(Some(r#"{"cells": {}, "ledgers": "KEEPER"}"#)).as_deref(),
            Some("KEEPER"),
            "the drag didn't go to the keeper the hearer names"
        );
        assert_eq!(keeper(Some("{\"cells\": {}}")), None);
        assert_eq!(keeper(None), None);
    }

    #[test]
    fn the_open_pains_count_with_the_worst_quoted() {
        let m = pains(Some(&summary(NOW - 60, "")), NOW, "WCJQSG");
        assert_eq!(
            (m.now, m.target),
            (20.0, Some(0.0)),
            "the open pains weren't judged: {m:?}"
        );
        assert_eq!(
            m.behind,
            [
                "the worst, said 2 times: \"i am not able to show launcher when screen sharing \
              over tuple. this sucks. we need to make it work so I can show people ...\""
            ],
            "the worst pain wasn't quoted whole words, cut: {m:?}"
        );
    }

    #[test]
    fn a_summary_missing_torn_undated_uncounted_stale_or_ahead_leaves_it_unjudged() {
        let cases = [
            (None, "couldn't be read"),
            (Some("{\"at\": 17949".to_owned()), "couldn't be read"),
            (Some(summary(NOW - 20 * 60, "")), "20 min old"),
            (Some(json!({"open": 2}).to_string()), "summary isn't dated"),
            (
                Some(json!({"at": (NOW - 60) * 1000, "open": "many"}).to_string()),
                "names no count",
            ),
            (Some(summary(NOW + 5 * 60, "")), "dated 5 min ahead"),
        ];
        for (text, why) in cases {
            let m = pains(text.as_deref(), NOW, "WCJQSG");
            assert!(
                m.target.is_none() && m.says.contains(why),
                "a hearer whose summary {why} was judged: {m:?}"
            );
        }
    }

    /// A fresh summary that counts the pains said again as `again` holds.
    fn said(again: &Value) -> Measure {
        let mut text = json!({"at": (NOW - 60) * 1000, "open": 0});
        for (key, value) in again.as_object().into_iter().flatten() {
            text[key] = value.clone();
        }
        said_again(Some(&text.to_string()), NOW, "WCJQSG")
    }

    #[test]
    fn the_pains_said_again_in_the_day_are_held_to_none() {
        let m = said(&json!({
            "again": 1, "again_week": 2, "again_latest": "record page looks wrong btw",
            "again_of": {"FIX001": 2}
        }));
        assert_eq!(
            (m.key.as_str(), m.now, m.target, m.owner.as_str()),
            ("pains-said-again", 1.0, Some(0.0), "WCJQSG"),
            "the day's one said again wasn't held to none for its owner: {m:?}"
        );
        assert_eq!(
            m.behind,
            [
                "2 in the week",
                "by whose closing didn't hold, or who was sent it: FIX001 2",
                "the latest: \"record page looks wrong btw\"",
            ],
            "the week's count, its cells and the latest in his words weren't behind it"
        );
        assert!(
            matches!(m.class, Class::Pains)
                && m.says == "pains of the last day Joel had to say again",
            "it isn't said as a count of his pains: {m:?}"
        );
    }

    #[test]
    fn a_day_with_none_said_again_is_in_and_says_nothing_it_hasnt() {
        let quiet = said(&json!({"again": 0, "again_week": 0}));
        assert_eq!(
            (quiet.now, quiet.target, quiet.behind.len()),
            (0.0, Some(0.0), 0),
            "a quiet day wasn't in with nothing behind it: {quiet:?}"
        );
        let earlier = said(&json!({"again": 0, "again_week": 3, "again_of": {}}));
        assert_eq!(
            (earlier.now, earlier.behind.as_slice()),
            (0.0, ["3 in the week".to_owned()].as_slice()),
            "the week's were counted in the day, or cells were said where none are named"
        );
    }

    // A day with none said again is within its target, and the card says
    // nothing behind most rows within theirs: the week's count was never
    // seen on a quiet day.
    #[test]
    fn the_card_says_the_weeks_said_again_on_a_quiet_day_and_the_latest_on_one_line() {
        let long = "the \"bar\" is too tight\nagain ".repeat(8);
        let quiet = said(&json!({
            "again": 0, "again_week": 3, "again_of": {"FIX001": 3}, "again_latest": long
        }));
        let shown = crate::hour::lines::shown_lines(Class::Pains, &[&quiet]);
        assert_eq!(
            shown.get(1..3),
            Some(
                [
                    "  3 in the week".to_owned(),
                    "  by whose closing didn't hold, or who was sent it: FIX001 3".to_owned(),
                ]
                .as_slice()
            ),
            "the week's count and its cells weren't on the card of a quiet day: {shown:?}"
        );
        let latest = shown.get(3).map_or("", String::as_str);
        let words = latest
            .strip_prefix("  the latest: \"")
            .and_then(|rest| rest.strip_suffix(" ...\""));
        assert!(
            shown.len() == 4
                && words.is_some_and(|words| {
                    words.starts_with("the 'bar' is too tight again the 'bar'")
                        && !words.contains(['"', '\n'])
                        && words.chars().count() <= QUOTED
                }),
            "the latest wasn't one line of his words, cut and said to be, its quotes \
             unable to close the card's: {latest:?}"
        );
    }

    #[test]
    fn a_summary_that_cant_say_the_pains_said_again_leaves_them_unjudged() {
        let uncounted = json!({"at": (NOW - 60) * 1000, "open": 0}).to_string();
        let stale = json!({"at": (NOW - 20 * 60) * 1000, "open": 0, "again": 4}).to_string();
        let cases = [
            (None, "couldn't be read"),
            (Some("{\"at\": 17949".to_owned()), "couldn't be read"),
            (Some(uncounted), "doesn't count them yet"),
            (Some(stale), "20 min old"),
        ];
        for (text, why) in cases {
            let m = said_again(text.as_deref(), NOW, "WCJQSG");
            assert!(
                m.target.is_none() && m.says.contains(why) && m.behind.is_empty(),
                "a summary that {why} was judged, or said a count it can't stand by: {m:?}"
            );
            assert!(
                m.now.abs() < f64::EPSILON,
                "an unjudged row carried a figure: {m:?}"
            );
        }
    }
}
