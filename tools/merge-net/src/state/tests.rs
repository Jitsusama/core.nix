//! What the state keeps, case by case, in folders of the tests' own.

use super::*;

/// A state of the test's own, gone when the test ends.
fn state(name: &str) -> Scratch {
    Scratch::named(name)
}

#[test]
fn what_is_said_over_several_lines_is_one_line_of_the_log() {
    let state = state("said-once");
    state.say("couldn't revert abc: git failed: error: could not revert\nhint: after resolving\n");
    let log = fs::read_to_string(state.root.join("logs/net.log")).expect("the log");
    assert_eq!(
        log.lines().count(),
        1,
        "one thing said took several lines: {log:?}"
    );
    assert!(
        log.ends_with("could not revert / hint: after resolving\n"),
        "its lines weren't joined on: {log:?}"
    );
}

#[test]
fn logs_past_three_days_go_and_the_nets_own_and_newer_ones_stay() {
    let state = state("aged");
    let now = SystemTime::now();
    let written = |name: &str, age: Duration| {
        let path = state.root.join("logs").join(name);
        let file = fs::File::create(&path).expect("a log");
        file.set_modified(now - age).expect("its time");
        path
    };
    let day = Duration::from_hours(24);
    let old = written("aaaa-vm-a-1.log", 4 * day);
    let new = written("aaaa-vm-a-2.log", 2 * day);
    let own = written("net.log", 9 * day);
    assert_eq!(
        state.age_out_logs(now, LOGS_BUDGET),
        Aged { old: 1, over: 0 },
        "not one log went for its age alone"
    );
    assert!(!old.exists(), "a log four days old stayed");
    assert!(new.exists(), "a log two days old went");
    assert!(own.exists(), "the net's own log went");
}

#[test]
fn the_oldest_logs_past_the_budget_go_and_the_nets_own_stays() {
    let state = state("budget");
    let now = SystemTime::now();
    let written = |name: &str, hours: u64, bytes: usize| {
        log_aged(&state, now, name, Duration::from_hours(hours), bytes)
    };
    // The names sort otherwise than their ages, so a budget kept by
    // name keeps the wrong ones; the net's log is the newest and
    // largest, so counting it takes logs that fit.
    let newest = written("dddd-vm-a-1.log", 25, 40);
    let newer = written("aaaa-vm-b-1.log", 26, 40);
    let older = written("cccc-vm-c-1.log", 27, 40);
    let oldest = written("bbbb-vm-d-1.log", 28, 40);
    let aged = written("eeee-vm-e-1.log", 4 * 24, 1000);
    let own = written("net.log", 0, 400);
    assert_eq!(
        state.age_out_logs(now, 80),
        Aged { old: 1, over: 2 },
        "not the one log past three days and the two past a budget of 80 bytes went"
    );
    assert!(
        newest.exists() && newer.exists(),
        "a log within the budget went, or the budget counted the net's log or an aged one"
    );
    assert!(
        !older.exists() && !oldest.exists() && !aged.exists(),
        "a log past the budget or past three days stayed"
    );
    assert!(own.exists(), "the net's own log went for the budget");
}

#[test]
fn the_budget_leaves_the_logs_the_net_still_reads() {
    let state = state("still-read");
    let now = SystemTime::now();
    let (passed, seen, round) = ("1".repeat(40), "2".repeat(40), "3".repeat(40));
    write_json(
        &state.root.join("state.json"),
        &json!({"passed": passed, "seen": seen, "round": round}),
    )
    .expect("the heads");
    let written =
        |name: &str, minutes: u64| log_aged(&state, now, name, Duration::from_mins(minutes), 40);
    let day = 24 * 60;
    let base = written("111111111111-vm-a-1.log", 2 * day);
    let looked = written("222222222222-vm-b-1.log", 2 * day);
    let under_way = written("333333333333-vm-c-1.log", 2 * day);
    let young = written("444444444444-vm-d-1.log", day - 10);
    let other = written("555555555555-vm-e-1.log", day + 10);
    let newer = written("666666666666-vm-f-1.log", 2 * day);
    assert_eq!(
        state.age_out_logs(now, 0),
        Aged { old: 0, over: 2 },
        "not just the two logs the net no longer reads went for the budget"
    );
    assert!(
        base.exists() && looked.exists() && under_way.exists(),
        "a log of a head the net holds went for the budget"
    );
    assert!(young.exists(), "a log under a day old went for the budget");
    assert!(
        !other.exists() && !newer.exists(),
        "a log the net no longer reads stayed past the budget"
    );
}

