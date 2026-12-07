//! What a producer's news sets off: which are heard, which the survey
//! offers nothing, and what the guard keeps of one it rested.

use crate::daemon::{
    CALM, Home, echo_ran, heard_config, nearly_full, producer_heard, six_hourly, tick, wall,
};
use crate::surveying::after;
use disk_guard::band::Band;
use disk_guard::clock::Tick;
use disk_guard::config::Source;
use disk_guard::keeps::{keep, unkeep};
use disk_guard::units::Span;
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

/// What the status says of a command a keep held and none holds now.
const NO_KEEP_NOW: &str = "no keep holds it now; it waits for its next survey";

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

/// A producer run only from a nearly full band, on `path`, whose
/// command notes its run in `marker`: one no producers' survey hears.
fn band_run(marker: &Path, path: &Path, leaves_files: bool) -> Source {
    Source::Producer {
        command: echo_ran(marker),
        path: path.to_owned(),
        every: None,
        from: Some(Band::NearlyFull),
        watch: Vec::new(),
        leaves_files,
        timeout: Span(std::time::Duration::from_secs(10)),
    }
}

/// A whole survey holds a command off for a keep inside its folder as a
/// producers' survey does, and says which keep: one run only from a
/// band is never heard by a producers' survey, so it was held without a
/// word anywhere. One whose folder is named through a link is held too,
/// a keep's folder never being named so. Two that leave their folders'
/// files alone run, a keep inside the one's folder and around the
/// other's: a Mac's snapshot thinning, on the whole disk from a nearly
/// full band, is the first. The keep let go, the next survey offers
/// those held, they run, and what was said goes: the one named through
/// a link too, which was offered and then failed at each pass, a pass
/// opening the folder its command runs on as it does one it deletes
/// from, where a link is refused. Rests count from when a pass really
/// ended, so the step after one leaves ten seconds for it.
#[test]
fn a_whole_survey_says_which_keep_holds_a_command_off() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner/deep")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let marker = |name: &str| home.root.join(name);
    let mut config = nearly_full(&home);
    for (name, path, leaves_files) in [
        ("gc", cache.clone(), false),
        ("linked", link, false),
        ("thin", cache.clone(), true),
        ("deep", cache.join("inner/deep"), true),
    ] {
        let source = band_run(&marker(name), &path, leaves_files);
        config.sources.insert(name.to_owned(), source);
    }
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let memory = home.memory();
    let why = held_by(&kept);
    let said = |name: &str| memory["unrun_why"][name].as_str().map(str::to_owned);
    assert_eq!(
        (
            ["gc", "linked", "thin", "deep"].map(|name| runs(&marker(name))),
            ["gc", "linked", "thin", "deep"].map(said),
            &memory["unrun"]["gc"]
        ),
        (
            [0, 0, 1, 1],
            [Some(why.clone()), Some(why), None, None],
            &Value::Null
        ),
        "a whole survey ran a command over a keep inside its folder, didn't say which keep \
         held it, rested it, or held one that leaves its folder's files alone: {memory}"
    );
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 70.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (
            ["gc", "linked"].map(|name| runs(&marker(name))),
            ["gc", "linked"].map(|name| &memory["unrun_why"][name])
        ),
        ([1, 1], [&Value::Null, &Value::Null]),
        "a command whose keep was let go didn't run at the next survey, or is still said \
         to be held: {memory}"
    );
}

/// A survey that offers a command drops what was said of it though no
/// pass runs it: one held on a nearly full disk, its keep let go, is
/// offered by a healthy disk's survey, which has no window for it, and
/// was otherwise said to be held by a keep long gone.
#[test]
fn a_survey_that_offers_a_command_drops_what_was_said_though_it_isnt_run() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let marker = home.root.join("ran");
    let with_gc = |mut config: disk_guard::config::Config| {
        let source = band_run(&marker, &cache, false);
        config.sources.insert("gc".to_owned(), source);
        config
    };
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(with_gc(nearly_full(&home)));
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        memory["unrun_why"]["gc"].as_str(),
        Some(held_by(&kept).as_str()),
        "a command held by a keep wasn't said to be: {memory}"
    );
    drop(guard);
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    let mut guard = home.guard(with_gc(home.config("0%", "0%")));
    guard.step(&after(start, 70.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (runs(&marker), &memory["unrun_why"]["gc"]),
        (0, &Value::Null),
        "a healthy disk ran a command of a nearly full one, or its survey's offer left \
         it said to be held: {memory}"
    );
}

