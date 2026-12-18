//! A window joined back, asked at a node's own socket: by a window
//! on its machine, which the node asks the machine that dialled
//! their link to join, and by the end of a link the node dialled,
//! for a window at its far end, which the node joins by a stream of
//! its own.
//!
//! The stream types into a session what a window types, so these
//! hold both nodes to who may ask: the window's to the person or an
//! agent shown unfenced, the dialler's to its own process, where the
//! end of each link it dialled runs; and the dialler's to a session
//! it reads as held and a way a key proved.

use std::time::Duration;

use super::*;
use crate::declared::Kind;
use crate::link::dial::bulk::{Asked, Through};
use crate::node::joins::back::{asked_as, carried as carried_out, piped_together};
use crate::node::tests::carried::{asks_to_carry, carried, handed};
use crate::node::tests::stops_asked::{NOT_SHOWN, home, home_asked_by};
use crate::wire::{By, Request};

/// The token a window waits by, as these tests say one.
const TOKEN: &str = "0123456789abcdef";

/// The line a window says to have itself joined back to the session
/// held as `held` on `machine`.
fn joining(machine: &str, held: &str) -> Value {
    json!({"JoinBack": {"machine": machine, "held": held, "token": TOKEN}})
}

/// The end of wren's link as it says what it carries over its
/// `Carry` connection, of a build that carries an ask to join a
/// window back.
fn wrens_end() -> Value {
    json!({"Carry": {"machine": "wren", "reopens": true, "joins_back": true}})
}

/// What `skiff` answers `ask` with the link whose `lines` these are
/// handed nothing.
async fn unhanded(skiff: &Shared<Memory>, lines: &mut Link, ask: &Value) -> Value {
    tokio::select! {
        biased;
        handed = heard(&mut lines.0) => panic!("the link was handed {handed}"),
        answered = asks_to_carry(skiff, ask) => answered,
    }
}

// A window on a machine whose link another machine dialled reached
// nothing by the words its node gave: they name a way nobody
// opened. Its node asks that machine over the link, by the words
// the window said, and answers with the name of the machine it
// asked, never one that machine said: the window takes the stream
// of that machine alone. And it asks for the person or an agent
// shown unfenced, since the stream types into a session elsewhere.
#[tokio::test]
async fn a_window_is_joined_back_by_the_machine_its_link_reaches_for_no_agent_in_a_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home(dir.path(), By::Person);
    let (mut lines, mut writing) = carried(&skiff, &wrens_end()).await;
    let ask = joining("wren", "ab12");

    let mut asking = std::pin::pin!(asks_to_carry(&skiff, &ask));
    assert_eq!(
        handed(&mut lines, &mut asking).await,
        json!({"ask": 0, "asked": ask}),
        "wren is asked over its link, by the words the window said"
    );
    let joining_back = json!({"Ok": {"JoiningBack": {"from": "heron"}}});
    said(&mut writing, &json!({"ask": 0, "reply": joining_back})).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(json!({"Ok": {"JoiningBack": {"from": "wren"}}})),
        "the window is told the machine that was asked, whatever that machine said"
    );

    // What the machine refused is said as it said it.
    let mut asking = std::pin::pin!(asks_to_carry(&skiff, &ask));
    let _ = handed(&mut lines, &mut asking).await;
    let why = "wren reads no session held as ab12 on wren now; join one that `mycelium \
               sessions` lists on wren";
    said(&mut writing, &json!({"ask": 1, "reply": {"Err": why}})).await;
    assert_eq!(
        tokio::time::timeout(PATIENCE, asking).await,
        Ok(json!({ "Err": why })),
        "a refusal there is the window's to read"
    );

    for (judged, shown, why) in [
        (Kind::Fence, false, NOT_SHOWN),
        (Kind::None, false, NOT_SHOWN),
        (Kind::Strict, true, "this asks as a strictly fenced agent"),
    ] {
        let agent = home_asked_by(dir.path(), By::Agent(judged), shown);
        let mut link = carried(&agent, &wrens_end()).await;
        let refused = format!(
            "only the person or an unfenced agent has a window joined back, and {why}; ask \
             from a session begun outside every fence"
        );
        assert_eq!(
            unhanded(&agent, &mut link, &ask).await,
            json!({ "Err": refused }),
            "an agent the judge names {judged} is refused, and wren asked nothing"
        );
    }
}

