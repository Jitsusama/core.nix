use disk_guard::filesystem::Filesystem;
use disk_guard::pass::Disk;
use std::time::Duration;

#[test]
fn a_filesystem_is_measured_and_settled_where_it_lies() {
    let root = tempfile::tempdir().unwrap();
    let mut disk = Filesystem::new(root.path());
    let space = disk.space().unwrap();
    assert!(space.total > 0 && space.free <= space.total, "{space:?}");
    disk.settle().unwrap();
    let before = disk.now();
    std::thread::sleep(Duration::from_millis(5));
    let now = disk.now();
    assert!(now > before, "the clock went from {before} to {now}");
}