// A failure a quarantine excused makes no finding, yet its owner reads
// its log to name the case's cause, so the budget leaves it; a pass's
// and a plain failure's go as before.
#[test]
fn the_budget_leaves_an_excused_failures_log() {
    let state = state("excused-kept");
    let now = SystemTime::now();
    let written = |name: &str| log_aged(&state, now, name, Duration::from_hours(48), 40);
    let excused = written("aaaaaaaaaaaa-vm-a-1.log");
    let passed = written("bbbbbbbbbbbb-vm-a-1.log");
    let failed = written("cccccccccccc-vm-a-1.log");
    for (commit, ran, code, log) in [
        ("a", Ran::Passed, Some(1), &excused),
        ("b", Ran::Passed, Some(0), &passed),
        ("c", Ran::Failed, Some(1), &failed),
    ] {
        state
            .record(&commit.repeat(40), "vm-a", ran, code, log, 40)
            .expect("the run");
    }
    assert_eq!(
        state.age_out_logs(now, 0),
        Aged { old: 0, over: 2 },
        "not just the pass's and the plain failure's logs went for the budget"
    );
    assert!(
        excused.exists(),
        "an excused failure's log went for the budget"
    );
    assert!(
        !passed.exists() && !failed.exists(),
        "a log no finding or quarantine names stayed past the budget"
    );
}

// A test quarantined whole and broken outright has every run excused, so
// only each check's newest few keep their logs past the budget. Two
// checks' runs interleave, so a cap across every check, which would keep
// only the newest few of all, fails here.
#[test]
fn the_budget_leaves_only_a_checks_newest_excused_logs() {
    let state = state("excused-few");
    let now = SystemTime::now();
    let checks = ["vm-a", "vm-b"];
    let logs: Vec<Vec<PathBuf>> = (1..=EXCUSED_KEPT + 1)
        .map(|run| {
            checks
                .map(|check| {
                    let log = log_aged(
                        &state,
                        now,
                        &format!("{run}{run}{run}{run}-{check}-1.log"),
                        Duration::from_hours(48),
                        40,
                    );
                    let commit = run.to_string().repeat(40);
                    state
                        .record(&commit, check, Ran::Passed, Some(1), &log, 40)
                        .expect("the run");
                    log
                })
                .to_vec()
        })
        .collect();
    assert_eq!(
        state.age_out_logs(now, 0),
        Aged { old: 0, over: 2 },
        "not just each check's oldest excused run's log went for the budget"
    );
    assert!(
        logs[0].iter().all(|log| !log.exists()),
        "an excused log past its check's newest {EXCUSED_KEPT} stayed"
    );
    assert!(
        logs[1..].iter().flatten().all(|log| log.exists()),
        "one of a check's newest {EXCUSED_KEPT} excused logs went"
    );
}

#[test]
fn the_budget_leaves_the_logs_a_kept_job_or_a_finding_names() {
    let state = state("still-told");
    let now = SystemTime::now();
    let merge = "7".repeat(40);
    state
        .keep_settling(
            "a-macs-checks-since-8888",
            &json!({"kind": "mac", "merge": merge, "test": "a-macs-checks-since-8888", "since": 1}),
        )
        .expect("the job");
    let written =
        |name: &str, minutes: u64| log_aged(&state, now, name, Duration::from_mins(minutes), 40);
    let day = 24 * 60;
    let settling = written("777777777777-a-macs-checks-since-8888-1.log", 2 * day);
    let found = written("999999999999-a-macs-checks-since-8888-1.log", 2 * day);
    let other = written("555555555555-vm-e-1.log", 2 * day);
    state
        .find(&json!({
            "kind": "mac-unrun", "test": "a-macs-checks-since-8888",
            "commit": "9".repeat(40), "failed_log": found.display().to_string(),
        }))
        .expect("the finding");
    // A VM test's finding names its log too, which ages out as before.
    state
        .find(&json!({
            "kind": "failed", "test": "vm-e",
            "commit": "5".repeat(40), "log": other.display().to_string(),
        }))
        .expect("the VM test's finding");
    assert_eq!(
        state.age_out_logs(now, 0),
        Aged { old: 0, over: 1 },
        "not just the log only a VM test's finding names went for the budget"
    );
    assert!(
        settling.exists(),
        "a log of a merge a kept job settles went for the budget"
    );
    assert!(found.exists(), "a log a finding names went for the budget");
    assert!(
        !other.exists(),
        "a log only a VM test's finding names stayed past the budget"
    );
}

