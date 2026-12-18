//! A build that would run on a machine that holds sessions
//! (`src/changed/sessions.rs`): it runs there only while the machine's
//! load over the last minute is under half its processors, and
//! otherwise builds nothing and says where it goes.
//!
//! A machine that holds sessions turned its changed-checks runs away
//! and still built whatever `--here` asked of it, beside the sessions,
//! at any load: two VM tests asked so were built on one seating 61
//! sessions.

use super::{NEARBY_SSH, STORE, executable, journalled, stand_ins, there_command};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

/// What the machine's file tells a build it doesn't make.
const SAYS: &str = "push the head and lay it by the run road";

/// What nix is given for the build every case asks.
const BUILT: &str =
    "build --no-link --max-silent-time 3600 -L --keep-going github:o/r/abc#checks.x.a\n";

/// What `there` is told to read in the place of the kernel's two files:
/// `load` as the last minute's, and `online` as the processors online,
/// each written under `folder`.
fn standing(folder: &Path, load: &str, online: &str) -> [(&'static str, PathBuf); 2] {
    let loadavg = folder.join("loadavg");
    fs::write(&loadavg, format!("{load} 2.10 1.90 3/1234 99\n")).unwrap();
    let processors = folder.join("processors-online");
    fs::write(&processors, format!("{online}\n")).unwrap();
    [
        ("NIX_OFFLOAD_LOADAVG", loadavg),
        ("NIX_OFFLOAD_PROCESSORS_ONLINE", processors),
    ]
}

/// A machine no builder is lent, under `folder`, whose `files` its
/// config folder holds, each with its text.
fn machine(folder: &Path, files: &[(&str, &str)]) -> PathBuf {
    let offload = folder.join("offload");
    fs::create_dir(&offload).unwrap();
    stand_ins(folder, 255);
    let config = folder.join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    for (name, text) in files {
        fs::write(config.join(name), text).unwrap();
    }
    offload
}

/// The one build asked of the machine under `folder`, with `extra`
/// words, at a `load` on the processors `online`.
fn asked(folder: &Path, extra: &[&str], load: &str, online: &str) -> Output {
    there_command(folder, &folder.join("offload"), folder)
        .args(["-L", "github:o/r/abc", "checks.x.a", "--keep-going"])
        .args(extra)
        .envs(standing(folder, load, online))
        .output()
        .unwrap()
}

/// What a build not made says of a machine at `load` on `processors`,
/// ending on `way`.
fn full(load: &str, processors: u32, way: &str) -> String {
    format!(
        "nix-offload: this machine holds sessions and its load, {load}, is at or over half its \
         {processors} processors, so --here builds nothing on it now: {way}\n"
    )
}

#[test]
fn a_build_asked_here_beside_sessions_runs_only_under_half_the_processors_load() {
    let folder = tempfile::tempdir().unwrap();
    let says = serde_json::json!({ "says": SAYS }).to_string();
    machine(folder.path(), &[("holds-sessions", &says)]);
    let given = folder.path().join("nix-was-given");

    // At half its processors, and far over.
    for (load, said_as) in [("4.00", "4.00"), ("31.5", "31.50")] {
        let ran = asked(folder.path(), &["--here"], load, "0-7");
        assert_eq!(ran.status.code(), Some(75), "at {load}: {ran:?}");
        assert!(
            !given.exists(),
            "at a load of {load} on 8 processors, it was built beside the sessions"
        );
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            said.contains(&full(said_as, 8, SAYS)),
            "at {load}, the build wasn't told the machine, its load and where it goes: {ran:?}"
        );
        // Neither that it was built, nor that `--here` would build it.
        for untrue in ["so this builds here", "give --here", "so nothing was built"] {
            assert!(
                !said.contains(untrue),
                "at {load}, the build was told «{untrue}», which isn't so: {ran:?}"
            );
        }
        let journal = journalled(folder.path());
        assert!(
            journal["on"].is_null() && journal["status"] == 75,
            "a build not made was journalled as {journal}"
        );
    }

    // Under half, it builds, and says the load it read.
    let ran = asked(folder.path(), &["--here"], "3.99", "0-7");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "nix-offload: no builder is lent, and this machine holds sessions and its load, \
             3.99, is under half its 8 processors, so this builds here\n"
        ),
        "a build made beside sessions didn't say the load that let it: {ran:?}"
    );
    assert_eq!(
        fs::read_to_string(&given).unwrap(),
        BUILT,
        "under half its processors' load, the machine didn't build what --here asked"
    );
}

#[test]
fn a_machine_that_builds_for_itself_and_holds_sessions_is_held_to_its_load_unasked() {
    // Such a machine gives every build `--here` itself, so one typed
    // with no `--here` is as much a build beside the sessions. Its
    // file names nowhere, and its processors are said as two ranges.
    let folder = tempfile::tempdir().unwrap();
    machine(
        folder.path(),
        &[("builds-itself", ""), ("holds-sessions", "{}")],
    );
    let given = folder.path().join("nix-was-given");

    let ran = asked(folder.path(), &[], "4.00", "0-3,8-11");
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(!given.exists(), "it was built beside the sessions");
    let elsewhere = "push its commit and run it on a machine that holds none";
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(&full("4.00", 8, elsewhere)),
        "a machine that names nowhere gave the build no way to take: {ran:?}"
    );

    let ran = asked(folder.path(), &[], "0.50", "0-3,8-11");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert_eq!(
        fs::read_to_string(&given).unwrap(),
        BUILT,
        "under half its processors' load, the machine didn't build for itself"
    );
}

