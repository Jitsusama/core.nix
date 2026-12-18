//! Every test of a kind sent with no machine named for it, and a
//! failure counted where it was made.

use super::*;

/// A plan as `plan_said` says it, with `change` made to what its file
/// holds: the plan, or why it is refused.
fn plan_with(state: &Scratch, change: &dyn Fn(&mut serde_json::Value)) -> Result<Plan, String> {
    let mut said: serde_json::Value =
        serde_json::from_str(&plan_said(state, 24)).expect("the plan's own JSON");
    change(&mut said);
    plan(&said.to_string())
}

/// A plan that names no machine and counts a failure where it was
/// made, the second run laid under `# alone`.
fn counting(state: &Scratch) -> Plan {
    plan_with(state, &|said| {
        said["pin"] = json!(null);
        said["machines"] = json!([]);
        said["alone"] = json!(["# alone"]);
    })
    .expect("a plan that reads")
}

/// The `run.sh` of the newest run laid in `plan`'s inbox.
fn script_laid(plan: &Plan) -> String {
    fs::read_to_string(plan.inbox.join(laid(plan)).join("run.sh")).expect("the run laid")
}

/// What a run that failed says of itself, and its log.
const RED: &str = "1 failed in 600s\n";

#[test]
fn a_plan_sends_every_test_whose_name_opens_as_it_says() {
    let state = Scratch::named("elsewhere-every");
    let plan = plan_with(&state, &|said| {
        said["every"] = json!({ "vm-": 900, "vm-desktop-": 1200, "": 60 });
    })
    .expect("a plan that reads");
    for (check, quiet) in [
        (CHECK, 600),
        ("vm-desktop-other", 1200),
        ("vm-other", 900),
        ("formatting", 60),
    ] {
        assert_eq!(
            plan.quiet(check),
            Some(quiet),
            "the quiet seconds {check} is sent with"
        );
    }
    assert_eq!(
        plan.wide(),
        24,
        "how much wider a round runs where every test of a kind goes"
    );
    let named = plan_under(&state, 24);
    assert_eq!(
        named.quiet("vm-other"),
        None,
        "a plan with no `every` sent a test it doesn't name"
    );
    assert_eq!(named.wide(), 0, "a plan with no `every` widened a round");
    for bad in [
        json!(["vm-"]),
        json!({ "vm-": 0 }),
        json!({ "vm-": "long" }),
    ] {
        let refused = plan_with(&state, &|said| said["every"] = bad.clone());
        assert!(
            refused.is_err_and(|why| why.contains("`every`")),
            "an `every` of {bad} was taken"
        );
    }
    let unnamed = plan_with(&state, &|said| {
        said["every"] = json!({ "vm-": 900 });
        said["tests"] = json!(null);
    })
    .expect("a plan that sends every test of a kind and names none");
    assert_eq!(
        unnamed.quiet(CHECK),
        Some(900),
        "a plan that names no test sends one by its opening"
    );
    let refused = plan_with(&state, &|said| said["tests"] = json!(null));
    assert!(
        refused.is_err_and(|why| why.contains("`tests`")),
        "a plan with neither `tests` nor `every` was taken"
    );
    for bad in [
        json!("# alone"),
        json!(["alone"]),
        json!(["# a\n# b"]),
        json!([]),
    ] {
        let refused = plan_with(&state, &|said| said["alone"] = bad.clone());
        assert!(
            refused.is_err_and(|why| why.contains("`alone`")),
            "an `alone` of {bad} was taken"
        );
    }
}

#[test]
fn a_run_no_machine_is_named_for_is_counted_from_whichever_says_it_took_it() {
    let state = Scratch::named("elsewhere-any");
    let plan = plan_with(&state, &|said| {
        said["pin"] = json!(null);
        said["machines"] = json!([]);
        said["tests"] = json!({});
        said["every"] = json!({ "vm-": 600 });
    })
    .expect("a plan that reads");
    assert_eq!(
        plan.quiet(CHECK),
        Some(600),
        "the test goes by its opening alone"
    );
    let said = said_with(Some(("machine", "worker-nine")));
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(sent, Sent::Passed, "the pass wasn't counted: {lines:?}");
    assert_eq!(
        ran_at(&state.root, COMMIT),
        [(CHECK.to_owned(), "worker-nine".to_owned())],
        "the machine that said it took the run"
    );
    let script = script_laid(&plan);
    assert!(
        !script.contains("# room") && !says(&lines, "pinned to"),
        "a run was pinned where the plan names no machine: {script} {lines:?}"
    );
}

