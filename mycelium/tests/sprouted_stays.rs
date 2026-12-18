//! `mycelium sprout --stays`, which says why the session the sprout
//! starts stays on the machine it starts on: said to the node's own
//! socket and to a worker socket alike, under the one key both read,
//! as one line, and only where it is said; a why of any other shape
//! refused by the command before either is asked; and a node from
//! before the word asked nothing in its stead, the command saying
//! so.
//!
//! A harness runs this command and writes no socket, so why a
//! session stays reaches the session it starts by this option or not
//! at all. And a session started without the word is carried off its
//! machine as any other is, so a node that can't read the word
//! starts nothing rather than a session that would go.

use serde_json::json;

/// A sprout asked of either socket, and what its node was asked.
#[path = "sprout/either.rs"]
mod either;
mod sprout;

use either::{as_a_node_before, asks_of, begun, sprouts};
use sprout::{always, checkout_on_tern, node_answering};

/// The key either socket reads the why under.
const KEY: &str = "stays";

/// What the command says where its node is from before a sprout
/// said why its session stays, after the command's name.
const BEFORE: &str = "this machine's node is from before --stays, so nothing was started, \
                      since without the word its session would be carried as any other. Ask \
                      again with --stays once that node is newer, or without it for such a \
                      session";

// The why goes to whichever socket the command asks, under the one
// key both read, joined to the option by `=` as a harness writes it
// or after it as a person types it, and as one line however it was
// spaced. A sprout that says none says no such key: a node from
// before the key refuses an ask that holds it.
#[test]
fn the_command_says_why_its_session_stays_to_either_socket_and_only_where_said() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("said-{below}.sock"));
        let begins = || always(begun(&rows, below));
        let asked = node_answering(&socket, vec![begins(), begins(), begins()]);
        let joined = ["--stays=it drives the browser on this desk"];
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &joined);
        assert!(ran, "it started, its why joined, below {below}: {told}");
        let apart = ["--stays", " its work is\nthis machine's  kernel "];
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &apart);
        assert!(ran, "it started, its why apart, below {below}: {told}");
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &[]);
        assert!(ran, "it started, saying none, below {below}: {told}");

        let asks = asks_of(&asked);
        let [joined, apart, unsaid] = asks.as_slice() else {
            panic!("three asks, below {below}: {asks:?}");
        };
        assert_eq!(
            (joined["Sprout"].get(KEY), apart["Sprout"].get(KEY)),
            (
                Some(&json!("it drives the browser on this desk")),
                Some(&json!("its work is this machine's kernel"))
            ),
            "the why is said under its key, as one line, below {below}: {joined} {apart}"
        );
        assert_eq!(
            unsaid["Sprout"].get(KEY),
            None,
            "a sprout saying none says no such key, below {below}: {unsaid}"
        );
    }
}

// A node from before the key refuses the whole ask, naming it, so
// nothing began. The same ask without the word would start a
// session that is carried off its machine as any other is, which
// is what the word was said to prevent: the command asks nothing
// in its stead, and says why and what its asker can do, ending on
// what it can do now.
#[test]
fn a_node_from_before_the_why_is_asked_nothing_in_its_stead_at_either_socket() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("before-{below}.sock"));
        let before = || as_a_node_before(&rows, below, KEY);
        let asked = node_answering(&socket, vec![before(), before()]);
        let why = ["--stays=it drives the browser on this desk"];
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &why);

        assert!(!ran, "nothing started, below {below}: {told}");
        assert!(
            told.contains(BEFORE),
            "it says the node is from before the word and what to do, below {below}: {told}"
        );
        assert!(
            BEFORE.chars().count() < 240,
            "in a refusal under 240 characters: {BEFORE}"
        );
        let asks = asks_of(&asked);
        let [only] = asks.as_slice() else {
            panic!("asked once and no more, below {below}: {asks:?}");
        };
        assert_eq!(
            only["Sprout"].get(KEY),
            Some(&json!("it drives the browser on this desk")),
            "and that one ask said the why, below {below}: {only}"
        );
    }
}

// A session is held where it starts by the word, so a why of any
// other shape is refused by the command as the node refuses it,
// saying the shape and what is wrong with the one said, and no
// socket is asked.
#[test]
fn a_why_of_any_other_shape_is_refused_saying_the_shape_before_either_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    let long = "a".repeat(241);
    for below in [false, true] {
        for (n, (other, shown)) in [
            ("", "empty"),
            ("  \t ", "empty"),
            (long.as_str(), "241 characters long"),
            ("2026", "without a letter in it"),
            ("its desk\u{1b}[2J", "with a control character in it"),
        ]
        .into_iter()
        .enumerate()
        {
            let socket = home.path().join(format!("other-{below}-{n}.sock"));
            let asked = node_answering(&socket, vec![always(begun(&rows, below))]);
            let said = format!("--stays={other}");
            let (ran, told) = sprouts(home.path(), &rows, &socket, below, &[said.as_str()]);

            assert!(!ran, "nothing started for {other:?}, below {below}: {told}");
            let refused = format!(
                "a sprout's `stays` is one line of 1 to 240 characters saying why its session \
                 stays where it starts, and this one is {shown}: say why in a sentence, or \
                 leave the word out"
            );
            assert!(
                told.contains(&refused),
                "it says the shape the option takes, for {other:?}, below {below}: {told}"
            );
            let asks = asks_of(&asked);
            assert!(
                asks.is_empty(),
                "no socket is asked for {other:?}, below {below}: {asks:?}"
            );
        }
    }
}
