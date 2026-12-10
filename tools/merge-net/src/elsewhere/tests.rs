use std::cell::{Cell, RefCell};
use std::process::Command;

use serde_json::json;

use super::*;
use crate::state::Scratch;

const COMMIT: &str = "87913b900ef466a5c189a534aecc854587c48d5d";
const OTHER: &str = "5a6aeab210e67ffe495c01ee9e54c2e81bb54bbd";
const CHECK: &str = "vm-desktop-keeps-pace";
const DRV: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-vm-test-run-keeps-pace.drv";
const HASH: &str = "2a965cec9ca424d71e30";
const NOW: u64 = 1_796_858_000;
const PASSED: &str = "rc=0 END 2026-12-09T23:20:42Z began 2026-12-09T23:08:49Z\nout: carried\n";
const FAILED: &str = "rc=1 END 2026-12-09T23:20:42Z began 2026-12-09T23:08:49Z\n";

fn asked() -> Asked<'static> {
    Asked {
        commit: COMMIT,
        check: CHECK,
        drv: DRV,
        flake: "github:someone/core.nix/87913b900ef466a5c189a534aecc854587c48d5d",
        system: "x86_64-linux",
    }
}

/// A plan whose folders lie under `state`, sending `CHECK`, 600 s quiet.
fn plan_under(state: &Scratch, at_once: usize) -> Plan {
    plan(&plan_said(state, at_once)).expect("a plan that reads")
}

/// What the file of such a plan says.
fn plan_said(state: &Scratch, at_once: usize) -> String {
    let folder = |name: &str| state.root.join(name).display().to_string();
    for name in ["inbox", "ended", "carried"] {
        fs::create_dir_all(state.root.join(name)).expect("a plan's folder");
    }
    json!({
        "header": ["# cores 8", "# asker SOMEONE"],
        "pin": "# room {}",
        "machines": ["one", "two"],
        "at_once": at_once,
        "staging": folder("staging"),
        "inbox": folder("inbox"),
        "ended": folder("ended"),
        "carried": folder("carried"),
        "tests": { CHECK: 600 },
    })
    .to_string()
}

/// What a run says of itself, `key` said as `value` where one is given.
fn said_with(change: Option<(&str, &str)>) -> String {
    [
        ("commit", COMMIT),
        ("check", CHECK),
        ("machine", "machine-one"),
        ("id", "id-of-one"),
        ("drv", DRV),
        ("log", HASH),
        ("code", "0"),
    ]
    .into_iter()
    .map(|(key, value)| match change {
        Some((changed, to)) if changed == key => format!("{key} {to}\n"),
        _ => format!("{key} {value}\n"),
    })
    .collect()
}

/// The name of the newest run laid in `plan`'s inbox.
fn laid(plan: &Plan) -> std::ffi::OsString {
    fs::read_dir(&plan.inbox)
        .expect("the inbox")
        .filter_map(Result::ok)
        .map(|laid| laid.file_name())
        .max()
        .expect("a run laid in the inbox")
}

/// Lay what comes back of the newest run in `plan`'s inbox: its log,
/// what it said and its end.
fn carry_back(plan: &Plan, said: &str, log: &str, ended: &str) {
    let tag = laid(plan);
    let out = plan.carried.join(&tag).join("out");
    fs::create_dir_all(&out).expect("the carried folder");
    fs::write(out.join("said"), said).expect("what the run said");
    fs::write(out.join("log"), log).expect("the run's log");
    fs::write(plan.ended.join(&tag), ended).expect("the run's end");
}

/// A send of `asked` under `state` at the second `now`, where `back`
/// comes back after the first wait, if anything does: how it ended, and
/// what was said.
fn sent_for(
    state: &Scratch,
    plan: &Plan,
    counts: &Counts,
    (asked, now): (&Asked, u64),
    back: Option<(&str, &str, &str)>,
) -> (Sent, Vec<String>) {
    let lines = RefCell::new(Vec::new());
    let waits = Cell::new(0_u64);
    let sent = send(
        plan,
        &state.root,
        600,
        asked,
        &state.root.join("log"),
        &With {
            dropped: &|| false,
            wait: &|seconds| {
                if waits.get() == 0
                    && let Some((said, log, ended)) = back
                {
                    carry_back(plan, said, log, ended);
                }
                waits.set(waits.get() + seconds);
            },
            hash: &|_| Some(HASH.to_owned()),
            say: &|line| lines.borrow_mut().push(line.to_owned()),
            now,
            counts,
        },
    );
    (sent, lines.into_inner())
}

