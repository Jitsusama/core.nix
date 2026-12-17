//! Which boot a park's marker is of, and so whether its session is
//! woken: a park lasts only as long as the boot it was made in.

use super::*;

/// A question put to the session [`park_naming`] parks.
fn question() -> Value {
    json!({"from": "WCJQSG", "to": ["@SAK9FZ"], "intent": "question"})
}

/// The session `s1` parked under `park` as [`park_one`] parks it, its
/// marker saying `boot` of the boot it was made in, as the harness
/// writes one; answers its wake file.
fn park_naming(park: &Path, wakes: &Path, boot: &Value) -> PathBuf {
    let wake = park_one(park, wakes, "s1", "SAK9FZ");
    let said = json!({"session": "s1", "addresses": ["SAK9FZ"], "wake": wake, "boot": boot});
    fs::write(park.join("s1.json"), said.to_string()).expect("a marker naming its boot");
    wake
}

#[test]
fn a_marker_from_before_the_machine_started_wakes_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
    let wake = park_one(&park, &wakes, "s1", "SAK9FZ");
    let message = json!({"from": "WCJQSG", "to": ["@SAK9FZ"], "intent": "question"});
    let later = jiff::Timestamp::now().as_millisecond() + 60_000;

    let (woken, _) = wake_for(&park, Some(later), "m2", &message, &[], |_| None, None);
    assert_eq!(woken, Vec::<String>::new(), "none is woken before its time");
    assert!(!wake.exists());
}

// The harness reads a marker's `boot` as naming one only where it is
// a string that isn't empty, and judges any other marker by its
// file's time. A node that took an empty one as a name no boot goes
// by would drop a park its harness keeps.
#[test]
fn a_marker_whose_boot_is_no_name_goes_by_its_files_time() {
    let now = jiff::Timestamp::now().as_millisecond();
    for boot in [json!(""), json!(7), Value::Null] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
        let wake = park_naming(&park, &wakes, &boot);

        let woken = |booted| wake_for(&park, booted, "m2", &question(), &[], |_| None, None).0;
        assert_eq!(
            woken(Some(now + 60_000)),
            Vec::<String>::new(),
            "written before the machine started, {boot} for its boot"
        );
        assert!(!wake.exists(), "no wake is written, {boot} for its boot");
        assert_eq!(
            woken(Some(now - 60_000)),
            ["s1"],
            "written since the machine started, {boot} for its boot"
        );
    }
}

// The boot's time is the wall clock less the time since boot, so a
// clock stepped forward by more than a park's age puts it after the
// marker's file's time. The harness, which reads the boot the marker
// names, keeps such a park; a node that judged it by its file's time
// took it for an earlier boot's, and no message woke it again.
#[test]
fn a_marker_naming_this_boot_is_woken_though_the_clock_stepped_past_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
    let boot = crate::store::folders::boot_id().expect("this boot is named");
    let wake = park_naming(&park, &wakes, &json!(boot));
    let stepped = jiff::Timestamp::now().as_millisecond() + 60_000;

    let (woken, _) = wake_for(&park, Some(stepped), "m2", &question(), &[], |_| None, None);
    assert_eq!(woken, ["s1"], "its boot is this one, whatever its time");
    assert!(wake.exists(), "its wake is written");
}

// A marker says which boot it was made in, and a park ends with that
// boot: one that names another has no holder left, however new its
// file reads, as where a clock stepped back or the file was laid again.
#[test]
fn a_marker_naming_another_boot_wakes_nothing_though_its_file_is_new() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (park, wakes) = (dir.path().join("park"), dir.path().join("held"));
    let wake = park_naming(&park, &wakes, &json!("an-earlier-boot"));
    let before = jiff::Timestamp::now().as_millisecond() - 60_000;

    for booted in [Some(before), None] {
        let (woken, _) = wake_for(&park, booted, "m2", &question(), &[], |_| None, None);
        assert_eq!(woken, Vec::<String>::new(), "its boot is over: {booted:?}");
        assert!(!wake.exists(), "no wake is written: {booted:?}");
    }
}
