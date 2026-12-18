use super::*;
use crate::holders::{self, HeldBy};

mod runs;

/// The failed units of `lines` where systemd-run started none of them,
/// with the boots `ended`.
fn units(lines: &str, ended: &Boots) -> BTreeMap<String, u32> {
    let none = holders::Standing::default();
    failed_units(
        lines,
        &holders::Runs::new(),
        &none,
        &|_| HeldBy::Nobody,
        ended,
    )
    .named
}

#[test]
fn a_repositorys_figure_is_about_its_measures_axis() {
    assert_eq!(
        about("code.core.nix.long-files"),
        Some(("organization", health::HEALTH)),
        "a repository's figure didn't find the measure that holds it"
    );
    assert_eq!(
        about("code..long-files"),
        None,
        "a figure naming no repository was taken for one"
    );
}

#[test]
fn a_figure_is_said_by_what_it_is_of() {
    // On 17 November a screen's finding read "DP-4@60Hz's the launcher's
    // keys" in the week's review, and a pair of screens had no words.
    let said = |key: &str| measures().find(|m| m.holds(key)).map(|m| m.said(key));
    let keys = "the launcher's keys past 50 ms";
    assert_eq!(
        [
            said("launcher.keys.late.on.DP-4@60Hz"),
            said("launcher.keys.late.on.DP-4@60Hz+eDP-1@120Hz"),
            said("launcher.keys.late.on.DP-4"),
            said("launcher.keys.presented.on.DP-4@60Hz"),
            said("launcher.changes.presented.on.eDP-1@120Hz"),
            said("launcher.drawers.presented.on.eDP-1@120Hz"),
            said("health.disk./var.most-used-percent"),
            said("code.core.long-files"),
        ],
        [
            Some(format!("{keys} on DP-4 at 60 Hz")),
            Some(format!("{keys} on DP-4 at 60 Hz and eDP-1 at 120 Hz")),
            Some(format!("{keys} on DP-4")),
            Some("a key's median time in the launcher, key to frame on DP-4 at 60 Hz".to_owned()),
            Some(
                "a daemon's change's median time in the launcher, line to frame on eDP-1 at \
                 120 Hz"
                    .to_owned(),
            ),
            Some(
                "a row's details' median time in the launcher, key to frame on eDP-1 at 120 Hz"
                    .to_owned(),
            ),
            Some("the most in use of the disk at /var".to_owned()),
            Some("core's long files that don't say why".to_owned()),
        ],
        "a screen, a disk or a repository wasn't said as what its figure is of"
    );
}

#[test]
fn the_launchers_figures_list_where_axes_reads_the_launcher() {
    // On 12 November a drawer's 66 ms was filed on polish, while
    // `cadence axes` reads the launcher on responsiveness.
    for key in [
        "launcher.opening.presented",
        "launcher.opening.usable",
        "launcher.keys.presented",
        "launcher.keys.late",
        "launcher.keys.late.on.DP-4@60Hz",
        "launcher.keys.presented.on.DP-4@60Hz",
        "launcher.changes.presented",
        "launcher.changes.presented.on.eDP-1@120Hz",
        "launcher.drawers.presented",
        "launcher.drawers.presented.on.DP-4@60Hz",
    ] {
        assert_eq!(
            about(key),
            Some(("responsiveness", LAUNCHER)),
            "{key} isn't read where the launcher is"
        );
    }
    let usable = measures().find(|m| m.key == "launcher.opening.usable");
    assert_eq!(
        usable.and_then(|m| m.bar),
        Some(30.0),
        "an opening isn't held to design.md's 30 ms from a chord to the keys"
    );
}

#[test]
fn a_figure_is_thin_by_its_own_count_under_its_least() {
    let drawers = "launcher.drawers.presented";
    let panel = "launcher.keys.late.on.eDP-1@120Hz";
    let changes = "launcher.changes.presented";
    let day = Day {
        counted: [
            (drawers, 150),
            (panel, 149),
            (changes, 3),
            ("oom.machine", 1),
        ]
        .map(|(key, count)| (key.to_owned(), count))
        .into(),
        ..Day::default()
    };
    assert_eq!(
        [
            drawers,
            panel,
            changes,
            "oom.machine",
            "launcher.keys.presented"
        ]
        .map(|k| day.thin(k)),
        [None, Some((149, 150)), None, None, None],
        "a figure at its least was thin, one under it wasn't, or one with no least or \
         no count kept was"
    );
    // A day with no launcher figure is kept as it was before counts.
    let kept = serde_json::to_string(&Day::default()).expect("a day says itself");
    assert!(
        !kept.contains("counted"),
        "a day with no launcher figure kept an empty list of counts: {kept}"
    );
}

