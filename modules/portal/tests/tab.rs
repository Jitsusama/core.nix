//! The portal asked what Tab offers, as the terminal kit's script asks
//! it: `portal __complete -- WORDS`, the last word being the one typed.
//! Run as the binary against a node standing in, since the cells are
//! asked of a node over its socket and the line is read from the
//! process's own arguments, which only a process of its own has.

mod support;

use std::process::Command;
use std::time::Duration;

use serde_json::json;
use support::{cell, start};
use test_pace::Timed;

/// How long an idle host may take to say the cells it was just told
/// it holds, which the stand-in takes up on a thread of its own.
const PATIENCE: Duration = Duration::from_secs(20);

/// What the portal answers asked about `words`, with nothing in its
/// environment to name a node: each line a word, a tab and what it is.
fn tabbed(words: &[&str]) -> String {
    let ran = Command::new(env!("CARGO_BIN_EXE_portal"))
        .args(["__complete", "--"])
        .args(words)
        .env_clear()
        .output()
        .expect("the portal runs");
    assert!(
        ran.status.success(),
        "the portal failed asked about {words:?}: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8(ran.stdout).expect("the portal writes UTF-8")
}

#[test]
fn where_a_cell_is_named_tab_offers_each_cell_the_node_holds() {
    let stand_in = start(
        json!([
            cell("GATE01", "π - Gate on a Room - core.nix", "moving"),
            cell("MIRROR", "π - The Mirror Builds - core.nix", "needs-you"),
            cell("KEYS02", "π - Keys for Rooms - core.nix", "stuck"),
        ]),
        json!({}),
    );
    let socket = stand_in.socket.to_str().expect("a path in words");
    let cells = "MIRROR\tThe Mirror Builds\nKEYS02\tKeys for Rooms\nGATE01\tGate on a Room\n";
    assert_eq!(
        tabbed(&["--socket", socket, ""]),
        cells,
        "by address, the one that needs him first"
    );
    // The word being typed is zsh's to match, so it narrows nothing.
    assert_eq!(tabbed(&["--hold", "--socket", socket, "ga"]), cells);
    // A name is one address or words of Joel's own, so nothing follows
    // a word.
    assert_eq!(tabbed(&["--socket", socket, "gate", ""]), "");
    let options = tabbed(&["--socket", socket, "-"]);
    assert!(
        options.starts_with("--hold\t"),
        "its own options aren't offered first: {options}"
    );
    // Each Tab asks the node afresh, so a cell that came since the
    // last is offered and the ones that went aren't.
    let now = cell("OLDONE", "π - An Old Room - core.nix", "dormant");
    stand_in
        .say
        .send(json!({"holds": [now]}))
        .expect("the stand-in hears");
    let started = Timed::start();
    while tabbed(&["--socket", socket, ""]) != "OLDONE\tAn Old Room\n" {
        assert!(
            started.within(PATIENCE),
            "Tab went on offering the cells the node held before: it {}",
            started.said(PATIENCE)
        );
    }
}

#[test]
fn tab_offers_no_cell_and_says_nothing_where_no_node_answers() {
    for words in [&["--socket", "/nowhere/node.sock", ""][..], &[""][..]] {
        assert_eq!(tabbed(words), "", "{words:?}");
    }
}
