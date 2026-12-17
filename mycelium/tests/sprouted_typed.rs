//! `mycelium sprout --typed` asked of a node's own socket, as a
//! session asks where it runs as its node's own account: what its
//! asker says the person typed goes with the sprout, what couldn't
//! be so is left out and said, and a node from before the word is
//! asked once more without it.
//!
//! The person, 11 December 2026: seats a cell started for a review
//! he typed for were held from posting it. A sprout from a worker's
//! session said what he typed from that day; one asked at a node's
//! own socket, as every session on his own machine asks, said
//! «--typed is left out», so a lane started there was told nothing.

use std::path::Path;

mod sprout;

use sprout::{Answer, always, checkout_on_tern, node_answering, worker_sprouts};

/// What a cell says the person typed, as `--typed` takes it.
fn typed_said() -> serde_json::Value {
    serde_json::json!({"line": "7e".repeat(32), "at": 1_796_999_880_000_i64,
                       "changes": ["harbour#12"]})
}

/// What a node answers a sprout that started, in `folder`.
fn started_in(folder: &Path) -> serde_json::Value {
    serde_json::json!({"Ok": {"Started": {
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
    }}})
}

/// What a node from before a sprout at its own socket said what was
/// typed answers the line it was asked, made as such a node makes
/// it: serde's own refusal of a key its sprout doesn't know, wrapped
/// as the node wraps any line it can't read, so new wording from
/// serde reaches the command here as it would there. A sprout that
/// says nothing typed it starts in `folder`.
fn as_a_node_before_typed(folder: &Path) -> Answer {
    // A sprout as that node read one: any other key refuses the ask.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Sprout {
        words: Vec<String>,
        folder: Option<std::path::PathBuf>,
        from: Option<String>,
        on: Option<String>,
        #[serde(default)]
        needs: Vec<serde_json::Value>,
        cwd: Option<std::path::PathBuf>,
        model: Option<String>,
        surface: Option<String>,
    }
    #[derive(serde::Deserialize)]
    enum Old {
        Sprout(Sprout),
    }
    let started = started_in(folder);
    Box::new(
        move |ask: &str| match serde_json::from_str::<Old>(ask.trim_end()) {
            Ok(Old::Sprout(read)) => {
                // Read whole, as that node read it, and started.
                let Sprout {
                    words,
                    folder,
                    from,
                    on,
                    needs,
                    cwd,
                    model,
                    surface,
                } = read;
                drop((words, folder, from, on, needs, cwd, model, surface));
                started
            }
            Err(error) => serde_json::json!({"Err": format!("not a request: {error}")}),
        },
    )
}

/// The words that name `socket` as the node's own and say `typed`.
fn saying<'a>(socket: &'a Path, typed: &'a str) -> [&'a str; 4] {
    let socket = socket.to_str().expect("a socket said in words");
    ["--socket", socket, "--typed", typed]
}

/// The lines of `said` that say `--typed` was left out.
fn left_out(said: &str) -> Vec<&str> {
    said.lines()
        .filter(|line| line.starts_with("mycelium sprout: --typed is left out"))
        .collect()
}

#[test]
fn a_sprout_at_a_nodes_own_socket_says_what_its_asker_says_was_typed() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![always(started_in(&rows))]);
    let typed = typed_said();

    let (ran, said) = worker_sprouts(
        home.path(),
        &rows,
        None,
        &saying(&socket, &typed.to_string()),
    );

    assert!(ran, "it started: {said}");
    assert_eq!(left_out(&said), Vec::<&str>::new(), "{said}");
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(asked.len(), 1, "one ask");
    let ask: serde_json::Value = serde_json::from_str(&asked[0]).expect("an ask is JSON");
    assert_eq!(ask["Sprout"]["typed"], typed, "{ask}");
    assert_eq!(
        ask["Sprout"]["words"],
        serde_json::json!(["make", "tea"]),
        "it is none of its words"
    );
}

