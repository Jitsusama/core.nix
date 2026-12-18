//! The tests of the word a session's row says to have its window
//! joined back: a session held on a machine that dialled this one's
//! link is joined from here by nothing this machine dials, so its
//! words say `--joined-back`, ahead of the way they carry, and the
//! join asks this node first. No other row says it: not one of a
//! machine this node keeps a link to in its own process, nor one of
//! a session within a pi host, nor words that are no join of that
//! hold on that machine.

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, BufReader, DuplexStream};

use super::super::joined::asking_back;
use crate::link::carried::{Carries, to_link};
use crate::node::tests::holding_skiff;
use crate::node::{Processes, Shared};
use crate::record::Session;
use crate::store::memory::Memory;

/// The hold heron's holder keeps its session by.
const HOLD: &str = "5e55aa01";

/// A session on heron that says each word of `more` beside, as
/// heron's link carried it.
fn on_heron(more: &Value) -> Session {
    let mut session = json!({
        "id": "s-far", "address": "LANE01", "machine": "heron",
        "groups": [], "state": "idle", "at": "2026-12-18T09:00:00Z",
    });
    for (word, said) in more.as_object().into_iter().flatten() {
        session[word] = said.clone();
    }
    serde_json::from_value(session).expect("a session")
}

/// Has `skiff` reach heron by a link another process carries to it,
/// as the end of a link heron dialled does, and answers that end,
/// which holds the link for as long as it is kept.
async fn dialled_by_heron(skiff: &Shared<Memory>) -> DuplexStream {
    let (node_end, link_end) = tokio::io::duplex(4096);
    let (reading, writing) = tokio::io::split(node_end);
    let asks = skiff.asks.clone();
    tokio::spawn(async move {
        let taking = |_| Err("this node takes nothing handed".to_owned());
        let lines = BufReader::new(reading).lines();
        to_link(&asks, ("heron", Carries::of([])), lines, writing, taking).await;
    });
    let patience = std::time::Duration::from_secs(30);
    let reached = async {
        while !skiff.asks.reached().contains(&"heron".to_owned()) {
            tokio::task::yield_now().await;
        }
    };
    let reached = tokio::time::timeout(patience, reached).await;
    assert!(reached.is_ok(), "the node takes heron's link");
    link_end
}

/// `said`, a line of words, as the words it is made of.
fn words(said: &str) -> Vec<String> {
    said.split(' ').map(str::to_owned).collect()
}

// 0894EN's need: a window here on a session held on a
// machine that dialled this one's link reached nothing, since its
// row said SSH to that machine by its name and nothing here dials
// it. The machine that dialled joins a window back where the join
// asks its node to (`attach --on MACHINE ID --joined-back`), and
// only a row can say that word, so the row says it.
#[tokio::test]
async fn a_session_held_on_a_machine_that_dialled_the_link_says_the_word_that_joins_it_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let held = on_heron(&json!({ "held": HOLD }));
    assert_eq!(skiff.attach(&held), None, "no link reaches heron yet");

    let _link = dialled_by_heron(&skiff).await;
    let joined = skiff.attach(&held).expect("heron's link came");
    let way = joined.iter().position(|word| word == "--");
    let way = way.expect("the words carry a way after `--`");
    let asks = [
        "mycelium",
        "--realm",
        "work",
        "attach",
        "--on",
        "heron",
        HOLD,
        "--joined-back",
    ];
    assert_eq!(
        joined[..way],
        asks,
        "the join of heron's hold says the word, last of its own words"
    );
    assert_eq!(
        joined.get(way + 1).map(String::as_str),
        Some("ssh"),
        "and carries the way it did, which it joins by where none joins it back"
    );
    let hosted = json!({ "host": "work-attended", "conversation": "c0ffee01" });
    let hosted = skiff
        .attach(&on_heron(&hosted))
        .expect("joined by its host");
    assert!(
        !hosted.iter().any(|word| word == "--joined-back"),
        "a session within a pi host stands in no hold, so says no such word: {hosted:?}"
    );

    let _own = skiff.asks.taking_a_run("heron");
    assert_eq!(
        skiff.attach(&held),
        Some(words(&format!("mycelium --realm work attach {HOLD}"))),
        "a link this node keeps in its own process joins it by that link's words alone"
    );
}

// What bounds the word: it asks a node to have a machine dial back,
// which a machine this node dials itself answers in a sentence the
// window prints, so a row of one would say that sentence at every
// join. And it is a word of `attach --on` with a hold's id, so
// words that are no such join of that hold take none.
#[test]
fn the_word_is_said_only_in_a_join_of_that_hold_on_a_machine_this_node_dials_by_no_link() {
    let said = |joins: &str, dials| asking_back(words(joins), ("heron", HOLD), dials).join(" ");
    let way = format!("ssh -t -- heron mycelium --realm work attach {HOLD}");
    let served = format!("mycelium --realm work attach --on heron {HOLD} -- {way}");
    assert_eq!(
        said(&served, false),
        format!("mycelium --realm work attach --on heron {HOLD} --joined-back -- {way}"),
        "ahead of the `--`, so it is the join's own word and none of the way's"
    );
    assert_eq!(
        said(&served, true),
        served,
        "a machine this node keeps a link to in its own process dials it itself"
    );
    let unlike = [
        format!("mycelium --realm work attach {HOLD}"),
        format!("mycelium --realm work attach --on heron {HOLD}"),
        format!("mycelium --realm work attach --on osprey {HOLD} -- {way}"),
        format!("mycelium --realm work attach --on heron 5e55bbbb -- {way}"),
        format!("mycelium --realm work attach --on heron --host work-attended -- {way}"),
    ];
    for joins in unlike {
        assert_eq!(
            said(&joins, false),
            joins,
            "no join of heron's hold that carries a way, so it takes no word"
        );
    }
}
