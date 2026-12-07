//! What the cycle's records say now, and which targets that misses;
//! `asking.rs` says whom cadence asks about each.

use crate::elsewhere::Failing;
use crate::net::{Round, lag};
use crate::records::{Follower, Look, Merge, NetHold, Revert, Run};
use crate::stats::spread;

pub mod asleep;
pub mod budgets;
pub mod down;
pub mod held;
pub mod there;

/// A merge not on the machine this long after it merged, in minutes.
pub const NOT_ON_MIN: i64 = 20;
/// How recently the net must have found the machine held for the hold to
/// stand still, in seconds: it looks again each minute while held.
pub const HELD_FRESH_S: i64 = 180;
/// A VM run's median wait for a builder over the last hour, past which it
/// is said, in minutes; the target is 2, and a few slow runs aren't a trend.
pub const VM_WAIT_MEDIAN_MIN: f64 = 5.0;
/// CPU pressure over five minutes in what Joel uses, his apps' or his
/// session's slice, past which it is said. The machine-wide figure stays on
/// the card alone: on 10 November it was asked about at 53% and 41%, both
/// times carried by the agents' jobs, which rank behind him by design,
/// while his own slices waited under 1%, so no answer changed anything.
pub const JOEL_CPU_AVG300: f64 = 10.0;
/// The net holding main with no revert under way this long, in minutes:
/// every merge waits off the machine until the merge that broke a test is
/// fixed forward or reverted by hand, and on 6 November a revert that
/// conflicted left it so with only a log line said.
pub const HELD_UNREVERTED_MIN: i64 = 10;
/// The net's first revert still landing this long, in minutes, is stuck:
/// its changed-checks took 6 to 26 minutes on 12 November, when a revert
/// of #3613 was called stuck at 10 while they ran.
pub const REVERT_LANDING_MIN: i64 = 40;

/// A merge, and the look that put it on the machine, when one has.
#[derive(Debug, Clone, PartialEq)]
pub struct Landing {
    pub merge: Merge,
    pub on: Option<Look>,
}

/// Everything the watch and the card read, gathered at one moment.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub now: i64,
    pub landings: Vec<Landing>,
    pub follower: Follower,
    /// The realm's other machines whose newest update failed.
    pub failing_elsewhere: Vec<Failing>,
    pub runs: Vec<Run>,
    pub cpu_avg300: Option<f64>,
    /// The higher of Joel's apps' and session's CPU pressure over five
    /// minutes.
    pub joel_cpu_avg300: Option<f64>,
    pub available_gib: f64,
    pub swap_gib: f64,
    /// When the newest machine-wide out-of-memory kill in the last week was.
    pub last_oom_kill: Option<i64>,
    pub round: Option<Round>,
    /// The net's hold on switching, while a test it broke is unfixed.
    pub net_hold: Option<NetHold>,
    /// When the net last found a hold on the machine starting nothing,
    /// which stops switches too.
    pub net_held: Option<i64>,
    /// That hold, once the net says since when it stood and who sent it.
    pub net_held_since: Option<held::NetHeld>,
    /// Each budget's allowances as spend-watch last stood them.
    pub budgets: Vec<budgets::Allowance>,
    /// Why spend-watch's standing couldn't be read, or wasn't fresh, so no
    /// budget is watched.
    pub budgets_unwatched: Option<String>,
    /// The machine's sleep in this boot, or None where the kernel's boot or
    /// clocks can't be read.
    pub asleep: Option<asleep::Asleep>,
    pub net_hung: Option<crate::net::Hung>,
    /// Whether a watcher was named, so its being there is read at all.
    pub watched: bool,
    pub watcher_alive: bool,
    /// The watcher's session, for the orchestrator to restart it by.
    pub watcher_session: Option<String>,
    /// The machine that session was last on, when it isn't this one.
    pub watcher_on: Option<String>,
    /// When the watcher last sent the orchestrator a card.
    pub last_card: Option<i64>,
    /// The ids the watcher's messages answer.
    pub answered: Vec<String>,
    /// Who switches the machine, as the `switch.` owner names it: the
    /// alarms only a switch answers go to it, or to the watcher when no
    /// one is named.
    pub switcher: Option<String>,
    /// The ids each session other than the watcher answers, by the address
    /// a question still waiting was sent to, so a reply settles only what
    /// its sender was asked, whoever owns switching now.
    pub answered_by: std::collections::BTreeMap<String, Vec<String>>,
}