/// A log `name` of `bytes` bytes, last written `age` before `now`.
fn log_aged(state: &State, now: SystemTime, name: &str, age: Duration, bytes: usize) -> PathBuf {
    let path = state.root.join("logs").join(name);
    fs::write(&path, vec![b'x'; bytes]).expect("a log");
    let file = fs::File::options()
        .write(true)
        .open(&path)
        .expect("the log");
    file.set_modified(now - age).expect("its time");
    path
}

#[test]
fn a_check_of_two_passes_lasts_as_long_as_the_longer() {
    let state = state("lasted");
    let log = state.log("aaaa", "vm-a", 1);
    let runs = [
        ("aaaa", "vm-a", Ran::Passed, Some(0), 600),
        ("aaaa", "vm-a", Ran::Failed, Some(1), 30),
        ("bbbb", "vm-a", Ran::Passed, Some(0), 500),
        ("bbbb", "vm-b", Ran::Stalled, None, 3000),
    ];
    for (commit, check, ran, code, seconds) in runs {
        state
            .record(commit, check, ran, code, &log, seconds)
            .unwrap();
    }
    let lasted = state.lasted();
    assert_eq!(
        lasted.get("vm-a"),
        Some(&600),
        "the longer of vm-a's two passes took 600 seconds: {lasted:?}"
    );
    assert_eq!(
        lasted.get("vm-b"),
        None,
        "a stalled run says nothing of how long vm-b takes"
    );
}

/// Keep that `check` passed once for each of `passes`, in their order,
/// taking as many seconds.
fn passed(state: &State, check: &str, passes: &[u64]) {
    let log = state.log("aaaa", check, 1);
    for seconds in passes {
        state
            .record("aaaa", check, Ran::Passed, Some(0), &log, *seconds)
            .unwrap();
    }
}

// 8 December: vm-desktop-keeps-pace passed in 1450 s at one head, and
// in 5 s at the next, where a builder already held what it built. Read
// as 5 s long, it began last in the round after and ended it 22 minutes
// behind every other test.
#[test]
fn a_pass_far_under_a_checks_longest_says_nothing_of_how_long_it_takes() {
    let state = state("lasted-held");
    // A search's passes of a test no merge it tried had moved: two a
    // merge, each waiting its turn for a builder that held the build.
    // With the one before them they are as many as the longest is
    // taken from.
    let mut searched = vec![1450];
    searched.extend([90; 49]);
    passed(&state, "vm-searched", &searched);
    passed(&state, "vm-joined", &[1450, 1450, 400, 400, 400]);
    passed(&state, "vm-quicker", &[1500, 500, 500, 500]);
    // Most checks take seconds, and none of these is far under.
    passed(&state, "quick", &[8, 5, 9]);
    let lasted = state.lasted();
    assert_eq!(
        (
            lasted.get("vm-searched"),
            lasted.get("vm-joined"),
            lasted.get("vm-quicker"),
            lasted.get("quick")
        ),
        (Some(&1450), Some(&1450), Some(&500), Some(&8)),
        "a search's held passes made a check of 1450 short, passes under a third of it \
         did, three of a third didn't make one of 1500 shorter, or a check of seconds \
         has no figure"
    );
}

