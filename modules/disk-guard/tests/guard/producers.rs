//! What a producer's news sets off: which are heard, which the survey
//! offers nothing, and what the guard keeps of one it rested.

use crate::daemon::{CALM, Home, echo_ran, heard_config, producer_heard, six_hourly, tick, wall};
use disk_guard::band::Band;
use disk_guard::clock::Tick;
use disk_guard::config::{Config, Source};
use disk_guard::keeps::{keep, unkeep};
use disk_guard::units::{Size, Span};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// How many times a producer whose command is `echo_ran(marker)` ran.
fn runs(marker: &Path) -> usize {
    fs::read_to_string(marker).map_or(0, |ran| ran.lines().count())
}

/// Why a command a keep on `kept` holds off is said not to have run.
fn held_by(kept: &Path) -> String {
    format!("held by the keep on {}", kept.display())
}

/// A configuration whose disk is nearly full, so each step's whole
/// survey runs what its band lets it.
fn nearly_full(home: &Home) -> Config {
    let mut config = home.config("100%", "100%");
    config.bands.nearly_full = Size::Percent(100.0);
    config
}

/// A tick `seconds` after `start`.
fn after(start: f64, seconds: f64) -> Tick {
    Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    }
}

/// A producer whose command leaves its folder's files alone, as thinning
/// a disk's snapshots does, runs whatever is kept there: held as any
/// command is, the Mac's, whose folder is the whole disk, was stopped by
/// every keep made on it, on the band it is wanted in. One beside it
/// that clears its folder is held, and says which keep holds it.
#[test]
fn a_producer_that_leaves_its_folders_files_runs_whatever_is_kept_there() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let (ran, thinned) = (home.root.join("ran"), home.root.join("thinned"));
    let mut config = heard_config(&home, &cache);
    let mut thin = config.sources["gc"].clone();
    if let Source::Producer {
        command,
        leaves_files,
        ..
    } = &mut thin
    {
        *command = echo_ran(&thinned);
        *leaves_files = true;
    }
    config.sources.insert("thin".to_owned(), thin);
    let start = wall().floor();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    assert_eq!((runs(&ran), runs(&thinned)), (1, 1), "both run at first");
    let kept = cache.join("inner");
    keep(&home.root.join("state"), &kept, "the only copies", start).unwrap();
    fs::write(&stamp, "a version").unwrap();
    guard.step(&after(start, 3700.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (
            (runs(&ran), runs(&thinned)),
            (
                memory["unrun_why"]["gc"].as_str(),
                &memory["unrun_why"]["thin"]
            ),
        ),
        ((1, 2), (Some(held_by(&kept).as_str()), &Value::Null)),
        "a keep inside their folder didn't hold the command that clears it, or held the \
         one that leaves its files alone: {memory}"
    );
}

/// A whole survey holds a command off for a keep inside its folder as a
/// producers' survey does, and says which keep: one run only from a
/// filling band is never heard by a producers' survey, so it was held
/// without a word anywhere. The keep let go, the next survey offers it,
/// it runs, and what was said goes.
#[test]
fn a_whole_survey_says_which_keep_holds_a_command_off() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let marker = home.root.join("ran");
    let mut config = nearly_full(&home);
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: echo_ran(&marker),
            path: cache.clone(),
            every: None,
            from: Some(Band::Filling),
            watch: Vec::new(),
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (
            runs(&marker),
            memory["unrun_why"]["gc"].as_str(),
            &memory["unrun"]["gc"]
        ),
        (0, Some(held_by(&kept).as_str()), &Value::Null),
        "a whole survey ran a command over a keep inside its folder, didn't say which keep \
         held it, or rested it: {memory}"
    );
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 61.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (runs(&marker), &memory["unrun_why"]["gc"]),
        (1, &Value::Null),
        "a command whose keep was let go didn't run at the next survey, or is still said \
         to be held: {memory}"
    );
}

