//! The lines of `through.jsonl`: what `ready` heard through a move
//! of main, each under a word for its kind, so each can be counted
//! and a red main traced to one. Nothing reads the file but a
//! person, so a line that can't be kept costs no answer.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::apart;

/// What a line of `through.jsonl` kept under the word `on` is, as
/// it is named where one couldn't be kept: the file holds six
/// kinds, and only the last two are a weighing or a pass heard
/// through.
fn kept_as(on: &str) -> &'static str {
    match on {
        on if on.starts_with(apart::YES) => "a yes that stood past a move of main",
        on if on.starts_with("met-") => "a move of main that met the harness's gate",
        apart::UNJUDGED => "a move of main under a weighing one of whose gates judged nothing",
        apart::STOPPED => "a move of main that stopped a yes",
        "pass" => "a gate's pass heard through what main moved",
        _ => "a weighing heard through what main moved",
    }
}

/// What is said where a line under the word `on` couldn't be added
/// to `file`, `why`. The line is written at four moments, and only
/// a yes's follows an answer: a move that stopped a yes is kept
/// ahead of the weighing made again, and a weighing or a pass ahead
/// of what is still built. So it says the answer doesn't hang on
/// the line, which is true at each, and promises no answer.
fn unkept(on: &str, file: &Path, why: &std::io::Error) -> String {
    format!(
        "{} wasn't kept in {}: {why}; nothing of the answer hangs on it",
        kept_as(on),
        file.display()
    )
}

/// Keep that the head `commit` was heard at `main` on a weighing made
/// at `on.0`, or on its gate's pass where `on.1` says so, made on
/// that main, main having since moved `moved`, as a line of
/// `through.jsonl` under `root` dated `at`: so each can be counted,
/// and a red main traced to one. A yes that stood past that move,
/// and a move that stopped one, are lines of it too, each under a
/// word of its own (`apart.rs`), and a stop bears `why` too: what
/// stopped the yes, as the head was told it, since `moved` names
/// only main's first few files. One that can't be kept is said as
/// the kind it was. The line is added in one write: every head a
/// move of main stops adds one at that move, and lines written in
/// pieces come out woven into each other.
pub(super) fn heard_through(
    root: &Path,
    (commit, main): (&str, &str),
    (weighed_at, on): (&str, &str),
    (moved, why): (&str, Option<&str>),
    at: u64,
) {
    let mut line = json!({
        "at": at, "head": commit, "main": main, "weighed_at": weighed_at, "moved": moved,
        "on": on,
    });
    if let Some(why) = why {
        line["why"] = json!(why);
    }
    let file = root.join("through.jsonl");
    let added =
        fs::create_dir_all(root).and_then(|()| crate::state::append_line(&file, &line.to_string()));
    if let Err(why) = added {
        eprintln!("merge-net: {}", unkept(on, &file, &why));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::ready::harness::met::Met;
    use crate::ready::weighed::tests::scratch;

    // Council 000046, F8 and F16: the sentence is built where a case
    // can hold it, each word the file holds is named as its kind,
    // and it promises no answer, since three of its four moments
    // come before one. The words of a list that can't say are held
    // to their kind beside the list (`harness/met.rs`).
    #[test]
    fn a_line_that_couldnt_be_kept_is_said_as_the_kind_it_was_and_promises_no_answer() {
        let met = [
            Met::Refused(String::new()),
            Met::Installed(String::new()),
            Met::Read(String::new()),
            Met::Judge(String::new()),
            Met::Joined,
        ];
        assert_eq!(
            met.each_ref().map(Met::word).map(kept_as),
            ["a move of main that met the harness's gate"; 5],
            "a move that met the harness's gate is named as another kind where its \
             line couldn't be kept"
        );
        let yes = "a yes that stood past a move of main";
        assert_eq!(
            [
                apart::YES,
                "yes-harness-page",
                apart::UNJUDGED,
                apart::STOPPED,
                "pass",
                "weighing"
            ]
            .map(kept_as),
            [
                yes,
                yes,
                "a move of main under a weighing one of whose gates judged nothing",
                "a move of main that stopped a yes",
                "a gate's pass heard through what main moved",
                "a weighing heard through what main moved",
            ],
            "a yes that stood, a move that stopped one or a pass is named as a weighing \
             heard through where its line couldn't be kept"
        );
        let full = std::io::Error::other("no room");
        assert_eq!(
            unkept(apart::STOPPED, Path::new("/s/through.jsonl"), &full),
            "a move of main that stopped a yes wasn't kept in /s/through.jsonl: no room; \
             nothing of the answer hangs on it",
            "a line that couldn't be kept isn't said with its kind, its file and why, or \
             promises an answer that may not have been given yet"
        );
    }

    #[test]
    fn each_weighing_heard_through_a_landing_is_a_line_that_can_be_counted() {
        let root = scratch("through");
        heard_through(
            &root,
            ("0123", "b2"),
            ("a1", "weighing"),
            ("m, n", None),
            1000,
        );
        heard_through(&root, ("4567", "c3"), ("b2", "pass"), ("p", None), 1060);
        // Council 000064, F1 and F11: a stop bears what stopped the yes.
        let stop = (
            "q, r, s and 1 more",
            Some("moved t, which the head moves too"),
        );
        heard_through(&root, ("89ab", "d4"), ("c3", apart::STOPPED), stop, 1120);
        let kept = fs::read_to_string(root.join("through.jsonl")).unwrap();
        fs::remove_dir_all(&root).unwrap();
        let lines: Vec<Value> = kept
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            lines,
            [
                json!({"at": 1000, "head": "0123", "main": "b2", "weighed_at": "a1",
                    "moved": "m, n", "on": "weighing"}),
                json!({"at": 1060, "head": "4567", "main": "c3", "weighed_at": "b2",
                    "moved": "p", "on": "pass"}),
                json!({"at": 1120, "head": "89ab", "main": "d4", "weighed_at": "c3",
                    "moved": "q, r, s and 1 more", "on": "stopped",
                    "why": "moved t, which the head moves too"}),
            ],
            "each weighing heard through a landing isn't kept as a line of its own, whole, \
             or a stop doesn't bear what stopped the yes"
        );
    }
}