/// A send of `asked()` under `state`, as `sent_for`.
fn sent_in(
    state: &Scratch,
    plan: &Plan,
    counts: &Counts,
    back: Option<(&str, &str, &str)>,
) -> (Sent, Vec<String>) {
    sent_for(state, plan, counts, (&asked(), NOW), back)
}

/// Whether a line of `lines` holds `words`.
fn says(lines: &[String], words: &str) -> bool {
    lines.iter().any(|line| line.contains(words))
}

#[test]
fn a_plan_says_what_is_sent_and_how() {
    let state = Scratch::named("elsewhere-plan");
    let plan = plan_under(&state, 24);
    assert_eq!(
        plan.quiet(CHECK),
        Some(600),
        "the listed test's quiet seconds"
    );
    assert_eq!(
        plan.quiet("vm-desktop-looks"),
        None,
        "a test not listed isn't sent"
    );
    assert_eq!(plan.at_once, 24, "the count said");
}

#[test]
fn a_plan_that_could_run_something_else_is_refused() {
    let whole = json!({
        "header": ["# cores 8"], "pin": "# room {}", "machines": ["one"], "at_once": 2,
        "staging": "/s", "inbox": "/i", "ended": "/e", "carried": "/c",
        "tests": { CHECK: 600 },
    });
    assert!(
        plan(&whole.to_string()).is_ok(),
        "the whole plan didn't read"
    );
    for (key, wrong, why) in [
        (
            "header",
            json!(["nix run something"]),
            "a header line that is no comment",
        ),
        (
            "header",
            json!(["# cores 8\nrm -r out"]),
            "a header line of two lines",
        ),
        (
            "pin",
            json!("# room"),
            "a pin with no place for the machine",
        ),
        ("pin", json!("rm -r {}"), "a pin that is no comment"),
        (
            "machines",
            json!(["one; rm"]),
            "a machine that isn't a plain name",
        ),
        (
            "machines",
            json!(["one", "kind-one"]),
            "a machine whose runs would be taken for another's",
        ),
        ("machines", json!(["one", "one"]), "a machine named twice"),
        ("pin", json!(null), "machines with nothing pinning a run"),
        ("at_once", json!(0), "no run at once"),
        ("inbox", json!("inbox"), "a folder not named whole"),
        ("tests", json!({ CHECK: 0 }), "a test with no quiet seconds"),
        ("tests", json!([CHECK]), "tests with no seconds at all"),
    ] {
        let mut changed = whole.clone();
        changed[key] = wrong;
        assert!(plan(&changed.to_string()).is_err(), "{why} was taken");
    }
    assert!(plan("{").is_err(), "a plan that isn't JSON was taken");
}

#[test]
fn no_plan_file_sends_nothing_and_one_that_cant_read_says_so() {
    let state = Scratch::named("elsewhere-no-plan");
    assert!(
        plan_in(&state.root).is_none(),
        "a plan was read where no file is"
    );
    fs::write(state.root.join(PLAN), "{").expect("a broken plan");
    assert!(
        matches!(plan_in(&state.root), Some(Err(_))),
        "a broken plan didn't say what is wrong with it"
    );
}

#[test]
fn only_a_plan_that_reads_and_lists_a_test_sends_it() {
    // 10 December: a round starts the tests its plan lists ahead of
    // its longest, and asks only the plan which those are.
    let state = Scratch::named("elsewhere-sends");
    assert!(
        !sends(&state.root, CHECK),
        "a test was sent where no plan is"
    );
    fs::write(state.root.join(PLAN), "{").expect("a broken plan");
    assert!(
        !sends(&state.root, CHECK),
        "a test was sent by a plan that doesn't read"
    );
    fs::write(state.root.join(PLAN), plan_said(&state, 1)).expect("a plan");
    assert!(
        sends(&state.root, CHECK),
        "a test the plan lists isn't sent"
    );
    assert!(
        !sends(&state.root, "vm-desktop-looks"),
        "a test the plan doesn't list is sent"
    );
}

