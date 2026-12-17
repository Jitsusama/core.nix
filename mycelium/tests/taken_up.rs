//! `mycelium taken-up`: the hyphae this machine's node took up from
//! the workers that began them, asked of the node by a word of its
//! own and printed as the answer's own object, or failed where the
//! node refuses the word.

mod asked_once;

use asked_once::asked_of_a_node_answering;

// What reads it is a program that draws a list of hyphae, which
// takes `made` and `quests` from the line and nothing else: so the
// line is the answer's own object, with no wrapping of a reply, and
// a hypha whose ledger is gone says so as null and not by a key
// left out.
#[test]
fn taken_up_asks_the_node_by_a_word_of_its_own_and_prints_the_answer_s_own_object() {
    let home = tempfile::tempdir().expect("a home");
    let object = "{\"made\":\"2026-12-16T21:00:00Z\",\"quests\":{\"QEST-20261216-TERNS3\":\
                  {\"began_on\":\"tern\",\"taken_up\":\"2026-12-16T18:00:00Z\",\
                  \"last_write\":null,\"named_by\":[\"FAR001\"]}}}";
    let answer = format!("{{\"Ok\":{{\"TakenUp\":{object}}}}}");

    let (ran, asked) = asked_of_a_node_answering(home.path(), "taken-up", answer);

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert_eq!(ran.status.code(), Some(0), "it ends well: {said}");
    assert_eq!(
        asked().trim_end(),
        "{\"TakenUp\":{}}",
        "it asks for this alone, by its own word"
    );
    assert_eq!(
        printed.trim_end(),
        object,
        "and prints the answer's own object as one line"
    );
}

// A node from before the word refuses it as no request. Printed and
// ended well, its reader would take that line as a reading that
// names no hypha, and draw every hypha as live work. What it says
// is what is so and when that ends, and no act: whoever reads it in
// a session can restart no node.
#[test]
fn taken_up_at_a_node_from_before_the_word_fails_saying_nothing_was_read() {
    let home = tempfile::tempdir().expect("a home");
    let answer = "{\"Err\":\"not a request: unknown variant `TakenUp`, expected `Machines`\"}";

    let (ran, asked) = asked_of_a_node_answering(home.path(), "taken-up", answer.to_owned());

    let (printed, said) = (
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr),
    );
    assert!(
        said.contains(
            "the node here is from before it said which hyphae it took up, so nothing was read; \
             it answers once a build of mycelium that holds the word runs here (not a request: "
        ),
        "it says nothing was read and when the node answers: {said}"
    );
    assert_eq!(
        asked().trim_end(),
        "{\"TakenUp\":{}}",
        "having asked the node"
    );
    assert_ne!(ran.status.code(), Some(0), "it fails");
    assert_eq!(printed, "", "and prints no line a reader takes as one");
}
