//! The tests of a node asked a take whose word to go onward names its
//! machines, says every machine, or names none: what it refuses at its
//! socket, what it keeps, and what crosses its link.
//!
//! KP0L6A a64e853f, 7 December 2026: one take said to go onward went
//! from the room asked to every room in its reach, seat rooms among
//! them. The word names its rooms now, and a word that names none is
//! refused where a client says it and goes nowhere where a link does.

use super::*;

/// What a node answers a take that says the bare word at its socket.
const UNNAMED: &str = "a take that goes onward names the machines it may reach, and this names \
                       none: say `--onward MACHINE,MACHINE`, each a machine's name, or \
                       `--onward-to-all` to have every worker machine in reach of each machine \
                       that takes it asked";

/// The take of the build of `kind` at `path` asked of `machine` at a
/// node's socket, saying `word` of going onward.
fn asked(machine: &str, kind: &str, path: &Path, word: &Value) -> Request {
    let mut said = json!({"machine": machine, "kind": kind, "path": path});
    for (key, value) in word.as_object().expect("a word's fields") {
        said[key.as_str()] = value.clone();
    }
    serde_json::from_value(json!({"Take": said})).expect("a take reads")
}

/// What `take`, a frame that crossed, says of going onward: whether
/// it was passed on, the machines it names, the bare word and the word for
/// every machine.
fn word_of(take: &Value) -> [Option<Value>; 4] {
    ["passed", "to", "onward", "to_all"].map(|field| take.get(field).cloned())
}

#[tokio::test]
async fn a_bare_word_said_at_a_socket_is_refused_and_says_to_name_the_machines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _builds, _node, _lines) = skiff_beside_tern(dir.path(), &store).await;
    let path = socket.with_file_name("store").join(store_entry("mycelium"));
    for (machine, kind) in [
        ("tern", "mycelium"),
        ("skiff", "mycelium"),
        ("skiff", "harness"),
    ] {
        let bare = asked(machine, kind, &path, &json!({"onward": true}));
        assert_eq!(
            ask(socket.clone(), bare).await,
            Err(UNNAMED.to_owned()),
            "a {kind} asked of {machine}: said bare, the word would go to every room, and \
             is refused before anything is fetched or crosses a link"
        );
    }
    // A process at this socket may write `from` too, as a link's end
    // does for the machine it asks for. Of another machine that is no
    // end's word, and the bare word never leaves this node by it.
    let bare = json!({"onward": true, "from": "wren"});
    assert_eq!(
        ask(socket.clone(), asked("tern", "mycelium", &path, &bare)).await,
        Err(UNNAMED.to_owned()),
        "said bare with a machine it is asked for, of a machine that isn't this one"
    );
}

#[tokio::test]
async fn machines_named_past_the_most_or_by_no_name_are_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, _builds, _node, _lines) = skiff_beside_tern(dir.path(), &store).await;
    let path = socket.with_file_name("store").join(store_entry("mycelium"));
    let many: Vec<String> = (0..65).map(|number| format!("rook-{number}")).collect();
    assert_eq!(
        ask(
            socket.clone(),
            asked("skiff", "mycelium", &path, &json!({"to": many}))
        )
        .await,
        Err("a take names at most 64 machines to go onward to, and this names 65".to_owned()),
        "a word is no list of a realm"
    );
    // Our council 000150 (F16), 7 December 2026: a room was named by
    // anything with no space or control character in it, up to 255
    // bytes, and said back in the refusal. It is named as a machine
    // is, by the rule a take's word is held to
    // (`node/demand/name.rs`), and the refusal says how many aren't,
    // and none of them.
    let long = "r".repeat(65);
    for no_name in ["a room", long.as_str(), "os\u{202e}prey", "wren,osprey"] {
        let refused = ask(
            socket.clone(),
            asked(
                "skiff",
                "mycelium",
                &path,
                &json!({"to": ["wren", no_name]}),
            ),
        )
        .await;
        assert_eq!(
            refused,
            Err(
                "a take names each machine it goes onward to as a machine is named, in at \
                 most 64 bytes of letters, digits, dashes, dots and underscores; named \
                 otherwise: 1 of the 2 this names"
                    .to_owned()
            ),
            "what is no machine's name names no room: {no_name:?}"
        );
    }
}

#[tokio::test]
async fn a_take_crosses_with_the_machines_it_names_and_never_the_bare_word_beside_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, builds, _node, mut lines) = skiff_beside_tern(dir.path(), &store).await;
    let path = socket.with_file_name("store").join(store_entry("mycelium"));
    let machines = json!(["tern", "wren"]);
    // Passed on by skiff, whose own health proved it.
    let said = json!({"kind": "mycelium", "path": path, "to": machines});
    let named: crate::take::Take = serde_json::from_value(said).expect("a take reads");
    proved(&builds, &named);
    let crossed = tokio::time::timeout(PATIENCE, next_take(&mut lines))
        .await
        .expect("tern, which the word names, is asked the build skiff proved");
    assert_eq!(
        word_of(&crossed),
        [Some(json!(true)), Some(machines.clone()), None, None],
        "with the rooms as they were named, for tern to pass it on by, and no bare word, \
         which an end from before rooms were named would read as every room: {crossed}"
    );
    // Asked at skiff's socket, of a worker of its own.
    store.mark_worker("tern", true);
    let every = json!({"onward": true, "to_all": true});
    let words = [
        (
            json!({"to": machines}),
            [None, Some(machines.clone()), None, None],
        ),
        (every, [None, None, Some(json!(true)), Some(json!(true))]),
    ];
    for (word, crosses) in words {
        let take = asked("tern", "mycelium", &path, &word);
        let asking = tokio::spawn(ask(socket.clone(), take));
        let crossed = tokio::time::timeout(PATIENCE, next_take(&mut lines))
            .await
            .expect("tern is asked what skiff was");
        assert_eq!(word_of(&crossed), crosses, "as it was asked: {crossed}");
        asking.abort();
    }
}

// What a node from before a take named its machines hands on is the
// bare word, the only one it has. It is taken, since the machine is one the
// older node meant to ask, and nothing is kept to pass it on by.
#[tokio::test]
async fn a_bare_word_a_link_hands_on_is_taken_and_keeps_no_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, builds, _node, _lines) = skiff_beside_tern(dir.path(), &store).await;
    let build = stand_in_nix(&socket).join(store_entry("mycelium"));
    fs::create_dir_all(build.join("bin")).expect("a build");
    crate::stand_in::program(
        &build.join("bin/mycelium"),
        "#!/bin/sh\necho 'frame Take'\n",
    );
    fs::create_dir_all(build.join("share/mycelium")).expect("its share");
    fs::write(build.join("share/mycelium/revision"), "1000\n").expect("its revision");
    let said = json!({"machine": "skiff", "kind": "mycelium", "path": build,
        "from": "tern", "passed": true, "onward": true});
    let asked = serde_json::from_value::<Request>(json!({"Take": said}));
    let taken = ask(socket, asked.expect("a take reads")).await;
    assert!(
        matches!(&taken, Ok(Response::Taken(taken)) if taken["ended"] == "restarting"),
        "skiff takes what tern, a room beside it, passed on: {taken:?}"
    );
    for word in ["mycelium.onward", "mycelium.onward-to"] {
        assert!(
            fs::symlink_metadata(builds.links.join(word)).is_err(),
            "and keeps no {word} for the node that starts as the build to pass it on by"
        );
    }
}
