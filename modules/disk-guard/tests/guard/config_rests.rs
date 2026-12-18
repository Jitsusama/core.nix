//! What the config check takes and refuses of what a machine names
//! for its counts to rest for: the files (`account.rests_while_locked`),
//! plain absolute paths, since a count looks each up as root every
//! second it reads, and the share of a minute that work waits on its
//! disks (`account.rests_while_stalled`), over none and at most all.

use crate::config::with_account;
use disk_guard::config::Config;
use std::path::PathBuf;

/// A config whose account names `locks` to rest for.
fn naming(locks: &str) -> String {
    with_account(&format!(r#"{{"rests_while_locked": {locks}}}"#))
}

#[test]
fn the_files_a_count_rests_for_are_plain_absolute_paths_or_refused_by_name() {
    let taken = Config::parse(&naming(r#"["/srv/runs", "/run/switch.lock"]"#)).expect("two taken");
    assert_eq!(
        taken.account.rests_while_locked,
        [PathBuf::from("/srv/runs"), "/run/switch.lock".into()],
        "as declared, and in that order"
    );
    let unsaid = Config::parse(&with_account("{}")).expect("a machine that names none");
    assert_eq!(
        unsaid.account.rests_while_locked,
        Vec::<PathBuf>::new(),
        "none unless said"
    );
    for path in ["runs/in-hand", "/srv/../runs"] {
        let refused = Config::parse(&naming(&format!(r#"["/srv/runs", "{path}"]"#)))
            .expect_err("a path that isn't plain and absolute");
        let said = format!("{path} is not a plain absolute path");
        assert!(refused.contains(&said), "of {path}: {refused}");
    }
}

#[test]
fn the_share_a_count_rests_at_is_over_none_and_at_most_all_or_refused_by_name() {
    let stalled = |share: &str| with_account(&format!(r#"{{"rests_while_stalled": {share}}}"#));
    for (share, read) in [("5", 5.0), ("0.01", 0.01), ("100", 100.0)] {
        let taken = Config::parse(&stalled(share)).expect("a share of a minute");
        assert_eq!(
            taken.account.rests_while_stalled,
            Some(read),
            "{share} as declared"
        );
    }
    let unsaid = Config::parse(&with_account("{}")).expect("a machine that names none");
    assert_eq!(unsaid.account.rests_while_stalled, None, "none unless said");
    let nothing = Config::parse(&stalled("null")).expect("a machine that says none");
    assert_eq!(nothing.account.rests_while_stalled, None, "none as said");
    for share in ["0", "-5", "100.01"] {
        let refused = Config::parse(&stalled(share)).expect_err("no share of a minute");
        assert!(
            refused.contains("account.rests_while_stalled is not over 0 and at most 100"),
            "of {share}: {refused}"
        );
    }
}
