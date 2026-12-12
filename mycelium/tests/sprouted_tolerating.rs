//! `mycelium sprout --tolerate KEY`, which says a taint of the machine
//! a sprout starts on that its work doesn't mind. A machine that takes
//! only work tolerating a key refuses the sprout that names it and
//! ends on this flag, so the command takes it: each key goes to the
//! node's own socket and to a worker socket alike, and only where its
//! asker said one. A node from before the word is asked once and
//! nothing in its stead, the command saying what would mend that and
//! who is told; one from before a sprout was its own to judge is asked
//! the start judged here, whose work tolerates the same keys.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

mod sprout;
mod sprout_before;

use sprout::{Answer, Kept, always, checkout_on_tern, node_answering, worker_sprouts};
use sprout_before::{
    NOT_A_REQUEST, NOT_AN_ASK, Read, a_sprout_read_before, answered_as_json, as_a_node_reading,
    sprouted, started_in, the_one_ask,
};

/// What the command says where its node is from before a sprout said
/// what it tolerates, whole: what would mend it and whose that is,
/// that no call sprouts such a lane until then, and who is told.
const BEFORE_TOLERATE: &str = "the node here is older than a sprout's --tolerate, so nothing \
                               was started: without the word it would weigh each machine as \
                               for work that tolerates nothing. What mends it is a build of \
                               mycelium here that reads the word, this command's build or a \
                               later, which is for whoever keeps this machine to bring about. \
                               No call sprouts a lane that tolerates a taint from this machine \
                               until then: a session that meets this tells its orchestrator, \
                               as a finding";

/// Two keys, as an asker says them to the command.
const TOLERATING: [&str; 4] = ["--tolerate", "stepping", "--tolerate", "on-battery"];

/// Those keys as a socket is told them.
fn both_keys() -> Value {
    json!(["stepping", "on-battery"])
}

a_sprout_read_before!(
    /// At a node's own socket, before a sprout said what it tolerates.
    OwnBeforeTolerate { words, folder, from, on, needs, cwd, model, typed, quest, unattended }
);
a_sprout_read_before!(
    /// At a worker socket, before a sprout said what it tolerates.
    BelowBeforeTolerate {
        words, folder, on, zone, once, model, needs, from, quest, typed, unattended
    }
);

/// The socket a sprout is asked of: the node's own; a worker's, for a
/// lane below the asking hold; or a worker's, for a lane on the
/// machine beside it.
#[derive(Clone, Copy, Debug)]
enum At {
    Own,
    Below,
    Beside,
}

impl At {
    /// What a node of now answers a sprout that began, asked of this
    /// socket from `rows`.
    fn began(self, rows: &Path) -> Value {
        match self {
            Self::Own => started_in(rows),
            Self::Below | Self::Beside => sprouted(),
        }
    }

    /// How a node from before the word answers at this socket: it
    /// refuses a sprout that says a key it doesn't know, in serde's
    /// own words.
    fn before_the_word(self, rows: &Path) -> Answer {
        match self {
            Self::Own => as_a_node_reading::<OwnBeforeTolerate>(NOT_A_REQUEST, started_in(rows)),
            Self::Below | Self::Beside => {
                as_a_node_reading::<BelowBeforeTolerate>(NOT_AN_ASK, sprouted())
            }
        }
    }
}

/// A node standing in at one socket, and the asks it kept.
struct Node {
    at: At,
    socket: PathBuf,
    asked: Kept<String>,
}

impl Node {
    /// One at a socket in `home` that `name` names, answering its asks
    /// in turn with `answers`.
    fn stands(home: &Path, (at, name): (At, &str), answers: Vec<Answer>) -> Self {
        let socket = home.join(format!("{name}-{at:?}.sock"));
        let asked = node_answering(&socket, answers);
        Self { at, socket, asked }
    }

