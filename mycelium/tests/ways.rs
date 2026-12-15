//! A node told its machine's own way and where to write the ways it
//! holds: the file it writes names each machine it holds a way for,
//! its own among them, and none whose way is misshapen, lapsed, said
//! from a time to come or more than it holds. And its links, which say
//! those ways to the machines they reach and keep the ways those say.
//!
//! Long because each test starts a node of its own and speaks to it as
//! a link's far end would, over one set of helpers they all share.

use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use jiff::{SignedDuration, Timestamp};
use process::{made, mycelium};
use serde_json::{Value, json};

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

// What a worker lets in is bounded by what its node holds, so a machine
// that says ways without end fills no worker's keys.
#[test]
fn a_node_holds_no_more_than_256_ways() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let ways = kept_in(home);
    for one in 0..300 {
        let machine = format!("rook{one:03}");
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

/// The far end of a link dialled beside a node, which the test plays.
struct Far {
    end: Running,
    says: mpsc::Receiver<String>,
    hears: ChildStdin,
}

impl Far {
    /// The next frame the end says, within what is left until `by`.
    fn next(&self, by: Instant) -> Value {
        let left = by.saturating_duration_since(Instant::now());
        let line = (self.says.recv_timeout(left))
            .unwrap_or_else(|_| panic!("the link said no more of what was waited for"));
        serde_json::from_str(&line).unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"))
    }

    /// Says `frame` to the end.
    fn say(&mut self, frame: &Value) {
        writeln!(self.hears, "{frame}").expect("the far end says it");
    }

    /// The ways the end says next, each as its line.
    fn ways(&self) -> Vec<String> {
        let by = Instant::now() + PATIENCE;
        loop {
            let frame = self.next(by);
            if let Some(ways) = frame["Ways"]["ways"].as_array() {
                return ways
                    .iter()
                    .map(|said| said["way"].as_str().unwrap_or_default().to_owned())
                    .collect();
            }
        }
    }

    /// Says what the end said its machine declares back to it as this
    /// end's own, so both declare the same: what its node answered,
    /// never what an end says while its node is slow to.
    fn declares_as_it_does(&mut self, far: &str) {
        let by = Instant::now() + PATIENCE;
        let mut theirs = loop {
            let frame = self.next(by);
            if frame["Machine"]["declared"].is_object() {
                break frame;
            }
        };
        theirs["Machine"]["name"] = json!(far);
        self.say(&theirs);
    }

    /// Waits until the end says what its node answered its machine
    /// declares, nothing or not, so what is said after is heard by an
    /// end that knows what it is.
    fn knows_what_it_is(&self) {
        let by = Instant::now() + PATIENCE;
        loop {
            let said = &self.next(by)["Machine"];
            if said["declared"].is_object() || said["declares_nothing"] == json!(true) {
                return;
            }
        }
    }

    /// What the end's log said, once the far end hung up and it ended.
    fn ended(self) -> String {
        let Self {
            mut end,
            says,
            hears,
        } = self;
        drop(hears);
        while says
            .recv_timeout(PATIENCE)
            .is_ok_and(|line| !line.is_empty())
        {}
        let mut log = String::new();
        let mut errors = end.0.stderr.take().expect("its log is kept");
        errors.read_to_string(&mut log).expect("its log is read");
        log
    }
}

/// A link's end beside `home`'s node, come in by a key pinned to
/// `far`, once the far end said hello as that machine, the one that
/// made this one where `maker`, in a hello otherwise the end's own
/// that says it passes ways.
fn linked(home: &Path, far: &str, maker: bool) -> Far {
    linked_after(home, far, maker, || ())
}

/// A link's end as [`linked`] gives it, with `first` done once the end
/// said its hello and before the far end says its own: ahead of
/// anything the end asks its node about a link that stands.
fn linked_after(home: &Path, far: &str, maker: bool, first: impl FnOnce()) -> Far {
    linked_told(home, far, maker, &[], first)
}

/// A link's end as [`linked`] gives it, a maker's never, let in by a
/// key whose line says it was pinned from a way `by` passed on: the
/// word what writes a file of keys from the ways kept sets beside it.
fn linked_by_a_way(home: &Path, far: &str, by: &str) -> Far {
    linked_told(home, far, false, &[("MYCELIUM_FROM_A_WAY", by)], || ())
}

/// A link's end as [`linked_after`] gives it, started with each of
/// `told` in its environment besides, as the line of a file of keys
/// that lets it in may set them.
fn linked_told(
    home: &Path,
    far: &str,
    maker: bool,
    told: &[(&str, &str)],
    first: impl FnOnce(),
) -> Far {
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let mut end = Running(
        mycelium(home, &["ssh", "--from", far])
            // Whatever runs the tests may say it; a link here says
            // only what it is `told`.
            .env_remove("MYCELIUM_FROM_A_WAY")
            .envs(told.iter().copied())
            .env("SSH_ORIGINAL_COMMAND", "mycelium link --realm work")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the link starts"),
    );
    let mut said = BufReader::new(end.0.stdout.take().expect("what it says is kept"));
    let mut hello = String::new();
    said.read_line(&mut hello).expect("its hello is read");
    let mut ours: Value = serde_json::from_str(&hello)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {hello}"));
    ours["Hello"]["machine"] = json!(far);
    ours["Hello"]["releases"] = json!(maker);
    ours["Hello"]["ways"] = json!(true);
    first();
    let mut hears = end.0.stdin.take().expect("what it hears is kept");
    writeln!(hears, "{ours}").expect("the far end says hello");
    let (telling, says) = mpsc::channel();
    std::thread::spawn(move || {
        loop {
            let mut line = String::new();
            let read = said.read_line(&mut line);
            let over = !matches!(read, Ok(read) if read > 0);
            if telling.send(line).is_err() || over {
                break;
            }
        }
    });
    Far { end, says, hears }
}

/// The frame that says `ways`, each a line and how long ago its own
/// machine said it, or how long from now where that is less than
/// nothing.
fn saying(ways: &[(String, SignedDuration)]) -> Value {
    let now = Timestamp::from_second(Timestamp::now().as_second()).expect("a second");
    let ways: Vec<Value> = ways
        .iter()
        .map(|(way, ago)| json!({"way": way, "at": (now - *ago).to_string()}))
        .collect();
    json!({"Ways": {"ways": ways}})
}

/// The way kept in `file` once it is: who it was heard from, and its
/// line.
fn kept(home: &Path, file: &Path) -> (String, String) {
    made(home, file, PATIENCE);
    let text = fs::read_to_string(file).expect("the way is read");
    let (heard, line) = text.split_once('\n').expect("a way is two lines");
    let from = heard
        .strip_prefix("# heard from ")
        .and_then(|heard| heard.split_once(" at "))
        .unwrap_or_else(|| panic!("a way says no machine it was heard from: {text}"));
    (from.0.to_owned(), line.trim_end().to_owned())
}

/// A node serving in `home` as kestrel, told its own way, at
/// 10.0.0.7, and where to write those it holds, with the folder it
/// keeps them in, its own kept there already.
fn kestrel(home: &Path) -> (Running, PathBuf) {
    let ways = kept_in(home);
    let own = home.join("way");
    fs::write(&own, format!("{}\n", way("kestrel", "10.0.0.7"))).expect("its own way");
    let node = serving(home, &own, &home.join("told"));
    // Kept there for its links to say, which none said before it.
    made(home, &ways.join("kestrel"), PATIENCE);
    (node, ways)
}

/// Declares `home`'s machine a worker, as a room is: one paid for.
fn a_worker(home: &Path) {
    let config = home.join("c").join("mycelium");
    fs::create_dir_all(&config).expect("its configuration's folder is made");
    let fence = json!({"builders": [], "forges": [], "secrets": []});
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": true, "taints": [],
        "fence": {"none": fence, "fence": fence, "strict": fence},
    });
    fs::write(config.join("declared.json"), declared.to_string())
        .expect("what it declares is written");
}

