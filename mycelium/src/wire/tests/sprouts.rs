//! A sprout as a node reads it: one saying more than the node
//! knows is refused, the model it names is the one word read as
//! one, and the fence it says is written as it was read.

use serde_json::json;

use crate::placement::Need;
use crate::wire::{Request, Sprout};

#[test]
fn a_sprout_saying_more_than_this_node_knows_is_refused() {
    let cloud = r#"{"Sprout":{"words":["fix it"],"needs":["cloud"]}}"#;
    let Request::Sprout(read) = serde_json::from_str::<Request>(cloud).expect("it reads") else {
        panic!("a sprout reads as a sprout");
    };
    assert_eq!(read.needs, vec![Need::Cloud]);
    let later = r#"{"Sprout":{"words":["fix it"],"needs_later":["cloud"]}}"#;
    assert!(
        serde_json::from_str::<Request>(later).is_err(),
        "a field it can't read may say where the work must go, so it never starts unsaid"
    );
}

#[test]
fn a_sprout_says_the_model_it_names_and_reads_no_other_word_as_one() {
    let named = r#"{"Sprout":{"words":["fix it"],"model":"anthropic/claude-fable-5-2"}}"#;
    let read = serde_json::from_str::<Request>(named).expect("a sprout may name its model");
    assert_eq!(
        serde_json::to_string(&read).expect("it writes"),
        named,
        "said again as it was read"
    );
    let plain = r#"{"Sprout":{"words":["fix it"]}}"#;
    let read = serde_json::from_str::<Request>(plain).expect("it reads");
    assert_eq!(
        serde_json::to_string(&read).expect("it writes"),
        plain,
        "one naming none says none, so a node from before reads it"
    );
    for (model, why) in [
        ("-p", "a flag"),
        ("--session", "a flag that reopens"),
        ("/tmp/model", "a path"),
        ("./model", "a path from here"),
        ("x/../../model", "a path climbing"),
        ("a b", "two words"),
        ("m;sh", "a shell's words"),
        ("", "no name"),
    ] {
        let asked = serde_json::json!({"Sprout": {"words": ["fix it"], "model": model}});
        let refused = serde_json::from_value::<Request>(asked).expect_err(why);
        assert!(
            refused.to_string().contains("names no model"),
            "{why}: {refused}"
        );
    }
}

// A cell's session that asks for the strict fence says so by one
// key, and a node that takes the sprout on to another writes it
// as it read it. Which words the key takes is the node's to
// judge, so the shape alone is held here.
#[test]
fn a_sprout_says_the_fence_its_lane_is_declared_and_is_written_as_it_was_read() {
    let said = json!({"words": ["make", "tea"], "fence": "strict"});
    let read = serde_json::from_value::<Sprout>(said.clone());
    let read = read.expect("a sprout may say the fence its lane is declared");
    assert_eq!(
        serde_json::to_value(&read).expect("a sprout writes"),
        said,
        "wanted the fence written back under its key"
    );
    let none = json!({"words": ["make", "tea"]});
    let read = serde_json::from_value::<Sprout>(none).expect("a sprout may say no fence");
    let written = serde_json::to_value(&read).expect("a sprout writes");
    assert_eq!(
        written.get("fence"),
        None,
        "wanted no key of a fence where none is said"
    );
}