    /// The worker socket the command is told, where this is one, and
    /// the words that name this socket and where the lane begins,
    /// before `flags`.
    fn named<'a>(&'a self, flags: &[&'a str]) -> (Option<&'a Path>, Vec<&'a str>) {
        let own = self.socket.to_str().expect("a socket said in words");
        match self.at {
            At::Own => (None, [&["--socket", own], flags].concat()),
            At::Below => (Some(&self.socket), flags.to_vec()),
            At::Beside => (
                Some(&self.socket),
                [&["--on", "wren", "--in", "areas/rows"], flags].concat(),
            ),
        }
    }

    /// Whether `mycelium sprout` with `flags`, asked of this node from
    /// `rows`, ran well, and what it said.
    fn sprouts(&self, home: &Path, rows: &Path, flags: &[&str]) -> (bool, String) {
        let (worker, named) = self.named(flags);
        worker_sprouts(home, rows, worker, &named)
    }

    /// Every ask this node kept, each read as JSON.
    fn asks(&self) -> Vec<Value> {
        let asked = self.asked.lock().expect("the asks kept");
        (asked.iter())
            .map(|ask| serde_json::from_str(ask).expect("an ask is JSON"))
            .collect()
    }
}

// The refusal of a machine that takes only work tolerating a key ends
// on the flag that says so, and the command that sprouts took no such
// flag: a sprout told to ask again with it could not. It takes it now,
// and says each key to the socket it asks, whichever that is. A sprout
// that says none holds no such key, so a node from before the word
// starts it as it did.
#[test]
fn a_sprout_says_each_key_it_tolerates_to_either_socket_and_only_where_its_asker_said_one() {
    let (home, rows) = checkout_on_tern();
    for (name, flags, kept) in [
        ("says", &TOLERATING[..], Some(both_keys())),
        ("says-none", &[][..], None),
    ] {
        for at in [At::Own, At::Below, At::Beside] {
            let node = Node::stands(home.path(), (at, name), vec![always(at.began(&rows))]);

            let (ran, said) = node.sprouts(home.path(), &rows, flags);

            assert!(ran, "it started at {at:?}, said {flags:?}: {said}");
            let ask = the_one_ask(&node.asked);
            assert_eq!(
                ask["Sprout"].get("tolerates"),
                kept.as_ref(),
                "the keys {at:?} was told, its asker having said {flags:?}: {ask}"
            );
        }
    }
}

// A node from before the word refuses the whole ask, so nothing began.
// The same ask without the keys asks another thing: the machine named
// refuses it again, or it goes to a machine that asks no toleration.
// So the command asks nothing more, and since no call sprouts such a
// lane from that node, it ends on who is told and names none.
#[test]
fn a_node_from_before_the_word_is_asked_once_and_the_command_says_what_would_mend_it() {
    let (home, rows) = checkout_on_tern();
    for at in [At::Own, At::Below, At::Beside] {
        let twice = || vec![at.before_the_word(&rows), at.before_the_word(&rows)];
        let node = Node::stands(home.path(), (at, "old"), twice());

        let (ran, said) = node.sprouts(home.path(), &rows, &TOLERATING);

        assert!(!ran, "nothing started at {at:?}: {said}");
        assert!(
            said.trim_end().ends_with(BEFORE_TOLERATE),
            "it ends on what would mend it and who is told, at {at:?}: {said}"
        );
        let ask = the_one_ask(&node.asked);
        assert_eq!(
            ask["Sprout"]["tolerates"],
            both_keys(),
            "the one ask said the keys, at {at:?}: {ask}"
        );

        let node = Node::stands(home.path(), (at, "old-json"), twice());
        let (worker, named) = node.named(&TOLERATING);

        let (ran, answer) = answered_as_json(home.path(), &rows, worker, &named);

        assert!(
            ran,
            "with -o json the answer is printed, at {at:?}: {answer}"
        );
        assert_eq!(
            answer,
            json!({"Err": BEFORE_TOLERATE}),
            "with -o json, as a socket answers a failure, at {at:?}"
        );
        assert_eq!(node.asks().len(), 1, "and asked once, at {at:?}");
    }
}