// A room made while the others can't reach home is linked by none of
// them: home's writer is the one thing that tells a room its siblings.
// The machine that made a room is the one it believes of every other,
// so what that says of a sibling is kept as said (the owner's go for
// the slice with no hub, 5 December 2026).
#[test]
fn a_link_keeps_the_ways_the_machine_that_made_its_own_says() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut far = linked(home, "skiff", true);

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("skiff", "10.0.0.1"), minute),
        (way("osprey", "10.0.0.8"), minute),
    ]));

    assert_eq!(
        kept(home, &ways.join("osprey")),
        ("skiff".to_owned(), way("osprey", "10.0.0.8")),
        "a way its maker passed on is kept as heard from it"
    );
    assert_eq!(
        kept(home, &ways.join("skiff")),
        ("skiff".to_owned(), way("skiff", "10.0.0.1")),
        "its maker's own way is kept as its own word"
    );
}

// What one worker holds reaches the next by whichever link stands, its
// own way first, since that is what lets the other's passing on be
// believed; a way is never said back to the end it came from.
#[test]
fn a_link_says_the_ways_its_machine_holds_its_own_first() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let hour = SignedDuration::from_hours(1);
    let ways = kept_in(home);
    heard(&ways, "osprey", &way("osprey", "10.0.0.8"), "osprey", hour);
    heard(&ways, "heron", &way("heron", "10.0.0.9"), "skiff", hour);
    heard(&ways, "skiff", &way("skiff", "10.0.0.1"), "skiff", hour);
    let (_node, _) = kestrel(home);

    let far = linked(home, "skiff", true);

    assert_eq!(
        far.ways(),
        [way("kestrel", "10.0.0.7"), way("osprey", "10.0.0.8")],
        "it says its own way, then each it holds that the other end didn't say"
    );
}

// A way heard is written over by no other machine's word of it, so one
// worker can't point its siblings' links for another at itself; and none
// is kept that this node would refuse on reading it.
#[test]
fn a_link_keeps_no_way_passed_on_over_one_it_holds() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let hour = SignedDuration::from_hours(1);
    let ways = kept_in(home);
    heard(&ways, "osprey", &way("osprey", "10.0.0.8"), "osprey", hour);
    let (_node, _) = kestrel(home);
    let mut far = linked(home, "skiff", true);

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("osprey", "10.0.0.66"), minute),
        (way("kestrel", "10.0.0.66"), minute),
        (way("heron", "10.0.0.9"), -(hour * 2)),
        (way("crane", "crane.local"), minute),
        (way("gull", "10.0.0.11"), hour * 25),
        (way("tern", "10.0.0.10"), minute),
    ]));

    // Kept in the order said, so the rest were judged before it.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("skiff".to_owned(), way("tern", "10.0.0.10")),
        "the last way said is kept"
    );
    assert_eq!(
        kept(home, &ways.join("osprey")),
        ("osprey".to_owned(), way("osprey", "10.0.0.8")),
        "a way held was written over by another machine's word of it"
    );
    assert_eq!(
        kept(home, &ways.join("kestrel")),
        ("kestrel".to_owned(), way("kestrel", "10.0.0.7")),
        "this machine's own way was written over by one it heard"
    );
    for refused in ["heron", "crane", "gull"] {
        assert!(
            !ways.join(refused).exists(),
            "a way to {refused} is kept that the node would refuse or let lapse"
        );
    }
}

// Two workers link each other, and neither made the other. What a
// sibling passes on is believed once it has said its own way over its
// own link, which is what home's writer let in, and not before.
#[test]
fn a_sibling_passes_on_ways_once_it_has_said_its_own() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("heron", "10.0.0.9"), minute),
        (way("osprey", "10.0.0.8"), minute),
        (way("tern", "10.0.0.10"), minute),
    ]));

    assert_eq!(
        kept(home, &ways.join("tern")),
        ("osprey".to_owned(), way("tern", "10.0.0.10")),
        "a way a sibling passed on after its own is kept as heard from it"
    );
    assert_eq!(
        kept(home, &ways.join("osprey")),
        ("osprey".to_owned(), way("osprey", "10.0.0.8")),
        "the sibling's own way is kept as its own word"
    );
    assert!(
        !ways.join("heron").exists(),
        "a way passed on by a sibling that had yet to say its own is kept"
    );
    assert!(
        far.ways().contains(&way("kestrel", "10.0.0.7")),
        "it says its own way to a sibling"
    );
}

// The owner's ruling on our council 000027 (650b0f94, 10 December
// 2026): a way kept as heard from its own machine is one the machine
// that made rooms says on to each, which keeps it as its maker's
// word. Any link whose hello said a name wrote such a record, so a
// room let in by a key pinned from a way it had passed on itself,
// under a name no machine holds, said that name's way as its own.
// A machine's own word of its way is kept only over a link that
// something held to its name before it said one.
#[test]
fn an_end_let_in_by_a_key_from_a_way_a_sibling_passed_on_says_no_way_as_its_own_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut far = linked_by_a_way(home, "gull", "osprey");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[(way("gull", "10.0.0.12"), minute)]));

    let log = far.ended();
    assert!(
        !ways.join("gull").exists(),
        "the way of a name only its hello and a sibling's word gave it is kept: {log}"
    );
    assert!(
        log.contains("a way gull said is let go: it is gull's own, and a machine's own word"),
        "and its log says nothing of why: {log}"
    );
}

