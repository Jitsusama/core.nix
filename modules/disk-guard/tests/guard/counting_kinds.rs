//! The machine's guard counting disks of more than one kind by night:
//! which nights end without a word, which say that nothing was counted,
//! and which root each disk is counted through. Linux only, as the
//! cases beside these are.

use crate::counting_by_night::{
    ELSEWHERE, NIGHT, also, begins, declaring, found, heard_only, hearing, hearing_all, still,
    until,
};
use crate::daemon::{Home, walks};
use disk_guard::accounting::{Counted, kept};
use disk_guard::config::{Class, Config, Scope};
use disk_guard::counting::said::{NOTHING_COUNTED, another_kind};
use disk_guard::daemon::{Counter, Guard, Lost, Placing};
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
    let (heard, asked) = refusing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    taken_up(&mut guard);
    let tried = asked.load(Ordering::Relaxed);
    assert_eq!(tried, 1, "not tried again this night");
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is journalled");
    // No line names a mend, since none mends a disk of another kind.
    heard_only(&heard, &[]);
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

/// Has `guard`, held still, answer each root as on a disk of another
/// kind, and gives what it hears from then on and how many roots it
/// was asked through.
fn refusing(guard: &mut Guard) -> (Arc<Mutex<Vec<String>>>, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let noted = Arc::clone(&asked);
    let counter: Counter = Arc::new(move |root, _, _, _, _| {
        noted.fetch_add(1, Ordering::Relaxed);
        Err(another_kind(root))
    });
    guard.count_with(counter);
    still(guard);
    (hearing(guard), asked)
}

/// Each root a guard's counter was asked through.
pub(crate) type Asked = Arc<Mutex<Vec<std::path::PathBuf>>>;

/// A guard of `config` whose counter answers each root as `by` has
/// it, with what it hears and each root it was asked through. A root
/// on no disk, or a link, lies where a count reads, whatever the disk
/// the case runs on.
pub(crate) fn answering(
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
    let read: Lost = Arc::new(|_| true);
    guard.count_lost_with(read);
    still(&mut guard);
    let heard = hearing(&mut guard);
    (guard, heard, asked)
}

/// Steps `guard` until the count that ended is taken up, which begins
/// no other this night.
#[track_caller]
pub(crate) fn taken_up(guard: &mut Guard) {
    taken_up_at(guard, NIGHT);
}

#[test]
fn a_disk_of_another_kind_keeps_no_night_silent_whose_other_disk_failed() {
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
}

#[test]
fn a_root_on_no_disk_where_a_count_reads_keeps_no_night_silent() {
    // As one whose disk isn't mounted yet.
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
}

#[test]
fn a_link_in_a_root_s_place_where_a_count_reads_keeps_no_night_silent() {
    // It may lead to a disk a count reads.
    let home = Home::new();
    let mut config = elsewhere(&home);
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&home.root, &link).unwrap();
    also(&mut config, "linked", &link);
    let (mut guard, heard, _) = answering(&home, config, |root| Err(another_kind(root)));
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    heard_only(&heard, &["is reached through a link", NOTHING_COUNTED]);
}

