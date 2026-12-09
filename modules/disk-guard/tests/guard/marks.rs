//! The hourly marks walking a cargo root again only once it changed since
//! the last walk of it, the survey's or their own, or that walk is a day
//! old, and on a calm disk into a folder that changed only six hours
//! from its walk. On 27 November three hourly marking walks read about 12.7 GB
//! each, walking the roots the survey had just walked.

use crate::daemon::{CALM, Home, calls_heard, tick, walks, wall};
use crate::opens::watch;
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
use disk_guard::marks::WALK_AGAIN_AFTER;
use disk_guard::opens::Watch;
use disk_guard::sizes::SETTLED;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

/// A tick `seconds` on from now.
fn after(seconds: f64) -> Tick {
    Tick {
        wall: wall() + seconds,
        ..tick()
    }
}

/// A guard that has marked the build `deps` holds once, by a walk of its
/// root journaled as such, and its home.
struct Marked {
    home: Home,
    guard: Guard,
    deps: PathBuf,
}

/// A home holding one build under its cargo root, settled, so a walk of
/// the root keeps a stamp that can match the next.
fn settled_build() -> (Watch, Home, Guard, PathBuf) {
    let watch = watch();
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    // Past the time a stamp must settle for, so the walk keeps one.
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    let guard = home.guard(config);
    (watch, home, guard, deps)
}

/// A guard listening on a settled build, after the step that first marked
/// it.
fn marked() -> Marked {
    let (watch, home, mut guard, deps) = settled_build();
    guard.listen(Arc::new(watch));
    guard.step(&tick(), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "the first marks didn't walk the root once: {walked:?}"
    );
    Marked { home, guard, deps }
}

/// Whether the guard hears the profile and `deps` of the build `deps`
/// names, as its marks on them stand now.
fn hears_build(guard: &Guard, deps: &std::path::Path) -> bool {
    let hears = guard.hears();
    hears.contains(&deps.to_path_buf()) && hears.contains(&deps.parent().unwrap().to_path_buf())
}

#[test]
fn a_walk_stamped_with_no_number_is_left_out_of_what_is_saved() {
    // A root changed within the settling time is stamped NaN, which JSON
    // writes as null and won't read back, losing every walk saved with it.
    let mut marks = disk_guard::marks::Marks::default();
    let (kept, changing) = (PathBuf::from("/kept"), PathBuf::from("/changing"));
    let target = vec![PathBuf::from("/kept/target")];
    marks
        .targets
        .keep_paths((&kept, None), (1.0, 100.0), target.clone());
    marks
        .targets
        .keep_paths((&changing, None), (f64::NAN, 100.0), Vec::new());
    let saved = serde_json::to_string(&marks).unwrap();
    let loaded: disk_guard::marks::Marks = serde_json::from_str(&saved)
        .unwrap_or_else(|error| panic!("what was saved won't read back: {error}: {saved}"));
    assert_eq!(
        loaded.targets.fresh((&kept, None), 1.0, 160.0),
        Some(target.as_slice()),
        "the walk with a stamp wasn't kept: {saved}"
    );
}

#[test]
fn a_walk_with_a_path_that_is_not_text_is_left_out_of_what_is_saved() {
    // JSON refuses a path that isn't text, and refusing one loses every
    // walk saved with it.
    use std::os::unix::ffi::OsStrExt;
    let odd = |name: &[u8]| PathBuf::from(std::ffi::OsStr::from_bytes(name));
    let mut marks = disk_guard::marks::Marks::default();
    let kept = PathBuf::from("/kept");
    let target = vec![PathBuf::from("/kept/target")];
    marks
        .targets
        .keep_paths((&kept, None), (1.0, 100.0), target.clone());
    marks
        .targets
        .keep_paths((&odd(b"/odd\xff"), None), (1.0, 100.0), Vec::new());
    marks.targets.keep_paths(
        (&PathBuf::from("/holds"), None),
        (1.0, 100.0),
        vec![odd(b"/holds/odd\xff/target")],
    );
    let saved = serde_json::to_string(&marks)
        .unwrap_or_else(|error| panic!("the walks wouldn't save: {error}"));
    let loaded: disk_guard::marks::Marks = serde_json::from_str(&saved)
        .unwrap_or_else(|error| panic!("what was saved won't read back: {error}: {saved}"));
    assert_eq!(
        loaded.targets.fresh((&kept, None), 1.0, 160.0),
        Some(target.as_slice()),
        "the walk of text paths wasn't kept: {saved}"
    );
}

