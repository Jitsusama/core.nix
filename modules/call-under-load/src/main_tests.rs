//! The command's own tests, kept beside it so `main.rs` reads as the
//! run's steps alone.

use super::*;

#[test]
fn the_hour_is_said_figure_by_figure_against_its_target() {
    let hour = json!({"measures": [
        {"measure": "call sent fps p10", "now": 29.8, "target": 30.0, "lower_is_better": false},
        {"measure": "launcher open ms p99", "now": null, "target": 50.0,
         "lower_is_better": true},
    ]});
    assert_eq!(
        said(&hour, 125),
        "measured 2 min ago\ncall sent fps p10: 29.8, at least 30\n\
         launcher open ms p99: unread, at most 50\n"
    );
}

#[test]
fn the_launcher_s_spans_are_said_with_whether_they_tell() {
    let mut opens: Vec<(f64, f64)> = [910.0, 930.0, 950.0].map(|at| (at, 30.0)).to_vec();
    opens.extend([1010.0, 1030.0, 1050.0, 1070.0].map(|at| (at, 46.0)));
    let hour = json!({"measures": [],
                      "run": {"launcher": launcher::beside(&opens, 1000, 1100)}});
    assert_eq!(
        said(&hour, 0),
        "measured 0 min ago\nlauncher during the test: 4 openings, median 46 ms, \
         slowest 46 ms; just before: 3 openings, median 30 ms, slowest 30 ms; worse\n",
        "the run's own spans are said under the figures"
    );
    let fine = json!({"before": {"opens": 3, "p50": 30.0, "p99": 30.0},
                      "during": {"opens": 3, "p50": 31.0, "p99": 31.0}, "worse": false});
    assert!(
        beside_said(&fine).is_some_and(|line| line.ends_with("; not worse\n")),
        "a call that didn't slow the openings says so: {:?}",
        beside_said(&fine)
    );
    let thin = json!(launcher::beside(&[(950.0, 30.0)], 1000, 1100));
    assert_eq!(
        beside_said(&thin).as_deref(),
        Some(
            "launcher during the test: 0 openings; just before: 1 opening, median 30 ms, \
             slowest 30 ms; can't tell under 3 openings a side\n"
        )
    );
    let unread = "journalctl ended with code 1: No journal files were found.";
    assert_eq!(
        beside_said(&json!({"unread": unread})).as_deref(),
        Some(
            "launcher during the test: unread, journalctl ended with code 1: \
             No journal files were found.\n"
        )
    );
    assert_eq!(
        beside_said(&Value::Null),
        None,
        "an older hour says nothing"
    );
}

#[test]
fn the_watch_finds_the_manager_it_runs_under() {
    assert_eq!(
        account(
            "0::/user.slice/user-1000.slice/user@1000.service/call-probes.slice/\
             call-under-load-watch.service\n"
        )
        .as_deref(),
        Some("/user.slice/user-1000.slice/user@1000.service")
    );
    assert_eq!(
        uid("/user.slice/user-1000.slice/user@1000.service"),
        Some(1000),
        "the account's runtime folder couldn't be found without XDG_RUNTIME_DIR"
    );
    assert_eq!(
        account("0::/system.slice/sshd.service\n"),
        None,
        "a system service took a slice no user's apps are in"
    );
}

#[test]
fn the_page_is_looked_for_in_the_package_s_share() {
    assert_eq!(
        page_beside(Path::new("/nix/store/x/bin/call-under-load")),
        Some(PathBuf::from(
            "/nix/store/x/share/call-under-load/page.html"
        ))
    );
}