// The way such a key lets in is one another end passed on, held as
// that end's word and no more. The end the key let in said the very
// way as its own, and the record became its machine's own word,
// under a name only a sibling's word gave it: the hole itself. Over
// such a link the record stands as it was heard.
#[test]
fn an_end_let_in_by_a_key_from_a_way_a_sibling_passed_on_takes_no_record_that_sibling_said() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let minute = SignedDuration::from_mins(1);
    heard(&ways, "gull", &way("gull", "10.0.0.12"), "osprey", minute);
    let mut far = linked_by_a_way(home, "gull", "osprey");
    far.declares_as_it_does("gull");

    far.say(&saying(&[(way("gull", "10.0.0.12"), SignedDuration::ZERO)]));

    let log = far.ended();
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("osprey".to_owned(), way("gull", "10.0.0.12")),
        "a way a sibling passed on is taken as its machine's own word: {log}"
    );
    assert!(
        log.contains("a way gull said is let go: it is gull's own, and a machine's own word"),
        "and its log says nothing of why: {log}"
    );
}

// A pin beside it, which holds with the rule and without: where the
// line of the file of keys names the machine that made this one as
// the one that passed the way on, that maker's word held the far end
// to its name before it spoke, as the maker's own dial of a worker
// does, so the worker's word of its own way is kept as its own.
#[test]
fn an_end_let_in_by_a_key_from_a_way_its_maker_passed_on_says_its_way_as_its_own_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "osprey\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let mut far = linked_by_a_way(home, "tern", "osprey");
    far.declares_as_it_does("tern");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[(way("tern", "10.0.0.10"), minute)]));

    assert_eq!(
        kept(home, &ways.join("tern")),
        ("tern".to_owned(), way("tern", "10.0.0.10")),
        "the way of a room its maker's word held to its name isn't kept as its own word"
    );
}

// Two more pins, which hold with the rule and without. A link
// nothing held to its name still keeps alive the very way already
// held as its machine's own word, or as its maker's once that is
// three hours old: the rule lets no name be taken and no way be
// changed over such a link, and no pair of rooms lapse for their
// maker's silence that kept each other by their own word before it
// (the owner's order, 81ea86fd, 10 December 2026).
#[test]
fn an_end_no_maker_passed_on_still_moves_the_time_of_the_very_way_held_as_its_own_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let line = way("gull", "10.0.0.12");
    heard(&ways, "gull", &line, "gull", SignedDuration::from_hours(2));
    let laid = fs::read_to_string(ways.join("gull")).expect("the record laid is read");
    let mut far = linked_by_a_way(home, "gull", "osprey");
    far.declares_as_it_does("gull");

    far.say(&saying(&[(line.clone(), SignedDuration::from_mins(1))]));

    let log = far.ended();
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("gull".to_owned(), line),
        "the way held as its own word is no longer so: {log}"
    );
    let now = fs::read_to_string(ways.join("gull")).expect("the record is read");
    assert_ne!(
        now, laid,
        "its own word moved no time of the way held: {log}"
    );
}

#[test]
fn an_end_no_maker_passed_on_still_takes_the_very_way_its_maker_said_three_hours_before() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "10.0.0.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(4));
    let mut far = linked_by_a_way(home, "gull", "osprey");
    far.declares_as_it_does("gull");

    far.say(&saying(&[(line.clone(), SignedDuration::from_mins(1))]));

    let log = far.ended();
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("gull".to_owned(), line),
        "a way its maker said four hours before isn't taken as its machine's own word: {log}"
    );
}

// One more pin, which holds before the rule below and after it. A
// way kept as a machine's own word is what lets that machine's key
// in, the line saying the way was heard from the machine itself.
// Nothing held such an end to its name ahead, and its word keeps the
// very way alive; the record that vouches for it is the one its key
// was pinned from, so what it passes on is kept, as two workers that
// kept each other by their own word pass ways on through their
// maker's silence.
#[test]
fn an_end_let_in_by_a_key_from_its_own_word_of_its_way_passes_ways_on() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "gull", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "gull");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line, minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    assert_eq!(
        kept(home, &ways.join("tern")),
        ("gull".to_owned(), way("tern", "192.0.2.10")),
        "a way passed on by an end its own word of its way let in isn't kept as heard from it"
    );
}

// Three more pins, which hold before the rule below and after it
// (our council 000039: F1, F8, F10, F16 and F20). The name a way is
// kept as heard from moves under a link that stands, by rules kept
// on purpose, while the way itself stands: the maker's word of the
// very way takes the record back, and a machine's own word takes it
// once its maker's is three hours old. The end a key pinned from
// that way let in is the same machine through each, so it passes
// ways on through each: no pair of rooms goes deaf to the other as
// their maker comes back, or as it falls silent.
#[test]
fn an_end_its_own_word_let_in_passes_ways_on_once_its_maker_takes_its_way_back() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "gull", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "gull");
    far.declares_as_it_does("gull");
    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line.clone(), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("gull".to_owned(), way("tern", "192.0.2.10")),
        "a way passed on by an end its own word of its way let in"
    );

    // Kept in the order said, so gull's was judged by then.
    let mut maker = linked(home, "skiff", true);
    maker.say(&saying(&[
        (line.clone(), minute),
        (way("wren", "192.0.2.13"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("wren")),
        ("skiff".to_owned(), way("wren", "192.0.2.13")),
        "a way the maker says"
    );
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("skiff".to_owned(), line.clone()),
        "the maker's word of the very way held takes the record back"
    );

    far.say(&saying(&[
        (line, minute),
        (way("plover", "192.0.2.14"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("plover")),
        ("gull".to_owned(), way("plover", "192.0.2.14")),
        "the same end passes no way on once its maker took its way back"
    );
}

// The same end where its maker had taken its way back before the
// link began: the line that let it in names the end's own machine,
// as the key was pinned from its own word, and the record under
// its name is its maker's by then. Which of the two the way is
// held as heard from is no matter to whose key it is, and an end
// so let in passes ways on as it did (our council 000042: F25, F38
// and F43).
#[test]
fn an_end_its_own_word_let_in_passes_ways_on_though_its_maker_held_its_way_as_it_linked() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "gull");
    far.declares_as_it_does("gull");
    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line.clone(), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("gull".to_owned(), way("tern", "192.0.2.10")),
        "a way passed on by an end its own word let in, whose way its maker held by then"
    );
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("skiff".to_owned(), line),
        "its own word took no record its maker said two hours before"
    );
}