// What is no JSON, and what is JSON and none a harness says, is left
// out where its asker reads it, and the lane is asked all the same:
// a start is what was asked.
#[test]
fn a_sprout_at_a_nodes_own_socket_leaves_out_what_could_not_be_typed_and_says_so() {
    let (home, rows) = checkout_on_tern();
    let nine: Vec<String> = (0..9).map(|n| format!("harbour#{n}")).collect();
    let unfit = serde_json::json!({"line": "7e".repeat(32), "at": 1, "changes": nine});
    for (n, (typed, why)) in [
        ("he said so".to_owned(), "it is no JSON ("),
        (
            unfit.to_string(),
            "it is none a harness says: a line's hash, when it was typed and one to eight \
             changes:",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let socket = home.path().join(format!("now-{n}.sock"));
        let asked = node_answering(&socket, vec![always(started_in(&rows))]);

        let (ran, said) = worker_sprouts(home.path(), &rows, None, &saying(&socket, &typed));

        assert!(ran, "it started all the same: {said}");
        let lines = left_out(&said);
        assert_eq!(lines.len(), 1, "said once: {said}");
        let after = lines[0]
            .strip_prefix("mycelium sprout: --typed is left out, since ")
            .expect("saying why");
        assert!(after.starts_with(why), "{after}");
        assert!(
            after.ends_with(
                ": the lane is asked all the same and is told nothing of what was typed"
            ),
            "{after}"
        );
        let asked = asked.lock().expect("the asks kept");
        assert_eq!(asked.len(), 1, "one ask");
        let ask: serde_json::Value = serde_json::from_str(&asked[0]).expect("an ask is JSON");
        assert_eq!(ask["Sprout"].get("typed"), None, "{ask}");
    }
}

// A node from before a sprout at its own socket said what was typed
// refuses one that says it, naming the key, and began nothing: it is
// asked once more without it, since a lane that starts and is told
// nothing typed is nearer what the person asked than none.
#[test]
fn a_sprout_an_older_node_refuses_at_its_own_socket_for_what_was_typed_is_asked_once_more() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("old.sock");
    let answers = vec![as_a_node_before_typed(&rows), as_a_node_before_typed(&rows)];
    let asked = node_answering(&socket, answers);
    let typed = typed_said().to_string();

    let (ran, said) = worker_sprouts(home.path(), &rows, None, &saying(&socket, &typed));

    assert!(ran, "its second ask started: {said}");
    let again = "mycelium sprout: the node here is from before a sprout said what was typed, \
                 so it is asked once more without it: the lane is told nothing of what was typed";
    let told: Vec<&str> = said.lines().filter(|line| *line == again).collect();
    assert_eq!(told.len(), 1, "said once: {said}");
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(asked.len(), 2, "asked, and once more");
    let mut first: serde_json::Value = serde_json::from_str(&asked[0]).expect("an ask is JSON");
    let second: serde_json::Value = serde_json::from_str(&asked[1]).expect("an ask is JSON");
    let dropped = first["Sprout"]
        .as_object_mut()
        .and_then(|sprout| sprout.remove("typed"));
    assert!(dropped.is_some(), "the first says it: {}", asked[0]);
    assert_eq!(first, second, "the second leaves that word alone out");
}

// Any other refusal is the sprout's answer, and so is that one of an
// ask that said nothing typed: neither is asked again.
#[test]
fn a_sprout_refused_at_a_nodes_own_socket_for_anything_else_is_not_asked_again() {
    let (home, rows) = checkout_on_tern();
    let typed = typed_said().to_string();
    let stopped = "the person stopped agents here";
    let before = "not a request: unknown field `typed`, expected one of `words`, `folder`";
    for (n, (says_typed, refusal)) in [(true, stopped), (false, before)].into_iter().enumerate() {
        let socket = home.path().join(format!("refusing-{n}.sock"));
        let refused = || always(serde_json::json!({"Err": refusal}));
        let asked = node_answering(&socket, vec![refused(), refused()]);
        let named = saying(&socket, &typed);
        let named = if says_typed { &named[..] } else { &named[..2] };

        let (ran, said) = worker_sprouts(home.path(), &rows, None, named);

        assert!(!ran, "it was refused: {said}");
        assert!(said.contains(refusal), "saying why: {said}");
        assert!(!said.contains("asked once more"), "{said}");
        assert_eq!(asked.lock().expect("the asks kept").len(), 1, "one ask");
    }
}
