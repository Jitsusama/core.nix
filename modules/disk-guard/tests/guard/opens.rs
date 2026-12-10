use crate::daemon::{CALM, Home, tick};
use crate::discover::file;
use crate::pool::{assert_on_btrfs, subvolume};
use disk_guard::clock::Tick;
use disk_guard::opens::{Seen, Watch};
use disk_guard::replaced::Uses;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

/// Everything the watch sees within `for`, once something has been seen.
fn seen(watch: &Watch, wanted: impl Fn(&[Seen]) -> bool, within: Duration) -> Vec<Seen> {
    let deadline = Instant::now() + within;
    let mut all = Vec::new();
    while Instant::now() < deadline && !wanted(&all) {
        all.extend(watch.wait(Duration::from_millis(100)).unwrap());
    }
    all
}

/// A watch. Where the kernel refuses this account one the guard works
/// without it, but these tests then fail, since a test that can't watch
/// proves nothing by passing.
pub(crate) fn watch() -> Watch {
    Watch::new().unwrap_or_else(|error| panic!("no fanotify here, which these tests need: {error}"))
}

#[test]
fn a_watch_answers_the_handle_of_the_folder_it_marked() {
    // The survey trusts a mark only while the folder there now has the
    // handle the watch answered, so the two must name a folder alike.
    let root = tempfile::tempdir().unwrap();
    let deps = root.path().join("deps");
    fs::create_dir(&deps).unwrap();
    let watch = watch();
    let marked = watch.watch(&deps).unwrap();
    assert_eq!(
        marked,
        disk_guard::opens::handle(&deps).unwrap(),
        "the watch answered a handle the survey wouldn't read of the folder it marked"
    );
    fs::remove_dir(&deps).unwrap();
    fs::create_dir(&deps).unwrap();
    assert_ne!(
        marked,
        disk_guard::opens::handle(&deps).unwrap(),
        "a folder made anew where the marked one stood has its handle"
    );
}

#[test]
fn another_process_opening_an_artifact_is_seen_by_its_path() {
    let root = tempfile::tempdir().unwrap();
    let deps = root.path().join("deps");
    let rlib = deps.join("libalpha-1111111111111111.rlib");
    file(&rlib, "built");
    let watch = watch();
    watch.watch(&deps).unwrap();
    let status = Command::new("cat").arg(&rlib).output().unwrap().status;
    assert!(status.success());
    let opened = Seen::Opened(rlib.clone());
    let all = seen(&watch, |all| all.contains(&opened), Duration::from_secs(5));
    assert!(all.contains(&opened), "{all:?}");
}

#[test]
fn the_guards_own_opens_and_unwatched_ones_are_not_seen() {
    let root = tempfile::tempdir().unwrap();
    let deps = root.path().join("deps");
    let elsewhere = root.path().join("elsewhere/libbeta-2222222222222222.rlib");
    file(&deps.join("libalpha-1111111111111111.rlib"), "built");
    file(&elsewhere, "built");
    let watch = watch();
    watch.watch(&deps).unwrap();
    fs::read(deps.join("libalpha-1111111111111111.rlib")).unwrap();
    Command::new("cat").arg(&elsewhere).output().unwrap();
    // Then one it does see, so the wait has an end that proves it read.
    let marker = deps.join("libgamma-3333333333333333.rlib");
    file(&marker, "built");
    Command::new("cat").arg(&marker).output().unwrap();
    let opened = Seen::Opened(marker.clone());
    let all = seen(&watch, |all| all.contains(&opened), Duration::from_secs(5));
    assert_eq!(all, vec![opened]);
}

#[test]
fn opens_beyond_what_the_queue_holds_are_told_as_lost() {
    let root = tempfile::tempdir().unwrap();
    let deps = root.path().join("deps");
    fs::create_dir(&deps).unwrap();
    // An account's queue holds 16,384 events before it drops the rest, and
    // opens of one file merge into one event, so each open is of its own.
    let make = "seq 1 20000 | sed 's/^/lib/; s/$/.rlib/' | xargs touch";
    let run = |script: &str| {
        let ran = Command::new("sh")
            .args(["-c", script])
            .current_dir(&deps)
            .status();
        assert!(ran.unwrap().success(), "{script}");
    };
    run(make);
    let watch = watch();
    watch.watch(&deps).unwrap();
    run("find . -name '*.rlib' -exec cat {} +");
    let all = seen(
        &watch,
        |all| all.contains(&Seen::Lost),
        Duration::from_secs(5),
    );
    assert!(all.contains(&Seen::Lost), "{} seen, none lost", all.len());
}

#[test]
#[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't: \
            run with --ignored and TMPDIR on a Btrfs folder"]