#[test]
fn a_daemons_changes_and_each_screens_are_held_to_no_days() {
    let why = Some("it moves with which places changed");
    assert_eq!(
        [
            "launcher.changes.presented",
            "launcher.changes.presented.on.DP-4@60Hz",
            "launcher.changes.presented.late",
            "launcher.keys.presented",
            "launcher.drawers.presented.on.DP-4@60Hz",
        ]
        .map(unheld),
        [why, why, None, None, None],
        "a daemon's changes or a screen's weren't held to no days, or another figure was"
    );
}

#[test]
fn crashes_are_counted_by_program() {
    let json = r#"[{"time":1,"exe":"/nix/store/x-tex/bin/tex"},
        {"time":2,"exe":"/a/b/biome"},{"time":3,"exe":"/c/biome"},{"time":4}]"#;
    let named = crashes(json);
    assert_eq!(
        named.get("biome"),
        Some(&2),
        "two dumps of biome from two places weren't one program's: {named:?}"
    );
    assert_eq!(
        named.len(),
        2,
        "a dump with no program was counted: {named:?}"
    );
}

#[test]
fn a_scopes_pid_is_left_out_of_its_name() {
    let lines = concat!(
        r#"{"USER_UNIT":"work-3631643-934417.scope","_UID":"1000"}"#,
        "\n",
        r#"{"USER_UNIT":"work-1137263-1378235.scope"}"#,
        "\n",
        r#"{"UNIT":"idle-sleep-follows-the-charger.service"}"#,
        "\n",
        r#"{"USER_UNIT":"zone-check-2af2dh.service"}"#,
        "\nnot json\n"
    );
    let named = units(lines, &Boots::new());
    assert_eq!(
        named.get("work-*-*.scope"),
        Some(&2),
        "two work scopes weren't one name: {named:?}"
    );
    assert!(
        named.contains_key("zone-check-2af2dh.service"),
        "a name with digits among its letters lost them: {named:?}"
    );
    assert_eq!(
        named.len(),
        3,
        "a line that isn't a unit was counted: {named:?}"
    );
}

// On 7 December one socket's service for each connection left 24
// names in a day, each said as new: its third part is two numbers
// joined by an underscore.
#[test]
fn a_connections_service_is_one_name_whatever_numbers_it_carries() {
    let lines = concat!(
        r#"{"UNIT":"offload-agents@5953-1823279-490593_277026338-1000.service"}"#,
        "\n",
        r#"{"UNIT":"offload-agents@5954-1823280-3673857_275996553-1000.service"}"#,
        "\n",
        r#"{"UNIT":"keeps_its_name-_-a_1.service"}"#,
    );
    let named = units(lines, &Boots::new());
    assert_eq!(
        named.get("offload-agents@*-*-*-*.service"),
        Some(&2),
        "two connections' services weren't one name: {named:?}"
    );
    assert!(
        named.contains_key("keeps_its_name-_-a_1.service"),
        "a part with letters, or of underscores alone, was said as a number: {named:?}"
    );
}

