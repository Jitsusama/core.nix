//! A room's node dialling the lines of its SSH file, where it keeps
//! ways: what the far end of a line says it is, is held to the way kept
//! for that name, so a line written from a way another machine passed on
//! proves no more than that way says.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::process::{Child, Stdio};
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};
use process::{made, mycelium};
use serde_json::{Value, json};

mod process;

/// How long the node has to start, link and answer.
const PATIENCE: Duration = Duration::from_secs(30);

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
const STAND_IN: &str = r#"#!/bin/sh
while [ "$1" != -- ]; do shift; done
at=${2#*@}
dir=${0%/*}
name=$(cat "$dir/says-$at") || exit 1
into=answered
[ -e "$dir/said-$at" ] && into=again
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
    *'"Started":{"ask":3,'*)
        printf '%s\n' "$line" > "$dir/asking-$at"
        mv "$dir/asking-$at" "$dir/beside-$at"
        ;;
    *'"Started":{"ask":2,'*)
        : > "$dir/said-$at"
        exit 0
        ;;
    *'"Started"'*)
        printf '%s\n' "$line" > "$dir/answering-$at"
        mv "$dir/answering-$at" "$dir/$into-$at"
        if [ "$into" = answered ] && [ -e "$dir/way-$at" ]; then
            cat "$dir/way-$at"
            printf '%s\n' '{"Start":{"ask":2,"start":{"work":{},"command":["/none"]}}}'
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

/// Kestrel's node, a room's, kept in `home`: it keeps tern's way at
/// one address and wren's at another, and its file of SSH links names
/// four machines, each a stand-in.
fn room(home: &Path) -> Running {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    // A worker, as a room is: one paid for.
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
    heard(&ways, "tern", "192.0.2.7");
    heard(&ways, "wren", "192.0.2.8");

    let bin = home.join("bin");
    fs::create_dir(&bin).expect("a folder of programs");
    let ssh = bin.join("ssh");
    fs::write(&ssh, STAND_IN).expect("the stand-in is written");
    fs::set_permissions(&ssh, fs::Permissions::from_mode(0o755)).expect("it may run");
    // The machine at each address, as it says its name: the one the way
    // kept at that address names, one no way is kept for where a way is
    // kept at that address, one kept at another address, and one no
    // way is kept for at an address none is kept at.
    for (address, says) in [
        ("192.0.2.7", "tern"),
        ("192.0.2.8", "skiff"),
        ("192.0.2.10", "wren"),
        ("192.0.2.11", "osprey"),
    ] {
        fs::write(bin.join(format!("says-{address}")), says).expect("who is there");
    }
    // The one that says it is wren says so of its way too, once it is
    // answered: wren's way as wren's own word, at its own address.
    let own = json!({"Ways": {"ways": [{
        "way": way("wren", "192.0.2.10"), "at": now().to_string(),
    }]}});
    fs::write(bin.join("way-192.0.2.10"), format!("{own}\n")).expect("the way it says");
    let lines = home.join("lines");
    let named = [7, 8, 10, 11].map(|last| format!("mycelium@192.0.2.{last}\n"));
    fs::write(&lines, named.concat()).expect("the file of SSH links");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(&path)))
            .expect("a search path");

    Running(
        mycelium(home, &["node"])
            .args(["--machine", "kestrel", "--ssh-file"])
            .arg(&lines)
            .env("PATH", path)
            .current_dir(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    )
}

// A room dials each line of its SSH file and took the machine at its
// far end as a sibling proven, whatever name that end said first: so
// far every line was its maker's word. What reads a room's ways writes
// lines from ways a sibling passed on, each with the key of the one
// machine it names, so the name a far end says is held to the way kept
// for it (the owner's ruling on the reader, 6 December 2026).
#[test]
fn a_room_holds_what_a_line_of_its_ssh_file_reached_to_the_way_it_keeps() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = room(home);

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
fn a_room_answers_no_quest_to_one_a_line_reached_that_its_ways_speak_against() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = room(home);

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
