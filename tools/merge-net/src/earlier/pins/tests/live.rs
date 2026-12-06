//! That the live ask, `Live::prefetched`, keeps its caches in merge-net's
//! state folder, named whole. Every other case hands the ask a folder of
//! its own choosing, so none would fail were the live one to name the
//! temporary folder again. It reads the process's environment and the
//! folder it runs in, which the tests beside it share, so it is asked in
//! a run of this test binary of its own, a stand-in for `timeout` first
//! on its path. That run's standard error is the ask's own, so it is
//! also where a leftover the ask's sweep can't remove is seen to be
//! said.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime};
use std::{env, fs};

use serde_json::json;

use super::super::{Asks, Live};
use super::{B, MYCELIUM};

/// What the run started here is told: where its stand-in leaves the name
/// of the cache it was given.
const SEEN: &str = "MERGE_NET_TEST_PIN_CACHE_SEEN";

/// What stands in for `timeout` and the `nix` it runs, as a child really
/// run: it fails unless the cache it's given is an empty folder and no
/// other is named, keeps a fetcher cache there as Nix does, leaves the
/// folder's name where `SEEN` says, and answers with the words it was
/// run with.
const TIMEOUT: &str = r#"#!/bin/sh
refused() { echo "error: run with $1" >&2; exit 1; }
[ -z "${NIX_CACHE_HOME+set}" ] || refused "NIX_CACHE_HOME set"
[ -d "$XDG_CACHE_HOME" ] || refused "no cache folder"
[ -z "$(ls -A "$XDG_CACHE_HOME")" ] || refused "a cache that held something"
mkdir "$XDG_CACHE_HOME/nix" && : > "$XDG_CACHE_HOME/nix/fetcher-cache-v4.sqlite" || exit 1
printf '%s' "$XDG_CACHE_HOME" > "$MERGE_NET_TEST_PIN_CACHE_SEEN"
printf '{"asked": "%s"}\n' "$*"
"#;

/// What the stand-in is asked, as the live ask words it.
fn words() -> String {
    format!("90 nix flake prefetch --json --option flake-registry  github:{MYCELIUM}/{B}")
}

// The state folder is named relative to the run's own, as a shell may
// name it and as it is with no home: handed on as it is, nix 2.35.6
// made the cache's `nix` folder and then failed, "error: not an
// absolute path", on 6 December. `NIX_CACHE_HOME` is set, as on a
// machine that names it, so the ask must drop it.
//
// A leftover of an hour past waits in the state folder, shut so it
// can't be removed: the ask says so on its standard error, the one
// place a copy of a pinned repo that stays is ever shown, and answers
// all the same. Run as root, whom a mode doesn't stop, the leftover
// goes and nothing is said of it, so that half holds nothing there.
#[test]
fn the_live_ask_keeps_its_cache_in_the_state_folder_named_whole() {
    let scratch = env::temp_dir().join(format!("merge-net-pin-live-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(scratch.join("bin")).unwrap();
    // As the run started in it reads its own folder's name.
    let scratch = fs::canonicalize(&scratch).unwrap();
    let stand_in = scratch.join("bin/timeout");
    fs::write(&stand_in, TIMEOUT).unwrap();
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).unwrap();
    let seen = scratch.join("seen");
    let leftover = scratch.join("state/pin-caches/merge-net-prefetch-1-0-1");
    fs::create_dir_all(&leftover).unwrap();
    fs::write(leftover.join("kept"), "").unwrap();
    let closed = |mode| fs::set_permissions(&leftover, fs::Permissions::from_mode(mode)).unwrap();
    closed(0o500);
    let ours = env::var_os("PATH").unwrap_or_default();
    let path = env::join_paths(
        [scratch.join("bin")]
            .into_iter()
            .chain(env::split_paths(&ours)),
    );
    let module = module_path!().split_once("::").map_or("", |(_, path)| path);
    let alone = format!("{module}::asked_live_alone");
    let run = || {
        // A removal that failed leaves the leftover new, so each run
        // meets it aged afresh.
        let hours = SystemTime::now() - Duration::from_hours(3);
        let aged = fs::File::open(&leftover).and_then(|folder| folder.set_modified(hours));
        aged.expect("the leftover couldn't be aged");
        let ran = Command::new(env::current_exe().unwrap())
            .args(["--exact", "--ignored", "--test-threads=1", "--nocapture"])
            .arg(&alone)
            .current_dir(&scratch)
            .env("MERGE_NET_STATE", "state")
            .env("NIX_CACHE_HOME", scratch.join("users"))
            .env("PATH", path.as_ref().unwrap())
            .env(SEEN, &seen)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&ran.stdout).into_owned();
        (
            ran.status.success() && said.contains("1 passed"),
            said + &String::from_utf8_lossy(&ran.stderr),
        )
    };
    // A test beside this one that starts a program as the stand-in is
    // written holds it open a moment, and it can't be run until then.
    let (passed, said) = (0..5)
        .map(|_| run())
        .find(|(_, said)| !said.contains("Text file busy"))
        .expect("the stand-in for timeout stayed busy");
    assert!(passed, "the live ask run alone didn't pass once: {said}");
    let cache = PathBuf::from(fs::read_to_string(&seen).unwrap_or_default());
    assert!(
        cache.is_absolute(),
        "Nix was handed a cache named from the folder it ran in, {}, which it refuses",
        cache.display()
    );
    assert_eq!(
        cache.parent(),
        Some(scratch.join("state/pin-caches").as_path()),
        "the live ask's cache, {}, wasn't made in the state folder MERGE_NET_STATE names",
        cache.display()
    );
    assert!(!cache.exists(), "the live ask's cache outlived it");
    let stayed = leftover.exists();
    closed(0o700);
    assert!(
        !stayed
            || said.contains(&format!(
                "merge-net: a fetcher cache an ask left at {} over an hour ago couldn't be \
                 removed",
                leftover.display()
            )),
        "a leftover the live ask's sweep couldn't remove wasn't said on its standard error: \
         {said}"
    );
    fs::remove_dir_all(&scratch).unwrap();
}

#[test]
#[ignore = "it reads the environment and folder of a run of its own, which the case above starts"]
fn asked_live_alone() {
    // Run beside the others, as under `--include-ignored`, it has no
    // stand-in on its path and would ask Nix itself.
    if env::var_os(SEEN).is_none() {
        return;
    }
    assert_eq!(
        Live.prefetched(MYCELIUM, B, Duration::from_secs(90)),
        Ok(json!({"asked": words()})),
        "the live ask didn't give what a child run with an empty cache of its own said"
    );
}
