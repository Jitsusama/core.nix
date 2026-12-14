//! What only a guard shows of giving way: its passes are handed the
//! marks its steps heed and say what ended them, a clear somebody
//! asked for goes on, and a step thaws before any pass of it.

use crate::daemon::{CALM, Home, six_hourly, tick, wall};
use crate::producers::runs;
use disk_guard::clock::Tick;
use disk_guard::config::{Config, Source};
use disk_guard::writers::Frozen;
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// A guard's configuration with two commands on `folder`, each due
/// again once the home's stamp says something new, that each note
/// their run in `ran` and then, once `ran` holds more than `spared`
/// runs, make `mark`, a writers' hold the guard heeds, as a build
/// begun beside a pass does.
fn marking(home: &Home, folder: &Path, (ran, spared): (&Path, usize), mark: &Path) -> Config {
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let mut config = six_hourly(home, ran, vec![stamp]);
    let mut marks = config.sources["gc"].clone();
    if let Source::Producer { command, path, .. } = &mut marks {
        command[2] = format!(
            "{} && [ \"$(wc -l < {})\" -le {spared} ] || touch {}",
            command[2],
            ran.display(),
            mark.display()
        );
        folder.clone_into(path);
    }
    for name in ["gc", "sweep"] {
        config.sources.insert(name.to_owned(), marks.clone());
    }
    config.writer_holds = vec![mark.to_owned()];
    config
}

/// The last pass run for `why` that the home's journal holds.
fn last_pass(home: &Home, why: &str) -> serde_json::Value {
    home.journal()
        .into_iter()
        .rfind(|line| line["event"] == "pass" && line["why"] == why)
        .unwrap_or_else(|| panic!("no pass was run for {why}: {:?}", home.journal()))
}

// A pass is handed the marks its step heeds, and its row names the one
// that ended it: of two commands that each make the mark, the one the
// pass reaches second stays unrun, and the pass's row says which hold
// it gave way to.
#[test]
fn a_guard_s_pass_gives_way_to_a_hold_begun_beside_it_and_its_row_names_the_mark() {
    let home = Home::new();
    let (ran, mark) = (home.root.join("ran"), home.root.join("holds/build"));
    let mut guard = home.guard(marking(&home, &home.root, (&ran, 0), &mark));
    guard.step(&tick(), &CALM).unwrap();
    let row = last_pass(&home, "upkeep");
    let hold = format!("the writers' hold {} keeps", mark.display());
    assert_eq!(
        (runs(&ran), row["end"].as_str(), row["gave_way"].as_str()),
        (1, Some("stopped"), Some(hold.as_str())),
        "a pass went on under a hold begun beside it, or its row didn't name the mark: {row}"
    );
}

// A clear somebody asked for is spent by its pass however that ends,
// and no hold keeps one off: its pass goes on under a hold begun
// beside it, where any other gives way.
#[test]
fn a_guard_s_pass_for_a_clear_asked_for_goes_on_under_a_hold_begun_beside_it() {
    let home = Home::new();
    let (ran, mark) = (home.root.join("ran"), home.root.join("holds/build"));
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    let mut guard = home.guard(marking(&home, &cache.join("inner"), (&ran, 0), &mark));
    disk_guard::clears::ask(&home.root.join("state"), &cache, 0.0).unwrap();
    guard.step(&tick(), &CALM).unwrap();
    let row = last_pass(&home, "clear");
    assert_eq!(
        (runs(&ran), &row["gave_way"]),
        (2, &serde_json::Value::Null),
        "a clear asked for gave way to a hold begun beside it: {row}"
    );
    assert_ne!(
        row["end"], "stopped",
        "a clear asked for was cut short: {row}"
    );
}