/// A target missed: a key it is said under once, and what to say.
#[derive(Debug, Clone, PartialEq)]
pub struct Breach {
    pub key: String,
    pub text: String,
}

/// The targets the snapshot misses now.
#[must_use]
pub fn breaches(s: &Snapshot) -> Vec<Breach> {
    let hour = s.now / 3600;
    let mut out = Vec::new();
    if let Some(breach) = not_on(s) {
        out.push(breach);
    }
    if let Some(breach) = switch_failing(s) {
        out.push(breach);
    }
    out.extend(s.failing_elsewhere.iter().map(|f| failing_there(f, s.now)));
    // Said at once, unlike a merge not on yet: after this refusal the
    // follower asks no more, so nothing moves until someone asks with a
    // hold sent, and sessions-kitty joined the held daemons on 9 November.
    if let Some((at, why)) = &s.follower.held {
        let why: String = why.chars().take(240).collect();
        out.push(Breach {
            key: format!("heldfor:{at}"),
            text: format!(
                "an update was refused {} min ago, and the follower asks no more until someone \
                 asks with a hold sent: {why}",
                (s.now - at) / 60
            ),
        });
    }
    let waits: Vec<f64> = s
        .runs
        .iter()
        .filter(|r| r.vm() && r.at >= s.now - 3600)
        .filter_map(|r| r.waited.map(|w| w / 60.0))
        .collect();
    if let Some(w) = spread(&waits).filter(|w| w.n >= 4 && w.median > VM_WAIT_MEDIAN_MIN) {
        out.push(Breach {
            key: format!("vmwait:{hour}"),
            text: format!(
                "VM runs waited a median {:.0} min for a builder over the last hour (n {}, target 2)",
                w.median, w.n
            ),
        });
    }
    if let Some(cpu) = s.joel_cpu_avg300.filter(|&c| c > JOEL_CPU_AVG300) {
        out.push(Breach {
            key: format!("cpu:{hour}"),
            text: format!(
                "what Joel uses waits on the CPU {cpu:.0}% of five minutes (his apps' or \
                 session's slice, said past {JOEL_CPU_AVG300:.0})"
            ),
        });
    }
    // A hold on the machine stops the net's rounds, so its lag counts from
    // the hold's end, as a merge waiting to go on does.
    let round = s.round.clone().filter(|_| !held(s)).map(|round| Round {
        merged: s
            .net_held
            .map_or(round.merged, |held| held.max(round.merged)),
        ..round
    });
    if let Some(breach) = round.as_ref().and_then(|round| lag(round, s.now)) {
        out.push(breach);
    }
    out.extend(held::stalled(s));
    out.extend(budgets::standing(s));
    out.extend(s.net_hung.as_ref().map(crate::net::hang));
    if let Some(hold) = s.net_hold.as_ref().filter(|h| {
        let patience = if h.revert == Revert::Landing {
            REVERT_LANDING_MIN
        } else {
            HELD_UNREVERTED_MIN
        };
        h.revert != Revert::Merged && s.now - h.at >= patience * 60
    }) {
        let culprit = match (hold.bad_pr, hold.revert) {
            (None, _) => "it couldn't tell which merge broke it".to_owned(),
            (Some(pr), Revert::Landing) => {
                format!("it blames #{pr}, and its revert hasn't landed")
            }
            // A net that reverts nothing: the break is its mergers' to
            // mend, and no revert is named that was never tried.
            (Some(pr), Revert::Nothing) => format!("it blames #{pr}, which nothing has mended"),
            (Some(pr), Revert::Unmerged | Revert::Merged) => {
                format!("it blames #{pr} and couldn't revert it")
            }
        };
        out.push(Breach {
            key: format!("hold:{}", hold.at),
            text: format!(
                "the net has held main {} min on {}: {culprit}, so every merge waits off the \
                 machine until it's fixed forward or reverted by hand",
                (s.now - hold.at) / 60,
                hold.test
            ),
        });
    }
    if let Some(at) = s.last_oom_kill.filter(|&at| s.now - at < 3600) {
        out.push(Breach {
            key: format!("oom:{at}"),
            text: format!(
                "a machine-wide out-of-memory kill {} min ago; the week without one starts again",
                (s.now - at) / 60
            ),
        });
    }
    out
}