// On 11 December the day's note asked for an owner of «a failure of
// user@*.service, new, once»: Thursday's reboot, where the account's
// manager was still walking 355 stops when its five seconds ran out,
// 0.65 s before that boot's last entry. The boots are home's as
// `journalctl --list-boots -o json` gave them at 00:02Z on 12 December.
#[test]
fn the_accounts_manager_ended_by_its_stop_limit_as_a_boot_ends_isnt_a_failed_unit() {
    const BOOTS: &str = r#"[{"index":-1,"boot_id":"808eb15ed5f94ca089cb2f84a8f98bbb",
        "first_entry":1796358875646881,"last_entry":1796944531554564},
        {"index":0,"boot_id":"9a999d86ba33431a9949f58968d20773",
        "first_entry":1796944589809492,"last_entry":1797033751631438}]"#;
    let ended = boots_ended(BOOTS, "9a999d86-ba33-431a-9949-f58968d20773\n");
    let ended = ended.expect("home's own list of boots reads");
    assert_eq!(
        ended,
        Boots::from([(
            "808eb15ed5f94ca089cb2f84a8f98bbb".to_owned(),
            1_796_944_531_554_564
        )]),
        "the boot still running was taken for one ended, or the ended one was lost"
    );
    // How many failures one message counts as: `unit` as its key and name.
    let counted = |unit: &str, result: &str, boot: &str, at: i64| {
        let line = format!(
            r#"{{{unit},"UNIT_RESULT":"{result}","_BOOT_ID":"{boot}","__REALTIME_TIMESTAMP":"{at}"}}"#
        );
        units(&line, &ended).into_values().sum::<u32>()
    };
    let (old, running) = (
        "808eb15ed5f94ca089cb2f84a8f98bbb",
        "9a999d86ba33431a9949f58968d20773",
    );
    let manager = r#""UNIT":"user@1000.service""#;
    let (stopped, last) = (1_796_944_530_903_810, 1_796_944_531_554_564);
    assert_eq!(
        counted(manager, "timeout", old, stopped),
        0,
        "the manager's stop limit as its boot ended was counted"
    );
    // The limit's reach is five minutes before the boot's last entry,
    // to the microsecond, and nothing after it: a timeout said after a
    // boot's last entry is no stop of that boot's.
    for (at, counts, what) in [
        (last, 0, "at its boot's last entry"),
        (last - 300_000_000, 0, "five minutes before its boot ended"),
        (
            last - 300_000_001,
            1,
            "a microsecond past five minutes before",
        ),
        (last - 360_000_000, 1, "six minutes before its boot ended"),
        (last + 1, 1, "a microsecond after its boot's last entry"),
    ] {
        assert_eq!(
            counted(manager, "timeout", old, at),
            counts,
            "a timeout of the manager's {what} wasn't counted as {counts}"
        );
    }
    assert_eq!(
        counted(manager, "timeout", running, 1_797_033_751_000_000),
        1,
        "a timeout of the manager's in the boot still running went uncounted"
    );
    assert_eq!(
        counted(manager, "exit-code", old, stopped),
        1,
        "another failure of the manager's as its boot ended went uncounted"
    );
    assert_eq!(
        counted(r#""UNIT":"camera.service""#, "timeout", old, stopped),
        1,
        "another unit's timeout as its boot ended went uncounted"
    );
    assert_eq!(
        counted(
            r#""USER_UNIT":"user@1000.service""#,
            "timeout",
            old,
            stopped
        ),
        1,
        "a unit of the account's own by that name went uncounted"
    );
    let none = units(
        r#"{"UNIT":"user@1000.service","UNIT_RESULT":"timeout"}"#,
        &ended,
    );
    assert_eq!(
        none.get("user@*.service"),
        Some(&1),
        "a timeout that names no boot or time went uncounted"
    );
}

// Unread, the list names no boot ended, so the manager's stop limit at
// each reboot is counted again: its reader says why, where it said
// nothing and the finding came back with no word of the cause.
#[test]
fn a_list_of_boots_unread_says_why_and_names_none_ended() {
    let boots = r#"[{"boot_id":"808eb15ed5f94ca089cb2f84a8f98bbb","last_entry":7}]"#;
    for (list, running, why) in [
        ("not json", "9a999d86", "the list of boots doesn't read: "),
        (boots, " \n", "the boot now running has no id"),
    ] {
        let unread = boots_ended(list, running);
        assert!(
            unread.as_ref().is_err_and(|said| said.starts_with(why)),
            "a list unread, or no boot known as running, named a boot ended, or didn't \
             say why not: {unread:?}"
        );
        let (ended, said) = boots_known(unread);
        let opens = "cadence: the boots that ended are unread, so each timeout of the \
                     account's manager is counted as a failed unit";
        assert!(
            ended.is_empty()
                && said
                    .as_ref()
                    .is_some_and(|line| line.starts_with(opens) && line.contains(why)),
            "a list unread named a boot ended, or its journal line doesn't say what is \
             counted and why: {ended:?} {said:?}"
        );
    }
    let (ended, said) = boots_known(boots_ended(boots, "9a999d86"));
    assert_eq!(
        (ended.len(), said),
        (1, None),
        "a list that read lost its ended boot, or said it was unread"
    );
}

#[test]
fn a_run_its_starter_reads_isnt_a_failed_unit() {
    let lines = concat!(
        r#"{"USER_UNIT":"merge-net-rerun-worktree-github-Jitsusama-core-nix-jitsusama-repos-serve.service"}"#,
        "\n",
        r#"{"USER_UNIT":"run-p178036-i50400995.service"}"#,
        "\n",
        r#"{"USER_UNIT":"camera.service"}"#,
    );
    let named = units(lines, &Boots::new());
    assert_eq!(
        named.keys().collect::<Vec<_>>(),
        ["camera.service"],
        "a run of the net's or pi's was named as a failed unit"
    );
}

