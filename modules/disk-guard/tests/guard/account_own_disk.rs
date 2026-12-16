//! A count kept of a disk that isn't Btrfs is said only of the disk
//! its roots lie on.

use disk_guard::accounting::{Account, keep};
use std::path::Path;

// A disk that isn't Btrfs is numbered by its device, and a restart can
// hand that number to another disk: the count kept under it would then
// be said of a disk it never walked, as counted of that one at its
// hour. A root of a class it counted lies on the disk it walked and on
// no other. The disk asked of is /dev's, which is Btrfs on no machine,
// where a case's own folder may be.
#[test]
fn a_count_kept_under_a_disk_s_number_is_said_only_where_one_of_its_roots_lies_on_it() {
    let dir = tempfile::tempdir().unwrap();
    let dir = std::fs::canonicalize(dir.path()).unwrap();
    let asked = Path::new("/dev");
    let here = disk_guard::pool::pool(asked).unwrap();
    assert_ne!(
        disk_guard::pool::pool(&dir).unwrap(),
        here,
        "the case's folder is on the disk /dev is, so nothing here is another disk"
    );
    let said_with = |roots: &[&Path]| {
        let mut counted = crate::accounting::counted(here, 1_796_850_000.0);
        counted.classes[0].roots = roots.iter().map(|root| root.to_path_buf()).collect();
        keep(&dir, counted).unwrap();
        let account = Account::read(asked, &dir.join("no-swaps"), &dir).unwrap();
        (account.counted_at, account.classes.len(), account.between)
    };
    let gone = dir.join("gone");
    assert_eq!(
        (said_with(&[&dir, &gone]), said_with(&[&dir, &gone, asked])),
        (
            (None, 0, 0),
            (Some(1_796_850_000.0), 1, 2 * crate::accounting::GIB)
        ),
        "a count whose roots lie on another disk or are gone, then one with a root on this"
    );
}
