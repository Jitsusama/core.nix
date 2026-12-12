//! What a guard keeps only to spare a walk is kept without a write
//! where one can be spared: the last whole survey where it lasts until
//! the next boot (`src/surveyed.rs`), and the sizes surveys learned
//! once an hour and only where they changed (`src/sizes.rs`).

use crate::daemon::{CALM, Home, tick, wall};
use crate::discover::{dir, file};
use crate::survey::{config, now, offers_sized, real, src};
use crate::survey_spares::settle;
use disk_guard::band::Band;
use disk_guard::clock::Tick;
use disk_guard::config::Config;
use disk_guard::daemon::{Guard, Places};
use disk_guard::sizes::{FILE, KEEP_EVERY, Sizes};
use disk_guard::surveyed::{self, Surveyed};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// A survey that offered nothing, at `at`.
fn survey(at: f64) -> Surveyed {
    Surveyed {
        version: 1,
        at,
        offered: Vec::new(),
    }
}

#[test]
fn a_survey_kept_for_the_boot_takes_the_place_of_the_one_beside_the_memory() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = (
        dir(&home.path().join("run")),
        dir(&home.path().join("state")),
    );
    surveyed::save(None, &state, &survey(1.0)).unwrap();
    assert!(
        surveyed::path(&state).exists(),
        "with no folder for the boot the survey wasn't kept beside the memory"
    );
    surveyed::save(Some(&boot), &state, &survey(2.0)).unwrap();
    assert!(
        !surveyed::path(&state).exists(),
        "the survey an earlier guard kept beside the memory stayed on the disk"
    );
    assert_eq!(
        surveyed::load(Some(&boot), &state),
        Some(survey(2.0)),
        "the survey kept for the boot wasn't the one read"
    );
}

#[test]
fn a_plan_reads_the_survey_beside_the_memory_until_one_is_kept_for_the_boot() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = (home.path().join("run"), dir(&home.path().join("state")));
    surveyed::save(None, &state, &survey(1.0)).unwrap();
    assert_eq!(
        surveyed::load(Some(&boot), &state),
        Some(survey(1.0)),
        "a plan asked before the new guard's first survey found none"
    );
}

#[test]
fn of_a_survey_kept_for_the_boot_and_one_beside_the_memory_the_later_is_read() {
    for (for_boot, beside, later) in [(2.0, 1.0, 2.0), (2.0, 3.0, 3.0)] {
        let home = tempfile::tempdir().unwrap();
        let (boot, state) = (
            dir(&home.path().join("run")),
            dir(&home.path().join("state")),
        );
        surveyed::save(Some(&boot), &state, &survey(for_boot)).unwrap();
        // As a guard from before any was kept for the boot leaves one,
        // run again after a rollback.
        surveyed::save(None, &state, &survey(beside)).unwrap();
        assert_eq!(
            surveyed::load(Some(&boot), &state),
            Some(survey(later)),
            "of a survey kept for the boot at {for_boot} and one beside the memory at \
             {beside}, the earlier was read"
        );
    }
}

// Left as it stood, the survey a guard before this one kept beside the
// memory answered every plan for as long as the folder for the boot
// refused the write, whatever its age.
#[test]
fn a_survey_the_boots_folder_refuses_is_kept_beside_the_memory_and_said() {
    let home = tempfile::tempdir().unwrap();
    let state = dir(&home.path().join("state"));
    // A file where the folder would be: nothing can be written in it.
    file(&home.path().join("run"), "");
    let boot = home.path().join("run/disk-guard");
    surveyed::save(None, &state, &survey(1.0)).unwrap();
    for at in [2.0, 3.0] {
        let said = surveyed::save(Some(&boot), &state, &survey(at))
            .expect_err("a survey kept in a folder that can't be isn't said as refused")
            .to_string();
        assert!(
            said.starts_with(&format!("{}: ", boot.display()))
                && said.contains(&format!("; kept in {} instead", state.display())),
            "what is said names neither the folder that refused nor where it was kept: {said}"
        );
        assert_eq!(
            surveyed::load(Some(&boot), &state),
            Some(survey(at)),
            "a survey the folder for the boot refused isn't the one a plan reads"
        );
    }
}