#[test]
fn a_folders_name_is_one_that_is_taken_or_none() {
    assert_eq!(
        tag(COMMIT, CHECK, NOW, 3).as_deref(),
        Some("net-1796858000-3-87913b900ef4-vm-desktop-keeps-pace"),
        "the name of a run's folder"
    );
    assert_eq!(
        tag(COMMIT, "Vm-Test", 1, 0),
        None,
        "a capital went into a name"
    );
    assert_eq!(
        tag(COMMIT, &"a".repeat(60), 1, 0),
        None,
        "a name past eighty was made"
    );
    assert_ne!(
        tag(COMMIT, CHECK, 1, 0),
        tag(COMMIT, CHECK, 1, 1),
        "two runs sent in one second share a name"
    );
}

#[test]
fn the_script_builds_the_derivation_it_evaluated_and_says_it() {
    let state = Scratch::named("elsewhere-script");
    let plan = plan_under(&state, 24);
    let script = script(&plan, Some("two"), &asked()).expect("a script");
    let lines: Vec<&str> = script.lines().collect();
    assert_eq!(
        lines[..4],
        [
            "#!/usr/bin/env bash",
            "# cores 8",
            "# asker SOMEONE",
            "# room two"
        ],
        "the lines read by what takes the folder"
    );
    let attribute = format!("'{}#checks.x86_64-linux.{CHECK}", asked().flake);
    for wanted in [
        format!("said commit '{COMMIT}'"),
        format!("said check '{CHECK}'"),
        format!("nix eval --raw {attribute}.drvPath'"),
        format!(r#"[ "$drv" = '{DRV}' ] || exit 71"#),
        r#"nix build --no-link -L "$drv^*""#.to_owned(),
    ] {
        assert!(
            script.contains(&wanted),
            "the script lacks `{wanted}`:\n{script}"
        );
    }
    let unpinned = super::script(&plan, None, &asked()).expect("a script");
    assert!(
        !unpinned.contains("# room"),
        "a run with no machine was pinned"
    );
}

/// Run `script` in a folder of its own under `state`, where `nix`
/// evaluates to `drv` and builds with the exit `code`: its exit, what
/// it said of itself and its log's hash.
fn run_of(state: &Scratch, script: &str, drv: &str, code: i32) -> (Option<i32>, String, String) {
    let folder = state.root.join(format!("run-{code}-{}", drv.len()));
    fs::create_dir_all(&folder).expect("the run's folder");
    fs::write(folder.join("run.sh"), script).expect("the run's script");
    let stubs = r#"nix() { case "$1" in
  eval) printf '%s' "$STUB_DRV" ;;
  build) echo "building $4"; return "$STUB_CODE" ;;
esac; }
hostname() { echo machine-one; }
cat() { echo id-of-one; }
. ./run.sh"#;
    let ran = Command::new("bash")
        .args(["-c", stubs])
        .current_dir(&folder)
        .env("STUB_DRV", drv)
        .env("STUB_CODE", code.to_string())
        .status()
        .expect("bash, to run the script");
    let said = fs::read_to_string(folder.join("out/said")).expect("what the run said");
    let hash = crate::world::sha256_of(&folder.join("out/log")).expect("the log's hash");
    (ran.code(), said, hash)
}

#[test]
fn the_script_as_run_says_what_the_net_counts() {
    let state = Scratch::named("elsewhere-ran");
    let plan = plan_under(&state, 24);
    let script = script(&plan, Some("one"), &asked()).expect("a script");
    let pinned = Some("one");

    let (exit, said, hash) = run_of(&state, &script, DRV, 0);
    assert_eq!(exit, Some(0), "a build that passed left another exit");
    assert_eq!(
        counted(PASSED, &said, Some(&hash), &asked(), pinned),
        Ok("machine-one".to_owned()),
        "a pass as the script says it wasn't counted: {said}"
    );
    assert!(
        said.contains("id id-of-one\n"),
        "the script didn't say the machine's own id: {said}"
    );

    let (exit, said, hash) = run_of(&state, &script, DRV, 1);
    assert_eq!(exit, Some(1), "a build that failed left another exit");
    let why = counted(FAILED, &said, Some(&hash), &asked(), pinned)
        .expect_err("a failure as the script says it was counted");
    assert!(
        why.contains("it failed there, with exit 1"),
        "a failing build wasn't said as one: {why}"
    );
    assert!(
        counted(PASSED, &said, Some(&hash), &asked(), pinned).is_err(),
        "a failing build was counted where its end says it passed"
    );

    let other = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-other.drv";
    let (exit, said, _) = run_of(&state, &script, other, 0);
    assert_eq!(
        exit,
        Some(71),
        "a derivation other than the net's was built"
    );
    assert!(
        !said.contains("code ") && said.contains(&format!("drv {other}")),
        "what a run that built nothing said: {said}"
    );
}

