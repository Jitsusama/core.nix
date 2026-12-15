//! A node told where to keep the lines of its holds, by `--holds-kept`
//! or its unit's `MYCELIUM_HOLDS_KEPT`, keeps them in that folder, made
//! for its account alone, and says so as it starts; one whose folder
//! can't be made there starts all the same and says it keeps none.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::process::Child;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A home for a node, its runtime folder made, and the folder that
/// stands for a disk an image swap keeps.
fn home() -> tempfile::TempDir {
    let home = tempfile::tempdir().expect("a home");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.path().join("r"))
        .expect("its runtime folder is made");
    fs::create_dir(home.path().join("kept-disk")).expect("the kept disk");
    home
}

/// Starts a node under `home` with `flags`, `said` in its environment,
/// and waits until it serves; its journal is `home`'s `journal`.
fn started(home: &Path, flags: &[&str], said: Option<&Path>) -> Running {
    let mut words = vec!["node", "--machine", "kestrel"];
    words.extend_from_slice(flags);
    let mut node = mycelium(home, &words);
    node.env_remove("MYCELIUM_HOLDS_KEPT");
    if let Some(said) = said {
        node.env("MYCELIUM_HOLDS_KEPT", said);
    }
    let journal = fs::File::create(home.join("journal")).expect("its journal is made");
    let node = Running(node.stderr(journal).spawn().expect("the node starts"));
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    node
}

/// What the node under `home` wrote to its journal.
fn journal(home: &Path) -> String {
    fs::read_to_string(home.join("journal")).expect("its journal")
}

/// The bits others than its owner have on `folder`, or none where it
/// isn't a folder.
fn open_to_others(folder: &Path) -> Option<u32> {
    let found = fs::symlink_metadata(folder).ok()?;
    found.is_dir().then(|| found.permissions().mode() & 0o077)
}

// On a worker the node's state is on the boot disk, which an image swap
// replaces, so the lines kept there go with it. A node told a folder
// on a disk that is kept keeps them there.
#[test]
fn a_node_told_a_folder_keeps_its_holds_lines_there_for_its_account_alone() {
    let home = home();
    let home = home.path();
    let kept = home.join("kept-disk").join("holds");
    let node = started(
        home,
        &["--holds-kept", kept.to_str().expect("a path")],
        None,
    );
    assert_eq!(
        open_to_others(&kept),
        Some(0),
        "the folder is made, for its account alone: {}",
        journal(home)
    );
    let said = format!(
        "keeps the lines of its holds, to come back after a boot, in {}",
        kept.display()
    );
    assert!(
        journal(home).contains(&said),
        "and says so: {}",
        journal(home)
    );
    assert!(
        !home.join("s").join("mycelium").join("comes-back").exists(),
        "and none in its state"
    );
    drop(node);
}

// A unit starts whichever build its link names, and a build from
// before the flag refuses it, so a unit says the folder in the node's
// environment, which such a build reads past.
#[test]
fn a_unit_says_the_folder_in_the_nodes_environment() {
    let home = home();
    let home = home.path();
    let kept = home.join("kept-disk").join("holds");
    let node = started(home, &[], Some(&kept));
    assert_eq!(
        open_to_others(&kept),
        Some(0),
        "the folder its unit said is made: {}",
        journal(home)
    );
    drop(node);

    // One not named whole from the root is said and left out.
    let other = self::home();
    let other = other.path();
    let node = started(other, &[], Some(Path::new("kept-disk/holds")));
    assert!(
        journal(other).contains("isn't named whole from the root"),
        "a name that isn't whole is said: {}",
        journal(other)
    );
    drop(node);
}

// A disk that isn't there yet has no folder made where it will stand:
// the node makes the folder named and none above it, starts all the
// same, and says it keeps no line until the folder can be made.
#[test]
fn a_folder_whose_disk_isnt_there_is_made_nowhere_and_the_node_starts() {
    let home = home();
    let home = home.path();
    let kept = home.join("no-disk").join("node").join("holds");
    let node = started(
        home,
        &["--holds-kept", kept.to_str().expect("a path")],
        None,
    );
    assert!(
        !home.join("no-disk").exists(),
        "nothing is made above the folder named"
    );
    let said = journal(home);
    assert!(
        said.contains("can't keep the lines of its holds in") && said.contains("no-disk"),
        "and it says it keeps none there, and why: {said}"
    );
    drop(node);
}