#[test]
fn a_night_with_no_root_to_count_through_says_that_nothing_was_counted() {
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

#[test]
fn roots_a_machine_never_made_on_disks_of_another_kind_leave_its_nights_silent() {
    // A machine with no disk a count reads, declaring what a module
    // declares for every machine: a folder nobody made, and a link.
    let home = Home::new();
    let mut config = elsewhere(&home);
    also(&mut config, "never made", &home.root.join("go/pkg/mod"));
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&home.root, &link).unwrap();
    also(&mut config, "linked", &link);
    let (mut guard, heard, asked) = answering(&home, config, |root| Err(another_kind(root)));
    let nowhere: Lost = Arc::new(|_| false);
    guard.count_lost_with(nowhere);
    until(&mut guard, NIGHT, &|| asked.lock().unwrap().len() == 1);
    taken_up(&mut guard);
    // The link is said once, as on any machine; no night names a mend.
    heard_only(&heard, &["is reached through a link"]);
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is journalled");
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

#[test]
fn roots_declared_and_none_on_a_disk_leave_a_machine_no_count_reads_silent() {
    // No disk is tried, where the machine declares only a folder nobody
    // made and a link, and neither lies where a count reads.
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    also(&mut config, "never made", &home.root.join("go/pkg/mod"));
    let link = home.root.join("link");
    std::os::unix::fs::symlink(&home.root, &link).unwrap();
    also(&mut config, "linked", &link);
    let (mut guard, heard, asked) = answering(&home, config, |root| Err(another_kind(root)));
    let looked = Arc::new(AtomicUsize::new(0));
    let noted = Arc::clone(&looked);
    let nowhere: Lost = Arc::new(move |_| {
        noted.fetch_add(1, Ordering::Relaxed);
        false
    });
    guard.count_lost_with(nowhere);
    // Both roots are asked where they lie as the night's last look ends.
    until(&mut guard, NIGHT, &|| looked.load(Ordering::Relaxed) == 2);
    taken_up(&mut guard);
    heard_only(&heard, &["is reached through a link"]);
    assert_eq!(asked.lock().unwrap().len(), 0, "no disk is tried");
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

#[test]
fn a_root_that_names_a_new_disk_at_each_look_is_asked_through_once_a_night() {
    // What whoever owns a folder above a root can do with a mount of
    // their own: the first root names a disk never seen until its count
    // is asked, and the next root's disk from then on.
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    let (shifting, steady) = (home.root.join("shifting"), home.root.join("steady"));
    fs::create_dir(&shifting).unwrap();
    fs::create_dir(&steady).unwrap();
    also(&mut config, "a shifting", &shifting);
    also(&mut config, "b steady", &steady);
    // It names the disk never seen until it is counted through.
    let turned = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (refused, turns) = (shifting.clone(), Arc::clone(&turned));
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root == refused {
            turns.store(true, Ordering::Relaxed);
            return Err(std::io::Error::other("the tree wouldn't read"));
        }
        found(root)
    });
    let aimed = shifting.clone();
    let placing: Placing = Arc::new(move |root| {
        let unseen = root == aimed && !turned.load(Ordering::Relaxed);
        Ok(Some(if unseen { OWN } else { REST }))
    });
    guard.count_placed_with(placing);
    until(&mut guard, NIGHT, &|| walks(&home, "account").len() > 1);
    taken_up(&mut guard);
    // Its second disk is counted through the root after it, not
    // through it again and not passed over with it.
    assert_eq!(*asked.lock().unwrap(), [shifting, steady], "once each");
    heard_only(&heard, &["tried again tomorrow"]);
    assert_eq!(kept(&home.root.join("state")).len(), 1, "and it is kept");
}

#[test]
fn a_disk_is_done_by_what_its_count_kept_whichever_disk_the_look_named() {
    // A root aimed elsewhere between the look and its count: the count
    // keeps the disk it read, and the next root on that one isn't
    // asked to count it again.
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    let (aimed, sound) = (home.root.join("aimed"), home.root.join("sound"));
    fs::create_dir(&aimed).unwrap();
    fs::create_dir(&sound).unwrap();
    also(&mut config, "a aimed", &aimed);
    also(&mut config, "b sound", &sound);
    let (mut guard, heard, asked) = answering(&home, config, found);
    let looked = aimed.clone();
    let placing: Placing = Arc::new(move |root| {
        let real = disk_guard::pool::pool(root)?;
        Ok(Some(if root == looked { !real } else { real }))
    });
    guard.count_placed_with(placing);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    assert_eq!(*asked.lock().unwrap(), [aimed], "its disk is counted once");
    heard_only(&heard, &[]);
}

