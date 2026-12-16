//! A run asked of a machine that dialled its asker over SSH by a
//! word of its own start, over no line of a file: the word proves
//! the far end that says that very name, as a line its file names so
//! does, and a run over that proof alone is taken as a fenced
//! agent's at the least, which its asker is told where that is
//! stricter than it said.

use base64::Engine as _;

use super::proved_runs::{Linked, ONLY, as_handed, kestrel_asks, run_kestrel_says};
use super::*;

/// A run that names no machine, said to be asked `by` where it says
/// who asks.
fn run_by(by: Option<Value>) -> Value {
    let mut run = json!({"work": {}, "command": ["true"]});
    if let (Some(said), Some(by)) = (run.as_object_mut(), by) {
        said.insert("by".to_owned(), by);
    }
    run
}

/// What opens the line skiff's log says of a far end a word of its
/// start proved.
const PROVED_BY: &str = "is reached over SSH by the name this node's start gives";

/// Each line skiff's end wrote to the error output of a run as it
/// went, of `went`, what the end said of that run.
fn told(went: &[Ran]) -> Vec<String> {
    let read = base64::engine::general_purpose::STANDARD;
    went.iter()
        .filter_map(|ran| match ran {
            Ran::Err(bytes) => read.decode(bytes).ok(),
            _ => None,
        })
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

// A word of a node's start is a name its writer wrote, and proves
// only the far end that says it: one that says another name is held
// to neither, as the far end of a line its file names another
// machine for is where no hand wrote the line.
#[tokio::test]
async fn a_run_over_a_name_dialled_that_its_far_end_didnt_say_goes_to_no_node() {
    let (why, handed, went) = run_kestrel_says(Linked::ByAnothersName, run_by(None)).await;
    assert!(
        handed.is_empty(),
        "skiff dialled osprey and kestrel answered: its node is asked nothing ({why}): \
         {handed:?}"
    );
    assert_eq!(
        why,
        format!("{ONLY}ask from a machine linked so"),
        "and the run fails in the words of a link that proved nothing"
    );
    assert_eq!(told(&went), Vec::<String>::new(), "with nothing said ahead");
    assert_eq!(
        crate::lines::said_holding(PROVED_BY),
        Vec::<String>::new(),
        "and its log says of no word that it proved kestrel"
    );
}

// The dial held to a file of keys reaches the machine that keeps
// copies, a worker whatever it is named: the word it was dialled by
// proves nothing of it, though it says that word, and the log says
// of no word that it did.
#[tokio::test]
async fn the_dial_held_to_a_file_of_keys_is_proved_by_no_word_its_far_end_says() {
    let up = |frame: &Frame| matches!(frame, Frame::Machine(_));
    let (heard, _) = kestrel_asks(Linked::ByItsNameHeldToKeys, "", up).await;
    assert!(
        matches!(heard.last(), Some(Frame::Machine(_))),
        "the link came up and skiff said its machine: {heard:?}"
    );
    assert_eq!(
        crate::lines::said_holding(PROVED_BY),
        Vec::<String>::new(),
        "and its log says of no word that it proved kestrel"
    );
}

// Nothing a key or a line of a file proved is taken any stricter for
// the word's proof: the person's own run goes to the node as theirs
// over either, and its asker is told nothing of how it was taken.
#[tokio::test]
async fn the_persons_run_over_a_link_a_key_or_a_line_proved_goes_to_the_node_as_theirs() {
    let lines = [Linked::ByKey, Linked::ByAHandsLine, Linked::ByALineNamed];
    for linked in lines {
        let (why, handed, went) = run_kestrel_says(linked, run_by(Some(json!("Person")))).await;
        assert_eq!(
            as_handed(&handed),
            [(Some("kestrel"), Some(By::Person), false, false)],
            "{linked:?}: its node is handed the run as the person's, as it said"
        );
        assert_eq!(
            handed.first().and_then(|run| run.asked_by),
            None,
            "{linked:?}: and as asked by nobody else"
        );
        assert_eq!(why, HANDED, "{linked:?}: what its node answers goes back");
        assert_eq!(
            told(&went),
            Vec::<String>::new(),
            "{linked:?}: and its asker is told nothing of how it was taken"
        );
    }
}
