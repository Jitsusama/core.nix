//! A project's folder made while the watch runs is still watched at once,
//! by the two roads a making is heard on, and a batch heard anywhere else
//! lists nothing.

use super::super::{Watches, written_in};
use super::*;
use rustix::fs::inotify::{self, CreateFlags};

/// A watch that answers at once where it has heard nothing.
fn watching() -> Watches {
    Watches::new(inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).unwrap())
}

/// Everything the watch has heard, taken a batch at a time as its thread
/// takes it, each batch handed to `projects`.
fn heard_all(watches: &Watches, projects: &mut Projects) -> Vec<PathBuf> {
    let mut buffer = [std::mem::MaybeUninit::<u8>::uninit(); 8192];
    let mut events = inotify::Reader::new(&watches.fd, &mut buffer);
    let mut all = Vec::new();
    while let Some(touched) = written_in(&mut events, watches) {
        projects.heard(&touched, watches);
        all.extend(touched);
    }
    all.sort();
    all.dedup();
    all
}

// A folder made in a root is a write the root's own watch hears, and
// that batch alone lists the root again: a log written in a project's
// folder, which is nearly every batch there is, lists nothing.
#[test]
fn a_project_made_while_the_watch_runs_is_found_by_its_root_s_batch() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let (one, two) = (root.join("one"), root.join("two"));
    std::fs::create_dir(&one).unwrap();
    let watches = watching();
    let mut projects = Projects::under(vec![root.clone()]);
    watches.follow(projects.all());
    assert!(
        watches.follows(&one),
        "a project there at the start isn't watched"
    );
    for log in ["a", "b", "c"] {
        std::fs::write(one.join(log), "{}\n").unwrap();
        assert_eq!(
            heard_all(&watches, &mut projects),
            std::slice::from_ref(&one)
        );
    }
    assert_eq!(
        projects.listed, 1,
        "a log written in a project listed the root again"
    );
    std::fs::create_dir(&two).unwrap();
    assert_eq!(
        heard_all(&watches, &mut projects),
        [root],
        "the root's watch didn't hear a folder made in it"
    );
    assert_eq!(
        projects.listed, 2,
        "a folder made in the root didn't list it again"
    );
    assert!(
        watches.follows(&two),
        "a project made while the watch ran isn't watched"
    );
    std::fs::write(two.join("a"), "{}\n").unwrap();
    assert_eq!(
        heard_all(&watches, &mut projects),
        [two],
        "the new project's first log wasn't heard"
    );
    assert_eq!(
        projects.listed, 2,
        "the new project's log listed the root again"
    );
}

// The kernel drops what it can't queue, a folder's making among it, and
// says only that it did: the roots are listed again on that word.
#[test]
fn a_project_made_while_the_watch_runs_is_found_by_the_overflow() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let (one, missed) = (root.join("one"), root.join("missed"));
    std::fs::create_dir(&one).unwrap();
    let watches = watching();
    let mut projects = Projects::under(vec![root]);
    watches.follow(projects.all());
    let queued: usize = std::fs::read_to_string("/proc/sys/fs/inotify/max_queued_events")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    // Each file made is two events, its making and its closing, so the
    // queue is full before the folder is made and its making is dropped.
    for number in 0..=queued / 2 {
        std::fs::File::create(one.join(number.to_string())).unwrap();
    }
    std::fs::create_dir(&missed).unwrap();
    let heard = heard_all(&watches, &mut projects);
    assert_eq!(
        heard,
        [PathBuf::from("/"), one],
        "the overflow wasn't heard, or the folder's making was"
    );
    assert_eq!(
        projects.listed, 2,
        "an overflow didn't list the root again once"
    );
    assert!(
        watches.follows(&missed),
        "a project made in an overflow isn't watched"
    );
}