#[test]
fn a_root_that_is_none_to_count_through_leaves_its_disk_to_the_next_root_on_it() {
    use disk_guard::counting::said::apart;
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    let (refused, sound) = (home.root.join("refused"), home.root.join("sound"));
    fs::create_dir(&refused).unwrap();
    fs::create_dir(&sound).unwrap();
    also(&mut config, "a refused", &refused);
    let alone = config.clone();
    also(&mut config, "b sound", &sound);
    // As a file mounted from another disk is refused, by its own word.
    let unrooted = refused.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root == unrooted {
            return Err(apart(root));
        }
        found(root)
    });
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    assert_eq!(*asked.lock().unwrap(), [refused, sound], "then the next");
    heard_only(&heard, &["is left to another root on it by night"]);
    let said = heard.lock().unwrap()[0].clone();
    assert!(!said.contains("--count"), "a command that fails: {said}");
    let walked = walks(&home, "account");
    assert_eq!(
        walked.len(),
        1,
        "one line, for the disk counted: {walked:?}"
    );
    assert_eq!(kept(&home.root.join("state")).len(), 1, "and it is kept");
    // Alone on its disk, it is a night that counted nothing, and says so.
    let lone = Home::new();
    let (mut guard, heard, _) = answering(&lone, alone, move |root| Err(apart(root)));
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    heard_only(&heard, &["is left to another root", NOTHING_COUNTED]);
}

/// A machine's config of two classes, a folder each in its home, the
/// first counted through first, with the two folders.
pub(crate) fn two_roots(home: &Home) -> (Config, std::path::PathBuf, std::path::PathBuf) {
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    let (first, second) = (home.root.join("first"), home.root.join("second"));
    for (name, root) in [("a first", &first), ("b second", &second)] {
        fs::create_dir(root).unwrap();
        also(&mut config, name, root);
    }
    (config, first, second)
}

/// The two disks `on_its_own` has roots on: the one root's own, and
/// every other's. Neither is a number the disk a case runs on can
/// bear, a device's being 32 bits wide and a pool's having its top
/// bit set (`disk_guard::pool`): a count answered as of that disk is
/// done under neither, and ends no night for a disk held.
pub(crate) const OWN: u64 = (1 << 62) + 100;
pub(crate) const REST: u64 = (1 << 62) + 7;

/// What has `root`, and each root within it, on a disk of its own,
/// and every other root on one other. A counter beside it answers
/// through `found_on`, as of the disk this names.
pub(crate) fn on_its_own(root: &std::path::Path) -> Placing {
    let alone = root.to_owned();
    Arc::new(move |root| Ok(Some(if root.starts_with(&alone) { OWN } else { REST })))
}

/// What a count through `root` found, as of the disk `on_its_own`
/// names for it: `own`'s, or every other root's.
pub(crate) fn found_on(
    own: &std::path::Path,
    root: &std::path::Path,
) -> std::io::Result<Option<Counted>> {
    let mut counted = found(root)?;
    if let Some(counted) = counted.as_mut() {
        counted.disk = if root.starts_with(own) { OWN } else { REST };
    }
    Ok(counted)
}

/// As `taken_up`, of a count begun at `wall`.
#[track_caller]
pub(crate) fn taken_up_at(guard: &mut Guard, wall: f64) {
    let mut waited = crate::waiting::Waited::begun();
    while begins(guard, wall) {
        waited.pauses(|| "the count's thread to have ended".to_owned());
    }
}

#[test]
fn a_root_answered_as_on_a_disk_of_another_kind_leaves_the_disk_looked_at_to_its_next_root() {
    // A root aimed at a disk of another kind between the look and its
    // count: the disk the look named isn't done by that answer, which
    // is the one a night says nothing of.
    let home = Home::new();
    let (config, aimed, sound) = two_roots(&home);
    let off = aimed.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        if root == off {
            return Err(another_kind(root));
        }
        found(root)
    });
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    assert_eq!(*asked.lock().unwrap(), [aimed, sound], "then the next");
    let walked = walks(&home, "account");
    assert_eq!(walked.len(), 1, "for the disk counted: {walked:?}");
    assert_eq!(kept(&home.root.join("state")).len(), 1, "and it is kept");
    heard_only(&heard, &[]);
}

