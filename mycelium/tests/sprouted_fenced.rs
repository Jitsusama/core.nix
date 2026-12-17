//! `mycelium sprout --fence strict`, which asks a node for a lane
//! declared strict whatever fence its asker's session runs in: said
//! to a worker socket and to the node's own as its asker said it and
//! only then; refused for any fence but the strict one, since the
//! word only tightens; and of a node from before the word, at either
//! socket, asked once and nothing in its stead, since the same ask
//! without the word could start a lane looser than the one asked
//! for. Only a cell's session says it, so the help asked at length
//! lists it and the short one leaves it out.
//!
//! A harness never writes a socket, it runs this command, so a
//! session that wants a lane stricter than itself reaches its node
//! by this option or not at all, and one that asks for it must never
//! be given a looser lane in its place.

use serde_json::json;

mod sprout;
mod sprout_before;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said the fence it
    /// asks for.
    OwnBeforeFence {
        words, folder, from, asker, on, cwd, needs, tolerates, model, typed, behind, quest,
        unattended, once, surface, screen
    }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said the fence it asks
    /// for.
    BelowBeforeFence {
        words, folder, on, zone, once, model, needs, tolerates, from, quest, typed, behind,
        unattended
    }
);

// The word goes on the ask to a worker socket as its asker said it,
// below its hold and with a machine beside named, where the node
// judges it; an ask whose asker said nothing holds no such key, so
// it starts on a node from before the word, as it did.
#[test]
fn a_sprout_says_the_strict_fence_it_asks_for_to_a_worker_socket_and_only_where_it_was_said() {
    let (home, rows) = checkout_on_tern();
    let beside: &[&str] = &["--on", "wren", "--in", "areas/rows"];
    for (n, where_named) in [&[], beside].into_iter().enumerate() {
        for (said_so, kept) in [(true, Some(json!("strict"))), (false, None)] {
            let socket = home.path().join(format!("at-{n}-{said_so}.sock"));
            let asked = node_answering(&socket, vec![always(sprouted())]);
            let word: &[&str] = if said_so { &["--fence=strict"] } else { &[] };
            let named = [word, where_named].concat();

            let (ran, said) = worker_sprouts(home.path(), &rows, Some(&socket), &named);

            assert!(ran, "it started, named {named:?}: {said}");
            let ask = the_one_ask(&asked);
            assert_eq!(
                ask["Sprout"].get("fence"),
                kept.as_ref(),
                "to a worker socket, named {named:?}, its asker saying so: {said_so}: {ask}"
            );
        }
    }
}

/// What the command says where the node whose own socket it asked
/// is from before a sprout said its fence there, whole: why nothing
/// began, and where the word is taken until a build there reads it.
const BEFORE_FENCE: &str = "the node here is from before --fence at its own socket, so nothing \
                            was started, since without the word a looser lane could start; \
                            ask from a worker's session, whose socket takes it, until a \
                            build of mycelium here reads it";

// A session fenced on the machine its person works at asks the
// node's own socket, so the word goes there too, on the ask of one
// that said it; one that said nothing sends no such key, and so
// starts on a node from before the word, as it did.
#[test]
fn a_sprout_says_the_strict_fence_it_asks_for_to_a_nodes_own_socket_and_only_where_it_was_said() {
    let (home, rows) = checkout_on_tern();
    for (word, kept) in [
        (&["--fence=strict"][..], Some(json!("strict"))),
        (&[], None),
    ] {
        let socket = home.path().join(format!("own-{}.sock", word.len()));
        let asked = node_answering(&socket, vec![always(started_in(&rows))]);
        let own = socket.to_str().expect("a socket said in words");
        let named = [&["--socket", own], word].concat();

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

        assert!(
            ran,
            "the node's own socket is asked and it starts, saying {word:?}: {said}"
        );
        let ask = the_one_ask(&asked);
        let sent = ask["Sprout"].get("fence");
        assert_eq!(sent, kept.as_ref(), "its asker saying {word:?}: {ask}");
    }
}

