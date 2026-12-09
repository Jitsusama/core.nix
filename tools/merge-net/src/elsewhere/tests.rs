use std::cell::{Cell, RefCell};

use serde_json::json;

use super::*;
use crate::state::Scratch;

const COMMIT: &str = "87913b900ef466a5c189a534aecc854587c48d5d";
const CHECK: &str = "vm-desktop-keeps-pace";
const DRV: &str = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-vm-test-run-keeps-pace.drv";
const HASH: &str = "2a965cec9ca424d71e30";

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
    let folder = |name: &str| state.root.join(name).display().to_string();
    for name in ["inbox", "ended", "carried"] {
        fs::create_dir_all(state.root.join(name)).expect("a plan's folder");
    }
    plan(
        &json!({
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
        .to_string(),
    )
    .expect("a plan that reads")
}

/// What a run says of itself, `key` said as `value` where one is given.
fn said_with(change: Option<(&str, &str)>) -> String {
    [
        ("commit", COMMIT),
        ("check", CHECK),
        ("machine", "one"),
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

/// Lay what the carrier brings back of the newest run in `plan`'s inbox:
/// its log, what it said and its end.
fn carry_back(plan: &Plan, said: &str, log: &str, ended: &str) {
    let tag = fs::read_dir(&plan.inbox)
        .expect("the inbox")
        .filter_map(Result::ok)
        .map(|laid| laid.file_name())
        .max()
        .expect("a run laid in the inbox");
    let out = plan.carried.join(&tag).join("out");
    fs::create_dir_all(&out).expect("the carried folder");
    fs::write(out.join("said"), said).expect("what the run said");
    fs::write(out.join("log"), log).expect("the run's log");
    fs::write(plan.ended.join(&tag), ended).expect("the run's end");
}

/// A send of `asked()` under `state`, whose carrier brings `back` after
/// the first wait, where it brings anything: how it ended, and what was
/// said.
fn sent_in(
    state: &Scratch,
    plan: &Plan,
    counts: &Counts,
    back: Option<(&str, &str, &str)>,
) -> (Sent, Vec<String>) {
    let lines = RefCell::new(Vec::new());
    let waits = Cell::new(0_u64);
    let sent = send(
        plan,
        &state.root,
        600,
        &asked(),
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
            now: 1_796_858_000,
            counts,
        },
    );
    (sent, lines.into_inner())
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
        (
            "machines",
            json!(["one; rm"]),
            "a machine that isn't a plain name",
        ),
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
fn a_folders_name_is_one_a_carrier_takes_or_none() {
    assert_eq!(
        tag(COMMIT, CHECK, 1_796_858_000, 3).as_deref(),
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
fn the_script_builds_the_check_asked_and_says_what_it_built() {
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
        "the lines a carrier reads"
    );
    let attribute = format!("'{}#checks.x86_64-linux.{CHECK}", asked().flake);
    for wanted in [
        format!("said commit '{COMMIT}'"),
        format!("said check '{CHECK}'"),
        format!("nix eval --raw {attribute}.drvPath'"),
        format!("nix build --no-link -L {attribute}'"),
        r#"said drv "$drv""#.to_owned(),
        r#"said code "$code""#.to_owned(),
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
fn a_run_is_counted_only_where_it_is_the_run_asked() {
    let ended = "rc=0 END 2026-12-09T23:20:42Z began 2026-12-09T23:08:49Z\nout: carried\n";
    assert_eq!(
        counted(ended, &said_with(None), Some(HASH), &asked()),
        Ok(Back {
            machine: "one".to_owned(),
            code: 0
        }),
        "a run that says everything asked"
    );
    let failed = "rc=1 END 2026-12-09T23:20:42Z began 2026-12-09T23:08:49Z\n";
    assert_eq!(
        counted(
            failed,
            &said_with(Some(("code", "1"))),
            Some(HASH),
            &asked()
        ),
        Ok(Back {
            machine: "one".to_owned(),
            code: 1
        }),
        "a failure that says everything asked"
    );
    for (key, to, why) in [
        (
            "commit",
            "5a6aeab210e67ffe495c01ee9e54c2e81bb54bbd",
            "another commit",
        ),
        ("check", "vm-desktop-looks", "another check"),
        ("drv", "/nix/store/bbbb-other.drv", "another derivation"),
        ("drv", "", "no derivation"),
        ("machine", "", "no machine"),
        ("code", "1", "an exit its end doesn't say"),
        ("code", "", "no exit"),
        ("log", "ffff", "a log other than the one carried"),
    ] {
        let said = said_with(Some((key, to)));
        assert!(
            counted(ended, &said, Some(HASH), &asked()).is_err(),
            "a run of {why} was counted"
        );
    }
    assert!(
        counted(
            "END 2026-12-09T23:20:42Z\n",
            &said_with(None),
            Some(HASH),
            &asked()
        )
        .is_err(),
        "an end with no exit was counted"
    );
    assert!(
        counted(ended, &said_with(None), None, &asked()).is_err(),
        "a run whose carried log doesn't read was counted"
    );
}

#[test]
fn a_pass_that_comes_back_is_counted_and_its_machine_kept() {
    let state = Scratch::named("elsewhere-back");
    let plan = plan_under(&state, 24);
    let log = "building '/nix/store/cccc-vm-test-run.drv'...\n4 passed in 633.05s\n";
    let back = Some((said_with(None), log, "rc=0 END now began then\n"));
    let back = back
        .as_ref()
        .map(|(said, log, ended)| (said.as_str(), *log, *ended));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(sent, Sent::Back(0), "the pass wasn't counted: {lines:?}");
    let kept = fs::read_to_string(state.root.join("log")).expect("the run's log, kept");
    assert!(
        kept.starts_with("merge-net: run on one as net-") && kept.ends_with(log),
        "the log kept isn't the run's under the net's line: {kept}"
    );
    assert_eq!(
        ran_at(&state.root, COMMIT),
        [(CHECK.to_owned(), "one".to_owned())],
        "the machine the round's line names"
    );
    assert!(
        lines.iter().any(|line| line.contains("pinned to one")) && lines.len() == 2,
        "what was said of the send and its return: {lines:?}"
    );
    assert!(
        ran_at(&state.root, "5a6aeab210e67ffe495c01ee9e54c2e81bb54bbd").is_empty(),
        "a run was named at a commit it didn't run at"
    );
}

#[test]
fn only_one_run_of_a_test_at_a_commit_goes_elsewhere() {
    let state = Scratch::named("elsewhere-once");
    let plan = plan_under(&state, 24);
    let counts = Counts::new();
    let said = said_with(Some(("code", "1")));
    let back = Some((
        said.as_str(),
        "1 failed in 600s\n",
        "rc=1 END now began then\n",
    ));
    let (first, _) = sent_in(&state, &plan, &counts, back);
    assert_eq!(
        first,
        Sent::Back(1),
        "the failure that came back wasn't counted"
    );
    let (second, lines) = sent_in(&state, &plan, &counts, back);
    assert_eq!(second, Sent::Here, "its confirming run went elsewhere too");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("one run of it there went already")),
        "why the second runs here wasn't said: {lines:?}"
    );
}

#[test]
fn a_run_not_back_in_twice_its_quiet_time_runs_here() {
    let state = Scratch::named("elsewhere-late");
    let plan = plan_under(&state, 24);
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), None);
    assert_eq!(sent, Sent::Here, "a run never back was counted");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("wasn't back in 1200 s; it runs here")),
        "the bound wasn't said: {lines:?}"
    );
    let withdrawn = fs::read_dir(&plan.inbox)
        .expect("the inbox")
        .filter_map(Result::ok)
        .all(|laid| laid.path().join(".withdraw").is_file());
    assert!(withdrawn, "a run nothing waits for was left to be started");
    assert!(
        ran_at(&state.root, COMMIT).is_empty(),
        "a run never back named a machine"
    );
}

