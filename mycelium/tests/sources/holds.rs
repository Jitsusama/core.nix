//! The words said of a hold its node did not answer: repeated by a
//! notice, written once by the command, said by the one constant.

use super::{before_its_tests, src, uncommented};

// Council 000082 (F1, F7, F11 and F17): a hang-up notice sends a
// room's reader to the record `mycelium holds` prints first, which is
// its own hold only where its node answered. Where it did not, the
// command says so and the notice repeats those words, so a reader
// knows them when it meets them: the two are held to one spelling.
#[test]
fn a_notice_repeats_what_the_command_says_of_a_hold_its_node_did_not_answer() {
    let words = "the hold this runs in wasn't read of its node";
    for file in ["main.rs", "node/worker/unsaid/notice.rs"] {
        let text = std::fs::read_to_string(src().join(file)).expect("a source");
        assert!(
            before_its_tests(&text).contains(words),
            "{file} says {words:?}"
        );
    }
}

// Our council on the command's second place for those words (000088,
// F3 and F8): each place spelt them out, so the test above passed
// where either drifted from the notice. The command writes them
// once.
#[test]
fn the_command_writes_the_words_of_a_hold_its_node_did_not_answer_once() {
    let words = "the hold this runs in wasn't read of its node";
    let text = std::fs::read_to_string(src().join("main.rs")).expect("a source");
    assert_eq!(
        before_its_tests(&text).matches(words).count(),
        1,
        "written once in main.rs"
    );
}

// Our council on that test (000090, F2, F5, F12 and F17): it counts
// the words as they are, so one of the two places could say them
// otherwise, off the constant, and both tests above would pass on
// the constant alone. Each place says the line by the constant. Our
// council on this test (000092, F5, F8, F12, F16 and F17): it read
// comments as code, so a place left in a comment kept it passing
// where the place that runs said other words, and its messages said
// nothing of what to look for. It reads the lines that run.
#[test]
fn each_place_that_says_a_hold_was_not_read_says_it_by_the_one_constant() {
    let text = std::fs::read_to_string(src().join("main.rs")).expect("a source");
    let code = uncommented(&before_its_tests(&text));
    let said = r#"tell!("{HOLD_UNREAD}: {why}")"#;
    assert_eq!(
        code.matches(said).count(),
        2,
        "main.rs says a hold unread in two places, each as {said}: where its node was \
         not asked, and where a room's node answered none; a third place, or one that \
         says it otherwise, is to be held here too"
    );
    for says in [
        "fn held_on_worker(",
        "own_hold_unasked(named.is_some(), held)",
    ] {
        let (_, after) = code.split_once(says).unwrap_or_else(|| {
            panic!(
                "main.rs holds {says} no more: name here, in its place, where a hold \
                 unread is now said"
            )
        });
        let near: String = after.lines().take(6).collect();
        assert!(
            near.contains("{HOLD_UNREAD}"),
            "within six lines of {says} the line is said by the constant"
        );
    }
}
