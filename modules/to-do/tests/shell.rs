//! What wakes the daemon in a folder kept for the shell, his word's or
//! the looks': a name there wakes a judging only while a to-do waits
//! toward that folder, his word's own among them, and what a receptor
//! caught wakes none; and what its journal is told of a look that
//! leaves what waits. What wakes it in a folder of its own is in
//! `hears.rs`.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

mod common;
mod said;
mod started;
mod wakes;
use common::{Running, state, to_dos, until};
use said::{heard, refusal};
use started::{command, written};
use wakes::{lines_in_a_second, waits_on};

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

/// The daemon over `dir` as its unit has it whole: Joel's word, the
/// looks' folder and the receptors' all in `dir`, served and heard as
/// `beside_his_word` is.
fn as_its_unit_has_it(dir: &Path) -> (Running, mpsc::Receiver<String>) {
    fs::create_dir_all(dir.join("looks")).unwrap();
    fs::create_dir_all(dir.join("receptors")).unwrap();
    let mut command = command(dir, Path::new("none"));
    command.arg("--settled").arg(dir.join("settled.json"));
    command.arg("--looks").arg(dir.join("looks"));
    command.arg("--caught").arg(dir.join("receptors"));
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

/// The daemon beside Joel's word once `own`, a folder it reads, was
/// removed and made again, and it fell quiet.
fn made_again(dir: &Path, own: &str) -> (Running, mpsc::Receiver<String>) {
    let (mut running, told) = beside_his_word(dir);
    refusal(&told).expect("the daemon said nothing of the file beside");
    fs::remove_dir(dir.join(own)).unwrap();
    refusal(&told).unwrap_or_else(|| panic!("{own} going woke no tick"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // A name beside his word that is the daemon's own to read: the
    // tick it wakes watches the folder afresh.
    fs::create_dir(dir.join(own)).unwrap();
    refusal(&told).unwrap_or_else(|| panic!("{own} made again woke no tick"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    (running, told)
}

#[test]
fn its_folder_of_to_dos_made_again_beside_joels_word_is_heard_afresh() {
    let dir = tempfile::tempdir().unwrap();
    let (_running, told) = made_again(dir.path(), "waiting");
    fs::write(dir.path().join("waiting/github"), "").unwrap();
    refusal(&told).expect("a file in the folder made again woke no tick");
}

#[test]
fn its_folder_of_sign_ins_made_again_beside_joels_word_is_heard_afresh() {
    let dir = tempfile::tempdir().unwrap();
    let (_running, told) = made_again(dir.path(), "signins");
    fs::write(dir.path().join("signins/github"), "").unwrap();
    refusal(&told).expect("a file in the folder made again woke no tick");
}

#[test]
fn a_sign_in_in_its_folder_made_again_hurries_a_check_backing_off() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    // A check that fails for want of a sign-in, so it backs off.
    let signed_in = dir.path().join("signins/github");
    let to_do = format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"check":"test -e {}"}}}}"#,
        signed_in.display()
    );
    to_dos(dir.path(), "QEST-1", &to_do);
    // The folder's going hurries it once more, which fails as the first.
    let (running, _told) = made_again(dir.path(), "signins");
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    fs::write(&signed_in, "signed in").unwrap();
    // Within five seconds, where its next run by itself is half a
    // minute off at the least.
    until(&running, |v| state(v, "QEST-1:f") == Some("done"));
}

/// Whether `own`, a folder the daemon reads beside Joel's word, still
/// wakes it once it was moved aside and another made under its name.
fn moved_aside_still_wakes_it(own: &str) -> usize {
    let dir = tempfile::tempdir().unwrap();
    let (mut running, told) = beside_his_word(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    let aside = dir.path().join("aside");
    fs::rename(dir.path().join(own), &aside).unwrap();
    fs::create_dir(dir.path().join(own)).unwrap();
    refusal(&told).unwrap_or_else(|| panic!("{own} made again woke no tick"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    fs::write(aside.join("github"), "").unwrap();
    lines_in_a_second(&mut running, &told)
}

#[test]
fn its_folder_of_to_dos_moved_aside_and_made_again_is_heard_no_more() {
    let said = moved_aside_still_wakes_it("waiting");
    assert_eq!(said, 0, "the folder moved aside woke it: {said} lines");
}

#[test]
fn its_folder_of_sign_ins_moved_aside_and_made_again_is_heard_no_more() {
    let said = moved_aside_still_wakes_it("signins");
    assert_eq!(said, 0, "the folder moved aside woke it: {said} lines");
}

/// What the daemon says up to the next line of verdicts it couldn't
/// write, which each of its ticks ends with here, within five seconds.
fn says_in_a_tick(told: &mpsc::Receiver<String>) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut said = Vec::new();
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(line) = told.recv_timeout(left) else {
            break;
        };
        let last = line.contains("couldn't be written");
        said.push(line);
        if last {
            break;
        }
    }
    said
}

/// The first line `wanted` takes of what the daemon says within five
/// seconds, whichever tick says it, with that tick read to its end.
fn says_in_some_tick(
    told: &mpsc::Receiver<String>,
    wanted: impl Fn(&String) -> bool,
) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let tick = says_in_a_tick(told);
        if let Some(line) = tick.into_iter().find(&wanted) {
            return Some(line);
        }
    }
    None
}