#[test]
fn a_failure_that_comes_back_is_not_counted_and_runs_here() {
    let state = Scratch::named("elsewhere-failed");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("code", "1")));
    let back = Some((said.as_str(), RED, FAILED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(
        sent,
        Sent::Here,
        "a failure made on another machine was counted"
    );
    assert!(
        says(&lines, "isn't counted, since it failed there, with exit 1"),
        "why the failure isn't counted wasn't said: {lines:?}"
    );
    assert!(
        ran_at(&state.root, COMMIT).is_empty(),
        "a run that failed there names a machine a pass came from"
    );
    assert!(
        !state.root.join("log").exists(),
        "an uncounted failure's log was kept as the test's"
    );
    assert!(
        plan.carried.join(laid(&plan)).join("out/log").is_file(),
        "the log of a failure not counted was taken away, where someone may want it"
    );
    assert!(
        !failed_at(&state.root, COMMIT, CHECK),
        "a failure not counted was kept as one counted there"
    );
}

#[test]
fn a_failure_the_store_there_made_is_not_counted_there_and_runs_here() {
    // Nix's own last line of 52 runs on 18 December, word for word;
    // what it said on 5 December as a store turned it away; and on 16
    // December of a path a mount held.
    for (name, log, why) in [
        (
            "unasked",
            "nix-offload: no builder is lent, so this builds here\n\
             error: cannot connect to socket at '/nix/var/nix/daemon-socket/socket': \
             Connection refused\n",
            "couldn't be reached at its socket",
        ),
        (
            "unopened",
            "error: cannot open connection to remote store \
             'unix:///run/nix-untrusted/worker.sock': error: write of 16 bytes: Broken pipe\n",
            "wouldn't take a connection",
        ),
        (
            "uncleared",
            "error: cannot unlink \"/nix/store/3rhi-pi-settings.json\": Device or resource busy\n",
            "couldn't clear /nix/store/3rhi-pi-settings.json, which something there holds, to \
             make it again",
        ),
    ] {
        let state = Scratch::named(&format!("elsewhere-{name}-there"));
        let plan = counting(&state);
        let said = said_with(Some(("code", "1")));
        let back = Some((said.as_str(), log, FAILED));
        let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
        assert_eq!(
            sent,
            Sent::Here,
            "a failure the store on that machine made was counted as the test's: {lines:?}"
        );
        let told = format!(
            "isn't counted, since the nix store on machine-one {why}, so it built nothing; it \
             runs here"
        );
        assert!(
            says(&lines, &told),
            "why the failure isn't counted wasn't said: {lines:?}"
        );
        assert!(
            !failed_at(&state.root, COMMIT, CHECK) && !state.root.join("log").exists(),
            "a failure the machine made was kept as one counted there, or its log as the test's"
        );
    }
}

#[test]
fn a_failure_is_counted_where_the_plan_counts_reds_there() {
    let state = Scratch::named("elsewhere-red-there");
    let plan = counting(&state);
    let said = said_with(Some(("code", "1")));
    let back = Some((said.as_str(), RED, FAILED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(
        sent,
        Sent::Failed(1),
        "a failure made there wasn't counted: {lines:?}"
    );
    let kept = fs::read_to_string(state.root.join("log")).expect("the run's log, kept");
    assert!(
        kept.starts_with("merge-net: run on machine-one as net-") && kept.ends_with(RED),
        "the log kept isn't the run's under the net's line: {kept}"
    );
    assert!(
        says(&lines, "failed on machine-one") && says(&lines, "the first of two"),
        "what was said of the failure counted: {lines:?}"
    );
    assert!(
        ran_at(&state.root, COMMIT).is_empty(),
        "a failure there names a machine a pass came from"
    );
    assert!(
        failed_at(&state.root, COMMIT, CHECK) && !failed_at(&state.root, OTHER, CHECK),
        "the failure counted there wasn't kept at its commit alone"
    );
    assert!(
        !script_laid(&plan).contains("# alone"),
        "a first run asked for a machine to itself"
    );
}

#[test]
fn a_red_that_says_less_than_asked_is_not_counted_there_either() {
    let state = Scratch::named("elsewhere-red-less");
    let plan = counting(&state);
    let said = said_with(Some(("code", "1"))).replace(COMMIT, OTHER);
    let back = Some((said.as_str(), RED, FAILED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(
        sent,
        Sent::Here,
        "a failure of another commit was counted: {lines:?}"
    );
    assert!(
        !failed_at(&state.root, COMMIT, CHECK),
        "a failure of another commit was kept as this one's"
    );
}

#[test]
fn an_exit_no_test_ends_with_there_is_no_failure_of_the_test() {
    // The watch reads 75 and 69 from a build made here as one to send
    // again; from a run that came back it would be asked again without
    // end. An exit outside a process's own is one of the watch's words
    // for a run that never was, which no other machine may say.
    let untaken = "what a build no builder took ends with";
    let none = "is none a test ends with";
    for (exit, why) in [
        (75, untaken),
        (69, untaken),
        (-76, none),
        (-75, none),
        (256, none),
    ] {
        let state = Scratch::named(&format!("elsewhere-red-exit-{exit}"));
        let plan = counting(&state);
        let said = said_with(Some(("code", exit.to_string().as_str())));
        let ended = FAILED.replace("rc=1", &format!("rc={exit}"));
        let back = Some((said.as_str(), RED, ended.as_str()));
        let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
        assert_eq!(
            sent,
            Sent::Here,
            "an exit of {exit} there was counted as the test's failure: {lines:?}"
        );
        assert!(
            says(&lines, why),
            "why an exit of {exit} isn't counted wasn't said: {lines:?}"
        );
        assert!(
            !failed_at(&state.root, COMMIT, CHECK),
            "an exit of {exit} there was kept as a failure counted"
        );
        assert!(
            !state.root.join("log").exists(),
            "the log of an exit of {exit} there was kept as the test's"
        );
    }
}

#[test]
fn the_second_run_after_a_red_there_goes_alone_and_a_second_red_is_the_red() {
    let state = Scratch::named("elsewhere-red-twice");
    let plan = counting(&state);
    let counts = Counts::new();
    let said = said_with(Some(("code", "1")));
    let back = Some((said.as_str(), RED, FAILED));
    let (first, _) = sent_in(&state, &plan, &counts, back);
    assert_eq!(first, Sent::Failed(1), "the first red wasn't counted");
    let before = laid(&plan);
    // Made on another machine than the first: what tells a test's
    // failure from a machine's own.
    let other = said.replace("machine-one", "worker-nine");
    let back = Some((other.as_str(), RED, FAILED));
    let (second, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 700), back);
    assert_eq!(
        second,
        Sent::Failed(1),
        "the second red there wasn't counted: {lines:?}"
    );
    let script = script_laid(&plan);
    assert!(
        laid(&plan) != before && script.lines().nth(1) == Some("# alone"),
        "the second run wasn't laid under the plan's `alone` line: {script}"
    );
    assert!(
        says(&lines, "the second of two"),
        "what was said of the second red: {lines:?}"
    );
    let (third, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 1400), back);
    assert_eq!(third, Sent::Here, "a third run went too: {lines:?}");
}

#[test]
fn a_second_red_from_the_machine_that_made_the_first_is_not_counted() {
    // One sick machine's two failures say no more of the test than
    // its first did.
    let state = Scratch::named("elsewhere-red-same");
    let plan = counting(&state);
    let counts = Counts::new();
    let said = said_with(Some(("code", "1")));
    let back = Some((said.as_str(), RED, FAILED));
    let (first, _) = sent_in(&state, &plan, &counts, back);
    assert_eq!(first, Sent::Failed(1), "the first red wasn't counted");
    let (second, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 700), back);
    assert_eq!(
        second,
        Sent::Here,
        "a second red from the same machine was counted: {lines:?}"
    );
    assert!(
        says(&lines, "the machine its first failure was made on") && says(&lines, "runs here"),
        "what was said of a second red from the same machine: {lines:?}"
    );
    let kept = fs::read_to_string(note(&state.root, COMMIT, CHECK)).expect("the note");
    assert_eq!(
        kept.matches("failed on ").count(),
        1,
        "a failure not counted was kept as one: {kept}"
    );
    // The run then made here writes on in the same log and is judged
    // by the whole of it.
    let log = fs::read_to_string(state.root.join("log")).expect("the first run's log, kept");
    assert_eq!(
        log.matches("its log follows").count(),
        1,
        "a second failure not counted left its log where the run made here is judged: {log}"
    );
    assert!(
        plan.carried.join(laid(&plan)).join("out/log").is_file(),
        "the log of a second failure not counted was taken away, where someone may want it"
    );
}

#[test]
fn a_log_that_cant_be_kept_whole_leaves_the_tests_log_as_it_was() {
    // The run then made here writes on in that log and is judged by
    // the whole of it, a part of another machine's lines too.
    let state = Scratch::named("elsewhere-kept-in-part");
    let plan = plan_under(&state, 24);
    let log = state.root.join("log");
    fs::write(&log, "what stood there\n").expect("the test's log");
    let said = said_with(None);
    let lines = RefCell::new(Vec::new());
    let waits = Cell::new(0_u64);
    let sent = send(
        &plan,
        &state.root,
        600,
        &asked(),
        &log,
        &With {
            dropped: &|| false,
            wait: &|seconds| {
                if waits.get() == 0 {
                    carry_back(&plan, &said, "4 passed\n", PASSED);
                    // A folder in the log's place opens and reads as
                    // nothing a log holds.
                    let carried = plan.carried.join(laid(&plan)).join("out/log");
                    fs::remove_file(&carried).expect("the carried log, taken away");
                    fs::create_dir(&carried).expect("a folder in the log's place");
                }
                waits.set(waits.get() + seconds);
            },
            hash: &|_| Some(HASH.to_owned()),
            say: &|line| lines.borrow_mut().push(line.to_owned()),
            now: NOW,
            counts: &Counts::new(),
        },
    );
    let lines = lines.into_inner();
    assert_eq!(
        sent,
        Sent::Here,
        "a run whose log couldn't be kept was counted: {lines:?}"
    );
    assert!(
        says(&lines, "its log couldn't be kept in"),
        "why the run isn't counted wasn't said: {lines:?}"
    );
    assert_eq!(
        fs::read_to_string(&log).expect("the test's log"),
        "what stood there\n",
        "a log kept in part stayed where the run made here is judged"
    );
}

#[test]
fn a_pass_from_the_first_failures_machine_on_the_second_run_is_a_pass() {
    // Only a second red says no more than the first did.
    let state = Scratch::named("elsewhere-red-then-green-same");
    let plan = counting(&state);
    let counts = Counts::new();
    let red = said_with(Some(("code", "1")));
    let (first, _) = sent_in(&state, &plan, &counts, Some((red.as_str(), RED, FAILED)));
    assert_eq!(first, Sent::Failed(1), "the first red wasn't counted");
    let green = said_with(None);
    let back = Some((green.as_str(), "4 passed\n", PASSED));
    let (second, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 700), back);
    assert_eq!(
        second,
        Sent::Passed,
        "a pass from the machine that made the first red wasn't counted: {lines:?}"
    );
}

#[test]
fn a_pass_on_the_second_run_there_is_counted_and_names_its_machine() {
    let state = Scratch::named("elsewhere-red-then-green");
    let plan = counting(&state);
    let counts = Counts::new();
    let red = said_with(Some(("code", "1")));
    let (first, _) = sent_in(&state, &plan, &counts, Some((red.as_str(), RED, FAILED)));
    assert_eq!(first, Sent::Failed(1), "the first red wasn't counted");
    let green = said_with(Some(("machine", "worker-nine")));
    let back = Some((green.as_str(), "4 passed\n", PASSED));
    let (second, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 700), back);
    assert_eq!(
        second,
        Sent::Passed,
        "the pass on a second run wasn't counted: {lines:?}"
    );
    assert_eq!(
        ran_at(&state.root, COMMIT),
        [(CHECK.to_owned(), "worker-nine".to_owned())],
        "the machine the pass on a second run came from"
    );
}

