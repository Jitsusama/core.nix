//! `mycelium sprout --persons-model`, which says the models the
//! person named to the cell's session that asks: said to the node's
//! own socket and to a worker socket alike, under the one key both
//! read, and only where it is named; a list of any other shape
//! refused by the command before either is asked; and a node from
//! before the word asked once more without it, the command saying
//! so.
//!
//! A harness runs this command and writes no socket, so what the
//! person named to a session reaches the session that one starts by
//! this option or not at all.

/// A sprout asked of either socket, and what its node was asked.
#[path = "sprout/either.rs"]
mod either;
mod sprout;

use either::{as_a_node_before, asks_of, begun, sprouts};
use sprout::{always, checkout_on_tern, node_answering};

/// The key either socket reads the models under.
const KEY: &str = mycelium::wire::PersonsModel::KEY;

/// Two models the person named, as the option takes them.
const NAMED: &str = r#"[{"model":"opus","at":1795000000000},{"model":"fable","at":1795000000500}]"#;

/// What the command says where its node is from before a sprout
/// said which models the person named, whole.
const WITHOUT_THEM: &str = "mycelium sprout: the node here is from before a sprout said which \
                            models the person named, so it is asked once more without it: its \
                            session is told of none";

/// What the command refuses a list of any other shape in.
const REFUSED: &str = "`persons_model` on a sprout takes a list of one to eight {\"model\": a \
                       model's name in small letters, \"at\": when the person typed it, in \
                       milliseconds}, so nothing was started: say it so, or leave it out";

// The models go to whichever socket the command asks, under the one
// key both read and as the option said them, and a sprout that names
// none says no such key: a node from before the key refuses an ask
// that holds it.
#[test]
fn the_command_says_the_models_the_person_named_to_either_socket_and_only_where_named() {
    let (home, rows) = checkout_on_tern();
    let said: serde_json::Value = serde_json::from_str(NAMED).expect("the models are JSON");
    for below in [false, true] {
        let socket = home.path().join(format!("named-{below}.sock"));
        let begins = || always(begun(&rows, below));
        let asked = node_answering(&socket, vec![begins(), begins()]);
        let named = ["--persons-model", NAMED];
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &named);
        assert!(ran, "it started, naming the models, below {below}: {told}");
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &[]);
        assert!(ran, "it started, naming none, below {below}: {told}");

        let asks = asks_of(&asked);
        let [named, unnamed] = asks.as_slice() else {
            panic!("two asks, below {below}: {asks:?}");
        };
        assert_eq!(
            named["Sprout"].get(KEY),
            Some(&said),
            "the models are said under their key, below {below}: {named}"
        );
        assert_eq!(
            unnamed["Sprout"].get(KEY),
            None,
            "a sprout naming no model says no such key, below {below}: {unnamed}"
        );
    }
}

// A node from before the key refuses the whole ask, naming it, so
// nothing began. The session is worth starting all the same, on its
// usual model, so that node is asked once more without the key and
// the command says so, once, for the session that asked to read.
#[test]
fn a_node_from_before_the_models_were_said_is_asked_once_more_without_them_at_either_socket() {
    let (home, rows) = checkout_on_tern();
    let said: serde_json::Value = serde_json::from_str(NAMED).expect("the models are JSON");
    for below in [false, true] {
        let socket = home.path().join(format!("before-{below}.sock"));
        let before = || as_a_node_before(&rows, below, KEY);
        let asked = node_answering(&socket, vec![before(), before()]);
        let named = ["--persons-model", NAMED];
        let (ran, told) = sprouts(home.path(), &rows, &socket, below, &named);

        assert!(ran, "its second ask started, below {below}: {told}");
        let times = told.lines().filter(|one| *one == WITHOUT_THEM).count();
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
            (Some(said.clone()), second),
            "the second leaves the models alone out, below {below}"
        );
    }
}

// A list read in part would hand a session fewer models than the
// person named with nothing said, so one of any other shape is
// refused by the command as the node refuses it, saying the shape,
// and no socket is asked.
#[test]
fn models_of_any_other_shape_are_refused_saying_the_shape_before_either_socket_is_asked() {
    let (home, rows) = checkout_on_tern();
    let nine = format!("[{}]", [r#"{"model":"opus","at":1}"#; 9].join(","));
    for below in [false, true] {
        for (n, other) in [
            "[]",
            nine.as_str(),
            r#"[{"model":"Opus","at":1}]"#,
            r#"[{"model":"opus","at":-1}]"#,
            r#"[{"model":"opus","at":1,"by":"the person"}]"#,
            r#"{"model":"opus","at":1}"#,
            "opus",
        ]
        .into_iter()
        .enumerate()
        {
            let socket = home.path().join(format!("other-{below}-{n}.sock"));
            let asked = node_answering(&socket, vec![always(begun(&rows, below))]);
            let named = ["--persons-model", other];
            let (ran, told) = sprouts(home.path(), &rows, &socket, below, &named);

            assert!(!ran, "nothing started for {other:?}, below {below}: {told}");
            assert!(
                told.contains(REFUSED),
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