// A producer's news is taken as its pass begins, so a pass for it that
// gave way would have lost the news of what it hadn't run: the one
// unrun is heard again a minute on, and runs once the hold has ended.
#[test]
fn a_producers_pass_gives_way_to_a_hold_and_what_it_left_runs_once_the_hold_ends() {
    let home = Home::new();
    let (ran, mark) = (home.root.join("ran"), home.root.join("holds/build"));
    let start = wall().floor();
    let at = |seconds: f64| Tick {
        wall: start + seconds,
        monotonic: 3600.0 + seconds,
        ..tick()
    };
    let mut guard = home.guard(marking(&home, &home.root, (&ran, 2), &mark));
    guard.step(&at(0.0), &CALM).unwrap();
    assert_eq!(
        runs(&ran),
        2,
        "both run at first, and neither makes the mark"
    );
    fs::write(home.root.join("stamp"), "a version").unwrap();
    guard.step(&at(3700.0), &CALM).unwrap();
    let row = last_pass(&home, "producers");
    let hold = format!("the writers' hold {} keeps", mark.display());
    assert_eq!(
        (runs(&ran), row["end"].as_str(), row["gave_way"].as_str()),
        (3, Some("stopped"), Some(hold.as_str())),
        "a producers' pass went on under a hold begun beside it: {row}"
    );
    guard.step(&at(3770.0), &CALM).unwrap();
    assert_eq!(runs(&ran), 3, "a producer ran under the hold");
    fs::remove_file(&mark).unwrap();
    guard.step(&at(3840.0), &CALM).unwrap();
    assert_eq!(
        runs(&ran),
        4,
        "the producer a pass that gave way left unrun didn't run once the hold ended"
    );
}

/// A service manager that thaws whatever it is asked to, and notes
/// whether `marker` was there by then.
struct Thaws {
    marker: PathBuf,
    thawed_before: Rc<Cell<Option<bool>>>,
}

impl disk_guard::freeze::Freeze for Thaws {
    fn freeze(&mut self, _: &str, _: &[u32], _: &str) -> Result<(), String> {
        Ok(())
    }

    fn freeze_in_place(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }

    fn thaw(&mut self, _: &str) -> Result<(), String> {
        self.thawed_before.set(Some(!self.marker.exists()));
        Ok(())
    }

    fn frozen(&mut self, _: &str) -> Result<bool, String> {
        Ok(true)
    }

    fn may_be_frozen(&mut self, _: &str) -> Result<bool, String> {
        Ok(true)
    }

    fn ours(&mut self) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }
}

// A writer frozen for a disk with room again was thawed as a step
// ended, after every survey and pass of the step: on 13 December one
// pass took 1252 seconds. A step thaws before any of them, so the
// thaw a pass gave way to is the next step's first work. It keeps the
// thaw then too: a step saves as it ends, and a guard restarted in a
// pass would find the writer frozen still and take its own thaw, on a
// disk filled again, for one made by hand.
#[test]
fn a_step_thaws_a_writer_whose_disk_has_room_before_any_pass_of_it() {
    let home = Home::new();
    let ran = home.root.join("ran");
    let (kept, seen) = (home.root.join("state/memory.json"), home.root.join("seen"));
    let frozen = Frozen {
        unit: "disk-guard-freeze-700.scope".to_owned(),
        pid: 700,
        start: 1,
        name: "writer".to_owned(),
        path: home.root.clone(),
        at: 0.0,
    };
    let memory = disk_guard::state::Memory {
        frozen: vec![frozen],
        ..Default::default()
    };
    disk_guard::state::save(&kept, &memory).unwrap();
    let thawed_before = Rc::new(Cell::new(None));
    // Its command copies what the guard has kept as the pass runs it.
    let mut config = six_hourly(&home, &ran, Vec::new());
    if let Some(Source::Producer { command, .. }) = config.sources.get_mut("gc") {
        command[2] = format!(
            "{} && cat {} > {}",
            command[2],
            kept.display(),
            seen.display()
        );
    }
    let mut guard = home.guard(config);
    guard.freeze_with(Box::new(Thaws {
        marker: ran.clone(),
        thawed_before: Rc::clone(&thawed_before),
    }));
    guard.step(&tick(), &CALM).unwrap();
    assert_eq!(
        runs(&ran),
        1,
        "the step ran no pass for the thaw to come before"
    );
    assert_eq!(
        thawed_before.get(),
        Some(true),
        "a frozen writer whose disk had room waited for the step's pass, or wasn't thawed"
    );
    let seen: disk_guard::state::Memory = disk_guard::state::load(&seen).unwrap().unwrap();
    assert_eq!(
        seen.frozen,
        Vec::new(),
        "a thaw was kept only as its step ended, after the step's pass"
    );
}