/// A script standing in for podman under `home`, noting each prune it
/// is asked for in the file it answers with, and a nearly full
/// configuration whose podman source runs it over `storage`.
fn podman_noting(home: &Home, storage: &Path) -> (std::path::PathBuf, disk_guard::config::Config) {
    let marker = home.root.join("ran");
    let podman = home.root.join("podman");
    // Waited for, since run while another test's fork still holds it
    // open it fails as busy, and the wait's own run notes nothing.
    let noting = format!(
        "[ \"$1\" = --are-you-busy ] && exit 0\necho \"$@\" >> {}\n",
        marker.display()
    );
    crate::garbage::script(&podman, &noting);
    let mut config = nearly_full(home);
    config.sources.insert(
        "podman".to_owned(),
        Source::Podman {
            command: podman,
            path: storage.to_owned(),
        },
    );
    (marker, config)
}

/// podman's prunes take images and build cache, never a volume, so a
/// keep on a volume in its storage holds neither: a database's volume
/// is the likeliest keep there, and held by it the images grew without
/// end on the bands their pruning is wanted in.
#[test]
fn a_keep_on_a_podman_volume_holds_no_prune() {
    let home = Home::new();
    let storage = home.root.join("storage");
    fs::create_dir_all(storage.join("volumes/data")).unwrap();
    let storage = storage.canonicalize().unwrap();
    let (marker, config) = podman_noting(&home, &storage);
    let kept = storage.join("volumes/data");
    let start = wall().floor();
    keep(&home.root.join("state"), &kept, "a database", start).unwrap();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (runs(&marker), &memory["unrun_why"]),
        (2, &Value::Null),
        "a keep on a volume held podman's prunes, which take none: {memory}"
    );
}

