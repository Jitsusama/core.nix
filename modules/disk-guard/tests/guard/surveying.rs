//! What a guard learns from a pass after a survey: which disks' spent
//! builds were judged, and when upkeep comes again.

use crate::daemon::{
    CALM, Home, fake_system, held_tree, owned_trees, socket_dir, surveyed_before, tick, touch, wall,
};
use crate::steps::{DRAINED, fill, margin_and_free, on_shm, writes_a_share};
use disk_guard::clock::Tick;
use disk_guard::config::{Config, Source};
use disk_guard::daemon::{Guard, Places};
use disk_guard::pool::pool;
use disk_guard::state::Memory;
use disk_guard::units::{Size, Span};
use std::fs;
use std::path::{Path, PathBuf};

/// A tick `seconds` after `start`, in a boot an hour old then.
pub(crate) fn after(start: f64, seconds: f64) -> Tick {
    Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    }
}

/// Changes what `home`'s guard remembers, as a guard restarted with that
/// memory would find it.
fn remember(home: &Home, change: impl FnOnce(&mut Memory)) {
    let path = home.root.join("state/memory.json");
    let mut memory: Memory = disk_guard::state::load(&path).unwrap().unwrap();
    change(&mut memory);
    disk_guard::state::save(&path, &memory).unwrap();
}

/// Where the filesystem holding `path` is mounted, as the guard names it.
pub(crate) fn mount(path: &Path) -> PathBuf {
    let mut mount = fs::canonicalize(path).unwrap();
    let device = pool(&mount).unwrap();
    while let Some(above) = mount.parent() {
        if pool(above).unwrap() != device {
            break;
        }
        mount = above.to_owned();
    }
    mount
}

/// Two folders on filesystems of their own, a tmpfs and the build's disk,
/// the first on the one whose device sorts first, as the guard passes
/// them.
pub(crate) fn two_disks() -> (tempfile::TempDir, tempfile::TempDir) {
    let shm = tempfile::tempdir_in("/dev/shm").unwrap();
    let target = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let (on_shm, on_target) = (pool(shm.path()).unwrap(), pool(target.path()).unwrap());
    assert_ne!(
        on_shm, on_target,
        "the build's temp folder shares /dev/shm's filesystem, so there's no second disk"
    );
    if on_shm < on_target {
        (shm, target)
    } else {
        (target, shm)
    }
}

/// `config` with the disk scratch at `path` on it too.
fn with_scratch(mut config: Config, path: &Path) -> Config {
    fs::create_dir_all(path).unwrap();
    config.sources.insert(
        "scratch".to_owned(),
        Source::Scratch {
            path: path.to_owned(),
            healthy: None,
        },
    );
    config
}

