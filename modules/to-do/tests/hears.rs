//! What wakes the daemon and what doesn't, where it keeps its verdicts
//! in a folder of its own: its own writes, whole or failed, wake it in
//! no folder and by no name the folder is reached by; every other file
//! in a folder a to-do waits in is heard as it comes; and a folder
//! moved, removed, made again or reached by two names is watched as it
//! stands now. And in a folder kept for the shell, his word's or the
//! looks', a name wakes a judging only while a to-do waits toward
//! that folder, his word's own among them.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::Value;

mod common;
mod kept;
mod started;
use common::{Running, state, to_dos, until};
use started::command;
use kept::{heard, refusal, says_done, start_heard, start_keeping};

/// How many lines the daemon says in the second from now, running on
/// at its end: after its first tick it has nothing to say until
/// something wakes it, so each line is a wake.
fn lines_in_a_second(running: &mut Running, told: &mpsc::Receiver<String>) -> usize {
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut said = 0;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        if told.recv_timeout(left).is_err() {
            break;
        }
        said += 1;
    }
    assert_eq!(running.child.try_wait().unwrap(), None, "the daemon ended");
    said
}

/// The daemon over `dir` with nothing of its own kept, writing its
/// verdicts at `verdicts`, which may be given as a bare name, with
/// `dir` the folder it runs in.
fn writing_at(dir: &Path, verdicts: &Path) -> Command {
    let root = dir.join("root");
    fs::create_dir_all(root.join("proc")).unwrap();
    fs::write(root.join("proc/stat"), "cpu 1\nbtime 1794200000\n").unwrap();
    fs::create_dir_all(dir.join("waiting")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_to-do"));
    command
        .current_dir(dir)
        .arg(dir.join("waiting"))
        .arg(verdicts)
        .arg(dir.join("signins"))
        .arg(dir.join("core.git"))
        .args(["--follower", "none", "--systemctl", "none", "--root"])
        .arg(&root);
    command
}

/// A to-do waiting on `waited`, as `to_dos` takes one.
fn waits_on(waited: &Path) -> String {
    format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    )
}

#[test]
fn its_own_writes_never_wake_it_to_write_again() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder under the name it writes by, so the file beside can't be.
    fs::create_dir_all(dir.path().join("verdicts.json.writing")).unwrap();
    // A to-do waiting on a file in the daemon's own folder.
    let waited = dir.path().join("own/x");
    let to_do = format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    );
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn its_own_writes_that_fail_never_wake_it_to_write_again() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder where its own file would be, so each write there makes
    // the file it writes by and then can't rename it.
    fs::create_dir_all(dir.path().join("own/verdicts.json")).unwrap();
    let waited = dir.path().join("own/x");
    let to_do = format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    );
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of its own file");
    // Its readers are told all the same, in the file beside the to-dos.
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says what was found", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|found| state(&found, "QEST-1:f").is_some())
    });
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn its_own_reached_by_another_name_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    fs::create_dir_all(dir.path().join("own/verdicts.json")).unwrap();
    // Another name for its own folder, which the to-do waits through.
    symlink(dir.path().join("own"), dir.path().join("alias")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("alias/x")));
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of its own file");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn a_folder_watched_before_it_became_its_own_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder a to-do waits in, holding a folder under the name the
    // daemon's own file goes by.
    fs::create_dir_all(dir.path().join("w/verdicts.json")).unwrap();
    let to_do = waits_on(&dir.path().join("w/x"));
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Its own folder moved aside and the watched one put in its place,
    // as whatever may write the folder holding both can.
    fs::rename(dir.path().join("own"), dir.path().join("gone")).unwrap();
    fs::rename(dir.path().join("w"), dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("w")).unwrap();
    while told.try_recv().is_ok() {}
    // A to-do more, so there is something to write there.
    let more = format!(r#"{to_do},{{"id":"g","title":"G","doneWhen":{{"check":"false"}}}}"#);
    to_dos(dir.path(), "QEST-1", &more);
    refusal(&told).expect("the daemon said nothing of its own file");
    let said = lines_in_a_second(&mut running, &told);
    // The to-dos written just now made four events in their folder, and
    // one heard only after the refusal wakes it once more, to say it
    // again: a line each at the most, where its own writes waking it
    // say thousands.
    assert!(said <= 4, "it went on writing: {said} lines in a second");
}

