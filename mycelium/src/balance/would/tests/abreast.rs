//! Which machines a watch says may go at once with the one it would
//! stop or empty: those every line it held the verdict over said
//! could go together with it, and no other.

use serde_json::json;

use super::{Act, Pack, Verdict, Would, at, fewer, pack, said};

/// A pack whose watch holds one fewer of the first of `could`, which
/// holds a session, and which says those could go alone, the first
/// `together` of them at once.
fn fronted(could: &[&str], together: usize) -> Pack {
    Pack {
        emptiest_first: could.iter().map(|name| (*name).to_owned()).collect(),
        fewer: Some(together),
        ..fewer(could[0], 1)
    }
}

/// What a watch would do with skiff, held since noon, those in
/// `abreast` going with it.
fn empties_skiff_with(abreast: &[&str]) -> Would {
    Would {
        act: Act::Empty,
        machine: Some("skiff".to_owned()),
        since: at(0),
        abreast: abreast.iter().map(|name| (*name).to_owned()).collect(),
    }
}

// Twenty minutes of lines that each say three could go together name
// the two that would go with the first, and never the first itself.
#[test]
fn those_every_line_held_said_could_go_together_may_go_abreast() {
    let lines = vec![fronted(&["skiff", "osprey", "tern", "wren"], 3); 21];
    let said = said(&lines);
    assert_eq!(
        (&said[19], &said[20]),
        (&None, &Some(empties_skiff_with(&["osprey", "tern"]))),
        "said with the act and not before it, the one past the count of three left out"
    );
    assert_eq!(
        serde_json::to_value(&said[20]).expect("a line"),
        json!({
            "act": "empty", "machine": "skiff", "since": at(0), "abreast": ["osprey", "tern"],
        }),
        "a line says them under one key, as names"
    );
}

// One that any line of the count left out of those that could go
// together is named no more, though the last line has it back; and
// those named are in the order the last line says them.
#[test]
fn one_any_line_held_left_out_goes_abreast_no_more() {
    let all = fronted(&["skiff", "osprey", "tern"], 3);
    let mut lines = vec![all.clone(); 21];
    lines[7] = fronted(&["skiff", "osprey", "tern"], 2);
    assert_eq!(
        said(&lines)[20],
        Some(empties_skiff_with(&["osprey"])),
        "tern, which one line said couldn't go with the two, isn't named"
    );
    let mut lines = vec![all; 21];
    lines[20] = fronted(&["skiff", "tern", "osprey"], 3);
    assert_eq!(
        said(&lines)[20],
        Some(empties_skiff_with(&["tern", "osprey"])),
        "the emptiest first, as the line that says it has them"
    );
}

// A count begun again knows nothing of the lines before it: one
// left out in the count that broke may go abreast in the next.
#[test]
fn a_count_begun_again_forgets_who_was_left_out_before_it() {
    let all = fronted(&["skiff", "osprey"], 2);
    let mut lines = vec![all; 43];
    lines[3] = fronted(&["skiff", "osprey"], 1);
    lines[21] = pack(Some(Verdict::AsIs), None, 0);
    let said = said(&lines);
    let again = Some(Would {
        since: at(22),
        ..empties_skiff_with(&["osprey"])
    });
    assert_eq!(
        (&said[20], &said[42]),
        (&Some(empties_skiff_with(&[])), &again),
        "none in the count a line left osprey out of, and osprey in the count after"
    );
}

// Nothing goes abreast with a start, or where one alone may go, and
// a line then holds no such key, as one where two may go does.
#[test]
fn none_goes_abreast_with_a_start_or_where_one_alone_may_go() {
    let more = Pack {
        emptiest_first: vec!["skiff".to_owned(), "osprey".to_owned()],
        fewer: Some(2),
        ..pack(Some(Verdict::OneMore), None, 0)
    };
    let alone = vec![fronted(&["skiff", "osprey"], 1); 21];
    let both = vec![fronted(&["skiff", "osprey"], 2); 21];
    let said = [&[more][..], &alone[..], &both[..]].map(|lines| said(lines).pop().flatten());
    let keys = said.map(|would| {
        let line = serde_json::to_value(would).expect("a line");
        (line["act"].clone(), line.get("abreast").cloned())
    });
    assert_eq!(
        keys,
        [
            (json!("start"), None),
            (json!("empty"), None),
            (json!("empty"), Some(json!(["osprey"])))
        ],
        "neither of the first two names a machine to go with it, and the last does"
    );
}