// The same round ran under a load of 168: fourteen tests that take ten
// minutes passed in fifteen or more, and read by their longest pass
// each would have run behind its round until five passes on, taking
// the places there from tests that are long.
#[test]
fn a_check_lasts_as_long_as_the_middle_of_its_newest_five_passes() {
    let state = state("lasted-middle");
    // The slow passes are the newest, as after that round and one more.
    passed(&state, "vm-loaded", &[600, 600, 600, 1700, 1700]);
    // Four of these would read 900, and six too: the middle of
    // 400, 900, 900, 400, 400 is 400.
    passed(&state, "vm-five", &[900, 400, 900, 900, 400, 400]);
    // A pass far over what a check takes is forgotten once as many
    // are newer as its longest is taken from.
    let mut freak = vec![5000];
    freak.extend([600; 50]);
    passed(&state, "vm-freak", &freak);
    let lasted = state.lasted();
    assert_eq!(
        (
            lasted.get("vm-loaded"),
            lasted.get("vm-five"),
            lasted.get("vm-freak")
        ),
        (Some(&600), Some(&400), Some(&600)),
        "two slow passes made a check long, the passes read aren't the newest {NEWEST}, \
         or one far over is kept past {AMONG} newer"
    );
}

// A failure a quarantine excuses counts as passed for blame, but it ran no
// further than its failure, and a count of passes in a row read from the
// record took 7 such runs of one call test as passes from 14 November.
#[test]
fn an_excused_failure_is_kept_apart_from_a_pass() {
    let state = state("excused");
    let log = state.log("aaaa", "vm-a", 1);
    state
        .record("aaaa", "vm-a", Ran::Passed, Some(0), &log, 600)
        .unwrap();
    state
        .record("bbbb", "vm-a", Ran::Passed, Some(1), &log, 40)
        .unwrap();
    state
        .record("cccc", "vm-a", Ran::Failed, Some(1), &log, 30)
        .unwrap();
    state
        .record("dddd", "vm-a", Ran::Stalled, None, &log, 3000)
        .unwrap();
    assert_eq!(
        state.lasted().get("vm-a"),
        Some(&600),
        "an excused failure says nothing of how long vm-a takes"
    );
    let record = fs::read_to_string(state.root.join("results.jsonl")).unwrap();
    let excused: Vec<bool> = record
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap()["excused"] == true)
        .collect();
    assert_eq!(
        excused,
        [false, true, false, false],
        "only the pass that failed was excused, not a failure or a stall: {record}"
    );
    assert_eq!(
        state.runs("bbbb", "vm-a"),
        vec![Ran::Passed],
        "blame still takes it as passed"
    );
}

// The journal is read a line at a time, so a line that isn't UTF-8 ends
// the read there unless it's read lossily; read whole, it hid every run.
#[test]
fn a_line_that_is_not_utf8_hides_no_run_after_it() {
    let state = state("not-utf8");
    let log = state.log("aaaa", "vm-a", 1);
    state
        .record("aaaa", "vm-a", Ran::Failed, Some(1), &log, 30)
        .unwrap();
    fs::OpenOptions::new()
        .append(true)
        .open(state.root.join("results.jsonl"))
        .unwrap()
        .write_all(b"{\"commit\":\"aaaa\",\"check\":\"vm-a\",\"passed\":false,\"log\":\"\xff\"}\n")
        .unwrap();
    state
        .record("aaaa", "vm-a", Ran::Passed, Some(0), &log, 600)
        .unwrap();
    assert_eq!(
        state.runs("aaaa", "vm-a"),
        vec![Ran::Failed, Ran::Failed, Ran::Passed],
        "the run on the line that isn't UTF-8, or the pass after it, was lost"
    );
    assert_eq!(
        state.lasted().get("vm-a"),
        Some(&600),
        "how long vm-a takes was lost past the line that isn't UTF-8"
    );
}

// A line is passed over unparsed unless it names the commit, but naming it
// is no run of it: only the line whose own commit it is counts, for its
// runs and for its excused failures alike.
#[test]
fn a_line_naming_the_commit_elsewhere_is_no_run_of_it() {
    let state = state("named-elsewhere");
    let elsewhere = state.log("aaaa", "vm-a", 1);
    state
        .record("bbbb", "vm-a", Ran::Passed, Some(1), &elsewhere, 600)
        .unwrap();
    assert!(
        elsewhere.to_string_lossy().contains("aaaa"),
        "the case needs bbbb's line to name aaaa in its log: {}",
        elsewhere.display()
    );
    assert_eq!(
        state.runs("aaaa", "vm-a"),
        vec![],
        "bbbb's run counted as aaaa's, since its log names aaaa"
    );
    assert_eq!(
        state.runs("bbbb", "vm-a"),
        vec![Ran::Passed],
        "bbbb's own run was lost"
    );
    assert_eq!(
        state.excused_logs("aaaa", "vm-a"),
        Vec::<PathBuf>::new(),
        "bbbb's excused failure counted as aaaa's, since its log names aaaa"
    );
    assert_eq!(
        state.excused_logs("bbbb", "vm-a"),
        vec![elsewhere],
        "bbbb's own excused failure was lost"
    );
}

