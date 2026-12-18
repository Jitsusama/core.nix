//! `mycelium sprout --kind`, which says the kind of work the sprout
//! hands over: said to the node's own socket and to a worker socket
//! alike, under the one key both read, and only where it is said; a
//! word of any other shape refused by the command before either is
//! asked; and a node from before the word asked once more without
//! it, the command saying so.
//!
//! A harness runs this command and writes no socket, so the kind of
//! work a cell hands over reaches the session it starts by this
//! option or not at all, and a start is never lost to a node that
//! doesn't know the word.

use serde_json::json;

/// A sprout asked of either socket, and what its node was asked.
#[path = "sprout/either.rs"]
mod either;
mod sprout;

use either::{as_a_node_before, asks_of, begun, sprouts};
use sprout::{always, checkout_on_tern, node_answering};

/// The key either socket reads the kind under.
const KEY: &str = "kind";

/// What the command says where its node is from before a sprout
/// said the kind of work it hands over, whole.
const WITHOUT_IT: &str = "mycelium sprout: the node here is from before a sprout said its \
                          kind of work, so it is asked once more without it: its session is \
                          handed none";

// The kind goes to whichever socket the command asks, under the one
// key both read and as the option said it, joined to the option by
// `=` as a harness writes it or after it as a person types it. A
// sprout that says none says no such key: a node from before the
// key refuses an ask that holds it.
#[test]
fn the_command_says_the_kind_of_work_to_either_socket_and_only_where_said() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("said-{below}.sock"));
        let begins = || always(begun(&rows, below));
        let asked = node_answering(&socket, vec![begins(), begins(), begins()]);
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &["--kind=build"]);
        assert!(ran, "it started, its kind joined, below {below}: {told}");
        let apart = ["--kind", "study"];
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &apart);
        assert!(ran, "it started, its kind apart, below {below}: {told}");
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &[]);
        assert!(ran, "it started, saying none, below {below}: {told}");

        let asks = asks_of(&asked);
        let [joined, apart, unsaid] = asks.as_slice() else {
            panic!("three asks, below {below}: {asks:?}");
        };
        assert_eq!(
            (joined["Sprout"].get(KEY), apart["Sprout"].get(KEY)),
            (Some(&json!("build")), Some(&json!("study"))),
            "the kind is said under its key, below {below}: {joined} {apart}"
        );
        assert_eq!(
            (joined["Sprout"].get("model"), unsaid["Sprout"].get(KEY)),
            (None, None),
            "never as a model, and a sprout saying none says no such key, below {below}: \
             {joined} {unsaid}"
        );
    }
}

// A node from before the key refuses the whole ask, naming it, so
// nothing began. The session is worth starting all the same, on the
// model its machine chooses for any, so that node is asked once
// more without the key and the command says so, once, in a line
// whose opening a harness reads to tell its caller the kind went
// unsaid.
#[test]
fn a_node_from_before_the_kind_is_asked_once_more_without_it_at_either_socket() {
    let (home, rows) = checkout_on_tern();
    for below in [false, true] {
        let socket = home.path().join(format!("before-{below}.sock"));
        let before = || as_a_node_before(&rows, below, KEY);
        let asked = node_answering(&socket, vec![before(), before()]);
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &["--kind=build"]);

        assert!(ran, "its second ask started, below {below}: {told}");
        let times = told.lines().filter(|one| *one == WITHOUT_IT).count();
        assert_eq!(times, 1, "said once, below {below}: {told}");
        let asks = asks_of(&asked);
        let [first, second] = asks.as_slice() else {
            panic!("asked, and once more, below {below}: {asks:?}");
        };
        let mut without = first.clone();
        let sprout = without["Sprout"].as_object_mut();
        let dropped = sprout.and_then(|sprout| sprout.remove(KEY));
        assert_eq!(
            (dropped, &without),
            (Some(json!("build")), second),
            "the second leaves the kind alone out, below {below}"
        );
    }
}

// The word goes into a seed a harness reads a table's row by, so a
// kind of any other shape is refused by the command as the node
// refuses it, saying the shape and the word back, and no socket is
// asked.
#[test]
fn a_kind_of_any_other_shape_is_refused_saying_the_shape_before_either_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    let long = "a".repeat(33);
    for below in [false, true] {
        for (n, other) in ["", "Build", "2nd", "build it", "bu_ild", long.as_str()]
            .into_iter()
            .enumerate()
        {
            let socket = home.path().join(format!("other-{below}-{n}.sock"));
            let asked = node_answering(&socket, vec![always(begun(&rows, below))]);
            let said = format!("--kind={other}");
            let (ran, told) = sprouts(home.path(), &rows, &socket, below, &[said.as_str()]);

            assert!(!ran, "nothing started for {other:?}, below {below}: {told}");
            let refused = format!(
                "a sprout's kind is 1 to 32 of a-z, 0-9 and -, a letter first, which {other:?} \
                 isn't; say one that is"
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
