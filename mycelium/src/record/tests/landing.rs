//! What a record keeps of a landing a session says, read as a node reads it.

use serde_json::{Value, json};

use crate::mesh::session;
use crate::store::Presence;

/// What a node reads of the `landings` a session on another machine
/// says in its presence, each as its record writes it.
fn read(landings: &Value) -> Vec<Value> {
    let body = json!({"session": "02b2", "addresses": ["TERN01"], "landings": landings,
        "at": "2026-12-14T07:10:00Z"});
    let far = Presence {
        lives: true,
        unreachable_since: None,
        elsewhere: Some("osprey".to_owned()),
        session: "02b2".to_owned(),
        body: body.into(),
    };
    let read = session(&far, "gull").expect("a presence reads");
    let written = |landing| serde_json::to_value(landing).expect("a landing writes");
    read.landings.iter().map(written).collect()
}

/// An approving review as a session says it landed, `approval` as it
/// says that.
fn approved(approval: &Value) -> Value {
    json!({"at": "2026-12-14T07:00:00.000Z", "ref": "harbour/tide#12",
        "what": "Approved harbour/tide#12", "approval": approval})
}

/// The approval a session says of a review it posted, with all it may say
/// before it is taken back.
fn review() -> Value {
    json!({"change": "https://forge.test/harbour/tide/pull/12", "author": "rowan",
        "review": "4410", "on": "read rowan's change and say what you find"})
}

/// What a session posted on a change in its person's name as it says
/// it landed, `posted` as it says that.
fn posts(posted: &Value) -> Value {
    json!({"at": "2026-12-14T07:00:00.000Z", "ref": "harbour/tide#12 posts",
        "what": "Asked for the ebb's hour on line 4", "posted": posted})
}

/// The review a session says it posted, with all it may say.
fn reviewed() -> Value {
    json!({"kind": "review", "change": "https://forge.test/harbour/tide/pull/12",
        "author": "rowan", "verdict": "request-changes", "on": "line", "posts": 3})
}

#[test]
fn a_landing_with_no_approval_reads_and_is_written_as_it_was_said() {
    let merged = json!({"at": "2026-12-14T06:00:00.000Z", "ref": "harbour/tide#11",
        "what": "Merged harbour/tide#11", "person": "The tide table reads by the hour."});
    let done = json!({"at": "2026-12-14T05:00:00.000Z", "ref": "PLAN-1#3",
        "what": "Item 3 done"});
    assert_eq!(
        read(&json!([merged, done])),
        [merged, done],
        "a landing that is no approval says nothing of one, not even that it has none"
    );
}

#[test]
fn an_approval_comes_out_of_a_presence_whole() {
    let said = approved(&review());
    assert_eq!(
        read(&json!([said])),
        [said],
        "a landing that is an approval says its approval, each field as said"
    );
}

#[test]
fn an_approval_taken_back_says_when_and_how_under_the_same_ref_and_time() {
    let mut back = review();
    back["withdrawn"] = json!({"at": "2026-12-14T07:05:00.000Z", "how": "dismissed"});
    let said = approved(&back);
    assert_eq!(
        read(&json!([said])),
        [said],
        "the same landing said again, taken back, reads as taken back"
    );
}

#[test]
fn the_line_an_approval_went_on_is_cut_at_200_letters() {
    let mut long = review();
    long["on"] = json!("é".repeat(250));
    let read = read(&json!([approved(&long)]));
    let on = read.first().map(|landing| &landing["approval"]["on"]);
    assert_eq!(
        on,
        Some(&json!("é".repeat(200))),
        "a longer line is cut where its 200th letter ends, never within one"
    );
}

#[test]
fn a_landing_whose_approval_cant_be_read_is_left_out() {
    let mut half_back = review();
    half_back["withdrawn"] = json!({"at": "2026-12-14T07:05:00.000Z"});
    let wrong = [
        json!("yes"),
        json!({}),
        json!({"change": ""}),
        json!({"change": "harbour/tide#12", "review": 4410}),
        half_back,
    ];
    for approval in wrong {
        assert_eq!(
            read(&json!([approved(&approval)])),
            [] as [Value; 0],
            "{approval} is no approval, so its landing is none: read without it, it \
             would stand as a change the session merged"
        );
    }
}

