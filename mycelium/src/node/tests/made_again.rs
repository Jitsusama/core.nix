//! A folder a boot took, made again for the session that ran in it:
//! where its line says the folder it lay in is the place it was, by
//! its device or by its own number and its filesystem, and this
//! node's own account's, the folder is made again, empty, its
//! session is begun in it and told so; and where nothing says so,
//! or the folder it lay in is another account's, another folder, on
//! another device or filesystem or reached through a link, nothing
//! is made and its start is refused as it was. The lines are laid as JSON, as a node
//! of any build keeps them, on the rig of the sessions begun again.

use super::begins_again::{asked, begun, booted, left_by_a_boot};
use super::carry_failed::said_to;
use super::*;

/// What a line keeps of where a folder lying in `lay_in` stood: the
/// device `lay_in` is on and this account, which owns what a test
/// makes.
fn stood_in(lay_in: &Path) -> Value {
    let found = fs::metadata(lay_in).expect("the folder it lies in");
    json!({"under": found.dev(), "owner": found.uid()})
}

/// Whether the session of the line `id`, left by a boot in skiff's
/// `dir` saying `more`, is refused for want of `folder` at the look
/// made now, and nothing is made there.
async fn refused_unmade(skiff: &Shared<Memory>, dir: &Path, id: &str, more: &Value) -> bool {
    let folder = PathBuf::from(more["folder"].as_str().expect("a folder"));
    let (session, address) = (format!("s-{id}"), format!("LANE{}", &id[1..]));
    left_by_a_boot(skiff, dir, id, (&session, &address), more);
    skiff.settle_carries();
    let again = asked(dir, id).await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    start::lacks_folder(why, "skiff", &folder) && fs::symlink_metadata(&folder).is_err()
}

// A folder that is gone may be gone because the disk it was on is
// laid later in the boot than the node's first look: made then, it
// would lie under where that disk is laid, and its session would
// stand where nothing it wrote is seen. So a gone folder is made by
// nothing unless its line says where it stood and that still holds;
// each of these is refused for want of its folder, as every gone
// folder was before 10 December 2026.
#[tokio::test]
async fn a_gone_folder_is_made_by_nothing_where_its_place_is_not_vouched_for() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let here = stood_in(&dir);
    let gone = |name: &str, stood: Value| {
        let folder = dir.join(name);
        json!({"ran": "none", "folder": folder, "cwd": folder, "stood": stood})
    };

    let unsaid = gone("unsaid", Value::Null);
    assert!(
        refused_unmade(&skiff, &dir, "p01", &unsaid).await,
        "a line that keeps no word of where its folder stood"
    );
    let mut elsewhere = here.clone();
    elsewhere["under"] = json!(here["under"].as_u64().expect("a device") + 1);
    assert!(
        refused_unmade(&skiff, &dir, "p02", &gone("moved", elsewhere)).await,
        "the folder it lay in is on another device than its line kept"
    );
    let mut anothers = here.clone();
    anothers["owner"] = json!(here["owner"].as_u64().expect("an account") + 1);
    assert!(
        refused_unmade(&skiff, &dir, "p03", &gone("theirs", anothers)).await,
        "it was another account's"
    );
    let quay = dir.join("quay");
    fs::create_dir(&quay).expect("a folder");
    std::os::unix::fs::symlink(&quay, dir.join("lane")).expect("a link to it");
    let linked = gone("lane/sunk", stood_in(&quay));
    assert!(
        refused_unmade(&skiff, &dir, "p04", &linked).await,
        "the folder it lay in is reached through a link"
    );
    assert!(
        fs::read_dir(&quay).expect("it is read").next().is_none(),
        "and nothing is made past the link"
    );
    let deep = dir.join("hull");
    let within = json!({"ran": "none", "folder": deep, "cwd": deep.join("deck"),
                        "stood": here});
    left_by_a_boot(&skiff, &dir, "p05", ("s-p05", "LANE05"), &within);
    skiff.settle_carries();
    let again = asked(&dir, "p05").await;
    assert!(
        again["why"].is_string() && fs::symlink_metadata(&deep).is_err(),
        "its session ran in a folder within it, which nothing would make: {again}"
    );
}