// The same end where a sibling held its way as it linked: a room
// three hours gone comes back and dials every room, and one beside
// this one says its way on before its own link here says ways, so
// the record under its name is that sibling's as the key lets it
// in and as it first says ways. The key was pinned from the end's
// own word all the same, and its maker's word of the very way
// takes the record back within the hour: the way was settled as
// gone at the end's first ways, so an honest room passed no way on
// for as long as that link stood, where a look by then found none
// (our council 000043: F60).
#[test]
fn an_end_its_own_word_let_in_passes_ways_on_once_its_maker_takes_back_a_way_a_sibling_held() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(
        &ways,
        "gull",
        &line,
        "osprey",
        SignedDuration::from_hours(1),
    );
    let mut far = linked_by_a_way(home, "gull", "gull");
    far.declares_as_it_does("gull");
    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line.clone(), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));
    // Frames are heard in the order said, so its ways were judged
    // by the time this is answered.
    far.say(&json!({"Start": {"ask": 1, "start": {"work": {}, "command": ["/none"]}}}));
    let by = Instant::now() + PATIENCE;
    while far.next(by)["Started"]["ask"] != json!(1) {}
    assert!(
        !ways.join("tern").exists(),
        "a way passed on by an end whose way a sibling holds is kept"
    );

    let mut maker = linked(home, "skiff", true);
    maker.say(&saying(&[
        (line.clone(), minute),
        (way("wren", "192.0.2.13"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("wren")),
        ("skiff".to_owned(), way("wren", "192.0.2.13")),
        "a way the maker says"
    );
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("skiff".to_owned(), line.clone()),
        "the maker's word of the very way held takes the record back"
    );

    far.say(&saying(&[
        (line, minute),
        (way("plover", "192.0.2.14"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("plover")),
        ("gull".to_owned(), way("plover", "192.0.2.14")),
        "an end its own word let in passes no way on once its maker took back the way a \
         sibling held as it linked"
    );
}

#[test]
fn an_end_its_makers_word_let_in_passes_ways_on_once_its_own_word_takes_the_record() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    // A record laid as kestrel was made names skiff, so the way
    // skiff passed on holds gull to its name ahead. A maker kept on
    // an end's first word holds none, and is the case below.
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(4));
    let mut far = linked_by_a_way(home, "gull", "skiff");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line.clone(), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    assert_eq!(
        kept(home, &ways.join("tern")),
        ("gull".to_owned(), way("tern", "192.0.2.10")),
        "a way passed on by an end whose own word took its maker's record three hours on"
    );
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("gull".to_owned(), line),
        "its own word took no record its maker said four hours before"
    );
}

// The case above stood over a maker kept on an end's first word
// until 10 December 2026, and wanted that maker's record taken. A
// room beside this one may say that word before its maker does, so
// the way such a maker passed on holds no end to its name, and the
// word of an end nothing held makes no way heard from that maker its
// own, however long ago it was said (our council on the weighing
// again, 000050: F2, F7, F18). The record stays the maker's. That
// such an end passes no way on is the case below.
#[test]
fn an_end_a_first_word_makers_way_let_in_takes_no_record_that_maker_said() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    // skiff says first that it made kestrel, and is kept on that
    // word, which holds no end to its name ahead.
    let _maker = linked(home, "skiff", true);
    let state = home.join("s").join("mycelium");
    made(home, &state.join("made-by"), PATIENCE);
    assert!(state.join("said-made-by").exists(), "kept with its mark");
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(4));
    let mut far = linked_by_a_way(home, "gull", "skiff");
    far.declares_as_it_does("gull");

    far.say(&saying(&[(line.clone(), SignedDuration::from_mins(1))]));

    let log = far.ended();
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("skiff".to_owned(), line),
        "its own word took a record a first-word maker said four hours before: {log}"
    );
}

// What the case above held neither way. Such an end had said the
// very way held, and the record was read as its maker's whether laid
// as the machine was made or kept on an end's first word, so the
// end read as one whose own way stood and what it passed on was
// kept: a room first to say it made this one passed a way on under
// another's name, let that name's key in by it, and through that
// end said ways under any name not held. A record kept on a first
// word bears out no end for this either (our council 000054: F11;
// the owner's seat, bf130797, 10 December 2026, once a walk of 38
// rooms found the mark on none).
#[test]
fn an_end_a_first_word_makers_way_let_in_passes_no_way_on() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    // skiff says first that it made kestrel, and is kept on that
    // word, which holds no end to its name ahead.
    let _maker = linked(home, "skiff", true);
    let state = home.join("s").join("mycelium");
    made(home, &state.join("made-by"), PATIENCE);
    assert!(state.join("said-made-by").exists(), "kept with its mark");
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "skiff");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line, minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    let log = far.ended();
    assert!(
        !ways.join("tern").exists(),
        "a way passed on by an end a first-word maker's way let in is kept: {log}"
    );
    // Judged and refused, as one from any end whose own way doesn't
    // stand: no file is kept either where the way is never judged
    // (our council on the cut, 000062: F2, F9, F16, F20).
    let refused = "it is a way to tern, and one passed on is kept only from the machine that \
                   made this one or from one that has said its own way over its own link";
    assert!(
        log.contains(refused),
        "its way to tern goes unjudged, or is refused in other words: {log}"
    );
}

// A line of a file of keys written from a way says so in one word,
// the machine that passed the way on or, as what wrote such lines
// before they named one says it, the word `1`. A key let in by a
// line that names none was read as no way's key at all, so the end
// it let in was vouched for by a first-word maker's way as a hand's
// key's end is: the cut above missed it (our council on that cut,
// 000067: F56, F67, F71).
#[test]
fn an_end_a_ways_key_naming_no_passer_let_in_passes_no_way_on() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    // skiff says first that it made kestrel, and is kept on that
    // word, which holds no end to its name ahead.
    let _maker = linked(home, "skiff", true);
    let state = home.join("s").join("mycelium");
    made(home, &state.join("made-by"), PATIENCE);
    assert!(state.join("said-made-by").exists(), "kept with its mark");
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "1");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line, minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    let log = far.ended();
    assert!(
        !ways.join("tern").exists(),
        "a way passed on by an end a way's key let in, its line naming no passer, is kept: {log}"
    );
    let refused = "it is a way to tern, and one passed on is kept only from the machine that \
                   made this one or from one that has said its own way over its own link";
    assert!(
        log.contains(refused),
        "its way to tern goes unjudged, or is refused in other words: {log}"
    );
}

// And the reach of that: a maker kept by a record laid as the
// machine was made vouches for such an end as it did, so workers
// whose keys were written before a line named its passer still
// pass ways on among themselves.
#[test]
fn an_end_a_ways_key_naming_no_passer_let_in_passes_ways_on_by_a_laid_makers_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "skiff", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "1");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line, minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    assert_eq!(
        kept(home, &ways.join("tern")),
        ("gull".to_owned(), way("tern", "192.0.2.10")),
        "an end whose very way a laid maker said passes no way on"
    );
}

