//! How long the node's site takes to come live, from the samples
//! cadence-site (site.sh) writes every ten minutes: each watch the page
//! opens, timed to its first records. The page lays its map once the four
//! watches it waits on have answered, the rest filling in after, so a
//! sample's wait is the slowest of those four's,
//! and the hour's median of those is held to a ceiling, an unanswered
//! watch or a failed sample counting as the probe's whole wait. On 26
//! November at 22:40 the message watch took 3.5 s and the cell watch
//! 2.8 s, where seven minutes before both took under 1 s; it came back
//! through the night, so a watch slow again is the node's to move.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::super::today;
use super::{Class, Measure};
use crate::DAY;

/// What the measure is known by from one hour to the next.
pub const KEY: &str = "site:live";

/// Who keeps the node, whose answers the watches wait on, and so moves it.
const OWNER: &str = "KP0L6A";

/// The most an hour's median wait may take, in seconds: about twice the
/// slowest watch on a quiet night, and under what the page took slow.
pub const LIVE_AT_MOST: f64 = 2.0;

/// How long site.sh waits for a watch before it counts as unanswered,
/// which an unanswered watch and a failed sample count as.
pub const PROBE_WAIT: f64 = 20.0;

/// The watches the site's page waits on before it lays its map
/// (modules/mycelium/site/site.ts's `KINDS`); those it watches apart fill
/// in once they come, so they're sampled but hold no page. site.sh's
/// `WAITED` names them too, to watch them first under its cap.
const WAITED_ON: [&str; 4] = ["network", "cell", "machine", "message"];

/// The fewest samples an hour judges by: the probe takes six.
const SAMPLES_AT_LEAST: usize = 3;

/// The folder under the state home site.sh writes its days in.
pub const FOLDER: &str = "cadence/site";

/// The feed home.nix names to the hour, empty where cadence-site samples
/// none, so the hour has no measure of the site. An hour with no name at
/// all is one run by hand, which measures what was sampled instead, so it
/// doesn't settle the site's ask as no longer sampled while any sample is
/// kept.
const FEED: &str = "CADENCE_SITE";

/// One sample: each watch's seconds, an unanswered one counted as the
/// whole wait, why each unanswered one went unanswered where the feed
/// said, or the sample's failure.
struct Sample {
    watches: Vec<(String, f64)>,
    why: Vec<(String, String)>,
    error: Option<String>,
}

impl Sample {
    /// How long the page waited on `kind` in this sample, none where the
    /// sample failed: a kind the page waits on that the feed didn't offer
    /// is never answered, so it counts as the whole wait.
    fn waited(&self, kind: &str) -> Option<f64> {
        if self.watches.is_empty() {
            return None;
        }
        let answered = self.watches.iter().find(|(k, _)| k == kind);
        Some(answered.map_or(PROBE_WAIT, |(_, seconds)| *seconds))
    }

    /// How long the page waited on this sample to come live.
    fn wait(&self) -> f64 {
        WAITED_ON
            .iter()
            .filter_map(|kind| self.waited(kind))
            .reduce(f64::max)
            .unwrap_or(PROBE_WAIT)
    }
}

/// The hour's measure of the site, read from the last two days' files, or
/// none where home.nix names no feed.
#[must_use]
pub fn hour(state_home: &Path, now: i64) -> Option<Measure> {
    measured_for(std::env::var(FEED).ok().as_deref(), state_home, now)
}

/// The hour's measure where `feed` is what home.nix named: none for an
/// empty name, and for no name at all, as a run by hand has, none only
/// where the last two days' files hold no sample. An hour run by hand
/// with too few samples of its own is unjudged rather than gone, since a
/// gone site settles its ask, and a quiet sampler isn't a site no longer
/// sampled.
fn measured_for(feed: Option<&str>, state_home: &Path, now: i64) -> Option<Measure> {
    if feed == Some("") {
        return None;
    }
    let folder = state_home.join(FOLDER);
    let day = |at| fs::read_to_string(folder.join(format!("{}.jsonl", today(at))));
    let lines = [day(now - DAY), day(now)]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
    let kept = lines
        .lines()
        .any(|line| serde_json::from_str::<Value>(line).is_ok());
    if feed.is_none() && !kept {
        return None;
    }
    Some(site(&lines, now))
}