#[test]
fn a_guard_started_again_walks_every_root_when_the_marks_kept_will_not_read() {
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    {
        let mut guard = home.guard(config.clone());
        guard.listen(Arc::new(watch()));
        guard.step(&tick(), &CALM).unwrap();
    }
    fs::write(home.root.join("state").join(disk_guard::marks::FILE), "{").unwrap();
    let mut guard = home.guard(config);
    guard.listen(Arc::new(watch()));
    guard.step(&after(60.0), &CALM).unwrap();
    assert_eq!(
        walks(&home, "marks").len(),
        2,
        "a guard whose marks wouldn't read didn't walk again"
    );
    assert!(
        hears_build(&guard, &deps),
        "the walk again didn't mark the build: {:?}",
        guard.hears()
    );
}

#[test]
fn marks_nothing_changed_in_are_not_written_again() {
    // Their targets move at most hourly, and a save comes at every pass
    // and every five minutes.
    let home = Home::new();
    let (config, _) = home.replaced_build("0%");
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    let mut guard = home.guard(config);
    guard.listen(Arc::new(watch()));
    guard.step(&tick(), &CALM).unwrap();
    let state = home.root.join("state");
    assert!(
        state.join(disk_guard::marks::FILE).exists(),
        "the first save didn't keep the marks"
    );
    fs::remove_file(state.join(disk_guard::marks::FILE)).unwrap();
    fs::remove_file(state.join("memory.json")).unwrap();
    guard.step(&after(301.0), &CALM).unwrap();
    assert!(
        state.join("memory.json").exists(),
        "no save came five minutes on"
    );
    assert!(
        !state.join(disk_guard::marks::FILE).exists(),
        "marks nothing changed in were written again"
    );
}

#[test]
fn marks_a_walk_changed_are_written_again() {
    // Written only when they changed, they must be when they do, or a
    // guard started again walks again what this one found.
    let Marked {
        home, mut guard, ..
    } = marked();
    let kept = home.root.join("state").join(disk_guard::marks::FILE);
    assert!(kept.exists(), "the first save didn't keep the marks");
    fs::remove_file(&kept).unwrap();
    home.replaced_crate("other");
    // Settled, so the walk's targets are kept and the file is written for
    // them, not for the root dropped as too new to keep.
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    guard.step(&after(3601.0), &CALM).unwrap();
    assert_eq!(
        walks(&home, "marks").len(),
        2,
        "the changed root wasn't walked"
    );
    let written = fs::read_to_string(&kept).expect("marks a walk changed weren't written again");
    let other = home.root.join("src").join("other").join("target");
    assert!(
        written.contains(&*other.to_string_lossy()),
        "the changed walk's targets weren't written: {written}"
    );
}