#[test]
fn the_file_beside_that_fails_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder where the file beside would be, so each write there makes
    // the file it writes by and then can't rename it; and a to-do waiting
    // on a file in the folder that holds it.
    fs::create_dir_all(dir.path().join("verdicts.json")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn the_folder_of_its_to_dos_stays_heard_once_no_file_is_waited_on_there() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A to-do waiting on a file among the to-dos, then gone: the watch
    // every to-do needs is let go with no file waited on.
    to_dos(
        dir.path(),
        "QEST-1",
        &waits_on(&dir.path().join("waiting/x")),
    );
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    let yes = r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#;
    to_dos(dir.path(), "QEST-1", yes);
    until(&running, |v| state(v, "QEST-1:yes") == Some("done"));
    to_dos(dir.path(), "QEST-2", yes);
    until(&running, |v| state(v, "QEST-2:yes") == Some("done"));
}

#[test]
fn the_folder_of_its_to_dos_is_heard_though_its_verdicts_are_written_there() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("root");
    fs::create_dir_all(root.join("proc")).unwrap();
    fs::write(root.join("proc/stat"), "cpu 1\nbtime 1794200000\n").unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // The file beside the to-dos, in their very folder.
    let verdicts = dir.path().join("waiting/verdicts.json");
    let child = writing_at(dir.path(), &verdicts).spawn().unwrap();
    let running = Running { child, verdicts };
    until(&running, |v| v["items"].is_object());
    // Written after its first tick, so only a change heard there finds it.
    to_dos(
        dir.path(),
        "QEST-1",
        r#"{"id":"yes","title":"Y","doneWhen":{"check":"true"}}"#,
    );
    until(&running, |v| state(v, "QEST-1:yes") == Some("done"));
}

#[test]
fn a_write_that_fails_among_its_to_dos_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    // A folder where the file beside would be, in the to-dos' very
    // folder, which is heard for every to-do.
    let verdicts = dir.path().join("waiting/verdicts.json");
    fs::create_dir_all(&verdicts).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    let (mut running, told) = heard(writing_at(dir.path(), &verdicts), verdicts.clone());
    refusal(&told).expect("the daemon said nothing of the file beside");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn a_write_that_fails_where_it_runs_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    // The file beside given as a bare name, so it is written in the
    // folder the daemon runs in, where a folder is in its way; and a
    // to-do waiting on a file there, by its whole path.
    fs::create_dir_all(dir.path().join("verdicts.json")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    let command = writing_at(dir.path(), Path::new("verdicts.json"));
    let (mut running, told) = heard(command, dir.path().join("verdicts.json"));
    refusal(&told).expect("the daemon said nothing of the file beside");
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "it went on writing: {said} lines in a second");
}

#[test]
fn the_folder_of_its_to_dos_moved_into_its_own_place_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    // A folder among the to-dos under the name its own file goes by.
    fs::create_dir_all(dir.path().join("waiting/verdicts.json")).unwrap();
    // A to-do waiting elsewhere, so nothing in `dir` is watched for it.
    let apart = tempfile::tempdir().unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&apart.path().join("x")));
    let (mut running, told) = start_heard(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Its own folder moved aside and the to-dos' put in its place, as
    // whatever may write the folder holding both can.
    fs::rename(dir.path().join("own"), dir.path().join("gone")).unwrap();
    fs::rename(dir.path().join("waiting"), dir.path().join("own")).unwrap();
    while told.try_recv().is_ok() {}
    // Heard by the watch still on the folder that held the to-dos, which
    // are now nowhere, so there is something to write.
    fs::write(dir.path().join("own/stir"), "").unwrap();
    refusal(&told).expect("the daemon said nothing of its own file");
    let said = lines_in_a_second(&mut running, &told);
    // The file written just now made its own few events there, each of
    // which may wake it once more after the refusal.
    assert!(said <= 4, "it went on writing: {said} lines in a second");
}

