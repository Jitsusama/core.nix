//! An arm that takes whatever is left, told from one that names its
//! variant: what a case that wants a `match` said arm by arm reads
//! each line by.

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

// A reading that found no such arm anywhere would pass over any
// source, so the helper is held to lines it must take and lines it
// must not.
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