#[test]
fn a_word_that_isnt_plain_makes_no_script() {
    let state = Scratch::named("elsewhere-unplain");
    let plan = plan_under(&state, 24);
    for (asked, why) in [
        (
            Asked {
                commit: "main",
                ..asked()
            },
            "a branch's name for a commit",
        ),
        (
            Asked {
                check: "a'; rm -r .; '",
                ..asked()
            },
            "a check that ends its quotes",
        ),
        (
            Asked {
                flake: "github:x/y/$(id)",
                ..asked()
            },
            "a flake that runs something",
        ),
        (
            Asked {
                drv: "/nix/store/a' ] || rm -r . #",
                ..asked()
            },
            "a derivation that ends its quotes",
        ),
        (
            Asked {
                system: "",
                ..asked()
            },
            "no system",
        ),
    ] {
        assert!(script(&plan, None, &asked).is_none(), "{why} made a script");
    }
}

#[test]
fn only_a_pass_of_the_run_asked_is_counted() {
    let pinned = Some("one");
    assert_eq!(
        counted(PASSED, &said_with(None), Some(HASH), &asked(), pinned),
        Ok("machine-one".to_owned()),
        "a pass that says everything asked"
    );
    assert_eq!(
        counted(PASSED, &said_with(None), Some(HASH), &asked(), None),
        Ok("machine-one".to_owned()),
        "a pass of a run pinned nowhere"
    );
    let whole = Some("machine-one");
    assert_eq!(
        counted(PASSED, &said_with(None), Some(HASH), &asked(), whole),
        Ok("machine-one".to_owned()),
        "a pass on a machine pinned by its whole name, dash and all"
    );
    let failure = counted(
        FAILED,
        &said_with(Some(("code", "1"))),
        Some(HASH),
        &asked(),
        pinned,
    );
    assert!(
        failure
            .as_ref()
            .is_err_and(|why| why.contains("a failure counts only as made here")),
        "a failure that says everything asked: {failure:?}"
    );
    for (key, to, why) in [
        ("commit", OTHER, "another commit"),
        ("check", "vm-desktop-looks", "another check"),
        ("drv", "/nix/store/bbbb-other.drv", "another derivation"),
        ("drv", "", "no derivation"),
        ("machine", "", "no machine"),
        ("machine", "machine-two", "a machine it wasn't pinned to"),
        (
            "machine",
            "machine-none",
            "a machine whose name only ends as the pinned one's",
        ),
        (
            "machine",
            "machine.one",
            "a machine whose name parts at a dot, not a dash",
        ),
        ("machine", "one; passed", "a machine that is no plain name"),
        ("code", "1", "an exit its end doesn't say"),
        ("code", "", "no exit"),
        ("log", "ffff", "a log other than the one carried"),
    ] {
        let said = said_with(Some((key, to)));
        assert!(
            counted(PASSED, &said, Some(HASH), &asked(), pinned).is_err(),
            "a run of {why} was counted"
        );
    }
    assert!(
        counted(
            "END 2026-12-09T23:20:42Z\n",
            &said_with(None),
            Some(HASH),
            &asked(),
            pinned
        )
        .is_err(),
        "an end with no exit was counted"
    );
    assert!(
        counted(PASSED, &said_with(None), None, &asked(), pinned).is_err(),
        "a run whose carried log doesn't read was counted"
    );
}