#[test]
fn the_folder_of_its_sign_ins_moved_into_its_own_place_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    // A folder among the sign-ins under the name its own file goes by.
    fs::create_dir_all(dir.path().join("signins/verdicts.json")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let apart = tempfile::tempdir().unwrap();
    let to_do = waits_on(&apart.path().join("x"));
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::rename(dir.path().join("own"), dir.path().join("gone")).unwrap();
    fs::rename(dir.path().join("signins"), dir.path().join("own")).unwrap();
    while told.try_recv().is_ok() {}
    // A to-do more, so there is something to write there: each change
    // heard on the watch still on that folder hurries every check.
    let more = format!(r#"{to_do},{{"id":"g","title":"G","doneWhen":{{"check":"false"}}}}"#);
    to_dos(dir.path(), "QEST-1", &more);
    refusal(&told).expect("the daemon said nothing of its own file");
    let said = lines_in_a_second(&mut running, &told);
    // The to-dos written just now made four events in their folder, each
    // of which may wake it once more after the refusal.
    assert!(said <= 4, "it went on writing: {said} lines in a second");
}

#[test]
fn its_own_folder_it_may_no_longer_read_never_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    let own = dir.path().join("own");
    fs::create_dir_all(&own).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A to-do waiting in its own folder, so that folder is watched.
    let to_do = waits_on(&own.join("x"));
    to_dos(dir.path(), "QEST-1", &to_do);
    let (mut running, told) = start_heard(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // A folder in its file's place, and the folder no longer to be read:
    // written in still, but watched afresh by nothing.
    fs::remove_file(own.join("verdicts.json")).unwrap();
    fs::create_dir_all(own.join("verdicts.json")).unwrap();
    fs::set_permissions(&own, fs::Permissions::from_mode(0o300)).unwrap();
    while told.try_recv().is_ok() {}
    let more = format!(r#"{to_do},{{"id":"g","title":"G","doneWhen":{{"check":"false"}}}}"#);
    to_dos(dir.path(), "QEST-1", &more);
    let refused = refusal(&told);
    let said = lines_in_a_second(&mut running, &told);
    fs::set_permissions(&own, fs::Permissions::from_mode(0o700)).unwrap();
    refused.expect("the daemon said nothing of its own file");
    assert!(said <= 4, "it went on writing: {said} lines in a second");
}

#[test]
fn a_folder_made_again_under_its_name_is_heard() {
    let dir = tempfile::tempdir().unwrap();
    let w = dir.path().join("w");
    fs::create_dir_all(&w).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let to_do = waits_on(&w.join("x"));
    to_dos(dir.path(), "QEST-1", &to_do);
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // The folder moved aside and made again, as a build's is.
    fs::rename(&w, dir.path().join("aside")).unwrap();
    fs::create_dir_all(&w).unwrap();
    // A tick since, seen by a to-do more being judged, so the folder
    // there now is the one watched before the file comes.
    let more = format!(r#"{to_do},{{"id":"g","title":"G","doneWhen":{{"check":"true"}}}}"#);
    to_dos(dir.path(), "QEST-1", &more);
    until(&running, |v| state(v, "QEST-1:g") == Some("done"));
    fs::write(w.join("x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_folder_moved_aside_is_heard_no_more() {
    let dir = tempfile::tempdir().unwrap();
    let w = dir.path().join("w");
    let aside = dir.path().join("aside");
    fs::create_dir_all(&w).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder where the file beside would be, so each tick says a line.
    fs::create_dir_all(dir.path().join("verdicts.json")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&w.join("x")));
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    // Moved aside and made again, as a build's is: the move is heard,
    // and the tick it brings watches the folder there now.
    fs::rename(&w, &aside).unwrap();
    fs::create_dir_all(&w).unwrap();
    refusal(&told).expect("the move brought no tick");
    // What its ticks go on to say is let by, until a second says none.
    for _ in 0..10 {
        if lines_in_a_second(&mut running, &told) == 0 {
            break;
        }
    }
    fs::write(aside.join("y"), "").unwrap();
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "the folder moved aside woke it: {said} lines");
}

#[test]
fn a_folder_moved_aside_wakes_it_to_watch_what_is_there_now() {
    let dir = tempfile::tempdir().unwrap();
    let w = dir.path().join("w");
    fs::create_dir_all(&w).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&w.join("x")));
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Moved aside and made again with the file in it, and nothing else
    // to wake it: only the move itself, heard, has it look again.
    fs::rename(&w, dir.path().join("aside")).unwrap();
    fs::create_dir_all(&w).unwrap();
    fs::write(w.join("x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_folder_removed_wakes_it_to_watch_what_is_there_now() {
    let dir = tempfile::tempdir().unwrap();
    let w = dir.path().join("w");
    fs::create_dir_all(&w).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&w.join("x")));
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Removed and made again with the file in it, and nothing else to
    // wake it: only the removal itself, heard, has it look again.
    fs::remove_dir(&w).unwrap();
    fs::create_dir_all(&w).unwrap();
    fs::write(w.join("x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_folder_it_may_no_longer_read_is_heard_by_the_watch_it_had() {
    let dir = tempfile::tempdir().unwrap();
    let blind = dir.path().join("blind");
    fs::create_dir_all(&blind).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let to_do = waits_on(&blind.join("x"));
    to_dos(dir.path(), "QEST-1", &to_do);
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Written in still, but no longer to be read, so watched afresh by
    // nothing; and a tick since, seen by a to-do more being judged.
    fs::set_permissions(&blind, fs::Permissions::from_mode(0o300)).unwrap();
    let more = format!(r#"{to_do},{{"id":"g","title":"G","doneWhen":{{"check":"true"}}}}"#);
    to_dos(dir.path(), "QEST-1", &more);
    until(&running, |v| state(v, "QEST-1:g") == Some("done"));
    fs::write(blind.join("x"), "").unwrap();
    // To be read again for the folder to be cleared away; heard, with
    // the file, only by the watch it had.
    fs::set_permissions(&blind, fs::Permissions::from_mode(0o700)).unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_folder_two_to_dos_reach_by_two_names_is_heard_once_one_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    fs::create_dir_all(&real).unwrap();
    symlink(&real, dir.path().join("alias")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let by_alias = format!(
        r#"{{"id":"g","title":"G","doneWhen":{{"signal":"file:{}"}}}}"#,
        dir.path().join("alias/y").display()
    );
    let both = format!("{},{by_alias}", waits_on(&real.join("x")));
    to_dos(dir.path(), "QEST-1", &both);
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:g") == Some("waiting"));
    // The to-do reaching it by its own name leaves; the other stays.
    to_dos(dir.path(), "QEST-1", &by_alias);
    until(&running, |v| state(v, "QEST-1:f").is_none());
    fs::write(real.join("y"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:g") == Some("done"));
}

#[test]
fn a_folder_no_to_do_waits_in_any_more_wakes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let was = dir.path().join("was");
    fs::create_dir_all(&was).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A folder where the file beside would be, so each tick says a line.
    fs::create_dir_all(dir.path().join("verdicts.json")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&was.join("x")));
    let (mut running, told) = start_heard(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    // The to-do waiting there leaves for one that waits elsewhere.
    let elsewhere = format!(
        r#"{{"id":"g","title":"G","doneWhen":{{"signal":"file:{}"}}}}"#,
        dir.path().join("x").display()
    );
    to_dos(dir.path(), "QEST-1", &elsewhere);
    until(&running, |v| {
        state(v, "QEST-1:f").is_none() && state(v, "QEST-1:g") == Some("waiting")
    });
    // What the ticks for the to-dos' own change said is let by.
    lines_in_a_second(&mut running, &told);
    fs::write(was.join("y"), "").unwrap();
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "a folder nothing waits in woke it: {said} lines");
}

#[test]
fn what_a_link_in_its_own_place_leads_to_is_still_heard() {
    let dir = tempfile::tempdir().unwrap();
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    symlink(&elsewhere, dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // The daemon writes nothing through the link, so a to-do waiting on
    // a file where it leads is heard as any other, even one under the
    // name its own file goes by.
    to_dos(
        dir.path(),
        "QEST-1",
        &waits_on(&elsewhere.join("verdicts.json")),
    );
    let (_running, _told) = start_heard(dir.path());
    let beside = dir.path().join("verdicts.json");
    daemon_client::until("the file beside the to-dos says it waits", || {
        fs::read_to_string(&beside)
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .is_some_and(|found| state(&found, "QEST-1:f") == Some("waiting"))
    });
    fs::write(elsewhere.join("verdicts.json"), "").unwrap();
    daemon_client::until("the file beside the to-dos says it done", || {
        says_done(&beside, "QEST-1:f")
    });
}

#[test]
fn a_file_waited_on_in_its_own_folder_is_heard_as_it_comes() {
    let dir = tempfile::tempdir().unwrap();
    // Under a folder not yet there, so its making is heard too.
    let wanted = dir.path().join("own/deep/x");
    fs::create_dir_all(dir.path().join("own")).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&wanted));
    let running = start_keeping(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::create_dir_all(wanted.parent().unwrap()).unwrap();
    fs::write(&wanted, "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

/// The daemon laid out as its unit lays it, its verdicts and Joel's
/// word in one folder, `dir`, a folder of its own under it, and its
/// socket served so his word is watched; what it says to its journal
/// is heard a line at a time. `dir/verdicts.json` is a folder, so each
/// tick says a line, and the verdicts read are the ones it keeps.
fn beside_his_word(dir: &Path) -> (Running, mpsc::Receiver<String>) {
    let mut command = command(dir, Path::new("none"));
    command.arg("--settled").arg(dir.join("settled.json"));
    for_the_shell(dir, command)
}

/// The daemon over `dir` with the harness's looks in `dir/looks`,
/// served and heard as `beside_his_word` is.
fn beside_the_looks(dir: &Path) -> (Running, mpsc::Receiver<String>) {
    fs::create_dir_all(dir.join("looks")).unwrap();
    let mut command = command(dir, Path::new("none"));
    command.arg("--looks").arg(dir.join("looks"));
    for_the_shell(dir, command)
}

/// The daemon over `dir` as its unit has it whole: Joel's word and
/// the looks' folder both in `dir`, served and heard as
/// `beside_his_word` is.
fn as_its_unit_has_it(dir: &Path) -> (Running, mpsc::Receiver<String>) {
    fs::create_dir_all(dir.join("looks")).unwrap();
    let mut command = command(dir, Path::new("none"));
    command.arg("--settled").arg(dir.join("settled.json"));
    command.arg("--looks").arg(dir.join("looks"));
    for_the_shell(dir, command)
}

/// Lets a folder be read again as its case ends, however it ends, so
/// what holds it can be cleared away.
struct ReadAgain<'a>(&'a Path);

impl Drop for ReadAgain<'_> {
    fn drop(&mut self) {
        // One that can't be is left to the clearing away, which says so.
        let _ = fs::set_permissions(self.0, fs::Permissions::from_mode(0o700));
    }
}

/// Starts `command` over `dir` serving its socket, so what it keeps
/// for the shell is watched, with a folder of its own and a folder
/// where the file beside would be.
fn for_the_shell(dir: &Path, mut command: Command) -> (Running, mpsc::Receiver<String>) {
    fs::create_dir_all(dir.join("verdicts.json")).unwrap();
    command
        .arg("--socket")
        .arg(dir.join("daemons/to-do.sock"))
        .arg("--own")
        .arg(dir.join("own"));
    heard(command, dir.join("own/verdicts.json"))
}

/// How many ticks the daemon says it ran in the second from now, each
/// by the line of the file beside it couldn't write; what else it
/// says, as of a look it can't read, is no tick.
fn ticks_in_a_second(running: &mut Running, told: &mpsc::Receiver<String>) -> usize {
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut ticks = 0;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match told.recv_timeout(left) {
            Ok(line) if line.contains("couldn't be written") => ticks += 1,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    assert_eq!(running.child.try_wait().unwrap(), None, "the daemon ended");
    ticks
}

/// Whether the daemon falls quiet: what its first ticks go on to say
/// is let by, until a second says none.
fn falls_quiet(running: &mut Running, told: &mpsc::Receiver<String>) -> bool {
    (0..10).any(|_| lines_in_a_second(running, told) == 0)
}

#[test]
fn another_name_beside_joels_word_wakes_nothing_while_no_to_do_waits_there() {
    let dir = tempfile::tempdir().unwrap();
    let (mut running, told) = beside_his_word(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // As another daemon appends to a file of its own in that folder.
    fs::write(dir.path().join("asks.jsonl"), "{}\n").unwrap();
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "a name nothing waits on woke it: {said} lines");
}

#[test]
fn a_name_beside_joels_word_goes_unheard_again_once_no_to_do_waits_there() {
    let dir = tempfile::tempdir().unwrap();
    let apart = dir.path().join("apart");
    fs::create_dir_all(&apart).unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    let (mut running, told) = beside_his_word(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // While one waits toward the folder, another name there is heard.
    fs::write(dir.path().join("y"), "").unwrap();
    refusal(&told).expect("a name beside one waited on brought no tick");
    // The to-do waiting there leaves for one that waits elsewhere,
    // which the verdicts it keeps say once it has judged them so.
    let elsewhere = format!(
        r#"{{"id":"g","title":"G","doneWhen":{{"signal":"file:{}"}}}}"#,
        apart.join("x").display()
    );
    to_dos(dir.path(), "QEST-1", &elsewhere);
    until(&running, |v| {
        state(v, "QEST-1:f").is_none() && state(v, "QEST-1:g") == Some("waiting")
    });
    // What the ticks before that one said is let by.
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    fs::write(dir.path().join("z"), "").unwrap();
    let said = lines_in_a_second(&mut running, &told);
    assert_eq!(said, 0, "a name nothing waits on woke it: {said} lines");
}

#[test]
fn a_to_do_waiting_on_joels_word_itself_is_done_as_it_is_written() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let word = dir.path().join("settled.json");
    to_dos(dir.path(), "QEST-1", &waits_on(&word));
    let (running, _told) = beside_his_word(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    // Written in place, so no name but his word's own says it came.
    fs::write(&word, r#"{"done":{},"notNow":{}}"#).unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_folder_it_reads_made_again_beside_joels_word_is_heard_afresh() {
    for own in ["waiting", "signins"] {
        let dir = tempfile::tempdir().unwrap();
        let (mut running, told) = beside_his_word(dir.path());
        refusal(&told).expect("the daemon said nothing of the file beside");
        fs::remove_dir(dir.path().join(own)).unwrap();
        refusal(&told).unwrap_or_else(|| panic!("{own} going woke no tick"));
        assert!(falls_quiet(&mut running, &told), "it never fell quiet");
        // A name beside his word that is the daemon's own to read: the
        // tick it wakes watches the folder afresh, so a file in it is heard.
        fs::create_dir(dir.path().join(own)).unwrap();
        refusal(&told).unwrap_or_else(|| panic!("{own} made again woke no tick"));
        assert!(falls_quiet(&mut running, &told), "it never fell quiet");
        fs::write(dir.path().join(own).join("github"), "").unwrap();
        refusal(&told).unwrap_or_else(|| panic!("a file in {own} made again woke no tick"));
    }
}

#[test]
fn a_to_do_first_waiting_in_a_shells_folder_it_cant_read_is_heard() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let (mut running, told) = beside_his_word(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // No to-do has waited there yet, so no tick ever asked for its watch.
    let _read_again = ReadAgain(dir.path());
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o300)).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::write(dir.path().join("x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_shells_folder_it_cant_read_reached_by_another_name_is_heard() {
    let dir = tempfile::tempdir().unwrap();
    let apart = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let link = apart.path().join("link");
    symlink(dir.path(), &link).unwrap();
    let (mut running, told) = beside_his_word(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    let _read_again = ReadAgain(dir.path());
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o300)).unwrap();
    // Waited on by a name the daemon was never given for the folder.
    to_dos(dir.path(), "QEST-1", &waits_on(&link.join("x")));
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::write(dir.path().join("x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_folder_apart_it_cant_watch_is_taken_for_no_folder_of_the_shells() {
    let (dir, apart) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let _read_again = ReadAgain(apart.path());
    fs::set_permissions(apart.path(), fs::Permissions::from_mode(0o300)).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&apart.path().join("x")));
    let (mut running, told) = beside_his_word(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    fs::write(dir.path().join("asks.jsonl"), "{}\n").unwrap();
    let ticks = ticks_in_a_second(&mut running, &told);
    assert_eq!(ticks, 0, "a name beside his word woke it: {ticks}");
}

#[test]
fn the_looks_folder_made_again_is_watched_while_a_to_do_waits_in_it() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    let looks = dir.path().join("looks");
    to_dos(dir.path(), "QEST-1", &waits_on(&looks.join("x")));
    let (mut running, told) = as_its_unit_has_it(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // Cleared away and made again: another folder, which the watch
    // kept for the shell isn't on, and whose making says no name of
    // its own.
    fs::remove_dir(&looks).unwrap();
    fs::create_dir(&looks).unwrap();
    // The tick that watches what is there now, before the file comes.
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    fs::write(looks.join("x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_name_beside_joels_word_wakes_nothing_while_a_to_do_waits_among_the_looks() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("looks/x")));
    let (mut running, told) = as_its_unit_has_it(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // Each of the two folders kept for the shell is judged by itself.
    fs::write(dir.path().join("asks.jsonl"), "{}\n").unwrap();
    let ticks = ticks_in_a_second(&mut running, &told);
    assert_eq!(
        ticks, 0,
        "a name beside his word woke it for the looks: {ticks}"
    );
    fs::write(dir.path().join("looks/x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_file_waited_on_among_the_looks_is_done_as_it_comes() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("looks/x")));
    let (running, _told) = beside_the_looks(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::write(dir.path().join("looks/x"), "").unwrap();
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

#[test]
fn a_look_wakes_no_judging_while_no_to_do_waits_among_the_looks() {
    let dir = tempfile::tempdir().unwrap();
    let (mut running, told) = beside_the_looks(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // As the harness leaves a look: told the shell, judging nothing,
    // whatever its name, that of the to-dos' folder elsewhere too.
    fs::write(dir.path().join("looks/a1.json"), "{}").unwrap();
    fs::write(dir.path().join("looks/waiting"), "{}").unwrap();
    let ticks = ticks_in_a_second(&mut running, &told);
    assert_eq!(ticks, 0, "a look nothing waits on woke a judging: {ticks}");
}

#[test]
fn the_folder_of_joels_word_removed_wakes_it() {
    let dir = tempfile::tempdir().unwrap();
    let apart = dir.path().join("apart");
    fs::create_dir_all(&apart).unwrap();
    let mut command = command(dir.path(), Path::new("none"));
    command.arg("--settled").arg(apart.join("settled.json"));
    let (mut running, told) = for_the_shell(dir.path(), command);
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // Gone with no name said, as a folder every to-do needs goes, and
    // with no to-do waiting toward it.
    fs::remove_dir_all(&apart).unwrap();
    refusal(&told).expect("his word's folder going brought no tick");
}