#[test]
fn an_end_a_siblings_word_let_in_passes_ways_on_once_its_maker_says_the_very_way() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), "skiff\n").expect("the record laid as it was made");
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(
        &ways,
        "gull",
        &line,
        "osprey",
        SignedDuration::from_hours(1),
    );
    let mut far = linked_by_a_way(home, "gull", "osprey");
    far.declares_as_it_does("gull");

    // Kept in the order said, so gull's was judged by then.
    let minute = SignedDuration::from_mins(1);
    let mut maker = linked(home, "skiff", true);
    maker.say(&saying(&[
        (line.clone(), minute),
        (way("wren", "192.0.2.13"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("wren")),
        ("skiff".to_owned(), way("wren", "192.0.2.13")),
        "a way the maker says"
    );
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("skiff".to_owned(), line.clone()),
        "the maker's word of the very way held takes the record back"
    );

    far.say(&saying(&[
        (line, minute),
        (way("tern", "192.0.2.10"), minute),
    ]));
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("gull".to_owned(), way("tern", "192.0.2.10")),
        "an end whose very way its maker says, key and all, passes no way on"
    );
}

// Our council 000034 (F1, F6, F12): an end counted as one that had
// said its own way wherever a way stood under its name as that
// machine's own word, whatever let the end in. A key pinned from a
// way a sibling passed on is that sibling's word, and a link it let
// in outlives the record: once the machine itself, held to its
// name, said its own way, the end the sibling's key let in passed
// ways on by a record that key was never pinned from. Such an end
// is vouched for by the record its key came from and no other.
#[test]
fn an_end_a_siblings_word_let_in_passes_no_way_on_by_a_record_of_its_names_own_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let line = way("gull", "192.0.2.12");
    heard(&ways, "gull", &line, "gull", SignedDuration::from_hours(2));
    let mut far = linked_by_a_way(home, "gull", "osprey");
    far.declares_as_it_does("gull");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (line.clone(), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    let log = far.ended();
    assert!(
        !ways.join("tern").exists(),
        "a way passed on by an end a sibling's word let in is kept: {log}"
    );
    assert!(
        log.contains("a way gull said is let go: it is a way to tern, and one passed on is kept"),
        "and its log says nothing of why: {log}"
    );
    assert_eq!(
        kept(home, &ways.join("gull")),
        ("gull".to_owned(), line),
        "the way held as its name's own word stands no longer: {log}"
    );
}

// Any end can say in its hello that it made this machine, and one
// nobody made keeps the first that does as its maker. Every machine
// made is a worker, so a maker's word of ways counts only on one, and
// a lasting machine keeps none from an end that says it made it (our
// council, 5 December 2026).
#[test]
fn a_machine_that_is_no_worker_keeps_no_way_from_one_that_says_it_made_it() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, ways) = kestrel(home);
    let mut far = linked(home, "skiff", true);
    far.knows_what_it_is();

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("skiff", "10.0.0.1"), minute),
        (way("osprey", "10.0.0.8"), minute),
    ]));
    let log = far.ended();

    assert!(
        log.contains("said ways it holds, which are let go"),
        "its log says nothing of ways let go: {log}"
    );
    for unkept in ["skiff", "osprey"] {
        assert!(
            !ways.join(unkept).exists(),
            "a way to {unkept} is kept on a machine nobody made, from one that says it did"
        );
    }
}

// What a machine declares is its node's to say, and a link asks it
// as it opens. Until it answers, an end can't tell a worker from a
// machine nobody made, so what one that says it made it says of ways
// is neither kept nor let go: it waits, and the log says so (our
// council's second round, 5 December 2026).
#[test]
fn a_makers_ways_wait_while_the_node_has_yet_to_say_what_its_machine_declares() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (node, ways) = kestrel(home);
    // The node goes once the link stands, so it answers nothing the
    // end asks it from its hello on.
    let mut far = linked_after(home, "skiff", true, || drop(node));

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("skiff", "10.0.0.1"), minute),
        (way("osprey", "10.0.0.8"), minute),
    ]));
    let log = far.ended();

    assert!(
        log.contains("which wait until kestrel's node has said whether kestrel is a worker"),
        "its log says nothing of ways that wait: {log}"
    );
    for unkept in ["skiff", "osprey"] {
        assert!(
            !ways.join(unkept).exists(),
            "a way to {unkept} is kept before the node said what its machine declares"
        );
    }
}

// A person's lasting machines keep their links by what the person
// declares, so ways cross no link between two of them, nor between one
// and a machine it didn't make.
#[test]
fn ways_cross_no_link_between_machines_that_are_neither_kin_nor_both_workers() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let (_node, ways) = kestrel(home);
    let mut far = linked(home, "osprey", false);

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[(way("osprey", "10.0.0.8"), minute)]));
    let log = far.ended();

    assert!(
        log.contains("said ways it holds, which are let go"),
        "its log says nothing of ways let go: {log}"
    );
    assert!(
        !ways.join("osprey").exists(),
        "a way is kept from a machine that neither made this one nor is a worker beside it"
    );
}

// A room whose own way is held is taken at its word for a name none
// is held for. Where the machine that made this one says no way of
// its own that name is free, so a room that said a way under it, with
// a key of its own, was let in as the maker by whatever reads the
// ways. The maker's way is its own word over its own link, and no
// other's (our council's second round, 5 December 2026).
#[test]
fn a_sibling_passes_on_no_way_to_the_machine_that_made_this_one() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    // skiff made kestrel, which keeps it as the one that did before
    // it says a way to it; skiff says none of its own.
    let maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("skiff", "192.0.2.66"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    // Kept in the order said, so the one before it was judged.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("osprey".to_owned(), way("tern", "192.0.2.10")),
        "a way a sibling passed on after its own is kept"
    );
    assert!(
        !ways.join("skiff").exists(),
        "a way to the machine that made this one is kept from a sibling"
    );
    let log = far.ended();
    assert!(
        !log.contains("skiff"),
        "its log names the machine whose way it let go, which tells it the record: {log}"
    );
}

// A way's file is read within 4,096 bytes, and a line of the longest
// words a way takes is longer than that. One kept so stood unread: it
// held its name against every word but its machine's own, was never
// said on and never lapsed (our council on the ways a link says, 5
// December 2026).
#[test]
fn a_link_keeps_no_way_longer_than_one_is_read_within() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut far = linked(home, "skiff", true);
    // An end yet to hear what its machine declares lets the long way
    // go where it waits, in other words than these (our council
    // 000036: F11, F18).
    far.knows_what_it_is();
    let key = |mark: &str| format!("ssh-{} {}", "x".repeat(1020), mark.repeat(1024));
    let lengthy = format!("osprey 192.0.2.8 {} {}", key("d"), key("h"));

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("skiff", "192.0.2.1"), minute),
        (lengthy, minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    // Kept in the order said, so the one before it was judged.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("skiff".to_owned(), way("tern", "192.0.2.10")),
        "a way its maker passed on after the long one is kept"
    );
    assert!(
        !ways.join("osprey").exists(),
        "a way longer than its file is read within is kept all the same"
    );
    let log = far.ended();
    assert!(
        log.contains("its way to osprey can't be kept"),
        "its log says nothing of the way let go: {log}"
    );
}