#[test]
fn each_root_on_a_disk_of_another_kind_is_asked_through_and_the_night_is_silent_all_the_same() {
    // What a root answers is all that says which disk it was on as
    // it was asked, so one answer doesn't pass its disk's other roots
    // over: each costs a look at its disk's kind, and no word.
    let home = Home::new();
    let (config, first, second) = two_roots(&home);
    let (mut guard, heard, asked) = answering(&home, config, |root| Err(another_kind(root)));
    until(&mut guard, NIGHT, &|| asked.lock().unwrap().len() == 2);
    taken_up(&mut guard);
    assert_eq!(*asked.lock().unwrap(), [first, second], "each, once");
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is journalled");
    heard_only(&heard, &[]);
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

#[test]
fn a_root_that_isnt_there_on_a_disk_of_another_kind_is_asked_of_the_folder_above_it() {
    // The guard's own question, of a disk no case runs on: a root that
    // isn't there lies where the nearest folder above it does, and
    // /proc is on no disk a count reads. A VM's disk shows the other
    // answer.
    heard_of_a_root_never_made(false, &[]);
}

/// Holds what a guard says of a night to `said` alone: one whose
/// roots are another disk's and one never made, on /proc, its one
/// count refused and taken up, walking by night where `walks`.
fn heard_of_a_root_never_made(walks: bool, said: &[&str]) {
    let home = Home::new();
    let mut config = elsewhere(&home);
    config.account.walks = walks;
    also(
        &mut config,
        "never made",
        std::path::Path::new("/proc/never/made"),
    );
    let mut guard = home.guard(config);
    let (heard, asked) = refusing(&mut guard);
    until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
    taken_up(&mut guard);
    heard_only(&heard, said);
}

// Where the night walks, /proc is a disk a count reads, so the same
// root never made may be all there is of one to count.
#[test]
fn a_root_that_isnt_there_on_a_disk_the_night_walks_keeps_no_night_silent() {
    heard_of_a_root_never_made(true, &[NOTHING_COUNTED]);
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

#[test]
fn a_disk_s_only_root_removed_during_the_night_is_a_night_that_counted_nothing() {
    let home = Home::new();
    let mut config = elsewhere(&home);
    let gone = home.root.join("gone");
    fs::create_dir(&gone).unwrap();
    also(&mut config, "b gone", &gone);
    let removed = gone.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| {
        // Its owner removes the next disk's one root while the disk
        // before it, of another kind, is counted.
        fs::remove_dir(&removed).unwrap();
        Err(another_kind(root))
    });
    until(&mut guard, NIGHT, &|| !heard.lock().unwrap().is_empty());
    // By the roots as the last look found them, not the night's first.
    heard_only(&heard, &[NOTHING_COUNTED]);
    let each = [std::path::PathBuf::from(ELSEWHERE)];
    assert_eq!(*asked.lock().unwrap(), each, "the root gone is not asked");
}

#[test]
fn a_count_that_failed_names_its_command_with_the_root_as_a_shell_reads_it() {
    let home = Home::new();
    let mut config = home.config("100%", "100%");
    config.scope = Scope::System;
    config.account.hours = None;
    // A name that would run as a command of its own, pasted as it is.
    let named = home.root.join("a; b");
    fs::create_dir(&named).unwrap();
    also(&mut config, "named", &named);
    let (mut guard, heard, _) = answering(&home, config, |_| {
        Err(std::io::Error::other("the tree wouldn't read"))
    });
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() > 1);
    let typed = format!("account --count '{}'`", named.display());
    heard_only(&heard, &[&typed, NOTHING_COUNTED]);
}