// A node from before the word refuses the whole ask at its own
// socket as a request it can't read: naming the key, or naming the
// sprout itself where it is from before a sprout was its own to
// judge. Either way nothing began, and the same ask without the
// word could start a lane looser than the one asked for, so the
// command asks nothing more, not the start it judged here either,
// and ends on where the word is taken.
#[test]
fn a_node_from_before_a_sprouts_fence_at_its_own_socket_is_asked_once_and_nothing_more() {
    let (home, rows) = checkout_on_tern();
    let reads_no_fence = || as_a_node_reading::<OwnBeforeFence>(NOT_A_REQUEST, started_in(&rows));
    let judges_no_sprout = || {
        let refusal = "not a request: unknown variant `Sprout`, expected `Start` or `Run`";
        always(json!({"Err": refusal}))
    };
    let nodes = [
        [reads_no_fence(), reads_no_fence()],
        [judges_no_sprout(), always(started_in(&rows))],
    ];
    for (n, answers) in nodes.into_iter().enumerate() {
        let socket = home.path().join(format!("own-before-{n}.sock"));
        let asked = node_answering(&socket, answers.into());
        let own = socket.to_str().expect("a socket said in words");
        let named = ["--socket", own, "--fence=strict"];

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

        assert!(!ran, "node {n} started nothing: {said}");
        assert!(
            said.trim_end().ends_with(BEFORE_FENCE),
            "of node {n} it ends on where the word is taken until then: {said}"
        );
        let ask = the_one_ask(&asked);
        let sent = &ask["Sprout"]["fence"];
        assert_eq!(
            *sent,
            json!("strict"),
            "node {n}'s one ask said the word: {ask}"
        );
    }
}

// The word only tightens: a fence other than the strict one could
// loosen a lane, so the command takes none, at either socket, and
// says the one it takes.
#[test]
fn a_fence_other_than_the_strict_one_is_refused_by_the_command_and_nothing_is_asked() {
    let (home, rows) = checkout_on_tern();
    for (n, other) in ["--fence=fence", "--fence=none", "--fence="]
        .iter()
        .enumerate()
    {
        let socket = home.path().join(format!("other-{n}.sock"));
        let asked = node_answering(&socket, vec![always(sprouted())]);

        let (ran, said) = worker_sprouts(home.path(), &rows, Some(&socket), &[other]);

        assert!(!ran, "{other} is refused, not started: {said}");
        assert!(
            said.contains("say --fence strict or leave the option out"),
            "{other} is answered the one fence a sprout asks for: {said}"
        );
        let asked = asked.lock().expect("the asks kept");
        assert!(asked.is_empty(), "{other} asks the node nothing: {asked:?}");
    }
}

// A node from before the word refuses the whole ask as one it can't
// read, naming the key, so nothing began. The same ask without the
// word could start a lane looser than the one asked for, so the
// command asks nothing more and passes that node's refusal on.
#[test]
fn a_worker_node_from_before_a_sprouts_fence_is_asked_once_and_nothing_in_its_stead() {
    let (home, rows) = checkout_on_tern();
    for (n, json) in [false, true].into_iter().enumerate() {
        let worker = home.path().join(format!("old-{n}.sock"));
        let before = || as_a_node_reading::<BelowBeforeFence>(NOT_AN_ASK, sprouted());
        let asked = node_answering(&worker, vec![before(), before()]);
        let named = ["--fence=strict"];

        let refused = if json {
            let (_, answer) = answered_as_json(home.path(), &rows, Some(&worker), &named);
            let why = answer["Err"].as_str().map(str::to_owned);
            why.unwrap_or_else(|| panic!("a failure as a socket answers one, not {answer}"))
        } else {
            let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &named);
            assert!(!ran, "nothing started: {said}");
            said
        };

        assert!(
            refused.contains("not an ask of the worker socket: unknown field `fence`"),
            "it passes on the node's refusal, which names the key: {refused}"
        );
        let ask = the_one_ask(&asked);
        assert_eq!(
            ask["Sprout"]["fence"],
            json!("strict"),
            "the one ask said the word: {ask}"
        );
    }
}

// Only a cell's session asks for a fence, so the help a person reads
// to start one leaves the option to the help asked at length.
#[test]
fn the_fence_is_listed_by_the_help_asked_at_length_and_left_out_of_the_short_one() {
    let help = |how: &str| {
        let ran = std::process::Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(["sprout", how])
            .env_remove("MYCELIUM_REALM")
            .env("NO_COLOR", "1")
            .stdin(std::process::Stdio::null())
            .output()
            .expect("mycelium runs");
        assert!(ran.status.success(), "sprout {how} ends well: {ran:?}");
        String::from_utf8_lossy(&ran.stdout).into_owned()
    };
    let lists = |help: &str| {
        help.lines()
            .any(|line| line.trim_start().starts_with("--fence <strict>"))
    };
    let (long, brief) = (help("--help"), help("-h"));

    assert!(lists(&long), "the help asked at length lists it: {long}");
    assert!(!lists(&brief), "the short help leaves it out: {brief}");
}
