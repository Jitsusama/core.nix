//! `mycelium sprout --rehearsal`, which says the session a sprout
//! starts is a rehearsal: said to the node's own socket and to a
//! worker socket alike, and only where its asker said it; and of a
//! node from before the word, asked once and nothing in its stead,
//! the command saying what would mend that and who is told, since
//! no call starts a rehearsal there.
//!
//! A harness never writes a socket, it runs this command, so what a
//! cell says of a lane it starts as a rehearsal reaches that lane's
//! start by this option or not at all. A start read without the
//! word begins a session whose asks reach the person, which is what
//! a rehearsal is started not to do, so a node that can't keep the
//! word is asked for no lane at all.

use std::path::Path;

use serde_json::{Value, json};

mod sprout;
mod sprout_before;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

/// The key a sprout says the word under, at either socket.
const WORD: &str = "rehearsal";

/// The option that says it.
const OPTION: &str = "--rehearsal";

/// What the command says where its node is from before a sprout
/// said its session is a rehearsal, whole: what that node would
/// start, what would mend it and whose that is, that no call starts
/// a rehearsal there until then, and who is told.
const BEFORE_REHEARSAL: &str = "the node here is older than --rehearsal, so nothing was \
                                started: it would start the lane as a session whose asks \
                                reach the person. What mends it is a build of mycelium here \
                                that keeps the word, this command's build or a later, which \
                                is for whoever keeps this machine to bring about. No call \
                                starts a rehearsal on this machine until then: a session that \
                                meets this tells its orchestrator, as a finding";

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said its session is
    /// a rehearsal.
    OwnBeforeRehearsal {
        words, folder, from, asker, on, needs, tolerates, cwd, model, typed, behind, quest,
        give, unattended, once, surface, typed_here, screen, quest_as, fence, persons_model,
        kind
    }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said its lane is a
    /// rehearsal.
    BelowBeforeRehearsal {
        words, folder, on, zone, once, model, needs, tolerates, from, asker, quest, give,
        quest_as, typed, behind, unattended, fence, persons_model, kind
    }
);

/// Where a sprout is asked: of the node's own socket, or of a worker
/// socket, as a session below a hold asks.
#[derive(Debug, Clone, Copy)]
enum At {
    /// The node's own socket, named to the command.
    Own,
    /// A worker socket, which the command is told of as a session
    /// below a hold is.
    Below,
}

/// What `mycelium sprout` with `named` came to, asked `at` a
/// stand-in that answers each of two asks with `answer`: whether it
/// ran well, what it said, and the one ask the stand-in was given.
fn sprouted_at(at: At, named: &[&str], answer: &dyn Fn(&Path) -> sprout::Answer) -> Sprouted {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("stand-in.sock");
    let asked = node_answering(&socket, vec![answer(&rows), answer(&rows)]);
    let own = socket.to_str().expect("a socket said in words");
    let (ran, said) = match at {
        At::Own => {
            let named = [&["--socket", own], named].concat();
            worker_sprouts(home.path(), &rows, None, &named)
        }
        At::Below => worker_sprouts(home.path(), &rows, Some(&socket), named),
    };
    Sprouted {
        ran,
        said,
        ask: the_one_ask(&asked),
    }
}

/// What a sprout came to ([`sprouted_at`]).
struct Sprouted {
    /// Whether the command ran well.
    ran: bool,
    /// What it said.
    said: String,
    /// The one ask its node was given.
    ask: Value,
}

/// How a node of this build answers a sprout that began, `at`
/// either socket.
fn began(at: At) -> impl Fn(&Path) -> sprout::Answer {
    move |rows: &Path| match at {
        At::Own => always(started_in(rows)),
        At::Below => always(sprouted()),
    }
}

/// How a node from before the word answers a sprout `at` either
/// socket: it reads one that leaves the word out, and refuses one
/// that holds it by the key's name.
fn before_the_word(at: At) -> impl Fn(&Path) -> sprout::Answer {
    move |rows: &Path| match at {
        At::Own => as_a_node_reading::<OwnBeforeRehearsal>(NOT_A_REQUEST, started_in(rows)),
        At::Below => as_a_node_reading::<BelowBeforeRehearsal>(NOT_AN_ASK, sprouted()),
    }
}

// The word goes with a sprout that says it and with no other: a node
// from before it refuses any sprout that holds the key, so one whose
// asker said nothing never holds it and starts on every node, as it
// did; and it goes beside the word that nobody attends the session,
// neither costing the other.
#[test]
fn a_sprout_says_it_is_a_rehearsal_to_either_socket_and_only_where_its_asker_said_so() {
    let nobody = "--unattended";
    for at in [At::Own, At::Below] {
        for (named, rehearsal, unattended) in [
            (&[OPTION][..], Some(json!(true)), None),
            (&[], None, None),
            (&[nobody, OPTION], Some(json!(true)), Some(json!(true))),
            (&[nobody], None, Some(json!(true))),
        ] {
            let sprouted = sprouted_at(at, named, &began(at));
            assert!(
                sprouted.ran,
                "it started, {at:?}, named {named:?}: {}",
                sprouted.said
            );
            let said = &sprouted.ask["Sprout"];
            assert_eq!(
                (said.get(WORD), said.get("unattended")),
                (rehearsal.as_ref(), unattended.as_ref()),
                "each word goes only where its asker said it, {at:?}, named {named:?}: {said}"
            );
        }
    }
}