#[test]
fn a_load_that_cant_be_read_builds_nothing_beside_sessions_and_says_why() {
    let folder = tempfile::tempdir().unwrap();
    let says = serde_json::json!({ "says": SAYS }).to_string();
    machine(folder.path(), &[("holds-sessions", &says)]);
    let given = folder.path().join("nix-was-given");
    let unread = |ran: &Output, why: &str| {
        assert_eq!(ran.status.code(), Some(75), "{why}: {ran:?}");
        assert!(!given.exists(), "{why}: it was built at a load nobody read");
        let said = String::from_utf8_lossy(&ran.stderr);
        let told = said.lines().find(|line| {
            line.starts_with("nix-offload: this machine holds sessions and its load can't be read")
        });
        assert!(
            told.is_some_and(|line| line.contains(why)
                && line.ends_with(&format!("), so --here builds nothing on it now: {SAYS}"))),
            "a build not made wasn't told that the load couldn't be read, with «{why}», and \
             where it goes: {ran:?}"
        );
    };

    // A load that is no number, processors that are no count, and a
    // file that isn't there.
    unread(
        &asked(folder.path(), &["--here"], "busy", "0-7"),
        "loadavg opens with no load: `busy 2.10 1.90 3/1234 99`",
    );
    unread(
        &asked(folder.path(), &["--here"], "0.10", "none"),
        "processors-online counts no processors: `none`",
    );
    let gone = folder.path().join("no-such-file");
    let ran = there_command(folder.path(), &folder.path().join("offload"), folder.path())
        .args(["-L", "github:o/r/abc", "checks.x.a", "--here"])
        .env("NIX_OFFLOAD_LOADAVG", &gone)
        .output()
        .unwrap();
    unread(&ran, &format!("{}: ", gone.display()));
}

#[test]
fn a_machine_that_holds_no_sessions_now_builds_here_at_any_load() {
    // One with no file, and one whose mark is laid: each builds what
    // `--here` asks as before, and says nothing of sessions.
    let unheld = |files: &[(&str, &str)]| {
        let folder = tempfile::tempdir().unwrap();
        machine(folder.path(), files);
        let ran = asked(folder.path(), &["--here"], "9999.00", "0-7");
        assert_eq!(ran.status.code(), Some(0), "{files:?}: {ran:?}");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            said.contains("nix-offload: no builder is lent, so this builds here\n"),
            "{files:?}: a machine that holds no sessions didn't say it builds here: {ran:?}"
        );
        assert!(
            !said.contains("holds sessions"),
            "{files:?}: a machine that holds none now spoke of sessions: {ran:?}"
        );
        assert_eq!(
            fs::read_to_string(folder.path().join("nix-was-given")).unwrap(),
            BUILT,
            "{files:?}: what --here asked wasn't built"
        );
    };
    unheld(&[]);
    let marks = tempfile::tempdir().unwrap();
    let mark = marks.path().join("holds-none");
    fs::write(&mark, "").unwrap();
    let freed = serde_json::json!({ "unless": [mark], "says": SAYS }).to_string();
    unheld(&[("holds-sessions", &freed)]);
}

#[test]
fn a_build_no_builder_can_take_is_held_to_the_load_beside_sessions_too() {
    // What only this machine can evaluate is built here when asked,
    // and nowhere else can take it: beside sessions it waits for the
    // load all the same, as a build to ask again, not one asked wrongly.
    let folder = tempfile::tempdir().unwrap();
    let bin = folder.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let nix =
        "#!/bin/sh\n[ \"$1\" = build ] || exit 1\necho \"$@\" > \"$(dirname \"$0\")/built\"\n";
    for (name, script) in [("ssh", NEARBY_SSH), ("nix", nix)] {
        executable(&bin.join(name), script);
    }
    // A flake whose lock names an input this machine alone holds, a
    // builder whose evaluation ends 65 on reading it, and the file
    // that says the machine holds sessions.
    let (copy, offload) = (folder.path().join("copy"), folder.path().join("offload"));
    let lock = r#"{"nodes": {"mint": {"locked": {"type": "path", "path": "/nix/store/x-mint"}}}}"#;
    let says = serde_json::json!({ "says": SAYS }).to_string();
    for (file, text) in [
        (copy.join("flake.nix"), "{ }"),
        (copy.join("flake.lock"), lock),
        (offload.join("store"), STORE),
        (bin.join("status"), "65"),
        (
            folder.path().join("nix-offload/holds-sessions"),
            says.as_str(),
        ),
    ] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let flake = format!("path:{}", copy.display());
    let here = |load: &str| {
        there_command(&bin, &offload, folder.path())
            .args(["-L", "--here", flake.as_str(), "packages.x.guide"])
            .env("NIX_OFFLOAD_MORE_DIR", folder.path().join("no-second"))
            .envs(standing(folder.path(), load, "0-7"))
            .output()
            .unwrap()
    };

    let ran = here("6.25");
    assert_eq!(ran.status.code(), Some(75), "{ran:?}");
    assert!(
        !bin.join("built").exists(),
        "what no builder can take was built beside the sessions at a load of 6.25 on 8"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(&full("6.25", 8, SAYS)),
        "a build no builder can take wasn't told the machine, its load and where it goes: \
         {ran:?}"
    );

    let ran = here("1.00");
    assert_eq!(ran.status.code(), Some(0), "{ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(
            "which this machine alone holds, and this machine holds sessions and its load, \
             1.00, is under half its 8 processors, so this builds here\n"
        ),
        "a build made beside sessions didn't say the load that let it: {ran:?}"
    );
    assert!(
        bin.join("built").exists(),
        "under half its processors' load, what --here asked wasn't built"
    );
}