// Where neither takes it, the one beside the memory stands: a plan is
// left with the last a guard could keep.
#[test]
fn a_survey_nothing_takes_leaves_the_one_beside_the_memory() {
    let home = tempfile::tempdir().unwrap();
    let state = dir(&home.path().join("state"));
    file(&home.path().join("run"), "");
    let boot = home.path().join("run/disk-guard");
    surveyed::save(None, &state, &survey(1.0)).unwrap();
    // A file where its next copy is written: that write fails too.
    fs::remove_dir(state.join(".writing")).unwrap();
    file(&state.join(".writing"), "");
    let said = surveyed::save(Some(&boot), &state, &survey(2.0))
        .expect_err("a survey nothing took isn't said as refused")
        .to_string();
    assert!(
        said.starts_with(&format!("{}: ", boot.display()))
            && said.contains(&format!("; nor in {}: ", state.display())),
        "what is said doesn't name both folders that refused: {said}"
    );
    assert_eq!(
        surveyed::load(Some(&boot), &state),
        Some(survey(1.0)),
        "the survey beside the memory went though none took its place"
    );
}

// What refuses on a machine is a folder full part way through a write,
// the survey it took before still there to read. That one goes and
// the write is made once more, whatever the clock says of the two,
// and nothing part-written stays to hold the room the folder lacks:
// here the second write finds room, as in a folder with room for one.
#[test]
fn a_survey_a_full_folder_refuses_is_kept_there_once_the_one_before_goes_and_no_part_stays() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = (
        dir(&home.path().join("run")),
        dir(&home.path().join("state")),
    );
    surveyed::save(Some(&boot), &state, &survey(2.0)).unwrap();
    // The file a write begins in leads to the device that is always full.
    let part = format!("{}.{}.new", surveyed::FILE, std::process::id());
    std::os::unix::fs::symlink("/dev/full", boot.join(".writing").join(part)).unwrap();
    // Its clock set back since, so the one refused is the earlier.
    let kept = surveyed::save(Some(&boot), &state, &survey(1.0));
    assert!(kept.is_ok(), "with room once the one before went: {kept:?}");
    assert_eq!(
        surveyed::load(Some(&boot), &state),
        Some(survey(1.0)),
        "the survey the folder took before answers a plan after one it refused"
    );
    assert!(
        !surveyed::path(&state).exists(),
        "a survey the folder for the boot took went to the disk too"
    );
    assert_eq!(
        fs::read_dir(boot.join(".writing")).unwrap().count(),
        0,
        "the part-written survey stayed in the folder that had no room for it"
    );
}

// Kept for the boot, with the one before it beside the memory there
// to stay: a plan reads the one for the boot, and the guard says what
// it couldn't clear from the disk.
#[test]
fn a_survey_kept_for_the_boot_says_the_one_beside_the_memory_that_wont_go() {
    let home = tempfile::tempdir().unwrap();
    let (boot, state) = (
        dir(&home.path().join("run")),
        dir(&home.path().join("state")),
    );
    // A folder where the file would be: nothing removes it as a file.
    dir(&surveyed::path(&state));
    let said = surveyed::save(Some(&boot), &state, &survey(2.0))
        .expect_err("a survey left beside the memory isn't said")
        .to_string();
    let names = format!(
        "kept in {}, but the one before it in {} won't go: ",
        boot.display(),
        state.display()
    );
    assert!(
        said.starts_with(&names) && said.len() > names.len(),
        "what is said doesn't name where it was kept and what stayed, and end on why: {said}"
    );
    assert_eq!(
        surveyed::load(Some(&boot), &state),
        Some(survey(2.0)),
        "the survey kept for the boot isn't the one a plan reads"
    );
}