#[test]
fn a_folder_it_reads_made_again_that_it_cant_watch_is_said_once() {
    let dir = tempfile::tempdir().unwrap();
    let (mut running, told) = beside_his_word(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    let signins = dir.path().join("signins");
    fs::remove_dir(&signins).unwrap();
    // The removal's tick is read before quiet is judged, so a daemon
    // slow to it isn't taken for one that has ticked and gone quiet.
    refusal(&told).expect("its sign-ins going woke no tick");
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // Made closed to reading, which a watch needs, under a name that
    // wakes nothing, then given the name the daemon reads it by.
    let closed = dir.path().join("closed");
    let _read_again = ReadAgain(&signins);
    fs::create_dir(&closed).unwrap();
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o300)).unwrap();
    fs::rename(&closed, &signins).unwrap();
    let unwatched = |line: &String| line.contains("can't be watched");
    let said = says_in_some_tick(&told, unwatched);
    let said = said.expect("the folder it can't watch was never said");
    assert!(said.starts_with("<4>"), "not said as a warning: {said}");
    assert!(said.contains("signins"), "the folder isn't named: {said}");
    // Another tick asks again, is refused again, and says nothing more.
    fs::write(dir.path().join("waiting/stir"), "").unwrap();
    let again = says_in_a_tick(&told);
    let whole = |line: &String| line.contains("couldn't be written");
    assert!(again.last().is_some_and(whole), "no whole tick: {again:?}");
    assert!(!again.iter().any(unwatched), "said again: {again:?}");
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
fn what_a_receptor_caught_wakes_no_judging() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("waiting")).unwrap();
    to_dos(dir.path(), "QEST-1", &waits_on(&dir.path().join("x")));
    let (mut running, told) = as_its_unit_has_it(dir.path());
    until(&running, |v| state(v, "QEST-1:f") == Some("waiting"));
    assert!(falls_quiet(&mut running, &told), "it never fell quiet");
    // A receptor writes at a rate of its own: what it caught is told
    // to the shell, and no to-do is judged again for it.
    written(
        &dir.path().join("receptors/github.items.json"),
        r#"{"source":"github","realm":"work","items":[]}"#,
    );
    let ticks = ticks_in_a_second(&mut running, &told);
    assert_eq!(ticks, 0, "what a receptor caught woke a judging: {ticks}");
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

/// The next line the daemon says of a look that left, within five
/// seconds.
fn left(told: &mpsc::Receiver<String>) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while let Some(rest) = deadline.checked_duration_since(Instant::now()) {
        match told.recv_timeout(rest) {
            Ok(line) if line.contains(" left: ") => return Some(line),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    None
}

#[test]
fn the_journal_is_told_why_a_look_left_what_waits() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("looks/a1.json");
    // Made as the case runs: a look three days old has gone quiet, so
    // one of a fixed day never waits once that day is three days past.
    let at = jiff::Timestamp::now();
    let look = |stands: &str| {
        format!(
            r#"{{"v":1,"id":"a1","kind":"page","title":"A Page",
            "target":"https://example.com/a","at":"{at}",{stands}}}"#
        )
    };
    fs::create_dir_all(dir.path().join("looks")).unwrap();
    written(&file, &look(r#""state":"waiting""#));
    // Its first tick is past its first reading of the looks, so the
    // look was served as waiting, with nobody watching the socket.
    let (_running, told) = beside_the_looks(dir.path());
    refusal(&told).expect("the daemon said nothing of the file beside");
    // As its session takes it back, by the harness's own word for it.
    written(&file, &look(r#""state":"resolved","how":"taken back""#));
    assert_eq!(
        left(&told).as_deref(),
        Some("<6>to-do: look \"a1\" left: its session took it back"),
        "the journal wasn't told why the look left"
    );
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