/// podman's prunes are commands too, held by a keep on what they take
/// of its storage, and say so under the names their offers go by, which
/// the look that forgets a dropped producer's rest leaves be at a step
/// with no survey. Two passes running with nothing to take rest the
/// disk six hours, so the third step surveys nothing, far enough on
/// that its memory is saved, and the survey that finds the keep let go
/// comes after the rest. Rests count from when a pass really ended, so
/// each step after one leaves ten seconds for it.
#[test]
fn podmans_prunes_say_which_keep_holds_them_off() {
    let home = Home::new();
    let storage = home.root.join("storage");
    fs::create_dir_all(storage.join("overlay/layer")).unwrap();
    let storage = storage.canonicalize().unwrap();
    let (marker, config) = podman_noting(&home, &storage);
    let state = home.root.join("state");
    let kept = storage.join("overlay/layer");
    let start = wall().floor();
    keep(&state, &kept, "an image's layer", start).unwrap();
    let mut guard = home.guard(config);
    let why = held_by(&kept);
    for seconds in [0.0, 70.0, 400.0] {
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
    guard.step(&after(start, 70.0 + 21_610.0), &CALM).unwrap();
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

/// A keep on podman's storage, around it, or on what its prunes take
/// beside one on a volume holds both prunes, and names the keep that
/// holds them: the volume's is passed over, and what lies after it is
/// still found, `volumes-old` coming after `volumes/data` among the
/// keeps and lying in no volume.
#[test]
fn a_keep_on_around_or_beside_a_volume_in_podmans_storage_holds_both_prunes() {
    for (kept, also) in [
        ("outer/storage", None),
        ("outer", None),
        (
            "outer/storage/overlay/layer",
            Some("outer/storage/volumes/data"),
        ),
        (
            "outer/storage/volumes-old",
            Some("outer/storage/volumes/data"),
        ),
    ] {
        let home = Home::new();
        let root = home.root.canonicalize().unwrap();
        let storage = root.join("outer/storage");
        fs::create_dir_all(storage.join("overlay/layer")).unwrap();
        fs::create_dir_all(storage.join("volumes/data")).unwrap();
        fs::create_dir_all(storage.join("volumes-old")).unwrap();
        let (marker, config) = podman_noting(&home, &storage);
        let start = wall().floor();
        for kept in std::iter::once(kept).chain(also) {
            keep(&home.root.join("state"), &root.join(kept), "kept", start).unwrap();
        }
        let mut guard = home.guard(config);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        let memory = home.memory();
        let why = held_by(&root.join(kept));
        assert_eq!(
            (
                runs(&marker),
                memory["unrun_why"]["podman"].as_str(),
                memory["unrun_why"]["podman:unused"].as_str()
            ),
            (0, Some(why.as_str()), Some(why.as_str())),
            "podman pruned over a keep on {kept}, or didn't say that keep held it: {memory}"
        );
    }
}

/// A volume's keep frees podman's prunes alone, by what its offers are
/// and not by a name: a producer whose folder holds a `volumes` takes
/// what it likes there and is held by a keep in it, and a producer that
/// leaves its folder's files alone, named as podman's second prune is,
/// frees that prune from no keep. Named so, it ran `image prune --all`
/// over a kept layer. With a keep on podman's own volume and nowhere
/// else, both its prunes run whatever the producer is named.
#[test]
fn a_volumes_keep_frees_podmans_prunes_alone_and_no_name_frees_them() {
    for layer_kept in [true, false] {
        let home = Home::new();
        let root = home.root.canonicalize().unwrap();
        let (storage, cache) = (root.join("storage"), root.join("cache"));
        fs::create_dir_all(storage.join("overlay/layer")).unwrap();
        fs::create_dir_all(storage.join("volumes/data")).unwrap();
        fs::create_dir_all(cache.join("volumes/data")).unwrap();
        let (marker, mut config) = podman_noting(&home, &storage);
        let (cleared, thinned) = (root.join("cleared"), root.join("thinned"));
        let gc = band_run(&cleared, &cache, false);
        config.sources.insert("gc".to_owned(), gc);
        let thin = band_run(&thinned, &root, true);
        config.sources.insert("podman:unused".to_owned(), thin);
        let state = home.root.join("state");
        let start = wall().floor();
        let (layer, volume) = (storage.join("overlay/layer"), cache.join("volumes/data"));
        let kept = if layer_kept {
            vec![layer.clone(), volume.clone()]
        } else {
            vec![storage.join("volumes/data")]
        };
        for kept in &kept {
            keep(&state, kept, "kept", start).unwrap();
        }
        let mut guard = home.guard(config);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        let memory = home.memory();
        let why = |name: &str| memory["unrun_why"][name].as_str().map(str::to_owned);
        let (ran, said) = if layer_kept {
            ((0, 0, 1), (Some(held_by(&volume)), Some(held_by(&layer))))
        } else {
            ((2, 1, 1), (None, None))
        };
        assert_eq!(
            (
                (runs(&marker), runs(&cleared), runs(&thinned)),
                (why("gc"), why("podman"))
            ),
            (ran, said),
            "with keeps on {kept:?}, podman pruned over a kept layer for a producer's name, \
             a producer ran over a keep in its folder's volumes, or a keep on podman's \
             volume held a prune: {memory}"
        );
    }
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

/// A whole survey says what keeps each command from running as it finds
/// it, whatever the cause, and takes back what is so no longer: only an
/// offer dropped the words, so a command held by a keep, the keep let
/// go and its folder gone since, was said to be held by that keep for
/// good, and one never offered for its folder said nothing at all.
/// podman's prunes say so under the names their offers go by. The
/// folder back, the survey offers the command, it runs and the words
/// go. The scratch folder keeps the disk watched while the command's is
/// gone. Two passes with nothing to take rest the disk six hours, and
/// rests count from when a pass really ended, so each step after one
/// leaves ten seconds for it.
#[test]
fn a_whole_survey_says_what_now_keeps_a_command_from_running() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let (_, mut config) = podman_noting(&home, &home.root.join("no-storage"));
    let marker = home.root.join("gc-ran");
    let source = band_run(&marker, &cache, false);
    config.sources.insert("gc".to_owned(), source);
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let said = |memory: &Value| {
        ["gc", "podman", "podman:unused"]
            .map(|name| memory["unrun_why"][name].as_str().map(str::to_owned))
    };
    let gone = || Some("its folder gone".to_owned());
    let memory = home.memory();
    assert_eq!(
        said(&memory),
        [Some(held_by(&kept)), gone(), gone()],
        "a whole survey didn't say what kept each command from running: {memory}"
    );
    // The status tells a reason that isn't a keep's as the memory has it.
    assert_eq!(
        home.status()["wont_run"],
        memory["unrun_why"],
        "the status didn't tell each command's reason as the memory has it"
    );
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    fs::remove_dir_all(&cache).unwrap();
    guard.step(&after(start, 70.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (runs(&marker), said(&memory)),
        (0, [gone(), gone(), gone()]),
        "a command whose keep was let go and whose folder went is still said to be held \
         by the keep: {memory}"
    );
    fs::create_dir_all(&cache).unwrap();
    guard.step(&after(start, 70.0 + 21_610.0), &CALM).unwrap();
    let memory = home.memory();
    assert_eq!(
        (runs(&marker), said(&memory)),
        (1, [None, gone(), gone()]),
        "a command whose folder is back didn't run, or is still said not to: {memory}"
    );
}

/// A command several keeps hold says the first by name and how many
/// more, so letting one go isn't thought to free it; and a kept
/// folder's name is said with what would break a line of the log
/// escaped, since a person names it.
#[test]
fn a_command_several_keeps_hold_says_how_many_and_keeps_to_one_line() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("a\nb")).unwrap();
    fs::create_dir_all(cache.join("inner")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let mut config = nearly_full(&home);
    let source = band_run(&home.root.join("ran"), &cache, false);
    config.sources.insert("gc".to_owned(), source);
    let state = home.root.join("state");
    let start = wall().floor();
    for kept in ["a\nb", "inner"] {
        keep(&state, &cache.join(kept), "the only copies", start).unwrap();
    }
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let memory = home.memory();
    let both = format!("held by the keep on {}/a\\nb and 1 more", cache.display());
    assert_eq!(
        memory["unrun_why"]["gc"].as_str(),
        Some(both.as_str()),
        "a command two keeps hold didn't say so on one line: {memory}"
    );
    // With the first let go the other holds it still, and the status
    // names that one before any survey judges the command again.
    assert!(
        unkeep(&state, &cache.join("a\nb")).unwrap(),
        "the keep wasn't there"
    );
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        (
            home.status()["wont_run"]["gc"].as_str(),
            home.memory()["unrun_why"]["gc"].as_str()
        ),
        (
            Some(held_by(&cache.join("inner")).as_str()),
            Some(both.as_str())
        ),
        "the status didn't name the keep still holding, or a survey judged the command"
    );
    // Keeps that won't read say nothing of a keep let go.
    fs::write(state.join("keeps.json"), "not keeps").unwrap();
    guard.step(&after(start, 20.0), &CALM).unwrap();
    assert_eq!(
        home.status()["wont_run"]["gc"].as_str(),
        Some(both.as_str()),
        "with keeps that won't read the status didn't say what the memory has"
    );
}

/// The status judges a keep's hold again only when the keeps or the
/// memory's reasons change: it is made three times a step, and reading
/// the keeps and resolving their folders each time stalled every step
/// on a kept folder whose mount had stopped answering. So a command's
/// folder that comes to lie elsewhere, the keeps as they were, changes
/// nothing told. A command whose folder won't resolve is told as the
/// memory has it, since keeps name their folders resolved and one
/// unresolved would seem held by none.
#[test]
fn the_status_judges_a_keeps_hold_again_only_as_the_keeps_change() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    fs::create_dir_all(home.root.join("other")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let mut config = nearly_full(&home);
    let marker = home.root.join("ran");
    config
        .sources
        .insert("gc".to_owned(), band_run(&marker, &link, false));
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let held = held_by(&kept);
    let told = |home: &Home| home.status()["wont_run"]["gc"].as_str().map(str::to_owned);
    assert_eq!(
        told(&home),
        Some(held.clone()),
        "the status didn't say which keep holds the command"
    );
    // The link turned to a folder no keep is in, the keeps untouched.
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(home.root.join("other"), &link).unwrap();
    guard.step(&after(start, 5.0), &CALM).unwrap();
    assert_eq!(
        told(&home),
        Some(held.clone()),
        "the keeps were judged again though neither they nor the memory changed"
    );
    // The folder goes and the keep with it, as a person clears both.
    fs::remove_file(&link).unwrap();
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        told(&home),
        Some(held),
        "a command whose folder won't resolve was judged against the keeps"
    );
}