/// A guard of `home` that keeps what lasts a boot in its `run`.
fn booted(home: &Home, config: Config) -> Guard {
    let places = Places {
        boot: Some(home.root.join("run")),
        ..home.places()
    };
    Guard::new(crate::unpaced(config), &places).unwrap()
}

#[test]
fn a_guards_whole_survey_is_kept_for_the_boot_and_a_plan_reads_it() {
    let home = Home::new();
    home.cold_scratch("run-1");
    let mut daemon = booted(&home, home.config("0%", "100%"));
    daemon.step(&tick(), &CALM).unwrap();
    drop(daemon);
    assert!(
        home.root.join("run").join(surveyed::FILE).exists(),
        "the whole survey wasn't kept where it lasts the boot"
    );
    assert!(
        !home.root.join("state").join(surveyed::FILE).exists(),
        "the whole survey was written beside the memory too"
    );
    let mut planner = booted(&home, home.config("0%", "100%"));
    let (surveyed, _) = planner
        .preview(&tick(), Some(Band::Filling), None, false)
        .unwrap();
    assert!(
        surveyed.is_some(),
        "a plan surveyed for itself though the guard kept its survey"
    );
}

// A guard goes on where its folder for the boot refuses: the whole
// survey is kept beside its memory, and a plan reads it there.
#[test]
fn a_guard_whose_folder_for_the_boot_refuses_keeps_its_survey_beside_its_memory() {
    let home = Home::new();
    home.cold_scratch("run-1");
    // A file where the folder would be: nothing can be written in it.
    file(&home.root.join("run"), "");
    let mut daemon = booted(&home, home.config("0%", "100%"));
    daemon.step(&tick(), &CALM).unwrap();
    drop(daemon);
    assert!(
        home.root.join("state").join(surveyed::FILE).exists(),
        "a survey the folder for the boot refused wasn't kept beside the memory"
    );
    let mut planner = booted(&home, home.config("0%", "100%"));
    let (surveyed, _) = planner
        .preview(&tick(), Some(Band::Filling), None, false)
        .unwrap();
    assert!(
        surveyed.is_some(),
        "a plan surveyed for itself though the guard kept its survey"
    );
}

// No plan reads the machine's guard's survey, so it keeps none: kept,
// it was held in memory for the boot, or written to its disk at each
// whole survey, for nobody.
#[test]
fn the_machines_guard_keeps_no_survey() {
    let home = Home::new();
    home.cold_scratch("run-1");
    let mut config = home.config("0%", "100%");
    config.scope = disk_guard::config::Scope::System;
    let mut daemon = booted(&home, config);
    daemon.step(&tick(), &CALM).unwrap();
    drop(daemon);
    let journal = home.journal();
    let offered = journal.iter().filter(|line| line["event"] == "pass");
    let offered: Vec<_> = offered.map(|pass| pass["offered"].as_u64()).collect();
    assert_eq!(offered, [Some(1)], "the step made no whole survey to keep");
    for folder in ["run", "state"] {
        assert!(
            !home.root.join(folder).join(surveyed::FILE).exists(),
            "the machine's guard kept a survey in its {folder}, which nothing reads"
        );
    }
}

// Before it kept none, the machine's guard kept one beside its status
// for the boot, and before that beside its memory: left, the first
// held memory until the next boot and the second its disk for good.
#[test]
fn a_guard_that_keeps_no_survey_forgets_those_kept_before_and_nothing_else() {
    let home = Home::new();
    let (state, run) = (home.root.join("state"), home.root.join("run"));
    for folder in [&state, &run] {
        fs::create_dir_all(folder).unwrap();
        disk_guard::state::save(&surveyed::path(folder), &survey(1.0)).unwrap();
        fs::write(folder.join("status.json"), "{}").unwrap();
    }
    let none = home.root.join("never-made");
    surveyed::forget([state.as_path(), run.as_path(), none.as_path()]);
    for folder in [&state, &run] {
        assert!(
            !surveyed::path(folder).exists(),
            "the survey kept in {} wasn't forgotten",
            folder.display()
        );
        assert!(
            folder.join("status.json").exists(),
            "more than the survey went from {}",
            folder.display()
        );
    }
}