#[test]
fn a_run_systemd_run_started_that_nobody_holds_isnt_a_failed_unit() {
    // Each failure is matched to its run by the invocation id of that
    // one start, so a unit sharing a run's name, in the other manager
    // or started again with a description of its own, is still told.
    let runs = holders::Runs::from([
        ("a1".to_owned(), "spent-check1.service".to_owned()),
        ("b2".to_owned(), "relay-guard-2.service".to_owned()),
        (
            "c3".to_owned(),
            "y2ybts-race-timers-2044.service".to_owned(),
        ),
        ("e5".to_owned(), "y2ybts-first-red2-1236.service".to_owned()),
    ]);
    let failed = concat!(
        r#"{"USER_UNIT":"spent-check1.service","USER_INVOCATION_ID":"a1"}"#,
        "\n",
        r#"{"UNIT":"relay-guard-2.service","INVOCATION_ID":"b2"}"#,
        "\n",
        r#"{"UNIT":"spent-check1.service","INVOCATION_ID":"d4"}"#,
        "\n",
        r#"{"USER_UNIT":"y2ybts-race-timers-2044.service","USER_INVOCATION_ID":"c3"}"#,
        "\n",
        r#"{"USER_UNIT":"y2ybts-first-red2-1236.service","USER_INVOCATION_ID":"e5"}"#,
        "\n",
        // Red by name, but no run of systemd-run's, so still told.
        r#"{"USER_UNIT":"red-light.service","USER_INVOCATION_ID":"f6"}"#,
        "\n",
        r#"{"USER_UNIT":"camera.service"}"#,
    );
    // Its session holds a run by its name, and the journal was asked of
    // none, so none is taken for a one-off.
    let held = |unit: &str| {
        if unit.starts_with("y2ybts-") {
            HeldBy::ItsName
        } else {
            HeldBy::Nobody
        }
    };
    let read = failed_units(
        failed,
        &runs,
        &holders::Standing::default(),
        &held,
        &Boots::new(),
    );
    assert_eq!(
        read.left.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "relay-guard-*.service",
            "spent-check1.service",
            "y2ybts-first-red2-*.service"
        ],
        "the runs left out weren't kept by the names they would have been filed under"
    );
    assert_eq!(
        read.named.into_iter().collect::<Vec<_>>(),
        [
            ("camera.service".to_owned(), 1),
            ("red-light.service".to_owned(), 1),
            ("spent-check1.service".to_owned(), 1),
            ("y2ybts-race-timers-*.service".to_owned(), 1),
        ],
        "a run nobody holds, or a red run, was named, or a unit that isn't that run, or \
         a run its session holds, was lost"
    );
}

#[test]
fn a_kill_inside_a_cgroups_limit_isnt_machine_wide() {
    let kernel = "1.0 laptop kernel: oom-kill:constraint=CONSTRAINT_NONE,task=pi\n\
                  2.0 laptop kernel: oom-kill:constraint=CONSTRAINT_MEMCG,task=cc\n\
                  3.0 laptop kernel: oom-kill:constraint=CONSTRAINT_MEMCG,task=ld\n";
    assert_eq!(
        oom_kills(kernel),
        (1, 2),
        "a kill wasn't told machine-wide or in a cgroup"
    );
}

#[test]
fn pressure_is_the_mean_of_the_days_records() {
    let record = |ended: i64, cpu: f64| {
        format!(
            r#"{{"ended":{ended},"stalls":{{"app":{{"cpu_some":{cpu},"cpu_full":0,
            "memory_some":0,"memory_full":0.5,"io_some":0,"io_full":0}}}}}}"#
        )
        .replace('\n', "")
    };
    let lines = [
        record(5, 9.0),
        record(15, 1.0),
        record(25, 3.0),
        record(40, 7.0),
    ]
    .join("\n");
    let read = pressure(&lines, 10, 30);
    assert_eq!(
        read.get("pressure.cpu.app"),
        Some(&2.0),
        "records outside the day were counted: {read:?}"
    );
    assert_eq!(
        read.get("pressure.memory.app"),
        Some(&0.5),
        "memory stalls weren't read beside CPU's: {read:?}"
    );
}

#[test]
fn the_median_of_an_even_count_is_between_its_middle_two() {
    assert_eq!(
        median(&[4.0, 1.0, 3.0, 2.0]),
        Some(2.5),
        "the median was wrong"
    );
    assert_eq!(median(&[]), None, "no values had a median");
}
