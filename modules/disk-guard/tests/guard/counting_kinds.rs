//! The machine's guard counting disks of more than one kind by night:
//! which nights end without a word, which say that nothing was counted,
//! and which root each disk is counted through. Linux only, as the
//! cases beside these are.

use crate::counting_by_night::{
    ELSEWHERE, NIGHT, PATIENCE, also, begins, declaring, found, heard_only, hearing, still, until,
};
use crate::daemon::{Home, walks};
use disk_guard::accounting::{Counted, kept};
use disk_guard::config::{Class, Config, Scope};
use disk_guard::counting::said::{NOTHING_COUNTED, another_kind};
use disk_guard::daemon::{Counter, Guard};
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[test]
fn a_disk_of_another_kind_is_passed_over_with_nothing_journalled_for_it() {
    let home = Home::new();
    let mut config = declaring(&home);
    // First by its name, so the disk after it shows the count went on.
    also(&mut config, "a first", std::path::Path::new(ELSEWHERE));
    let mut guard = home.guard(config);
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        if root.starts_with(ELSEWHERE) {
            return Err(another_kind(root));
        }
        found(root)
    });
    guard.count_with(counter);
    still(&mut guard);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walks = walks(&home, "account");
    assert_eq!(walks.len(), 1, "one line, for the disk counted: {walks:?}");
    assert_eq!(walks[0].get("cut_short"), None, "which ran through");
    assert_eq!(kept(&home.root.join("state")).len(), 1, "and is kept");
    heard_only(&heard, &[]);
}

#[test]
fn a_machine_whose_disks_are_all_of_another_kind_ends_each_night_without_a_word() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let asked = Arc::new(AtomicUsize::new(0));
    let noted = Arc::clone(&asked);
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        noted.fetch_add(1, Ordering::Relaxed);
        Err(another_kind(root))
    });
    guard.count_with(counter);
    still(&mut guard);
    let heard = hearing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    // Until the count that ended is taken up, which begins no other.
    let began = test_pace::Timed::start();
    while begins(&mut guard, NIGHT) {
        assert!(began.within(PATIENCE), "{}", began.said(PATIENCE));
        std::thread::yield_now();
    }
    let tried = asked.load(Ordering::Relaxed);
    assert_eq!(tried, 1, "not tried again this night");
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is journalled");
    // No line names a mend, since none mends a disk of another kind.
    heard_only(&heard, &[]);
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

/// A guard of `config` whose counter answers each root as `by` has
/// it, with what it hears and each root it was asked through.
type Asked = Arc<Mutex<Vec<std::path::PathBuf>>>;
fn answering(
    home: &Home,
    config: Config,
    by: impl Fn(&std::path::Path) -> std::io::Result<Option<Counted>> + Send + Sync + 'static,
) -> (Guard, Arc<Mutex<Vec<String>>>, Asked) {
    let mut guard = home.guard(config);
    let asked = Asked::default();
    let noted = Arc::clone(&asked);
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        noted.lock().unwrap().push(root.to_owned());
        by(root)
    });
    guard.count_with(counter);
    still(&mut guard);
    let heard = hearing(&mut guard);
    (guard, heard, asked)
}

#[test]
fn a_disk_of_another_kind_keeps_no_night_silent_that_lost_a_disk_a_count_reads() {
    // Beside a disk whose count failed.
    let home = Home::new();
    let mut config = declaring(&home);
    also(&mut config, "a first", std::path::Path::new(ELSEWHERE));
    let (mut guard, heard, _) = answering(&home, config.clone(), |root| {
        if root.starts_with(ELSEWHERE) {
            return Err(another_kind(root));
        }
        Err(std::io::Error::other("the tree wouldn't read"))
    });
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    heard_only(&heard, &["the tree wouldn't read", NOTHING_COUNTED]);
    // Beside a root on no disk, as one whose disk isn't mounted yet.
    let home = Home::new();
    let mut config = elsewhere(&home);
    also(&mut config, "not there", &home.root.join("not mounted yet"));
    let (mut guard, heard, asked) = answering(&home, config, |root| Err(another_kind(root)));
    until(&mut guard, NIGHT, &|| !heard.lock().unwrap().is_empty());
    heard_only(&heard, &[NOTHING_COUNTED]);
    assert_eq!(
        asked.lock().unwrap().len(),
        1,
        "the one disk there is tried"
    );
    // Beside a link in a root's place, which may lead to such a disk.
    let home = Home::new();
    let mut config = elsewhere(&home);
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&home.root, &link).unwrap();
    also(&mut config, "linked", &link);
    let (mut guard, heard, _) = answering(&home, config, |root| Err(another_kind(root)));
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    heard_only(&heard, &["is reached through a link", NOTHING_COUNTED]);
    // And where no class has a root, so no disk is tried at all.
    let home = Home::new();
    let mut config = elsewhere(&home);
    config.account.classes.clear();
    let rootless = Class::default();
    config
        .account
        .classes
        .insert("rootless".to_owned(), rootless);
    let (mut guard, heard, asked) = answering(&home, config, |root| Err(another_kind(root)));
    until(&mut guard, NIGHT, &|| !heard.lock().unwrap().is_empty());
    heard_only(&heard, &[NOTHING_COUNTED]);
    assert_eq!(asked.lock().unwrap().len(), 0, "no disk is tried");
}

/// A machine's config whose one class is rooted on a disk of another
/// kind, counted at any hour.
fn elsewhere(home: &Home) -> Config {
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    also(&mut config, "a first", std::path::Path::new(ELSEWHERE));
    config
}

#[test]
fn a_call_the_kernel_doesnt_offer_within_a_count_is_a_count_that_failed_and_says_so() {
    let home = Home::new();
    let (mut guard, heard, _) = answering(&home, declaring(&home), |_| {
        // What a call a filter refuses as unimplemented comes back as:
        // the kind a disk of another kind has, without its word.
        Err(std::io::Error::from_raw_os_error(libc::ENOSYS))
    });
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    heard_only(&heard, &["tried again tomorrow", NOTHING_COUNTED]);
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk["cut_short"], true, "and it is journalled: {walk}");
}

#[test]
fn a_disk_is_counted_through_the_first_root_there_as_its_own_count_begins() {
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    let (gone, stays) = (home.root.join("gone"), home.root.join("stays"));
    fs::create_dir(&gone).unwrap();
    fs::create_dir(&stays).unwrap();
    // By their names: the disk of another kind, then this one's roots.
    also(&mut config, "a first", std::path::Path::new(ELSEWHERE));
    also(&mut config, "b gone", &gone);
    also(&mut config, "c stays", &stays);
    let removed = gone.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root.starts_with(ELSEWHERE) {
            // Its owner removes the next disk's first root while the
            // disk before it is counted.
            fs::remove_dir(&removed).unwrap();
            return Err(another_kind(root));
        }
        found(root)
    });
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let asked = asked.lock().unwrap();
    let each = [std::path::PathBuf::from(ELSEWHERE), stays];
    assert_eq!(
        *asked, each,
        "through the root that is there, not the one gone"
    );
    heard_only(&heard, &[]);
    assert_eq!(kept(&home.root.join("state")).len(), 1, "and it is kept");
}