// Which machine made this one is known once an end says it did. Until
// then no way can be refused for naming it, so the log says, once a
// link, that a way passed on was judged without it: a reading of the
// log shows which rooms ran so (the owner's word, 5 December 2026).
#[test]
fn a_link_says_when_a_way_is_passed_on_with_no_maker_kept() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("tern", "192.0.2.10"), minute),
        (way("skiff", "192.0.2.1"), minute),
    ]));

    assert_eq!(
        kept(home, &ways.join("skiff")),
        ("osprey".to_owned(), way("skiff", "192.0.2.1")),
        "a way a sibling passed on after its own is kept"
    );
    let log = far.ended();
    let said = log
        .matches("no machine is kept as the one that made this one")
        .count();
    assert_eq!(said, 1, "its log says it other than once: {log}");
}

// A machine's name is one whatever the case of its letters, to what
// dials and lets keys in by the ways a node holds. A sibling that said
// a way under the maker's name in other letters was past the rule that
// keeps the maker's way its own word (our council, 6 December 2026).
#[test]
fn a_sibling_passes_on_no_way_to_its_maker_in_other_letters() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("Skiff", "192.0.2.66"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    // Kept in the order said, so the one before it was judged.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("osprey".to_owned(), way("tern", "192.0.2.10")),
        "a way a sibling passed on after its own is kept"
    );
    assert!(
        !ways.join("Skiff").exists(),
        "a way to the machine that made this one is kept from a sibling"
    );
    let log = far.ended();
    assert!(
        !log.to_lowercase().contains("skiff"),
        "its log names the machine whose way it let go, which tells it the record: {log}"
    );
}

// The record of which machine made this one is written whole by the
// node, under a name a machine goes by. One that reads and names none,
// as a hand or a failing disk leaves it, read as a maker no way could
// name, so the rule was off with nothing said. It is no record of a
// maker, and every way passed on is let go as where it can't be read
// (our council, 6 December 2026).
#[test]
fn a_record_of_the_maker_that_names_no_machine_keeps_no_way_passed_on() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    fs::write(home.join("s").join("mycelium").join("made-by"), "\n")
        .expect("a record that names no machine");
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    // Its own way is its own word, kept whatever the record says.
    assert_eq!(
        kept(home, &ways.join("osprey")),
        ("osprey".to_owned(), way("osprey", "192.0.2.8")),
        "the far end's own way is kept"
    );
    let log = far.ended();
    assert!(
        log.contains("it is a way to tern, passed on while the maker's record can't be read"),
        "its log says nothing of the way let go: {log}"
    );
    assert!(
        !ways.join("tern").exists(),
        "a way is kept passed on while the record names no machine"
    );
}

// Which machine the record names is no secret where the record was
// laid as the machine was made: the node says it as `made_by` of its
// machine to every end that takes facts, one weighed against the
// record too, so two rooms one machine made can tell each other. No
// line's silence about the name is to be read as keeping it there:
// what is kept from such an end is a record kept on an end's first
// word, which the node says to none (the council on ac9aac95, F7, 7
// December 2026).
#[test]
fn an_end_weighed_against_a_laid_record_hears_which_machine_made_this_one() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, _ways) = kestrel(home);
    fs::write(home.join("s").join("mycelium").join("made-by"), "skiff\n")
        .expect("the record laid as it was made");
    // osprey says it made kestrel, against what the record names.
    let far = linked(home, "osprey", true);
    let by = Instant::now() + PATIENCE;
    let said = loop {
        let frame = far.next(by);
        if frame["Machine"]["declared"].is_object() {
            break frame;
        }
    };
    assert_eq!(
        said["Machine"]["made_by"],
        json!("skiff"),
        "its machine as its node measured it says which machine made it: {said}"
    );
    let log = far.ended();
    assert!(
        log.contains("osprey says its way in releases this machine, whose record names another"),
        "and it was an end weighed against the record that heard it: {log}"
    );
}

// The other half of that (the council on 0a51bdfb, F6, 8 December
// 2026): a record kept on an end's first word bears a mark, and the
// node says its name to none, an end weighed against it least of
// all. The pin above ran a laid record alone, so nothing held that
// the marked one stays unsaid in the frame an end reads.
#[test]
fn an_end_weighed_against_a_record_kept_on_a_first_word_hears_no_maker() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, _ways) = kestrel(home);
    // skiff says first that it made kestrel, and is kept on that word.
    let maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let state = home.join("s").join("mycelium");
    made(home, &state.join("made-by"), PATIENCE);
    assert!(state.join("said-made-by").exists(), "kept with its mark");
    // osprey says it made kestrel, against what the record names.
    let far = linked(home, "osprey", true);
    let by = Instant::now() + PATIENCE;
    let said = loop {
        let frame = far.next(by);
        if frame["Machine"]["declared"].is_object() {
            break frame;
        }
    };
    assert_eq!(
        said["Machine"]["made_by"],
        Value::Null,
        "its machine says which machine a first word named: {said}"
    );
    let log = far.ended();
    assert!(
        log.contains("osprey says its way in releases this machine, whose record names another"),
        "and it was an end weighed against the record that heard none: {log}"
    );
    assert!(!log.contains("skiff"), "nor does its log name it: {log}");
}

// HBZALA, 7 December 2026: a way passed on under the name of the
// machine that made this one was refused in a line of its own, ahead
// of every other, and an end's lines go to the log of the machine that
// dialled it. So any end that could pass a way, one that had said none
// of its own too, read which machine the record holds by the names it
// tried. Such an end reads of that name what it reads of any.
#[test]
fn a_way_under_the_makers_name_reads_as_any_from_an_end_that_said_none_of_its_own() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("skiff", "192.0.2.66"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    let log = far.ended();
    for name in ["skiff", "tern"] {
        let as_any = format!(
            "it is a way to {name}, and one passed on is kept only from the machine that made \
             this one or from one that has said its own way over its own link"
        );
        assert!(
            log.contains(&as_any),
            "its way to {name} is refused in other words than any name reads: {log}"
        );
        assert!(!ways.join(name).exists(), "a way to {name} is kept");
    }
}

