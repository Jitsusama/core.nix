//! A node told its machine's own way and where to write the ways it
//! holds: the file it writes names each machine it holds a way for,
//! its own among them, and none whose way is misshapen, lapsed, said
//! from a time to come or more than it holds.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to write.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A node serving in `home` as kestrel, told its own way is in `way`
/// and to write the ways it holds to `told`.
fn serving(home: &Path, way: &Path, told: &Path) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    let args = ["--machine", "kestrel", "--way"].map(OsStr::new);
    Running(
        mycelium(home, &["node"])
            .args(args)
            .arg(way)
            .arg("--ways")
            .arg(told)
            .current_dir(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    )
}

/// The folder `home`'s node keeps the ways it holds in, made.
fn kept_in(home: &Path) -> PathBuf {
    let ways = home.join("s").join("mycelium").join("ways");
    fs::create_dir_all(&ways).expect("the folder of ways is made");
    ways
}

/// A key as a way says one, told apart by `mark`.
fn key(mark: char) -> String {
    format!(
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI{}",
        mark.to_string().repeat(43)
    )
}

/// The way of `machine` at `address`, as a line says it.
fn way(machine: &str, address: &str) -> String {
    format!("{machine} {address} {} {}", key('d'), key('h'))
}

/// Keeps in `ways`, under `name`, `line` as heard from `from` when
/// `said` ago, or that long from now where it is less than nothing.
fn heard(ways: &Path, name: &str, line: &str, from: &str, said: SignedDuration) {
    let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
    let at = now - said;
    fs::write(
        ways.join(name),
        format!("# heard from {from} at {at}\n{line}\n"),
    )
    .expect("a way is kept");
}

/// What `home`'s node wrote to `told` as it started: each way's line,
/// and the machine each was heard from, in the file's order.
fn written(home: &Path, told: &Path) -> Vec<(String, String)> {
    made(home, told, PATIENCE);
    let text = fs::read_to_string(told).expect("the ways are read");
    let mut held = Vec::new();
    let mut from = None;
    for line in text.lines() {
        if let Some(heard) = line.strip_prefix("# heard from ") {
            let (machine, at) = heard.split_once(" at ").unwrap_or_else(|| {
                panic!("a line says no machine and time a way was heard: {text}")
            });
            at.parse::<Timestamp>()
                .unwrap_or_else(|error| panic!("{at} is no time ({error}): {text}"));
            from = Some(machine.to_owned());
        } else {
            let from = from
                .take()
                .unwrap_or_else(|| panic!("a way is said heard from none: {text}"));
            held.push((line.to_owned(), from));
        }
    }
    held
}

// A room links its siblings by what home's writer tells each of them,
// so one made while home sleeps is linked by a hand. A node that keeps
// the ways it is told, and writes them where the room's own loop reads,
// is the first half of rooms telling each other (the owner's go for the
// slice with no hub, 5 December 2026).
#[test]
fn a_node_writes_the_ways_it_holds_where_it_is_told() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let ways = kept_in(home);
    let hour = SignedDuration::from_hours(1);
    heard(&ways, "osprey", &way("osprey", "10.0.0.8"), "osprey", hour);
    // Passed on by another, it says who by.
    heard(&ways, "heron", &way("heron", "10.0.0.9"), "osprey", hour);
    // A day unsaid by its machine, a way lapses, and its file goes.
    heard(&ways, "tern", &way("tern", "10.0.0.10"), "tern", hour * 25);
    // One said from more than an hour to come is refused.
    heard(
        &ways,
        "gull",
        &way("gull", "10.0.0.11"),
        "gull",
        -(hour * 2),
    );
    // A way is kept under its machine's name alone.
    heard(&ways, "skiff", &way("wren", "10.0.0.12"), "skiff", hour);
    // Each field is one word of its shape, and there are six.
    let more = format!("{} and-more", way("swift", "10.0.0.13"));
    heard(&ways, "swift", &more, "swift", hour);
    heard(&ways, "crane", &way("crane", "crane.local"), "crane", hour);
    let split = way("finch", "10.0.0.14").replace("AAAAC3", "AAAA\tC3");
    heard(&ways, "finch", &split, "finch", hour);
    // None is kept for this machine's own name but its own.
    heard(
        &ways,
        "kestrel",
        &way("kestrel", "10.9.9.9"),
        "osprey",
        hour,
    );

    let own = home.join("way");
    fs::write(&own, format!("{}\n", way("kestrel", "10.0.0.7"))).expect("its own way");
    let told = home.join("told");
    let _node = serving(home, &own, &told);

    let held = written(home, &told);
    let named = |machine: &str, address: &str, from: &str| (way(machine, address), from.to_owned());
    assert_eq!(
        held,
        [
            named("heron", "10.0.0.9", "osprey"),
            named("kestrel", "10.0.0.7", "kestrel"),
            named("osprey", "10.0.0.8", "osprey"),
        ],
        "the node wrote other ways than it holds"
    );
    assert!(
        !ways.join("tern").exists(),
        "a way that lapsed is kept still"
    );
}

// What a room lets in is bounded by what its node holds, so a machine
// that says ways without end fills no room's keys.
#[test]
fn a_node_holds_no_more_than_256_ways() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let ways = kept_in(home);
    for one in 0..300 {
        let machine = format!("room{one:03}");
        let address = format!("10.0.{}.{}", one / 200, one % 200 + 1);
        let said = SignedDuration::from_mins(1);
        heard(&ways, &machine, &way(&machine, &address), &machine, said);
    }
    let own = home.join("way");
    fs::write(&own, format!("{}\n", way("kestrel", "10.0.9.7"))).expect("its own way");
    let told = home.join("told");
    let _node = serving(home, &own, &told);

    let held = written(home, &told);
    assert_eq!(held.len(), 256, "it holds more ways, or fewer, than it may");
    assert!(
        held.contains(&(way("kestrel", "10.0.9.7"), "kestrel".to_owned())),
        "its own way gave place to one it heard"
    );
}

// A way's file names one machine, and a node says only its own.
#[test]
fn a_node_told_another_machines_way_as_its_own_says_none() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let own = home.join("way");
    fs::write(&own, format!("{}\n", way("osprey", "10.0.0.8"))).expect("a way");
    let told = home.join("told");
    let _node = serving(home, &own, &told);

    let held = written(home, &told);
    assert!(
        held.is_empty(),
        "it holds a way it was told as its own that names another: {held:?}"
    );
}