/// How long a switch under way keeps a waiting merge quiet. A switch past
/// it is stalled or slow enough to say: on 8 November one waited 20
/// minutes on a builder that didn't answer, and nothing said so.
pub const GOING_QUIET_MIN: i64 = 15;

/// The least time between two switches, in minutes, as update-to-main's
/// follower keeps it (its `SWITCH_EVERY`): a merge that lands soon after a
/// switch waits for the next by design. On 10 November a merge 22 minutes
/// after a switch was said not on, eight minutes before the follower
/// could ask for it, and the follower was restarted for nothing. It's the
/// spacing kept while someone is at the machine, the longer of the two, so
/// a merge waiting out the shorter one while nobody is there isn't late.
pub const SWITCH_EVERY_MIN: i64 = 30;

/// Whether a hold on the machine stands now, as the net last found one:
/// it stops switches and the net's rounds alike, so nothing they wait on
/// can move.
fn held(s: &Snapshot) -> bool {
    s.net_held.is_some_and(|at| s.now - at < HELD_FRESH_S)
}

/// The oldest merge that should be on the machine by now and isn't, unless
/// a switch that began after it is under way, for less than
/// `GOING_QUIET_MIN`, or one waits out a call. A merge is counted late
/// from when it could first go on: when it merged, or once the switches'
/// spacing since the last one has passed, whichever is later. One stall is
/// said once: it's keyed by the last switch that held, so the next merge
/// becoming oldest as the first ages out isn't a new alarm.
fn not_on(s: &Snapshot) -> Option<Breach> {
    if s.follower.meeting || held(s) {
        return None;
    }
    let switched = s
        .follower
        .looks
        .iter()
        .filter(|look| look.switched)
        .map(|look| look.at)
        .max();
    let spaced = switched.map(|at| at + SWITCH_EVERY_MIN * 60);
    let could = spaced.max(s.net_held);
    let due = |l: &Landing| could.map_or(l.merge.at, |could| could.max(l.merge.at));
    let mut waiting: Vec<&Landing> = s
        .landings
        .iter()
        .filter(|l| l.on.is_none() && !l.merge.tests_only())
        .filter(|l| s.now - due(l) >= NOT_ON_MIN * 60 && s.now - l.merge.at < 6 * 3600)
        .collect();
    waiting.sort_by_key(|l| l.merge.at);
    let oldest = waiting.first()?;
    let going = s.follower.going.filter(|began| *began >= oldest.merge.at);
    if going.is_some_and(|began| s.now - began < GOING_QUIET_MIN * 60) {
        return None;
    }
    let held = if s.net_hold.is_some() {
        " (the net holds switches)".to_owned()
    } else if let Some(began) = going {
        format!(
            ", though a switch has been under way {} min",
            (s.now - began) / 60
        )
    } else {
        String::new()
    };
    let after = match waiting.len() - 1 {
        0 => String::new(),
        1 => ", nor is 1 merge after it".to_owned(),
        n => format!(", nor are {n} merges after it"),
    };
    let key = switched.map_or_else(
        || {
            format!(
                "noton:{}",
                oldest.merge.sha.chars().take(12).collect::<String>()
            )
        },
        |at| format!("noton:after:{at}"),
    );
    Some(Breach {
        key,
        text: format!(
            "{} merged {} min ago and isn't on the machine yet{after}{held}",
            oldest.merge.name(),
            (s.now - oldest.merge.at) / 60
        ),
    })
}