#[test]
fn only_a_red_counted_there_sends_a_second_run() {
    let state = Scratch::named("elsewhere-green-once");
    let plan = counting(&state);
    let counts = Counts::new();
    let said = said_with(None);
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let (first, _) = sent_in(&state, &plan, &counts, back);
    assert_eq!(first, Sent::Passed, "the first run's pass wasn't counted");
    let (second, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 700), back);
    assert_eq!(
        second,
        Sent::Here,
        "a second run went after a pass: {lines:?}"
    );
}

#[test]
fn a_second_run_not_back_in_time_runs_here_and_rests_nothing() {
    let state = Scratch::named("elsewhere-red-late");
    let plan = counting(&state);
    let counts = Counts::new();
    let red = said_with(Some(("code", "1")));
    let (first, _) = sent_in(&state, &plan, &counts, Some((red.as_str(), RED, FAILED)));
    assert_eq!(first, Sent::Failed(1), "the first red wasn't counted");
    let (second, lines) = sent_for(&state, &plan, &counts, (&asked(), NOW + 700), None);
    assert_eq!(
        second,
        Sent::Here,
        "a second run not back was counted: {lines:?}"
    );
    assert!(
        says(&lines, "wasn't back in 1200 s; it runs here") && !says(&lines, "nothing is sent"),
        "what was said of the second run not back: {lines:?}"
    );
    let other = Asked {
        check: "vm-other",
        ..asked()
    };
    let green = said_with(None).replace(CHECK, "vm-other");
    let back = Some((green.as_str(), "4 passed\n", PASSED));
    let (next, lines) = sent_for(&state, &plan, &counts, (&other, NOW + 2000), back);
    assert_eq!(
        next,
        Sent::Passed,
        "a second run that waited for a machine alone rested every send: {lines:?}"
    );
}
