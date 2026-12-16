//! `mycelium sprout --screen none`, which asks for a session with no
//! screen of pi's, since what asks draws it itself. Said to the
//! node's own socket alone, and only where its asker said it; from a
//! worker's session, and with any word but the one, refused by the
//! command before a socket is asked; and of a node from before the
//! word, asked once and nothing in its stead, the command ending on
//! what its asker can ask until then, since the same ask without the
//! word starts a session pi draws.

use serde_json::json;

mod sprout;
mod sprout_before;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

/// What the command says where its node is from before a sprout said
/// its session has no screen of pi's, whole: what would mend it and
/// whose that is, and what its asker can ask until then.
const BEFORE_SCREEN: &str = "the node here is older than --screen, so nothing was started: it \
                             would start a session pi draws where one it doesn't was asked \
                             for. What mends it is a build of mycelium here that reads the \
                             word, this command's build or a later, which is for whoever \
                             keeps this machine to bring about. Until then ask again without \
                             --screen, for a session pi draws";

/// What the command says of the word from a worker's session, whole.
const SCREEN_BELOW: &str = "--screen asks the node's own socket for a session with no screen \
                            of pi's, which the person alone asks for; a session that a \
                            worker's session starts is one pi draws, so nothing was started: \
                            ask again without it";

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said its session has
    /// no screen of pi's.
    OwnBeforeScreen {
        words, folder, from, asker, on, cwd, needs, tolerates, model, typed, behind, quest,
        unattended, once, surface
    }
);
a_sprout_read_before!(
    /// At a worker socket, which reads no word of a sprout's screen:
    /// one asked it would refuse it as an ask it can't read.
    BelowWithNoScreen {
        words, folder, on, zone, once, model, needs, tolerates, from, quest, typed, behind,
        unattended
    }
);

// The word goes with a sprout that says it and with no other: a node
// from before it refuses any sprout that holds the key, so one whose
// asker said nothing never holds it and starts on every node, as it
// did.
#[test]
fn a_sprout_asks_for_no_screen_of_pis_at_the_nodes_own_socket_only_where_its_asker_said_so() {
    let (home, rows) = checkout_on_tern();
    for (n, (word, kept)) in [
        (&["--screen", "none"][..], Some(json!("none"))),
        (&[], None),
    ]
    .into_iter()
    .enumerate()
    {
        let own = home.path().join(format!("now-{n}.sock"));
        let asked = node_answering(&own, vec![always(started_in(&rows))]);
        let own = own.to_str().expect("a socket said in words");
        let named = [&["--socket", own], word].concat();

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

        assert!(ran, "it started, its asker saying {word:?}: {said}");
        let ask = the_one_ask(&asked);
        assert_eq!(
            ask["Sprout"].get("screen"),
            kept.as_ref(),
            "to the node's own socket, its asker saying {word:?}: {ask}"
        );
    }
}

// A session that a worker's session starts is one pi draws: nothing
// draws a cell's lane but pi. So the command refuses the word there
// itself, below its hold and on a machine beside, and asks no socket.
#[test]
fn a_workers_session_asking_for_no_screen_of_pis_is_refused_before_its_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    for (n, where_named) in [&[][..], &["--on", "wren", "--in", "areas/rows"]]
        .into_iter()
        .enumerate()
    {
        let worker = home.path().join(format!("worker-{n}.sock"));
        let reads_none = as_a_node_reading::<BelowWithNoScreen>(NOT_AN_ASK, sprouted());
        let asked = node_answering(&worker, vec![reads_none]);
        let named = [where_named, &["--screen", "none"]].concat();

        let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &named);

        assert!(!ran, "nothing started, named {where_named:?}: {said}");
        assert!(
            said.trim_end().ends_with(SCREEN_BELOW),
            "it ends on the way, named {where_named:?}: {said}"
        );
        let asked = asked.lock().expect("the asks kept");
        assert!(
            asked.is_empty(),
            "and its socket was asked nothing: {asked:?}"
        );
    }
}

// The word takes one value, and a session pi draws is asked for by
// leaving it out: any other is refused by the command as the node
// refuses it, saying the one, and no socket is asked.
#[test]
fn any_word_but_none_for_a_sprouts_screen_is_refused_saying_the_one_and_asks_no_socket() {
    let (home, rows) = checkout_on_tern();
    for (n, other) in ["pi", "None", ""].into_iter().enumerate() {
        let own = home.path().join(format!("other-{n}.sock"));
        let asked = node_answering(&own, vec![always(started_in(&rows))]);
        let own = own.to_str().expect("a socket said in words");

        let named = ["--socket", own, "--screen", other];
        let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);

        assert!(!ran, "nothing started for {other:?}: {said}");
        assert!(
            said.contains(
                "`screen` takes the one value \"none\", for a session with no screen of pi's, \
                 and this is another string: say \"none\", or leave it out for a session pi \
                 draws"
            ),
            "it says the one value the word takes, for {other:?}: {said}"
        );
        let asked = asked.lock().expect("the asks kept");
        assert!(asked.is_empty(), "and no socket was asked: {asked:?}");
    }
}

// A node from before the word refuses the whole ask, so nothing
// began. The same ask without the word would start a session pi
// draws, which what asked for this one shows nothing of, so the
// command asks nothing more and ends on what its asker can ask.
#[test]
fn a_node_from_before_a_sprouts_screen_is_asked_once_and_the_command_ends_on_what_to_ask() {
    let (home, rows) = checkout_on_tern();
    for (n, json) in [false, true].into_iter().enumerate() {
        let own = home.path().join(format!("old-{n}.sock"));
        let before = || as_a_node_reading::<OwnBeforeScreen>(NOT_A_REQUEST, started_in(&rows));
        let asked = node_answering(&own, vec![before(), before()]);
        let own = own.to_str().expect("a socket said in words");
        let named = ["--socket", own, "--screen", "none"];
        if json {
            let (ran, answer) = answered_as_json(home.path(), &rows, None, &named);
            assert_eq!(
                (ran, answer),
                (true, json!({"Err": BEFORE_SCREEN})),
                "with -o json, as a socket answers a failure"
            );
        } else {
            let (ran, said) = worker_sprouts(home.path(), &rows, None, &named);
            assert!(!ran, "nothing started: {said}");
            assert!(
                said.trim_end().ends_with(BEFORE_SCREEN),
                "it ends on what would mend it and what to ask until then: {said}"
            );
        }
        let ask = the_one_ask(&asked);
        assert_eq!(
            ask["Sprout"]["screen"],
            json!("none"),
            "the one ask said the word: {ask}"
        );
    }
}
