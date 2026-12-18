//! The asks a client makes of the node, each given one arm where the
//! node's plain answers are written: in `answer` of src/node/mod.rs
//! or in src/node/elsewhere.rs. The compiler holds an ask to one arm
//! only within one `match`, so with the arms in more than one
//! function these cases fail on an ask given none and on one given
//! two.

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

/// Each ask `code` names in an arm's pattern, as `Request::` and the
/// name after it, in the order of the names and once for each
/// pattern that holds it. A pattern runs as far as its `=>`, and
/// what the arm does from there to the comma or the closing brace
/// that ends it at the arm's own depth of brackets, so a name in
/// what an arm does is in no pattern. A string is passed over. A
/// bracket or a quote held as a character, and a comment after code
/// on its line, are read as code still. A brace closed at the arm's
/// own depth ends what the arm does, so a struct written there ends
/// it early and a name after it is read as a pattern's. The source
/// these tests read writes none of the three.
fn named(code: &str) -> Vec<String> {
    let code = uncommented(code);
    let mut patterns = String::new();
    // How deep in brackets the text read stands, and how deep the
    // arm stood whose `=>` was read, while what it does runs on.
    let (mut depth, mut does) = (0_usize, None);
    let mut text = code.chars().peekable();
    while let Some(read) = text.next() {
        match read {
            '"' => {
                while let Some(within) = text.next() {
                    match within {
                        '\\' => {
                            text.next();
                        }
                        '"' => break,
                        _ => {}
                    }
                }
            }
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth = depth.saturating_sub(1);
                if does.is_some_and(|arm| depth < arm || (depth == arm && read == '}')) {
                    does = None;
                }
            }
            ',' if does == Some(depth) => does = None,
            '=' if does.is_none() && text.peek() == Some(&'>') => does = Some(depth),
            _ => {}
        }
        if does.is_none() {
            patterns.push(read);
        }
    }
    let mut names: Vec<String> = patterns
        .split("Request::")
        .skip(1)
        .map(|after| {
            after
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect()
        })
        .collect();
    names.sort();
    names
}

/// Each ask given an arm in `answer` or in src/node/elsewhere.rs,
/// once for each arm that names it.
fn armed() -> Vec<String> {
    let elsewhere = std::fs::read_to_string(src().join(ELSEWHERE)).unwrap_or_else(|err| {
        panic!(
            "src/{ELSEWHERE}, which holds the arms `answer` hands on to, couldn't be read: {err}"
        )
    });
    let mut armed = named(&answer());
    armed.extend(named(&before_its_tests(&elsewhere)));
    armed.sort();
    armed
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
    let held = armed();
    let unnamed: Vec<String> = asks()
        .into_iter()
        .filter(|ask| !held.contains(ask))
        .collect();
    assert!(
        unnamed.is_empty(),
        "each variant of `Request` in src/wire.rs is named, as `Request::` and its name, in \
         `fn answer` of src/{ANSWERS} or in src/{ELSEWHERE}, and these are not: {unnamed:?}. \
         An ask with no arm of its own is told what the last arm there says, whatever \
         answers it: give each an arm"
    );
}

#[test]
fn no_ask_is_given_two_arms_where_the_nodes_plain_answers_are_written() {
    let held = armed();
    let twice: BTreeSet<&String> = held
        .windows(2)
        .filter(|pair| pair[0] == pair[1])
        .map(|pair| &pair[0])
        .collect();
    assert!(
        twice.is_empty(),
        "each variant of `Request` is given one arm across `fn answer` of src/{ANSWERS} and \
         src/{ELSEWHERE}, and these are given more: {twice:?}. Only the first of an ask's \
         arms answers it: take the others out"
    );
}