#[test]
fn a_pass_that_comes_back_is_counted_and_its_machine_kept() {
    let state = Scratch::named("elsewhere-back");
    let plan = plan_under(&state, 24);
    let log = "building '/nix/store/cccc-vm-test-run.drv'...\n4 passed in 633.05s\n";
    let said = said_with(None);
    let back = Some((said.as_str(), log, PASSED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(sent, Sent::Passed, "the pass wasn't counted: {lines:?}");
    let kept = fs::read_to_string(state.root.join("log")).expect("the run's log, kept");
    assert!(
        kept.starts_with("merge-net: run on machine-one as net-") && kept.ends_with(log),
        "the log kept isn't the run's under the net's line: {kept}"
    );
    assert_eq!(
        ran_at(&state.root, COMMIT),
        [(CHECK.to_owned(), "machine-one".to_owned())],
        "the machine the round's line names"
    );
    let note = fs::read_to_string(note(&state.root, COMMIT, CHECK)).expect("the run's note");
    assert!(
        note.ends_with(&format!("log {HASH}\nid id-of-one\nmachine machine-one\n")),
        "the note doesn't keep the log's hash and the machine's id for a run made again: {note}"
    );
    assert!(
        says(&lines, "pinned to one") && lines.len() == 2,
        "what was said of the send and its return: {lines:?}"
    );
    assert!(
        ran_at(&state.root, OTHER).is_empty(),
        "a run was named at a commit it didn't run at"
    );
    assert!(
        !plan.carried.join(laid(&plan)).exists(),
        "what was carried of a run counted was left behind"
    );
}

#[test]
fn a_machines_id_that_isnt_one_plain_word_is_kept_as_none() {
    let state = Scratch::named("elsewhere-id");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("id", "two words")));
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    let note = fs::read_to_string(note(&state.root, COMMIT, CHECK)).expect("the run's note");
    assert!(
        sent == Sent::Passed && note.contains("\nid -\n"),
        "an id of two words wasn't kept as none, or its pass wasn't counted: {note} {lines:?}"
    );
}

#[test]
fn a_failure_that_comes_back_is_not_counted_and_runs_here() {
    let state = Scratch::named("elsewhere-failed");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("code", "1")));
    let back = Some((said.as_str(), "1 failed in 600s\n", FAILED));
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
}

#[test]
fn only_the_first_run_of_a_test_at_a_commit_may_go() {
    let state = Scratch::named("elsewhere-once");
    let plan = plan_under(&state, 24);
    let counts = Counts::new();
    let said = said_with(None);
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let (first, _) = sent_in(&state, &plan, &counts, back);
    assert_eq!(first, Sent::Passed, "the first run's pass wasn't counted");
    let (second, lines) = sent_in(&state, &plan, &counts, back);
    assert_eq!(second, Sent::Here, "a second run of it went too");
    assert!(
        says(
            &lines,
            "a run of it at this commit was asked of one already"
        ),
        "why the second runs here wasn't said: {lines:?}"
    );
}

#[test]
fn a_first_run_kept_here_leaves_the_next_here_too() {
    let state = Scratch::named("elsewhere-first-here");
    let plan = plan_under(&state, 1);
    let counts = Counts::new();
    counts.out.store(1, Ordering::Relaxed);
    let (first, lines) = sent_in(&state, &plan, &counts, None);
    assert_eq!(first, Sent::Here, "a run went out past the count");
    assert!(
        says(&lines, "1 runs are out already"),
        "the count wasn't said: {lines:?}"
    );
    assert_eq!(
        counts.out.load(Ordering::Relaxed),
        1,
        "a run not sent is still counted out"
    );
    assert!(
        fs::read_dir(&plan.inbox)
            .expect("the inbox")
            .next()
            .is_none(),
        "a run was laid past the count"
    );
    counts.out.store(0, Ordering::Relaxed);
    let said = said_with(None);
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let (second, lines) = sent_in(&state, &plan, &counts, back);
    assert_eq!(
        second,
        Sent::Here,
        "the run after one made here went, so a pass there could answer a failure here: \
         {lines:?}"
    );
}

#[test]
fn a_run_not_back_in_twice_its_quiet_time_runs_here_and_sending_rests() {
    let state = Scratch::named("elsewhere-late");
    let plan = plan_under(&state, 24);
    let counts = Counts::new();
    let (sent, lines) = sent_in(&state, &plan, &counts, None);
    assert_eq!(sent, Sent::Here, "a run never back was counted");
    assert!(
        says(
            &lines,
            "wasn't back in 1200 s; it runs here, and nothing is sent for 3600 s"
        ),
        "the bound wasn't said: {lines:?}"
    );
    assert!(
        plan.inbox.join(laid(&plan)).join(".withdraw").is_file(),
        "a run nothing waits for was left to be started"
    );
    assert!(
        ran_at(&state.root, COMMIT).is_empty(),
        "a run never back named a machine"
    );

    let other = Asked {
        commit: OTHER,
        ..asked()
    };
    let said = said_with(Some(("commit", OTHER)));
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let soon = NOW + 1200 + 600;
    let (rested, lines) = sent_for(&state, &plan, &counts, (&other, soon), back);
    assert_eq!(rested, Sent::Here, "a run was sent inside the hour's rest");
    assert!(
        says(&lines, "nothing is sent for 3000 s more"),
        "the rest wasn't said: {lines:?}"
    );
    assert_eq!(
        resting(&state.root, NOW + 1200 + 3600),
        None,
        "the rest outlasts its hour"
    );
}

