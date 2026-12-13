//! The card: the last hour of the cycle in a few plain lines, written to a
//! file each tick so whoever steers the work can read it whether or not
//! the session keeping the cycle fast is there.

use std::fmt::Write;

use crate::stats::spread;
use crate::watch::Snapshot;

/// How long after it lands the card names a merge not on yet.
pub const NOT_ON_FOR: i64 = 6 * 3600;

/// The card for the hour before `s.now`, with `clock` turning a time into
/// the hour and minute it reads as here.
#[must_use]
pub fn card(s: &Snapshot, clock: impl Fn(i64) -> String) -> String {
    let since = s.now - 3600;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Card at {} (the hour since {})",
        clock(s.now),
        clock(since)
    );
    delivery(&mut out, s, &clock);
    machine(&mut out, s);
    net(&mut out, s, &clock);
    out
}

#[expect(clippy::cast_precision_loss, reason = "seconds within a lifetime")]
fn minutes(secs: i64) -> f64 {
    secs as f64 / 60.0
}

/// The hour's merges, how long each took to reach the machine, and its
/// switches.
fn delivery(out: &mut String, s: &Snapshot, clock: &impl Fn(i64) -> String) {
    let since = s.now - 3600;
    let merged: Vec<_> = s.landings.iter().filter(|l| l.merge.at >= since).collect();
    let tests_only = merged.iter().filter(|l| l.merge.tests_only()).count();
    // Said only where there is one, so the line reads as it did on an
    // hour that merged nothing to the harness alone.
    let installed = match merged.iter().filter(|l| l.merge.install_only()).count() {
        0 => String::new(),
        n => format!(", {n} the harness's install alone brings"),
    };
    let _ = writeln!(
        out,
        "Core: {} merged ({tests_only} tests or docs only{installed}).",
        merged.len()
    );
    let to_merge: Vec<f64> = merged
        .iter()
        .filter(|l| !l.merge.boot())
        .filter_map(|l| l.merge.last_commit.map(|c| minutes(l.merge.at - c)))
        .collect();
    line(
        out,
        "Last commit to merge, outside boot (target median 20)",
        &to_merge,
    );
    let mut on: Vec<(f64, String)> = merged
        .iter()
        .filter(|l| l.merge.switched_on())
        .filter_map(|l| {
            l.on.as_ref()
                .map(|look| (minutes(look.at - l.merge.at), l.merge.name()))
        })
        .collect();
    let times: Vec<f64> = on.iter().map(|(m, _)| *m).collect();
    line(out, "Merge to on (target median 18)", &times);
    on.sort_by(|a, b| b.0.total_cmp(&a.0));
    if !on.is_empty() {
        let worst: Vec<String> = on
            .iter()
            .take(3)
            .map(|(m, n)| format!("{n} {m:.0}"))
            .collect();
        let _ = writeln!(out, "  slowest: {}", worst.join(", "));
    }
    let waiting: Vec<String> = s
        .landings
        .iter()
        .filter(|l| l.on.is_none() && l.merge.switched_on() && s.now - l.merge.at < NOT_ON_FOR)
        .map(|l| format!("{} {} min", l.merge.name(), (s.now - l.merge.at) / 60))
        .collect();
    if !waiting.is_empty() {
        let _ = writeln!(out, "  not on yet: {}", waiting.join(", "));
    }
    let switches: Vec<i64> = s
        .follower
        .looks
        .iter()
        .filter(|l| l.switched && l.at >= since)
        .map(|l| l.at)
        .collect();
    let last = switches
        .last()
        .map_or_else(|| "none".to_owned(), |&at| clock(at));
    let _ = writeln!(out, "  switches: {}, last at {last}", switches.len());
}

/// The hour's VM runs and the machine's pressure and memory.
fn machine(out: &mut String, s: &Snapshot) {
    let since = s.now - 3600;
    let vm: Vec<_> = s.runs.iter().filter(|r| r.vm() && r.at >= since).collect();
    let ok = vm.iter().filter(|r| r.status == 0).count();
    let waits: Vec<f64> = vm
        .iter()
        .filter_map(|r| r.waited.map(|w| w / 60.0))
        .collect();
    let _ = writeln!(out, "VM runs: {}, {ok} passed.", vm.len());
    line(out, "VM wait for a builder (target median 2)", &waits);

    let percent = |c: Option<f64>| c.map_or_else(|| "unknown".to_owned(), |c| format!("{c:.0}%"));
    let _ = writeln!(
        out,
        "CPU pressure over five minutes: {} (target 15 from agents' work), {} in what \
         Joel uses.",
        percent(s.cpu_avg300),
        percent(s.joel_cpu_avg300)
    );
    let _ = writeln!(
        out,
        "Memory: {:.0} GiB available, {:.0} GiB of swap in use.",
        s.available_gib, s.swap_gib
    );
    let _ = match s.last_oom_kill {
        Some(at) => writeln!(
            out,
            "  last machine-wide out-of-memory kill {:.1} h ago (target a week).",
            minutes(s.now - at) / 60.0
        ),
        None => writeln!(out, "  no machine-wide out-of-memory kill this week."),
    };
}

