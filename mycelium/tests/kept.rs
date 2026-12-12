//! A node started with `--mesh`, `--state`, `--steer` and `--waiting`
//! saying those folders when asked where it keeps them, each from the
//! root though it was told them from where it stood, and the rest as
//! its own environment places them: what a process standing elsewhere,
//! in another login's environment, asks it for.
//!
//! Long because each test starts a node of its own, or stands
//! something in where one serves, and runs a link's end or the word
//! that holds a machine off against it.

use std::ffi::OsStr;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;
use serde_json::{Value, json};

/// How long the node has to start, and then to answer.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_node_says_the_folders_its_flags_named() {
    let home = tempfile::tempdir().expect("a home");
    // As the node itself reads where it stands.
    let home = fs::canonicalize(home.path()).expect("the home, with no link in it");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");

    let _node = Running(
        mycelium(
            &home,
            &[
                "node",
                "--machine",
                "kestrel",
                "--mesh",
                "told/mesh",
                "--state",
                "told/state",
                "--steer",
                "told/steer",
                "--waiting",
                "told/waiting",
            ],
        )
        .current_dir(&home)
        .stderr(Stdio::null())
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    let mut asking = UnixStream::connect(&socket).expect("the node is reached");
    asking
        .set_read_timeout(Some(PATIENCE))
        .expect("its answer is waited for");
    asking
        .write_all(b"{\"Keeps\":{}}\n")
        .expect("the node is asked");
    let mut line = String::new();
    BufReader::new(asking)
        .read_line(&mut line)
        .expect("the node answers");
    let said: Value = serde_json::from_str(&line)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"));
    let keeps = &said["Ok"]["Keeps"];

    for (folder, told) in [
        ("mesh", "told/mesh"),
        ("state", "told/state"),
        ("steers", "told/steer"),
        ("waiting", "told/waiting"),
    ] {
        assert_eq!(
            keeps[folder],
            json!(home.join(told)),
            "its {folder} is the folder its flag named, from the root: {said}"
        );
    }
    for (folder, placed) in [
        ("parked", "s/pi/agentic-harness.pi/park-workflow/parked"),
        ("held", "r/mycelium/work.held"),
    ] {
        assert_eq!(
            keeps[folder],
            json!(home.join(placed)),
            "its {folder} is where its own environment places it: {said}"
        );
    }
    assert_eq!(
        keeps["shares"],
        json!({
            "quests": home.join("d/pi/agentic-harness.pi/quest-workflow/quests"),
            "scratch": home.join("k/pi/agentic-harness.pi/quest-workspace"),
            "home": home,
        }),
        "and it shares its account's quests: {said}"
    );

    // What it says is where it keeps: its name and realm are in the
    // state it said, and its store in the mesh it said.
    let kept = |folder: &str, within: &str| {
        Path::new(keeps[folder].as_str().expect("a folder said")).join(within)
    };
    assert_eq!(
        fs::read_to_string(kept("state", "machine")).ok().as_deref(),
        Some("kestrel\n"),
        "its name is recorded in the state it said"
    );
    assert_eq!(
        fs::read_to_string(kept("state", "realm"))
            .ok()
            .as_deref()
            .map(str::trim),
        Some("work"),
        "its realm is kept in the state it said"
    );
    assert!(
        kept("mesh", "messages").is_dir(),
        "its store is opened in the mesh it said"
    );
}

/// Makes `home`'s runtime folder, the account's alone, and the folder
/// its node serves its socket in.
fn runtime_in(home: &Path) -> PathBuf {
    let sockets = home.join("r").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&sockets)
        .expect("its runtime folder is made");
    sockets
}

/// Settles `home`'s machine in the work realm, as a node that ran there
/// left it.
fn settled(home: &Path) {
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("realm"), "work\n").expect("its realm is settled");
}

