use crate::discover::dir;
use crate::survey::offers;
use disk_guard::activity::Process;
use disk_guard::clock::Awake;
use disk_guard::config::Config;
use disk_guard::nix_builds::{Build, candidate, find, orphaned};
use disk_guard::plan::Class;
use disk_guard::snapshots::{Boot, Snapshot};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const BOOT: Boot = Boot {
    wall: 1_000.0,
    ticks: 100.0,
};

fn build(kept: Option<f64>) -> Build {
    Build {
        snapshot: Snapshot {
            path: PathBuf::from("/nix/var/nix/builds/nix-42-7"),
            pid: 42,
            born: 3_000.0,
        },
        kept,
    }
}

fn running(pid: u32, exe: &str) -> Process {
    Process {
        pid,
        start_ticks: 100_000,
        exe: Some(PathBuf::from(exe)),
        cmdline: vec![OsString::from(exe)],
        readable: true,
        ..Default::default()
    }
}

#[test]
fn build_directories_are_found_and_kept_failures_told_apart() {
    let root = tempfile::tempdir().unwrap();
    for (name, mode) in [
        ("nix-25486-2662119134", 0o755),
        ("nix-387614-3268420062", 0o700),
        ("nix-1-x", 0o700),
        ("other", 0o700),
    ] {
        let path = root.path().join(name);
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    }
    let mut found = find(root.path());
    found.sort_by_key(|build| build.snapshot.pid);
    let summary: Vec<(u32, bool)> = found
        .iter()
        .map(|build| (build.snapshot.pid, build.kept.is_some()))
        .collect();
    assert_eq!(summary, [(25486, true), (387_614, false)]);
}

#[test]
fn a_build_any_nix_process_runs_is_held() {
    for exe in [
        "/run/current-system/sw/bin/nix-daemon",
        "/nix/store/abc-nix/bin/nix",
        "/nix/store/abc-nix/bin/nix-build",
    ] {
        assert!(
            !orphaned(&build(None), &[running(42, exe)], BOOT),
            "{exe} didn't hold it"
        );
    }
    let vim = [running(42, "/usr/bin/vim")];
    assert!(orphaned(&build(None), &vim, BOOT), "vim held it");
    assert!(orphaned(&build(None), &[], BOOT), "nothing running held it");
}

#[test]
fn an_abandoned_build_is_waste() {
    let made = candidate(&build(None), 7, &Awake::default(), 5_000.0);
    assert_eq!(made.class, Class::NixBuild);
    crate::assert_exactly(made.idle, 2_000.0);
    assert_eq!(made.size, 7);
}

#[test]
fn a_failure_kept_on_purpose_ages_as_scratch_from_when_it_was_kept() {
    let made = candidate(&build(Some(4_000.0)), 7, &Awake::default(), 5_000.0);
    assert_eq!(
        made.class,
        Class::Scratch {
            healthy: Some(7.0 * 86_400.0)
        }
    );
    crate::assert_exactly(made.idle, 1_000.0);
}

#[test]
fn a_number_handed_out_again_holds_no_build_folder() {
    // One machine's sixteen dead folders bore the numbers of a second's
    // forks, and three weeks on one of those numbers was a live process
    // of another name: a number alone is met again.
    let root = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(root.path()).unwrap();
    let builds = dir(&root.join("builds"));
    let lay = |name: &str| {
        let folder = dir(&builds.join(name));
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
        folder
    };
    let another = lay("nix-4301-1");
    let building = lay("nix-4302-1");
    let later = lay("nix-4303-1");
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "system", "boot": "{}", "sources": {{
             "builds": {{ "kind": "nix-builds", "path": "{}" }} }} }}"#,
        dir(&root.join("boot")).display(),
        builds.display()
    ))
    .unwrap();
    let runs = |pid: u32, exe: &str, start_ticks: u64| Process {
        pid,
        start_ticks,
        ..running(pid, exe)
    };
    // An hour after the folders appeared, in the survey's hundredths.
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let after = (since.as_secs() + 3_600) * 100;
    let daemon = "/nix/var/nix/profiles/default/bin/nix-daemon";
    let live = [
        runs(4301, "/usr/bin/vim", 0),
        runs(4302, daemon, 0),
        runs(4303, daemon, after),
    ];
    let mut offered: Vec<PathBuf> = offers(&config, &live, &|_| false)
        .into_iter()
        .map(|offer| offer.candidate.path)
        .collect();
    offered.sort();
    assert_eq!(
        offered,
        [another, later],
        "a folder stayed for a process that is none of Nix's or began after it, \
         or the one a live daemon builds in ({}) was offered",
        building.display()
    );
}