/// How long updates may keep failing with a merge waiting before it's
/// said, in minutes: past the follower's quick tries after a builder goes
/// away, which mostly get a switch on within that. On 8 November a switch
/// Joel waited on failed at 12:57 and 13:12 and nothing said so, since
/// the merge it carried had already been said not on during a hold.
pub const FAILING_MIN: i64 = 5;

/// Updates failing since one first failed `FAILING_MIN` ago, with a merge
/// that should go on waiting, said once for each run of failures.
fn switch_failing(s: &Snapshot) -> Option<Breach> {
    let (first, why) = s.follower.failed.as_ref()?;
    if s.now - first < FAILING_MIN * 60 {
        return None;
    }
    let waiting = s
        .landings
        .iter()
        .filter(|l| l.on.is_none() && !l.merge.tests_only())
        .count();
    if waiting == 0 {
        return None;
    }
    let why: String = why.chars().take(240).collect();
    let merges = if waiting == 1 { "merge" } else { "merges" };
    Some(Breach {
        key: format!("failing:{first}"),
        text: format!(
            "updating the machine has failed since {} min ago, with {waiting} {merges} waiting \
             to go on; the newest failure: {why}",
            (s.now - first) / 60
        ),
    })
}

/// Another machine's update failing, said once for each machine and error,
/// since its follower tries again with each commit and a later try failing
/// the same way is news to nobody. On 15 November the work Mac's updates
/// had failed on one test for hours, and nothing said so until Joel saw
/// the Mac idle.
fn failing_there(failing: &Failing, now: i64) -> Breach {
    let error: String = failing.error.chars().take(240).collect();
    let panicked = failing
        .panicked
        .as_ref()
        .map_or_else(String::new, |p| format!(" ({p})"));
    Breach {
        key: format!("elsewhere:{}:{}", failing.machine, failing.error),
        text: format!(
            "{}'s newest update failed {} min ago, so it stays on the system it has: \
             {error}{panicked}",
            failing.machine,
            (now - failing.at) / 60
        ),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::asking::{Question, State, To, tick};

    pub fn merge(sha: &str, at: i64) -> Merge {
        Merge {
            sha: sha.into(),
            at,
            pr: Some(1),
            last_commit: None,
            files: vec!["modules/a/home.nix".into()],
        }
    }

    /// A snapshot missing no target, for `asking.rs`'s cases too.
    pub fn calm(now: i64) -> Snapshot {
        Snapshot {
            now,
            watcher_alive: true,
            last_card: Some(now - 60),
            ..Snapshot::default()
        }
    }

    #[test]
    fn another_machines_failing_update_is_said_once_for_each_error() {
        let mut s = calm(100_000);
        let held = Failing {
            machine: "mac".into(),
            at: 100_000 - 30 * 60,
            error: "error: Cannot build 'mycelium.drv'.".into(),
            panicked: Some("panicked at tests/held.rs:118:5".into()),
        };
        s.failing_elsewhere = vec![held.clone()];
        let mut state = State::default();
        let first = tick(&s, &mut state);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].to, To::Watcher);
        assert_eq!(
            first[0].text,
            "Cadence alarm: mac's newest update failed 30 min ago, so it stays on the system \
             it has: error: Cannot build 'mycelium.drv'. (panicked at tests/held.rs:118:5)."
        );
        s.now += 600;
        s.last_card = Some(s.now - 60);
        s.failing_elsewhere[0].at = s.now - 60;
        assert_eq!(
            tick(&s, &mut state),
            [] as [Question; 0],
            "the same error at a later try was said again"
        );
        s.failing_elsewhere[0].error = "fetching the input failed".into();
        s.failing_elsewhere[0].panicked = None;
        assert_eq!(tick(&s, &mut state).len(), 1, "a new error wasn't said");
    }

    #[test]
    fn a_calm_cycle_asks_nothing() {
        let mut state = State::default();
        assert_eq!(tick(&calm(100_000), &mut state), [] as [Question; 0]);
    }

    #[test]
    fn a_merge_off_the_machine_past_twenty_minutes_is_said_once() {
        let mut s = calm(100_000);
        s.landings = vec![Landing {
            merge: merge("abc", 100_000 - 25 * 60),
            on: None,
        }];
        s.switcher = Some("SWITCH".into());
        let mut state = State::default();
        let first = tick(&s, &mut state);
        assert_eq!(first.len(), 1, "said once: {first:?}");
        assert_eq!(first[0].to, To::Switcher, "only a switch gets it on");
        assert!(
            first[0].text.contains("#1 merged 25 min ago"),
            "{}",
            first[0].text
        );
        assert_eq!(tick(&s, &mut state), [] as [Question; 0]);
    }

    #[test]
    fn a_merge_waits_quietly_behind_a_switch_under_way_or_a_call() {
        let mut s = calm(100_000);
        s.landings = vec![Landing {
            merge: merge("abc", 100_000 - 25 * 60),
            on: None,
        }];
        s.follower.going = Some(100_000 - 60);
        assert_eq!(breaches(&s), [] as [crate::watch::Breach; 0]);
        s.follower.going = None;
        s.follower.meeting = true;
        assert_eq!(breaches(&s), [] as [crate::watch::Breach; 0]);
    }

    #[test]
    fn updates_failing_with_a_merge_waiting_are_said_once_after_five_minutes() {
        let mut s = calm(100_000);
        s.landings = vec![Landing {
            merge: merge("abc", 100_000 - 8 * 60),
            on: None,
        }];
        s.follower.failed = Some((100_000 - 4 * 60, "the builders went away".into()));
        assert_eq!(breaches(&s), Vec::<Breach>::new());
        s.follower.failed = Some((100_000 - FAILING_MIN * 60, "the builders went away".into()));
        let mut state = State::default();
        let said = tick(&s, &mut state);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0]
                .text
                .contains("failed since 5 min ago, with 1 merge waiting"),
            "{}",
            said[0].text
        );
        assert!(
            said[0]
                .text
                .ends_with("the newest failure: the builders went away."),
            "{}",
            said[0].text
        );
        assert_eq!(tick(&s, &mut state), Vec::<Question>::new());
        // With nothing waiting, a failure isn't said.
        s.landings.clear();
        assert_eq!(breaches(&s), Vec::<Breach>::new());
    }

    #[test]
    fn an_update_refused_for_a_held_daemon_is_said_at_once_and_once() {
        let mut s = calm(100_000);
        s.follower.held = Some((100_000 - 60, "switching would change sessions-kitty".into()));
        let mut state = State::default();
        let said = tick(&s, &mut state);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0]
                .text
                .contains("refused 1 min ago, and the follower asks no more"),
            "{}",
            said[0].text
        );
        assert!(
            said[0]
                .text
                .ends_with("switching would change sessions-kitty."),
            "{}",
            said[0].text
        );
        assert_eq!(tick(&s, &mut state), Vec::<Question>::new());
    }

    #[test]
    fn a_switch_under_way_too_long_is_said() {
        let mut s = calm(100_000);
        s.landings = vec![Landing {
            merge: merge("abc", 100_000 - 40 * 60),
            on: None,
        }];
        s.follower.going = Some(100_000 - GOING_QUIET_MIN * 60);
        let said = breaches(&s);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0]
                .text
                .ends_with("though a switch has been under way 15 min"),
            "{}",
            said[0].text
        );
    }

    #[test]
    fn a_merge_waiting_out_the_switches_spacing_is_late_only_from_its_end() {
        let now = 100_000;
        let mut s = calm(now);
        // The 10 November case: a switch at 06:32, a merge at 06:34, said
        // not on at 06:55, though the follower could ask only from 07:02.
        s.follower.looks = vec![Look {
            at: now - 23 * 60,
            core: "old".into(),
            switched: true,
        }];
        s.landings = vec![Landing {
            merge: merge("abc", now - 21 * 60),
            on: None,
        }];
        assert_eq!(breaches(&s), [] as [crate::watch::Breach; 0]);
        // Twenty minutes past the spacing's end it's late after all.
        s.now = now - 23 * 60 + (SWITCH_EVERY_MIN + NOT_ON_MIN) * 60;
        let said = breaches(&s);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].text.contains("#1 merged 48 min ago"),
            "{}",
            said[0].text
        );
    }

    #[test]
    fn merges_stalled_behind_one_switch_are_said_once_for_all() {
        // The 16 November case: no switch held from 22:10, and as each
        // oldest merge aged past six hours the next was said anew, one
        // alarm every five minutes for the same stall.
        let now = 100_000;
        let mut s = calm(now);
        s.follower.looks = vec![Look {
            at: now - 7 * 3600,
            core: "c".into(),
            switched: true,
        }];
        s.landings = [
            ("a", now - 6 * 3600 + 120),
            ("b", now - 5 * 3600),
            ("d", now - 3600),
        ]
        .into_iter()
        .map(|(sha, at)| Landing {
            merge: merge(sha, at),
            on: None,
        })
        .collect();
        let mut state = State::default();
        let first = tick(&s, &mut state);
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(
            first[0].text.contains("nor are 2 merges after it"),
            "the merges behind the oldest went unsaid: {}",
            first[0].text
        );
        s.now += 300;
        s.last_card = Some(s.now - 60);
        assert_eq!(
            tick(&s, &mut state),
            [] as [Question; 0],
            "the same stall was said again once its oldest merge aged out"
        );
    }

    #[test]
    fn a_merge_on_the_machine_or_of_docs_alone_isnt_said() {
        let mut s = calm(100_000);
        let mut docs = merge("doc", 100_000 - 30 * 60);
        docs.files = vec!["docs/delivery.md".into()];
        let look = Look {
            at: 100_000 - 60,
            core: "abc".into(),
            switched: true,
        };
        s.landings = vec![
            Landing {
                merge: merge("abc", 100_000 - 30 * 60),
                on: Some(look),
            },
            Landing {
                merge: docs,
                on: None,
            },
        ];
        assert_eq!(breaches(&s), [] as [crate::watch::Breach; 0]);
    }

    #[test]
    fn a_revert_still_landing_is_given_the_time_its_checks_take() {
        let mut s = calm(100_000);
        let hold = NetHold {
            at: 100_000 - 12 * 60,
            test: "vm-a".into(),
            bad_pr: Some(3613),
            revert: Revert::Landing,
        };
        s.net_hold = Some(hold.clone());
        assert!(
            breaches(&s).is_empty(),
            "a revert whose checks run was called stuck"
        );
        s.net_hold = Some(NetHold {
            at: 100_000 - 41 * 60,
            ..hold
        });
        let said = breaches(&s);
        let landing = "it blames #3613, and its revert hasn't landed";
        assert!(
            said.first().is_some_and(|b| b.text.contains(landing)),
            "a revert landing past its checks' time wasn't said so: {said:?}"
        );
    }

    #[test]
    fn a_hold_with_no_revert_is_said_once_after_ten_minutes() {
        let mut s = calm(100_000);
        let hold = NetHold {
            at: 100_000 - 5 * 60,
            test: "vm-a".into(),
            bad_pr: Some(2059),
            revert: Revert::Unmerged,
        };
        s.net_hold = Some(hold.clone());
        assert_eq!(breaches(&s), [] as [crate::watch::Breach; 0]);
        s.net_hold = Some(NetHold {
            at: 100_000 - 12 * 60,
            ..hold.clone()
        });
        let said = breaches(&s);
        assert_eq!(said[0].key, format!("hold:{}", 100_000 - 12 * 60));
        assert!(
            said[0]
                .text
                .contains("12 min on vm-a: it blames #2059 and couldn't revert it"),
            "{}",
            said[0].text
        );
        s.net_hold = Some(NetHold {
            at: 100_000 - 12 * 60,
            revert: Revert::Merged,
            ..hold
        });
        assert_eq!(breaches(&s), [] as [crate::watch::Breach; 0]);
    }

    /// The net that reverts nothing writes no word of a revert in its
    /// hold: read as a revert still landing, its break waited 40 minutes
    /// to be said, and was said to have a revert that hadn't landed.
    #[test]
    fn a_hold_of_a_net_that_reverts_nothing_is_said_at_ten_minutes_naming_no_revert() {
        let mut s = calm(100_000);
        let hold = NetHold {
            at: 100_000 - 9 * 60,
            test: "vm-a".into(),
            bad_pr: Some(85061),
            revert: Revert::Nothing,
        };
        s.net_hold = Some(hold.clone());
        assert!(
            breaches(&s).is_empty(),
            "a break nine minutes old was said before its mergers had ten"
        );
        s.net_hold = Some(NetHold {
            at: 100_000 - 12 * 60,
            ..hold
        });
        let said = breaches(&s);
        assert!(
            said.len() == 1
                && said[0].text.contains(
                    "12 min on vm-a: it blames #85061, which nothing has mended, so every \
                     merge waits"
                )
                && !said[0].text.contains("revert it")
                && !said[0].text.contains("its revert"),
            "a hold with no revert word waited as a landing revert does, or named a \
             revert no one tried: {said:?}"
        );
    }

    #[test]
    fn the_nets_lag_is_among_what_is_said() {
        let mut s = calm(100_000);
        s.round = Some(Round {
            head: "cb5b9b12dce0".into(),
            merged: 100_000 - 4 * 3600,
            behind: 5,
            testing: true,
        });
        assert_eq!(breaches(&s)[0].key, "net:cb5b9b12d:3");
    }

    #[test]
    fn a_hold_on_the_machine_quiets_what_it_stops_until_it_ends() {
        // 13 November: a hold on every session stopped switches and the
        // net from 09:55 to 15:47, and #4103, #4104 and #4107 were each
        // said not on, and the net six hours behind, with nothing to do.
        let mut s = calm(100_000);
        s.landings = vec![Landing {
            merge: merge("abc", 100_000 - 3 * 3600),
            on: None,
        }];
        s.round = Some(Round {
            head: "cb5b9b12dce0".into(),
            merged: 100_000 - 4 * 3600,
            behind: 5,
            testing: false,
        });
        s.net_held = Some(100_000 - 60);
        assert_eq!(
            breaches(&s),
            [] as [crate::watch::Breach; 0],
            "what a hold stops was said while it stood"
        );
        s.net_held = Some(100_000 - 10 * 60);
        assert_eq!(
            breaches(&s),
            [] as [crate::watch::Breach; 0],
            "what a hold stopped was counted from before it ended"
        );
        s.net_held = Some(100_000 - 30 * 60);
        let keys: Vec<String> = breaches(&s).into_iter().map(|b| b.key).collect();
        assert_eq!(
            keys,
            ["noton:abc"],
            "a merge still off twenty minutes after a hold wasn't said"
        );
    }

    #[test]
    fn slow_waits_and_high_pressure_and_a_kill_are_each_said() {
        let mut s = calm(100_000);
        let run = |w| Run {
            at: 99_900,
            on: "nix-offload-vm".into(),
            seconds: 600.0,
            waited: Some(w),
            status: 0,
            ..Run::default()
        };
        s.runs = vec![run(400.0), run(400.0), run(400.0), run(400.0)];
        s.cpu_avg300 = Some(45.0);
        s.last_oom_kill = Some(99_000);
        let keys: Vec<String> = breaches(&s).into_iter().map(|b| b.key).collect();
        assert_eq!(
            keys,
            ["vmwait:27", "oom:99000"],
            "the agents' own pressure is the card's alone"
        );
        s.joel_cpu_avg300 = Some(12.0);
        let keys: Vec<String> = breaches(&s).into_iter().map(|b| b.key).collect();
        assert_eq!(keys, ["vmwait:27", "cpu:27", "oom:99000"]);
        s.last_oom_kill = Some(100_000 - 3600);
        assert_eq!(breaches(&s).len(), 2);
    }
}