// A node given the flag, whose unit says the variable too, keeps the
// folder its flag names: the one its unit said is not made.
#[test]
fn a_flag_names_the_folder_over_what_the_unit_says() {
    let home = home();
    let home = home.path();
    let flagged = home.join("kept-disk").join("flagged");
    let said = home.join("kept-disk").join("said");
    let flag = format!("--holds-kept={}", flagged.display());
    let node = started(home, &[&flag], Some(&said));
    assert_eq!(
        open_to_others(&flagged),
        Some(0),
        "the folder its flag names is made: {}",
        journal(home)
    );
    assert_eq!(
        open_to_others(&said),
        None,
        "and the one its unit said is not"
    );
    drop(node);
}

// What a boot would bring back was read by nobody but the node: on a
// worker the folder is its account's alone. `holds kept` asks the node
// and prints a line for each session it keeps, with how it stands.
// The line laid here says its session was refused for good in this
// boot, so the node under test begins nothing by it.
#[cfg(target_os = "linux")]
#[test]
fn holds_kept_prints_a_line_for_each_session_the_node_keeps() {
    let home = home();
    let home = home.path();
    let kept = home.join("kept-disk").join("holds");
    let node = started(
        home,
        &["--holds-kept", kept.to_str().expect("a path")],
        None,
    );
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id").expect("this boot's id");
    let line = format!(
        r#"{{"id":"c1","boot":"an-earlier-boot","since":"2026-12-09T05:00:00Z","folder":"/home/kestrel/harbour","session":"s-c1","address":"LANE01","again":{{"boot":"{}","at":"2026-12-10T05:00:00Z","why":"its folder is gone"}}}}"#,
        boot.trim()
    );
    fs::write(kept.join("c1.json"), line).expect("a line an earlier boot left");

    let told = mycelium(home, &["holds", "kept"])
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("holds kept runs");
    let (out, err) = (
        String::from_utf8_lossy(&told.stdout),
        String::from_utf8_lossy(&told.stderr),
    );
    assert!(told.status.success(), "it is answered: {err}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 1, "a line for the one session kept: {out}");
    for said in [
        r#""session":"s-c1""#,
        r#""was":"c1""#,
        r#""state":"failed""#,
        r#""why":"its folder is gone""#,
    ] {
        assert!(lines[0].contains(said), "it says {said}: {out}");
    }
    drop(node);
}

/// `holds kept` run under `home`, to its end.
fn asked_kept(home: &Path) -> std::process::Output {
    mycelium(home, &["holds", "kept"])
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("holds kept runs")
}

/// What `holds kept`, run under `home`, says where it is refused:
/// all it says on stderr, with nothing on stdout.
fn refused(home: &Path) -> String {
    let told = asked_kept(home);
    let (out, err) = (
        String::from_utf8_lossy(&told.stdout),
        String::from_utf8_lossy(&told.stderr),
    );
    assert!(!told.status.success(), "it is refused: {out}");
    assert!(out.is_empty(), "and prints no line: {out}");
    err.trim_end().to_owned()
}

// A refusal that says only what is wrong leaves its reader to find
// what works (the person, 11 December 2026: «we need this entire
// system to be way less fragile»). A node whose folder of lines is
// gone, or is one it won't read, refused `holds kept` by what was
// wrong alone. Its asker may be the person at a prompt, so each
// refusal says what mends it, then that no call of mycelium's does
// and who is told of it, and names no call. And what it says mends
// it does: the folder held as its node's alone again, it is answered.
#[test]
fn holds_kept_refused_for_its_folder_ends_by_who_is_told_of_it() {
    const TELLS: &str = "it is judged anew at each ask, and no call of mycelium's mends that: a \
                         session that meets this tells its orchestrator, as a finding";
    let home = home();
    let home = home.path();
    let kept = home.join("kept-disk").join("holds");
    let node = started(
        home,
        &["--holds-kept", kept.to_str().expect("a path")],
        None,
    );
    fs::remove_dir(&kept).expect("the folder is taken away");
    let gone = refused(home);
    assert!(gone.contains("isn't there"), "its folder is gone: {gone}");
    assert!(
        gone.contains("; what mends it is that folder made again as its node's account's alone"),
        "it says what mends it: {gone}"
    );
    assert!(gone.ends_with(TELLS), "it ends by who is told: {gone}");
    assert!(!gone.contains('`'), "and names no call: {gone}");

    fs::DirBuilder::new()
        .mode(0o750)
        .create(&kept)
        .expect("a folder open to a group");
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o750)).expect("opened to a group");
    let unread = refused(home);
    assert!(
        unread.contains("can't be read"),
        "its folder is one it won't read: {unread}"
    );
    assert!(
        unread.contains("; what mends it is that folder held as its node's account's alone"),
        "it says what mends it: {unread}"
    );
    assert!(unread.ends_with(TELLS), "it ends by who is told: {unread}");
    assert!(!unread.contains('`'), "and names no call: {unread}");

    fs::set_permissions(&kept, fs::Permissions::from_mode(0o700)).expect("its node's alone");
    let told = asked_kept(home);
    assert!(
        told.status.success(),
        "held as its node's alone again, it is answered: {}",
        String::from_utf8_lossy(&told.stderr)
    );
    drop(node);
}