// A sprout that says nothing of a rehearsal starts at a node from
// before the word, as it did. One that says it is refused whole by
// that node, so nothing began. The same ask without the word would
// start a session whose asks reach the person, so the command asks
// nothing more; and no call starts a rehearsal on that node, so it
// ends on who is told and names none.
#[test]
fn a_node_from_before_the_word_is_asked_once_and_the_command_says_what_would_mend_it() {
    for at in [At::Own, At::Below] {
        let unsaid = sprouted_at(at, &[], &before_the_word(at));
        assert!(
            unsaid.ran,
            "a sprout that leaves the word out starts there, {at:?}: {}",
            unsaid.said
        );
        for named in [&[OPTION][..], &["--unattended", OPTION]] {
            let sprouted = sprouted_at(at, named, &before_the_word(at));
            assert!(
                !sprouted.ran,
                "nothing started, {at:?}, named {named:?}: {}",
                sprouted.said
            );
            assert!(
                sprouted.said.trim_end().ends_with(BEFORE_REHEARSAL),
                "it ends on what would mend it and who is told, {at:?}, named {named:?}: {}",
                sprouted.said
            );
            assert_eq!(
                sprouted.ask["Sprout"][WORD],
                json!(true),
                "the one ask said the word, {at:?}, named {named:?}: {}",
                sprouted.ask
            );
        }
    }
}

// With `-o json` the command fails in the same words, as a socket
// answers a failure, so a harness that reads its answer reads why.
#[test]
fn a_node_from_before_the_word_is_said_as_a_failure_to_a_reader_of_json() {
    let (home, rows) = checkout_on_tern();
    let own = home.path().join("old.sock");
    let worker = home.path().join("old-worker.sock");
    let _asked = node_answering(&own, vec![before_the_word(At::Own)(&rows)]);
    let _asked_below = node_answering(&worker, vec![before_the_word(At::Below)(&rows)]);
    let own = own.to_str().expect("a socket said in words");
    for (below, named) in [
        (None, &["--socket", own, OPTION][..]),
        (Some(worker.as_path()), &[OPTION]),
    ] {
        assert_eq!(
            answered_as_json(home.path(), &rows, below, named),
            (false, json!({"Err": BEFORE_REHEARSAL})),
            "it fails as a socket answers a failure, below {below:?}"
        );
    }
}

// A node from before a sprout was its own to judge is asked for the
// start the command judged, as it was then, and reads a start that
// says the word as it reads any key it doesn't know: it would begin
// a session whose asks reach the person. So where its asker said the
// lane is a rehearsal, that node is asked no start, and the command
// says of it what it says of any node from before the word.
#[test]
fn a_node_from_before_sprouts_were_its_own_is_asked_no_start_for_a_rehearsal() {
    let no_sprouts = format!("{NOT_A_REQUEST}: unknown variant `Sprout`, expected `Start`");
    let older = |_: &Path| always(json!({"Err": no_sprouts}));

    let sprouted = sprouted_at(At::Own, &[OPTION], &older);

    assert!(!sprouted.ran, "nothing started: {}", sprouted.said);
    assert!(
        sprouted.said.trim_end().ends_with(BEFORE_REHEARSAL),
        "it ends on what would mend it and who is told: {}",
        sprouted.said
    );
    assert_eq!(
        sprouted.ask["Sprout"][WORD],
        json!(true),
        "the one ask was the sprout, which said the word: {}",
        sprouted.ask
    );
}

/// A refusal of a node's own, which has nothing to do with the word.
const NO_MACHINE: &str = "no machine is what it needs, so nothing was started";

// The command says its own words of a node from before the word only
// where that node's refusal names the key and the ask held it. Any
// other refusal of a sprout that said the word is the node's, said
// as the node said it; and so is one naming the key to an ask that
// left it out, which no node says and a stand-in does here.
#[test]
fn any_other_refusal_of_a_rehearsal_is_said_as_the_node_said_it() {
    for at in [At::Own, At::Below] {
        let opens = match at {
            At::Own => NOT_A_REQUEST,
            At::Below => NOT_AN_ASK,
        };
        let names_the_key = format!("{opens}: unknown field `{WORD}`, expected `words`");
        for (named, refusal) in [(&[OPTION][..], NO_MACHINE), (&[], names_the_key.as_str())] {
            let refuses = |_: &Path| always(json!({"Err": refusal}));
            let sprouted = sprouted_at(at, named, &refuses);
            assert!(
                !sprouted.ran,
                "nothing started, {at:?}, named {named:?}: {}",
                sprouted.said
            );
            assert!(
                sprouted.said.trim_end().ends_with(refusal),
                "it ends on the node's own refusal, {at:?}, named {named:?}: {}",
                sprouted.said
            );
            assert!(
                !sprouted.said.contains("older than --rehearsal"),
                "and says nothing of a node from before the word, {at:?}: {}",
                sprouted.said
            );
            assert_eq!(
                sprouted.ask["Sprout"].get(WORD).is_some(),
                !named.is_empty(),
                "its one ask held the word only where its asker said it, {at:?}: {}",
                sprouted.ask
            );
        }
    }
}
