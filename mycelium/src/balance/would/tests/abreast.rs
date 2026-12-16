//! Which machines a watch says may go at once with the one it would
//! stop or empty: those every line it held the verdict over said
//! could go together with it, and no other.

use serde_json::json;

use super::{Pack, Verdict, fewer, pack, said};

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

// Nothing goes abreast with a start, or where one alone may go, and
// a line then holds no such key.
#[test]
fn none_goes_abreast_with_a_start_or_where_one_alone_may_go() {
    let more = Pack {
        emptiest_first: vec!["skiff".to_owned(), "osprey".to_owned()],
        fewer: Some(2),
        ..pack(Some(Verdict::OneMore), None, 0)
    };
    let alone = vec![fronted(&["skiff", "osprey"], 1); 21];
    let said = [said(&[more]).remove(0), said(&alone).remove(20)];
    let keys = said.map(|would| {
        let line = serde_json::to_value(would).expect("a line");
        (line["act"].clone(), line.get("abreast").cloned())
    });
    assert_eq!(
        keys,
        [(json!("start"), None), (json!("empty"), None)],
        "neither names a machine to go with it"
    );
}