#[test]
fn a_real_count_of_a_disk_of_another_kind_says_so_by_its_own_word() {
    use disk_guard::cli::uncounted;
    use disk_guard::counting::said::is_another_kind;
    use terminal_kit::Exit;
    // /proc is no Btrfs disk on any machine, and the count's answer
    // for it is what the night's silence and the walk by hand turn on.
    let home = Home::new();
    let proc = std::path::Path::new("/proc");
    let classes = declaring(&home).account.classes;
    let state = home.root.join("state");
    let counted = disk_guard::counting::disk(proc, &classes, &[], &state, &|| false);
    let error = counted.map(|_| ()).unwrap_err();
    assert!(is_another_kind(&error), "by its payload: {error:?}");
    // A Btrfs disk whose trees are out of reach is answered the same
    // way, so a night passes it by as it does this one.
    let unreached = disk_guard::counting::said::unreached();
    assert!(is_another_kind(&unreached), "{unreached:?}");
    // A call the kernel doesn't offer has the same kind of error and
    // is a count that failed, by night and by hand.
    let unoffered = std::io::Error::from_raw_os_error(libc::ENOSYS);
    assert_eq!(unoffered.kind(), error.kind(), "one kind of error");
    assert!(!is_another_kind(&unoffered), "{unoffered:?}");
    assert_eq!(
        uncounted(&unoffered, proc).exit,
        Exit::Failed,
        "{unoffered}"
    );
    // So is a count another holds told: a file whose lease refuses its
    // open has that kind of error, and is a count that failed.
    let held = disk_guard::counting::said::under_way();
    assert_eq!(uncounted(&held, proc).exit, Exit::TryAgain, "{held}");
    let leased = std::io::Error::from(std::io::ErrorKind::WouldBlock);
    assert_eq!(held.kind(), leased.kind(), "one kind of error");
    assert_eq!(uncounted(&leased, proc).exit, Exit::Failed, "{leased}");
}

/// A config whose one class has its one root in /proc, which is no
/// Btrfs disk on any machine and whose folders are any account's to
/// list: so the guard's own count, handed no other, shows what a night
/// makes of a disk that keeps no trees.
fn declaring_the_kernel_s(home: &Home) -> (Config, &'static std::path::Path) {
    let mut config = declaring(home);
    let root = std::path::Path::new("/proc/sys/vm");
    let class = Class {
        roots: vec![root.to_owned()],
        ..Class::default()
    };
    config.account.classes = [("the kernel's".to_owned(), class)].into();
    (config, root)
}