/// podman's prunes are commands too, held by a keep inside its storage,
/// and say so under the names their offers go by, which the look that
/// forgets a dropped producer's rest leaves be at a step with no survey.
/// Two passes running with nothing to take rest the disk six hours, so
/// the third step surveys nothing, far enough on that its memory is
/// saved, and the survey that finds the keep let go comes after the
/// rest.
#[test]
fn podmans_prunes_say_which_keep_holds_them_off() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let storage = home.root.join("storage");
    fs::create_dir_all(storage.join("volumes/data")).unwrap();
    let storage = storage.canonicalize().unwrap();
    let marker = home.root.join("ran");
    let podman = home.root.join("podman");
    let script = format!("#!/bin/sh\necho \"$@\" >> {}\n", marker.display());
    fs::write(&podman, script).unwrap();
    fs::set_permissions(&podman, fs::Permissions::from_mode(0o755)).unwrap();
    let mut config = nearly_full(&home);
    config.sources.insert(
        "podman".to_owned(),
        Source::Podman {
            command: podman,
            path: storage.clone(),
        },
    );
    let state = home.root.join("state");
    let kept = storage.join("volumes/data");
    let start = wall().floor();
    keep(&state, &kept, "a database", start).unwrap();
    let mut guard = home.guard(config);
    let why = held_by(&kept);
    for seconds in [0.0, 61.0, 400.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (
                runs(&marker),
                memory["unrun_why"]["podman"].as_str(),
                memory["unrun_why"]["podman:unused"].as_str()
            ),
            (0, Some(why.as_str()), Some(why.as_str())),
            "{seconds} s on, podman pruned over a keep inside its storage, or a prune \
             didn't say which keep held it: {memory}"
        );
    }
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 61.0 + 21_601.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (
            runs(&marker),
            &memory["unrun_why"]["podman"],
            &memory["unrun_why"]["podman:unused"]
        ),
        (2, &Value::Null, &Value::Null),
        "podman's prunes didn't both run once the keep was let go, or are still said to \
         be held: {memory}"
    );
}

/// A keep on a producer's folder, or on a folder inside it, holds its
/// command off, since the command takes what it likes of the folder: the
/// keeps were held against the name its offer goes by, the folder and
/// the source's name after it, which lies in no folder, so the command
/// ran over what Joel kept.
#[test]
fn a_producer_isnt_run_over_a_keep_on_its_folder_or_inside_it() {
    for inside in [None, Some("inner")] {
        let home = Home::new();
        let cache = home.root.join("cache");
        fs::create_dir_all(cache.join("inner")).unwrap();
        let cache = cache.canonicalize().unwrap();
        let (mut guard, due) = producer_heard(&home, &cache);
        let marker = home.root.join("ran");
        let state = home.root.join("state");
        let kept = inside.map_or_else(|| cache.clone(), |inner| cache.join(inner));
        keep(&state, &kept, "the only copies", due.wall).unwrap();
        guard.step(&due, &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (
                runs(&marker),
                memory["unrun"]["gc"].as_f64(),
                memory["unrun_why"]["gc"].as_str()
            ),
            (1, Some(due.wall), Some(held_by(&kept).as_str())),
            "a producer ran over a keep on {}, or wasn't rested for it: {memory}",
            kept.display()
        );
        // The keep let go, it runs on what it heard once the hour is up.
        assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
        let later = Tick {
            wall: due.wall + 3600.0,
            monotonic: due.monotonic + 3600.0,
            ..tick()
        };
        guard.step(&later, &CALM).unwrap();
        let memory = home.memory();
        assert_eq!(
            (
                runs(&marker),
                &memory["unrun"]["gc"],
                &memory["unrun_why"]["gc"]
            ),
            (2, &Value::Null, &Value::Null),
            "a producer whose keep was let go didn't run an hour on, or stayed rested: {memory}"
        );
    }
}