// A link's end runs apart from its node and is older after each
// update: one from before the ask is handed none of it, which a
// node from before this would read as no ask at all, and the window
// is told to join by the words it went by before.
#[tokio::test]
async fn a_link_from_before_the_ask_is_handed_no_window_to_join_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home(dir.path(), By::Person);
    let older = json!({"Carry": {"machine": "wren", "reopens": true, "uses": true}});
    let mut link = carried(&skiff, &older).await;

    let answer = unhanded(&skiff, &mut link, &joining("wren", "ab12")).await;

    assert_eq!(
        refused(&answer),
        "wren's link here is too old to carry an ask to join a window back; join it by the \
         words `mycelium sessions` gives until both run a build that carries it",
    );
}

// Each word of the ask is a word of a command some machine runs, and
// only a machine a link reaches now, that this node doesn't hold the
// session of itself, has anything to join back: each other ask is
// refused here in words, and no link is handed anything.
#[tokio::test]
async fn a_window_that_names_what_no_link_joins_back_is_refused_and_no_link_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home(dir.path(), By::Person);
    let mut link = carried(&skiff, &wrens_end()).await;
    let unshaped = "skiff joins a window back only by a machine's name, a hold's id and a \
                    window's token, and was given words shaped as none of them; join it by \
                    the words `mycelium sessions` gives";
    let mut token = joining("wren", "ab12");
    token["JoinBack"]["token"] = json!("../ab12.sock");
    for (ask, why) in [
        (joining("-oProxyCommand=sh", "ab12"), unshaped),
        (joining("wren", "ab12 -- sh"), unshaped),
        (token, unshaped),
        (
            joining("skiff", "ab12"),
            "skiff is this machine, which joins what it holds itself: `mycelium attach ab12` \
             joins it",
        ),
        (
            joining("heron", "ab12"),
            "heron is reached by no link here now, so nothing joins a window back; open it \
             again once `mycelium machines` says a link reaches it",
        ),
    ] {
        let answer = unhanded(&skiff, &mut link, &ask).await;
        assert_eq!(refused(&answer), why, "{ask}");
    }
}

/// The ask the end of a link `skiff` dialled to wren hands it, for
/// a window on wren to join to the session held as ab12 on skiff.
fn for_wrens_window() -> Request {
    let mut ask = joining("skiff", "ab12");
    ask["JoinBack"]["from"] = json!("wren");
    serde_json::from_value(ask).expect("an ask")
}

// Any process at a node's socket can say a window's machine, and
// only the end of a link weighed whether its far end is that one.
// That end runs in the node's own process, where no session does:
// so asked by any other process the node starts nothing. And asked
// by its own, it joins only a session it reads as held where the
// ask says, over a way whose machine a key proved under the
// window's name this run.
#[tokio::test]
async fn a_node_starts_a_stream_only_for_its_own_links_end_of_a_session_it_reads_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let own = i32::try_from(std::process::id()).expect("an id");
    let mut skiff = home(dir.path(), By::Person);

    for another in [None, Some(1), Some(own + 1)] {
        skiff.client = another;
        assert_eq!(
            skiff.joined_or_used(for_wrens_window()).await,
            Err(
                "skiff joins a window back only at the ask of a link it dialled, and a \
                 process at its socket asked; open the window on the machine it shows on, \
                 whose node asks skiff over its link"
                    .to_owned()
            ),
            "asked by {another:?}"
        );
    }

    skiff.client = Some(own);
    assert_eq!(
        skiff.joined_or_used(for_wrens_window()).await,
        Err(
            "skiff reads no session held as ab12 on skiff now; join one that `mycelium \
             sessions` lists on skiff"
                .to_owned()
        ),
        "a session it reads none of is joined"
    );

    let mut held = on_quest("s-held", "HELD01", "skiff", "idle", "QEST-20261208-LANE01");
    held.held = Some("ab12".to_owned());
    skiff.lock().state.set_sessions(vec![held]);
    assert_eq!(
        skiff.joined_or_used(for_wrens_window()).await,
        Err(
            "skiff reaches wren by no way a key proved under that name, a provider's program \
             proving none; open the window from a machine skiff dials over SSH"
                .to_owned()
        ),
        "a stream is started to a machine no way of its own reaches by a key"
    );
}

