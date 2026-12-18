//! What the config check takes and refuses of the files a machine
//! names for a writers' hold by their locks (`writer_locks`): plain
//! absolute paths, as its marks are, since the guard looks each up as
//! root at every step.

use crate::config::with_account;
use disk_guard::config::Config;
use std::path::PathBuf;

/// A config that names `locks` as its writers' locks.
fn naming(locks: &str) -> String {
    let words = format!(r#""version": 1, "writer_locks": {locks}"#);
    with_account("{}").replacen(r#""version": 1"#, &words, 1)
}

#[test]
fn the_files_named_for_their_locks_are_plain_absolute_paths_or_refused_by_name() {
    let taken = Config::parse(&naming(r#"["/srv/runs", "/run/switch.lock"]"#)).expect("two taken");
    assert_eq!(
        taken.writer_locks,
        [PathBuf::from("/srv/runs"), "/run/switch.lock".into()],
        "as declared, and in that order"
    );
    let unsaid = Config::parse(&with_account("{}")).expect("a machine that names none");
    assert_eq!(unsaid.writer_locks, [PathBuf::new(); 0], "none unless said");
    for path in ["runs/in-hand", "/srv/../runs"] {
        let refused = Config::parse(&naming(&format!(r#"["/srv/runs", "{path}"]"#)))
            .expect_err("a path that isn't plain and absolute");
        let said = format!("{path} is not a plain absolute path");
        assert!(refused.contains(&said), "of {path}: {refused}");
    }
}