/// The longest stretch of a hold's words the card gives.
const HELD_WHY_CHARS: usize = 120;

/// How far the net trails main, and whether the watching session is there.
/// A hold on the net is said first, as what stops it, rather than its
/// lag, which read as gating gone stale while a hold stood: the hold stops
/// only the watch after each merge, never a change's gate before it.
fn net(out: &mut String, s: &Snapshot, clock: &impl Fn(i64) -> String) {
    match (&s.round, crate::watch::held::standing(s)) {
        (round, Some(hold)) => {
            let by = hold
                .from
                .as_deref()
                .map_or_else(String::new, |from| format!(" by {}", one_line(from)));
            let why: String = one_line(hold.why.trim())
                .chars()
                .take(HELD_WHY_CHARS)
                .collect();
            let why = if why.is_empty() {
                String::new()
            } else {
                format!(" ({why})")
            };
            let last = round.as_ref().map_or_else(String::new, |round| {
                format!(
                    "; it last tested {}, {} merges behind main",
                    round.head.chars().take(9).collect::<String>(),
                    round.behind
                )
            });
            let _ = writeln!(
                out,
                "The net's watch after each merge is held since {}{by}{why}, which holds no \
                 gate before a merge{last}.",
                clock(hold.since)
            );
        }
        (Some(round), None) => {
            let what = if round.testing {
                "tests"
            } else {
                "tests nothing now; it last saw"
            };
            let _ = writeln!(
                out,
                "The net {what} {} ({} merges behind main), merged {} min ago.",
                round.head.chars().take(9).collect::<String>(),
                round.behind,
                (s.now - round.merged) / 60
            );
        }
        (None, None) => {
            let _ = writeln!(out, "The net is caught up with main.");
        }
    }
    // What the net said, at the time it said it, never what stands: a
    // round may have ended since, and the line above says what it tests.
    if let Some(unwatched) = &s.net_unwatched {
        let _ = writeln!(
            out,
            "  at {} it said {}.",
            clock(unwatched.at),
            crate::net::unended(unwatched)
        );
    }
    // Each test held is a line: the net reverts nothing, so each stands
    // until its own break is mended.
    for hold in s.net_holds.known().unwrap_or_default() {
        let _ = writeln!(
            out,
            "  it holds switches since {} on {}, broken by {}, which nothing has mended.",
            clock(hold.at),
            one_line(&hold.test),
            crate::watch::broken::blamed(hold)
        );
    }
    // Unread is neither held nor not: said, so a card with no hold on it
    // isn't read as main free to switch.
    if let Some(why) = s.net_holds.unread() {
        let _ = writeln!(
            out,
            "  whether it holds switches is unknown: its holds couldn't be read ({}).",
            one_line(why)
        );
    }
    if s.watched {
        let watcher = if s.watcher_alive { "there" } else { "gone" };
        let card_at = s.last_card.map_or_else(|| "none".to_owned(), clock);
        let _ = writeln!(
            out,
            "The session keeping the cycle fast is {watcher}; its last card went at {card_at}."
        );
    }
}

/// A peer's `words` as one line of the card, each control, line or
/// paragraph separator and direction mark a space, so nothing in them can
/// start a line, or turn one, that reads as the card's own.
pub fn one_line(words: &str) -> String {
    words
        .chars()
        .map(|c| {
            let breaks = c.is_control()
                || matches!(
                    c,
                    '\u{2028}' | '\u{2029}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}'
                        | '\u{2066}'..='\u{2069}'
                );
            if breaks { ' ' } else { c }
        })
        .collect()
}

/// Another's `words` as cadence says them between double quotes:
/// cleaned as the hour's card is (`hour::measures::ruled::clean`),
/// their ends trimmed, a double quote, a curly one or a backtick in
/// them said as a single quote, so they can't close the quote they
/// are told in, or open a span of code round it, and write the rest
/// of the sentence as cadence's, and no more than `at_most`
/// characters of them, with a mark where more followed.
#[must_use]
pub fn quoted(words: &str, at_most: usize) -> String {
    let cleaned =
        crate::hour::measures::ruled::clean(words).replace(['"', '`', '\u{201c}', '\u{201d}'], "'");
    let whole = cleaned.trim();
    let mut cut: String = whole.chars().take(at_most).collect();
    if cut.len() < whole.len() {
        cut.push('…');
    }
    cut
}