/// A node serving in `home`, started with `args` from there.
fn serving(home: &Path, args: &[&OsStr]) -> Running {
    runtime_in(home);
    let node = Running(
        mycelium(home, &["node"])
            .args(args)
            .current_dir(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    node
}

/// Something standing where `home`'s node serves, which takes one ask,
/// answers it `answer` where that is a line, and hangs up: what it was
/// asked is sent back.
fn stood_in(home: &Path, answer: Option<String>) -> mpsc::Receiver<String> {
    let listener =
        UnixListener::bind(home.join("r/mycelium/work.sock")).expect("it stands at the socket");
    let (asks, asked) = mpsc::channel();
    std::thread::spawn(move || {
        let Ok((mut asking, _)) = listener.accept() else {
            return;
        };
        let mut line = String::new();
        let mut reading = BufReader::new(asking.try_clone().expect("its other half"));
        let _ = reading.read_line(&mut line);
        let _ = asks.send(line);
        if let Some(answer) = answer {
            let _ = asking.write_all(format!("{answer}\n").as_bytes());
        }
    });
    asked
}

/// A link's end as another machine's node starts it over SSH: in the
/// login `login` holds, whose runtime folder is the one `node`'s node
/// serves in, as one account's is, and whose other folders are its own.
/// Its first line is sent on as it says it, empty where it ended
/// without one.
fn dialled(login: &Path, node: &Path, args: &[&OsStr]) -> (Running, mpsc::Receiver<String>) {
    let mut dialled = Running(
        mycelium(login, &["link"])
            .args(args)
            .env("XDG_RUNTIME_DIR", node.join("r"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the link starts"),
    );
    let says = dialled.0.stdout.take().expect("what it says is kept");
    let (first, said) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(says).read_line(&mut line);
        let _ = first.send(line);
    });
    (dialled, said)
}

/// The hello of a link's end started as [`dialled`] starts one, as the
/// other end would hear it, or what it said as it ended without one.
fn heard((mut dialled, said): (Running, mpsc::Receiver<String>)) -> Result<Value, String> {
    let line = said
        .recv_timeout(PATIENCE)
        .expect("the link says hello or ends");
    if line.is_empty() {
        let mut why = String::new();
        let mut errors = dialled.0.stderr.take().expect("why it ended is kept");
        errors.read_to_string(&mut why).expect("why it ended");
        return Err(why);
    }
    let said: Value = serde_json::from_str(&line)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"));
    Ok(said["Hello"].clone())
}

/// The hello of a link's end started in the login `login` holds beside
/// `node`'s node ([`dialled`]), or what it said as it ended without one.
fn linked(login: &Path, node: &Path, args: &[&OsStr]) -> Result<Value, String> {
    heard(dialled(login, node, args))
}

#[test]
fn a_link_in_another_login_keeps_its_nodes_folders() {
    let node = tempfile::tempdir().expect("the node's home");
    let login = tempfile::tempdir().expect("the login's home");
    let (node, login) = (node.path(), login.path());
    let _node = serving(node, &["--machine", "kestrel"].map(OsStr::new));

    // The login sshd gives a link names none of the folders its node's
    // unit did, so it asks its node: the name it says is the one the
    // node recorded in its own state, and it makes nothing of its own.
    let hello = linked(login, node, &[]).unwrap_or_else(|why| panic!("no hello: {why}"));
    assert_eq!(hello["machine"], "kestrel", "{hello}");
    for own in ["s", "d", "k"] {
        assert!(
            !login.join(own).exists(),
            "it made {own} in its own login, where its node never looks"
        );
    }

    // A folder it is told itself is the one it keeps, whatever its node
    // says: this one's record names the machine another way.
    let own = login.join("own");
    fs::create_dir_all(&own).expect("a state folder of its own");
    fs::write(own.join("realm"), "work\n").expect("its realm is settled");
    fs::write(own.join("machine"), "osprey\n").expect("its name is recorded");
    let hello = linked(login, node, &[OsStr::new("--state"), own.as_os_str()])
        .unwrap_or_else(|why| panic!("no hello: {why}"));
    assert_eq!(hello["machine"], "osprey", "{hello}");
}

// A room's link can come in before its node serves (#816): one that
// ended there would be dialled again up to ten minutes apart.
#[test]
fn a_link_dialled_before_its_node_serves_waits_for_it() {
    let node = tempfile::tempdir().expect("the node's home");
    let login = tempfile::tempdir().expect("the login's home");
    let (node, login) = (node.path(), login.path());
    // Its runtime folder stands, as a login's does, with no node in it.
    runtime_in(node);
    let link = dialled(login, node, &[]);

    // The node starts once the link has: the link finds none serving at
    // its first looks, or, where this machine is quick, one that already
    // does, and either way says hello by the name only its node knows.
    let _node = serving(node, &["--machine", "kestrel"].map(OsStr::new));
    let hello = heard(link).unwrap_or_else(|why| panic!("no hello: {why}"));
    assert_eq!(hello["machine"], "kestrel", "{hello}");
}

#[test]
fn a_link_raises_its_own_limit_on_open_files() {
    let home = tempfile::tempdir().expect("a home");
    // Started with a soft limit of 256, as a Mac's SSH starts a link's
    // end, and with no node to wait for: it says what it raised its
    // limit to before anything else.
    let plain = mycelium(home.path(), &["link"]);
    let mut lowered = std::process::Command::new("sh");
    lowered
        .args(["-c", "ulimit -S -n 256 && exec \"$@\"", "sh"])
        .arg(plain.get_program())
        .args(plain.get_args())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    for (name, value) in plain.get_envs() {
        match value {
            Some(value) => lowered.env(name, value),
            None => lowered.env_remove(name),
        };
    }
    let mut end = Running(lowered.spawn().expect("the link starts"));
    let says = BufReader::new(end.0.stderr.take().expect("what it says is kept"));
    let (telling, told) = mpsc::channel();
    std::thread::spawn(move || {
        for line in says.lines().map_while(Result::ok) {
            if telling.send(line).is_err() {
                break;
            }
        }
    });
    let until = Instant::now() + PATIENCE;
    let mut heard = Vec::new();
    let rose = loop {
        match told.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(line) if line.contains("open files: the soft limit rose from 256 to ") => {
                break true;
            }
            Ok(line) => heard.push(line),
            Err(_) => break false,
        }
    };
    assert!(
        rose,
        "a link's end started with a soft limit of 256 open files never said it \
         raised it: {heard:?}"
    );
}

#[test]
fn a_link_whose_node_cant_say_its_folders_ends() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    // No line holds this folder's name, so its node refuses to say any.
    let unsaid = OsStr::from_bytes(b"told-\xff");
    let _node = serving(
        home,
        &[
            OsStr::new("--machine"),
            OsStr::new("kestrel"),
            OsStr::new("--steer"),
            unsaid,
        ],
    );

    // The link's own login places every folder, and it still works none
    // out for itself: its node knows the ask and can't answer it.
    let why = linked(home, home, &[]).expect_err("a node that can't say its folders");
    assert!(why.contains("steer inboxes"), "{why}");
}