// A hand, a unit or an agent that asks which holds a node keeps must
// tell a machine where no node answers from a node that refused. On
// 10 December 2026 a hand on a room, run with no runtime folder,
// looked for its node in the temporary folder, found none, and ended
// 1, as every refusal did and as a build from before the word did
// for a hold named «kept»: nothing told the three apart. A node that
// isn't there now ends as what is needed isn't answering (69), with
// the socket it was looked for at on stderr and nothing on stdout.
#[test]
fn holds_kept_where_no_node_answers_ends_by_a_code_of_its_own_and_names_the_socket() {
    let home = home();
    let home = home.path();

    let told = mycelium(home, &["holds", "kept"])
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_REALM")
        .output()
        .expect("holds kept runs");
    let (out, err) = (
        String::from_utf8_lossy(&told.stdout),
        String::from_utf8_lossy(&told.stderr),
    );
    assert_eq!(
        told.status.code(),
        Some(69),
        "it ends as its node not answering, not as a refusal: {err}"
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    assert!(
        err.contains(&format!("no node answers at {}", socket.display())),
        "and names the socket it looked at: {err}"
    );
    assert!(out.is_empty(), "and prints no line: {out}");
}

// A command told no login's runtime folder and a temporary folder of
// its own looks for its node in that folder, as a fenced command and
// each case here does: where no node answers there it ends as its
// node not answering (69) and names the socket it looked at.
#[cfg(not(target_os = "macos"))]
#[test]
fn holds_kept_told_a_temporary_folder_alone_looks_for_its_node_there() {
    let home = home();
    let home = home.path();
    let temporary = home.join("t");
    fs::create_dir(&temporary).expect("a temporary folder of its own");

    let told = mycelium(home, &["holds", "kept"])
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_REALM")
        .env_remove("XDG_RUNTIME_DIR")
        .env("TMPDIR", &temporary)
        .output()
        .expect("holds kept runs");
    let (out, err) = (
        String::from_utf8_lossy(&told.stdout),
        String::from_utf8_lossy(&told.stderr),
    );
    assert_eq!(
        told.status.code(),
        Some(69),
        "it ends as its node not answering: {err}"
    );
    let socket = temporary.join("mycelium").join("work.sock");
    assert!(
        err.contains(&format!("no node answers at {}", socket.display())),
        "and names the socket it looked at, in that folder: {err}"
    );
    assert!(out.is_empty(), "and prints no line: {out}");
}
