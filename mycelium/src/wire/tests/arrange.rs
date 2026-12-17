//! What a surface asks as the person arranges with an author, and the
//! arrangement the node answers, as the socket reads each and writes
//! it back. The realm's bearing, which a link tells as it tells an
//! arrangement, is in `arrange/bearing.rs`.

use serde_json::{Value, json};

use crate::record::arrangement::{Arrangement, Mode, State};
use crate::wire::{Arrange, Request, Response};

mod bearing;

/// The ask a launcher makes as the person arranges to be shown each
/// review of wren's requests under two folders of a repository.
fn asked() -> Value {
    json!({"Arrange": {"host": "harbour.example", "author": "wren",
        "repository": "harbour/tide", "paths": ["docs", "src/net"], "mode": "show",
        "state": "stands", "by": "press", "surface": "launcher"}})
}

#[test]
fn an_arrangement_is_read_as_its_surface_asks_it_and_written_back_the_same() {
    let read: Request = serde_json::from_value(asked()).expect("the ask reads");
    let arrange = Arrange {
        host: "harbour.example".to_owned(),
        author: "wren".to_owned(),
        repository: "harbour/tide".to_owned(),
        paths: vec!["docs".to_owned(), "src/net".to_owned()],
        mode: Mode::Show,
        state: State::Stands,
        by: "press".to_owned(),
        surface: "launcher".to_owned(),
    };
    assert_eq!(read, Request::Arrange(arrange), "the ask read as another");
    let written = serde_json::to_value(&read).expect("the ask writes");
    assert_eq!(written, asked(), "the ask is written otherwise than read");
}

#[test]
fn an_arrangement_asked_that_leaves_a_field_out_or_says_one_more_is_no_ask() {
    let whole = serde_json::from_value::<Request>(asked());
    assert!(whole.is_ok(), "the ask said whole doesn't read: {whole:?}");
    let fields = [
        "host",
        "author",
        "repository",
        "paths",
        "mode",
        "state",
        "by",
        "surface",
    ];
    for key in fields {
        let mut said = asked();
        said["Arrange"].as_object_mut().expect("an ask").remove(key);
        let read = serde_json::from_value::<Request>(said);
        assert!(read.is_err(), "one with no `{key}` read: {read:?}");
    }
    for more in ["person", "at"] {
        let mut said = asked();
        said["Arrange"][more] = json!("2026-12-14T15:00:00Z");
        let read = serde_json::from_value::<Request>(said);
        assert!(read.is_err(), "one naming its `{more}` read: {read:?}");
    }
}

#[test]
fn an_arrangement_asked_in_a_word_this_node_doesnt_know_is_no_ask() {
    let whole = serde_json::from_value::<Request>(asked());
    assert!(whole.is_ok(), "the ask said whole doesn't read: {whole:?}");
    for (key, word) in [("mode", "decline"), ("state", "paused")] {
        let mut said = asked();
        said["Arrange"][key] = json!(word);
        let read = serde_json::from_value::<Request>(said);
        assert!(
            read.is_err(),
            "one whose `{key}` is `{word}` read: {read:?}"
        );
    }
}

#[test]
fn the_arrangement_kept_is_answered_as_the_ask_with_its_person_and_its_instant() {
    let Request::Arrange(arrange) = serde_json::from_value(asked()).expect("the ask reads") else {
        panic!("the ask read as another");
    };
    // What the ask said, by the same eight names, and what the node wrote.
    let said = json!({"Arrangement": {
        "person": "person",
        "host": arrange.host,
        "author": arrange.author,
        "repository": arrange.repository,
        "paths": arrange.paths,
        "mode": arrange.mode,
        "state": arrange.state,
        "by": arrange.by,
        "surface": arrange.surface,
        "at": "2026-12-14T15:00:00Z",
    }});
    let read: Response = serde_json::from_value(said.clone()).expect("the answer reads");
    let Response::Arrangement(kept) = &read else {
        panic!("the answer read as another: {read:?}");
    };
    let Arrangement { person, at, .. } = &**kept;
    assert_eq!(person, "person", "the answer names another person");
    assert_eq!(
        at.to_string(),
        "2026-12-14T15:00:00Z",
        "its instant reads otherwise"
    );
    let written = serde_json::to_value(&read).expect("the answer writes");
    assert_eq!(written, said, "the answer is written otherwise than read");
}

// What a link's end hands its node of an arrangement another machine
// told: the machine's name and the arrangement as told, which the
// socket reads whatever its shape, since reading it is the node's.
#[test]
fn an_arrangement_a_link_heard_is_read_as_its_end_hands_it_and_written_back_the_same() {
    let told = json!({"person": "person", "host": "harbour.example", "author": "wren",
        "repository": "harbour/tide", "paths": [], "mode": "post", "state": "ended",
        "by": "press", "surface": "launcher", "at": "2026-12-14T15:00:00Z"});
    let later = json!(["a later node's", {"shape": 2}]);
    for arrangement in [told, later] {
        let handed = json!({"Arranged": {"from": "tern", "arrangement": arrangement}});
        let read = serde_json::from_value::<Request>(handed.clone());
        let read = read.unwrap_or_else(|error| panic!("{handed} is no ask: {error}"));
        let written = serde_json::to_value(&read).expect("the ask writes");
        assert_eq!(written, handed, "the ask is written otherwise than read");
    }
    let nameless = json!({"Arranged": {"arrangement": {}}});
    let more = json!({"Arranged": {"from": "tern", "arrangement": {}, "to": "skiff"}});
    for said in [nameless, more] {
        let read = serde_json::from_value::<Request>(said.clone());
        assert!(read.is_err(), "{said} read as an ask: {read:?}");
    }
}
