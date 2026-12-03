//! A relative mark is in the account's runtime folder, which only the run
//! can know. A test binary of its own, since it sets `XDG_RUNTIME_DIR`, and
//! setting the environment while another thread reads it is unsound: no
//! other test runs in this process.

use std::path::PathBuf;

use serde_json::json;
use session_backup::config::Config;

#[test]
fn a_relative_mark_is_in_the_runtime_folder() {
    // SAFETY: this binary's one test, so no other thread reads the
    // environment while it changes.
    unsafe { std::env::set_var("XDG_RUNTIME_DIR", "/run/user/7") };
    let pace = Config::from_json(&json!({
        "sessions": "/nowhere/sessions",
        "ledger": "/nowhere/sent.jsonl",
        "folder": "a-folder",
        "machine": "a-machine",
        "recipients": ["age1someone"],
        "credentials": "/nowhere/login.json",
        "pace": { "bytesPerMinute": 6_000_000, "mark": "someone-at-the-machine" },
    }))
    .unwrap()
    .pace
    .unwrap();
    assert_eq!(
        pace.mark,
        Some(PathBuf::from("/run/user/7/someone-at-the-machine")),
        "a relative mark joins the runtime folder"
    );
}