#[test]
fn a_guard_started_again_marks_an_unchanged_root_without_a_walk() {
    // On 3 December each switch's restart walked every root again,
    // reading 7 GB to find the targets the last guard had.
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    {
        let mut guard = home.guard(config.clone());
        guard.listen(Arc::new(watch()));
        guard.step(&tick(), &CALM).unwrap();
    }
    assert_eq!(
        walks(&home, "marks").len(),
        1,
        "the first guard didn't walk"
    );
    let mut guard = home.guard(config);
    guard.listen(Arc::new(watch()));
    guard.step(&after(60.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "a guard started a minute on walked a root nothing changed in: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps),
        "the guard started again didn't mark the build the last one walked to: {:?}",
        guard.hears()
    );
}

#[test]
fn an_hour_on_an_unchanged_root_is_marked_again_without_a_walk() {
    let Marked {
        home,
        mut guard,
        deps,
    } = marked();
    // Cleaned and built again three levels below the root, where its stamp
    // doesn't read: only marking every target kept puts the mark back.
    fs::remove_dir_all(&deps).unwrap();
    home.replaced_crate("app");
    guard.step(&after(3601.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "an hour on, the marks walked a root nothing near its top changed in: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps),
        "the marks kept didn't mark again a build made anew: {:?}",
        guard.hears()
    );
}

#[test]
fn a_changed_root_is_walked_again_only_where_it_changed() {
    // On 30 November a root of about 1,600 work trees moved every hour,
    // as trees came and went, and each marks walk read about 8 GB.
    let Marked {
        home,
        mut guard,
        deps,
    } = marked();
    let other = home.replaced_crate("other");
    guard.step(&after(3601.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        2,
        "a root a checkout was made in wasn't walked at the next marks: {walked:?}"
    );
    assert_eq!(
        walked[1]["spared"], 1,
        "the marks went again into a checkout nothing changed in: {walked:?}"
    );
    assert!(
        hears_build(&guard, &other) && hears_build(&guard, &deps),
        "a build in the root went unmarked: {:?}",
        guard.hears()
    );
}

#[test]
fn a_target_made_in_a_changed_root_is_walked_and_marked_at_the_next_marks() {
    let Marked {
        home, mut guard, ..
    } = marked();
    let other = home.replaced_crate("other");
    guard.step(&after(3601.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        2,
        "a root a checkout was made in wasn't walked at the next marks: {walked:?}"
    );
    assert!(
        hears_build(&guard, &other),
        "the target made in the changed root went unmarked: {:?}",
        guard.hears()
    );
}

#[test]
fn a_call_stops_the_hourly_marks_walking_until_it_ends_but_never_a_guard_s_first() {
    // On 8 December two of the hourly marks walked 2 GB each inside calls
    // of Joel's. A guard's first still come, since it judges no build it
    // doesn't hear, and the hourly ones still mark again what the last
    // walk kept, which reads nothing.
    let watch = watch();
    let home = Home::new();
    let (mut config, deps) = home.replaced_build("0%");
    // Past the time a stamp must settle for, so the walk keeps one.
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    let runtimes = home.root.join("run-user");
    calls_heard(&runtimes, "on", 0);
    config.calls_heard = Some(runtimes.clone());
    let mut guard = home.guard(config);
    guard.listen(Arc::new(watch));
    guard.step(&tick(), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "a guard's first marks waited on a call: {walked:?}"
    );
    // A build made anew, which loses its mark, and a checkout made
    // beside it, which only a walk finds.
    fs::remove_dir_all(&deps).unwrap();
    home.replaced_crate("app");
    let other = home.replaced_crate("other");
    let later = |seconds: f64| Tick {
        monotonic: 3600.0 + seconds,
        ..after(seconds)
    };
    calls_heard(&runtimes, "on", 0);
    guard.step(&later(3601.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "the hourly marks walked while a call was on: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps) && !hears_build(&guard, &other),
        "the hourly marks in a call marked other than what the last walk kept: {:?}",
        guard.hears()
    );
    // Over once its account has said so for fifteen seconds.
    calls_heard(&runtimes, "off", 0);
    for seconds in [3606.0, 3611.0, 3616.0] {
        guard.step(&later(seconds), &CALM).unwrap();
    }
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "the marks walked before the call was over: {walked:?}"
    );
    guard.step(&later(3621.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        2,
        "the walk a call held didn't come at the step it ended, an hour early: {walked:?}"
    );
    assert!(
        hears_build(&guard, &other),
        "the target made during the call went unmarked: {:?}",
        guard.hears()
    );
}

#[test]
fn a_root_walked_a_day_ago_is_walked_again_though_unchanged() {
    let Marked {
        home,
        mut guard,
        deps,
    } = marked();
    guard.step(&after(WALK_AGAIN_AFTER + 1.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        2,
        "a root last walked a day before wasn't walked again: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps),
        "the build went unmarked after the walk: {:?}",
        guard.hears()
    );
}

#[test]
fn a_folder_spared_since_its_walk_is_walked_again_a_day_after_it() {
    // A walk that spared a folder reuses that folder's older walk, so it
    // is dated by it: dated as new, the root would stand fresh for
    // another day, and a target made deep in the folder wait about two.
    let Marked {
        home, mut guard, ..
    } = marked();
    home.replaced_crate("other");
    // Past the time a stamp must settle for, so the walk an hour in keeps
    // one for the new checkout that the walk a day on can match.
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    guard.step(&after(3601.0), &CALM).unwrap();
    guard.step(&after(WALK_AGAIN_AFTER + 1.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        3,
        "a folder whose walk was a day old wasn't walked again: {walked:?}"
    );
    assert_eq!(
        walked[2]["spared"], 1,
        "the walk a day on didn't spare the folder walked an hour in: {walked:?}"
    );
}

#[test]
fn a_survey_s_finished_walk_spares_the_next_marks_their_walk() {
    let (watch, home, mut guard, deps) = settled_build();
    // Not yet listening, so only the survey walks.
    guard.step(&tick(), &CALM).unwrap();
    guard.listen(Arc::new(watch));
    guard.step(&after(1.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert!(
        walked.is_empty(),
        "the marks walked a root the survey before had walked: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps),
        "the targets the survey found weren't marked: {:?}",
        guard.hears()
    );
}

#[test]
fn a_survey_s_walk_spares_the_next_marks_each_folder_it_walked() {
    // A survey kept only what the whole root held, so once the root
    // changed the marks went again into every folder the survey had just
    // walked, or spared one on what an older walk found there.
    let (watch, home, mut guard, deps) = settled_build();
    guard.step(&tick(), &CALM).unwrap();
    guard.listen(Arc::new(watch));
    let other = home.replaced_crate("other");
    guard.step(&after(1.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "a root a checkout was made in wasn't walked at the next marks: {walked:?}"
    );
    assert_eq!(
        walked[0]["spared"], 1,
        "the marks went again into a checkout the survey had just walked: {walked:?}"
    );
    assert!(
        hears_build(&guard, &other) && hears_build(&guard, &deps),
        "a build in the root went unmarked: {:?}",
        guard.hears()
    );
}

#[test]
fn a_survey_a_stop_cut_short_spares_the_marks_nothing() {
    let (watch, home, mut guard, deps) = settled_build();
    // The survey asks once before the source, and its walk once for each
    // folder it reads, so the third ask stops the walk after the root.
    let asked = std::rc::Rc::new(std::cell::Cell::new(0));
    let asks = std::rc::Rc::clone(&asked);
    guard.stop_when(Box::new(move || {
        asks.set(asks.get() + 1);
        asks.get() >= 3
    }));
    let stepped = guard.step(&tick(), &CALM);
    assert_eq!(
        stepped.map_err(|error| error.kind()).err(),
        Some(std::io::ErrorKind::Interrupted),
        "the stop didn't cut the survey short"
    );
    assert!(
        asked.get() >= 3,
        "the survey never walked into the root, asked {} times",
        asked.get()
    );
    guard.stop_when(Box::new(|| false));
    guard.listen(Arc::new(watch));
    guard.step(&after(1.0), &CALM).unwrap();
    let walked = walks(&home, "marks");
    assert_eq!(
        walked.len(),
        1,
        "the marks trusted a walk a stop cut short: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps),
        "the build went unmarked: {:?}",
        guard.hears()
    );
}

#[test]
fn a_folder_that_changed_is_walked_at_once_where_a_pass_could_take_what_it_holds_sooner() {
    use crate::survey_spares::{built, offered_under, offers_sparing, roots, settle};
    use disk_guard::marks::Marks;
    use std::collections::BTreeSet;
    // A disk a pass reaches past filling for takes a build two hours
    // unused, and a budget one a quarter of an hour unused in any band.
    let (_home, roots) = roots();
    let app = crate::discover::checkout(&roots, "app", ".");
    settle();
    let config = |budget: &str| {
        crate::survey::config(&format!(
            r#""cargo": {{ "kind": "cargo", "roots": ["{}"]{budget} }}"#,
            roots.display()
        ))
    };
    let at = crate::survey::now();
    let (mut reached, mut budgeted) = (Marks::default(), Marks::default());
    let none = BTreeSet::new();
    offers_sparing(&config(""), at, (&mut reached, &none, &none));
    offers_sparing(&config(""), at, (&mut budgeted, &none, &none));
    let target = built(&app.join("target"));
    settle();
    let here = disk_guard::pool::pool(&roots).unwrap();
    let (calm, other) = (BTreeSet::from([here]), BTreeSet::from([here + 1]));
    let (found, spared) = offers_sparing(&config(""), at + 1.0, (&mut reached, &none, &other));
    assert_eq!(
        (spared, offered_under(&found, &target)),
        (0, true),
        "a survey for a disk that isn't calm spared a folder that changed: {found:?}"
    );
    let held = config(r#", "budget": "1GiB""#);
    let (found, spared) = offers_sparing(&held, at + 1.0, (&mut budgeted, &none, &calm));
    assert_eq!(
        (spared, offered_under(&found, &target)),
        (0, true),
        "a calm disk's survey spared a changed folder of a source held to a budget: {found:?}"
    );
}

#[test]
fn a_folder_a_walk_could_not_list_all_of_never_waits_as_one_that_changed() {
    use crate::survey_spares::{builds_under, built, offered_under, offers_sparing, roots, settle};
    use disk_guard::marks::Marks;
    use std::collections::BTreeSet;
    use std::os::unix::fs::PermissionsExt;
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let (_home, roots) = roots();
    let app = crate::discover::checkout(&roots, "app", "crates/kinds/deep");
    let deep = app.join("crates/kinds/deep");
    let target = built(&deep.join("target"));
    let closed = |mode: u32| {
        fs::set_permissions(&deep, fs::Permissions::from_mode(mode)).unwrap();
    };
    closed(0o000);
    settle();
    let config = builds_under(&roots);
    let (mut marks, at) = (Marks::default(), crate::survey::now());
    let here = disk_guard::pool::pool(&roots).unwrap();
    let (calm, none) = (BTreeSet::from([here]), BTreeSet::new());
    let (first, _) = offers_sparing(&config, at, (&mut marks, &none, &calm));
    closed(0o755);
    assert!(
        !offered_under(&first, &app),
        "the walk read past a folder it couldn't list: {first:?}"
    );
    settle();
    let (again, spared) = offers_sparing(&config, at + 1.0, (&mut marks, &none, &calm));
    assert_eq!(
        (spared, offered_under(&again, &target)),
        (0, true),
        "a calm disk's survey kept waiting a folder its last walk couldn't list all of"
    );
}

/// A crate of the app checkout's in `home` with a target of its own,
/// settled, answering its `deps` folder: made since a walk, it moves the
/// checkout, as one at work does at every look.
fn crate_made_in_the_checkout(home: &Home) -> PathBuf {
    let tool = home.root.join("src/app/tool");
    let made = tool.join("target/debug/deps");
    fs::create_dir_all(&made).unwrap();
    fs::write(tool.join("Cargo.toml"), "[package]\nname = \"tool\"\n").unwrap();
    fs::write(
        tool.join("target/CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n# created by cargo\n",
    )
    .unwrap();
    fs::write(made.join("libtool-1111111111111111.rlib"), "x").unwrap();
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    made
}

#[test]
fn the_hourly_marks_walk_at_the_hour_a_changed_checkout_of_a_source_held_to_a_budget() {
    use disk_guard::config::Source;
    // A budget takes a build a quarter of an hour unused where the marks
    // heard it that long, and an hour unused where they didn't.
    let watch = watch();
    let home = Home::new();
    let (mut config, _) = home.replaced_build("0%");
    for source in config.sources.values_mut() {
        if let Source::Cargo { budget, .. } = source {
            *budget = Some(disk_guard::units::Size::Percent(100.0));
        }
    }
    std::thread::sleep(std::time::Duration::from_secs_f64(2.0 * SETTLED));
    let mut guard = home.guard(config);
    guard.listen(Arc::new(watch));
    guard.step(&tick(), &CALM).unwrap();
    let made = crate_made_in_the_checkout(&home);
    guard.step(&after(3601.0), &CALM).unwrap();
    assert!(
        hears_build(&guard, &made),
        "an hour on, a target made in a budgeted source's checkout went unmarked: {:?}",
        guard.hears()
    );
}

#[test]
fn the_hourly_marks_on_a_calm_disk_walk_a_checkout_that_changed_six_hours_after_its_walk() {
    use disk_guard::marks::WALK_AGAIN_CHANGED;
    let Marked {
        home,
        mut guard,
        deps,
    } = marked();
    let made = crate_made_in_the_checkout(&home);
    for hours in [1.0, 2.0] {
        guard.step(&after(hours * 3601.0), &CALM).unwrap();
    }
    let walked = walks(&home, "marks");
    assert_eq!(
        (walked.len(), walked.last().map(|walk| &walk["spared"])),
        (3, Some(&serde_json::json!(1))),
        "the hourly marks didn't come back each hour to a root holding a folder \
         that waits, sparing it: {walked:?}"
    );
    assert!(
        hears_build(&guard, &deps) && !hears_build(&guard, &made),
        "the marks went into a checkout that changed within six hours of its walk, \
         or lost what that walk kept: {:?}",
        guard.hears()
    );
    guard.step(&after(WALK_AGAIN_CHANGED + 1.0), &CALM).unwrap();
    assert!(
        hears_build(&guard, &deps) && hears_build(&guard, &made),
        "six hours from its walk, the target made in the checkout went unmarked: {:?}",
        guard.hears()
    );
}
