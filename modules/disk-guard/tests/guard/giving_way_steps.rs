//! What only a guard shows of giving way: its passes are handed the
//! marks its steps heed and the other disks it watches, and say what
//! ended them, a clear somebody asked for goes on, and a step thaws
//! before any pass of it.

use crate::daemon::{CALM, Home, six_hourly, tick, touch, wall};
use crate::producers::runs;
use crate::surveying::{after, mount, two_disks};
use disk_guard::band::Space;
use disk_guard::clock::Tick;
use disk_guard::config::{Config, Source};
use disk_guard::daemon::{Guard, Senses};
use disk_guard::pool::pool;
use disk_guard::units::{Size, Span};
use disk_guard::writers::Frozen;
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// A guard's configuration with two commands on `folder`, each due
/// again once the home's stamp says something new, that each note
/// their run in `ran` and then, once `ran` holds more than `spared`
/// runs, make `mark` saying `on`, a writers' hold the guard heeds, as
/// a build begun beside a pass does, or an account's word of a call.
fn marking(home: &Home, folder: &Path, (ran, spared): (&Path, usize), mark: &Path) -> Config {
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let mut config = six_hourly(home, ran, vec![stamp]);
    let mut marks = config.sources["gc"].clone();
    if let Source::Producer { command, path, .. } = &mut marks {
        command[2] = format!(
            "{} && [ \"$(wc -l < {})\" -le {spared} ] || echo on > {}",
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
    let last = &home.status()["last"];
    assert_eq!(
        (
            last["end"].as_str(),
            last["gave_way"].as_str(),
            last["way"].as_str()
        ),
        (Some("stopped"), Some(hold.as_str()), Some("mark")),
        "the status kept a pass that gave way as one the guard's own stop cut: {last}"
    );
}

// A hold that stands keeps a reach off a filling disk whatever band a
// forecast aims it at, since a step judges it by the disk as measured;
// so a reach aimed at nearly full there gives way to a hold begun
// since, as any pass a hold would have kept from starting does. Judged
// by the worse of its aim and its disk, it ran both commands.
#[test]
fn a_guard_s_forecast_reach_on_a_filling_disk_gives_way_to_a_hold_begun_beside_it() {
    let home = Home::new();
    let (ran, mark) = (home.root.join("ran"), home.root.join("holds/build"));
    let mut config = marking(&home, &home.root, (&ran, 0), &mark);
    config.bands = resting(&home).bands;
    let mut guard = home.guard(config);
    let free = Arc::new(AtomicU64::new(35));
    let read = Arc::clone(&free);
    guard.measure_with(Arc::new(move |_| Ok(room(read.load(Ordering::Relaxed)))));
    let start = wall();
    // No moment to spare, so the healthy disk's upkeep runs neither.
    let saving = Senses {
        saver: true,
        ..CALM
    };
    guard.step(&after(start, 0.0), &saving).unwrap();
    assert_eq!(
        runs(&ran),
        0,
        "a step with no moment to spare ran a command"
    );
    // Ten of the stand-in's hundred mebibytes gone in five seconds:
    // nearly full within the pass.
    free.store(25, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let row = last_pass(&home, "reach");
    let hold = format!("the writers' hold {} keeps", mark.display());
    assert_eq!(
        (row["band"].as_str(), runs(&ran)),
        (Some("nearly-full"), 1),
        "the reach wasn't a forecast's, or it went on under a hold begun beside it: {row}"
    );
    assert_eq!(
        (row["end"].as_str(), row["gave_way"].as_str()),
        (Some("stopped"), Some(hold.as_str())),
        "a forecast's reach on a filling disk didn't end for the hold, or didn't name it: {row}"
    );
    // The notice its status stands by goes by the disk as it measures,
    // as a step judges the hold, and not by the forecast's aim.
    let status = home.status();
    let ends = |key: &str, with: &str| {
        (status["notice"][key].as_str()).is_some_and(|said| said.ends_with(with))
    };
    let back = format!(
        "The guard comes back to this disk after what its pass gave way to: {hold}. Nothing \
         is needed from you yet."
    );
    assert!(
        status["last"]["measured"] == "filling"
            && ends("summary", " is still filling")
            && ends("body", &back),
        "a forecast's reach that gave way on a filling disk wasn't told by its measure: {status}"
    );
}

// The status holds a disk as its step measured it, before the pass.
// A reach begun on a filling disk heeds a hold, and a writer can take
// the disk to critically full under it: the pass that then gives way
// says what its own measure found, and is told by that, not as one
// the hold keeps the next off with nothing needed meanwhile.
#[test]
fn a_guard_s_reach_that_gives_way_on_a_disk_filled_under_it_is_told_by_its_own_measure() {
    let home = Home::new();
    let (ran, mark) = (home.root.join("ran"), home.root.join("holds/build"));
    let mut config = marking(&home, &home.root, (&ran, 0), &mark);
    config.bands = resting(&home).bands;
    let mut guard = home.guard(config);
    // What the next read finds free, and what each read after it does
    // where that isn't nothing: a step measures its disk before a pass
    // of it does.
    let (free, then) = (Arc::new(AtomicU64::new(35)), Arc::new(AtomicU64::new(0)));
    let (read, after_it) = (Arc::clone(&free), Arc::clone(&then));
    guard.measure_with(Arc::new(move |_| {
        let found = read.load(Ordering::Relaxed);
        let next = after_it.swap(0, Ordering::Relaxed);
        if next != 0 {
            read.store(next, Ordering::Relaxed);
        }
        Ok(room(found))
    }));
    let start = wall();
    let saving = Senses {
        saver: true,
        ..CALM
    };
    guard.step(&after(start, 0.0), &saving).unwrap();
    free.store(25, Ordering::Relaxed);
    then.store(3, Ordering::Relaxed);
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let status = home.status();
    let hold = format!("the writers' hold {} keeps", mark.display());
    assert_eq!(
        (
            status["filesystems"][0]["band"].as_str(),
            status["last"]["measured"].as_str(),
            status["last"]["gave_way"].as_str(),
            runs(&ran)
        ),
        (
            Some("filling"),
            Some("critically-full"),
            Some(hold.as_str()),
            1
        ),
        "the step didn't measure filling and its pass critically full, or it didn't give way: \
         {status}"
    );
    let notice = &status["notice"];
    let ends = |key: &str, with: &str| {
        notice[key]
            .as_str()
            .is_some_and(|said| said.ends_with(with))
    };
    let next = format!(
        "Its pass gave way to {hold}. The guard takes this disk up again at its next pass. \
         Delete something you don't need meanwhile; disk-guard plan lists what's left."
    );
    assert!(
        ends("summary", " is still critically full")
            && notice["urgency"] == "critical"
            && ends("body", &next),
        "a pass that gave way on a disk it measured critically full was told by the step's \
         measure: {status}"
    );
    // The pass's measure stands until a step measures the disk again,
    // which finds it filling still.
    assert!(status["remeasured"].is_null(), "{status}");
    free.store(25, Ordering::Relaxed);
    guard.step(&after(start, 10.0), &saving).unwrap();
    let status = home.status();
    let notice = &status["notice"];
    let filling =
        (notice["summary"].as_str()).is_some_and(|said| said.ends_with(" is still filling"));
    assert!(
        status["remeasured"] == true && filling && notice["urgency"] == "normal",
        "a disk a step measured filling after its pass is told as the pass found it: {status}"
    );
}

// A pass is handed the accounts' word of a call as it is the marks: a
// call an account's calls-heard says began beside the pass ends it,
// and its row names that account's file.
#[test]
fn a_guard_s_pass_gives_way_to_a_call_an_account_says_began_beside_it() {
    let home = Home::new();
    let (ran, runtimes) = (home.root.join("ran"), home.root.join("run"));
    let heard = runtimes.join("1000/calls-heard");
    let mut config = marking(&home, &home.root, (&ran, 0), &heard);
    config.writer_holds = Vec::new();
    config.calls_heard = Some(runtimes);
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    let row = last_pass(&home, "upkeep");
    let hold = format!("the writers' hold {} keeps", heard.display());
    assert_eq!(
        (runs(&ran), row["end"].as_str(), row["gave_way"].as_str()),
        (1, Some("stopped"), Some(hold.as_str())),
        "a pass went on under a call begun beside it, or its row didn't name the file: {row}"
    );
    let last = &home.status()["last"];
    assert_eq!(
        (last["gave_way"].as_str(), last["way"].as_str()),
        (Some(hold.as_str()), Some("call")),
        "the status said a call's hold as another kind of thing: {last}"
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
// disk filled again, for one made by hand. The step's first pass here
// is a clear somebody asked for, which comes before upkeep's and gives
// way to nothing, so a thaw behind it would wait it out whole.
#[test]
fn a_step_thaws_a_writer_whose_disk_has_room_before_any_pass_of_it() {
    let home = Home::new();
    let (ran, cache) = (home.root.join("ran"), home.root.join("cache"));
    fs::create_dir_all(cache.join("inner")).unwrap();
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
    // Its command copies what the guard has kept as the step's first
    // pass runs it.
    let mut config = six_hourly(&home, &ran, Vec::new());
    if let Some(Source::Producer { command, path, .. }) = config.sources.get_mut("gc") {
        command[2] = format!(
            "{} && [ -e {seen} ] || cat {} > {seen}",
            command[2],
            kept.display(),
            seen = seen.display()
        );
        cache.join("inner").clone_into(path);
    }
    let mut guard = home.guard(config);
    disk_guard::clears::ask(&home.root.join("state"), &cache, 0.0).unwrap();
    guard.freeze_with(Box::new(Thaws {
        marker: ran.clone(),
        thawed_before: Rc::clone(&thawed_before),
    }));
    guard.step(&tick(), &CALM).unwrap();
    let first = home
        .journal()
        .into_iter()
        .find(|line| line["event"] == "pass");
    assert_eq!(
        first.map(|pass| pass["why"].clone()),
        Some("clear".into()),
        "the step's first pass wasn't the clear asked for, for the thaw to come before"
    );
    assert_eq!(
        thawed_before.get(),
        Some(true),
        "a frozen writer whose disk had room waited for the step's pass, or wasn't thawed"
    );
    // The marker is the command's: run by the clear's own pass, whose
    // row its action's line comes before, and by no pass after it.
    let lines = home.journal();
    let ran_by: Vec<_> = (lines.iter())
        .take_while(|line| line["event"] != "pass")
        .filter(|line| line["event"] == "action" && line["kind"] != "thaw")
        .map(|line| format!("{} {}", line["kind"], line["outcome"]))
        .collect();
    assert_eq!(
        (ran_by.join(", "), runs(&ran)),
        (r#""producer" "reclaimed""#.to_owned(), 1),
        "the clear's pass didn't run the command the thaw is told from"
    );
    // One line of the thaw, with how it went: a thaw that worked and
    // was journalled as kept or failed, or twice, isn't the one made.
    let thaws: Vec<_> = (lines.iter())
        .filter(|line| line["kind"] == "thaw")
        .map(|line| line["outcome"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        thaws,
        ["reclaimed"],
        "the thaw wasn't journalled once, as made: {lines:?}"
    );
    // A clear's survey walks for minutes, and is told before it walks:
    // the thaw's line comes before that, not only before the pass.
    let thawed = (lines.iter()).position(|line| line["kind"] == "thaw");
    let surveyed =
        (lines.iter()).position(|line| line["event"] == "start" && line["why"] == "clear");
    assert!(
        thawed.is_some() && surveyed.is_some() && thawed < surveyed,
        "a frozen writer whose disk had room waited for the clear's survey: its thaw is \
         line {thawed:?} and the survey's start line {surveyed:?} of {lines:?}"
    );
    let seen: disk_guard::state::Memory = disk_guard::state::load(&seen).unwrap().unwrap();
    assert_eq!(
        seen.frozen,
        Vec::new(),
        "a thaw was kept only as its step ended, after the step's pass"
    );
}

/// A guard on `home`, whose disk reads as filling, with the scratch
/// folder `beside` on a second disk among its sources. The second
/// reads as healthy until the file `out` of either of the home's two
/// cold scratch entries is gone, and as nearly full from then on, as
/// a disk that fills while a pass on the first is at work: both are
/// held to the same bands, so no write to a real one shows it.
fn beside_a_disk_that_fills(home: &Home, beside: &Path) -> (Guard, [PathBuf; 2]) {
    let entries = [home.cold_scratch("one"), home.cold_scratch("two")];
    let mut config = resting(home);
    let scratch = Source::Scratch {
        path: beside.to_owned(),
        healthy: None,
    };
    config.sources.insert("beside".to_owned(), scratch);
    let mut guard = Guard::new(config, &home.places()).unwrap();
    let there = pool(beside).unwrap();
    let outs = entries.clone().map(|entry| entry.join("out"));
    guard.measure_with(Arc::new(move |path| {
        Ok(room(match pool(path)? == there {
            true if outs.iter().any(|out| !out.exists()) => 10,
            true => 50,
            false => 25,
        }))
    }));
    (guard, entries)
}

/// A configuration for `home` whose guard rests after each entry a
/// pass unlinks, on a disk that is filling under 30% free, nearly full
/// at 16% and healthy again at 40%. A rest looks before it sleeps, so
/// one that found its reason to end at that look slept none and isn't
/// counted in its pass's row, which is what each case reads: no case
/// that passes waits a rest out.
fn resting(home: &Home) -> Config {
    let mut config = home.config("30%", "40%");
    config.bands.nearly_full = Size::Percent(16.0);
    config.bands.critically_full = Size::Percent(5.0);
    config.holders.hours = None;
    config.pacing.files = 1;
    config.pacing.rest = Span(Duration::from_secs(20));
    config
}

/// The room of a disk of 100 MiB with `free` MiB of them free: so
/// small that no real disk reads short against its bands, and a pass
/// that asked the kernel in the stand-in's place would rest on any
/// machine where these cases say it rests none.
fn room(free: u64) -> Space {
    const MIB: u64 = 1 << 20;
    Space {
        total: 100 * MIB,
        free: free * MIB,
        btrfs: None,
    }
}

/// A cold scratch entry in the folder `scratch`, made with it.
fn cold_in(scratch: &Path) -> PathBuf {
    let entry = scratch.join("old");
    fs::create_dir_all(&entry).unwrap();
    fs::write(entry.join("out"), "x".repeat(8192)).unwrap();
    touch(&entry.join("out"), 1_000_000_000);
    touch(&entry, 1_000_000_000);
    entry
}

// A pass is handed the other disks its guard watches, as the step's
// measure left them: a reach on a filling disk, resting after its first
// entry, finds the second disk nearly full, takes no second entry and
// names that disk in its row, and the next step's first pass is the
// second disk's reach. On 13 December an upkeep rested 1142 of its 1252
// seconds while a second disk waited on it.
#[test]
fn a_guard_s_pass_gives_way_to_a_second_disk_grown_short_whose_reach_comes_next() {
    let (first, second) = two_disks();
    let (home, beside) = (Home::within(first), second.path().join("scratch"));
    let old = cold_in(&beside);
    let (mut guard, entries) = beside_a_disk_that_fills(&home, &beside);
    let start = wall();
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let row = last_pass(&home, "reach");
    let short = format!("{} grown short of room", mount(&beside).display());
    let left = entries.iter().filter(|entry| entry.exists()).count();
    assert_eq!(
        (left, row["end"].as_str(), row["gave_way"].as_str()),
        (1, Some("stopped"), Some(short.as_str())),
        "a pass went on beside a second disk grown short, or its row didn't name it: {row}"
    );
    assert_eq!(
        (row["band"].as_str(), row["rests"].as_u64()),
        (Some("filling"), Some(0)),
        "the pass wasn't the first disk's, or it slept before it looked beside it: {row}"
    );
    let ran: Vec<_> = (home.journal().iter())
        .filter(|line| line["event"] == "pass")
        .map(|line| line["why"].as_str().unwrap_or_default().to_owned())
        .collect();
    // A step decides its passes as it begins: the second disk's is the
    // upkeep its measure then, healthy, made due, which takes nothing
    // cold, and its reach is the next step's. Recorded so the next
    // assertion reads a reach the next step ran, not as a rule that a
    // step must not reach for a disk it gave way to.
    assert_eq!(
        (ran.join(" "), old.exists()),
        ("reach upkeep".to_owned(), true),
        "the step's passes weren't the two decided as it began, or its upkeep took cold scratch"
    );
    // Nothing is left for the first disk's next pass to rest after.
    for entry in &entries {
        fs::remove_dir_all(entry).ok();
    }
    let before = home.journal().len();
    guard.step(&after(start, 5.0), &CALM).unwrap();
    let next = home.journal()[before..]
        .iter()
        .find(|line| line["event"] == "pass")
        .cloned()
        .expect("the step after a pass gave way ran no pass");
    // Nearly full as measured, and worse as forecast from so fast a fall.
    assert_eq!(
        (
            next["why"].as_str(),
            next["band"] != "filling",
            old.exists()
        ),
        (Some("reach"), true, false),
        "the disk a pass gave way to wasn't the next step's first pass: {next}"
    );
}

// Every pass of a step carries the step's time, so on 13 December a
// night's rows said neither which disk each pass was for nor when it
// began: two disks watched, and each one's first pass of a step names
// its own disk and began when that disk's start line says, the second
// only once the first one's pass was over.
#[test]
fn a_guard_s_pass_row_names_its_own_disk_and_when_it_began() {
    let (first, second) = two_disks();
    let (home, beside) = (Home::within(first), second.path().join("scratch"));
    cold_in(&beside);
    let (mut guard, _) = beside_a_disk_that_fills(&home, &beside);
    guard.step(&after(wall(), 0.0), &CALM).unwrap();
    let lines = home.journal();
    let said = |event: &str, disk: &str| -> Vec<_> {
        (lines.iter())
            .filter(|line| line["event"] == event)
            .map(|line| (line[disk].clone(), line["began"].clone()))
            .collect()
    };
    let (starts, passes) = (said("start", "path"), said("pass", "disk"));
    let disks: Vec<_> = passes.iter().map(|(disk, _)| disk.clone()).collect();
    let named = [&home.root, &beside].map(|path| mount(path).display().to_string());
    assert_eq!(
        disks, named,
        "a step's two passes didn't each name the disk it was for: {lines:?}"
    );
    assert!(
        passes.iter().all(|(_, began)| began.is_f64()) && passes == starts,
        "a pass's row didn't say it began when its disk's start says: {lines:?}"
    );
    assert_ne!(
        passes[0].1, passes[1].1,
        "a step's two passes said one start between them: {lines:?}"
    );
    assert!(
        lines.iter().all(|line| line["disk_raw"].is_null()),
        "a mount that is text was said in bytes too: {lines:?}"
    );
    // The status dates its last pass from the same moment, so `status`
    // and `journal` say one age for it.
    let last = home.status()["last"].clone();
    assert_eq!(
        (last["path"].clone(), last["at"].clone()),
        passes[1],
        "the status's last pass wasn't the step's second, dated from when it began: {last}"
    );
}

/// What the case below, run again, says before each pass row's start
/// as the log stamps a moment.
const BEGAN: &str = "a pass row began at ";

/// Set where the case below runs again as a process of its own, since
/// a guard says its log's lines on its process's standard error.
const SAYING: &str = "DISK_GUARD_TEST_PASS_BEGAN_SAID";

/// A step's time no pass of these cases begins at: the first moment
/// of the year 2100.
const STEP: f64 = 4_102_444_800.0;

// The log's line of a pass was stamped with its step as well, so a
// second disk's pass that began hours into the step read as begun with
// it. The step here is in the year 2100 by the guard's tick and its
// passes begin now by the machine's clock, so a line stamped with the
// step says the step's date. The second step's first pass is the
// second disk's reach, which takes its cold scratch and so says a line
// of its own.
#[test]
fn a_guard_s_log_tells_a_pass_from_when_it_began_not_from_its_step() {
    if std::env::var_os(SAYING).is_some() {
        let (first, second) = two_disks();
        let (home, beside) = (Home::within(first), second.path().join("scratch"));
        cold_in(&beside);
        let (mut guard, entries) = beside_a_disk_that_fills(&home, &beside);
        guard.step(&after(STEP, 0.0), &CALM).unwrap();
        for entry in &entries {
            fs::remove_dir_all(entry).ok();
        }
        guard.step(&after(STEP, 5.0), &CALM).unwrap();
        let rows = home.journal();
        let passes = rows.iter().filter(|line| line["event"] == "pass");
        for began in passes.filter_map(|line| line["began"].as_f64()) {
            // As the guard says its lines, past the harness's capture.
            let line = format!("{BEGAN}{}", disk_guard::clock::stamp(began));
            disk_guard::tell(&mut std::io::stderr(), format_args!("{line}"));
        }
        return;
    }
    let case = "giving_way_steps::\
                a_guard_s_log_tells_a_pass_from_when_it_began_not_from_its_step";
    let said = crate::quests_unread::said_in(case, SAYING, "all");
    let steps = [STEP, STEP + 5.0].map(disk_guard::clock::stamp);
    let began: Vec<_> = (said.lines())
        .filter_map(|line| line.strip_prefix(BEGAN))
        .collect();
    let passes: Vec<_> = (said.lines())
        .filter(|line| line.contains(" a pass while "))
        .collect();
    assert!(
        !began.is_empty() && began.iter().all(|at| !steps.iter().any(|step| step == at)),
        "a pass's row said no start, or its step's time as its start: {began:?}"
    );
    let stamped = |line: &&str| {
        let from = |at: &&str| line.starts_with(&format!("disk-guard: at {at} "));
        began.iter().any(from)
    };
    assert!(
        passes.len() >= 2 && passes.iter().all(stamped),
        "the log didn't tell each disk's pass from when its row says it began: \
         {passes:?}, rows began {began:?}"
    );
}

// A clear somebody asked for finishes beside a second disk grown short:
// it takes everything asked of it, resting no more, and its row names
// no giving way, which is for a pass that ended for one.
#[test]
fn a_guard_s_clear_asked_for_finishes_beside_a_second_disk_grown_short() {
    let (first, second) = two_disks();
    let (home, beside) = (Home::within(first), second.path().join("scratch"));
    fs::create_dir_all(&beside).unwrap();
    let (mut guard, entries) = beside_a_disk_that_fills(&home, &beside);
    disk_guard::clears::ask(&home.root.join("state"), &home.root.join("scratch"), 0.0).unwrap();
    guard.step(&tick(), &CALM).unwrap();
    let row = last_pass(&home, "clear");
    let left = entries.iter().filter(|entry| entry.exists()).count();
    assert_eq!(
        (left, &row["gave_way"]),
        (0, &serde_json::Value::Null),
        "a clear asked for gave way to a second disk grown short, or said it did: {row}"
    );
    assert_eq!(
        (row["band"].as_str(), row["rests"].as_u64()),
        (Some("filling"), Some(0)),
        "a clear beside a second disk grown short went on resting, or began hurried: {row}"
    );
    assert_ne!(
        row["end"], "stopped",
        "a clear asked for was cut short: {row}"
    );
}

// A clear whose disk's room refuses to read ends its step with the
// error, and a step that ends so writes no status: the telling begun
// before the clear's survey is ended first, or the disk would say it
// clears until the next step's status.
#[test]
fn a_guard_s_clear_whose_disk_s_room_wont_read_stops_telling_of_it() {
    let home = Home::new();
    home.cold_scratch("one");
    let mut guard = Guard::new(resting(&home), &home.places()).unwrap();
    // Refuses once the status tells of the clear at work, which it does
    // from before the clear's survey: so not to the step's own measure.
    let status = home.root.join("status.json");
    guard.measure_with(Arc::new(move |_| {
        let told = fs::read_to_string(&status).unwrap_or_default();
        let told: serde_json::Value = serde_json::from_str(&told).unwrap_or_default();
        if told["passing"]["why"] == "clear" {
            return Err(std::io::Error::other("no room read"));
        }
        Ok(room(25))
    }));
    disk_guard::clears::ask(&home.root.join("state"), &home.root.join("scratch"), 0.0).unwrap();
    let ended = guard
        .step(&tick(), &CALM)
        .map_err(|error| error.to_string());
    assert_eq!(
        (ended.is_err(), home.status()["passing"].clone()),
        (true, serde_json::Value::Null),
        "a clear whose disk's room wouldn't read left its disk saying it clears: {ended:?}"
    );
}

// A resting pass asks its guard's measure whether its own disk has
// become nearly full: a reach that finds it so at its first rest's look
// takes the rest of what it was offered without one.
#[test]
fn a_guard_s_resting_pass_hurries_once_its_own_disk_reads_nearly_full() {
    let home = Home::new();
    let entries = [home.cold_scratch("one"), home.cold_scratch("two")];
    let mut guard = Guard::new(resting(&home), &home.places()).unwrap();
    let outs = entries.clone().map(|entry| entry.join("out"));
    guard.measure_with(Arc::new(move |_| {
        let short = outs.iter().any(|out| !out.exists());
        Ok(room(if short { 10 } else { 25 }))
    }));
    guard.step(&tick(), &CALM).unwrap();
    let row = last_pass(&home, "reach");
    let left = entries.iter().filter(|entry| entry.exists()).count();
    assert_eq!(
        (left, row["rests"].as_u64()),
        (0, Some(0)),
        "a pass rested on a disk that became nearly full under it: {row}"
    );
    // A pass begun nearly full rests none either, and its row says the
    // band it ended in: its actions' lines say the one it began in.
    let began: Vec<_> = (home.journal().into_iter())
        .filter(|line| line["event"] == "action")
        .map(|line| line["band"].clone())
        .collect();
    assert_eq!(
        began,
        ["filling", "filling"],
        "the pass began hurried, so it showed no rest cut short"
    );
}
