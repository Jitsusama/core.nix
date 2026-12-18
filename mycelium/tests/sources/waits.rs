//! The share's wait for a machine to hold a hypha: made so that
//! each pause of it ends as a ledger it reads moves.

use super::{before_its_tests, src, uncommented};

// A wait made with nothing to end its pauses looks at its pace
// alone, and reads a word written between two looks a quarter of
// a second on. Every case of what ends a pause passes all the
// same, since none of them reads how the command makes its wait.
#[test]
fn the_share_makes_its_wait_one_a_ledger_it_reads_wakes() {
    let text = std::fs::read_to_string(src().join("main.rs")).expect("a source");
    let code = uncommented(&before_its_tests(&text));
    let made = "reached::Node::woken_by(socket, &shares, &quest, &to)";
    assert!(
        code.contains(made),
        "main.rs makes the wait of a share as {made}, so a pause of it ends as a ledger \
         it reads moves; made any other way it looks at its pace alone"
    );
}