#[test]
fn a_disk_resting_while_another_judged_what_was_spent_still_judges_its_own() {
    // What a boot or an unused snapshot spent may lie on any disk, and a
    // pass is offered only what lies on its own, so another disk's pass
    // judged none of it.
    let (first, second) = two_disks();
    let scratch = first.path().join("scratch");
    let home = Home::within(second);
    let built = held_tree(&home, 400);
    let start = wall();
    let memory = Memory {
        emptied: [(mount(&home.root), start + 100.0)].into(),
        ..Default::default()
    };
    disk_guard::state::save(&home.root.join("state/memory.json"), &memory).unwrap();
    let mut config = with_scratch(owned_trees(&home), &scratch);
    config.bands.filling = Size::Percent(100.0);
    config.bands.target = Size::Percent(100.0);
    {
        let mut first = home.guard(config.clone());
        first.step(&after(start, 0.0), &CALM).unwrap();
    }
    // A walk of an hour spaces the next three, so what was spent doesn't
    // end the emptied disk's rest, as it would once they're spaced.
    remember(&home, |memory| {
        memory.surveyed = Some((start, 3600.0));
        memory.spent_due = true;
    });
    let mut guard = home.guard(config.clone());
    guard.step(&after(start, 61.0), &CALM).unwrap();
    assert_eq!(
        home.memory()["spent_due"],
        true,
        "a pass on the other disk judged what was spent on a resting one"
    );
    drop(guard);
    // Its holder ended unseen, so only what was spent can take the build,
    // rather than a pass over a tree whose end the guard saw.
    remember(&home, |memory| {
        memory.surveyed = Some((start + 61.0, 3600.0));
        memory.owners = None;
    });
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    let mut again = home.guard(config);
    again.step(&after(start, 130.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "what was spent waited out the spacing once its disk's rest ended"
    );
}

// News waits out the hour from a run, to the second, and a run stamped
// ahead of now, by a clock set back since, doesn't hold it: the schedule
// reads such a run as just now, so news is the one way it runs again.
// Past the hour, what was said at the run, said again, is still no news.
#[test]
fn news_waits_the_hour_from_a_run_and_no_more_after_a_clock_set_back() {
    let home = Home::new();
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let watch = [stamp.clone()];
    let said = disk_guard::survey::said(&watch);
    fs::write(&stamp, "a version").unwrap();
    let ran = 1_000_000.0;
    let news = |then: u64, now: f64| disk_guard::survey::news(&watch, Some(ran), Some(then), now);
    assert!(!news(said, ran), "news ran in the step that ran it");
    assert!(!news(said, ran + 3599.0), "news ran within the hour");
    assert!(news(said, ran + 3600.0), "news waited past the hour");
    assert!(news(said, ran - 1.0), "a run a second ahead held news");
    assert!(news(said, ran - 86_400.0), "a run a day ahead held news");
    let said_at_run = disk_guard::survey::said(&watch);
    let late = ran + 3600.0;
    assert!(!news(said_at_run, late), "what the run saw read as news");
    fs::write(&stamp, "a version").unwrap();
    touch(&stamp, 1_000_000_000);
    assert!(!news(said_at_run, late), "the same rewritten read as news");
    // A file says its start, not only its length, as a stamp holding a
    // version of fixed width changes at the same length.
    fs::write(&stamp, "b version").unwrap();
    assert!(
        news(said_at_run, late),
        "a stamp rewritten at the same length read as nothing new"
    );
}

// A FIFO under a watched folder is never opened: one opened to read waits
// for a writer, and the guard's step with it. A writer opens one without
// waiting only while a reader holds it, so every try failing until the
// reading ends shows the reading never held it.
#[cfg(target_os = "linux")]
#[test]
fn a_fifo_under_a_watch_is_never_opened() {
    use rustix::fs::{Mode, OFlags};
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir(&cache).unwrap();
    let fifo = cache.join("pipe");
    rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, Mode::RUSR | Mode::WUSR).unwrap();
    let watch = [cache];
    let saying = std::thread::spawn(move || disk_guard::survey::said(&watch));
    while !saying.is_finished() {
        let writer = rustix::fs::open(&fifo, OFlags::WRONLY | OFlags::NONBLOCK, Mode::empty());
        assert!(writer.is_err(), "reading the watch opened a FIFO under it");
        std::thread::yield_now();
    }
    saying.join().unwrap();
}