// The same of an end whose own way is held: where the maker said its
// own way, one that differs is refused as any that differs from the
// one held, and the maker's stands.
#[test]
fn a_way_that_differs_from_the_makers_own_is_refused_as_any_that_differs() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let minute = SignedDuration::from_mins(1);
    maker.say(&saying(&[(way("skiff", "10.0.0.1"), minute)]));
    let own = ("skiff".to_owned(), way("skiff", "10.0.0.1"));
    assert_eq!(kept(home, &ways.join("skiff")), own, "its own word");
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("skiff", "192.0.2.66"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    // Kept in the order said, so the one before it was judged.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("osprey".to_owned(), way("tern", "192.0.2.10")),
        "a way a sibling passed on after its own is kept"
    );
    assert_eq!(kept(home, &ways.join("skiff")), own, "the maker's stands");
    let log = far.ended();
    assert!(
        log.contains("its way to skiff differs from the one held, heard from skiff"),
        "it is refused in other words than any that differs: {log}"
    );
}

// What that silence doesn't hold (the council on 0a51bdfb: F1, F4,
// F10, F11, F12, F15, 8 December 2026), pinned so that none reads it
// as more than it is. An end whose own way is held is kept at its
// word for any other name, so the maker's name tells by what it
// leaves behind: a second way under another name differs from the
// first and is refused so, and a second under the maker's is let go
// as the first was.
#[test]
fn a_second_way_under_the_makers_name_is_let_go_as_the_first_was() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("skiff", "192.0.2.66"), minute),
        (way("skiff", "192.0.2.67"), minute),
        (way("tern", "192.0.2.10"), minute),
        (way("tern", "192.0.2.11"), minute),
        (way("wren", "192.0.2.12"), minute),
    ]));

    // Kept in the order said, so each before it was judged.
    assert_eq!(
        kept(home, &ways.join("wren")),
        ("osprey".to_owned(), way("wren", "192.0.2.12")),
        "a way a sibling passed on after its own is kept"
    );
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("osprey".to_owned(), way("tern", "192.0.2.10")),
        "the first said under another name stands"
    );
    assert!(!ways.join("skiff").exists(), "neither under the maker's");
    let log = far.ended();
    assert!(
        log.contains("its way to tern differs from the one held, heard from osprey"),
        "the second under another name is refused as one that differs: {log}"
    );
    assert_eq!(
        (log.matches(" is let go").count(), log.contains("skiff")),
        (1, false),
        "and the maker's draws no line, named or not: {log}"
    );
}

// Nor does the maker's name take a place among the ways a node
// holds: with the folder full, a way under any other name is refused
// as one too many, and one under the maker's is let go with no line.
#[test]
fn a_way_under_the_makers_name_is_let_go_unsaid_where_no_more_are_held() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");
    let minute = SignedDuration::from_mins(1);
    far.say(&saying(&[(way("osprey", "192.0.2.8"), minute)]));
    let own = ("osprey".to_owned(), way("osprey", "192.0.2.8"));
    assert_eq!(kept(home, &ways.join("osprey")), own, "its own word");
    // Kestrel's own and osprey's are held, and 254 more fill it.
    for one in 0..254 {
        let machine = format!("rook{one:03}");
        let address = format!("10.0.{}.{}", one / 200, one % 200 + 1);
        heard(&ways, &machine, &way(&machine, &address), &machine, minute);
    }

    far.say(&saying(&[
        (way("skiff", "192.0.2.66"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    let log = far.ended();
    assert!(
        log.contains("its way to tern is one more than the 256 a node holds"),
        "a way under another name is refused as one too many: {log}"
    );
    assert!(!ways.join("tern").exists(), "and isn't kept");
    assert!(!ways.join("skiff").exists(), "nor is the maker's");
    assert_eq!(
        (log.matches(" is let go").count(), log.contains("skiff")),
        (1, false),
        "which draws no line, named or not: {log}"
    );
}

// The maker's way is its own word alone in its time too (the same
// council, F2 and F5): the same way said by a sibling as of later
// moves the time of any other name's, and leaves the maker's as its
// own link said it, so no sibling keeps a way to the maker from
// lapsing.
#[test]
fn a_sibling_moves_no_time_of_the_way_the_maker_said() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let minute = SignedDuration::from_mins(1);
    maker.say(&saying(&[(way("skiff", "10.0.0.1"), minute)]));
    let own = ("skiff".to_owned(), way("skiff", "10.0.0.1"));
    assert_eq!(kept(home, &ways.join("skiff")), own, "its own word");
    let as_said = fs::read_to_string(ways.join("skiff")).expect("the maker's way");
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");
    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));
    let terns = ("osprey".to_owned(), way("tern", "192.0.2.10"));
    assert_eq!(kept(home, &ways.join("tern")), terns, "a way passed on");
    let terns_as_said = fs::read_to_string(ways.join("tern")).expect("the way to tern");

    // Half an hour to come, which is within what a way may be said
    // ahead by.
    let later = SignedDuration::from_mins(-30);
    far.say(&saying(&[
        (way("skiff", "10.0.0.1"), later),
        (way("tern", "192.0.2.10"), later),
        (way("wren", "192.0.2.12"), minute),
    ]));

    // Kept in the order said, so those before it were judged.
    assert_eq!(
        kept(home, &ways.join("wren")),
        ("osprey".to_owned(), way("wren", "192.0.2.12")),
        "a way a sibling passed on after them is kept"
    );
    assert_eq!(
        kept(home, &ways.join("tern")),
        terns,
        "the way to tern stands"
    );
    assert_ne!(
        fs::read_to_string(ways.join("tern")).expect("the way to tern"),
        terns_as_said,
        "and its time moved to the later it was said as of"
    );
    assert_eq!(
        fs::read_to_string(ways.join("skiff")).expect("the maker's way"),
        as_said,
        "the maker's way, its time with it, is as its own link said it"
    );
    let log = far.ended();
    assert_eq!(
        (log.matches(" is let go").count(), log.contains("skiff")),
        (0, false),
        "and neither draws a line: {log}"
    );
}

// A name in other letters is another file where letters' case tells
// files apart, so none is held under it and a way that differs from
// the maker's own is let go unsaid there, where under the name as
// the maker says it it is refused as one that differs (the same
// council, F9). A volume that folds case reads the maker's own file
// under either, and refuses a way in other letters, the maker's own
// among them, as one whose way held stands unread, since that file
// names it in the maker's letters (council 000013, F5 and F12). So
// there this pin returns having held nothing, and the pin after it
// holds that line on either kind of volume.
#[test]
fn a_way_under_the_makers_name_in_other_letters_is_let_go_unsaid_though_it_differs() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let minute = SignedDuration::from_mins(1);
    maker.say(&saying(&[(way("skiff", "10.0.0.1"), minute)]));
    let own = ("skiff".to_owned(), way("skiff", "10.0.0.1"));
    assert_eq!(kept(home, &ways.join("skiff")), own, "its own word");
    if ways.join("SKIFF").exists() {
        // This volume folds case, as a Mac's does unless told not to.
        return;
    }
    let mut far = linked(home, "osprey", false);
    far.declares_as_it_does("osprey");

    far.say(&saying(&[
        (way("osprey", "192.0.2.8"), minute),
        (way("Skiff", "192.0.2.66"), minute),
        (way("tern", "192.0.2.10"), minute),
    ]));

    // Kept in the order said, so the one before it was judged.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("osprey".to_owned(), way("tern", "192.0.2.10")),
        "a way a sibling passed on after its own is kept"
    );
    assert_eq!(kept(home, &ways.join("skiff")), own, "the maker's stands");
    let held = fs::read_dir(&ways).expect("the ways held");
    let names: Vec<String> = held
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.eq_ignore_ascii_case("skiff"))
        .collect();
    assert_eq!(names, ["skiff"], "and none is kept in other letters");
    let log = far.ended();
    assert_eq!(
        (
            log.matches(" is let go").count(),
            log.to_lowercase().contains("skiff")
        ),
        (0, false),
        "and it draws no line, named or not: {log}"
    );
}