/// A node from before a sprout was a request of its own: it refuses
/// the sprout as serde refuses a request it has no name for, wrapped
/// as the node wraps any line it can't read, and answers the ask that
/// comes next `started`.
fn before_sprouts(started: Value) -> Vec<Answer> {
    // The requests of such a node, as far as matters here.
    #[derive(serde::Deserialize)]
    enum Old {
        Start {},
    }
    let unread: Answer = Box::new(|ask: &str| {
        let why = serde_json::from_str::<Old>(ask.trim_end())
            .err()
            .map(|error| error.to_string());
        json!({"Err": format!("{NOT_A_REQUEST}: {}", why.unwrap_or_default())})
    });
    vec![unread, always(started)]
}

// A node from before a sprout was its own to judge is asked for the
// start the command judged, as it was then. Every node reads what a
// start's work tolerates, so that start says the keys and such a node
// weighs the machine as its asker meant.
#[test]
fn a_node_from_before_sprouts_were_its_own_is_asked_a_start_whose_work_tolerates_the_same() {
    let (home, rows) = checkout_on_tern();
    let node = Node::stands(
        home.path(),
        (At::Own, "older"),
        before_sprouts(started_in(&rows)),
    );

    let (ran, said) = node.sprouts(home.path(), &rows, &TOLERATING);

    assert!(ran, "the start it was asked next began: {said}");
    let asks = node.asks();
    assert_eq!(asks.len(), 2, "a sprout, then a start: {asks:?}");
    assert_eq!(
        asks[0]["Sprout"]["tolerates"],
        both_keys(),
        "the sprout it refused said the keys: {asks:?}"
    );
    assert_eq!(
        asks[1]["Start"]["work"]["tolerates"],
        both_keys(),
        "the start asked in its stead tolerates the same: {asks:?}"
    );
}

/// What a node says of a machine that takes only work tolerating a
/// key, to a sprout that named it and said no such key.
const ASK_AGAIN: &str = "nowhere: wren takes only work that tolerates stepping, since not yet \
                         keyed and at main: ask again with --tolerate stepping";

// The command says its own words of a node from before the word only
// where that node's refusal names the key and the ask held it. Any
// other refusal is the node's, said as the node said it: the one that
// tells a sprout the flag, which the command now takes; and one naming
// the key to an ask that left it out, which no node says and a
// stand-in does here.
#[test]
fn any_other_refusal_is_said_as_the_node_said_it() {
    let (home, rows) = checkout_on_tern();
    let names_the_key = |at: At| {
        let opens = match at {
            At::Own => NOT_A_REQUEST,
            At::Below | At::Beside => NOT_AN_ASK,
        };
        format!("{opens}: unknown field `tolerates`, expected `words`")
    };
    for at in [At::Own, At::Below, At::Beside] {
        for (name, flags, refusal) in [
            (
                "tainted",
                &["--tolerate", "on-battery"][..],
                ASK_AGAIN.to_owned(),
            ),
            ("unsaid", &[][..], names_the_key(at)),
        ] {
            let refuses = vec![always(json!({"Err": refusal}))];
            let node = Node::stands(home.path(), (at, name), refuses);

            let (ran, said) = node.sprouts(home.path(), &rows, flags);

            assert!(!ran, "nothing started at {at:?}, said {flags:?}: {said}");
            assert!(
                said.contains(&format!("mycelium: {refusal}")),
                "it says the node's own refusal whole, at {at:?}, said {flags:?}: {said}"
            );
            assert!(
                !said.contains("older than"),
                "and says nothing of a node from before the word, at {at:?}: {said}"
            );
            assert_eq!(
                node.asks().len(),
                1,
                "asked once, at {at:?}, said {flags:?}"
            );
        }
    }
}