#[test]
fn a_link_asks_a_node_from_before_and_keeps_its_own_folders() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    settled(home);
    let before = "not a request: unknown variant `Keeps`, expected one of `Sessions`, `Machines`";
    let asked = stood_in(home, Some(json!({"Err": before}).to_string()));

    let hello = linked(home, home, &["--machine", "osprey"].map(OsStr::new))
        .unwrap_or_else(|why| panic!("no hello: {why}"));
    assert_eq!(
        asked.try_recv().as_deref(),
        Ok("{\"Keeps\":{}}\n"),
        "it asked its node where it keeps its folders before it said hello"
    );
    assert_eq!(hello["realm"], "work", "{hello}");
}

#[test]
fn a_link_whose_node_answers_nothing_ends() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    settled(home);
    let osprey = ["--machine", "osprey"].map(OsStr::new);

    // One that takes the ask and hangs up has answered nothing.
    let asked = stood_in(home, None);
    let why = linked(home, home, &osprey).expect_err("a node that hangs up");
    assert!(asked.try_recv().is_ok(), "it was asked: {why}");
    assert!(why.contains("answered nothing"), "{why}");
}

#[test]
fn a_link_believes_no_socket_in_a_folder_open_to_others() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let sockets = runtime_in(home);
    settled(home);
    fs::set_permissions(&sockets, fs::Permissions::from_mode(0o755)).expect("opened to others");
    // What stands there says folders of its own choosing.
    let theirs = home.join("theirs");
    let keeps = json!({"Ok": {"Keeps": {
        "steers": theirs, "waiting": theirs, "parked": theirs,
        "held": theirs, "mesh": theirs, "state": home.join("s/mycelium"),
    }}});
    let asked = stood_in(home, Some(keeps.to_string()));

    let why = linked(home, home, &["--machine", "osprey"].map(OsStr::new))
        .expect_err("a socket anyone could have put there");
    assert!(why.contains("is open to others"), "{why}");
    assert!(asked.try_recv().is_err(), "nothing there was asked");
    assert!(!theirs.exists(), "and nothing was made where it said");
}

