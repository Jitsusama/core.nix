//! Where the net stands against main: the head its round tests, or between
//! rounds the head it last saw, and when that lags long enough to be said.

use std::fs;
use std::path::Path;

use crate::watch::Breach;

/// The net's round this many hours behind main's head.
pub const NET_BEHIND_H: f64 = 3.0;

/// The most of what the net's last round said of itself that is said on,
/// with a mark where more followed: git and nix write it, and the net
/// keeps up to 400 letters of it.
const UNWATCHED_WHY_CHARS: usize = 200;

/// The net's round: the head it tests, when that head merged, and how many
/// merges main has past it.
#[derive(Debug, Clone, PartialEq)]
pub struct Round {
    pub head: String,
    pub merged: i64,
    pub behind: usize,
    /// Whether a round tests `head` now, or the net, between rounds, last
    /// saw it: on 10 November the net tested nothing past 19:56's head for
    /// hours while a search ran, and the card said it was caught up.
    pub testing: bool,
}

/// The net's lag at `now`, once its head is past `NET_BEHIND_H` old, and
/// again each time its age doubles, so a long search is known once said.
/// A round at main's head lags nothing, however old the head, since no
/// merge waits on it.
#[must_use]
pub fn lag(round: &Round, now: i64) -> Option<Breach> {
    #[expect(clippy::cast_precision_loss, reason = "seconds within a lifetime")]
    let hours = (now - round.merged) as f64 / 3600.0;
    if hours <= NET_BEHIND_H || round.behind == 0 {
        return None;
    }
    let mut tier = NET_BEHIND_H;
    while tier * 2.0 <= hours {
        tier *= 2.0;
    }
    let short: String = round.head.chars().take(9).collect();
    let what = if round.testing {
        format!("the net's round at {short}")
    } else {
        format!("the net, between rounds, last saw {short}, which")
    };
    Some(Breach {
        key: format!("net:{short}:{tier}"),
        text: format!(
            "{what} is {hours:.1} h old, {} merges behind main",
            round.behind
        ),
    })
}

/// The net aborting itself for hanging: when, from its finding's `at`, and
/// how long it had said nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hung {
    pub at: i64,
    pub quiet_minutes: i64,
}

/// The net's findings of itself of one `kind` kept in its `findings` folder
/// since `since`. Its findings are named for when they were kept and what
/// they're about, so only the net's own since then are read, never the
/// thousands of others. One kept in the second another of the net's was,
/// at the same head, is named for its kind too.
fn of_itself(findings: &Path, since: i64, kind: &str) -> Vec<serde_json::Value> {
    let second = format!("-net-{kind}.json");
    named_since(findings, since, |name| {
        name.ends_with("-net.json") || name.ends_with(&second)
    })
    .into_iter()
    .filter(|finding| finding["kind"] == kind)
    .collect()
}

/// The newest hang the net kept in its `findings` folder since `since`.
#[must_use]
pub fn hung(findings: &Path, since: i64) -> Option<Hung> {
    of_itself(findings, since, "stalled")
        .into_iter()
        .filter_map(|finding| {
            Some(Hung {
                at: finding["at"].as_i64()?,
                quiet_minutes: finding["quiet_minutes"].as_i64().unwrap_or_default(),
            })
        })
        .max_by_key(|hung| hung.at)
}

/// The net saying its rounds go on not ending, so that no round watched
/// main: when the first of them began, how many in a row hadn't ended when
/// it said so and when that was, the head main was watched to where the
/// net named one, and what the last round said of itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unwatched {
    pub since: i64,
    pub rounds: u64,
    pub at: i64,
    pub past: Option<String>,
    pub why: String,
}