/// What holds a command off is told in the status for as long as it
/// holds: the log said it once, at the minute it was first held, and
/// the status nothing, so a person asking days on why a command never
/// ran had no word to read. A keep let go is read at the status's next
/// writing, the next step's, and not hours on at the survey that
/// offers the command again: the status went on naming a keep its own
/// holders said was gone, as if letting it go had done nothing. It
/// says instead that no keep holds the command and it waits for its
/// survey, and names the keep again once it is made again. A keep on a
/// volume, which holds neither prune, is never the one named. The first
/// steps come inside the minute's rest a pass that took nothing leaves,
/// so no survey judges the prunes between them however long a step
/// takes; the later ones leave five minutes for a pass.
#[test]
fn the_status_says_why_a_command_wont_run_for_as_long_as_it_wont() {
    let home = Home::new();
    let storage = home.root.join("storage");
    fs::create_dir_all(storage.join("overlay/layer")).unwrap();
    fs::create_dir_all(storage.join("volumes/data")).unwrap();
    let storage = storage.canonicalize().unwrap();
    let (marker, config) = podman_noting(&home, &storage);
    let state = home.root.join("state");
    let kept = storage.join("overlay/layer");
    let start = wall().floor();
    keep(&state, &kept, "an image's layer", start).unwrap();
    keep(&state, &storage.join("volumes/data"), "a database", start).unwrap();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let both = |why: &str| serde_json::json!({ "podman": why, "podman:unused": why });
    let held = both(&held_by(&kept));
    assert_eq!(
        home.status()["wont_run"],
        held,
        "the status didn't say which keep holds podman's prunes"
    );
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 10.0), &CALM).unwrap();
    assert_eq!(
        (&home.status()["wont_run"], &home.memory()["unrun_why"]),
        (&both(NO_KEEP_NOW), &held),
        "the status still named a keep let go, or a survey judged the prunes"
    );
    keep(&state, &kept, "an image's layer", start).unwrap();
    guard.step(&after(start, 20.0), &CALM).unwrap();
    assert_eq!(
        home.status()["wont_run"],
        held,
        "the status didn't name a keep made again"
    );
    guard.step(&after(start, 600.0), &CALM).unwrap();
    assert_eq!(
        home.status()["wont_run"],
        held,
        "the status stopped saying what holds podman's prunes while it held them"
    );
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 600.0 + 21_900.0), &CALM).unwrap();
    assert_eq!(
        (runs(&marker), &home.status()["wont_run"]),
        (2, &Value::Null),
        "the prunes didn't run with the keep let go, or the status still says they won't"
    );
}
