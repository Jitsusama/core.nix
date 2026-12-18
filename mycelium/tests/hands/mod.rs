//! A machine none made, as one that lends others is, asked by a pinned
//! key to open a session on another: a key a hand pinned is opened one
//! its node joins by a provider's program and none it joins over SSH,
//! and a way's key or a copy keeper's is opened none.

use super::*;

/// What heron's node says joins two holds on tern, a machine it lends:
/// the first by its provider's program, wrapped to join again, and the
/// second over SSH.
const ON_HERON: &str = concat!(
    r#"{"id":"02f9","address":"FAR001","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55aaaa","attach":["mycelium","--realm","work","attach","--on","tern","#,
    r#""5e55aaaa","--","lends","run","sandbox-1","--","mycelium","--realm","work","#,
    r#""attach","5e55aaaa"],"at":"2026-12-06T21:00:00Z"},"#,
    r#"{"id":"03a1","address":"FAR002","machine":"tern","groups":[],"state":"busy","#,
    r#""held":"5e55bbbb","attach":["mycelium","--realm","work","attach","--on","tern","#,
    r#""5e55bbbb","--","ssh","-t","--","worker@192.0.2.9","mycelium","--realm","work","#,
    r#""attach","5e55bbbb"],"at":"2026-12-06T21:00:00Z"}"#,
);

/// Heron's node, which keeps no record of a machine that made it.
const HERON: Node = Node {
    here: "heron",
    sessions: ON_HERON,
    shares: true,
    unsaid: None,
};

const FOR_A_HAND: &str = "this machine opens a session on another for a key a hand pinned only \
                          where a provider's program reaches that machine";

/// Heron's node under `dir`, and where its provider's program, which
/// ends 7, keeps the words of each run.
fn lending(dir: &Path) -> (PathBuf, Asked, PathBuf) {
    let (socket, asked) = stood(dir, HERON);
    let runs = dir.join("lends-runs");
    let lends = format!("printf '%s\\n' \"$*\" >> '{}'\nexit 7\n", runs.display());
    program(dir, "lends", &lends);
    (socket, asked, runs)
}

#[test]
fn a_machine_none_made_becomes_for_a_hands_key_the_words_its_providers_program_joins_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _, runs) = lending(dir.path());

    let (ran, said) = asking(dir.path(), &socket, "kestrel", TERNS);

    assert_eq!(ran.status.code(), Some(7), "it became them: {said}");
    assert_eq!(
        fs::read_to_string(&runs).unwrap_or_default(),
        "run sandbox-1 -- mycelium --realm work attach 5e55aaaa\n",
        "its node's own words past the wrap that joins again, and no word of the asker's"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "SSH is run for none");
    assert_eq!(refused(dir.path()), [], "and nothing is kept as refused");
}

#[test]
fn a_machine_none_made_opens_for_a_hands_key_no_session_joined_over_ssh_and_keeps_that() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _, runs) = lending(dir.path());

    for id in ["5e55bbbb", "00000000"] {
        let hold = format!("mycelium --realm work attach --on tern {id}");
        let (ran, said) = asking(dir.path(), &socket, "kestrel", &hold);
        assert_eq!(
            ran.status.code(),
            Some(1),
            "{id} is opened by nothing: {said}"
        );
        assert_eq!(
            said,
            format!(
                "mycelium: {FOR_A_HAND}, and none joins {id} on tern: look with `mycelium \
                 sessions`\n"
            ),
            "{id}: the same whether it is joined over SSH or held nowhere"
        );
    }

    assert_eq!(ssh_runs(dir.path()), [""; 0], "SSH is run for none");
    assert!(!runs.exists(), "and neither is its provider's program");
    let why = format!("{FOR_A_HAND}; kestrel asked for one on tern, which is joined over SSH");
    assert_eq!(
        refused(dir.path()),
        [("kestrel".to_owned(), why)],
        "the one joined over SSH is kept for the machine's own person, and no other"
    );
}

// One name's key, by what its line says: a way's key is the word of
// whichever machine passed the way on, and a copy keeper is a machine
// lent to keep copies, so neither is a hand's word of a machine.
#[test]
fn a_machine_none_made_opens_for_a_name_by_a_hands_line_and_by_no_ways_or_copy_keepers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked, runs) = lending(dir.path());

    for copies in [false, true] {
        let mut machine = mycelium(dir.path(), &socket);
        machine.args(["ssh", "--from", "kestrel"]);
        if copies {
            machine.arg("--keeps-copies");
        } else {
            machine.env("MYCELIUM_FROM_A_WAY", "osprey");
        }
        let (ran, said) = served(&mut machine, TERNS);
        assert_eq!(ran.status.code(), Some(1), "copies {copies}: {said}");
        assert_eq!(
            said,
            unread_as_maker("kestrel"),
            "copies {copies}: told what any key not the maker's is"
        );
    }
    assert!(
        asked_only_what_it_keeps(&asked),
        "no session is read for either: {asked:?}"
    );
    assert!(!runs.exists(), "and nothing is run for either");

    let (ran, said) = asking(dir.path(), &socket, "kestrel", TERNS);
    assert_eq!(
        ran.status.code(),
        Some(7),
        "the same name by a line that says neither is opened it: {said}"
    );
}