/// Waits until a file written now is stamped after `wall`. A file is
/// stamped from a clock that runs up to a tick behind the one `now`
/// reads, so one written right after a survey can be stamped before
/// the survey's own moment: in a build's sandbox on 11 December one
/// was, and its entry read as changed before the survey.
fn stamps_pass(wall: f64) {
    let probe = tempfile::NamedTempFile::new().unwrap();
    // Far more ticks than the stamps' clock runs behind by, on a
    // machine however loaded: a moment that isn't the real clock's,
    // which no stamp passes, fails the case where it would have hung
    // it. Counted on the clock that only runs forward, since the
    // wall's is the one in doubt.
    let began = test_pace::Timed::start();
    while began.within(std::time::Duration::from_secs(5)) {
        fs::write(probe.path(), "written").unwrap();
        let stamp = fs::metadata(probe.path()).unwrap().modified().unwrap();
        if stamp.duration_since(UNIX_EPOCH).unwrap().as_secs_f64() > wall {
            return;
        }
        std::thread::yield_now();
    }
    panic!("no file written since was stamped after {wall}: it isn't the real clock's");
}

/// A home holding two built checkouts and a config surveying them, with
/// the two targets and a folder for a guard's state.
fn built(home: &Path) -> (Config, [PathBuf; 2], PathBuf) {
    let (_, one, _) = src(&home.join("one"));
    let (_, two, _) = src(&home.join("two"));
    let config = config(&format!(
        r#""src": {{ "kind": "cargo", "roots": ["{}"] }}"#,
        home.display()
    ));
    (config, [one, two], dir(&home.join("state")))
}

/// Builds into `target` again, which moves its stamp.
fn rebuilt(target: &Path, name: &str) {
    file(&target.join("debug/deps").join(name), "rlib");
    settle();
}

#[test]
fn sizes_are_kept_once_an_hour_and_only_where_they_changed() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, [one, _], state) = built(&home);
    settle();
    let (_, mut sizes) = offers_sized(&config, now(), Sizes::default());
    assert!(
        sizes.keep(&state, 1000.0).unwrap(),
        "a guard's first sizes weren't kept"
    );
    let first = fs::read(state.join(FILE)).unwrap();
    rebuilt(&one, "libapp-1.rlib");
    let (_, mut sizes) = offers_sized(&config, now(), sizes);
    assert!(
        !sizes.keep(&state, 1000.0 + KEEP_EVERY - 1.0).unwrap(),
        "sizes were kept again within the hour"
    );
    assert_eq!(
        fs::read(state.join(FILE)).unwrap(),
        first,
        "the file was written though the sizes weren't due"
    );
    assert!(
        sizes.keep(&state, 1000.0 + KEEP_EVERY).unwrap(),
        "sizes that changed weren't kept once the hour was up"
    );
    let (_, read) = offers_sized(&config, now(), Sizes::load(&state));
    assert_eq!(
        read.walked, 0,
        "the file kept after the hour holds the sizes before the change"
    );
    let (_, mut sizes) = offers_sized(&config, now(), sizes);
    assert!(
        !sizes.keep(&state, 1000.0 + 9.0 * KEEP_EVERY).unwrap(),
        "sizes that hadn't changed were kept again"
    );
    // A clock set back by more than the hour is no hour to wait out:
    // read as time yet to pass, it held every keeping until the clock
    // passed the last again.
    rebuilt(&one, "libapp-2.rlib");
    let (_, mut sizes) = offers_sized(&config, now(), sizes);
    assert!(
        sizes.keep(&state, 1000.0 - 2.0 * KEEP_EVERY).unwrap(),
        "sizes that changed weren't kept by a clock set back two hours"
    );
}

