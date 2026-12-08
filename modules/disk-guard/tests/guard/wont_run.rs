//! What the status says of a command the guard won't run: which keep
//! holds it, how many do, and that none does any more, soon after the
//! keep is let go.

use crate::daemon::{CALM, Home, nearly_full, producer_heard, wall};
use crate::producers::{NO_KEEP_NOW, band_run, held_by, podman_noting, runs};
use crate::surveying::after;
use disk_guard::clock::Tick;
use disk_guard::keeps::{keep, unkeep};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

/// A command several keeps hold says how many and the first by name,
/// so letting one go isn't thought to free it; and a kept folder's
/// name is said with what would break a line of the log escaped, since
/// a person names it, and with a blank that ends it escaped, which
/// `status` dropped as the end of its line. `disk-guard status` says
/// the same of the status
/// the guard wrote: the guard's key for it was renamed with no case
/// holding the two together.
#[test]
fn a_command_several_keeps_hold_says_how_many_and_keeps_to_one_line() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("a\nb ")).unwrap();
    fs::create_dir_all(cache.join("inner")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let mut config = nearly_full(&home);
    let source = band_run(&home.root.join("ran"), &cache, false);
    config.sources.insert("gc".to_owned(), source);
    let state = home.root.join("state");
    let start = wall().floor();
    for kept in ["a\nb ", "inner"] {
        keep(&state, &cache.join(kept), "the only copies", start).unwrap();
    }
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let memory = home.memory();
    let both = format!(
        "held by 2 keeps, first the one on {}/a\\nb\\u{{20}}",
        cache.display()
    );
    assert_eq!(
        memory["unrun_why"]["gc"].as_str(),
        Some(both.as_str()),
        "a command two keeps hold didn't say so on one line: {memory}"
    );
    let machine = crate::cli::Machine::new();
    fs::create_dir_all(machine.env.status.parent().unwrap()).unwrap();
    fs::copy(home.root.join("status.json"), &machine.env.status).unwrap();
    let (code, out, _) = machine.run("status");
    assert!(
        code == 0 && out.contains("WON'T RUN") && out.contains(&both),
        "status ended {code} without what the guard wrote of a command it won't run: {out}"
    );
    // With the first let go the other holds it still, and the status
    // names that one before any survey judges the command again.
    assert!(
        unkeep(&state, &cache.join("a\nb ")).unwrap(),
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

/// A nearly full home whose `gc` command runs in `link`, a link to the
/// folder `cache`, which holds `inner`, with a folder `other` beside
/// them for the link to be turned to: the config, the cache as it
/// resolves, and the link.
fn run_through_a_link(home: &Home) -> (disk_guard::config::Config, PathBuf, PathBuf) {
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    fs::create_dir_all(home.root.join("other")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let mut config = nearly_full(home);
    let source = band_run(&home.root.join("ran"), &link, false);
    config.sources.insert("gc".to_owned(), source);
    (config, cache, link)
}

/// The status judges a keep's hold again when the keeps or the
/// memory's reasons change, and not at each making: it is made three
/// times a step, and reading the keeps and resolving their folders
/// each time stalled every step on a kept folder whose mount had
/// stopped answering. So a command's folder that comes to lie
/// elsewhere, the keeps as they were, changes nothing told, until a
/// survey, which judges the folders as they resolve, drops it. A
/// command whose folder won't resolve is told as the memory has it,
/// since keeps name their folders resolved and one unresolved would
/// seem held by none; that is no answer, so it is judged again a
/// minute from the step after the one that tried, and two minutes
/// from the step after a second try that couldn't either.
#[test]
fn the_status_judges_a_keeps_hold_as_keeps_change_at_a_survey_and_a_minute_on() {
    let home = Home::new();
    let (config, cache, link) = run_through_a_link(&home);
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
    // Another keep made, the keeps are judged with the link as it is.
    keep(&state, &home.root.join("elsewhere"), "unrelated", start).unwrap();
    guard.step(&after(start, 10.0), &CALM).unwrap();
    let elsewhere = told(&home);
    // The link is back, and a survey finds the keep holding as the
    // memory says already: the keeps and the memory as they were, what
    // was judged with the link elsewhere stood on past the survey. It
    // takes nothing, the second in a row to, which rests the disk six
    // hours, so no survey judges the command in what follows.
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    guard.step(&after(start, 70.0), &CALM).unwrap();
    assert_eq!(
        (elsewhere, told(&home)),
        (Some(NO_KEEP_NOW.to_owned()), Some(held.clone())),
        "a changed keeps file didn't judge the hold, or a survey left what was judged before"
    );
    // The folder goes and the keep with it, as a person clears both.
    fs::remove_file(&link).unwrap();
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    guard.step(&after(start, 80.0), &CALM).unwrap();
    assert_eq!(
        told(&home),
        Some(held.clone()),
        "a command whose folder won't resolve was judged against the keeps"
    );
    // The folder is back, the keeps and the memory as they were. What
    // couldn't be judged was told as an answer until the next survey;
    // it stands a minute, so a folder that won't resolve isn't tried
    // at every status, and the minute counts from the step after the
    // one that tried, which may itself have taken a minute to fail.
    // The folder gone again at the minute's end, the try that fails
    // then stands twice as long: a mount that fails only by timing out
    // stalls each step that tries it.
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let mut soon = Vec::new();
    for seconds in [90_u32, 145, 150, 155, 270] {
        if seconds == 150 {
            fs::remove_file(&link).unwrap();
        }
        guard
            .step(&after(start, f64::from(seconds)), &CALM)
            .unwrap();
        soon.push(told(&home));
        if seconds == 150 {
            std::os::unix::fs::symlink(&cache, &link).unwrap();
        }
    }
    guard.step(&after(start, 275.0), &CALM).unwrap();
    assert_eq!(
        (soon, told(&home), home.memory()["unrun_why"]["gc"].as_str()),
        (
            vec![Some(held.clone()); 5],
            Some(NO_KEEP_NOW.to_owned()),
            Some(held.as_str())
        ),
        "a hold that couldn't be judged was judged again inside its minute or the two after \
         a second try, never, or by a survey"
    );
}

/// A hold that can't be judged stands twice as long after each try in
/// a row that fails, to half an hour and no longer: doubling without
/// end, a folder back after a day away was told as held for a day
/// more. Each try's span counts from the first step after it, however
/// many statuses the step that tried makes.
#[test]
fn a_hold_that_cant_be_judged_is_tried_each_half_hour_at_the_longest() {
    let Rested {
        home,
        cache,
        link,
        state,
        kept,
        start,
        mut guard,
    } = a_keeps_hold_on_a_rested_disk();
    let told = |home: &Home| home.status()["wont_run"]["gc"].as_str().map(str::to_owned);
    fs::remove_file(&link).unwrap();
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    // Each try fails, the folder gone; the folder is back for one step
    // a second inside the span the try stands, which mustn't judge it.
    let spans = [60.0, 120.0, 240.0, 480.0, 960.0, 1800.0, 1800.0];
    let mut tried = 80.0;
    let mut inside = Vec::new();
    for span in spans {
        for seconds in [tried, tried + 5.0] {
            guard.step(&after(start, seconds), &CALM).unwrap();
            // A step makes its status more than once, each at its tick,
            // and one made again at the step that tried starts no span.
            _ = guard.status(start + seconds);
        }
        std::os::unix::fs::symlink(&cache, &link).unwrap();
        guard
            .step(&after(start, tried + 4.0 + span), &CALM)
            .unwrap();
        inside.push(told(&home));
        fs::remove_file(&link).unwrap();
        tried += 5.0 + span;
    }
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    guard.step(&after(start, tried), &CALM).unwrap();
    let held = held_by(&kept);
    assert_eq!(
        (
            inside,
            told(&home),
            home.memory()["unrun_why"]["gc"].as_str()
        ),
        (
            vec![Some(held.clone()); spans.len()],
            Some(NO_KEEP_NOW.to_owned()),
            Some(held.as_str())
        ),
        "a hold that couldn't be judged wasn't tried at spans of {spans:?} seconds, each from \
         the step after its try, or a survey judged it"
    );
}

/// A wall clock set back leaves a hold that can't be judged its span,
/// counted from the step that finds the clock so: a time before the
/// span began read as the span waited out, so the folder was tried at
/// that step, a stall on a mount that fails by timing out, and a try
/// that failed stood twice as long with nothing waited.
#[test]
fn a_clock_set_back_leaves_an_unjudged_hold_its_span() {
    let Rested {
        home: _home,
        cache,
        link,
        state,
        kept,
        start,
        mut guard,
    } = a_keeps_hold_on_a_rested_disk();
    // The folder and the keep gone, a try fails and stands a minute
    // from the step after it.
    fs::remove_file(&link).unwrap();
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    for seconds in [80.0, 85.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    // The folder back, the clock is set an hour back: a try would
    // judge the hold.
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let told = |seconds: f64| guard.status(start + seconds).wont_run.get("gc").cloned();
    let inside = [told(-3600.0), told(-3545.0)];
    let held = held_by(&kept);
    assert_eq!(
        (inside, told(-3539.0)),
        (
            [Some(held.clone()), Some(held)],
            Some(NO_KEEP_NOW.to_owned())
        ),
        "a clock set back tried an unjudged hold inside its minute, or the hold wasn't \
         judged a minute on from the step that found the clock set back"
    );
}

/// What `a_keeps_hold_on_a_rested_disk` made: the home, the folder the
/// command `gc` clears and the link it reaches it by, the state folder,
/// the folder kept inside the first, when the guard started, and the
/// guard.
struct Rested {
    home: Home,
    cache: std::path::PathBuf,
    link: std::path::PathBuf,
    state: std::path::PathBuf,
    kept: std::path::PathBuf,
    start: f64,
    guard: disk_guard::daemon::Guard,
}

/// A command on a nearly full disk that a keep holds, reaching its
/// folder by a link, two surveys on: they took nothing, which rests
/// the disk six hours, so none judges the command in what follows.
fn a_keeps_hold_on_a_rested_disk() -> Rested {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let mut config = nearly_full(&home);
    let source = band_run(&home.root.join("ran"), &link, false);
    config.sources.insert("gc".to_owned(), source);
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(config);
    for seconds in [0.0, 70.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    Rested {
        home,
        cache,
        link,
        state,
        kept,
        start,
        guard,
    }
}

/// A survey that says another keep of a command whose hold couldn't be
/// judged has the status judge it afresh: a survey leaves such a hold
/// standing, told as the memory had it when its try failed, and told
/// so still it named a keep the memory no longer says.
#[test]
fn another_keep_said_of_an_unjudged_hold_is_told_at_its_survey() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    fs::create_dir_all(home.root.join("other/x")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let other = home.root.join("other").canonicalize().unwrap();
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let mut config = nearly_full(&home);
    let source = band_run(&home.root.join("ran"), &link, false);
    config.sources.insert("gc".to_owned(), source);
    let state = home.root.join("state");
    let start = wall().floor();
    for kept in [cache.join("inner"), other.join("x")] {
        keep(&state, &kept, "the only copies", start).unwrap();
    }
    let mut guard = home.guard(config);
    // Two surveys that take nothing rest the disk six hours.
    for seconds in [0.0, 70.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    // The folder gone and a keep made elsewhere, two tries fail, the
    // second standing two minutes from 21660.
    fs::remove_file(&link).unwrap();
    keep(&state, &home.root.join("elsewhere"), "unrelated", start).unwrap();
    for seconds in [21_590.0, 21_595.0, 21_656.0, 21_660.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    let told = |home: &Home| home.status()["wont_run"]["gc"].as_str().map(str::to_owned);
    let unjudged = told(&home);
    // The command's folder lies in the other kept one by the survey the
    // six hours bring, inside those two minutes.
    std::os::unix::fs::symlink(&other, &link).unwrap();
    guard.step(&after(start, 21_700.0), &CALM).unwrap();
    let now = held_by(&other.join("x"));
    assert_eq!(
        (
            unjudged,
            home.memory()["unrun_why"]["gc"].as_str(),
            told(&home)
        ),
        (
            Some(held_by(&cache.join("inner"))),
            Some(now.as_str()),
            Some(now.clone())
        ),
        "a hold that couldn't be judged wasn't told as the memory had it, no survey said \
         the other keep of it, or the status went on naming the first"
    );
}

/// A survey of other commands leaves a hold that can't be judged as
/// it stands: each survey that rests what it didn't offer dropped what
/// the status had judged, so on a machine whose producers are heard
/// through the day a folder on a mount that fails only by timing out
/// was tried at every survey's step, and stood twice as long after
/// each however little of its span it had waited. The folder is back
/// by the survey, so a try at its step would judge the hold.
#[test]
fn a_survey_of_other_commands_leaves_an_unjudged_hold_standing() {
    let (kept, told) = unjudged_through_a_survey(Beside::Offered);
    let held = held_by(&kept);
    assert_eq!(
        told,
        Surveyed {
            ran: (1, 1),
            inside: Some(held.clone()),
            ended: Some(NO_KEEP_NOW.to_owned()),
            memory: (Some(held), None),
        },
        "a survey of another command tried an unjudged hold inside its span, never ran, or \
         the hold wasn't judged at its span's end or was judged by a survey"
    );
}

/// The same when the survey changes what is said of the other command,
/// here rested for its folder: its survey dropped what the status had
/// judged, and the status judged every hold again when any command's
/// reason changed, either of which tried the unjudged one at that step
/// and began its tries from a minute again.
#[test]
fn a_reason_said_of_another_command_leaves_an_unjudged_hold_standing() {
    let (kept, told) = unjudged_through_a_survey(Beside::FolderGone);
    let held = held_by(&kept);
    assert_eq!(
        told,
        Surveyed {
            ran: (1, 0),
            inside: Some(held.clone()),
            ended: Some(NO_KEEP_NOW.to_owned()),
            memory: (Some(held), Some("its folder gone".to_owned())),
        },
        "a reason said of another command tried an unjudged hold inside its span, the \
         other wasn't rested for its folder, or the hold wasn't judged at its span's end"
    );
}

/// The same when the other command is held by a keep too, and its
/// survey says another keep of it: a comparison of every keep's hold
/// together tried the unjudged one at that step. The memory says the
/// other's new keep.
#[test]
fn another_keep_said_of_a_command_beside_leaves_an_unjudged_hold_standing() {
    let (kept, told) = unjudged_through_a_survey(Beside::AnotherKeep);
    let held = held_by(&kept);
    let third = kept.parent().unwrap().parent().unwrap().join("third/z");
    assert_eq!(
        told,
        Surveyed {
            ran: (1, 0),
            inside: Some(held.clone()),
            ended: Some(NO_KEEP_NOW.to_owned()),
            memory: (Some(held), Some(held_by(&third))),
        },
        "another keep said of a command beside tried an unjudged hold inside its span, the \
         other's survey didn't say its new keep, or the hold wasn't judged at its span's end"
    );
}

/// What the producer beside the held command meets at its survey: it
/// is offered and runs, its folder is gone, or its folder, kept since
/// its run, lies by then in another kept one.
#[derive(Clone, Copy, PartialEq)]
enum Beside {
    Offered,
    FolderGone,
    AnotherKeep,
}

/// What `unjudged_through_a_survey` saw: the other command's runs
/// before its survey and at it, what the status told of the held one
/// five seconds inside its span and at the span's end, and what the
/// memory says of the held command and of the other.
#[derive(Debug, PartialEq)]
struct Surveyed {
    ran: (usize, usize),
    inside: Option<String>,
    ended: Option<String>,
    memory: (Option<String>, Option<String>),
}

/// A command whose keep's hold can't be judged, its folder gone near
/// an hour on and its second try standing two minutes to 3740 seconds,
/// through a survey of the producer beside it at 3680, the folder back
/// by then: the kept folder and what was seen, the producer meeting
/// `beside` at its survey. The survey comes an hour or more on from
/// the first step, where the producer ran: one that never ran has
/// noted nothing of what it watches, so no look hears it.
fn unjudged_through_a_survey(beside: Beside) -> (PathBuf, Surveyed) {
    use disk_guard::config::Source;
    use disk_guard::units::Span;
    let home = Home::new();
    let (mut config, cache, link) = run_through_a_link(&home);
    // A producer beside it, heard once what it watches says something.
    let stamp = home.root.join("stamp");
    fs::write(&stamp, "").unwrap();
    let tidied = home.root.join("tidied");
    let beside_link = home.root.join("beside");
    std::os::unix::fs::symlink(home.root.join("other"), &beside_link).unwrap();
    config.sources.insert(
        "tidy".to_owned(),
        Source::Producer {
            command: crate::daemon::echo_ran(&tidied),
            path: beside_link.clone(),
            every: Some(Span(std::time::Duration::from_hours(6))),
            from: None,
            watch: vec![stamp.clone()],
            leaves_files: false,
            timeout: Span(std::time::Duration::from_secs(10)),
        },
    );
    let state = home.root.join("state");
    let kept = cache.join("inner");
    let start = wall().floor();
    keep(&state, &kept, "the only copies", start).unwrap();
    let mut guard = home.guard(config);
    // Two surveys that take nothing rest the disk six hours, so no
    // whole survey judges the command in what follows. The producer
    // runs at the first, and the second says the keep that holds it.
    guard.step(&after(start, 0.0), &CALM).unwrap();
    if beside == Beside::AnotherKeep {
        let root = cache.parent().unwrap();
        for folder in ["other/x", "third/z"] {
            fs::create_dir_all(root.join(folder)).unwrap();
            keep(&state, &root.join(folder), "its own", start).unwrap();
        }
    }
    guard.step(&after(start, 70.0), &CALM).unwrap();
    let told = |home: &Home| home.status()["wont_run"]["gc"].as_str().map(str::to_owned);
    fs::remove_file(&link).unwrap();
    assert!(unkeep(&state, &kept).unwrap(), "the keep wasn't there");
    // Two tries fail, each with the step after it: the first stands a
    // minute from 3555, the second two from 3620.
    for seconds in [3550.0, 3555.0, 3615.0, 3620.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    // The folder back, the producer is heard an hour on from its run
    // and surveyed, at the owners' look a minute on from the last.
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    fs::write(&stamp, "a version").unwrap();
    match beside {
        Beside::Offered => {}
        Beside::FolderGone => fs::remove_dir_all(home.root.join("other")).unwrap(),
        Beside::AnotherKeep => {
            fs::remove_file(&beside_link).unwrap();
            std::os::unix::fs::symlink(home.root.join("third"), &beside_link).unwrap();
        }
    }
    let before = runs(&tidied);
    for seconds in [3680.0, 3685.0] {
        guard.step(&after(start, seconds), &CALM).unwrap();
    }
    let ran = (before, runs(&tidied) - before);
    guard.step(&after(start, 3735.0), &CALM).unwrap();
    let inside = told(&home);
    guard.step(&after(start, 3740.0), &CALM).unwrap();
    let why = |name: &str| home.memory()["unrun_why"][name].as_str().map(str::to_owned);
    let seen = Surveyed {
        ran,
        inside,
        ended: told(&home),
        memory: (why("gc"), why("tidy")),
    };
    (kept, seen)
}

/// A kept folder's name that ends in a blank says which, whichever
/// blank it is: the terminal kit counts the braille blank and the
/// Hangul filler as blanks too, and a name ending in one read as the
/// name without it.
#[test]
fn a_kept_name_ending_in_any_blank_says_which() {
    for (name, said) in [
        ("/k/a ", r"/k/a\u{20}"),
        ("/k/a\u{2800}", r"/k/a\u{2800}"),
        ("/k/a\u{115f}", r"/k/a\u{115f}"),
    ] {
        let why = disk_guard::survey::held_by(std::path::Path::new(name), 0);
        assert!(
            why.ends_with(said),
            "a keep on {name:?} was said as {why:?}, the blank that ends it unsaid"
        );
    }
}

/// A producers' survey drops what the status judged, as a whole one
/// does: it finds the hold its memory has already, which changes
/// neither the memory nor the keeps, so what was judged while the
/// command's folder lay elsewhere stood past it.
#[test]
fn a_producers_survey_drops_what_the_status_judged_before_it() {
    let home = Home::new();
    let cache = home.root.join("cache");
    fs::create_dir_all(cache.join("inner")).unwrap();
    fs::create_dir_all(home.root.join("other")).unwrap();
    let cache = cache.canonicalize().unwrap();
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let (mut guard, due) = producer_heard(&home, &link);
    let state = home.root.join("state");
    let kept = cache.join("inner");
    keep(&state, &kept, "the only copies", due.wall).unwrap();
    guard.step(&due, &CALM).unwrap();
    let on = |seconds: f64| Tick {
        wall: due.wall + seconds,
        monotonic: due.monotonic + seconds,
        ..due.clone()
    };
    let told = |home: &Home| home.status()["wont_run"]["gc"].as_str().map(str::to_owned);
    let held = told(&home);
    // The link turned elsewhere and another keep made, the status
    // judges the keeps with the link as it is.
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(home.root.join("other"), &link).unwrap();
    keep(&state, &home.root.join("elsewhere"), "unrelated", due.wall).unwrap();
    guard.step(&on(5.0), &CALM).unwrap();
    let elsewhere = told(&home);
    // The link back, the producer is heard again an hour on.
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    guard.step(&on(3605.0), &CALM).unwrap();
    assert_eq!(
        (held, elsewhere, told(&home), runs(&home.root.join("ran"))),
        (
            Some(held_by(&kept)),
            Some(NO_KEEP_NOW.to_owned()),
            Some(held_by(&kept)),
            1
        ),
        "a producers' survey left what the status judged before it, or the command ran"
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
