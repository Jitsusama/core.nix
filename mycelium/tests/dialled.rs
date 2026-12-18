//! A worker's node dialling the lines of its SSH file, where it keeps
//! ways: what the far end of a line says it is, is held to the way kept
//! for that name, so a line written from a way another machine passed on
//! proves no more than that way says, for as long as the ways kept say
//! it. And a home's dial of a worker by its provider's program, which is
//! no such line and is held to no way. And what a file of SSH links
//! says of the machine a line of it reaches, on a line of its own:
//! the name its far end is held to before it says one.
//!
//! Long because each test starts a node of its own and plays the far
//! ends of its lines, over one stand-in and one set of helpers they
//! all share.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant, SystemTime};

use jiff::{SignedDuration, Timestamp};
use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long the node has to start, link and answer.
const PATIENCE: Duration = Duration::from_secs(30);

// Under the minute a node goes before it judges again one unheld
// whose folder of ways reads settled, which one test's last wait
// tells apart from a look's second by.
const _: () = assert!(PATIENCE.as_secs() < 60);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Stands in for SSH, and for the machine at the address it is sent to:
/// it says the node's own hello back as the machine a file beside it
/// names for that address, declares what the node's machine does once
/// that is said, asks a start and a quest, and keeps what the node
/// answers each.
///
/// Where a file beside it holds a way for that address, it says that
/// way once answered, as its own, asks a second start so as to know
/// the way was read, and hangs up at its answer; dialled again, it
/// keeps what the node answers its start under another name.
///
/// Where a file beside it holds a way's first words for that address,
/// it asks one more start and one more quest once the node says that
/// way to it, and keeps what the node answers each: what it is taken
/// for by then. And where a file beside it holds ways it says for that
/// address, it says them once answered, asks a start so as to know
/// they were read, keeps what the node answers it and stays on the
/// link.
///
/// Asked how its take went, it keeps that it was asked and answers
/// what a file beside it holds, under its own name.
const STAND_IN: &str = r#"#!/bin/sh
while [ "$1" != -- ]; do shift; done
at=${2#*@}
dir=${0%/*}
name=$(cat "$dir/says-$at") || exit 1
into=answered
[ -e "$dir/said-$at" ] && into=again
mark=$(cat "$dir/asks-$at" 2>/dev/null)
IFS= read -r hello || exit 1
printf '%s\n' "$hello" | sed "s/kestrel/$name/g"
asked=
while IFS= read -r line; do
    case $line in
    *'"declared":{'*)
        if [ -z "$asked" ]; then
            asked=1
            printf '%s\n' "$line" | sed "s/kestrel/$name/g"
            printf '%s\n' '{"Start":{"ask":1,"start":{"work":{},"command":["/none"]}}}'
            printf '%s\n' '{"Hypha":{"ask":3,"quest":"QEST-20261206-TERN01","by":"5e551011"}}'
        fi
        ;;
    *'"Stood":{"ask":'*)
        ask=${line#*'"ask":'}
        ask=${ask%%\}*}
        printf '%s\n' "$line" > "$dir/standing-$at"
        mv "$dir/standing-$at" "$dir/stood-$at"
        printf '{"Started":{"ask":%s,"reply":{"Ok":{"Stood":%s}}}}\n' \
            "$ask" "$(sed "s/kestrel/$name/" "$dir/stands")"
        ;;
    *'"Started":{"ask":3,'*)
        printf '%s\n' "$line" > "$dir/asking-$at"
        mv "$dir/asking-$at" "$dir/beside-$at"
        ;;
    *'"Started":{"ask":2,'*)
        : > "$dir/said-$at"
        exit 0
        ;;
    *'"Started":{"ask":4,'*)
        printf '%s\n' "$line" > "$dir/asking-later-$at"
        mv "$dir/asking-later-$at" "$dir/later-$at"
        ;;
    *'"Started":{"ask":5,'*)
        printf '%s\n' "$line" > "$dir/asking-quest-$at"
        mv "$dir/asking-quest-$at" "$dir/quest-$at"
        ;;
    *'"Started":{"ask":6,'*)
        printf '%s\n' "$line" > "$dir/asking-told-$at"
        mv "$dir/asking-told-$at" "$dir/told-$at"
        ;;
    *'"Ways"'*)
        if [ -n "$mark" ]; then
            case $line in
            *"$mark"*)
                mark=
                printf '%s\n' '{"Start":{"ask":4,"start":{"work":{},"command":["/none"]}}}'
                printf '%s\n' '{"Hypha":{"ask":5,"quest":"QEST-20261206-TERN01","by":"5e551011"}}'
                ;;
            esac
        fi
        ;;
    *'"Started"'*)
        printf '%s\n' "$line" > "$dir/answering-$at"
        mv "$dir/answering-$at" "$dir/$into-$at"
        if [ "$into" = answered ] && [ -e "$dir/way-$at" ]; then
            cat "$dir/way-$at"
            printf '%s\n' '{"Start":{"ask":2,"start":{"work":{},"command":["/none"]}}}'
        fi
        if [ "$into" = answered ] && [ -e "$dir/own-$at" ]; then
            cat "$dir/own-$at"
            printf '%s\n' '{"Start":{"ask":6,"start":{"work":{},"command":["/none"]}}}'
        fi
        ;;
    esac
done
"#;

/// The way of `machine` at `address`, as its one line.
fn way(machine: &str, address: &str) -> String {
    let key = |mark: &str| format!("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI{}", mark.repeat(43));
    format!("{machine} {address} {} {}", key("d"), key("h"))
}

/// This second, as a way's time is written.
fn now() -> Timestamp {
    Timestamp::from_second(Timestamp::now().as_second()).expect("a second")
}

/// Keeps in `ways` the way of `machine` at `address`, as heard from
/// tern a minute ago.
fn heard(ways: &Path, machine: &str, address: &str) {
    let at = now() - SignedDuration::from_mins(1);
    let line = way(machine, address);
    fs::write(
        ways.join(machine),
        format!("# heard from tern at {at}\n{line}\n"),
    )
    .expect("a way is kept");
}

/// What kestrel answered the start asked by the machine its line to
/// `address` reached.
fn answered(home: &Path, address: &str) -> String {
    answered_in(home, &format!("answered-{address}"), 1)
}

/// What kestrel answered the start that the machine its line to
/// `address` reached asked once the node said ways to it.
fn later(home: &Path, address: &str) -> String {
    answered_in(home, &format!("later-{address}"), 4)
}

/// What kestrel answered the quest that the machine its line to
/// `address` reached asked once the node said ways to it.
fn quested(home: &Path, address: &str) -> String {
    answered_in(home, &format!("quest-{address}"), 5)
}

/// What kestrel answered the start that the machine its line to
/// `address` reached asked once it had said the ways it says: frames
/// are heard in the order said, so those ways were heard by then.
fn told(home: &Path, address: &str) -> String {
    answered_in(home, &format!("told-{address}"), 6)
}

/// What kestrel answered the quest asked by the machine its line to
/// `address` reached.
fn beside(home: &Path, address: &str) -> String {
    answered_in(home, &format!("beside-{address}"), 3)
}

/// What kestrel answered the ask numbered `ask` over a link, as the
/// stand-in kept it in `kept`.
fn answered_in(home: &Path, kept: &str, ask: u64) -> String {
    let file = home.join("bin").join(kept);
    made(home, &file, PATIENCE);
    let said = fs::read_to_string(&file).expect("the answer is read");
    let said: Value = serde_json::from_str(&said)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {said}"));
    assert_eq!(said["Started"]["ask"], json!(ask), "another ask: {said}");
    said["Started"]["reply"].to_string()
}

/// Kestrel's node, a worker's, kept in `home`: it keeps tern's way at
/// one address and wren's at another, and its file of SSH links names
/// four machines, each a stand-in.
fn worker_machine(home: &Path) -> Running {
    // The machine at each address, as it says its name: the one the way
    // kept at that address names, one no way is kept for where a way is
    // kept at that address, one kept at another address, and one no
    // way is kept for at an address none is kept at.
    furnished(
        home,
        &[("tern", "192.0.2.7"), ("wren", "192.0.2.8")],
        &[
            ("192.0.2.7", "tern"),
            ("192.0.2.8", "skiff"),
            ("192.0.2.10", "wren"),
            ("192.0.2.11", "osprey"),
        ],
    );
    // The one that says it is wren says so of its way too, once it is
    // answered: wren's way as wren's own word, at its own address.
    let own = json!({"Ways": {"ways": [{
        "way": way("wren", "192.0.2.10"), "at": now().to_string(),
    }]}});
    fs::write(home.join("bin").join("way-192.0.2.10"), format!("{own}\n"))
        .expect("the way it says");
    started(home)
}

/// Furnishes `home` for kestrel's node, a worker's: it keeps a way for
/// each machine of `kept` at the address beside it, and its file of
/// SSH links names each address of `there`, where a stand-in says it
/// is the machine beside it.
fn furnished(home: &Path, kept: &[(&str, &str)], there: &[(&str, &str)]) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    // A worker, as an agents' machine is: one paid for.
    let config = home.join("c").join("mycelium");
    fs::create_dir_all(&config).expect("its configuration's folder is made");
    let fence = json!({"builders": [], "forges": [], "secrets": []});
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": true, "taints": [],
        "fence": {"none": fence, "fence": fence, "strict": fence},
    });
    fs::write(config.join("declared.json"), declared.to_string())
        .expect("what it declares is written");
    let ways = home.join("s").join("mycelium").join("ways");
    fs::create_dir_all(&ways).expect("the folder of ways is made");
    for (machine, address) in kept {
        heard(&ways, machine, address);
    }

    let bin = home.join("bin");
    fs::create_dir(&bin).expect("a folder of programs");
    let ssh = bin.join("ssh");
    fs::write(&ssh, STAND_IN).expect("the stand-in is written");
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).expect("it may run");
    for (address, says) in there {
        fs::write(bin.join(format!("says-{address}")), says).expect("who is there");
    }
    let lines: Vec<String> = (there.iter())
        .map(|(address, _)| format!("mycelium@{address}\n"))
        .collect();
    fs::write(home.join("lines"), lines.concat()).expect("the file of SSH links");
}

/// Kestrel's node started in `home`, once [`furnished`], dialling the
/// lines of its file of SSH links.
fn started(home: &Path) -> Running {
    Running(
        node(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    )
}

/// Has the file of SSH links in `home`, once [`furnished`], name the
/// machine its line to each address of `there` reaches as the name
/// beside it, each on a line of its own that opens with `#`, which a
/// node that reads no such line passes over.
fn named(home: &Path, there: &[(&str, &str)]) {
    let lines = home.join("lines");
    let mut said = fs::read_to_string(&lines).expect("the file of SSH links is read");
    for (address, name) in there {
        said.push_str("# mycelium@");
        said.push_str(address);
        said.push_str(" is named ");
        said.push_str(name);
        said.push('\n');
    }
    fs::write(lines, said).expect("the file of SSH links names them");
}

/// Has the stand-in at each address of `there` say the way of the
/// machine beside it, at that address, as its own word, once it is
/// answered ([`told`]).
fn saying_its_own(home: &Path, there: &[(&str, &str)]) {
    let at = now().to_string();
    for (address, name) in there {
        let says = json!({"Ways": {"ways": [{"way": way(name, address), "at": at}]}});
        fs::write(
            home.join("bin").join(format!("own-{address}")),
            format!("{says}\n"),
        )
        .expect("the way it says");
    }
}

/// Kestrel's node as it is started in `home`, once [`furnished`], to
/// dial the lines of its file of SSH links.
fn node(home: &Path) -> Command {
    let bin = home.join("bin");
    let lines = home.join("lines");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&path)))
            .expect("a search path");
    let mut node = mycelium(home, &["node"]);
    node.args(["--machine", "kestrel", "--ssh-file"])
        .arg(&lines)
        .env("PATH", path)
        .current_dir(home);
    node
}

/// What a node says to its log, each line as it says it.
struct Log(Receiver<String>);

impl Log {
    /// Kestrel's node started in `home` as [`started`] starts it, with
    /// what it says to its log, read as it is said so the node never
    /// waits to say it.
    fn of(home: &Path) -> (Running, Self) {
        Self::of_node(node(home))
    }

    /// Kestrel's node started in `home` as [`Self::of`] starts it,
    /// told besides to write the ways it holds to `told`: a file of
    /// SSH links in that file's folder is the one written from them.
    fn writing_ways(home: &Path, told: &Path) -> (Running, Self) {
        let mut node = node(home);
        node.arg("--ways").arg(told);
        Self::of_node(node)
    }

    /// `node` started, with what it says to its log.
    fn of_node(mut node: Command) -> (Running, Self) {
        let mut node = Running(
            node.stderr(Stdio::piped())
                .spawn()
                .expect("the node starts"),
        );
        let said = BufReader::new(node.0.stderr.take().expect("its log is kept"));
        let (says, heard) = mpsc::channel();
        std::thread::spawn(move || {
            for line in said.lines().map_while(Result::ok) {
                let _ = says.send(line);
            }
        });
        (node, Self(heard))
    }

    /// Each line the node says to its log up to and with the next
    /// that holds `words`.
    fn through(&self, words: &str) -> Vec<String> {
        let until = Instant::now() + PATIENCE;
        let mut said = Vec::new();
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let line = (self.0.recv_timeout(left))
                .unwrap_or_else(|error| panic!("the node's log never said ({error}): {words}"));
            let last = line.contains(words);
            said.push(line);
            if last {
                return said;
            }
        }
    }

    /// The next line the node says to its log that holds `words`.
    fn says(&self, words: &str) -> String {
        let until = Instant::now() + PATIENCE;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let line = (self.0.recv_timeout(left))
                .unwrap_or_else(|error| panic!("the node's log never said ({error}): {words}"));
            if line.contains(words) {
                return line;
            }
        }
    }

    /// Every line `node` said to its log, once it is ended: read
    /// until its log closes, so none it said is yet to come. What
    /// a node started that outlives it would hold its log open, so
    /// this is for a node whose far ends' asks start nothing that
    /// stands.
    fn once_ended(self, node: Running) -> Vec<String> {
        drop(node);
        let until = Instant::now() + PATIENCE;
        let mut said = Vec::new();
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self.0.recv_timeout(left) {
                Ok(line) => said.push(line),
                Err(mpsc::RecvTimeoutError::Disconnected) => return said,
                Err(error) => panic!(
                    "the node's log never closed ({error}), as where something it started \
                     holds it open: {said:?}"
                ),
            }
        }
    }
}

// A room dials each line of its SSH file and took the machine at its
// far end as a sibling proven, whatever name that end said first: so
// far every line was its maker's word. What reads a room's ways writes
// lines from ways a sibling passed on, each with the key of the one
// machine it names, so the name a far end says is held to the way kept
// for it (the owner's ruling on the reader, 6 December 2026).
#[test]
fn a_machine_holds_what_a_line_of_its_ssh_file_reached_to_the_way_it_keeps() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = worker_machine(home);

    let unproven = "a worker no pinned key proved to it";
    let named = answered(home, "192.0.2.7");
    assert!(
        !named.contains(unproven),
        "the machine the way kept at its address names is a sibling proven: {named}"
    );
    let another = answered(home, "192.0.2.8");
    assert!(
        another.contains(unproven),
        "one saying another name than the way kept at its address proves nothing: {another}"
    );
    let elsewhere = answered(home, "192.0.2.10");
    assert!(
        elsewhere.contains(unproven),
        "nor one saying a name whose way is kept at another address: {elsewhere}"
    );
    // Our round on this pull (F1, F7, F12): the way a far end said of
    // itself was kept under the name it said, whatever the ways made
    // of that name, so its next link read as proven by its own word.
    let again = answered_in(home, "again-192.0.2.10", 1);
    assert!(
        again.contains(unproven),
        "nor is it once it has said a way of its own under that name: {again}"
    );
    let unkept = answered(home, "192.0.2.11");
    assert!(
        !unkept.contains(unproven),
        "one no way is kept for, at an address none is kept at, is its line's word: {unkept}"
    );
}

// A room answers a room beside it that it dialled by a line of its
// SSH file, taking the name that line's far end says: so a room that
// said another's name there was answered the quests the maker said
// that other was given (FCF1K1's finding, our council 000075). One the
// ways kept speak against is answered as one nothing proved.
#[test]
fn a_machine_answers_no_quest_to_one_a_line_reached_that_its_ways_speak_against() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = worker_machine(home);

    let unproven = "only over a link that came in by";
    let named = beside(home, "192.0.2.7");
    assert!(
        !named.contains(unproven),
        "the machine the way kept at its address names is judged as one beside: {named}"
    );
    let another = beside(home, "192.0.2.8");
    assert!(
        another.contains(unproven),
        "one saying another name than the way kept at its address is answered nothing: {another}"
    );
    let elsewhere = beside(home, "192.0.2.10");
    assert!(
        elsewhere.contains(unproven),
        "nor one saying a name whose way is kept at another address: {elsewhere}"
    );
    let unkept = beside(home, "192.0.2.11");
    assert!(
        !unkept.contains(unproven),
        "one no way is kept for, at an address none is kept at, is its line's word: {unkept}"
    );
}

/// The far end of a link come in beside kestrel's node by a key pinned
/// to the machine that made it, which the test plays.
struct Maker {
    _end: Running,
    hears: ChildStdin,
}

impl Maker {
    /// A link's end beside `home`'s node, come in by a key pinned to
    /// tern, once the far end said hello as tern, the machine that
    /// made this one, in a hello otherwise the end's own that says it
    /// passes ways.
    fn linked(home: &Path) -> Self {
        let socket = home.join("r").join("mycelium").join("work.sock");
        made(&home.join("r"), &socket, PATIENCE);
        let mut end = Running(
            mycelium(home, &["ssh", "--from", "tern"])
                .env("SSH_ORIGINAL_COMMAND", "mycelium link --realm work")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .expect("the link starts"),
        );
        let mut said = BufReader::new(end.0.stdout.take().expect("what it says is kept"));
        let mut hello = String::new();
        said.read_line(&mut hello).expect("its hello is read");
        let mut ours: Value = serde_json::from_str(&hello)
            .unwrap_or_else(|error| panic!("no JSON line ({error}): {hello}"));
        ours["Hello"]["machine"] = json!("tern");
        ours["Hello"]["releases"] = json!(true);
        ours["Hello"]["ways"] = json!(true);
        let mut hears = end.0.stdin.take().expect("what it hears is kept");
        writeln!(hears, "{ours}").expect("the far end says hello");
        // What the end says is read and let go, so it never waits to
        // say it.
        std::thread::spawn(move || {
            let mut line = String::new();
            while matches!(said.read_line(&mut line), Ok(read) if read > 0) {
                line.clear();
            }
        });
        Self { _end: end, hears }
    }

    /// Says `ways`, each a line, as their machines said them just now.
    fn says(&mut self, ways: &[String]) {
        let at = now().to_string();
        let ways: Vec<Value> = (ways.iter())
            .map(|way| json!({"way": way, "at": at}))
            .collect();
        let frame = json!({"Ways": {"ways": ways}});
        writeln!(self.hears, "{frame}").expect("the far end says it");
    }
}

/// Keeps in `ways` the way of `machine` at `address` as its own word
/// just now, written beside its file and then put in its place, as the
/// node keeps one.
fn kept_anew(ways: &Path, machine: &str, address: &str) {
    let at = now();
    let line = way(machine, address);
    let staged = ways.join(format!(".{machine}.staged"));
    fs::write(&staged, format!("# heard from {machine} at {at}\n{line}\n")).expect("a way");
    fs::rename(&staged, ways.join(machine)).expect("the way is put in its place");
}

// Rooms take addresses that rooms gone within the day held, and a way
// stands a day. One dialled before any way for its name was kept, at
// an address another's way still held, read as no sibling proven for
// as long as that link stood: it was judged once, as the link opened,
// and no way it says is kept, so nothing mended it (our council on
// the rule, F1 and F12, and the owner's ruling of 6 December 2026).
// Judging is only ever upward: a way passed on since against one a
// line already reached proves nothing.
#[test]
fn a_machine_dialled_before_its_way_is_kept_is_held_once_it_is() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    furnished(
        home,
        &[("wren", "192.0.2.8")],
        &[("192.0.2.8", "skiff"), ("192.0.2.11", "osprey")],
    );
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.8"), "wren 192.0.2.8 ").expect("what it waits for");
    fs::write(bin.join("asks-192.0.2.11"), "tern 192.0.2.12 ").expect("what it waits for");
    let _node = started(home);
    let ways = home.join("s").join("mycelium").join("ways");

    let unproven = "a worker no pinned key proved to it";
    let first = answered(home, "192.0.2.8");
    assert!(
        first.contains(unproven),
        "one at an address another name's way holds is a sibling proven: {first}"
    );
    let unkept = answered(home, "192.0.2.11");
    assert!(
        !unkept.contains(unproven),
        "one no way is kept for, at an address none is kept at, is its line's word: {unkept}"
    );

    // The machine that made this one says the new worker's way.
    let mut maker = Maker::linked(home);
    maker.says(&[way("skiff", "192.0.2.8")]);
    let held = later(home, "192.0.2.8");
    assert!(
        !held.contains(unproven),
        "it stays unproven over the same link once its own way is kept: {held}"
    );
    let quest = quested(home, "192.0.2.8");
    assert!(
        !quest.contains("only over a link that came in by"),
        "its quest is answered as one unproven's once its own way is kept: {quest}"
    );

    // And a way passed on against a machine a line already reached,
    // before its own way of itself: kept, and it judges nothing down.
    maker.says(&[way("osprey", "192.0.2.99"), way("tern", "192.0.2.12")]);
    let still = later(home, "192.0.2.11");
    let wrong = fs::read_to_string(ways.join("osprey")).expect("the way passed on is kept");
    assert!(wrong.contains("osprey 192.0.2.99 "), "another way: {wrong}");
    assert!(
        !still.contains(unproven),
        "a way passed on since judged down a machine its line had reached: {still}"
    );
}

// A wrong way kept under a name left that name's machine unproven at
// its own line, and stayed so for the link's life though the way had
// lapsed or been written over since. The test changes the files kept
// as what keeps the ways does: a way a day unsaid is removed, and one
// is written beside its file and put in its place.
#[test]
fn a_machine_a_wrong_way_unproved_is_held_once_that_way_is_gone_or_written_over() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    furnished(
        home,
        &[
            ("tern", "192.0.2.7"),
            ("wren", "192.0.2.8"),
            ("osprey", "192.0.2.9"),
        ],
        &[("192.0.2.10", "wren"), ("192.0.2.11", "osprey")],
    );
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.10"), "tern 192.0.2.7 ").expect("what it waits for");
    fs::write(bin.join("asks-192.0.2.11"), "tern 192.0.2.7 ").expect("what it waits for");
    let (_node, log) = Log::of(home);
    let ways = home.join("s").join("mycelium").join("ways");

    let unproven = "a worker no pinned key proved to it";
    for (address, name) in [("192.0.2.10", "wren"), ("192.0.2.11", "osprey")] {
        let (first, wants) = (answered(home, address), UNHELD.replace("wren", name));
        assert_eq!(first, wants, "one unheld reads this");
    }

    fs::remove_file(ways.join("wren")).expect("the wrong way lapses");
    let lapsed = later(home, "192.0.2.10");
    assert!(
        !lapsed.contains(unproven),
        "it stays unproven over the same link once the wrong way is gone: {lapsed}"
    );
    // The other is judged at a look after that way went, which its
    // log shows as what speaks against it changes, and is still
    // unheld then (our council 000035: F5 and F13).
    kept_anew(&ways, "osprey", "192.0.2.12");
    log.says(
        "osprey, which a line of the SSH file reached at 192.0.2.11, is still taken as no \
         sibling proven: the way kept for it is at 192.0.2.12",
    );
    assert!(
        !bin.join("later-192.0.2.11").exists(),
        "one a way kept still speaks against was held as another's way went"
    );
    kept_anew(&ways, "osprey", "192.0.2.11");
    let written = later(home, "192.0.2.11");
    assert!(
        !written.contains(unproven),
        "it stays unproven over the same link once its way is the one its line proves: {written}"
    );
}

/// Writes over, where it lies, the way kept in `ways` for `machine`,
/// as its own word just now at `address`: a change to its file alone,
/// which moves no time of the folder's.
fn written_over(ways: &Path, machine: &str, address: &str) {
    let (at, line) = (now(), way(machine, address));
    fs::write(
        ways.join(machine),
        format!("# heard from {machine} at {at}\n{line}\n"),
    )
    .expect("the way is written over");
}

// The log is told again where what speaks against a far end changes,
// and that is the word of whoever writes the ways: a sibling whose
// ways are kept could change it at every look, a line a second for as
// long as the link stood, where each other line a far end can have
// said is counted (our council 000035: F6, F17 and F26; the owner's
// ruling of 6 December 2026). Shown here: four lines said plainly and
// a fifth that says no more is said. Not shown: the silence after
// it, since nothing a process shows tells that a sixth change was
// judged before the next was made (our council 000036: F1, F12, F26).
#[test]
fn a_machine_tells_its_log_four_times_at_most_what_else_speaks_against_one_unheld() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    furnished(home, &[("wren", "192.0.2.8")], &[("192.0.2.8", "skiff")]);
    let (_node, log) = Log::of(home);
    let ways = home.join("s").join("mycelium").join("ways");
    let first = answered(home, "192.0.2.8");
    assert!(
        first.contains("a worker no pinned key proved to it"),
        "one at an address another name's way holds is a sibling proven: {first}"
    );

    // The way kept at its address is the first by name, so each of
    // these changes whose it is.
    let still = "skiff, which a line of the SSH file reached at 192.0.2.8, is still taken";
    kept_anew(&ways, "tern", "192.0.2.8");
    log.says(&format!(
        "{still} as no sibling proven: the way kept at 192.0.2.8 is tern's"
    ));
    kept_anew(&ways, "osprey", "192.0.2.8");
    log.says(&format!(
        "{still} as no sibling proven: the way kept at 192.0.2.8 is osprey's"
    ));
    fs::remove_file(ways.join("osprey")).expect("a way goes");
    log.says(&format!(
        "{still} as no sibling proven: the way kept at 192.0.2.8 is tern's"
    ));
    fs::remove_file(ways.join("tern")).expect("a way goes");
    let fourth = log.says(&format!(
        "{still} as no sibling proven: the way kept at 192.0.2.8 is wren's"
    ));
    assert!(
        !fourth.contains("said no more"),
        "the fourth change is the last said: {fourth}"
    );
    kept_anew(&ways, "tern", "192.0.2.8");
    let last = log.says(&format!("{still} as no sibling proven"));
    assert!(
        last.contains("said no more over this link"),
        "the fifth change is said as any other: {last}"
    );
}

// A folder changed within two seconds of its judging is judged at the
// next look too, and one whose time read ahead of the clock, as after
// a clock stepped back, was taken as settled: a change to a way's
// file alone, which moves no time of the folder's, then went unjudged
// for a minute, where the ways are said from such a folder at every
// look (our council 000035: F7).
#[test]
fn a_machine_judges_at_each_look_one_unheld_while_its_ways_read_changed_ahead_of_its_clock() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    furnished(
        home,
        &[("osprey", "192.0.2.8"), ("wren", "192.0.2.8")],
        &[("192.0.2.8", "skiff")],
    );
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.8"), "wren 192.0.2.99 ").expect("what it waits for");
    let (_node, log) = Log::of(home);
    let ways = home.join("s").join("mycelium").join("ways");
    let unproven = "a worker no pinned key proved to it";
    let first = answered(home, "192.0.2.8");
    assert!(
        first.contains(unproven),
        "one at an address another name's way holds is a sibling proven: {first}"
    );

    let ahead = SystemTime::now() + Duration::from_secs(3600);
    (fs::File::open(&ways).and_then(|folder| folder.set_modified(ahead)))
        .expect("the folder's time is set ahead");
    written_over(&ways, "osprey", "192.0.2.30");
    // Said whichever way such a folder is judged: setting its time
    // is itself a change, so the look after it judges once.
    log.says("is still taken as no sibling proven: the way kept at 192.0.2.8 is wren's");
    written_over(&ways, "wren", "192.0.2.99");
    // This wait is the proof. A folder taken as settled is judged
    // again only a minute on, so the wait gives up before that, as
    // `PATIENCE` is held to: a node that judges so would else pass,
    // a minute slower (our council 000036: F8, F15).
    let held = later(home, "192.0.2.8");
    assert!(
        !held.contains(unproven),
        "it stays unproven once no way kept speaks against it: {held}"
    );
}

// A far end says each way once, as its link opens, and again only an
// hour on. What one said while the ways spoke against it was dropped,
// so once it was held this node kept no word of its own of its way,
// and let go each way it passed on, for that hour (our council on
// judging again, F1, F11, F12 and F20).
#[test]
fn a_machine_keeps_what_a_far_end_said_unheld_once_it_is_held() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    furnished(home, &[("wren", "192.0.2.8")], &[("192.0.2.8", "skiff")]);
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.8"), "wren 192.0.2.8 ").expect("what it waits for");
    // One it passes on, then its own way as its own word, and one it
    // passes on under the name of the machine that made this one. Its
    // own is said second and must be heard first, or the one before
    // it is judged as said by an end that vouched for nothing and is
    // let go (our council 000036: F3, F13).
    let at = now().to_string();
    let says = json!({"Ways": {"ways": [
        {"way": way("osprey", "192.0.2.30"), "at": at},
        {"way": way("skiff", "192.0.2.8"), "at": at},
        {"way": way("tern", "192.0.2.40"), "at": at},
    ]}});
    fs::write(bin.join("own-192.0.2.8"), format!("{says}\n")).expect("the ways it says");
    let _node = started(home);
    let ways = home.join("s").join("mycelium").join("ways");

    let unproven = "a worker no pinned key proved to it";
    let first = answered(home, "192.0.2.8");
    assert!(
        first.contains(unproven),
        "one at an address another name's way holds is a sibling proven: {first}"
    );
    // Our council on this (000035: F2, F11, F16, F19, F25): the ways
    // are looked for once the node has heard them, not before.
    let after = told(home, "192.0.2.8");
    assert!(after.contains(unproven), "it is held unasked: {after}");
    for name in ["skiff", "osprey", "tern"] {
        assert!(
            !ways.join(name).exists(),
            "a way an unheld end said is kept under {name}"
        );
    }
    let quest = beside(home, "192.0.2.8");
    assert!(
        quest.contains("only over a link that came in by"),
        "one unheld is answered a quest: {quest}"
    );

    let mut maker = Maker::linked(home);
    maker.says(&[way("skiff", "192.0.2.8")]);
    let held = later(home, "192.0.2.8");
    assert!(!held.contains(unproven), "it stays unproven: {held}");
    // Its own word of the very way its maker passed on leaves the
    // record the maker's (the owner's seat, 448f2113, 3af5169c, 10
    // December 2026): that it was heard is told by the way it passed
    // on being kept, just below.
    let own = fs::read_to_string(ways.join("skiff")).expect("its way is kept");
    assert!(
        own.starts_with("# heard from tern at "),
        "its maker's word of its way is written over by its own: {own}"
    );
    let passed = fs::read_to_string(ways.join("osprey")).unwrap_or_default();
    assert!(
        passed.starts_with("# heard from skiff at ") && passed.contains("osprey 192.0.2.30 "),
        "a way it passed on while unheld is lost once it is held: {passed}"
    );
    // Our council on this (000035: F3, F12): who made this machine is
    // read for what waited too.
    assert!(
        !ways.join("tern").exists(),
        "a way to the machine that made this one is kept from a sibling that said it unheld"
    );
}

// What waited was heard as a history, oldest first. A far end unheld
// for hours says a way again as its machine moves, and the way it
// first said was the one kept, the later let go as differing from
// the one held for as long as the first stood: up to a day (our
// council on this, 000035: F8, F21 and F24).
#[test]
fn a_worker_machine_keeps_the_way_a_far_end_last_said_of_a_machine_while_unheld() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    furnished(home, &[("wren", "192.0.2.8")], &[("192.0.2.8", "skiff")]);
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.8"), "wren 192.0.2.8 ").expect("what it waits for");
    // Its own way and one it passes on, and then that one again as
    // its machine said it a minute after, from another address.
    let at = now();
    let before = (at - SignedDuration::from_mins(1)).to_string();
    let first = json!({"Ways": {"ways": [
        {"way": way("skiff", "192.0.2.8"), "at": before},
        {"way": way("osprey", "192.0.2.30"), "at": before},
    ]}});
    let moved = json!({"Ways": {"ways": [
        {"way": way("osprey", "192.0.2.31"), "at": at.to_string()},
    ]}});
    fs::write(bin.join("own-192.0.2.8"), format!("{first}\n{moved}\n")).expect("the ways it says");
    let _node = started(home);
    let ways = home.join("s").join("mycelium").join("ways");

    let unproven = "a worker no pinned key proved to it";
    let after = told(home, "192.0.2.8");
    assert!(after.contains(unproven), "it is held unasked: {after}");

    let mut maker = Maker::linked(home);
    maker.says(&[way("skiff", "192.0.2.8")]);
    let held = later(home, "192.0.2.8");
    assert!(!held.contains(unproven), "it stays unproven: {held}");
    let passed = fs::read_to_string(ways.join("osprey")).unwrap_or_default();
    assert!(
        passed.contains("osprey 192.0.2.31 "),
        "the way it said first is kept, not the one it said last: {passed}"
    );
}

// A line of a room's SSH file pins the first name said over it and
// nothing before it, so nothing held its far end to the name it
// said, and its word of its own way writes no record there (#2285).
// A room dials every sibling by such a line, so the half of each
// pair that dials learned no sibling's way from that sibling. The
// file may now say which machine a line reaches, on a line of its
// own that opens with `#`: whoever wrote the line held its far end
// to that name before it said one, as a place that is the name
// does (the owner's seat, 448f2113, 10 December 2026). One its file
// names nothing for is held to none, as before.
#[test]
fn a_machine_keeps_as_its_own_word_the_way_of_a_line_its_file_names_as_it_says() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren"), ("192.0.2.11", "osprey")];
    furnished(home, &[], &there);
    named(home, &[("192.0.2.10", "wren")]);
    saying_its_own(home, &there);
    let _node = started(home);
    let ways = home.join("s").join("mycelium").join("ways");

    for (address, _) in there {
        told(home, address);
    }
    // Held to a name is no less than reached by a line: it is still
    // a sibling proven (our council 000032, F9).
    let first = answered(home, "192.0.2.10");
    assert!(
        !first.contains("a worker no pinned key proved to it"),
        "the far end of a line its file names as it says is no sibling proven: {first}"
    );
    let own = fs::read_to_string(ways.join("wren")).unwrap_or_default();
    assert!(
        own.starts_with("# heard from wren at ") && own.contains("wren 192.0.2.10 "),
        "the far end of a line its file names as it says has its own word of its way let go: \
         {own:?}"
    );
    assert!(
        !ways.join("osprey").exists(),
        "the far end of a line its file names nothing for is taken at its word of its way"
    );
}

// Nothing in the log told a line held to its file's name from one
// its file names nothing for, so whether a room's lines were named
// as it dialled them was read from what followed (our council
// 000032: F6 and F26). It says so as the link opens.
#[test]
fn a_machine_says_as_a_link_opens_that_its_line_is_held_to_the_name_its_file_gives() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    named(home, &there);
    let (_node, log) = Log::of(home);

    log.says(
        "wren is reached by a line of this node's SSH file that its file names so: it is held \
         to that name before its hello",
    );
}

// The name a file gives is its writer's word of one machine. A far
// end that says another name than its line's is not that machine,
// and two names for one line are no word at all: either is held to
// no name before its hello, as a line its file names nothing for,
// and the log says which. The far end of one line named twice says
// the name that sorts first of the two, and that of another the
// name its file gives first, so a reader that took either as the
// first it found would hold one of them to it (our councils 000032,
// F10, and 000036, F6 and F11).
#[test]
fn a_machine_holds_to_no_name_a_line_its_file_names_otherwise_or_twice() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [
        ("192.0.2.12", "gull"),
        ("192.0.2.13", "dunlin"),
        ("192.0.2.14", "tern"),
    ];
    furnished(home, &[], &there);
    named(
        home,
        &[
            ("192.0.2.12", "heron"),
            ("192.0.2.13", "plover"),
            ("192.0.2.13", "dunlin"),
            ("192.0.2.14", "tern"),
            ("192.0.2.14", "egret"),
        ],
    );
    saying_its_own(home, &there);
    let (_node, log) = Log::of(home);
    let ways = home.join("s").join("mycelium").join("ways");

    log.says("gives the machine mycelium@192.0.2.13 reaches more than one name, dunlin, plover");
    log.says("gives the machine mycelium@192.0.2.14 reaches more than one name, egret, tern");
    log.says("gull is reached by a line of this node's SSH file that its file names heron");
    for (address, _) in there {
        told(home, address);
    }
    for name in ["gull", "heron", "plover", "dunlin", "tern", "egret"] {
        assert!(
            !ways.join(name).exists(),
            "a way is kept under {name}, which nothing held a far end to"
        );
    }
}

// A name its file gives a line holds its far end ahead only while
// the ways kept say nothing against it: one whose way is kept at
// another address is unheld as any line's is, and its own word of
// its way is let go. Once that way is gone it is held to the name
// its file gives, not merely reached by a line, so what it said of
// its own way while unheld is kept as its own word (our council
// 000032: F2, F8 and F25).
#[test]
fn a_machine_holds_a_line_its_file_names_once_its_ways_say_nothing_against_it() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(
        home,
        &[("tern", "192.0.2.7"), ("wren", "192.0.2.8")],
        &there,
    );
    named(home, &there);
    saying_its_own(home, &there);
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.10"), "tern 192.0.2.7 ").expect("what it waits for");
    let _node = started(home);
    let ways = home.join("s").join("mycelium").join("ways");

    let unproven = "a worker no pinned key proved to it";
    let first = answered(home, "192.0.2.10");
    assert!(
        first.contains(unproven),
        "a line its file names, whose way is kept at another address, is a sibling proven: \
         {first}"
    );
    let after = told(home, "192.0.2.10");
    assert!(after.contains(unproven), "it is held unasked: {after}");
    let stands = fs::read_to_string(ways.join("wren")).expect("the way kept is read");
    assert!(
        stands.starts_with("# heard from tern at ") && stands.contains("wren 192.0.2.8 "),
        "the own word of one its ways speak against changed the way kept: {stands}"
    );

    fs::remove_file(ways.join("wren")).expect("the wrong way lapses");
    let held = later(home, "192.0.2.10");
    assert!(
        !held.contains(unproven),
        "it stays unproven over the same link once the wrong way is gone: {held}"
    );
    made(home, &ways.join("wren"), PATIENCE);
    let own = fs::read_to_string(ways.join("wren")).expect("its way is kept");
    assert!(
        own.starts_with("# heard from wren at ") && own.contains("wren 192.0.2.10 "),
        "what it said of its own way while unheld is let go once it is held to the name its \
         file gives: {own:?}"
    );
}

// A line named and unheld as its link opened, its way kept at
// another address, is held to its file's name once that way is
// gone, and nothing in the log said so: a line the log never said
// was held to a name read as one its file names nothing for. It is
// said then, and not while the ways kept speak against it (our
// council 000036: F3, F4, F8, F9, F17, F18 and F23).
#[test]
fn a_machine_says_a_line_is_held_to_its_files_name_once_it_is_and_not_before() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(
        home,
        &[("tern", "192.0.2.7"), ("wren", "192.0.2.8")],
        &there,
    );
    named(home, &there);
    let (_node, log) = Log::of(home);
    let ways = home.join("s").join("mycelium").join("ways");

    let first = answered(home, "192.0.2.10");
    assert!(
        first.contains("a worker no pinned key proved to it"),
        "a line its file names, whose way is kept at another address, is a sibling proven: \
         {first}"
    );
    fs::remove_file(ways.join("wren")).expect("the wrong way lapses");
    let unheld = log.through("is taken as that machine from now");
    assert!(
        !unheld
            .iter()
            .any(|line| line.contains("it is held to that name")),
        "a line its ways spoke against was said to be held to its file's name: {unheld:?}"
    );
    log.says(
        "wren is reached by a line of this node's SSH file that its file names so: it is held \
         to that name from now",
    );
}

// A naming line that is its file's last, with no newline to end
// it, may be a write caught part-way, and names nothing. Nothing
// said so, and it spoke against no other name either: a line named
// wren, with a second name for it cut short, was held to wren (our
// council 000036: F1, F2, F15, F16 and F22). The line it would
// name is held to no name, which the log says, with what has its
// name read anew (our council 000038: F20).
#[test]
fn a_machine_holds_to_no_name_a_line_its_files_unended_last_line_names_and_says_so() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    named(home, &there);
    let lines = home.join("lines");
    let mut said = fs::read_to_string(&lines).expect("the file of SSH links is read");
    said.push_str("# mycelium@192.0.2.10 is named gu");
    fs::write(lines, said).expect("the file of SSH links ends on half a line");
    let (_node, log) = Log::of(home);

    log.says(
        "gives the machine mycelium@192.0.2.10 reaches a name on a last line no newline ends: \
         its line is dialled held to no name, as one it names nothing for, until it is taken \
         out of its files for two reads and put back, or the node starts again",
    );
}

/// Lays in `home` the record of which machine made kestrel, as it is
/// laid when a machine is made: before its node first starts.
fn made_by(home: &Path, maker: &str) {
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), format!("{maker}\n")).expect("the record is laid");
}

/// What a worker's log says of a line its file names as its far end
/// says, as the link opens.
const HELD_AHEAD: &str = "wren is reached by a line of this node's SSH file that its file names \
                          so: it is held to that name before its hello";

// A worker is given two files of SSH links: one written from its
// maker's list, and one written from the ways it holds, which lies
// in the folder of the file its node writes those ways to. A name
// the second gives a line is its maker's word where the way it was
// written from was heard from the maker, and holds the line's far
// end as any name does.
#[test]
fn a_machine_holds_to_its_name_a_line_its_ways_file_names_by_its_makers_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "tern");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(HELD_AHEAD);
}

// And where the way was heard from the very machine the name is,
// over a link something held to that name.
#[test]
fn a_worker_machine_holds_to_its_name_a_line_its_ways_file_names_by_that_machines_own_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "skiff");
    kept_anew(
        &home.join("s").join("mycelium").join("ways"),
        "wren",
        "192.0.2.10",
    );
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(HELD_AHEAD);
}

// The file written from its maker's list lies elsewhere, and names
// as it did whatever the ways kept say of whom a way was heard
// from: each line of it is the maker's word.
#[test]
fn a_machine_holds_to_its_name_a_line_named_by_a_file_that_lies_apart_from_its_ways() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "skiff");
    named(home, &there);
    let apart = home.join("apart");
    fs::create_dir(&apart).expect("a folder apart");
    let (_node, log) = Log::writing_ways(home, &apart.join("told"));

    log.says(HELD_AHEAD);
}

// What reads a room's ways wrote a naming line beneath every line
// it wrote, whoever the way was heard from, and the node held the
// far end to that name before its hello: a room beside this one
// that passed a way on under another's name had the far end of
// that line taken as that machine's own, its word of its way kept
// as its own and its take read as that machine's (the security
// desk's row, and the owner's bar on images whose script names a
// sibling's way, 10 December 2026). A name the file written from
// the ways gives holds only where, as its line is first dialled, a
// way is kept under it as heard from the machine that made this
// one or from the machine itself.
#[test]
fn a_machine_holds_to_no_name_a_line_its_ways_file_names_by_a_siblings_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "skiff");
    named(home, &there);
    saying_its_own(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and the way kept under that name \
         was heard from tern, which is neither that machine nor the one kept as having made \
         this one: its line is dialled held to no name",
    );
    told(home, "192.0.2.10");
    let stands = fs::read_to_string(ways.join("wren")).expect("the way kept is read");
    assert!(
        stands.starts_with("# heard from tern at "),
        "the far end of a line a sibling's word named had its own word of its way kept: \
         {stands:?}"
    );
}

// Nor where no way is kept under the name by then: the file is
// written from the ways held, so a name with none is no word of
// any machine this node heard.
#[test]
fn a_machine_holds_to_no_name_a_line_its_ways_file_names_with_no_way_kept() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "skiff");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and no way is kept under that \
         name: its line is dialled held to no name",
    );
}

// A name the file written from the ways gives was weighed once, as
// its line was first dialled, and a line dialled with no name stayed
// so though a way kept bore the name out a moment on: a room started
// while the ways it kept were a day unsaid, whose maker says each
// again as it links, held every such line to no name until its node
// started again, where it held each at once before the names were
// weighed (our council on the weighing, 000048: F1, F14, F21). The
// name is weighed again as the ways kept change, upward only: it
// holds from the moment a way kept bears it out.
#[test]
fn a_machine_holds_to_its_name_a_line_its_ways_file_names_once_a_way_kept_bears_it_out() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "skiff");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and no way is kept under that \
         name: its line is dialled held to no name",
    );
    // Its link stands by the time its start is answered.
    let _ = answered(home, "192.0.2.10");
    kept_anew(&ways, "wren", "192.0.2.10");

    log.says(
        "wren is reached by a line of this node's SSH file that its file names so: it is held \
         to that name from now",
    );
}

// The room the weighing again is for: one started while the ways it
// kept were a day unsaid, whose maker says each again as it links.
// The maker's word, by a record laid as the room was made, bears a
// waiting name out as the machine's own does (our council on the
// weighing again, 000050: F23).
#[test]
fn a_machine_holds_to_its_name_a_line_its_ways_file_names_once_its_maker_says_that_way() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "skiff");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and no way is kept under that \
         name: its line is dialled held to no name",
    );
    // Its link stands by the time its start is answered.
    let _ = answered(home, "192.0.2.10");
    let said = format!(
        "# heard from skiff at {}\n{}\n",
        now(),
        way("wren", "192.0.2.10")
    );
    let staged = ways.join(".wren.staged");
    fs::write(&staged, said).expect("a way");
    fs::rename(&staged, ways.join("wren")).expect("the way is put in its place");

    log.says(
        "wren is reached by a line of this node's SSH file that its file names so: it is held \
         to that name from now",
    );
}

// A name borne out after its link opened was held by whom its way was
// heard from alone, where a link's opening also asks whether the way
// kept under the name is at the address its line reached. A sibling
// that passed on a way under another's name at its own address, let
// it lapse, and said that name over the line written from it was held
// to the name once the true way came, at another address, from the
// maker (our council on the weighing again, 000050: F1, F17, F20, and
// the security desk's read of it). A name is borne out only where the
// ways kept leave its line the address it reached, and the log says
// why one still waits.
#[test]
fn a_machine_holds_to_no_name_a_line_whose_name_a_way_at_another_address_bears_out() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "skiff");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and no way is kept under that \
         name: its line is dialled held to no name",
    );
    // Its link stands by the time its start is answered.
    let _ = answered(home, "192.0.2.10");
    kept_anew(&ways, "wren", "192.0.2.11");

    let said = log.through(
        "wren, which a line of the SSH file reached at 192.0.2.10, is held to no name still, \
         though the file written from the ways this node holds names it so: the way kept for \
         it is at 192.0.2.11",
    );
    assert!(
        !said
            .iter()
            .any(|line| line.contains("held to that name from now")),
        "a way at another address held the line's far end to the name: {said:?}"
    );
}

// A name was first weighed, as its line is dialled, by whom the way
// kept under it was heard from alone. A file whose line was written
// from a way since moved, so that the way kept under the name is at
// another address by its maker's word, held the far end of the old
// line to the name before its hello: the ways kept spoke against it
// for as long as that way stood, and once it lapsed nothing did, so
// whatever answers at the old address was held to the name with no
// way kept under it at all (our council on the address a name is
// borne out at, 000051: F1). A name is first weighed as it is weighed
// after: only a way kept at the address its line reaches bears it
// out.
#[test]
fn a_machine_holds_to_no_name_a_line_its_ways_file_names_while_the_way_kept_is_elsewhere() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.11")], &there);
    made_by(home, "tern");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and the way kept for it is at \
         192.0.2.11: its line is dialled held to no name",
    );
}

// A name that held as its line was first dialled was never weighed
// again while the line stayed dialled. Where the way kept under it
// then moved to another address, the ways kept spoke against the old
// line's far end at its next link for as long as that way stood, and
// once it lapsed nothing did: whatever answered at the old address
// was held to the name with no way kept under it at all (our council
// on the first weighing, 000053: F1, F8, F11). Each link over such a
// line weighs its name as it opens, by the rule it was first weighed
// by, and where no way kept bears it out the name waits from then.
#[test]
fn a_machine_weighs_as_each_link_opens_a_name_that_held_as_its_line_was_first_dialled() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "tern");
    named(home, &there);
    // Nothing answers there yet, so no link opens before the way
    // kept has moved: each dial ends before any hello.
    let says = home.join("bin").join("says-192.0.2.10");
    fs::remove_file(&says).expect("nothing answers there yet");
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    // Said once the name is weighed, as its line is first dialled.
    let first = log.through("names ssh mycelium@192.0.2.10, dialled now");
    assert!(
        !first
            .iter()
            .any(|line| line.contains("dialled held to no name")),
        "a name its maker's word bears out at the address dialled waits: {first:?}"
    );
    // The way moves, and then something answers at the old address
    // as wren: written beside and put in its place, so no dial under
    // way reads who is there as nobody (our council 000059: F28,
    // F33, F37, F45).
    kept_anew(&ways, "wren", "192.0.2.11");
    let staged = home.join("bin").join(".says.staged");
    fs::write(&staged, "wren").expect("who is there");
    fs::rename(&staged, &says).expect("who is there is put in its place");
    // Its link stands by the time its start is answered.
    let _ = answered(home, "192.0.2.10");
    fs::remove_file(ways.join("wren")).expect("the way that moved lapses");

    // No way kept speaks against the far end now, and none bears
    // its name out. A name restored there is said in the same look,
    // after this line, so the log is read on to one a later look
    // says: why the name waits, once a way is kept at a third
    // address (our council 000056: F1, F9, F12, F17).
    let mut said = log.through(
        "wren, which a line of the SSH file reached at 192.0.2.10, is taken as that machine \
         from now",
    );
    kept_anew(&ways, "wren", "192.0.2.12");
    said.extend(log.through(
        "wren, which a line of the SSH file reached at 192.0.2.10, is held to no name still, \
         though the file written from the ways this node holds names it so: the way kept for \
         it is at 192.0.2.12",
    ));
    assert!(
        !said.iter().any(|line| line.contains("held to that name")),
        "a name no way kept bears out held the far end of its old line: {said:?}"
    );
}

// A record of which machine made this one that was kept on an end's
// own first word names no maker for this, and the log said of a way
// heard from the machine it names that it «is neither that machine
// nor the one kept as having made this one», which sends whoever
// reads it to look for another maker (our council, 000048: F3, F17,
// F20; no test laid the mark: F2, F7, F15, F23).
#[test]
fn a_machine_holds_to_no_name_a_line_named_by_a_maker_kept_on_its_own_first_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "tern");
    fs::write(home.join("s").join("mycelium").join("said-made-by"), "tern")
        .expect("the mark of a first word is laid");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and the way kept under that name \
         was heard from tern, which is kept as having made this one only on its own first \
         word: its line is dialled held to no name",
    );
}

// A machine's own word of its way, said over a link nothing held to
// its name, keeps alive the very way already held as its maker's
// word, as that machine's own. The record of which machine made this
// one was read for that whether laid as the machine was made or kept
// on an end's own first word. So a room that was first to say it
// made this one passed a way on under another's name, at its own
// address, as of over three hours before; the far end of the line
// written from it, held to no name, said that very way as its own;
// the record became that machine's own word, and bore the name out
// within one look (our council on the weighing again, 000050: F2,
// F7, F18). A way heard from a maker kept on its own first word
// stays that maker's word.
#[test]
fn a_machine_keeps_a_first_word_makers_way_as_heard_though_an_end_unheld_says_it_its_own() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    let ways = home.join("s").join("mycelium").join("ways");
    // Past the three hours a maker's word stands unsaid.
    let at = now() - SignedDuration::from_hours(4);
    let kept = format!("# heard from tern at {at}\n{}\n", way("wren", "192.0.2.10"));
    fs::write(ways.join("wren"), kept).expect("a way is kept");
    made_by(home, "tern");
    fs::write(home.join("s").join("mycelium").join("said-made-by"), "tern")
        .expect("the mark of a first word is laid");
    named(home, &there);
    saying_its_own(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(
        "names the machine mycelium@192.0.2.10 reaches wren, and the way kept under that name \
         was heard from tern, which is kept as having made this one only on its own first \
         word: its line is dialled held to no name",
    );
    told(home, "192.0.2.10");
    let stands = fs::read_to_string(ways.join("wren")).expect("the way kept is read");
    assert!(
        stands.starts_with("# heard from tern at "),
        "the far end of a line held to no name made a first-word maker's way its own: \
         {stands:?}"
    );
}

// Which file is the one written from the ways is told by where it
// lies, as the two folders are written, and nothing said which one
// the node took so: a unit that spells the two apart has every name
// that file gives held unweighed, and one that lays the maker's list
// beside the ways has its names weighed, and either read as a room
// that works (the security desk's row, and our council, 000048: F18,
// F22). The node says it once, as it starts.
#[test]
fn a_machine_says_which_file_of_ssh_links_it_takes_as_written_from_its_ways() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "tern");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    let said = log.says("is taken as written from the ways this node holds");
    assert!(
        said.contains(&format!("the links file {}", home.join("lines").display())),
        "it names another file: {said}"
    );
}

// And where none lies beside the file the ways are written to.
#[test]
fn a_machine_says_that_no_file_of_ssh_links_lies_beside_the_ways_it_writes() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "tern");
    named(home, &there);
    let apart = home.join("apart");
    fs::create_dir(&apart).expect("a folder apart");
    let (_node, log) = Log::writing_ways(home, &apart.join("told"));

    let said = log.says("none is taken as written from the ways this node holds");
    assert!(
        said.contains(&format!("{}", apart.join("told").display())),
        "it names another file of ways: {said}"
    );
}

/// Stands in for a provider's program, and for the worker it reaches:
/// asked for a link, it says the node's own hello back as skiff, a
/// machine that releases none, and declares what the node's machine
/// does once that is said. It then says the way a file beside it
/// holds, as its own, and asks a start so as to know the way was
/// read, marking its answer; and it keeps the ways the node says of
/// tern.
const PROVIDER: &str = r#"#!/bin/sh
[ "$1" = link ] || exit 0
dir=${0%/*}
IFS= read -r hello || exit 1
printf '%s\n' "$hello" | sed -e 's/kestrel/skiff/g' -e 's/"releases":true/"releases":false/'
asked=
while IFS= read -r line; do
    case $line in
    *'"Ways"'*'tern 192.0.2.7 '*)
        printf '%s\n' "$line" > "$dir/hearing"
        mv "$dir/hearing" "$dir/heard"
        ;;
    *'"declared":{'*)
        if [ -z "$asked" ]; then
            asked=1
            printf '%s\n' "$line" | sed 's/kestrel/skiff/g'
            cat "$dir/way"
            printf '%s\n' '{"Start":{"ask":2,"start":{"work":{},"command":["/none"]}}}'
        fi
        ;;
    *'"Started":{"ask":2,'*)
        : > "$dir/said"
        ;;
    esac
done
"#;

/// Kestrel's node, a home's, kept in `home`: it keeps skiff's way at
/// one address and tern's at another, and dials skiff, a worker it
/// made, by a provider's program at a place that is a host's name.
fn maker(home: &Path) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    // No worker, as a person's own machine is: one that costs nothing.
    let config = home.join("c").join("mycelium");
    fs::create_dir_all(&config).expect("its configuration's folder is made");
    let fence = json!({"builders": [], "forges": [], "secrets": []});
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "fence": {"none": fence, "fence": fence, "strict": fence},
    });
    fs::write(config.join("declared.json"), declared.to_string())
        .expect("what it declares is written");
    let ways = home.join("s").join("mycelium").join("ways");
    fs::create_dir_all(&ways).expect("the folder of ways is made");
    heard(&ways, "skiff", "192.0.2.9");
    heard(&ways, "tern", "192.0.2.7");

    let bin = home.join("bin");
    fs::create_dir(&bin).expect("a folder of programs");
    let program = bin.join("lender");
    fs::write(&program, PROVIDER).expect("the stand-in is written");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it may run");
    // Skiff's own word of its way, at another address than the one kept.
    let own = json!({"Ways": {"ways": [{
        "way": way("skiff", "192.0.2.19"), "at": now().to_string(),
    }]}});
    fs::write(bin.join("way"), format!("{own}\n")).expect("the way it says");

    Running(
        mycelium(home, &["node"])
            .args(["--machine", "kestrel", "--via"])
            .arg(format!("{}:skiff.workers.example", program.display()))
            .current_dir(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    )
}

// A home dials each room it made by its provider's program, at a place
// that is a host's name and never the address the room's own way says.
// Only a line of the SSH file is held to the ways kept. Were this dial
// held so, the room's way, kept from its first link on, would speak
// against it at every dial after, and no way would cross home again
// (the owner's question on the rule, 6 December 2026). Ways cross it
// all the same, and it fails where `dialled_over` answers a line for
// every dial that pins a name. What the room says of its own way is
// kept no more as its own word, though: the place isn't its name, so
// the room was first to say that name, and the way held for it
// stands as it was heard (the owner's ruling on our council 000027,
// 650b0f94, 10 December 2026).
#[test]
fn a_home_dialling_a_machine_at_a_place_not_its_name_says_ways_and_keeps_none_as_its_own() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = maker(home);
    let bin = home.join("bin");

    made(home, &bin.join("said"), PATIENCE);
    let kept = home.join("s").join("mycelium").join("ways").join("skiff");
    let kept = fs::read_to_string(kept).expect("skiff's way is read");
    assert!(
        kept.starts_with("# heard from tern at ") && kept.contains("skiff 192.0.2.9 "),
        "the way a room first to say its name said of itself is kept as its own word: {kept}"
    );
    made(home, &bin.join("heard"), PATIENCE);
    let told = fs::read_to_string(bin.join("heard")).expect("what the node said is read");
    assert!(
        told.contains(&way("tern", "192.0.2.7")),
        "the node says the room no way it holds: {told}"
    );
}

/// How a stand-in's take went, as it answers it once its own name
/// is written over kestrel's.
const STANDS: &str = "{\"machine\":\"kestrel\",\"at\":\"2026-12-07T06:20:00Z\",\
    \"path\":\"/nix/store/cccccccccccccccccccccccccccccccc-mycelium\",\
    \"commit\":\"3333333333333333333333333333333333333333\",\"revision\":1796609000,\
    \"since\":\"2026-12-07T06:00:00Z\",\"took\":null,\"passed_on\":null,\"proved\":null,\
    \"restarts\":null,\"went_back\":null,\"before\":null,\"now\":2,\"lender\":null,\
    \"kept\":null}";

/// What `mycelium stood MACHINE` asked of kestrel's node in `home`
/// came to: whether it ended well, what it printed, and what it
/// said of why not.
fn stood(home: &Path, machine: &str) -> (bool, String, String) {
    let ended = mycelium(home, &["stood", machine])
        .output()
        .expect("the command runs");
    (
        ended.status.success(),
        String::from_utf8_lossy(&ended.stdout).into_owned(),
        String::from_utf8_lossy(&ended.stderr).into_owned(),
    )
}

// Whoever judges a build good for every room asks each how its take
// went, and rests on the answer as that room's own word. A line of
// the SSH file pins whatever name is first said over it, afresh at
// each start of its node, so the line holds its far end to that
// end's hello and no more (council 000158, 7 December 2026). Nor
// does a way kept under the name at the address dialled: it may be
// the far end's own word, kept before anything held that end to
// the name (council 000162). So a room asks how a take went of no
// line its file names nothing for, whatever way it keeps, and says
// what the line lacks.
#[test]
fn a_machine_asks_how_a_take_went_of_no_line_of_its_ssh_file_whatever_way_it_keeps() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    // The machine at each address, as it says its name: the one the
    // way kept at that address names; one no way is kept for, at an
    // address none is kept at; and one no way is kept for, where
    // another's is kept at that address.
    furnished(
        home,
        &[("tern", "192.0.2.7"), ("wren", "192.0.2.8")],
        &[
            ("192.0.2.7", "tern"),
            ("192.0.2.8", "skiff"),
            ("192.0.2.11", "osprey"),
        ],
    );
    fs::write(home.join("bin").join("stands"), STANDS).expect("what each answers");
    let _node = started(home);
    for address in ["192.0.2.7", "192.0.2.8", "192.0.2.11"] {
        answered(home, address);
    }

    let pins = "which pins the first name said over it and nothing before it";
    for (machine, address, lacking) in [
        ("tern", "192.0.2.7", pins),
        ("osprey", "192.0.2.11", pins),
        (
            "skiff",
            "192.0.2.8",
            "the ways it keeps speak against that name at the address dialled",
        ),
    ] {
        let (ended, printed, failed) = stood(home, machine);
        assert!(
            !ended && printed.is_empty() && failed.contains(lacking),
            "{machine}, a line's far end, is taken at its word (ended well: {ended}, printed \
             {printed:?}, said {failed:?})"
        );
        assert!(
            !home.join("bin").join(format!("stood-{address}")).exists(),
            "{machine} was asked how its take went all the same"
        );
    }
}

// What a worker is asked of how its take went is read as its
// machine's own word, so it is asked only where something held it
// to its name before it said one. The file of SSH links that names
// the machine a line reaches does: so a worker asks it of the far end
// of a line its file names as it says, and of none it names
// otherwise.
#[test]
fn a_machine_asks_how_a_take_went_of_a_line_its_file_names_as_it_says() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren"), ("192.0.2.12", "gull")];
    furnished(home, &[], &there);
    named(home, &[("192.0.2.10", "wren"), ("192.0.2.12", "heron")]);
    let bin = home.join("bin");
    fs::write(bin.join("stands"), STANDS).expect("what each answers");
    let _node = started(home);
    for (address, _) in there {
        answered(home, address);
    }

    let (ended, printed, failed) = stood(home, "wren");
    assert!(
        ended,
        "the far end of a line its file names as it says isn't asked how its take went: {failed}"
    );
    assert_eq!(
        printed,
        format!("{}\n", STANDS.replace("kestrel", "wren")),
        "what that room answered isn't what is printed"
    );
    let (ended, printed, failed) = stood(home, "gull");
    assert!(
        !ended
            && printed.is_empty()
            && failed.contains("which pins the first name said over it and nothing before it"),
        "one that says another name than its line's is taken at its word (ended well: {ended}, \
         printed {printed:?}, said {failed:?})"
    );
    assert!(
        !bin.join("stood-192.0.2.12").exists(),
        "gull was asked how its take went all the same"
    );
}

/// Stands in for a provider's program, and for the machine at the
/// place it is asked to link: it says the node's own hello back as
/// the machine that place's first word names, one that releases
/// nobody, declares what the node's machine does, asks a start so as
/// to know it is linked, and marks its answer. Where a file beside
/// it holds a way for that machine, it says it, as its own, ahead of
/// that start, so the way was heard by the time its answer is
/// marked. Asked how its take went, it keeps that it was asked and
/// answers what a file beside it holds, under its own name.
const PLACES: &str = r#"#!/bin/sh
[ "$1" = link ] || exit 0
dir=${0%/*}
name=${4%%.*}
IFS= read -r hello || exit 1
printf '%s\n' "$hello" | sed -e "s/kestrel/$name/g" -e 's/"releases":true/"releases":false/'
asked=
while IFS= read -r line; do
    case $line in
    *'"declared":{'*)
        if [ -z "$asked" ]; then
            asked=1
            printf '%s\n' "$line" | sed "s/kestrel/$name/g"
            [ -e "$dir/way-$name" ] && cat "$dir/way-$name"
            printf '%s\n' '{"Start":{"ask":2,"start":{"work":{},"command":["/none"]}}}'
        fi
        ;;
    *'"Started":{"ask":2,'*)
        : > "$dir/linked-$name"
        ;;
    *'"Stood":{"ask":'*)
        ask=${line#*'"ask":'}
        ask=${ask%%\}*}
        printf '%s\n' "$line" > "$dir/standing-$name"
        mv "$dir/standing-$name" "$dir/stood-$name"
        printf '{"Started":{"ask":%s,"reply":{"Ok":{"Stood":%s}}}}\n' \
            "$ask" "$(sed "s/kestrel/$name/" "$dir/stands")"
        ;;
    esac
done
"#;

/// Kestrel's node, a home's, kept in `home`: it made neither worker,
/// and dials each by a provider's program at a place it was told of,
/// skiff at the place named skiff and tern at a place that is a
/// host's name.
fn keeper(home: &Path) -> Running {
    keeping(home, &[])
}

/// Kestrel's node as [`keeper`] starts it, each worker of `own` saying
/// its own way, at the address beside it, once it is linked.
fn keeping(home: &Path, own: &[(&str, &str)]) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    let config = home.join("c").join("mycelium");
    fs::create_dir_all(&config).expect("its configuration's folder is made");
    let fence = json!({"builders": [], "forges": [], "secrets": []});
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "fence": {"none": fence, "fence": fence, "strict": fence},
    });
    fs::write(config.join("declared.json"), declared.to_string())
        .expect("what it declares is written");
    let bin = home.join("bin");
    fs::create_dir(&bin).expect("a folder of programs");
    let program = bin.join("lender");
    fs::write(&program, PLACES).expect("the stand-in is written");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it may run");
    fs::write(bin.join("stands"), STANDS).expect("what each answers");
    if !own.is_empty() {
        let ways = home.join("s").join("mycelium").join("ways");
        fs::create_dir_all(&ways).expect("the folder of ways is made");
    }
    for (machine, address) in own {
        let says = json!({"Ways": {"ways": [{
            "way": way(machine, address), "at": now().to_string(),
        }]}});
        fs::write(bin.join(format!("way-{machine}")), format!("{says}\n"))
            .expect("the way it says");
    }

    Running(
        mycelium(home, &["node"])
            .args(["--machine", "kestrel", "--via"])
            .arg(format!("{}:skiff", program.display()))
            .arg("--via")
            .arg(format!("{}:tern.workers.example", program.display()))
            .current_dir(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    )
}

// The owner's ruling on our council 000027 (650b0f94, 10 December
// 2026): a program's dial pins the first name said over it, so a
// room at a place that isn't its name was first to say that name,
// and its word of that name's way was kept as the machine's own,
// which a home says on to every room it dials. Only the room at the
// place it names itself as was held to its name before it spoke, so
// only its word of its own way is kept as its own.
#[test]
fn a_home_keeps_as_its_own_word_only_the_way_of_a_machine_at_the_place_it_names_itself_as() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = keeping(home, &[("skiff", "192.0.2.19"), ("tern", "192.0.2.17")]);
    let bin = home.join("bin");
    made(home, &bin.join("linked-skiff"), PATIENCE);
    made(home, &bin.join("linked-tern"), PATIENCE);

    let ways = home.join("s").join("mycelium").join("ways");
    let kept = fs::read_to_string(ways.join("skiff")).unwrap_or_default();
    assert!(
        kept.starts_with("# heard from skiff at ") && kept.contains("skiff 192.0.2.19 "),
        "the way a room at the place it names itself as said isn't kept as its own word: {kept}"
    );
    assert!(
        !ways.join("tern").exists(),
        "the way a room at a place that isn't its name said of that name is kept"
    );
}

// The machine that keeps the rooms reaches each by a provider's
// program, at a place a file names it, and made none of them by its
// own book (read at home, 7 December 2026: fifty places, each the
// very name its room says). A program's dial pins the first name
// said over it too, so what holds a room to its name there is the
// place: whoever wrote the file wrote the name, and the provider
// carried the link to that place, before the room said anything. So
// home asks how a take went of the room at the place it names itself
// as, and of no machine that says another name than its place.
#[test]
fn a_home_asks_how_a_take_went_only_of_a_machine_at_the_place_it_names_itself_as() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = keeper(home);
    let bin = home.join("bin");
    made(home, &bin.join("linked-skiff"), PATIENCE);
    made(home, &bin.join("linked-tern"), PATIENCE);

    let (ended, printed, failed) = stood(home, "skiff");
    assert!(
        ended,
        "the room at the place it names itself as isn't asked how its take went: {failed}"
    );
    assert_eq!(
        printed,
        format!("{}\n", STANDS.replace("kestrel", "skiff")),
        "what that room answered isn't what is printed"
    );
    let (ended, printed, failed) = stood(home, "tern");
    assert!(
        !ended
            && printed.is_empty()
            && failed.contains("by a provider's program, at a place that isn't named tern"),
        "a machine that says another name than its place is taken at its word (ended well: \
         {ended}, printed {printed:?}, said {failed:?})"
    );
    assert!(
        !bin.join("stood-tern").exists(),
        "tern was asked how its take went all the same"
    );
}

/// Has the stand-in at `address`, which says it is `name`, say its
/// own way there and then osprey's, a way under a name this node
/// holds none for, each as of now, once it is answered ([`told`]).
fn passing_on(home: &Path, address: &str, name: &str) {
    let at = now().to_string();
    let says = json!({"Ways": {"ways": [
        {"way": way(name, address), "at": at},
        {"way": way("osprey", "192.0.2.30"), "at": at},
    ]}});
    fs::write(
        home.join("bin").join(format!("own-{address}")),
        format!("{says}\n"),
    )
    .expect("the ways it says");
}

/// Lays in `home` the record that tern made kestrel, with the mark
/// that it was kept on an end's own first word.
fn made_on_a_first_word(home: &Path) {
    made_by(home, "tern");
    fs::write(home.join("s").join("mycelium").join("said-made-by"), "tern")
        .expect("the mark of a first word is laid");
}

/// What the log says as osprey's way, passed on by wren, is judged
/// and let go: no file is kept either where the way is never
/// judged (our council on the dial of a ways line, 000072: F2, F11,
/// F16, F26).
const REFUSED: &str = "a way wren said is let go: it is a way to osprey, and one passed on is kept \
                       only from the machine that made this one or from one that has said its \
                       own way over its own link";

// A line of the file written from the ways this node holds dials a
// place a way kept gives, so where that way was heard from a maker
// kept on an end's own first word the place is that maker's word,
// as a key pinned from its way is. Such a maker vouches for no end
// its way's key let in (#2386), and still vouched for the far end
// of this node's own dial of the line written from its way: a room
// first to say it made this one passed a way on under another's
// name at an address it answers at, the line written from it was
// dialled held to no name, and its far end, saying that very way,
// passed on ways under any name not held (our council 000067: F55,
// F62, F66, F72).
#[test]
fn a_machine_keeps_no_way_passed_on_over_a_line_written_from_a_first_word_makers_way() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_on_a_first_word(home);
    named(home, &there);
    passing_on(home, "192.0.2.10", "wren");
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(
        "which is kept as having made this one only on its own first word: its line is \
         dialled held to no name",
    );
    told(home, "192.0.2.10");
    log.says(REFUSED);
    let ways = home.join("s").join("mycelium").join("ways");
    assert!(
        !ways.join("osprey").exists(),
        "the far end of a line written from a first-word maker's way passed a way on"
    );
}

// And where the file written from the ways names nothing for the
// line: it is that file's line all the same, at a place a way kept
// gave (the security desk's row on a line passed on, 295c125e).
#[test]
fn a_machine_keeps_no_way_passed_on_over_a_nameless_line_of_its_ways_file_by_a_first_word() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_on_a_first_word(home);
    passing_on(home, "192.0.2.10", "wren");
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    told(home, "192.0.2.10");
    log.says(REFUSED);
    let ways = home.join("s").join("mycelium").join("ways");
    assert!(
        !ways.join("osprey").exists(),
        "the far end of a nameless line of the file written from the ways passed a way on, \
         its own held as heard from a first-word maker"
    );
}

// What the cut must spare: a maker laid as the machine was made
// vouches for the far end of such a line as before, whether a way
// kept bore its name out or its file names nothing for it, so the
// workers of a laid maker go on passing ways among themselves.
#[test]
fn a_machine_keeps_a_way_passed_on_over_a_line_of_its_ways_file_by_a_laid_makers_word() {
    for names in [true, false] {
        let home = tempfile::tempdir().expect("the node's home");
        let home = home.path();
        let there = [("192.0.2.10", "wren")];
        furnished(home, &[("wren", "192.0.2.10")], &there);
        made_by(home, "tern");
        if names {
            named(home, &there);
        }
        passing_on(home, "192.0.2.10", "wren");
        let (_node, log) = Log::writing_ways(home, &home.join("told"));

        if names {
            log.says(HELD_AHEAD);
        }
        told(home, "192.0.2.10");
        let ways = home.join("s").join("mycelium").join("ways");
        let passed = fs::read_to_string(ways.join("osprey")).unwrap_or_default();
        assert!(
            passed.starts_with("# heard from wren at ") && passed.contains("osprey 192.0.2.30 "),
            "a way passed on over a line of the file written from the ways, named: {names}, \
             its own held as heard from a laid maker: {passed:?}"
        );
    }
}

// And what the cut must not reach: a line of a file that lies apart
// from the ways is a hand's, at a place whoever wrote it chose, so
// a maker kept on an end's own first word vouches for its far end
// as before, named or not. A cut that took every line under such a
// maker passed each case above (our council on the dial of a ways
// line, 000072: F9, F17).
#[test]
fn a_machine_keeps_a_way_passed_on_over_a_hands_line_by_a_first_word_makers_word() {
    for names in [true, false] {
        let home = tempfile::tempdir().expect("the node's home");
        let home = home.path();
        let there = [("192.0.2.10", "wren")];
        furnished(home, &[("wren", "192.0.2.10")], &there);
        made_on_a_first_word(home);
        if names {
            named(home, &there);
        }
        passing_on(home, "192.0.2.10", "wren");
        let apart = home.join("apart");
        fs::create_dir(&apart).expect("a folder apart");
        let (_node, log) = Log::writing_ways(home, &apart.join("told"));

        if names {
            log.says(HELD_AHEAD);
        }
        told(home, "192.0.2.10");
        let ways = home.join("s").join("mycelium").join("ways");
        let passed = fs::read_to_string(ways.join("osprey")).unwrap_or_default();
        assert!(
            passed.starts_with("# heard from wren at ") && passed.contains("osprey 192.0.2.30 "),
            "a way passed on over a hand's line, named: {names}, its own held as heard from a \
             first-word maker: {passed:?}"
        );
    }
}

/// What the log says as this node's dial of a line of the file
/// written from the ways it holds comes to prove wren, before it
/// says by what.
const PLACED: &str = "wren, which a line of the file written from the ways this node holds \
                      reached at 192.0.2.10, is proved by no pinned key: what proves it is that \
                      line's place";

// The far end of this node's own dial of a line is proved by the
// line: a start, a build, a lend or a quest it asks as a room
// beside this one is let in by it. A line of the file written from
// the ways dials a place a way kept gave, the word of whichever
// machine said that way, and nothing told such a link from one a
// hand's line proved: how many links a way's word alone proves was
// read from no log, so nothing could say what holding them
// otherwise would stop (the owner's seat, 0b4164cc; the security
// desk, d8e4024a; our council on the dial of a ways line, 000072:
// F20). It is said as the link opens, with whether a way kept bore
// the line's name out. Since that count was read the place alone
// proves nothing, and the line says so of a name no way bears out
// (the case below the next two).
#[test]
fn a_machine_says_as_a_link_opens_that_the_place_of_a_line_of_its_ways_file_proves_it() {
    for (laid, said) in [
        (false, UNPROVED.to_owned()),
        (true, format!("{PLACED}, its name borne out by a way kept")),
    ] {
        let home = tempfile::tempdir().expect("the node's home");
        let home = home.path();
        let there = [("192.0.2.10", "wren")];
        furnished(home, &[("wren", "192.0.2.10")], &there);
        if laid {
            made_by(home, "tern");
            named(home, &there);
        } else {
            made_on_a_first_word(home);
        }
        let (_node, log) = Log::writing_ways(home, &home.join("told"));

        log.says(&said);
    }
}

// And one the ways kept spoke against as its link opened is proved
// by nothing until none does: what its line's place makes of it is
// said then, and not before.
#[test]
fn a_machine_says_a_ways_lines_place_proves_its_far_end_once_no_way_speaks_against_it() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(
        home,
        &[("tern", "192.0.2.7"), ("wren", "192.0.2.8")],
        &there,
    );
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    assert_eq!(answered(home, "192.0.2.10"), UNHELD, "an unheld's answer");
    fs::remove_file(ways.join("wren")).expect("the wrong way lapses");
    let unheld = log.through("is taken as that machine from now");
    assert!(
        !unheld.iter().any(|line| line.contains(BY_NO_KEY)),
        "what a ways line's place makes of a far end was said of one its ways spoke \
         against: {unheld:?}"
    );
    log.says(UNPROVED);
}

// And one whose name a way kept bears out while its link stands is
// said again then: a room started while its ways were a day unsaid
// dials every such line named by nothing, and its maker says each
// way again as it links, so a log that said each only as it opened
// would count as proved by a place alone the links a kept way now
// names (our council on this line, 000079: F21).
#[test]
fn a_machine_says_a_ways_lines_name_is_borne_out_once_a_way_kept_bears_it_out() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "skiff");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));
    let ways = home.join("s").join("mycelium").join("ways");

    log.says(UNPROVED);
    // Its link stands by the time its start is answered.
    let _ = answered(home, "192.0.2.10");
    kept_anew(&ways, "wren", "192.0.2.10");

    log.says(&format!("{PLACED}, its name borne out by a way kept"));
}

/// What the log says of wren where nothing but the place of a line
/// of the file written from the ways this node holds reached it.
/// What every line the log says of a ways line's place holds,
/// whatever it makes of the far end.
const BY_NO_KEY: &str = "which a line of the file written from the ways this node holds reached \
                         at 192.0.2.10, is proved by no pinned key: ";

const UNPROVED: &str = "wren, which a line of the file written from the ways this node holds \
                        reached at 192.0.2.10, is proved by no pinned key: that line's place \
                        alone proves nothing";

/// What a refusal says to wren of what would prove it, where
/// nothing but the place of such a line reached it.
const WAITS: &str = "kestrel dialled wren by a line of the file written from the ways it holds, \
                     whose place alone proves nothing: over this link nothing proves it until \
                     that file names it wren and a way kestrel keeps bears that name out";

/// What wren reads, whole, where the ways kestrel keeps speak against it.
const UNHELD: &str = "{\"Err\":\"kestrel starts nothing for wren, a worker no pinned key proved to \
    it: kestrel dialled wren by a line of its SSH file, and the ways kestrel keeps don't leave it \
    the machine that line reaches, which kestrel's log says and kestrel judges again each minute: \
    ask it again later, and where it is refused again, a session that meets this tells its \
    orchestrator, as a finding, that kestrel holds nothing that proves wren\"}";

// The count of that line is read: on home and on four rooms no link
// stood on a ways line's place alone, and the four that stood on a
// ways line had its name borne out (the owner's seat, 274a6706). So
// the place alone proves nothing from here on: a line of the file
// written from the ways dials a place a way kept gave, the word of
// whichever machine said that way, and what its far end asks as a
// room beside this one is refused, as of any end nothing proved,
// until a way kept bears the line's name out. The refusal says
// what ends it, since nothing asks again by itself as that comes:
// the far end does.
#[test]
fn a_machine_takes_a_ways_lines_far_end_for_no_sibling_until_a_way_kept_bears_its_name_out() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "tern");
    named(home, &there);
    let bin = home.join("bin");
    fs::write(bin.join("asks-192.0.2.10"), "osprey 192.0.2.30 ").expect("what it waits for");
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(UNPROVED);
    let unproven = "a worker no pinned key proved to it";
    let first = answered(home, "192.0.2.10");
    assert!(
        first == format!("{{\"Err\":\"kestrel starts nothing for wren, {unproven}: {WAITS}\"}}"),
        "a start asked over a ways line no way kept bears out is let in, or refused in \
         words that don't say what ends it: {first}"
    );
    let quest = beside(home, "192.0.2.10");
    assert!(
        quest.contains(WAITS),
        "and its quest is answered, or refused in words that don't say what ends it: {quest}"
    );

    // The machine that made this one says wren's way, which bears
    // the line's name out while its link stands.
    let mut maker = Maker::linked(home);
    maker.says(&[way("wren", "192.0.2.10")]);
    log.says(&format!("{PLACED}, its name borne out by a way kept"));
    // And one way more, which the node says on to wren: wren asks
    // again once it hears it.
    maker.says(&[way("osprey", "192.0.2.30")]);
    let held = later(home, "192.0.2.10");
    assert!(
        !held.contains(unproven),
        "a start asked again once a way kept bore the name out is refused still: {held}"
    );
    let quest = quested(home, "192.0.2.10");
    assert!(
        !quest.contains(WAITS) && !quest.contains("only over a link that came in by"),
        "and its quest is refused still: {quest}"
    );
}

// What a quest so refused ends in. A room's node that finds a
// quest nowhere nearer may ask the rooms beside it and count each
// that refuses as one that holds none, but for one whose refusal
// ends `ask again`: where any did, it tells its asker to ask
// again. This refusal may end, once a way kept bears the name
// out, and said as a standing one it had the asker told that no
// room beside held the quest (our council on the cut, 000112:
// F26). A start is asked again by whoever asked it, by no words
// of its refusal, so its refusal ends as it did.
#[test]
fn a_quest_refused_until_a_way_bears_a_name_out_says_to_ask_again() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[], &there);
    made_by(home, "tern");
    named(home, &there);
    let (_node, log) = Log::writing_ways(home, &home.join("told"));

    log.says(UNPROVED);
    let quest = beside(home, "192.0.2.10");
    assert!(
        quest.contains(WAITS) && quest.ends_with("bears that name out; ask again\"}"),
        "a quest refused until a way kept bears a name out isn't one to ask again: {quest}"
    );
    let start = answered(home, "192.0.2.10");
    assert!(
        start.contains(WAITS) && !start.contains("ask again"),
        "and a start so refused is, or says nothing of what ends it: {start}"
    );
}

// What the line must not be said of: a line of a file that lies
// apart from the ways is a hand's, at a place whoever wrote it
// chose, named or not, and its far end is proved by that hand's
// word. Said of every line, the count the line is for would be
// the count of all a worker dials. The whole log is read, which the
// line it says of the file its ways are written to shows.
#[test]
fn a_machine_says_of_no_hands_line_that_its_place_alone_proves_its_far_end() {
    for names in [true, false] {
        let home = tempfile::tempdir().expect("the node's home");
        let home = home.path();
        let there = [("192.0.2.10", "wren")];
        furnished(home, &[("wren", "192.0.2.10")], &there);
        made_on_a_first_word(home);
        if names {
            named(home, &there);
        }
        saying_its_own(home, &there);
        let apart = home.join("apart");
        fs::create_dir(&apart).expect("a folder apart");
        let (node, log) = Log::writing_ways(home, &apart.join("told"));

        let proven = told(home, "192.0.2.10");
        assert!(
            !proven.contains("a worker no pinned key proved to it"),
            "the far end of a hand's line, named: {names}, is no sibling proven: {proven}"
        );
        let said = log.once_ended(node);
        let read = "none is taken as written from the ways this node holds";
        assert!(
            said.iter().any(|line| line.contains(read)),
            "the log read, named: {names}, is not the node's from its start: {said:?}"
        );
        assert!(
            !said.iter().any(|line| line.contains(BY_NO_KEY)),
            "what a ways line's place makes of a far end was said of a hand's line, named: \
             {names}: {said:?}"
        );
    }
}

// The name a far end's hello gives is its own words, and a link's
// opening said it to the log before anything held it to the letters
// a mesh name is made of: the line that says the ways kept speak
// against it opens with it, and so does the link's own failure once
// no record can be kept under it. So a far end that named itself as
// a sentence of this node's log wrote that sentence there, at the
// head of a line, for whoever counts such lines (our council on the
// count of the links a ways line proves, 000080: F35). A hello whose
// name is no mesh name is refused before any line says it, by its
// length alone.
#[test]
fn a_machine_says_nothing_of_the_name_a_hello_gives_that_is_no_mesh_name() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let forged = "wren, which a line of the file written from the ways this node holds reached \
                  at 192.0.2.10, is proved by no pinned key: what proves it is that line's place \
                  alone";
    furnished(home, &[("wren", "192.0.2.10")], &[("192.0.2.10", forged)]);
    let (_node, log) = Log::of(home);

    let said = log.through("mesh name");

    // Its head, short enough that a line saying the name cut short
    // holds it too.
    let head = "wren, which a line of the file written";
    assert!(
        !said.iter().any(|line| line.contains(head)),
        "a name that is no mesh name was said to the log as its far end gave it: {said:?}"
    );
    let refused = said.last().expect("the line that refuses it");
    assert!(
        refused.contains("a name of 161 bytes that is no mesh name"),
        "its hello is refused by its length alone: {refused}"
    );
}

// And a link that opens with its line's name borne out is never
// said first to be proved by the place alone: the count is of the
// last said of a name and an address, and a link said both ways as
// it opened would be counted by whichever the log ended on (our
// council on this line, 000080: F25, F29). The whole log is read,
// once the link stands and its start is answered, so one said after
// the other is caught as one said before it is (our council on the
// pins of this line, 000087: F1).
#[test]
fn a_machine_says_of_no_link_opened_borne_out_that_its_place_alone_proves_it() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let there = [("192.0.2.10", "wren")];
    furnished(home, &[("wren", "192.0.2.10")], &there);
    made_by(home, "tern");
    named(home, &there);
    let (node, log) = Log::writing_ways(home, &home.join("told"));

    // Its link stands by the time its start is answered.
    let _ = answered(home, "192.0.2.10");
    let said = log.once_ended(node);

    let borne = format!("{PLACED}, its name borne out by a way kept");
    assert!(
        said.iter().any(|line| line.contains(&borne)),
        "a link opened with its name borne out was never said so: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains(UNPROVED)),
        "a link opened with its name borne out was said to be proved by nothing, its \
         line's place alone: {said:?}"
    );
}
