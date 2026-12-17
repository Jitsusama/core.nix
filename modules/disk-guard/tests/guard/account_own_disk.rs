//! A walked count is said only of the disk it was made of.

use crate::cli::Machine;
use disk_guard::accounting::{Account, keep, set_aside};
use std::path::Path;

// A disk that isn't Btrfs is numbered by its device, and a restart can
// hand that number to another disk: the count kept under it would then
// be said of a disk it never walked, as counted of that one at its
// hour. The path a walked count was asked of is found on the disk it
// walked and on no other. The other disk here is /dev's, which no
// case's folder is on.
#[test]
fn a_walked_count_is_said_only_while_the_path_it_was_asked_of_is_found_on_its_disk() {
    let dir = tempfile::tempdir().unwrap();
    let dir = std::fs::canonicalize(dir.path()).unwrap();
    let here = disk_guard::pool::pool(&dir).unwrap();
    let elsewhere = Path::new("/dev");
    assert_ne!(
        disk_guard::pool::pool(elsewhere).unwrap(),
        here,
        "the case's folder is on the disk /dev is, so nothing here is another disk"
    );
    let said_of = |of: Option<&Path>| {
        let mut counted = crate::accounting::counted(here, 1_796_850_000.0);
        counted.walked_of = of.map(Path::to_path_buf);
        keep(&dir, counted).unwrap();
        let account = Account::read(&dir, &dir.join("no-swaps"), &dir).unwrap();
        (account.counted_at, account.classes.len(), account.notes)
    };
    let whole = (Some(1_796_850_000.0), 1, Vec::new());
    let gone = dir.join("gone");
    // A link in the path's place, aimed back at this very disk: whoever
    // owns a folder on the way to a root can lay one, and a count
    // vouched for through it is vouched for by them.
    let link = dir.join("link");
    std::os::unix::fs::symlink(&dir, &link).unwrap();
    assert_eq!(
        [
            said_of(Some(&dir)),
            said_of(None),
            said_of(Some(elsewhere)),
            said_of(Some(&gone)),
            said_of(Some(&link))
        ],
        [
            whole.clone(),
            whole,
            (None, 0, vec![set_aside(elsewhere)]),
            (None, 0, vec![set_aside(&gone)]),
            (None, 0, vec![set_aside(&link)])
        ],
        "a count walked of a path found here, one of a disk's trees, one walked of a path \
         on another disk, one of a path gone, and one of a path that is a link since"
    );
}

// A count set aside is said where the hour of one made would be, so a
// disk counted last week doesn't read as one never counted, with no
// word of how to count it again.
#[test]
fn an_account_in_words_says_a_count_set_aside_and_none_of_its_classes() {
    let machine = Machine::new();
    let disk = disk_guard::pool::pool(&machine.root).unwrap();
    std::fs::create_dir_all(&machine.env.system_state).unwrap();
    let mut counted = crate::accounting::counted(disk, 1_796_850_000.0);
    counted.walked_of = Some("/dev".into());
    keep(&machine.env.system_state, counted).unwrap();
    let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let said = format!("{}.", set_aside(Path::new("/dev")));
    assert!(out.contains(&said), "{said:?} isn't said: {out}");
    assert!(!out.contains("work trees"), "its classes are said: {out}");
}
