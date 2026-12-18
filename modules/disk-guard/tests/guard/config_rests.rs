//! What the config check takes and refuses of the files a machine
//! names for its counts to rest for (`account.rests_while_locked`):
//! plain absolute paths, since a count looks each up as root every
//! second it reads.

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