fn opens_in_builds_of_two_subvolumes_are_both_seen() {
    // A group marks under one filesystem id, and each subvolume has its
    // own, so on 26 November 40 build folders an hour went unmarked with
    // EXDEV, their builds dated by the hour rather than their opens.
    let root = tempfile::tempdir().unwrap();
    assert_on_btrfs(root.path());
    let watch = watch();
    let mut opened = Vec::new();
    for name in ["one", "two"] {
        subvolume(root.path(), name);
        let deps = root.path().join(name).join("deps");
        let rlib = deps.join("libalpha-1111111111111111.rlib");
        file(&rlib, "built");
        if let Err(error) = watch.watch(&deps) {
            panic!("the build in subvolume {name} wasn't marked: {error}");
        }
        opened.push(Seen::Opened(rlib));
    }
    for open in &opened {
        let Seen::Opened(path) = open else {
            unreachable!("only opens were kept")
        };
        Command::new("cat").arg(path).output().unwrap();
    }
    let all = seen(
        &watch,
        |all| opened.iter().all(|open| all.contains(open)),
        Duration::from_secs(5),
    );
    assert!(
        opened.iter().all(|open| all.contains(open)),
        "an open in one subvolume's build went unseen: {all:?}"
    );
    assert_eq!(
        watch.groups(),
        2,
        "two subvolumes' builds weren't heard through a group each"
    );
}

#[test]
#[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't: \
            run with --ignored and TMPDIR on a Btrfs folder"]
fn a_watch_makes_no_group_past_its_most() {
    // Every work tree is a subvolume, so a watch keeps to half the groups
    // the account may hold and leaves its other programs room.
    let root = tempfile::tempdir().unwrap();
    assert_on_btrfs(root.path());
    let watch = watch();
    let most = Watch::most();
    for n in 0..most {
        let name = format!("tree-{n}");
        subvolume(root.path(), &name);
        if let Err(error) = watch.watch(&root.path().join(&name)) {
            panic!("subvolume {n}, within the most, wasn't marked: {error}");
        }
    }
    subvolume(root.path(), "past");
    let refused = watch.watch(&root.path().join("past"));
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.to_string().contains(&format!("past the {most}"))),
        "a subvolume past the most was answered {refused:?}"
    );
    assert_eq!(watch.groups(), most, "a group was made past the most");
    watch
        .watch(&root.path().join("tree-0"))
        .expect("a folder under an id already marked was refused once the most was reached");
    // An empty subvolume goes as a folder does, and with it the only
    // folder its group watched, so the next id takes its place.
    fs::remove_dir(root.path().join("tree-1")).unwrap();
    if let Err(error) = watch.watch(&root.path().join("past")) {
        panic!("a subvolume wasn't marked once one marked before had gone: {error}");
    }
    assert_eq!(
        watch.groups(),
        most,
        "the gone subvolume's group wasn't given back for the next"
    );
}

#[test]
fn a_watch_within_a_share_claims_no_id_past_it_but_joins_one_claimed() {
    // Scratch claims groups only within its share, so builds keep the rest,
    // yet a scratch folder under an id builds already claimed still joins
    // their group, costing none.
    let root = tempfile::tempdir().unwrap();
    let (built, scratch) = (root.path().join("built"), root.path().join("scratch"));
    fs::create_dir(&built).unwrap();
    fs::create_dir(&scratch).unwrap();
    let watch = watch();
    let refused = watch.watch_within(&scratch, 0);
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.to_string().contains("past the 0 it may claim")),
        "a folder needing a new id was answered {refused:?} with a share of none"
    );
    watch.watch(&built).expect("a build folder wasn't marked");
    watch
        .watch_within(&scratch, 0)
        .expect("a folder under an id already claimed was refused for a share of none");
    assert_eq!(watch.groups(), 1, "joining a claimed id made a group");
}

#[test]
fn a_watch_on_what_is_not_a_directory_is_refused() {
    let watch = watch();
    assert!(watch.watch(Path::new("/nonexistent/deps")).is_err());
}

#[test]
fn a_folder_the_watch_forgot_is_watched_only_from_its_next_mark() {
    // What was opened in it between the two went unheard, so no build in
    // it is taken as watched, and unopened, from before the second.
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    let mut guard = home.guard(config);
    guard.listen(std::sync::Arc::new(watch()));
    let watched = |guard: &mut disk_guard::daemon::Guard, wall: f64| {
        guard.step(&Tick { wall, ..tick() }, &CALM).unwrap();
        let kept: Uses = disk_guard::state::load(&home.root.join("state/uses.json"))
            .unwrap()
            .unwrap_or_default();
        kept.watched.get(&deps).copied()
    };
    let began = tick().wall;
    let first = watched(&mut guard, began).expect("a build's deps, watched from its first mark");
    // Made anew at its path, as a clean and a build leave it: the mark
    // went with the folder it was on, which the next hour's walk finds.
    let aside = deps.with_file_name("deps-before");
    fs::rename(&deps, &aside).unwrap();
    fs::rename(&aside, &deps).unwrap_or_else(|error| panic!("{error}"));
    fs::remove_dir_all(&deps).unwrap();
    fs::create_dir(&deps).unwrap();
    let again = watched(&mut guard, began + 3700.0).expect("the deps made anew, watched again");
    assert!(
        again > first,
        "a folder forgotten and marked again counted as watched throughout: {first} then {again}"
    );
}