#[test]
fn a_run_is_kept_by_its_commit_and_check() {
    let state = state("runs");
    let log = state.log("aaaa", "vm-a", 1);
    state
        .record("aaaa", "vm-a", Ran::Failed, Some(1), &log, 0)
        .unwrap();
    state
        .record("aaaa", "vm-a", Ran::Passed, Some(0), &log, 0)
        .unwrap();
    state
        .record("bbbb", "vm-a", Ran::Passed, Some(0), &log, 0)
        .unwrap();
    assert_eq!(state.runs("aaaa", "vm-a"), vec![Ran::Failed, Ran::Passed]);
    state
        .record("cccc", "vm-a", Ran::Stalled, None, &log, 0)
        .unwrap();
    assert_eq!(state.runs("cccc", "vm-a"), vec![Ran::Stalled]);
    assert_eq!(state.runs("aaaa", "vm-b"), vec![]);
}

// Only a commit in the journal's own bytes is looked for in a line. An
// empty one can't be looked for, and one JSON writes escaped is in the
// journal in other bytes, so for both every line is parsed.
#[test]
fn a_commit_not_written_as_its_bytes_is_still_found() {
    let state = state("escaped");
    let log = state.log("aaaa", "vm-a", 1);
    state
        .record("a\"b", "vm-a", Ran::Passed, Some(0), &log, 0)
        .unwrap();
    assert_eq!(
        state.runs("a\"b", "vm-a"),
        vec![Ran::Passed],
        "a commit JSON writes escaped was passed over by its bytes"
    );
    state
        .record("", "vm-a", Ran::Passed, Some(0), &log, 0)
        .unwrap();
    assert_eq!(
        state.runs("", "vm-a"),
        vec![Ran::Passed],
        "an empty commit's run was passed over, so not every line was parsed"
    );
    assert_eq!(
        state.excused_logs("", "vm-a"),
        Vec::<PathBuf>::new(),
        "an empty commit found an excused failure"
    );
}

// The bytes looked for are a commit's own only when JSON writes it as
// them; for any other, every line is a candidate.
#[test]
fn only_a_commit_written_as_its_bytes_is_looked_for_by_them() {
    use super::journal::sought;
    assert_eq!(
        sought("ab12"),
        Some(b"ab12".to_vec()),
        "a hex commit wasn't looked for by its bytes"
    );
    for written_otherwise in ["", "a\"b", "a\\b", "a\nb", "a\u{1}b"] {
        assert_eq!(
            sought(written_otherwise),
            None,
            "{written_otherwise:?} was looked for by bytes the journal doesn't hold"
        );
    }
}

// The prefilter passes over a line that doesn't hold the commit's bytes,
// which is what keeps a query from parsing the whole journal.
#[test]
fn a_line_without_the_commits_bytes_is_passed_over() {
    use super::journal::names;
    let line = br#"{"commit":"bbbb","check":"vm-a"}"#;
    assert!(
        !names(line, Some(b"aaaa")),
        "a line of another commit was taken"
    );
    assert!(
        names(line, Some(b"bbbb")),
        "the commit's own line was passed over"
    );
    assert!(
        names(line, None),
        "a line was passed over when any could be of it"
    );
}

