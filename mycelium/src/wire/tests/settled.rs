//! A settling asked and what became of it, as the socket reads and
//! writes each: the ask a session puts to its node, the ask a link's
//! end hands the machine left, and the answer, which is of a thing
//! already done, so it reads whole on a key or a word from later.

use serde_json::json;

use super::relayed_ended::{answered_back, asked_back};

// A session names the machine it left and, where it asks of one,
// the tree; the end of a link names the session, and the machine
// that asks where a link proved one. A key none is said for is
// written back as no key.
#[test]
fn an_ask_to_settle_is_read_and_written_as_the_protocol_writes_it() {
    for said in [
        json!({"Settle": {"machine": "skiff"}}),
        json!({"Settle": {"machine": "skiff", "tree": "/trees/w/harbour"}}),
        json!({"SettleAsked": {"session": "s-harbour"}}),
        json!({"SettleAsked": {"session": "s-harbour", "tree": "/trees/w/harbour",
                               "from": "tern"}}),
    ] {
        assert_eq!(asked_back(&said), said, "wanted it written as it was read");
    }
}

// Each word `pi-carry` says of a tree and of a temporary folder is
// written as it was read; how many trees were let go is `let`, and
// an answer that speaks of no folder has no `scratch`.
#[test]
fn a_settled_answer_is_written_in_pi_carrys_words_with_let_and_no_scratch_where_it_names_none() {
    let trees = json!([
        {"path": "w/harbour", "did": "let go"},
        {"path": "w/quay", "did": "gone"},
        {"path": "w/mole", "did": "stays"},
        {"path": "w/pier", "did": "kept", "why": "it holds work"},
    ]);
    let bare = json!({"Settled": {"trees": trees, "let": 1}});
    assert_eq!(
        answered_back(&bare),
        bare,
        "wanted no `scratch` where none is said"
    );
    let with_folders = json!({"Settled": {
        "trees": trees,
        "scratch": [
            {"path": "/scratch/harbour/tmp", "did": "let go", "bytes": 4096},
            {"path": "/temps/harbour", "did": "listed", "bytes": 512},
            {"path": "/scratch/harbour", "did": "stays", "why": "only its tmp goes"},
        ],
        "let": 1,
    }});
    assert_eq!(
        answered_back(&with_folders),
        with_folders,
        "wanted each folder written as it was read"
    );
}

// A later build may say a key more, of the answer, of a tree or of
// a folder: what this build reads of it stands, and the key is not
// written back.
#[test]
fn a_settled_answer_with_a_key_from_later_reads_as_one_without_it() {
    let later = json!({"Settled": {
        "trees": [{"path": "w/harbour", "did": "let go", "took": 12}],
        "scratch": [{"path": "/temps/harbour", "did": "listed", "kept_until": 7}],
        "let": 1,
        "asked_by": "tern",
    }});
    assert_eq!(
        answered_back(&later),
        json!({"Settled": {
            "trees": [{"path": "w/harbour", "did": "let go"}],
            "scratch": [{"path": "/temps/harbour", "did": "listed"}],
            "let": 1,
        }}),
        "wanted what this build reads of it, and no key it doesn't"
    );
}