#[test]
fn a_producers_pass_leaves_what_a_boot_spent_to_be_judged() {
    // A producer's news walks only its own sources, so its pass is
    // offered nothing a new boot spent.
    let home = Home::new();
    let built = held_tree(&home, 400);
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let mut config = owned_trees(&home);
    config.sources.insert(
        "gc".to_owned(),
        Source::Producer {
            command: vec!["/bin/sh".to_owned(), "-c".to_owned(), "true".to_owned()],
            path: home.root.clone(),
            every: Some(Span(std::time::Duration::from_hours(6))),
            from: None,
            watch: vec![stamp.clone()],
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    let start = wall();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    fs::write(&stamp, "a version").unwrap();
    // An hour on, since news within the hour of a run waits.
    let booted = Tick {
        boot: "another".into(),
        ..after(start, 3661.0)
    };
    guard.step(&booted, &DRAINED).unwrap();
    let journal = home.journal();
    let last = journal.iter().rfind(|line| line["event"] == "pass");
    assert_eq!(
        last.map(|line| &line["why"]),
        Some(&serde_json::json!("producers")),
        "the producer's news brought no pass of its own: {journal:?}"
    );
    assert!(built.exists(), "a drained machine spared upkeep");
    assert_eq!(
        home.memory()["spent_due"],
        true,
        "a producers' pass judged what a boot spent"
    );
}

#[test]
fn a_reach_that_met_its_band_first_leaves_what_a_boot_spent_to_be_judged() {
    // A reach stops once free space reaches its target, so what a new boot
    // spent past what it took is left to the upkeep it brings.
    let _held = writes_a_share();
    let home = on_shm();
    held_tree(&home, 400);
    let (margin, _) = margin_and_free(&home.root);
    let entry = home.root.join("scratch/run");
    fs::create_dir_all(&entry).unwrap();
    fill(&entry.join("out"), margin);
    let (_, free) = margin_and_free(&home.root);
    let filling = free - margin / 2;
    let mut config = with_scratch(owned_trees(&home), &home.root.join("scratch"));
    config.bands.filling = Size::Bytes(filling);
    config.bands.target = Size::Bytes(filling);
    let filler = home.root.join("filler");
    fill(&filler, margin);
    let start = wall();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    assert!(
        entry.exists(),
        "scratch written to just now went while filling"
    );
    // Back within the margin, so still filling, and short of the target by
    // less than the entry, once it's old.
    fs::remove_file(&filler).unwrap();
    touch(&entry.join("out"), 1_000_000_000);
    touch(&entry, 1_000_000_000);
    let booted = Tick {
        boot: "another".into(),
        ..after(start, 61.0)
    };
    guard.step(&booted, &CALM).unwrap();
    let journal = home.journal();
    let last = journal.iter().rfind(|line| line["event"] == "pass");
    assert_eq!(
        last.map(|line| &line["end"]),
        Some(&serde_json::json!("reached")),
        "the reach didn't meet its band: {journal:?}"
    );
    assert_eq!(
        home.memory()["spent_due"],
        true,
        "a reach that met its band judged what a boot spent"
    );
}

#[test]
fn upkeep_again_for_an_unheard_system_daemon_waits_out_the_spacing() {
    // The retry is a whole survey like any upkeep, and walks every source
    // ten minutes after the last: on 27 November each walked 15 GB.
    let home = Home::new();
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let start = wall();
    let mut guard = Guard::new(crate::unpaced(owned_trees(&home)), &places).unwrap();
    guard.step(&after(start, 0.0), &CALM).unwrap();
    assert!(built.exists(), "kept while nothing vouches for process 300");
    drop(guard);
    // Spaced twelve times its two minutes' walk, till 24 minutes on.
    remember(&home, |memory| memory.surveyed = Some((start + 1.0, 120.0)));
    let _heard = fake_system(&socket, false);
    let mut again = Guard::new(crate::unpaced(owned_trees(&home)), &places).unwrap();
    again.step(&after(start, 660.0), &CALM).unwrap();
    assert!(
        built.exists(),
        "upkeep for an unheard system daemon came again within the spacing"
    );
    again.step(&after(start, 1500.0), &CALM).unwrap();
    assert!(
        !built.exists(),
        "upkeep for an unheard system daemon never came again after the spacing"
    );
}

#[test]
fn a_retry_that_kept_unvouched_again_is_not_retried_after_a_disk_that_kept_nothing() {
    // Each disk's upkeep in the retry step is judged against the upkeep
    // before it, which went unheard, not against the disk before it's.
    let (first, second) = two_disks();
    let scratch = first.path().join("scratch");
    let home = Home::within(second);
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    home.hidden(300, 77);
    let sockets = socket_dir();
    let socket = sockets.path().join("system.socket");
    let places = Places {
        system: Some(socket.clone()),
        ..home.places()
    };
    let config = with_scratch(owned_trees(&home), &scratch);
    let start = wall();
    let mut guard = Guard::new(crate::unpaced(config), &places).unwrap();
    guard.step(&after(start, 0.0), &CALM).unwrap();
    guard.step(&after(start, 660.0), &CALM).unwrap();
    assert!(built.exists(), "kept while nothing vouches for process 300");
    // The build stays either way, so only what the guard remembers tells
    // a retry set again from one done.
    let memory = home.memory();
    assert_eq!(
        memory["upkeep_unheard"], false,
        "a retry that went unheard again was set again, as the disk before kept nothing"
    );
    let upkept = memory["upkept"].as_f64().unwrap();
    assert!(
        (upkept - (start + 660.0)).abs() < 1.0,
        "the retry that went unheard again wasn't counted done at its step: {upkept}"
    );
    let _heard = fake_system(&socket, false);
    guard.step(&after(start, 1320.0), &CALM).unwrap();
    assert!(
        built.exists(),
        "a retry that went unheard again was retried, as the disk before kept nothing"
    );
}

#[test]
fn a_guard_marks_every_disk_it_watches_when_it_starts_with_spent_builds_unjudged() {
    // Which disk held them isn't kept, so each judges its own again.
    let (first, second) = two_disks();
    let scratch = first.path().join("scratch");
    let home = Home::within(second);
    let built = held_tree(&home, 400);
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    surveyed_before(&home, wall(), 3600.0);
    remember(&home, |memory| memory.spent_due = true);
    let mut guard = home.guard(with_scratch(owned_trees(&home), &scratch));
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !built.exists(),
        "a restarted guard waited out the spacing with an owner's builds unjudged"
    );
    assert_eq!(
        home.memory()["spent_due"],
        false,
        "every disk's upkeep judged its own, yet the builds were still kept as due"
    );
}

#[test]
fn a_daemon_offers_scratch_as_found_until_a_forecast_s_pass_reaches_past_filling() {
    // A filling disk's pass takes no scratch under a week unwritten, so
    // its survey offers as found what it offered before: here its times
    // are set back, which only a reading shows. The pass a forecast of
    // nearly full sends takes it at a day, and its disk is still filling.
    let _held = writes_a_share();
    let home = on_shm();
    let (workspace, _, aged) = crate::survey_spares::quest_at_work(&home.root);
    let lab = aged(workspace.join("tmp/lab"), 2.0 * 86_400.0);
    let (margin, free) = margin_and_free(&home.root);
    let mut config = owned_trees(&home);
    (config.bands.filling, config.bands.target) = (Size::Percent(100.0), Size::Percent(100.0));
    config.bands.nearly_full = Size::Bytes(free - margin * 3);
    let start = wall();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    aged(lab.clone(), 10.0 * 86_400.0);
    let later = 7.0 * 3_600.0;
    guard.step(&after(start, later), &CALM).unwrap();
    assert!(
        lab.exists(),
        "a filling disk's second survey dated again what its pass can't take"
    );
    // Two hundredths of the disk in two seconds fill the next in moments.
    fill(&home.root.join("filler"), margin * 2);
    guard.step(&after(start, later + 2.0), &CALM).unwrap();
    let passes: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["event"] == "pass")
        .map(|line| (line["band"].clone(), line["offered"].clone()))
        .collect();
    let pass = |band: &str| (serde_json::json!(band), serde_json::json!(1));
    assert_eq!(
        passes,
        [pass("filling"), pass("filling"), pass("nearly-full")],
        "a filling disk's two passes and a forecast's were offered other than a quest's \
         scratch each"
    );
    assert!(
        !lab.exists(),
        "a forecast's pass was offered scratch as its disk's last survey found it"
    );
}

#[test]
fn a_clear_asked_for_dates_again_what_a_calm_disk_s_survey_offers_as_found() {
    // A clear takes at six hours unwritten, as a critically full disk
    // does, and what its disk's last survey found two days unwritten was
    // written since: offered as found, it was kept as written since.
    let home = Home::new();
    let (workspace, _, aged) = crate::survey_spares::quest_at_work(&home.root);
    let lab = aged(workspace.join("tmp/lab"), 2.0 * 86_400.0);
    let start = wall();
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&after(start, 0.0), &CALM).unwrap();
    aged(lab.clone(), 7.0 * 3_600.0);
    let asked = fs::canonicalize(&workspace).unwrap();
    disk_guard::clears::ask(&home.root.join("state"), &asked, 0.0).unwrap();
    guard.step(&after(start, 60.0), &CALM).unwrap();
    assert!(
        !lab.exists(),
        "a clear left scratch seven hours unwritten: {:?}",
        home.journal()
    );
}
