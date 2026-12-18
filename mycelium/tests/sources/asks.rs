//! The asks a client makes of the node, each named where the node's
//! plain answers are written: in `answer` of src/node/mod.rs or, where
//! that file stands, in src/node/elsewhere.rs. The compiler holds an
//! ask to an arm only within one `match`, so where the arms stand in
//! more than one function this case fails on an ask given none.

use std::collections::BTreeSet;

use super::{before_its_tests, src, uncommented};

/// The file `answer` stands in, under the crate's sources.
const ANSWERS: &str = "node/mod.rs";

/// The file of what `answer` says of an ask it holds no arm for.
const ELSEWHERE: &str = "node/elsewhere.rs";

/// The asks, in the order the wire lists them: each name at the first
/// depth of `pub enum Request`.
fn asks() -> Vec<String> {
    let wire = std::fs::read_to_string(src().join("wire.rs")).expect("the wire");
    let (_, listed) = wire
        .split_once("\npub enum Request {\n")
        .expect("the wire's asks");
    let asks: Vec<String> = listed
        .lines()
        .take_while(|line| *line != "}")
        .filter_map(|line| line.strip_prefix("    "))
        .filter(|line| line.starts_with(char::is_uppercase))
        .map(|line| {
            line.chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect()
        })
        .collect();
    assert!(
        ["Sessions", "Send", "Sense"]
            .iter()
            .all(|ask| asks.iter().any(|read| read == ask)),
        "the variants of `pub enum Request` are read from src/wire.rs: {asks:?}"
    );
    asks
}

/// `answer` as src/node/mod.rs writes it, from the line after the one
/// that opens it to the line that closes it.
fn answer() -> String {
    let opening = "\n    fn answer(&self, request: Request) -> Reply {\n";
    let node = std::fs::read_to_string(src().join(ANSWERS)).expect("the node");
    let from = node.find(opening).unwrap_or_else(|| {
        panic!(
            "src/{ANSWERS} holds {opening:?} no more: name here, in its place, the line \
             that opens the node's plain answers"
        )
    });
    let written: Vec<&str> = node[from..]
        .lines()
        .skip(2)
        .take_while(|line| *line != "    }")
        .collect();
    written.join("\n")
}

/// Each ask `code` names in a line that runs, as `Request::` and the
/// name after it.
fn named(code: &str) -> BTreeSet<String> {
    uncommented(code)
        .split("Request::")
        .skip(1)
        .map(|after| {
            after
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect()
        })
        .collect()
}

#[test]
fn an_ask_is_named_by_the_whole_of_its_name_and_by_no_comment() {
    let code =
        "Request::Start(_) => a(),\n// Request::Sense\nRequest::Starts { .. } | Request::End";
    let read: Vec<String> = named(code).into_iter().collect();
    assert_eq!(
        read,
        ["End", "Start", "Starts"],
        "each name read whole, and the one a comment holds not read"
    );
}

#[test]
fn an_ask_named_in_what_an_arm_does_is_given_no_arm_by_it() {
    let code = "of @ (Request::Start(_) | Request::Stop) => told(of, Request::Sense),\n\
                Request::End => {\n    other(Request::Sense)\n}\n\
                Request::Sent { at, .. } => at,";
    let read: Vec<String> = named(code).into_iter().collect();
    assert_eq!(
        read,
        ["End", "Sent", "Start", "Stop"],
        "a name is read in an arm's pattern alone, so the one after `=>` is not read"
    );
}

#[test]
fn an_ask_given_two_arms_is_read_twice() {
    let code = "Request::Start(_) => a(),\nof @ (Request::End\n| Request::Start(_)) => b(of),";
    let read: Vec<String> = named(code).into_iter().collect();
    assert_eq!(
        read,
        ["End", "Start", "Start"],
        "a name is read once for each arm whose pattern holds it"
    );
}

#[test]
fn every_ask_is_named_where_the_nodes_plain_answers_are_written() {
    let mut looked = vec![format!("`fn answer` of src/{ANSWERS}")];
    let mut held = named(&answer());
    let elsewhere = src().join(ELSEWHERE);
    if elsewhere.exists() {
        let text = std::fs::read_to_string(elsewhere).expect("a source");
        held.extend(named(&before_its_tests(&text)));
        looked.push(format!("src/{ELSEWHERE}"));
    }
    let looked = looked.join(" or in ");
    let unnamed: Vec<String> = asks()
        .into_iter()
        .filter(|ask| !held.contains(ask))
        .collect();
    assert!(
        unnamed.is_empty(),
        "each variant of `Request` in src/wire.rs is named, as `Request::` and its name, in \
         {looked}, and these are not: {unnamed:?}. An ask with no arm of its own is told \
         what the last arm there says, whatever answers it: give each an arm"
    );
}