#[test]
fn sizes_a_write_refused_stay_due() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, _, state) = built(&home);
    settle();
    let (_, mut sizes) = offers_sized(&config, now(), Sizes::default());
    // A file where the state's folder would be: nothing is written in it.
    let refusing = home.join("refusing");
    file(&refusing, "");
    assert!(
        sizes.keep(&refusing, 1000.0).is_err(),
        "sizes kept in a folder that can't be aren't said as refused"
    );
    assert!(
        sizes.keep(&state, 1000.0).unwrap(),
        "sizes a write refused wait out the hour as if they were kept"
    );
}

#[test]
fn sizes_read_and_found_unchanged_arent_written_again() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, _, state) = built(&home);
    settle();
    let (_, sizes) = offers_sized(&config, now(), Sizes::default());
    sizes.save(&state).unwrap();
    let (_, mut read) = offers_sized(&config, now(), Sizes::load(&state));
    assert!(
        !read.keep(&state, now()).unwrap(),
        "a guard started again wrote the sizes it had just read"
    );
}

#[test]
fn a_guard_counts_what_the_one_before_it_sized_and_never_kept() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, [one, two], state) = built(&home);
    settle();
    let first = now();
    let (_, sizes) = offers_sized(&config, first, Sizes::default());
    sizes.save(&state).unwrap();
    // Sized by the guard's next survey, which it stopped before keeping.
    stamps_pass(first);
    rebuilt(&one, "libapp-1.rlib");
    let last = now();
    let (_, sizes) = offers_sized(&config, last, sizes);
    drop(sizes);
    // Changed after that survey: walked again whatever was kept.
    stamps_pass(last);
    rebuilt(&two, "libapp-2.rlib");
    let mut read = Sizes::load(&state);
    read.after_a_guard_surveyed(last);
    let (_, mut read) = offers_sized(&config, now(), read);
    assert_eq!(
        read.unkept_walked(),
        Some(1),
        "what the guard before sized and hadn't kept wasn't counted as the one target"
    );
    assert_eq!(
        read.unkept_walked(),
        None,
        "the count was said a second time"
    );
}

#[test]
fn an_entry_the_kept_sizes_lack_that_changed_before_them_isnt_counted() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, [one, _], state) = built(&home);
    settle();
    let (_, sizes) = offers_sized(&config, now(), Sizes::default());
    sizes.save(&state).unwrap();
    // One entry's size never reached the file, as a path the file can't
    // hold doesn't: nothing says the guard before sized it and lost it.
    let kept = fs::read_to_string(state.join(FILE)).unwrap();
    let mut record: serde_json::Value = serde_json::from_str(&kept).unwrap();
    let sizes = record["sizes"].as_array_mut().unwrap();
    let before = sizes.len();
    sizes.retain(|size| !Path::new(size["path"].as_str().unwrap()).starts_with(&one));
    assert!(
        sizes.len() < before,
        "the record held no size of {one:?}: {kept}"
    );
    file(&state.join(FILE), &record.to_string());
    let mut read = Sizes::load(&state);
    read.after_a_guard_surveyed(now());
    let (_, mut read) = offers_sized(&config, now(), read);
    assert!(read.walked > 0, "the entry the record lacks wasn't walked");
    assert_eq!(
        read.unkept_walked(),
        Some(0),
        "an entry that last changed before the kept sizes' survey was counted as sized \
         after it and never kept"
    );
}