/// Of two producers heard together, the one whose folder is gone rests
/// and the other runs: each is found among the offers by its own name.
#[test]
fn of_two_producers_heard_the_one_offered_nothing_rests_and_the_other_runs() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(&cache).unwrap();
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let (gone, swept) = (home.root.join("ran"), home.root.join("swept"));
    let mut config = heard_config(&home, &cache);
    let sweep = six_hourly(&home, &swept, vec![stamp.clone()]);
    let mut sweep = sweep.sources["gc"].clone();
    if let Source::Producer { command, .. } = &mut sweep {
        *command = echo_ran(&swept);
    }
    config.sources.insert("sweep".to_owned(), sweep);
    let start = wall().floor();
    let at = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    let mut guard = home.guard(config);
    guard.step(&at(0.0), &CALM).unwrap();
    assert_eq!((runs(&gone), runs(&swept)), (1, 1), "both run at first");
    fs::write(&stamp, "a version").unwrap();
    fs::remove_dir_all(&cache).unwrap();
    guard.step(&at(3700.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (
            (runs(&gone), runs(&swept)),
            (&memory["unrun"]["gc"], &memory["unrun"]["sweep"]),
            (&memory["unrun_why"]["gc"], &memory["unrun_why"]["sweep"]),
            memory["ran"]["sweep"].as_f64()
        ),
        (
            (1, 2),
            (&Value::from(start + 3700.0), &Value::Null),
            (&Value::from("its folder gone"), &Value::Null),
            Some(start + 3700.0)
        ),
        "of two producers heard, the one whose folder was gone and the one still there \
         weren't told apart: {memory}"
    );
}

/// A rest kept for a producer the configuration no longer names goes at
/// the next look: only a run ended one, so it stayed in the memory for
/// good, and a producer added again by that name rested unsaid.
#[test]
fn a_rest_kept_for_a_producer_no_longer_configured_is_forgotten() {
    let home = Home::new();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    drop(guard);
    let path = home.root.join("state/memory.json");
    let mut memory: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    memory["unrun"] = serde_json::json!({ "old": wall() });
    memory["unrun_why"] = serde_json::json!({ "old": "its folder gone" });
    fs::write(&path, memory.to_string()).unwrap();
    let mut guard = home.guard(home.config("0%", "0%"));
    guard.step(&tick(), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (&memory["unrun"]["old"], &memory["unrun_why"]["old"]),
        (&Value::Null, &Value::Null),
        "a rest for a producer no longer configured was kept: {memory}"
    );
}

/// Why a survey offered a producer nothing is read from its folder, each
/// cause told apart: the log's one line is what a person asking why a
/// cleanup hasn't run has to go on. A link to a kept folder is read
/// through, as the survey reads it, so it isn't said to be no folder.
#[test]
fn why_a_producer_was_offered_nothing_is_read_from_its_folder() {
    use disk_guard::keeps::{Keep, Keeps};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let kept = root.join("kept");
    let (on, inside) = (held_by(&kept), held_by(&root.join("holds/inner")));
    let (on, inside) = (on.as_str(), inside.as_str());
    fs::create_dir_all(kept.join("inner")).unwrap();
    fs::create_dir_all(root.join("holds/inner")).unwrap();
    fs::create_dir_all(root.join("plain")).unwrap();
    fs::write(root.join("file"), "").unwrap();
    std::os::unix::fs::symlink(&kept, root.join("link")).unwrap();
    let keep = || Keep {
        reason: "the only copies".to_owned(),
        at: 0.0,
        declared: false,
    };
    let keeps: Keeps = [(kept, keep()), (root.join("holds/inner"), keep())].into();
    for (folder, why) in [
        ("gone", "its folder gone"),
        ("file", "its path not a folder"),
        ("file/under", "its folder unreadable: "),
        ("kept", on),
        ("kept/inner", on),
        ("holds", inside),
        ("link", on),
        ("plain", "its disk unknown"),
    ] {
        let said = disk_guard::survey::unoffered(&root.join(folder), &keeps);
        let told = if why.ends_with(": ") {
            said.starts_with(why) && said.len() > why.len()
        } else {
            said == why
        };
        assert!(told, "{folder} was said to be offered nothing for {said:?}");
    }
}
