//! A machine declares that its node takes a bulk stream, and a node
//! reads that of the machine it would carry to.

use serde_json::json;

use super::super::takes_bulk;
use super::one_word::{read_saying, said_again, unsaid};

// A carry's leaving session packs its scratch in parts only where
// the machine it goes to lands a bulk stream, which that machine's
// built configuration alone can say: `takes_bulk`, said as `true`.
// Its node says the word on to its realm as it read it, and the node
// that orders a carry there reads it of that machine's own record.
#[test]
fn a_machine_that_says_its_node_takes_a_bulk_stream_is_read_so_and_says_it_again() {
    let read = read_saying("takes_bulk", Some(&json!(true)));
    assert_eq!(
        said_again(&read).get("takes_bulk"),
        Some(&json!(true)),
        "wanted the word said again as it was declared"
    );
    assert!(
        takes_bulk(Some(&read)),
        "wanted a machine that declares the word read as taking a bulk stream"
    );
}

// A machine built before the word says nothing of it, and a later
// build may say it in a shape this one doesn't read. Read as taking
// a bulk stream, either would have a session pack its scratch in
// parts for a road that ends in a refusal, so each takes none; a
// machine nothing is known of takes none either. The odd shape
// spoils nothing else the machine declares, and isn't said on.
#[test]
fn a_machine_from_before_the_word_or_saying_it_in_another_shape_takes_no_bulk_stream() {
    assert!(
        !takes_bulk(None),
        "wanted a machine nothing is known of read as taking none"
    );
    for (what, word) in unsaid() {
        let read = read_saying("takes_bulk", word.as_ref());
        assert!(
            !takes_bulk(Some(&read)),
            "wanted a machine that says {what} read as taking no bulk stream"
        );
        let said = said_again(&read);
        assert_eq!(
            said.get("takes_bulk"),
            None,
            "wanted nothing said on of taking a bulk stream by {what}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {what}"
        );
    }
}