#[test]
fn a_run_that_says_less_than_asked_runs_here() {
    let state = Scratch::named("elsewhere-less");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("drv", "/nix/store/bbbb-other.drv")));
    let back = Some((said.as_str(), "4 passed\n", PASSED));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(sent, Sent::Here, "a pass of another derivation was counted");
    assert!(
        says(&lines, "isn't counted, since its drv is"),
        "why it isn't counted wasn't said: {lines:?}"
    );
    assert!(
        !state.root.join("log").exists(),
        "an uncounted run's log was kept as the test's"
    );
}

#[test]
fn a_pass_from_a_machine_the_run_wasnt_pinned_to_runs_here() {
    let state = Scratch::named("elsewhere-strayed");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("machine", "machine-none")));
    let (sent, lines) = sent_in(
        &state,
        &plan,
        &Counts::new(),
        Some((said.as_str(), "4 passed\n", PASSED)),
    );
    let why = "isn't counted, since it ran on machine-none, where it was pinned to one";
    assert!(
        sent == Sent::Here && says(&lines, why),
        "a pass from a machine the send didn't pin it to: {sent:?}, {lines:?}"
    );
}

#[test]
fn an_end_seen_before_its_line_is_written_is_waited_on() {
    let state = Scratch::named("elsewhere-half-ended");
    let plan = plan_under(&state, 24);
    let lines = RefCell::new(Vec::new());
    let waits = Cell::new(0_u64);
    let said = said_with(None);
    let sent = send(
        &plan,
        &state.root,
        600,
        &asked(),
        &state.root.join("log"),
        &With {
            dropped: &|| false,
            wait: &|seconds| {
                let end = if waits.get() == 0 { "" } else { PASSED };
                carry_back(&plan, &said, "4 passed\n", end);
                waits.set(waits.get() + seconds);
            },
            hash: &|_| Some(HASH.to_owned()),
            say: &|line| lines.borrow_mut().push(line.to_owned()),
            now: NOW,
            counts: &Counts::new(),
        },
    );
    assert_eq!(
        sent,
        Sent::Passed,
        "a run whose end was seen half written wasn't counted: {:?}",
        lines.borrow()
    );
    assert_eq!(
        waits.get(),
        2 * LOOKS_EVERY,
        "the end with no line yet wasn't waited on"
    );
}

#[test]
fn a_run_that_cant_be_laid_runs_here() {
    let state = Scratch::named("elsewhere-unlaid");
    let plan = plan_under(&state, 24);
    let name = tag(COMMIT, CHECK, NOW, 0).expect("the run's name");
    fs::create_dir_all(plan.staging.join(&name)).expect("a folder standing under the name");
    fs::write(plan.staging.join(&name).join("run.sh"), "echo theirs\n").expect("their script");
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), None);
    assert_eq!(
        sent,
        Sent::Here,
        "a folder someone else made was taken as the run's"
    );
    assert!(
        says(&lines, "isn't sent to another machine, since making"),
        "why it wasn't laid wasn't said: {lines:?}"
    );
    assert!(
        !plan.inbox.join(&name).exists(),
        "someone else's folder was moved in to be run"
    );
}

#[test]
fn a_run_nothing_needs_is_withdrawn_and_no_outcome() {
    let state = Scratch::named("elsewhere-dropped");
    let plan = plan_under(&state, 24);
    let sent = send(
        &plan,
        &state.root,
        600,
        &asked(),
        &state.root.join("log"),
        &With {
            dropped: &|| true,
            wait: &|_| {},
            hash: &|_| None,
            say: &|_| {},
            now: 1,
            counts: &Counts::new(),
        },
    );
    assert_eq!(sent, Sent::Dropped, "a dropped run came to something");
    assert!(
        plan.inbox.join(laid(&plan)).join(".withdraw").is_file(),
        "a run nothing needs was left to be started"
    );
}

#[test]
fn a_rounds_line_names_each_machine_or_says_nothing() {
    assert_eq!(
        said(&[]),
        "",
        "a round that sent nothing says something of it"
    );
    assert_eq!(
        said(&[(CHECK.to_owned(), "one".to_owned())]),
        "; a pass of these was counted from another machine: vm-desktop-keeps-pace on one",
        "the round's words for a pass counted from elsewhere"
    );
}