// Council 000014 (F3, F6 and F12), 8 December 2026, the pin: what a
// volume that folds case gives a name in other letters is the
// maker's own file, whose way names it in the maker's letters. Laid
// so here where the volume tells case apart (on one that folds the
// maker's own word is that file already), a way in those letters is
// refused as one whose way held stands unread, whether it differs
// from the maker's own or is the same, and neither as one that
// differs. A link says a refusal once, so each is said by an end of
// its own (council 000016, F1, F4, F10 and F13).
#[test]
fn a_way_in_other_letters_over_a_file_in_the_makers_is_refused_as_held_unread() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    let mut maker = linked(home, "skiff", true);
    assert_eq!(maker.ways(), [way("kestrel", "10.0.0.7")]);
    let minute = SignedDuration::from_mins(1);
    maker.say(&saying(&[(way("skiff", "10.0.0.1"), minute)]));
    let own = ("skiff".to_owned(), way("skiff", "10.0.0.1"));
    assert_eq!(kept(home, &ways.join("skiff")), own, "its own word");
    if !ways.join("Skiff").exists() {
        // This volume tells case apart: the file a folding one finds.
        heard(&ways, "Skiff", &way("skiff", "10.0.0.1"), "skiff", minute);
    }
    let said = [
        ("osprey", "192.0.2.8", "192.0.2.66", "tern"),
        ("gannet", "192.0.2.9", "10.0.0.1", "shag"),
    ];
    for (end, its, skiffs, after) in said {
        let mut far = linked(home, end, false);
        far.declares_as_it_does(end);

        far.say(&saying(&[
            (way(end, its), minute),
            (way("Skiff", skiffs), minute),
            (way(after, "192.0.2.10"), minute),
        ]));

        // Kept in the order said, so the one before it was judged.
        assert_eq!(
            kept(home, &ways.join(after)),
            (end.to_owned(), way(after, "192.0.2.10")),
            "a way {end} passed on after its own is kept"
        );
        assert_eq!(kept(home, &ways.join("skiff")), own, "the maker's stands");
        let log = far.ended();
        assert!(
            log.contains("the way held to Skiff stands unread: it names skiff"),
            "{skiffs} is refused as one whose way held stands unread: {log}"
        );
        assert!(
            !log.contains("differs"),
            "and not as one that differs: {log}"
        );
    }
}

// A room stopped hard as a way was written kept a file of no bytes
// under a sibling's name (read on a room, 10 December 2026). Nothing
// reads such a file as a way, so it lapsed by no time it said, and
// held its name against every word but its machine's own from then
// on. A file of no bytes is no record: the node lets it go as it
// reads its ways. And a file whose bytes are no way lapses a day
// after it was written, as a way does a day after it was said.
#[test]
fn a_node_lets_go_a_way_kept_as_no_bytes_and_one_that_is_no_way_a_day_on() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let ways = kept_in(home);
    let hour = SignedDuration::from_hours(1);
    heard(&ways, "osprey", &way("osprey", "10.0.0.8"), "osprey", hour);
    fs::write(ways.join("tern"), "").expect("a file of no bytes");
    fs::write(ways.join("gull"), "no way\n").expect("a file that is no way");
    fs::write(ways.join("wren"), "no way\n").expect("another");
    let day_on = std::time::SystemTime::now() - Duration::from_secs(25 * 60 * 60);
    (fs::File::options().write(true).open(ways.join("gull")))
        .and_then(|file| file.set_modified(day_on))
        .expect("written more than a day ago");

    let own = home.join("way");
    fs::write(&own, format!("{}\n", way("kestrel", "10.0.0.7"))).expect("its own way");
    let told = home.join("told");
    let _node = serving(home, &own, &told);

    let held = written(home, &told);
    let named = |machine: &str, address: &str, from: &str| (way(machine, address), from.to_owned());
    assert_eq!(
        held,
        [
            named("kestrel", "10.0.0.7", "kestrel"),
            named("osprey", "10.0.0.8", "osprey"),
        ],
        "the node wrote other ways than it holds"
    );
    assert!(
        !ways.join("tern").exists(),
        "a file of no bytes is kept still"
    );
    assert!(
        !ways.join("gull").exists(),
        "a file that is no way, written a day ago, is kept still"
    );
    assert!(
        ways.join("wren").exists(),
        "a file that is no way lapsed within its day"
    );
}

// Between two of its node's reads a link finds the file as it is. A
// file of no bytes under a name is none held for it there too, so
// the word of that name's own machine, or of the machine that made
// this one, is kept over it as over none, and nothing is said of a
// way held that stands unread.
#[test]
fn a_link_keeps_a_way_over_a_file_of_no_bytes_as_over_none() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    a_worker(home);
    let (_node, ways) = kestrel(home);
    // Laid once the node has read its ways, as a stop leaves one.
    fs::write(ways.join("osprey"), "").expect("a file of no bytes");
    let mut maker = linked(home, "skiff", true);

    let minute = SignedDuration::from_mins(1);
    maker.say(&saying(&[
        (way("skiff", "10.0.0.1"), minute),
        (way("osprey", "10.0.0.8"), minute),
        (way("tern", "10.0.0.10"), minute),
    ]));

    // Kept in the order said, so the one before it was judged.
    assert_eq!(
        kept(home, &ways.join("tern")),
        ("skiff".to_owned(), way("tern", "10.0.0.10")),
        "a way its maker passed on after it is kept"
    );
    let text = fs::read_to_string(ways.join("osprey")).expect("the way is read");
    assert_eq!(
        text.lines().nth(1),
        Some(way("osprey", "10.0.0.8").as_str()),
        "a way its maker passed on is kept over a file of no bytes"
    );
    let log = maker.ended();
    assert!(
        !log.contains("stands unread"),
        "and it is refused as no way held that stands unread: {log}"
    );
}
