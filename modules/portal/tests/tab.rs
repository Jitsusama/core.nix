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

/// How long an idle host may take to offer the cells its node holds:
/// the kit waits a second for a command's names and offers none past
/// it, which a loaded host can run out, so the portal is asked again.
const PATIENCE: Duration = Duration::from_secs(20);

/// What the portal answers asked about `words`, with only `named` in
/// its environment: each line a word, a tab and what it is. Tab is
/// pressed on a line half typed, so a word said anywhere else would be
/// drawn across it.
fn tabbed_in(named: &[(&str, &str)], words: &[&str]) -> String {
    let ran = Command::new(env!("CARGO_BIN_EXE_portal"))
        .args(["__complete", "--"])
        .args(words)
        .env_clear()
        .envs(named.iter().copied())
        .output()
        .expect("the portal runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "the portal failed asked about {words:?}: {said}"
    );
    assert_eq!(said, "", "asked about {words:?} it wrote past its answer");
    String::from_utf8(ran.stdout).expect("the portal writes UTF-8")
}

/// As `tabbed_in`, with nothing in its environment to name a node.
fn tabbed(words: &[&str]) -> String {
    tabbed_in(&[], words)
}

/// Holds the portal to offering `wanted` asked about `words`, by the
/// time an idle host has.
fn offers(named: &[(&str, &str)], words: &[&str], wanted: &str) {
    let started = Timed::start();
    loop {
        let offered = tabbed_in(named, words);
        if offered == wanted {
            return;
        }
        assert!(
            started.within(PATIENCE),
            "asked about {words:?} Tab offered {offered:?} and not {wanted:?}: it {}",
            started.said(PATIENCE)
        );
    }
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
    let cells = "MIRROR\tThe Mirror Builds\nGATE01\tGate on a Room\nKEYS02\tKeys for Rooms\n";
    // By address, the one that needs him first, and the stuck one
    // no sooner than the one that moves: neither has said a turn.
    offers(&[], &["--socket", socket, ""], cells);
    // The word being typed is zsh's to match, so it narrows nothing.
    offers(&[], &["--hold", "--socket", socket, "ga"], cells);
    // A flag every command shares is no word of the line's.
    offers(&[], &["-v", "--socket", socket, ""], cells);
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
    offers(&[], &["--socket", socket, ""], "OLDONE\tAn Old Room\n");
    // Tab reads the cells and goes: none of these asked the node to
    // watch a session, which only a finder left open has a use for.
    let (asked, _) = stand_in.watches();
    assert_eq!(asked, 0, "Tab asked the node to watch a session");
}

#[test]
fn of_the_cells_that_need_him_tab_offers_first_the_one_that_has_waited_longest() {
    let wants = |address: &str, since: &str| {
        json!({"key": format!("session:id-{address}"),
            "wants": {"kind": "question", "since": since, "said": "Which?"}})
    };
    let stand_in = start(
        json!([
            cell("GATE01", "π - Gate on a Room - core.nix", "needs-you"),
            cell("MIRROR", "π - The Mirror Builds - core.nix", "needs-you"),
            cell("KEYS02", "π - Keys for Rooms - core.nix", "needs-you"),
            cell("LANES1", "π - Lanes Are Woven - core.nix", "needs-you"),
            cell("OLDONE", "π - An Old Room - core.nix", "moving"),
        ]),
        json!([
            wants("GATE01", "2026-12-08T10:00:00Z"),
            wants("MIRROR", "2026-12-08T09:30:00.250Z"),
            wants("KEYS02", "2026-12-08T08:00:00Z"),
            // A session that says no time is offered after those that do.
            {"key": "session:id-LANES1", "wants": {"kind": "question"}},
        ]),
    );
    let socket = stand_in.socket.to_str().expect("a path in words");
    // By name the gate would be first and the mirror last.
    let cells = "KEYS02\tKeys for Rooms\nMIRROR\tThe Mirror Builds\nGATE01\tGate on a Room\n\
        LANES1\tLanes Are Woven\nOLDONE\tAn Old Room\n";
    offers(&[], &["--socket", socket, ""], cells);
}

#[test]
fn tab_offers_a_cell_that_only_shows_him_a_look_after_those_that_need_him() {
    // The gate has waited longest, and only for him to have seen a
    // file on its own machine: the key that goes to the next cell
    // that needs him passes it, so Tab's first offer isn't it.
    let look = json!({"title": "What changed", "kind": "file",
        "target": "/work/notes/changed.md"});
    let stand_in = start(
        json!([
            cell("GATE01", "π - Gate on a Room - core.nix", "needs-you"),
            cell("MIRROR", "π - The Mirror Builds - core.nix", "needs-you"),
        ]),
        json!([
            {"key": "session:id-GATE01", "here": false, "wants": {"kind": "look",
                "since": "2026-12-08T08:00:00Z", "said": "Look: What changed",
                "ask": {"look": look, "choices": [{"value": "seen"}], "raised": 1}}},
            {"key": "session:id-MIRROR", "here": false, "wants": {"kind": "question",
                "since": "2026-12-08T10:00:00Z", "said": "Which?"}},
        ]),
    );
    let socket = stand_in.socket.to_str().expect("a path in words");
    let cells = "MIRROR\tThe Mirror Builds\nGATE01\tGate on a Room\n";
    offers(&[], &["--socket", socket, ""], cells);
}

#[test]
fn a_line_that_names_no_node_is_offered_the_cells_of_its_environment_s() {
    let stand_in = start(
        json!([cell(
            "MIRROR",
            "π - The Mirror Builds - core.nix",
            "needs-you"
        )]),
        json!({}),
    );
    // A realm's socket is under the runtime folder, by the realm's name.
    let runtime = stand_in.socket.parent().expect("the socket's folder");
    let realms = runtime.join("mycelium");
    std::fs::create_dir(&realms).expect("a folder for the realm's socket");
    std::os::unix::fs::symlink(&stand_in.socket, realms.join("home.sock"))
        .expect("a link to the stand-in");
    let runtime = runtime.to_str().expect("a path in words");
    let named = [("XDG_RUNTIME_DIR", runtime), ("MYCELIUM_REALM", "home")];
    offers(&named, &[""], "MIRROR\tThe Mirror Builds\n");
    // A realm the line names is the one meant, and no node is there.
    assert_eq!(tabbed_in(&named, &["--realm", "work", ""]), "");
}

#[test]
fn tab_offers_no_cell_and_says_nothing_where_no_node_answers() {
    for words in [&["--socket", "/nowhere/node.sock", ""][..], &[""][..]] {
        assert_eq!(tabbed(words), "", "{words:?}");
    }
}