// A journal whose every read fails, as a folder's does, ends its lines at
// once, counts as failed and is said once in net.log, however often it's
// asked of; once a read reaches the end of a journal, the same fault
// coming back is said again.
#[test]
fn a_journal_that_cant_be_read_ends_and_is_said() {
    let state = state("unreadable");
    fs::create_dir(state.root.join("results.jsonl")).expect("the folder in its place");
    let mut lines = super::journal::Lines::open(&state.root, |_: &[u8]| true);
    assert_eq!(
        lines.next(),
        None,
        "a line came of a journal that can't be read"
    );
    assert!(
        lines.ended(),
        "a journal whose read failed would be read again on the next call"
    );
    assert!(
        lines.failed(),
        "a journal that can't be read didn't count as failed"
    );
    assert_eq!(
        state.runs("aaaa", "vm-a"),
        vec![],
        "runs came of a journal that can't be read"
    );
    assert!(
        state.lasted().is_empty(),
        "times came of a journal that can't be read"
    );
    let log = fs::read_to_string(state.root.join("logs/net.log")).expect("the log");
    assert_eq!(
        log.matches("stopped part way").count(),
        1,
        "a fault that lasted wasn't said once in net.log: {log:?}"
    );
    fs::remove_dir(state.root.join("results.jsonl")).expect("the folder gone");
    fs::write(state.root.join("results.jsonl"), "").expect("a journal again");
    assert_eq!(
        state.runs("aaaa", "vm-a"),
        vec![],
        "runs came of an empty journal"
    );
    fs::remove_file(state.root.join("results.jsonl")).expect("the journal gone");
    fs::create_dir(state.root.join("results.jsonl")).expect("the folder back");
    assert!(
        state.lasted().is_empty(),
        "times came of a journal that can't be read"
    );
    let log = fs::read_to_string(state.root.join("logs/net.log")).expect("the log");
    assert_eq!(
        log.matches("stopped part way").count(),
        2,
        "a fault that came back after a whole read wasn't said again: {log:?}"
    );
}

#[test]
fn a_tests_state_is_gone_once_it_passes() {
    let root = {
        let state = state("gone");
        assert!(state.root.exists(), "a test's state has a folder");
        state.root.clone()
    };
    assert!(!root.exists(), "{} outlasted its test", root.display());
}

#[test]
fn runs_ending_together_are_each_kept_whole() {
    let state = state("together");
    let checks = ["vm-a", "vm-b", "vm-c", "vm-d"];
    std::thread::scope(|scope| {
        for check in checks {
            let state = &state;
            scope.spawn(move || {
                let log = state.log("aaaa", check, 1);
                for _ in 0..200 {
                    state
                        .record("aaaa", check, Ran::Passed, Some(0), &log, 0)
                        .unwrap();
                }
            });
        }
    });
    for check in checks {
        assert_eq!(state.runs("aaaa", check).len(), 200, "{check}'s runs");
    }
}

#[test]
fn the_heads_and_the_hold_outlast_the_program() {
    let state = state("heads");
    assert_eq!(state.heads(), (None, None));
    state.set_heads("aaaa", "bbbb").unwrap();
    assert_eq!(
        State::at(state.root.clone()).heads(),
        (Some("aaaa".to_owned()), Some("bbbb".to_owned()))
    );
    state.set_hold(&json!({ "bad": "cccc" })).unwrap();
    assert_eq!(state.hold().unwrap()["bad"], "cccc");
    state
        .set_hold(&json!({ "bad": "cccc", "already_runs": true }))
        .unwrap();
    assert!(
        !state.hold_file().exists(),
        "a switch reads no hold on a merge the machine runs"
    );
    assert_eq!(state.hold().unwrap()["already_runs"], true);
    state.set_hold(&json!({ "bad": "dddd" })).unwrap();
    assert!(
        !state.already_runs_file().exists(),
        "one hold stands at a time"
    );
    state.clear_hold().unwrap();
    assert!(state.hold().is_none(), "a cleared hold still stands");
    state.clear_hold().unwrap();
}