fn line(out: &mut String, what: &str, xs: &[f64]) {
    let _ = match spread(xs) {
        Some(s) => writeln!(out, "{what}: {s}."),
        None => writeln!(out, "{what}: none."),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{Look, Merge, NetHolds, Run};
    use crate::watch::Landing;

    #[test]
    fn a_card_says_the_hours_merges_switches_and_runs() {
        let now = 100_000;
        let merge = Merge {
            sha: "abc".into(),
            at: now - 1200,
            pr: Some(2066),
            last_commit: Some(now - 1500),
            files: vec!["tools/merge-net/src/watch.rs".into()],
        };
        let look = Look {
            at: now - 600,
            core: "abc".into(),
            switched: true,
        };
        let s = Snapshot {
            now,
            landings: vec![Landing {
                merge,
                on: Some(look.clone()),
            }],
            follower: crate::records::Follower {
                looks: vec![look],
                ..Default::default()
            },
            runs: vec![Run {
                at: now - 60,
                on: "nix-offload-vm".into(),
                seconds: 300.0,
                waited: Some(30.0),
                status: 0,
                ..Run::default()
            }],
            cpu_avg300: Some(12.0),
            joel_cpu_avg300: Some(1.0),
            last_oom_kill: Some(now - 9 * 3600),
            watched: true,
            watcher_alive: true,
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        for want in [
            "Core: 1 merged (0 tests or docs only).",
            "Last commit to merge, outside boot (target median 20): median 5.0",
            "Merge to on (target median 18): median 10.0",
            "slowest: #2066 10",
            "switches: 1, last at t99400",
            "VM runs: 1, 1 passed.",
            "VM wait for a builder (target median 2): median 0.5",
            "CPU pressure over five minutes: 12% (target 15 from agents' work), 1% in what Joel",
            "The net is caught up with main.",
            "last machine-wide out-of-memory kill 9.0 h ago",
            "is there; its last card went at none.",
        ] {
            assert!(text.contains(want), "missing {want:?} in\n{text}");
        }
    }

    /// A switch brings a session none of the harness, so a merge only
    /// the harness's install brings is timed to no switch, nor said to
    /// wait on one.
    #[test]
    fn a_merge_the_harnesss_install_alone_brings_is_timed_to_no_switch() {
        let now = 100_000;
        let landed = |sha: &str, pr: Option<u32>, ago: i64, file: &str, on: Option<Look>| Landing {
            merge: Merge {
                sha: sha.into(),
                at: now - ago,
                pr,
                last_commit: None,
                files: vec![file.into()],
            },
            on,
        };
        let harness =
            |sha: &str, on: Option<Look>| landed(sha, None, 1200, "harness/extensions/a.ts", on);
        let look = Look {
            at: now - 600,
            core: "abc".into(),
            switched: true,
        };
        let s = Snapshot {
            now,
            landings: vec![harness("abc", Some(look.clone())), harness("def", None)],
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        for want in [
            "Core: 2 merged (0 tests or docs only, 2 the harness's install alone brings).",
            "Merge to on (target median 18): none.",
        ] {
            assert!(text.contains(want), "missing {want:?} in\n{text}");
        }
        assert!(
            !text.contains("not on yet") && !text.contains("slowest"),
            "a merge to the harness alone was timed to a switch, or said to wait on one:\n{text}"
        );
        // Beside merges a switch does bring, one on and one waiting, the
        // two lines name those alone.
        let file = "modules/pi/home.nix";
        let s = Snapshot {
            now,
            landings: vec![
                harness("abc", Some(look.clone())),
                harness("def", None),
                landed("aaa", Some(7), 1200, file, Some(look)),
                landed("bbb", Some(8), 300, file, None),
            ],
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        for want in [
            "Core: 4 merged (0 tests or docs only, 2 the harness's install alone brings).",
            "  slowest: #7 10\n",
            "  not on yet: #8 5 min\n",
        ] {
            assert!(text.contains(want), "missing {want:?} in\n{text}");
        }
    }

    #[test]
    fn a_net_between_rounds_behind_main_is_not_said_caught_up() {
        let s = Snapshot {
            now: 100_000,
            round: Some(crate::net::Round {
                head: "7ee4bf22c8fa".into(),
                merged: 100_000 - 3 * 3600,
                behind: 40,
                testing: false,
            }),
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        let want = "The net tests nothing now; it last saw 7ee4bf22c (40 merges behind main)";
        assert!(text.contains(want), "missing {want:?} in\n{text}");
    }

    #[test]
    fn the_nets_word_that_no_round_watched_main_is_a_line_under_what_it_tests() {
        let s = Snapshot {
            now: 100_000,
            net_unwatched: Some(crate::net::Unwatched {
                since: 98_000,
                rounds: 6,
                at: 99_200,
                past: Some("7ee4bf22c".into()),
                why: "main couldn't be fetched\nThe net is caught up".into(),
            }),
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        let want = "The net is caught up with main.\n  at t99200 it said 6 rounds of the net in \
                    a row hadn't ended over 20 min, so no round watched main past 7ee4bf22c; \
                    the last said \"main couldn't be fetched The net is caught up\".\n";
        assert!(text.contains(want), "missing {want:?} in\n{text}");
        let calm = card(&Snapshot::default(), |t| format!("t{t}"));
        assert!(
            !calm.contains("it said"),
            "a net that said nothing was given words:\n{calm}"
        );
    }

    /// Read as the first hold alone and by a revert's words, the card
    /// named one test of two held and a revert no net tries now.
    #[test]
    fn each_test_the_net_holds_switches_on_is_a_line_naming_the_merge_it_blames() {
        let hold =
            |test: &str, at: i64, pr: Option<u64>, bad: Option<&str>| crate::records::NetHold {
                at,
                test: test.into(),
                bad_pr: pr,
                bad: bad.map(str::to_owned),
            };
        let s = Snapshot {
            now: 100_000,
            net_holds: NetHolds::Read(vec![
                hold("vm-a", 99_000, Some(85061), Some("c2100f3a9")),
                hold(
                    "vm-b\nThe net is caught up",
                    99_500,
                    None,
                    Some("012345678"),
                ),
                hold("vm-c", 99_600, None, None),
            ]),
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        let said: Vec<&str> = text
            .lines()
            .filter(|line| line.contains("holds switches"))
            .collect();
        assert_eq!(
            said,
            [
                "  it holds switches since t99000 on vm-a, broken by #85061, which nothing \
                 has mended.",
                "  it holds switches since t99500 on vm-b The net is caught up, broken by \
                 the merge 012345678, which nothing has mended.",
                "  it holds switches since t99600 on vm-c, broken by a merge it doesn't \
                 name, which nothing has mended.",
            ],
            "the card didn't give each test held a line of its own:\n{text}"
        );
        assert!(
            !text.contains("revert"),
            "the card named a revert no net tries:\n{text}"
        );
        let calm = card(&Snapshot::default(), |t| format!("t{t}"));
        assert!(
            !calm.contains("holds switches"),
            "a net holding nothing was said to hold switches:\n{calm}"
        );
        // Holds that couldn't be read are said so, with why, on one line.
        let unread = Snapshot {
            now: 100_000,
            net_holds: NetHolds::Unread("Permission denied\n(os error 13)".into()),
            ..Snapshot::default()
        };
        let text = card(&unread, |t| format!("t{t}"));
        assert!(
            text.contains(
                "\n  whether it holds switches is unknown: its holds couldn't be read \
                 (Permission denied (os error 13)).\n"
            ),
            "holds that couldn't be read left the card saying nothing of them:\n{text}"
        );
    }

    #[test]
    fn a_held_net_is_said_held_by_whom_and_since_when_not_behind() {
        // On 28 November the card said "The net tests 325900812 (106
        // merges behind main)" while A210E4CA had held the watch since
        // 21:21 the day before, which read as gating gone stale.
        let s = Snapshot {
            now: 100_000,
            round: Some(crate::net::Round {
                head: "325900812abc".into(),
                merged: 100_000 - 17 * 3600,
                behind: 106,
                testing: true,
            }),
            net_held: Some(100_000 - 60),
            net_held_since: Some(crate::watch::held::NetHeld {
                since: 100_000 - 17 * 3600,
                // A hold's words break no card line (#7485's second
                // round, F42), by a line separator or a bidi override
                // either (its third, F81).
                why: "hold merge-net's watch\nuntil\u{2028}#7367 \u{202e}lands".into(),
                from: Some("A210E4CA\u{2029}".into()),
            }),
            ..Snapshot::default()
        };
        let text = card(&s, |t| format!("t{t}"));
        let want = "The net's watch after each merge is held since t38800 by A210E4CA  \
                    (hold merge-net's watch until #7367  lands), which holds no gate before \
                    a merge; it last tested 325900812, 106 merges behind main.";
        assert!(text.contains(want), "missing {want:?} in\n{text}");
        assert!(
            !text.contains("The net tests 325900812"),
            "a held net was said testing:\n{text}"
        );
        let stale = Snapshot {
            net_held: Some(100_000 - crate::watch::HELD_FRESH_S - 60),
            ..s
        };
        let text = card(&stale, |t| format!("t{t}"));
        assert!(
            text.contains("The net tests 325900812 (106 merges behind main)"),
            "a hold the net no longer finds was said standing:\n{text}"
        );
    }
}