// On 10 December 2026 a session whose folder a boot had taken, as
// one under a machine's temporary folder, stayed ended for a hand
// at every boot: its start was refused for want of the folder and
// asked no more. Where its line says the folder it lay in is the
// place it was, the folder is made again, empty and this account's
// alone, the session is begun in it, the log says so once, and the
// session is told by a finding, which starts no turn.
#[tokio::test]
async fn a_gone_folder_is_made_again_empty_where_it_stood_and_its_session_begun_and_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let before = crate::lines::said().len();
    let gone = dir.join("sunk");
    let sunk = json!({"ran": "none", "folder": gone, "cwd": gone,
                      "stood": stood_in(&dir)});
    left_by_a_boot(&skiff, &dir, "m1", ("s-sunk", "SUNK01"), &sunk);

    skiff.settle_carries();
    let (given, _let_go) = begun(&dir, 1).await;
    assert!(
        given[0].contains(&gone.display().to_string()),
        "its session is begun in the folder: {given:?}"
    );
    let made = fs::symlink_metadata(&gone).expect("the folder is made again");
    assert!(
        made.is_dir() && made.permissions().mode() & 0o777 == 0o700,
        "a folder of this account's alone: {made:?}"
    );
    assert!(
        fs::read_dir(&gone).expect("it is read").next().is_none(),
        "and empty"
    );
    let again = asked(&dir, "m1").await;
    assert!(again["why"].is_null(), "its line says it began: {again}");
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "the folder {} of s-sunk, which the boot before this one ended in the hold m1, was \
         gone, so it is made again, empty, for s-sunk to be begun in",
        gone.display()
    );
    assert_eq!(said.matches(&told).count(), 1, "said once: {said}");
    let heard = said_to(&skiff, "SUNK01");
    assert!(
        heard.len() == 1
            && heard[0].text.contains(&gone.display().to_string())
            && heard[0].text.contains("made it again, empty"),
        "and the session is told once: {heard:?}"
    );
}

// A hand that finds a session left for want of its folder must be
// told why the node, which makes one again where it may, made none.
#[tokio::test]
async fn a_gone_folder_left_unmade_is_said_once_with_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let before = crate::lines::said().len();
    let gone = dir.join("moved");
    let mut elsewhere = stood_in(&dir);
    elsewhere["under"] = json!(elsewhere["under"].as_u64().expect("a device") + 1);
    let moved = json!({"ran": "none", "folder": gone, "cwd": gone, "stood": elsewhere});
    assert!(
        refused_unmade(&skiff, &dir, "u01", &moved).await,
        "nothing is made where the device is another"
    );
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "the folder {} of s-u01, which the boot before this one ended in the hold u01, is \
         gone and isn't made again: the folder it lay in is on another device than when \
         its line was kept",
        gone.display()
    );
    assert_eq!(said.matches(&told).count(), 1, "said once with why: {said}");
}

/// What a line keeps of where a folder lying in `lay_in` stood, as
/// a build from 10 December 2026 on keeps it: beside the device and
/// the account, the number `lay_in` goes by, the kind of filesystem
/// it is on and that filesystem's own id.
fn stood_whole(lay_in: &Path) -> Value {
    let found = fs::metadata(lay_in).expect("the folder it lies in");
    let kind = rustix::fs::statfs(lay_in).expect("its filesystem").f_type;
    let filesystem = rustix::fs::statvfs(lay_in).expect("its filesystem").f_fsid;
    json!({"under": found.dev(), "owner": found.uid(), "inode": found.ino(),
           "kind": kind, "filesystem": filesystem})
}

/// A tmpfs, as Linux numbers it: a kind of filesystem a boot makes
/// anew.
const TMPFS: i64 = 0x0102_1994;
/// A ramfs, likewise.
const RAMFS: i64 = 0x8584_58f6;