/// The newest time since `since` the net kept, in its `findings` folder,
/// that its rounds weren't ending. One with no time it was said at, or
/// none its first round began at, is left out: nothing says when it was.
#[must_use]
pub fn unwatched(findings: &Path, since: i64) -> Option<Unwatched> {
    // A head is said in cadence's own sentence, so only what reads as a
    // commit is one.
    let head = |finding: &serde_json::Value, field: &str| {
        finding[field]
            .as_str()
            .filter(|text| text.len() >= 7 && text.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .map(|text| text.chars().take(9).collect::<String>())
    };
    of_itself(findings, since, "unwatched")
        .into_iter()
        .filter_map(|finding| {
            Some(Unwatched {
                since: finding["since"].as_i64()?,
                rounds: finding["rounds"].as_u64().unwrap_or_default(),
                at: finding["at"].as_i64()?,
                past: head(&finding, "passed").or_else(|| head(&finding, "commit")),
                why: finding["why"].as_str().unwrap_or_default().to_owned(),
            })
        })
        .max_by_key(|unwatched| unwatched.at)
}

/// What the net said of main going unwatched, as the watcher is told it
/// and the card says it: the minutes its rounds had gone on not ending when
/// it said so, never the minutes since, as a round may have ended after.
/// The round's own words are another's, and quoted as such
/// ([`crate::card::quoted`]).
#[must_use]
pub fn unended(unwatched: &Unwatched) -> String {
    let minutes = unwatched.at.saturating_sub(unwatched.since) / 60;
    let past = unwatched
        .past
        .as_ref()
        .map_or_else(String::new, |head| format!(" past {head}"));
    let why = crate::card::quoted(&unwatched.why, UNWATCHED_WHY_CHARS);
    let why = if why.is_empty() {
        "it gave no reason".to_owned()
    } else {
        format!("the last said \"{why}\"")
    };
    format!(
        "{} rounds of the net in a row hadn't ended over {minutes} min, so no round \
         watched main{past}; {why}",
        unwatched.rounds
    )
}

/// What the watcher is told of main going unwatched, once for the rounds
/// that began it, however long they go on.
#[must_use]
pub fn unguarded(unwatched: &Unwatched) -> Breach {
    Breach {
        key: format!("unwatched:{}", unwatched.since),
        text: format!(
            "{}. A merge waits for no round, so until one ends nothing tells of a break \
             on main",
            unended(unwatched)
        ),
    }
}

/// What the watcher is told of a hang, once: it is the net's own fault, and
/// the stacks name the lock.
#[must_use]
pub fn hang(hung: &Hung) -> Breach {
    Breach {
        key: format!("hung:{}", hung.at),
        text: format!(
            "the net hung, saying nothing for {} min with every thread on a lock, and aborted \
             to start again; its threads' stacks are in `coredumpctl info merge-net`",
            hung.quiet_minutes
        ),
    }
}

/// The findings the net kept in `findings` since `since`, by the moment
/// each is named for.
#[must_use]
pub fn kept_since(findings: &Path, since: i64) -> Vec<serde_json::Value> {
    named_since(findings, since, |_| true)
}

/// The findings in `findings` named for a moment at or after `since` whose
/// file names `wanted` takes. One that can't be read is said on stderr and
/// left out, so the journal dates what a tick didn't judge; one gone since
/// the folder was listed, or not yet whole JSON, is one being written or
/// cleared, which the next tick reads as it then stands.
fn named_since(
    findings: &Path,
    since: i64,
    wanted: impl Fn(&str) -> bool,
) -> Vec<serde_json::Value> {
    let Ok(entries) = fs::read_dir(findings) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let at = name.split('-').next()?.parse::<i64>().ok()?;
            if at < since || !wanted(&name) {
                return None;
            }
            match fs::read_to_string(entry.path()) {
                Ok(text) => serde_json::from_str(&text).ok(),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => {
                    eprintln!("cadence: the net's finding {name} went unread: {error}");
                    None
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nets_newest_hang_since_is_read_from_its_findings_alone() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let findings = scratch.path().to_path_buf();
        let keep = |name: &str, kind: &str, at: i64| {
            let finding = serde_json::json!({"kind": kind, "at": at, "quiet_minutes": 21});
            fs::write(findings.join(name), finding.to_string()).expect("a finding wasn't kept");
        };
        keep("90-aaaa-net.json", "stalled", 90);
        keep("200-aaaa-net.json", "stalled", 200);
        keep("210-aaaa-net-stalled.json", "stalled", 210);
        keep("300-aaaa-vm-a.json", "stalled", 300);
        keep("400-aaaa-net.json", "reverted", 400);
        keep("500-aaaa-net-unwatched.json", "stalled", 500);
        let read = hung(&findings, 100);
        let old = hung(&findings, 250);
        assert_eq!(
            read,
            Some(Hung {
                at: 210,
                quiet_minutes: 21
            }),
            "the net's newest hang since 100, one named for its kind too, wasn't read alone"
        );
        assert_eq!(old, None, "a hang before since was read");
        assert_eq!(
            hang(&read.unwrap()).key,
            "hung:210",
            "a hang isn't said once"
        );
    }

    #[test]
    fn the_nets_word_that_no_round_watched_main_is_read_newest_and_keyed_by_its_rounds() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let findings = scratch.path().to_path_buf();
        let keep = |name: &str, finding: serde_json::Value| {
            fs::write(findings.join(name), finding.to_string()).expect("a finding wasn't kept");
        };
        let told = |at: i64, rounds: u64, passed: &str| {
            serde_json::json!({
                "kind": "unwatched", "test": "net", "commit": "0123456789abcdef",
                "passed": passed, "since": 990, "rounds": rounds, "at": at,
                "why": "changed-checks failed:\nerror: attribute 'x' missing",
            })
        };
        keep("1890-012345678-net.json", told(1890, 5, "none yet"));
        keep(
            "2400-012345678-net-unwatched.json",
            told(2400, 9, "fedcba9876543210"),
        );
        keep(
            "2500-012345678-vm-a.json",
            told(2500, 11, "fedcba9876543210"),
        );
        keep(
            "2600-012345678-net.json",
            serde_json::json!({"kind": "stalled", "at": 2600}),
        );
        keep(
            "2700-012345678-net.json",
            serde_json::json!({"kind": "unwatched", "rounds": 12}),
        );
        let read = unwatched(&findings, 1000).expect("the net's word wasn't read");
        assert_eq!(
            read,
            Unwatched {
                since: 990,
                rounds: 9,
                at: 2400,
                past: Some("fedcba987".into()),
                why: "changed-checks failed:\nerror: attribute 'x' missing".into(),
            },
            "the net's newest word since 1000 wasn't read alone, with the head it passed"
        );
        assert_eq!(
            unwatched(&findings, 2401),
            None,
            "a word before since, another test's, another kind's or one with no time was read"
        );
        let breach = unguarded(&read);
        assert_eq!(
            breach.key, "unwatched:990",
            "rounds not ending aren't told once, by when the first began"
        );
        assert_eq!(
            breach.text,
            "9 rounds of the net in a row hadn't ended over 23 min, so no round watched main \
             past fedcba987; the last said \"changed-checks failed: error: attribute 'x' \
             missing\". A merge waits for no round, so until one ends nothing tells of a \
             break on main",
            "the net's word wasn't said as one line, with how long and past which head"
        );
    }

    #[test]
    fn a_word_naming_no_head_it_passed_and_no_reason_says_the_head_it_began_on() {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let finding = serde_json::json!({
            "kind": "unwatched", "test": "net", "commit": "0123456789abcdef",
            "passed": "none yet", "since": 990, "rounds": 2, "at": 1890,
        });
        fs::write(
            scratch.path().join("1890-012345678-net.json"),
            finding.to_string(),
        )
        .expect("a finding wasn't kept");
        let read = unwatched(scratch.path(), 1000).expect("the net's word wasn't read");
        assert_eq!(
            unended(&read),
            "2 rounds of the net in a row hadn't ended over 15 min, so no round watched main \
             past 012345678; it gave no reason",
            "a head that isn't a commit was said, or a reason was made up"
        );
        let headless = Unwatched { past: None, ..read };
        assert_eq!(
            unended(&headless),
            "2 rounds of the net in a row hadn't ended over 15 min, so no round watched main; \
             it gave no reason",
            "a word naming no head at all named one"
        );
        let opens = "it said \"no\" ";
        let wordy = Unwatched {
            why: format!("{opens}{}\n", "x".repeat(UNWATCHED_WHY_CHARS)),
            ..headless
        };
        let cut = "x".repeat(UNWATCHED_WHY_CHARS - opens.len());
        assert!(
            unended(&wordy).ends_with(&format!("; the last said \"it said 'no' {cut}…\"")),
            "a reason wasn't cut to its bound and marked, or a quote in it closed cadence's: {}",
            unended(&wordy)
        );
    }

    #[test]
    fn the_nets_lag_is_said_at_three_hours_then_at_each_doubling() {
        let round = |hours: i64, testing| Round {
            head: "cb5b9b12dce0".into(),
            merged: 100_000 - hours * 3600,
            behind: 5,
            testing,
        };
        assert_eq!(
            lag(&round(2, true), 100_000),
            None,
            "a lag under three hours was said"
        );
        assert_eq!(
            lag(&round(4, true), 100_000).unwrap().key,
            "net:cb5b9b12d:3"
        );
        let caught_up = Round {
            behind: 0,
            ..round(7, true)
        };
        assert_eq!(
            lag(&caught_up, 100_000),
            None,
            "a round at main's head was said to lag, with no merge waiting on it"
        );
        let said = lag(&round(7, false), 100_000).unwrap();
        assert_eq!(said.key, "net:cb5b9b12d:6");
        assert!(
            said.text
                .starts_with("the net, between rounds, last saw cb5b9b12d"),
            "a net testing nothing was said to be in a round: {}",
            said.text
        );
    }
}