#[test]
fn a_disk_of_another_kind_is_walked_by_night_where_its_machine_asks_and_its_count_kept() {
    let home = Home::new();
    let (mut config, root) = declaring_the_kernel_s(&home);
    config.account.walks = true;
    // A second class's root on the same disk, which the one walk
    // counts too: the night comes to it and walks nothing again.
    let second = std::path::Path::new("/proc/sys/kernel");
    also(&mut config, "the kernel's own", second);
    let mut guard = home.guard(config);
    still(&mut guard);
    let heard = hearing_all(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    let kept = kept(&home.root.join("state"));
    let of: Vec<_> = kept.iter().map(|count| count.walked_of.clone()).collect();
    assert_eq!(
        (of, root.starts_with("/proc")),
        (vec![Some("/proc".into())], true),
        "the walk's count isn't kept, under the topmost folder of its root's disk: {:?}",
        heard.lock().unwrap()
    );
    let walks = walks(&home, "account");
    let line = (
        walks.len(),
        walks[0].get("cut_short"),
        walks[0]["spared"].as_u64(),
    );
    assert_eq!(
        line,
        (1, None, Some(0)),
        "one line for the two roots' disk, of a count that ran through and spared no \
         read: {walks:?}"
    );
    heard_only(&heard, &[" begins at ", "every disk was tried"]);
    let begins = heard.lock().unwrap()[0].clone();
    assert!(
        begins.contains("walks each class's roots on a disk that keeps no trees"),
        "what the pass said it reads: {begins}"
    );
}

// The walk is its machine's to ask for by one word, and off without it.
#[test]
fn a_machine_asks_for_the_night_s_walk_by_one_word_and_has_none_unasked() {
    let asks = |account: &str| {
        let config = Config::parse(&crate::config::with_account(account));
        config.unwrap().account.walks
    };
    assert_eq!(
        (asks(r#"{"walks": true}"#), asks("{}")),
        (true, false),
        "asked for, and not"
    );
}

// A walk lists every folder beneath its roots, a root disk's store
// among them, so a machine that hasn't asked for one has none: its
// disk of another kind is passed by without a word, as it was before
// a night could walk.
#[test]
fn a_disk_of_another_kind_is_left_unwalked_by_a_night_its_machine_asked_no_walk_of() {
    let home = Home::new();
    let (config, _) = declaring_the_kernel_s(&home);
    let mut guard = home.guard(config);
    still(&mut guard);
    let heard = hearing_all(&mut guard);
    // The night's pass begins all the same, and asks the disk's count.
    let mut waited = crate::waiting::Waited::begun();
    while !begins(&mut guard, NIGHT) {
        waited.pauses(|| "the night's pass to have begun".to_owned());
    }
    taken_up(&mut guard);
    let made = (
        kept(&home.root.join("state")).len(),
        walks(&home, "account").len(),
        heard.lock().unwrap().clone(),
    );
    assert_eq!(made, (0, 0, Vec::new()), "a count kept, a line or a word");
    assert!(begins(&mut guard, NIGHT + 20.0 * 3600.0), "but tomorrow");
}

// A walk reads every root it can, and says how many it was handed and
// how many of those it read: the difference is roots it couldn't
// read, where a count of trees says there the subvolumes it spared.
#[test]
fn a_walk_s_line_says_no_read_spared_of_the_roots_it_couldn_t_read() {
    let home = Home::new();
    let mut guard = home.guard(declaring(&home));
    let counter: Counter = Arc::new(|root, _, _, _, _| {
        let walked = found(root)?.map(|counted| Counted {
            walked_of: Some(root.to_owned()),
            ..counted
        });
        Ok(walked)
    });
    guard.count_with(counter);
    still(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    let walks = walks(&home, "account");
    assert_eq!(
        walks[0]["spared"].as_u64(),
        Some(0),
        "a walk of three roots that read two: {walks:?}"
    );
}

// A look at a root on a share whose server is gone waits as long as
// the mount does, so one placed there is looked at no further: it is
// on no disk of this machine's, and lost to none. It is said once,
// with its mount: a program's mount is refused as a share is, and
// unsaid, a root a walk counted until then held nothing with no word.
#[test]
fn a_root_on_a_mount_served_from_elsewhere_is_no_disk_s_and_is_looked_at_no_further() {
    let home = Home::new();
    let (config, first, second) = two_roots(&home);
    let own = first.clone();
    let (mut guard, heard, asked) = answering(&home, config, move |root| found_on(&own, root));
    let away = second.clone();
    let placing: Placing = Arc::new(move |root| {
        if root.starts_with(&away) {
            return Err(disk_guard::pool::away(&away));
        }
        Ok(Some(OWN))
    });
    guard.count_placed_with(placing);
    let looked = Asked::default();
    let noted = Arc::clone(&looked);
    let lost: Lost = Arc::new(move |root| {
        noted.lock().unwrap().push(root.to_owned());
        true
    });
    guard.count_lost_with(lost);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    taken_up(&mut guard);
    assert_eq!(
        (
            asked.lock().unwrap().clone(),
            looked.lock().unwrap().contains(&second)
        ),
        (vec![first], false),
        "a root on a mount served from elsewhere was counted through, or asked whether \
         it lies where a count reads"
    );
    let said = "isn't counted by night: it lies on";
    heard_only(&heard, &[said]);
    let (line, named) = (heard.lock().unwrap()[0].clone(), second.display());
    assert!(
        line.starts_with(&format!("disk-guard: {named} isn't"))
            && line.contains(&format!("lies on {named}, which is served")),
        "the root and its mount aren't named: {line}"
    );
    // Alone on a machine it leaves a night with no more to say, and
    // none begun again: said as a night that counted nothing, every
    // night of a machine whose roots are a share's named a mend that
    // nobody can make.
    let solitary = Home::new();
    let mut config = solitary.config("100%", "100%");
    (config.scope, config.account.hours) = (Scope::System, None);
    let share = solitary.root.join("share");
    also(&mut config, "shared", &share);
    let (mut guard, heard, asked) = answering(&solitary, config, |_| Ok(None));
    let refused: Placing = Arc::new(move |_| Err(disk_guard::pool::away(&share)));
    guard.count_placed_with(refused);
    until(&mut guard, NIGHT, &|| !heard.lock().unwrap().is_empty());
    taken_up(&mut guard);
    heard_only(&heard, &[said]);
    assert_eq!(asked.lock().unwrap().len(), 0, "no disk is tried");
    assert!(!begins(&mut guard, NIGHT), "nor the night begun again");
}