// A device's number is no lasting name of a disk, and a path is no
// name of a folder: before a disk is laid over it, the place its
// folder lay in is another folder, sometimes on the very device. A
// line that keeps the folder's own number and its filesystem makes
// nothing where either says the folder it lay in is not the one it
// was, nor where it keeps only part of that.
#[tokio::test]
async fn a_gone_folder_is_made_by_nothing_where_the_folder_it_lay_in_is_another_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let here = stood_whole(&dir);
    let anew = [TMPFS, RAMFS].contains(&here["kind"].as_i64().expect("a kind"));
    let gone = |name: &str, stood: Value| {
        let folder = dir.join(name);
        json!({"ran": "none", "folder": folder, "cwd": folder, "stood": stood})
    };

    let mut another = here.clone();
    another["inode"] = json!(here["inode"].as_u64().expect("a number") + 1);
    assert!(
        refused_unmade(&skiff, &dir, "q01", &gone("another", another)).await,
        "the folder it lay in goes by another number than its line kept"
    );
    let mut part = here.clone();
    part.as_object_mut().expect("words").remove("filesystem");
    assert!(
        refused_unmade(&skiff, &dir, "q02", &gone("part", part)).await,
        "its line keeps only part of where it stood"
    );
    let mut unnumbered = here.clone();
    unnumbered["inode"] = json!(0);
    assert!(
        refused_unmade(&skiff, &dir, "q03", &gone("unnumbered", unnumbered)).await,
        "its line keeps a number of none"
    );
    let mut melted = here.clone();
    melted["kind"] = json!(if here["kind"] == json!(TMPFS) {
        RAMFS
    } else {
        TMPFS
    });
    assert!(
        refused_unmade(&skiff, &dir, "q04", &gone("melted", melted)).await,
        "it lay on a filesystem a boot makes anew, of another kind than is there now"
    );
    // On a filesystem a boot makes anew its id is not asked.
    if !anew && here["filesystem"] != json!(0) {
        let mut elsewhere = here.clone();
        elsewhere["filesystem"] = json!(here["filesystem"].as_u64().expect("an id") ^ 1);
        assert!(
            refused_unmade(&skiff, &dir, "q05", &gone("elsewhere", elsewhere)).await,
            "the folder it lay in is on another filesystem than its line kept"
        );
    }
}

// A boot may number its disks anew. Until this build a line knew the
// folder its folder lay in by its device's number alone, so after
// such a boot its folder was never made again and its session stayed
// ended for a hand. It is known by its own number and its
// filesystem's id now, and the session is told when the folder was
// made, since a start that waits may begin long after.
#[tokio::test]
async fn a_gone_folder_is_made_again_though_a_boot_numbered_its_device_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let mut renumbered = stood_whole(&dir);
    renumbered["under"] = json!(renumbered["under"].as_u64().expect("a device") + 1);
    let anew = [TMPFS, RAMFS].contains(&renumbered["kind"].as_i64().expect("a kind"));
    let gone = dir.join("sunk");
    let sunk = json!({"ran": "none", "folder": gone, "cwd": gone, "stood": renumbered});
    if !anew && renumbered["filesystem"] == json!(0) {
        // A filesystem that says no id is known by its device alone.
        assert!(
            refused_unmade(&skiff, &dir, "r1", &sunk).await,
            "nothing is made where only the device could say"
        );
        return;
    }
    left_by_a_boot(&skiff, &dir, "r1", ("s-r1", "SUNK11"), &sunk);

    skiff.settle_carries();
    let (given, _let_go) = begun(&dir, 1).await;
    assert!(
        given[0].contains(&gone.display().to_string()),
        "its session is begun in the folder: {given:?}"
    );
    assert!(
        fs::symlink_metadata(&gone).is_ok_and(|made| made.is_dir()),
        "which is made again"
    );
    let again = asked(&dir, "r1").await;
    assert!(again["why"].is_null(), "its line says it began: {again}");
    let heard = said_to(&skiff, "SUNK11");
    assert!(
        heard.len() == 1 && heard[0].text.contains("made it again, empty, at 20"),
        "and the session is told once, with when: {heard:?}"
    );
}

// A machine's temporary filesystem is made anew at every boot, with
// another id and often another device: the case a folder made again
// is for. A folder kept at such a filesystem is known after a boot
// by its number and its kind alone.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_gone_folder_on_a_filesystem_a_boot_makes_anew_is_made_again_by_its_number_and_kind() {
    let dir = tempfile::tempdir_in("/dev/shm").expect("a folder kept in memory");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let mut anew = stood_whole(&dir);
    assert_eq!(anew["kind"], json!(TMPFS), "it is on a tmpfs: {anew}");
    anew["under"] = json!(anew["under"].as_u64().expect("a device") + 1);
    anew["filesystem"] = json!(anew["filesystem"].as_u64().expect("an id") ^ 1);
    let gone = dir.join("sunk");
    let sunk = json!({"ran": "none", "folder": gone, "cwd": gone, "stood": anew});
    left_by_a_boot(&skiff, &dir, "t1", ("s-t1", "SUNK21"), &sunk);

    skiff.settle_carries();
    let (given, _let_go) = begun(&dir, 1).await;
    assert!(
        given[0].contains(&gone.display().to_string()),
        "its session is begun in the folder: {given:?}"
    );
    assert!(
        fs::symlink_metadata(&gone).is_ok_and(|made| made.is_dir()),
        "which is made again"
    );
}

