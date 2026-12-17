//! A sprout as a node reads it: one saying more than the node
//! knows is refused, the model it names is the one word read as
//! one, the fence it says is written as it was read, and the models
//! it says the person named are written as they were read or, in
//! any other shape, refused whole.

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

/// The key a sprout says the models the person named under.
const KEY: &str = crate::wire::PersonsModel::KEY;

/// What refuses a sprout whose models are of any other shape,
/// whole.
const MODELS_REFUSED: &str = "`persons_model` on a sprout takes a list of one to eight \
                              {\"model\": a model's name in small letters, \"at\": when \
                              the person typed it, in milliseconds}, so nothing was \
                              started: say it so, or leave it out";

// A cell's harness carries which models the person named to the
// session it starts, and a node that takes the sprout on to
// another writes them as it read them, from a value it holds
// whole and from a line of text alike.
#[test]
fn a_sprout_says_the_models_the_person_named_and_is_written_as_it_was_read() {
    let one = json!({"model": "opus", "at": 1_795_000_000_000_i64});
    for named in [
        json!([one, {"model": "claude-fable-5.2_a", "at": 0}]),
        json!(vec![one.clone(); 8]),
        json!([{"model": "o".repeat(64), "at": 1}]),
        json!([{"model": "4", "at": 1}]),
    ] {
        let said = json!({"words": ["make", "tea"], KEY: named});
        let read = serde_json::from_value::<Sprout>(said.clone());
        let read = read.expect("a sprout may say which models the person named");
        assert_eq!(
            serde_json::to_value(&read).expect("a sprout writes"),
            said,
            "wanted the models written back under their key"
        );
        let read = serde_json::from_str::<Sprout>(&said.to_string());
        let read = read.expect("a sprout read from a line may say them too");
        assert_eq!(
            serde_json::to_value(&read).expect("a sprout writes"),
            said,
            "wanted the models of a line written back under their key"
        );
    }
    let none = json!({"words": ["make", "tea"]});
    let read = serde_json::from_value::<Sprout>(none).expect("a sprout may say no models");
    let written = serde_json::to_value(&read).expect("a sprout writes");
    assert_eq!(
        written.get(KEY),
        None,
        "wanted no key of the models where none is said"
    );
}

// A list read in part would hand a session fewer models than the
// person named with nothing said, and a name that is a sentence
// would reach a program as words. So a list of any other shape is
// no sprout, and its refusal says the shape the key takes.
#[test]
fn a_sprout_whose_models_are_of_any_other_shape_is_refused_whole_saying_the_shape() {
    let one = json!({"model": "opus", "at": 1});
    for other in [
        json!([]),
        json!(vec![one.clone(); 9]),
        json!([{"model": "o".repeat(65), "at": 1}]),
        json!([{"model": "", "at": 1}]),
        json!([{"model": "Opus", "at": 1}]),
        json!([{"model": "-opus", "at": 1}]),
        json!([{"model": "opus four", "at": 1}]),
        json!([{"model": "opus", "at": -1}]),
        json!([{"model": "opus", "at": 1.5}]),
        json!([{"model": "opus", "at": "1"}]),
        json!([{"model": "opus", "at": 1, "by": "the person"}]),
        json!([{"model": "opus"}]),
        json!([{"at": 1}]),
        json!([one, "opus"]),
        json!(one),
        json!("opus"),
        json!(null),
        json!(true),
        json!(7),
    ] {
        let said = json!({"words": ["make", "tea"], KEY: other});
        let refused = serde_json::from_value::<Sprout>(said.clone())
            .expect_err("models of any other shape are no sprout")
            .to_string();
        assert_eq!(refused, MODELS_REFUSED, "of {said}");
        let refused = serde_json::from_str::<Sprout>(&said.to_string())
            .expect_err("nor are they of a line of text")
            .to_string();
        assert!(
            refused.starts_with(MODELS_REFUSED),
            "wanted a line refused in the same words, of {said}: {refused}"
        );
    }
    assert!(
        MODELS_REFUSED.len() < 240,
        "wanted one short line: {MODELS_REFUSED}"
    );
}