/// The measure over the hour to `now` from site.sh's lines, unjudged where
/// fewer than three samples were read.
#[must_use]
pub fn site(lines: &str, now: i64) -> Measure {
    let hour = now - 3600..now;
    let samples: Vec<Sample> = lines
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|v| {
            v.get("at")
                .and_then(Value::as_i64)
                .is_some_and(|at| hour.contains(&at))
        })
        .map(|v| Sample {
            watches: v
                .get("kinds")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .map(|(kind, s)| (kind.clone(), s.as_f64().unwrap_or(PROBE_WAIT)))
                .collect(),
            why: v
                .get("why")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(kind, why)| Some((kind.clone(), why.as_str()?.to_owned())))
                .collect(),
            error: v.get("error").and_then(Value::as_str).map(str::to_owned),
        })
        .collect();
    measured(&samples)
}

/// The middle of `times`, the middle two's mean for an even count, so three
/// slow samples of six read half way rather than as the slow one.
fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    let half = times.len() / 2;
    if times.len().is_multiple_of(2) {
        f64::midpoint(times[half - 1], times[half])
    } else {
        times[half]
    }
}

/// The measure from the hour's samples.
fn measured(samples: &[Sample]) -> Measure {
    if samples.len() < SAMPLES_AT_LEAST {
        return Measure {
            key: KEY.to_owned(),
            class: Class::Functional,
            says: format!(
                "the node's site coming live: {} of its samples this hour, too few to judge",
                samples.len()
            ),
            now: 0.0,
            target: None,
            owner: OWNER.to_owned(),
            behind: Vec::new(),
        };
    }
    let waits: Vec<f64> = samples.iter().map(Sample::wait).collect();
    let worst = waits.iter().copied().fold(0.0, f64::max);
    // The watch that held the page longest, by its own median over the
    // samples that didn't fail, so a red names which answer to look at.
    let slowest = WAITED_ON
        .iter()
        .filter_map(|kind| {
            let times: Vec<f64> = samples.iter().filter_map(|s| s.waited(kind)).collect();
            (!times.is_empty()).then(|| (*kind, median(times)))
        })
        .max_by(|(_, a), (_, b)| a.total_cmp(b));
    let mut behind = Vec::new();
    if let Some((kind, seconds)) = slowest {
        behind.push(format!("slowest watch {kind}, median {seconds:.2} s"));
    }
    behind.push(format!("worst {worst:.2} s"));
    // Why the feed left a watch the page waits on unanswered, where it
    // said, so a node the page shows broken reads as that, not as slow.
    // Counted by sample, as the page waits on each sample's watches once,
    // and the feed's words quoted, since they're the feed's, not ours.
    let unanswered: Vec<&str> = samples
        .iter()
        .filter_map(|s| {
            s.why
                .iter()
                .find(|(kind, _)| WAITED_ON.contains(&kind.as_str()))
                .map(|(_, why)| why.as_str())
        })
        .collect();
    if let Some(first) = unanswered.first() {
        let first: String = first.chars().take(120).collect();
        behind.push(format!(
            "{} of {} samples left a watch it waits on unanswered, the first as {first:?}",
            unanswered.len(),
            samples.len()
        ));
    }
    let failed: Vec<&Sample> = samples.iter().filter(|s| s.watches.is_empty()).collect();
    if let Some(first) = failed.first() {
        let error: String = first
            .error
            .as_deref()
            .unwrap_or("an unsaid error")
            .chars()
            .take(120)
            .collect();
        behind.push(format!(
            "{} of {} failed, as {error}",
            failed.len(),
            samples.len()
        ));
    }
    Measure {
        key: KEY.to_owned(),
        class: Class::Functional,
        says: format!(
            "median seconds the node's site took to come live this hour, every watch \
             it waits on answered, of {} samples",
            samples.len()
        ),
        now: (median(waits) * 100.0).round() / 100.0,
        target: Some(LIVE_AT_MOST),
        owner: OWNER.to_owned(),
        behind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_795_723_200;

    /// A sample `ago` seconds before the hour's end, of each watch's
    /// seconds, none for one unanswered.
    fn sampled(ago: i64, watches: &[(&str, Option<f64>)]) -> String {
        let kinds: serde_json::Map<String, Value> = watches
            .iter()
            .map(|(kind, s)| ((*kind).to_owned(), s.map_or(Value::Null, Value::from)))
            .collect();
        serde_json::json!({"at": NOW - ago, "kinds": kinds}).to_string()
    }

    /// A sample of each watch the page waits on, answered as `message`
    /// says and the rest quicker.
    fn waited(ago: i64, message: Option<f64>) -> String {
        sampled(
            ago,
            &[
                ("network", Some(0.1)),
                ("cell", Some(0.5)),
                ("machine", Some(0.2)),
                ("message", message),
            ],
        )
    }

    fn quick(ago: i64) -> String {
        waited(ago, Some(0.9))
    }

    #[test]
    fn a_quick_hour_is_judged_by_its_slowest_watch_and_in() {
        let m = site(&[quick(60), quick(660), quick(1260)].join("\n"), NOW);
        assert_eq!(m.target, Some(LIVE_AT_MOST), "three samples weren't judged");
        assert!(
            (m.now - 0.9).abs() < 1e-9,
            "the wait wasn't the slowest watch's: {m:?}"
        );
        assert_eq!(m.past(), None, "a quick hour read as past: {m:?}");
        assert_eq!(
            m.behind[0], "slowest watch message, median 0.90 s",
            "the slowest watch wasn't named"
        );
    }

    #[test]
    fn one_slow_watch_holds_the_page_and_is_named_behind_it() {
        let m = site(
            &[waited(60, Some(3.1)), waited(660, Some(3.1)), quick(1260)].join("\n"),
            NOW,
        );
        assert!(
            (m.now - 3.1).abs() < 1e-9,
            "two slow samples of three didn't make the median: {m:?}"
        );
        assert!(m.past().is_some(), "a slow hour read as in: {m:?}");
        assert_eq!(
            m.behind[0], "slowest watch message, median 3.10 s",
            "the slow watch wasn't named"
        );
    }

    #[test]
    fn an_unanswered_watch_or_a_failed_sample_counts_the_whole_wait() {
        let unanswered = waited(60, None);
        let failed = serde_json::json!({"at": NOW - 660, "error": "no hello"}).to_string();
        let m = site(&[unanswered, failed, quick(1260)].join("\n"), NOW);
        assert!(
            (m.now - PROBE_WAIT).abs() < 1e-9,
            "an unanswered watch and a failure didn't count the wait: {m:?}"
        );
        assert!(
            m.behind.contains(&"1 of 3 failed, as no hello".to_owned()),
            "the failure wasn't said: {:?}",
            m.behind
        );
    }

    #[test]
    fn an_even_hour_takes_the_middle_twos_mean_not_its_worst() {
        let lines = [
            waited(60, Some(0.5)),
            waited(660, Some(1.5)),
            waited(1260, Some(2.5)),
            waited(1860, Some(9.0)),
        ];
        let m = site(&lines.join("\n"), NOW);
        assert!(
            (m.now - 2.0).abs() < 1e-9,
            "four samples didn't take the mean of the middle two: {m:?}"
        );
        assert!(
            m.behind.contains(&"worst 9.00 s".to_owned()),
            "the worst wasn't said beside the median: {:?}",
            m.behind
        );
    }

    #[test]
    fn a_watch_the_page_doesnt_wait_on_holds_no_page() {
        let apart = |ago| {
            sampled(
                ago,
                &[
                    ("network", Some(0.1)),
                    ("cell", Some(0.2)),
                    ("machine", Some(0.3)),
                    ("message", Some(0.4)),
                    ("tie", Some(6.0)),
                ],
            )
        };
        let m = site(&[apart(60), apart(660), apart(1260)].join("\n"), NOW);
        assert!(
            (m.now - 0.4).abs() < 1e-9,
            "a watch apart held the page: {m:?}"
        );
        assert_eq!(
            m.behind[0], "slowest watch message, median 0.40 s",
            "a watch apart was named as the slowest"
        );
    }

    #[test]
    fn a_watch_the_page_waits_on_left_out_counts_the_whole_wait() {
        let short = |ago| {
            sampled(
                ago,
                &[
                    ("network", Some(0.1)),
                    ("cell", Some(0.2)),
                    ("message", Some(0.4)),
                ],
            )
        };
        let m = site(&[short(60), short(660), short(1260)].join("\n"), NOW);
        assert!(
            (m.now - PROBE_WAIT).abs() < 1e-9,
            "a sample without the machine watch read as live: {m:?}"
        );
        assert_eq!(
            m.behind[0], "slowest watch machine, median 20.00 s",
            "the watch left out wasn't named as the slowest"
        );
    }

    #[test]
    fn why_a_watch_went_unanswered_is_said_behind_the_hour_once_a_sample() {
        let long = format!("broken: its daemon didn't answer{}", " again".repeat(30));
        // Each sample leaves two waited-on watches unanswered, and a watch
        // apart says its own why, which no page waits on.
        let broken = |ago| {
            let mut v: Value = serde_json::from_str(&sampled(
                ago,
                &[
                    ("network", Some(0.1)),
                    ("cell", None),
                    ("machine", Some(0.2)),
                    ("message", None),
                    ("tie", None),
                ],
            ))
            .expect("a sample");
            v["why"] = serde_json::json!({
                "cell": long,
                "message": long,
                "tie": "error: a watch apart",
            });
            v.to_string()
        };
        let apart_only = |ago| {
            let mut v: Value = serde_json::from_str(&quick(ago)).expect("a sample");
            v["why"] = serde_json::json!({"tie": "error: a watch apart"});
            v.to_string()
        };
        let m = site(&[apart_only(60), broken(660), broken(1260)].join("\n"), NOW);
        let cut: String = long.chars().take(120).collect();
        assert!(
            m.behind.contains(&format!(
                "2 of 3 samples left a watch it waits on unanswered, the first as {cut:?}"
            )),
            "why the watches went unanswered wasn't said once a sample, cut to 120: {:?}",
            m.behind
        );
    }

    /// A state home holding today's file of `lines`.
    fn state_holding(lines: &[String]) -> tempfile::TempDir {
        let home = tempfile::tempdir().expect("a state home");
        let folder = home.path().join(FOLDER);
        fs::create_dir_all(&folder).expect("the site folder");
        fs::write(
            folder.join(format!("{}.jsonl", today(NOW))),
            lines.join("\n"),
        )
        .expect("today's file");
        home
    }

    #[test]
    fn an_hour_named_no_feed_measures_no_site() {
        let home = state_holding(&[quick(60), quick(660), quick(1260)]);
        assert!(
            measured_for(Some(""), home.path(), NOW).is_none(),
            "an hour named no feed measured the site"
        );
    }

    #[test]
    fn an_hour_named_a_feed_measures_it_samples_come_or_not() {
        let home = tempfile::tempdir().expect("a state home");
        let m = measured_for(
            Some("ws://sites.localhost:8484/feed/node"),
            home.path(),
            NOW,
        );
        assert_eq!(
            m.map(|m| m.target),
            Some(None),
            "a named feed with no samples wasn't measured as unjudged"
        );
    }

    #[test]
    fn an_hour_run_by_hand_measures_what_was_sampled() {
        let home = state_holding(&[quick(60), quick(660), quick(1260)]);
        let m = measured_for(None, home.path(), NOW);
        assert_eq!(
            m.and_then(|m| m.target),
            Some(LIVE_AT_MOST),
            "an hour by hand didn't judge the samples there"
        );
        let empty = tempfile::tempdir().expect("a state home");
        assert!(
            measured_for(None, empty.path(), NOW).is_none(),
            "an hour by hand with no samples measured the site"
        );
        // Earlier samples alone, with the sampler quiet since, judge
        // nothing, yet the site stays measured, unjudged, so a run by hand
        // can't settle the site's ask as no longer sampled.
        let quiet = state_holding(&[quick(3 * 3600), quick(4 * 3600), quick(5 * 3600)]);
        assert_eq!(
            measured_for(None, quiet.path(), NOW).map(|m| m.target),
            Some(None),
            "an hour by hand with samples kept but none of its own wasn't unjudged"
        );
    }

    #[test]
    fn too_few_samples_in_the_hour_leave_it_unjudged() {
        let outside = quick(3700);
        let m = site(&[quick(60), quick(660), outside].join("\n"), NOW);
        assert_eq!(m.target, None, "two samples in the hour were judged: {m:?}");
        assert!(
            m.says.contains("2 of its samples"),
            "the count wasn't said: {m:?}"
        );
    }
}