/// A link's end started as [`dialled`] starts one, once the far end
/// said hello as `far`: each line it says after its own hello is sent
/// on, and an empty one as it ends.
struct Greeted {
    end: Running,
    says: mpsc::Receiver<String>,
}

impl Greeted {
    /// What it says next, empty where it ended without more.
    fn next(&self) -> String {
        self.says
            .recv_timeout(PATIENCE)
            .expect("the link says more or ends")
    }

    /// What it said as it ended, once it has.
    fn ended(mut self) -> String {
        while !self.next().is_empty() {}
        let mut why = String::new();
        let mut errors = self.end.0.stderr.take().expect("why it ended is kept");
        errors.read_to_string(&mut why).expect("why it ended");
        why
    }
}

/// A link's end beside `node`'s node, in the login `login` holds, told
/// the far end is `far` in a hello otherwise its own.
fn greeted(login: &Path, node: &Path, far: &str) -> Greeted {
    met(login, node, far, false)
}

/// A link's end as [`greeted`] starts one, which where `measured` is
/// told of `far`'s machine too, in what the end says of its own.
fn met(login: &Path, node: &Path, far: &str, measured: bool) -> Greeted {
    let mut end = Running(
        mycelium(login, &["link"])
            .env("XDG_RUNTIME_DIR", node.join("r"))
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
    let mut hears = end.0.stdin.take().expect("what it hears is kept");
    writeln!(hears, "{ours}").expect("the far end says hello");
    let (telling, says) = mpsc::channel();
    let far = far.to_owned();
    std::thread::spawn(move || {
        // Held for as long as the end is read, so it hears no end of
        // what the far end says before it is done.
        let mut hears = hears;
        loop {
            let mut line = String::new();
            let read = said.read_line(&mut line);
            let over = !matches!(read, Ok(read) if read > 0);
            let theirs = serde_json::from_str::<Value>(&line)
                .ok()
                .filter(|frame| measured && frame["Machine"].is_object());
            if let Some(mut theirs) = theirs {
                theirs["Machine"]["name"] = json!(far);
                // An end that left already hears none of it.
                let _ = writeln!(hears, "{theirs}");
            }
            if telling.send(line).is_err() || over {
                break;
            }
        }
    });
    Greeted { end, says }
}

/// What `mycelium hold-off` said, run with `args` in the login `home`
/// holds, standing in `home`: whether it ended well, and its words,
/// those it said in error after the rest.
fn held_off(home: &Path, args: &[&str]) -> (bool, String) {
    let said = mycelium(home, &["hold-off"])
        .args(args)
        .current_dir(home)
        .output()
        .expect("the word runs");
    let words = [said.stdout, said.stderr].concat();
    (
        said.status.success(),
        String::from_utf8_lossy(&words).into_owned(),
    )
}

/// How `home`'s node says `machine` stands, if it lists it.
fn stands(home: &Path, machine: &str) -> Option<String> {
    let said = mycelium(home, &["machines", "-o", "json"])
        .output()
        .expect("the word runs");
    let said = String::from_utf8_lossy(&said.stdout);
    let answer: Value = serde_json::from_str(said.lines().next().unwrap_or_default())
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {said}"));
    let machines = answer["Ok"]["Machines"].as_array()?;
    let listed = machines.iter().find(|listed| listed["name"] == machine)?;
    listed["state"].as_str().map(str::to_owned)
}

/// Each time `words` name, as RFC 3339 says one to the second.
fn times(words: &str) -> Vec<&str> {
    words
        .split_whitespace()
        .map(|word| word.trim_end_matches([',', ';', '.', ':']))
        .filter(|word| word.len() == 20 && word.ends_with('Z') && word.contains('T'))
        .collect()
}

// Two rooms prove they carry a line with their home out of the path by
// each holding its home's link off for ten minutes, and nothing let a
// machine refuse the one that dials it: a hand could only stop a node
// (the owner's order for the slice with no hub, 5 December 2026).
#[test]
fn a_machine_held_off_has_its_hello_refused_until_the_time_said() {
    let node = tempfile::tempdir().expect("the node's home");
    let login = tempfile::tempdir().expect("the login's home");
    let (node, login) = (node.path(), login.path());
    let _node = serving(node, &["--machine", "kestrel"].map(OsStr::new));

    // No more than half an hour is held, and what is refused holds
    // nothing.
    let (held, said) = held_off(node, &["osprey", "--minutes", "31"]);
    assert!(!held && said.contains("30"), "31 minutes were held: {said}");
    let admitted = greeted(login, node, "osprey");
    assert!(
        !admitted.next().is_empty(),
        "a word refused held osprey off: {}",
        admitted.ended()
    );

    let (held, said) = held_off(node, &["osprey", "--minutes", "10"]);
    assert!(held, "the word failed: {said}");
    let [until] = times(&said)[..] else {
        panic!("it names no one time the hold ends: {said}");
    };
    assert!(said.contains("osprey"), "it names no machine: {said}");
    let refused = greeted(login, node, "osprey").ended();
    assert!(
        refused.contains("held off") && refused.contains(until),
        "osprey's hello wasn't refused in words naming {until}: {refused}"
    );
    // Only the machine named is held off, and one linked as it is named
    // has its link ended.
    let heron = greeted(login, node, "heron");
    assert!(
        !heron.next().is_empty(),
        "another machine was refused: {}",
        heron.ended()
    );
    let (held, said) = held_off(node, &["heron", "--minutes", "1"]);
    assert!(held, "the word failed: {said}");
    let ended = heron.ended();
    assert!(
        ended.contains("held off"),
        "a link that stood as its machine was held off stood on: {ended}"
    );

    // Said again while it stands, it says the time that stood.
    let (held, said) = held_off(node, &["osprey", "--minutes", "5"]);
    assert!(held, "the word failed: {said}");
    let [stood, sooner] = times(&said)[..] else {
        panic!("it names no time that stood and one that stands: {said}");
    };
    assert_eq!(stood, until, "it says another time stood: {said}");
    let refused = greeted(login, node, "osprey").ended();
    assert!(
        refused.contains(sooner),
        "the refusal names no time said since: {refused}"
    );

    // Lifted, the machine is admitted, and a time that passed or that
    // no word could have said holds nothing off.
    let (held, said) = held_off(node, &["osprey", "--end"]);
    assert!(held && said.contains(sooner), "the word failed: {said}");
    let holds = node.join("s").join("mycelium").join("held-off");
    for kept in [
        None,
        Some("1970-01-02T00:00:00Z"),
        Some("3000-01-01T00:00:00Z"),
    ] {
        if let Some(kept) = kept {
            fs::write(holds.join("osprey"), format!("{kept}\n")).expect("a hold is written");
        }
        let admitted = greeted(login, node, "osprey");
        assert!(
            !admitted.next().is_empty(),
            "osprey was refused with {kept:?} kept: {}",
            admitted.ended()
        );
    }
}

// A link ended for a hold ended outside its own run, so nothing it
// kept was let go: its machine read as linked for as long as the node
// ran, and work could be placed on a machine no line reached (the
// council on the hold-off word, 5 December 2026).
#[test]
fn a_link_a_hold_ends_leaves_its_machine_out_of_reach() {
    let node = tempfile::tempdir().expect("the node's home");
    let login = tempfile::tempdir().expect("the login's home");
    let (node, login) = (node.path(), login.path());
    let _node = serving(node, &["--machine", "kestrel"].map(OsStr::new));

    let heron = met(login, node, "heron", true);
    // Asked until the node has taken what the end was told, each ask a
    // process of its own.
    let asked = Instant::now();
    while stands(node, "heron").as_deref() != Some("ready") {
        assert!(asked.elapsed() < PATIENCE, "heron never read as linked");
    }

    let (held, said) = held_off(node, &["heron", "--minutes", "1"]);
    assert!(held, "the word failed: {said}");
    let ended = heron.ended();
    assert!(
        ended.contains("held off"),
        "a link that stood as its machine was held off stood on: {ended}"
    );
    assert_eq!(
        stands(node, "heron").as_deref(),
        Some("unreachable"),
        "a machine whose link a hold ended reads as linked still"
    );
}

/// Where `home`'s node says it keeps its folders.
fn kept(home: &Path) -> Value {
    let socket = home.join("r").join("mycelium").join("work.sock");
    let mut asking = UnixStream::connect(socket).expect("the node is reached");
    asking
        .set_read_timeout(Some(PATIENCE))
        .expect("its answer is waited for");
    asking
        .write_all(b"{\"Keeps\":{}}\n")
        .expect("the node is asked");
    let mut line = String::new();
    BufReader::new(asking)
        .read_line(&mut line)
        .expect("the node answers");
    let said: Value = serde_json::from_str(&line)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"));
    said["Ok"]["Keeps"].clone()
}

// A node says where it keeps its folders and said nothing of its
// holds, so the word that sets one couldn't tell a node that reads
// them from one started before any was read (the round on omni's
// route to this word, 6 December 2026).
#[test]
fn a_node_says_where_it_reads_its_holds() {
    let home = tempfile::tempdir().expect("a home");
    // As the node itself reads where it stands.
    let home = fs::canonicalize(home.path()).expect("the home, with no link in it");
    // Told its folder from where it stands, it says it from the root.
    let told = ["--machine", "kestrel", "--state", "told/state"];
    let _node = serving(&home, &told.map(OsStr::new));

    let holds = home.join("told").join("state").join("held-off");
    assert_eq!(
        kept(&home)["holds"],
        json!(holds),
        "it says the folder its links read their holds in, from the root"
    );
    // Its word is kept there, and says no more than that it stands:
    // told no folder, told its node's own from where it stands, and
    // told it by a link to it, which names the one folder another way.
    std::os::unix::fs::symlink(home.join("told"), home.join("linked")).expect("a link is made");
    let named = [
        &["osprey", "--minutes", "10"][..],
        &["osprey", "--minutes", "10", "--state", "told/state"],
        &["osprey", "--minutes", "10", "--state", "linked/state"],
        &["osprey", "--end", "--state", "linked/state"],
    ];
    for named in named {
        let (held, said) = held_off(&home, named);
        assert!(held, "the word failed: {said}");
        assert_eq!(
            holds.join("osprey").is_file(),
            !named.contains(&"--end"),
            "the hold isn't kept, or lifted, where its node reads it: {said}"
        );
        assert_eq!(
            said.lines().count(),
            1,
            "a word its node reads, told {named:?}, says more than that it stands: {said}"
        );
    }
}

// A node started before holds were read refuses no link for one, and
// the word answered `is held off until` all the same: whoever held a
// machine off there read that it was, and its link stood (the round
// on omni's route to this word, 6 December 2026).
#[test]
fn the_word_says_when_its_node_reads_no_hold() {
    // One from before holds, which says its folders and no holds; and
    // one from before that ask, which says none.
    let folders = |state: &Path| {
        json!({"Ok": {"Keeps": {
            "steers": "/st", "waiting": "/w", "parked": "/p",
            "held": "/h", "mesh": "/m", "state": state,
        }}})
        .to_string()
    };
    let unknown = "not a request: unknown variant `Keeps`, expected one of `Sessions`, `Machines`";
    for says_folders in [true, false] {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        runtime_in(home);
        let (state, answer) = if says_folders {
            let state = home.join("told");
            let answer = folders(&state);
            (state, answer)
        } else {
            let state = home.join("s").join("mycelium");
            (state, json!({"Err": unknown}).to_string())
        };
        let asked = stood_in(home, Some(answer));

        let (held, said) = held_off(home, &["osprey", "--minutes", "10"]);
        assert!(held, "the word failed: {said}");
        assert!(asked.try_recv().is_ok(), "its node wasn't asked: {said}");
        // The hold is kept all the same, for an end dialled since.
        assert!(
            state.join("held-off").join("osprey").is_file(),
            "the hold isn't kept in its node's own folder: {said}"
        );
        let [_until] = times(&said)[..] else {
            panic!("it names no one time the hold ends: {said}");
        };
        // One that reads its holds and can't yet say so says none
        // too, so the line says which node reads none, and no more.
        let more = said.lines().nth(1).unwrap_or_default();
        assert!(
            more.contains("doesn't say") && more.contains("if it is from before"),
            "it doesn't say its node may read no hold until started again: {said}"
        );
        // Lifted, the same node is said nothing of: a hold it never
        // read is gone, and one it reads was this one.
        fs::remove_file(home.join("r/mycelium/work.sock")).expect("what stood there goes");
        let answer = if says_folders {
            folders(&state)
        } else {
            json!({"Err": unknown}).to_string()
        };
        let _asked = stood_in(home, Some(answer));
        let (lifted, said) = held_off(home, &["osprey", "--end"]);
        assert!(lifted, "the word failed: {said}");
        assert_eq!(said.lines().count(), 1, "a lift says more: {said}");
    }
}

// A word told another folder than its node's keeps a hold no link of
// the machine reads, and said that its node's links stood, as if the
// dialled ends, which keep their node's folder, read it (the council
// on this word's second line, 6 December 2026).
#[test]
fn the_word_says_when_its_node_reads_holds_elsewhere() {
    let home = tempfile::tempdir().expect("a home");
    let home = fs::canonicalize(home.path()).expect("the home, with no link in it");
    let _node = serving(&home, &["--machine", "kestrel"].map(OsStr::new));
    let read = home.join("s").join("mycelium").join("held-off");
    let read = read.to_str().expect("a folder a line holds");

    let elsewhere = ["osprey", "--minutes", "10", "--state", "other"];
    let (held, said) = held_off(&home, &elsewhere);
    assert!(held, "the word failed: {said}");
    assert!(
        home.join("other/held-off/osprey").is_file(),
        "the hold isn't kept where the word was told: {said}"
    );
    let more = said.lines().nth(1).unwrap_or_default();
    assert!(
        more.contains(read) && more.contains("other/held-off") && more.contains("no link"),
        "it doesn't say no link reads a hold kept there: {said}"
    );
    // Lifted there, a hold its node reads stands, and it says so.
    let (lifted, said) = held_off(&home, &["osprey", "--end", "--state", "other"]);
    assert!(lifted, "the word failed: {said}");
    let more = said.lines().nth(1).unwrap_or_default();
    assert!(
        more.contains(read) && more.contains("stands"),
        "it doesn't say a hold its node reads stands: {said}"
    );
}

// A node's answer is read only where each folder it says is whole
// from the root, and `holds` joined those folders with no test that
// asked it of that one: a hand mutant that let through a `holds` not
// whole from the root passed every test (the owner's condition on
// this word's go, 6 December 2026).
#[test]
fn a_node_whose_holds_isnt_whole_from_the_root_isnt_read() {
    let folders = |state: &Path, holds: &Path| {
        json!({"Ok": {"Keeps": {
            "steers": "/st", "waiting": "/w", "parked": "/p",
            "held": "/h", "mesh": "/m", "state": state, "holds": holds,
        }}})
        .to_string()
    };
    for whole in [true, false] {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        runtime_in(home);
        let state = home.join("told");
        let holds = if whole {
            state.join("held-off")
        } else {
            PathBuf::from("held-off")
        };
        let asked = stood_in(home, Some(folders(&state, &holds)));

        let (held, said) = held_off(home, &["osprey", "--minutes", "10"]);
        assert!(asked.try_recv().is_ok(), "its node wasn't asked: {said}");
        let kept = state.join("held-off").join("osprey").is_file();
        if whole {
            assert!(
                held && kept,
                "a node that says its holds whole isn't read: {said}"
            );
            assert_eq!(
                said.lines().count(),
                1,
                "it says more than the hold: {said}"
            );
        } else {
            assert!(
                !held && !kept,
                "a machine is held off by a node whose holds isn't whole from the root: {said}"
            );
            assert!(
                said.contains("isn't whole from the root, held-off"),
                "it doesn't say which folder its node said in part: {said}"
            );
        }
    }
}