#[test]
fn a_run_that_says_less_than_asked_runs_here() {
    let state = Scratch::named("elsewhere-less");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("drv", "/nix/store/bbbb-other.drv")));
    let back = Some((said.as_str(), "4 passed\n", "rc=0 END now began then\n"));
    let (sent, lines) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(sent, Sent::Here, "a pass of another derivation was counted");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("isn't counted, since its drv is")),
        "why it isn't counted wasn't said: {lines:?}"
    );
    assert!(
        !state.root.join("log").exists(),
        "an uncounted run's log was kept as the test's"
    );
}

#[test]
fn a_run_whose_machine_fetched_nothing_is_no_failure() {
    let state = Scratch::named("elsewhere-unfetched");
    let plan = plan_under(&state, 24);
    let said = said_with(Some(("code", "1")));
    let log =
        format!("error: it failed while fetching the input 'github:someone/core.nix/{COMMIT}'\n");
    assert!(
        crate::world::unfetched([log.as_str()], COMMIT),
        "the log doesn't read as a commit not fetched, so the case proves nothing"
    );
    let back = Some((said.as_str(), log.as_str(), "rc=1 END now began then\n"));
    let (sent, _) = sent_in(&state, &plan, &Counts::new(), back);
    assert_eq!(
        sent,
        Sent::Here,
        "a run that fetched nothing was counted as a failure"
    );
}

#[test]
fn no_more_runs_are_out_at_once_than_the_plan_says() {
    let state = Scratch::named("elsewhere-at-once");
    let plan = plan_under(&state, 1);
    let counts = Counts::new();
    counts.out.store(1, Ordering::Relaxed);
    let (sent, lines) = sent_in(&state, &plan, &counts, None);
    assert_eq!(sent, Sent::Here, "a run went out past the count");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("1 runs are out already")),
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
        "; a run of these was counted from another machine: vm-desktop-keeps-pace on one",
        "the round's words for a run counted from elsewhere"
    );
}