/// The bulk stream a link's way to wren is asked for, over SSH.
fn over_ssh() -> Asked {
    let words = [
        "-o",
        "IdentityFile=/keys/skiff",
        "--",
        "worker@wren.example",
        "/run/current-system/sw/bin/mycelium",
        "bulk",
        "--realm",
        "work",
    ];
    Asked {
        through: Through::Ssh,
        words: words.map(str::to_owned).to_vec(),
        destination: "worker@wren.example".to_owned(),
    }
}

// The stream goes by the way the link went: whatever let the link's
// dial in lets this in, and nothing else is opened. Over SSH the
// words are the link's own with the ask said otherwise, which the
// far machine's pinned key reads and holds to this machine's name.
// A provider's program runs a plain login and proves no name, so it
// carries the end beside a holder and never the window's.
#[test]
fn a_stream_is_asked_by_the_links_own_way_and_a_window_only_over_one_a_key_proves() {
    let command = |program: &str, words: &[&str]| {
        Some((
            program.to_owned(),
            words.iter().map(|&word| word.to_owned()).collect(),
        ))
    };
    let back = ["--back", TOKEN];
    assert_eq!(
        asked_as(over_ssh(), "work", back, true),
        command(
            "ssh",
            &[
                "-o",
                "IdentityFile=/keys/skiff",
                "--",
                "worker@wren.example",
                "/run/current-system/sw/bin/mycelium",
                "--realm",
                "work",
                "attach",
                "--back",
                TOKEN,
            ]
        ),
        "the link's own words, but for the ask"
    );
    let program = Asked {
        through: Through::Program("/run/moorage-link".to_owned()),
        words: ["bulk", "--realm", "work", "wren-7"]
            .map(str::to_owned)
            .to_vec(),
        destination: "wren-7".to_owned(),
    };
    assert_eq!(
        asked_as(program.clone(), "work", back, true),
        None,
        "a provider's program carries a window's end"
    );
    assert_eq!(
        asked_as(program, "work", ["--piped", "ab12"], false),
        command(
            "/run/moorage-link",
            &[
                "run", "wren-7", "--", "mycelium", "--realm", "work", "attach", "--piped", "ab12"
            ]
        ),
        "and the end beside a holder as a command run at its place"
    );
    let short = Asked {
        words: vec!["bulk".to_owned()],
        ..over_ssh()
    };
    assert_eq!(asked_as(short, "work", back, true), None);
}

// A node's one thread stalls too long for a keystroke's pace, so it
// carries no byte of a stream: the two commands read each other
// through pipes of the system's. What one says the other reads, the
// stream ends as either does, and what the window's way said on its
// error output is the log's to say.
#[tokio::test]
async fn two_commands_started_together_read_each_other_and_end_together() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let heard = dir.path().join("heard");
    let sh = |script: String| ("sh".to_owned(), vec!["-c".to_owned(), script]);
    // The near end says a line, reads the far end's answer to it into
    // a file, and says a word on its error output; the far end
    // answers what it read and then waits on its input's end.
    let near = sh(format!(
        "echo typed; read answer; echo \"$answer\" > {}; echo 'the way said' >&2",
        heard.display()
    ));
    let far = sh("read line; echo \"echoed $line\"; cat > /dev/null".to_owned());

    let stream = piped_together(near, far).expect("both start");
    let said = tokio::time::timeout(Duration::from_secs(30), carried_out(stream))
        .await
        .expect("the far end goes once the near end has");

    assert_eq!(said, "the way said");
    let heard = fs::read_to_string(heard).expect("what the near end read");
    assert_eq!(heard, "echoed typed\n", "each read what the other said");
}
