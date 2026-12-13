//! What a worker socket takes of the command's acts is said arm by
//! arm, and what it doesn't take is refused before anything is asked.

use super::{before_its_tests, src, uncommented};

/// Whether `line`, a line of code, opens an arm with a pattern that
/// takes whatever is left, alone or as one of its alternatives, or
/// holds one as a part of a tuple. A `_` for what a variant holds,
/// as `Some(_)`, names its variant and is none.
fn takes_whatever_is_left(line: &str) -> bool {
    let line = line.trim();
    line == "_"
        || ["_ =>", "_ if ", "| _ =>", "| _ if "]
            .iter()
            .any(|opens| line.starts_with(opens))
        || [" | _ =>", " | _ if ", "(_,", ", _)", ", _,"]
            .iter()
            .any(|held| line.contains(held))
}

// The acts a worker socket takes were said by two lists, and every
// act on neither was asked of a node's socket a session of another
// account doesn't have. Each act is now said by a `match`, down to
// the acts below one where they differ, so an act added later doesn't
// build until it is said too: which holds only while no arm takes
// whatever is left, and no `matches!` stands in for a `match`.
#[test]
fn no_arm_takes_whatever_is_left_where_a_worker_sockets_acts_are_said() {
    let text = std::fs::read_to_string(src().join("main/taken.rs")).expect("a source");
    let code = uncommented(&before_its_tests(&text));
    assert!(
        !code.contains("matches!("),
        "src/main/taken.rs says the acts by `match` alone: an act a `matches!` leaves out \
         is taken as whatever is left, with no arm to say so"
    );
    let wide: Vec<&str> = code
        .lines()
        .filter(|line| takes_whatever_is_left(line))
        .collect();
    assert!(
        wide.is_empty(),
        "src/main/taken.rs says each act by name, so one added is said there before it \
         builds; these arms take whatever is left: {wide:?}"
    );
}

// The helper above is what the case stands on: one that found no arm
// anywhere would pass it over any source.
#[test]
fn an_arm_that_takes_whatever_is_left_is_told_from_one_that_names_its_variant() {
    for wide in [
        "        _ => Taken::Nodes,",
        "        _ if held => Taken::Read,",
        "        | _ => Taken::Nodes,",
        "        Action::Said(_) | _ => Taken::Said,",
        "        (true, _) => Taken::Nodes,",
        "        (_, true) => Taken::Nodes,",
        "        _",
    ] {
        assert!(
            takes_whatever_is_left(wide),
            "{wide:?} takes whatever is left"
        );
    }
    for named in [
        "        Action::Said(_) => Taken::Said,",
        "        | Action::Forage(_) => Taken::Read,",
        "        Err(_) => Taken::Apart,",
        "            (true, None) | (false, Some(_) | None) => Taken::Only(CARRY),",
        "        Tree::End(..) | Tree::EndOwn => Taken::Held,",
        "        let _ = words;",
    ] {
        assert!(
            !takes_whatever_is_left(named),
            "{named:?} names what it takes"
        );
    }
}

// A refusal said after the command has asked something is said too
// late: the ask has failed by then on a socket that isn't there. So
// `run` asks it once, of the worker socket it was told, before it
// reads the holds' tree or its table of acts.
#[test]
fn the_command_refuses_what_a_worker_socket_doesnt_take_before_it_asks_anything() {
    let text = std::fs::read_to_string(src().join("main.rs")).expect("a source");
    let code = uncommented(&before_its_tests(&text));
    let refuses = "taken::refused(&action, worker)";
    assert_eq!(
        code.matches(refuses).count(),
        1,
        "main.rs asks {refuses} in one place"
    );
    let told = "let own = worker_socket_for_reads(";
    let tree = "if let Some(asked) = tree(&action) {";
    let at = |words: &str| {
        code.find(words).unwrap_or_else(|| {
            panic!("main.rs holds {words:?} no more: name here what took its place")
        })
    };
    assert!(
        at(told) < at(refuses) && at(refuses) < at(tree),
        "main.rs refuses after it reads the worker socket it was told ({told}) and \
         before it asks anything of the holds' tree ({tree}) or its table of acts"
    );
}