#[test]
fn sizes_that_dont_say_which_survey_they_are_of_count_nothing() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, [one, _], state) = built(&home);
    settle();
    let (_, sizes) = offers_sized(&config, now(), Sizes::default());
    sizes.save(&state).unwrap();
    // As a guard from before the survey was named kept it.
    let kept = fs::read_to_string(state.join(FILE)).unwrap();
    let mut record: serde_json::Value = serde_json::from_str(&kept).unwrap();
    assert!(
        record.as_object_mut().unwrap().remove("surveyed").is_some(),
        "the record names no survey: {kept}"
    );
    file(&state.join(FILE), &record.to_string());
    rebuilt(&one, "libapp-1.rlib");
    let mut read = Sizes::load(&state);
    read.after_a_guard_surveyed(now());
    let (_, mut read) = offers_sized(&config, now(), read);
    assert_eq!(
        read.unkept_walked(),
        None,
        "a count was said with nothing to count from"
    );
}

#[test]
fn a_guard_keeps_its_sizes_at_its_first_whole_survey_and_then_once_an_hour() {
    let home = Home::new();
    home.cold_scratch("run-1");
    settle();
    let kept = home.root.join("state").join(FILE);
    let mut daemon = home.guard(home.config("0%", "100%"));
    let begun = wall();
    // Each step in a boot of its own, which brings a whole survey
    // however soon after the last.
    let at = |seconds: f64| Tick {
        wall: begun + seconds,
        monotonic: 3600.0 + seconds,
        boot: format!("boot-{seconds}"),
        ..tick()
    };
    daemon.step(&at(0.0), &CALM).unwrap();
    let first = fs::read(&kept).expect("the first whole survey kept no sizes");
    let surveyed = |home: &Home| home.memory()["surveyed"][0].as_f64();
    for (seconds, again) in [(1800.0, false), (3700.0, true)] {
        home.cold_scratch(&format!("run-{seconds}"));
        settle();
        daemon.step(&at(seconds), &CALM).unwrap();
        assert!(
            surveyed(&home) >= Some(begun + seconds),
            "the step {seconds} s on made no whole survey, so it says nothing of the sizes"
        );
        assert_eq!(
            fs::read(&kept).unwrap() != first,
            again,
            "{seconds} s after the sizes were kept, a survey that sized a new entry {}",
            if again {
                "didn't keep them"
            } else {
                "kept them again"
            }
        );
    }
}

/// What each survey line of `home`'s journal says was sized again
/// that changed since the sizes were kept.
fn unkept(home: &Home) -> Vec<Option<u64>> {
    home.journal()
        .iter()
        .filter(|line| line["event"] == "survey")
        .map(|line| line["sized_unkept"].as_u64())
        .collect()
}

#[test]
fn a_guards_first_whole_survey_says_what_the_one_before_sized_and_never_kept() {
    let home = Home::new();
    home.cold_scratch("run-1");
    settle();
    let begun = wall();
    let at = |seconds: f64| Tick {
        wall: begun + seconds,
        monotonic: 3600.0 + seconds,
        boot: format!("boot-{seconds}"),
        ..tick()
    };
    let mut before = home.guard(home.config("0%", "100%"));
    before.step(&at(0.0), &CALM).unwrap();
    // Sized by its next survey, within the hour, so never kept.
    stamps_pass(begun);
    home.cold_scratch("run-2");
    settle();
    before.step(&at(1800.0), &CALM).unwrap();
    drop(before);
    let mut after = home.guard(home.config("0%", "100%"));
    // Each long enough after the last that the machine counts as awake.
    after.step(&at(2500.0), &CALM).unwrap();
    after.step(&at(3200.0), &CALM).unwrap();
    drop(after);
    // Kept at that first whole survey, nothing sized since: none.
    let mut third = home.guard(home.config("0%", "100%"));
    third.step(&at(3900.0), &CALM).unwrap();
    third.step(&at(4600.0), &CALM).unwrap();
    // Only the lines that say it: one that tells of a read says none.
    let said: Vec<u64> = unkept(&home).into_iter().flatten().collect();
    assert_eq!(
        said,
        [1, 0],
        "each later guard's first whole survey alone says what the one before it sized and \
         never kept, the one entry and then none: the first has no kept sizes to count from"
    );
}