// A session posts on a change in its person's name, and its person
// reads that among what their sessions landed on whichever machine
// they sit at, so a record keeps what was posted as it keeps an
// approval.
#[test]
fn what_a_session_posted_comes_out_of_a_presence_whole() {
    let remark = json!({"kind": "remark", "change": "harbour/tide#12", "on": "list",
        "posts": 1});
    let said = [posts(&reviewed()), posts(&remark)];
    assert_eq!(
        read(&json!(said)),
        said,
        "a landing that is a post says what was posted, each field as said"
    );
}

#[test]
fn a_landing_whose_post_cant_be_read_is_left_out() {
    let with = |key: &str, value: Value| {
        let mut post = reviewed();
        post[key] = value;
        post
    };
    let without = |key: &str| {
        let mut post = reviewed();
        post.as_object_mut().expect("a post is a map").remove(key);
        post
    };
    let wrong = [
        json!("yes"),
        json!({}),
        with("change", json!("")),
        without("change"),
        without("kind"),
        with("kind", json!("")),
        with("kind", json!("k".repeat(65))),
        with("verdict", json!(7)),
        with("verdict", json!("v".repeat(65))),
        without("on"),
        with("on", json!("o".repeat(65))),
        without("posts"),
        with("posts", json!("3")),
        with("posts", json!(-1)),
        with("posts", json!(1.5)),
        with("posts", json!(4_294_967_296_u64)),
        with("author", json!(["rowan"])),
    ];
    for posted in wrong {
        assert_eq!(
            read(&json!([posts(&posted)])),
            [] as [Value; 0],
            "{posted} is no post, so its landing is none: read without it, it would \
             stand as a change the session merged"
        );
    }
}

#[test]
fn a_word_of_a_post_this_node_does_not_know_keeps_its_landing() {
    let mut newer = reviewed();
    newer["kind"] = json!("reaction");
    newer["verdict"] = json!("dismiss");
    newer["on"] = json!("walk");
    let said = posts(&newer);
    assert_eq!(
        read(&json!([said])),
        [said],
        "a harness newer than this node says a word it does not know, and the row \
         that reads it judges the word"
    );
}

// A harness writes a part it has nothing for as null as readily as it
// leaves the part out, so a post reads the same either way.
#[test]
fn a_post_that_says_a_part_it_may_leave_out_as_null_keeps_its_landing() {
    let remark = json!({"kind": "remark", "change": "harbour/tide#12", "on": "list",
        "posts": 1});
    let mut nulled = remark.clone();
    nulled["author"] = Value::Null;
    nulled["verdict"] = Value::Null;
    assert_eq!(
        read(&json!([posts(&nulled)])),
        [posts(&remark)],
        "a remark gives no verdict, and one said as null is one not said: its \
         landing stands, written without it"
    );
}

// A bound that refuses the letter past it keeps the last letter within
// it, counted in letters and not in bytes.
#[test]
fn a_post_at_its_bounds_keeps_its_landing() {
    let mut edge = reviewed();
    edge["kind"] = json!("é".repeat(64));
    edge["verdict"] = json!("é".repeat(64));
    edge["on"] = json!("é".repeat(64));
    edge["posts"] = json!(4_294_967_295_u64);
    let said = posts(&edge);
    assert_eq!(
        read(&json!([said])),
        [said],
        "a word of 64 letters, two bytes each, and the most posts a landing counts \
         are within what a post may say"
    );
}

#[test]
fn the_change_and_the_author_of_a_post_are_cut_where_their_writer_cuts_them() {
    let mut long = reviewed();
    long["change"] = json!("é".repeat(350));
    long["author"] = json!("é".repeat(150));
    let read = read(&json!([posts(&long)]));
    let kept = read.first().map(|landing| &landing["posted"]);
    assert_eq!(
        kept.map(|posted| (&posted["change"], &posted["author"])),
        Some((&json!("é".repeat(300)), &json!("é".repeat(100)))),
        "a change is cut where its 300th letter ends and an author where the 100th \
         does, as the harness cuts them, since a record goes to every node that hears"
    );
}