// Why a folder is left unmade may change while the node runs, as
// where a second line names it or a disk is laid: a hand reading
// the log for the folder must find why it is unmade now, not only
// why it first was.
#[tokio::test]
async fn a_gone_folder_left_unmade_for_another_cause_is_said_again_with_that_cause() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let before = crate::lines::said().len();
    let gone = dir.join("moved");
    let mut elsewhere = stood_in(&dir);
    elsewhere["under"] = json!(elsewhere["under"].as_u64().expect("a device") + 1);
    let moved = json!({"ran": "none", "folder": gone, "cwd": gone, "stood": elsewhere});
    assert!(
        refused_unmade(&skiff, &dir, "v01", &moved).await,
        "nothing is made where the device is another"
    );
    let mut theirs = stood_in(&dir);
    theirs["owner"] = json!(theirs["owner"].as_u64().expect("an account") + 1);
    let owned = json!({"ran": "none", "folder": gone, "cwd": gone, "stood": theirs});
    assert!(
        refused_unmade(&skiff, &dir, "v02", &owned).await,
        "nor where it was another account's"
    );
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "the folder {} of s-v02, which the boot before this one ended in the hold v02, is \
         gone and isn't made again: it was another account's than this node's",
        gone.display()
    );
    assert_eq!(
        said.matches(&told).count(),
        1,
        "the new why is said: {said}"
    );
}

// A hand that finds a session left for want of its folder reads the
// log for why none was made. Each cause the folder's place is not
// vouched for by is said in its own words, so the hand knows whether
// a disk is yet to be laid or the line is one to take away.
#[tokio::test]
async fn each_cause_a_gone_folders_place_is_not_vouched_for_by_is_said_in_its_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = dir.path().canonicalize().expect("its whole path");
    let skiff = booted(&dir);
    let before = crate::lines::said().len();
    let here = stood_whole(&dir);
    let anew = [TMPFS, RAMFS].contains(&here["kind"].as_i64().expect("a kind"));
    let mut another = here.clone();
    another["inode"] = json!(here["inode"].as_u64().expect("a number") + 1);
    let mut part = here.clone();
    part.as_object_mut().expect("words").remove("kind");
    let mut melted = here.clone();
    melted["kind"] = json!(if here["kind"] == json!(TMPFS) {
        RAMFS
    } else {
        TMPFS
    });
    let mut causes = vec![
        (
            "w01",
            another,
            "the folder it lay in is another folder than when its line was kept, by the \
             number it goes by, so the disk it was on may yet be laid there",
        ),
        (
            "w02",
            part,
            "its line keeps only part of where the folder it lay in stood",
        ),
        (
            "w03",
            melted,
            "the folder it lay in is on another kind of filesystem than when its line was \
             kept, so the one it was on may yet be laid there",
        ),
    ];
    if !anew && here["filesystem"] != json!(0) {
        let mut elsewhere = here.clone();
        elsewhere["filesystem"] = json!(here["filesystem"].as_u64().expect("an id") ^ 1);
        causes.push((
            "w04",
            elsewhere,
            "the folder it lay in is on another filesystem than when its line was kept, so \
             the disk it was on may yet be laid there",
        ));
    }
    for (id, stood, why) in causes {
        let gone = dir.join(id);
        let line = json!({"ran": "none", "folder": gone, "cwd": gone, "stood": stood});
        assert!(
            refused_unmade(&skiff, &dir, id, &line).await,
            "nothing is made: {why}"
        );
        let said = crate::lines::said()[before..].join("\n");
        let told = format!(
            "the folder {} of s-{id}, which the boot before this one ended in the hold {id}, \
             is gone and isn't made again: {why}",
            gone.display()
        );
        assert_eq!(said.matches(&told).count(), 1, "said once with why: {said}");
    }
}