// cadence reads `since` to say when a hold has stopped the net for half an
// hour while main moves, as holds renewed and reworded did for over three
// hours on 19 November, so it stays put while the net stays held, whatever
// holds it, and starts again after a gap.
#[test]
fn a_hold_keeps_when_it_began_while_it_stands() {
    let first = held_since(None, 1_000);
    assert_eq!(first, 1_000, "a hold newly seen begins now");
    let still = json!({ "at": 1_060, "why": "a reboot", "since": first });
    assert_eq!(
        held_since(Some(&still), 1_120),
        1_000,
        "a stop seen a minute on, by this hold or its rewording, began when it was first seen"
    );
    assert_eq!(
        held_since(Some(&still), 1_060 + HELD_GAP_S - 1),
        1_000,
        "a hold seen again inside the longest gap the net leaves began when first seen"
    );
    assert_eq!(
        held_since(Some(&still), 1_060 + HELD_GAP_S),
        1_060 + HELD_GAP_S,
        "a hold seen again once cadence reads the net as free begins again"
    );
    let ahead = json!({ "at": 1_060, "why": "a reboot", "since": 1_100 });
    assert_eq!(
        held_since(Some(&ahead), 1_080),
        1_080,
        "a stop said to begin after now was carried"
    );
    assert_eq!(
        held_since(Some(&still), 1_030),
        1_030,
        "a held.json written after now, a clock moved back, carried a stop begun later"
    );
    let older = json!({ "at": 1_060, "why": "a reboot" });
    assert_eq!(
        held_since(Some(&older), 1_120),
        1_120,
        "a held.json written before `since` begins the hold now"
    );
    let state = state("held-since");
    state.held("a reboot", Some("P9R1KI")).unwrap();
    let file = state.root.join("held.json");
    let written = read_json(&file).unwrap();
    assert_eq!(
        written["since"], written["at"],
        "held.json lacks since: {written}"
    );
    assert_eq!(
        written["from"], "P9R1KI",
        "held.json doesn't say who holds the net: {written}"
    );
    // Held a minute ago since an hour ago, as the last held.json says.
    let at = written["at"].as_u64().unwrap();
    let last = json!({ "at": at - 60, "why": "a reboot", "since": at - 3_600 });
    fs::write(&file, last.to_string()).unwrap();
    state.held("a pause", None).unwrap();
    let written = read_json(&file).unwrap();
    assert_eq!(
        written["since"],
        at - 3_600,
        "held.json didn't carry the stop's start from the last one: {written}"
    );
    assert!(
        written["from"].is_null(),
        "a hold no session holds named one: {written}"
    );
    fs::remove_dir_all(&state.root).unwrap();
}

#[test]
fn two_kinds_of_finding_in_one_second_each_keep_a_file() {
    // A hold cleared for a test main lists, then the test failing in
    // quarantine at the same head: the second wrote over the first.
    let state = state("two-kinds");
    let finding = |kind: &str| json!({ "kind": kind, "test": "vm-a", "commit": "n" });
    let mended = state.find(&finding("mended")).unwrap();
    let failed = state.find(&finding("failed-in-quarantine")).unwrap();
    assert_ne!(mended, failed, "two kinds were kept in one file");
    let kind = |path: &Path| read_json(path).map(|kept| kept["kind"].clone());
    assert_eq!(
        (kind(&mended), kind(&failed)),
        (Some(json!("mended")), Some(json!("failed-in-quarantine"))),
        "a finding was written over by another kind"
    );
    assert_eq!(
        state.find(&finding("mended")).unwrap(),
        mended,
        "a finding kept already was written again"
    );
}

#[test]
fn the_holds_that_stand_are_kept_as_one_with_what_stops_switches_first() {
    let state = state("holds");
    assert!(state.holds().is_empty(), "a state with no hold named one");
    let lets = json!({ "test": "vm-a", "unsettled": true });
    let runs = json!({ "test": "vm-b", "already_runs": true });
    let stops = json!({ "test": "vm-c", "bad": "b" });
    state
        .set_holds(vec![lets.clone(), runs.clone(), stops.clone()])
        .unwrap();
    assert!(
        state.hold_file().exists(),
        "a hold that stops switches stood behind one that lets them through"
    );
    assert_eq!(
        state.holds(),
        [stops.clone(), lets.clone(), runs.clone()],
        "the holds weren't read back each alone, what stops switches first"
    );
    assert_eq!(state.hold_of("vm-b"), Some(runs.clone()));
    assert_eq!(state.hold_of("vm-z"), None);
    state.set_holds(vec![lets.clone(), runs]).unwrap();
    assert!(
        !state.hold_file().exists() && state.holds().first() == Some(&lets),
        "holds that let switches through were kept where a switch reads"
    );
    state.set_holds(Vec::new()).unwrap();
    assert!(state.hold().is_none(), "no holds left one standing");
}
