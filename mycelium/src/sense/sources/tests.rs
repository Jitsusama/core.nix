//! What a table may say of a source, and what a reader's line of one
//! is held to.

use serde_json::json;

use super::*;

mod names;
mod ranged;
mod sentences;
mod stays;

/// A source of threads kept in channels, as a table might say one.
const THREADS: &str = r#"{"threads": {
    "units": [[["harbour"], ["channels"], "id"],
              [["harbour"], ["channels"], "id", "stamp"],
              [["harbour"], ["said-to"], "id"]],
    "fields": {"latest": "stamp", "replies": "count", "where": "id",
               "seen": "time", "digest": "hex", "kind": ["channel", "thread"]}}}"#;

const CHANNEL: &str = "threads/harbour/channels/C0123ABCD";
const THREAD: &str = "threads/harbour/channels/C0123ABCD/1796497200.000200";

/// The sources `text` says, as the table's `sources` holds them.
fn sources(text: &str) -> Result<Sources, String> {
    serde_json::from_str::<Named<Written>>(text)
        .map_err(|error| error.to_string())
        .and_then(Sources::written)
}

fn threads() -> Sources {
    sources(THREADS).expect("a table within its bounds")
}

/// What a line of `unit` holding `fields` is read as.
fn fields(unit: &str, fields: &Value) -> Result<Fields, String> {
    threads()
        .said("threads", &json!({"unit": unit, "fields": fields}))
        .map(|(said, _)| said.fields)
}

/// The table's `sources` saying one source `name` with `units` and
/// `fields`.
fn one(name: &str, units: &Value, fields: &Value) -> String {
    json!({name: {"units": units, "fields": fields}}).to_string()
}

/// `count` things by name, each `what`: `a`, `b` and on, then `aa`.
fn many(count: usize, what: &Value) -> Value {
    let named = (0..count).map(|at| {
        let letter = char::from(b'a' + u8::try_from(at % 26).expect("a letter"));
        let name: String = std::iter::repeat_n(letter, at / 26 + 1).collect();
        (name, what.clone())
    });
    Value::Object(named.collect())
}

#[test]
fn a_line_of_a_said_source_is_held_by_the_kinds_its_table_names() {
    let (said, left_out) = threads()
        .said(
            "threads",
            &json!({"unit": THREAD, "fields": {
                "latest": "1796497260.000300", "replies": 12, "where": "C0123ABCD",
                "seen": "2026-12-05T20:00:00.25Z", "kind": "thread",
                "digest": "0bc687f08f4940df609ab8bb4776c364fc4bae7e",
            }}),
        )
        .expect("each field is one of the source's");
    assert_eq!(left_out, Vec::<String>::new(), "none is left out");
    assert_eq!(said.unit.to_string(), THREAD);
    assert!(!said.ends, "nothing of a said source is over");
    let held = |field: &str| said.fields[field].clone();
    assert_eq!(held("latest"), ["1796497260.000300"], "a stamp as said");
    assert_eq!(held("replies"), ["12"], "a count as its digits");
    assert_eq!(held("where"), ["C0123ABCD"], "an id as said");
    assert_eq!(
        held("seen"),
        ["2026-12-05T20:00:00Z"],
        "a time to the second"
    );
    assert_eq!(held("kind"), ["thread"], "a word of the table's list");
    assert_eq!(said.fields.len(), 6, "and every field said");
    assert_eq!(
        fields(CHANNEL, &json!({"replies": "7"})),
        Ok(Fields::from([("replies".to_owned(), vec!["7".to_owned()])])),
        "a count is a number or its digits, and a line needn't say every field"
    );
    assert_eq!(
        fields(CHANNEL, &json!({})),
        Ok(Fields::new()),
        "nor any of them"
    );
    assert!(threads().says("threads"), "the table says its source");
    assert!(!threads().says("vault"), "and no other");
}

#[test]
fn a_line_holding_nothing_its_source_could_hold_is_refused_and_no_value_is_said_back() {
    let secret = "a-secret-nobody-says-back";
    for (unsound, why) in [
        (json!({"title": secret}), "threads has no field title"),
        (
            json!({"text": secret, "title": secret}),
            "threads has no field text",
        ),
        (
            json!({"Latest": "1.2"}),
            "threads has no field one that no field is named by",
        ),
        (
            json!({"latest": secret}),
            "the field latest of threads holds a stamp",
        ),
        (
            json!({"latest": 1.5}),
            "the field latest of threads holds a stamp",
        ),
        (
            json!({"latest": "1796497260"}),
            "the field latest of threads holds a stamp",
        ),
        (
            json!({"latest": "1.2.3"}),
            "the field latest of threads holds a stamp",
        ),
        (
            json!({"latest": "1234567890123456789012345.67890"}),
            "the field latest of threads holds a stamp",
        ),
        (
            json!({"replies": -1}),
            "the field replies of threads holds a count",
        ),
        (
            json!({"replies": "1234567890"}),
            "the field replies of threads holds a count",
        ),
        (
            json!({"replies": [3]}),
            "the field replies of threads holds a count",
        ),
        (
            json!({"where": "c0123abcd"}),
            "the field where of threads holds an id",
        ),
        (
            json!({"where": "C0123.ABCD"}),
            "the field where of threads holds an id",
        ),
        (
            json!({"where": "-C0123"}),
            "the field where of threads holds an id",
        ),
        (
            json!({"where": "C".repeat(33)}),
            "the field where of threads holds an id",
        ),
        (
            json!({"seen": "yesterday"}),
            "the field seen of threads holds a time",
        ),
        (
            json!({"digest": "0BC687F"}),
            "the field digest of threads holds 7 to 64",
        ),
        (
            json!({"kind": "dock"}),
            "the field kind of threads holds one of channel, thread",
        ),
        (
            json!({"kind": ["channel"]}),
            "the field kind of threads holds one of channel, thread",
        ),
    ] {
        let refused = fields(CHANNEL, &unsound).expect_err("none of its source's");
        assert!(refused.contains(why), "{unsound} says why: {refused}");
        // A word the table itself lists is the table's to say.
        let listed = |value: &String| ["channel", "thread"].contains(&&value[..]);
        for value in leaves(&unsound).into_iter().filter(|value| !listed(value)) {
            assert!(
                !refused.contains(&value),
                "and never the value {value}: {refused}"
            );
        }
    }
}

/// Each value `said` holds, however deep, as a refusal would say it
/// back.
fn leaves(said: &Value) -> Vec<String> {
    match said {
        Value::Object(named) => named.values().flat_map(leaves).collect(),
        Value::Array(listed) => listed.iter().flat_map(leaves).collect(),
        Value::String(text) => vec![text.clone()],
        other => vec![other.to_string()],
    }
}

#[test]
fn a_kind_holds_up_to_its_bound_and_nothing_past_it() {
    let word = Kind::Words(BTreeSet::from(["channel".to_owned()]));
    let stamp = |whole: usize| json!(format!("{}.1", "1".repeat(whole)));
    for (kind, most, past) in [
        (Kind::Count, json!(999_999_999), json!(1_000_000_000)),
        (Kind::Count, json!("999999999"), json!("1000000000")),
        (Kind::Count, json!(0), json!(-1)),
        (Kind::Stamp, stamp(28), stamp(29)),
        (Kind::Hex, json!("a".repeat(64)), json!("a".repeat(65))),
        (Kind::Hex, json!("a".repeat(7)), json!("a".repeat(6))),
        (Kind::Id, json!("C".repeat(32)), json!("C".repeat(33))),
        (Kind::Id, json!("7"), json!("")),
        (
            Kind::Time,
            json!("0000-01-01T00:00:00Z"),
            json!("-000001-12-31T23:59:59Z"),
        ),
        (
            Kind::Time,
            json!("9999-12-30T00:00:00Z"),
            json!("2026-12-05T20:00:00+00:00"),
        ),
        (word, json!("channel"), json!("channels")),
    ] {
        let held = kind
            .held(&most)
            .unwrap_or_else(|| panic!("{kind} holds {most}"));
        assert!(
            crate::sense::is_value(&held),
            "{kind} holds {most} as a term's value is written: {held}"
        );
        assert_eq!(kind.held(&past), None, "{kind} holds {past}");
    }
}

#[test]
fn a_line_that_is_no_line_of_its_source_is_refused_and_no_value_is_said_back() {
    let secret = "a-secret-nobody-says-back";
    let threads = threads();
    for (line, why) in [
        (json!([CHANNEL]), "a line is an object"),
        (
            json!({"unit": CHANNEL, "refused": "it timed out"}),
            "its reader couldn't read the unit",
        ),
        (
            json!({"unit": CHANNEL, "fields": {}, "ends": false}),
            "a line of threads holds unit and fields, not ends",
        ),
        (
            json!({"unit": CHANNEL, "fields": {}, "Said By": secret}),
            "not one that no field is named by",
        ),
        (json!({"fields": {}}), "a line names its unit"),
        (
            json!({"unit": CHANNEL, "fields": "none"}),
            "a line holds its fields as an object",
        ),
    ] {
        let refused = threads.said("threads", &line).expect_err("no line");
        assert!(refused.contains(why), "{line} says why: {refused}");
        assert!(!refused.contains(secret), "and no value: {refused}");
    }
    assert_eq!(
        threads.said("vault", &json!({"unit": "vault/a/1", "fields": {}})),
        Err("this machine's table says no such source".to_owned()),
        "a line of a source the table doesn't say is none"
    );
}

#[test]
fn a_unit_is_held_level_by_level_to_a_shape_its_table_says() {
    for sound in [
        CHANNEL,
        THREAD,
        "threads/harbour/said-to/U0123ABCD",
        "threads/harbour/channels/0AB",
    ] {
        assert_eq!(fields(sound, &json!({})), Ok(Fields::new()), "{sound}");
    }
    for (unsound, what) in [
        (
            "threads/harbour/channels/0_A-B",
            "an id parted as words are",
        ),
        ("threads/harbour/channels", "one above a shape"),
        ("threads/harbour", "a workspace alone"),
        ("threads/quay/channels/C0123ABCD", "a word not in the list"),
        ("threads/harbour/halls/C0123ABCD", "a second word not in it"),
        ("threads/harbour/channels/general", "a lowercase id"),
        ("threads/harbour/channels/C0123.ABCD", "an id holding a dot"),
        (
            "threads/harbour/channels/_C0123",
            "an id opening with neither",
        ),
        (
            "threads/harbour/channels/C0123ABCD/C0123ABCD",
            "an id where a stamp goes",
        ),
        (
            "threads/harbour/channels/C0123ABCD/1796497200",
            "a stamp with no dot",
        ),
        (
            "threads/harbour/channels/C0123ABCD/1796497200.000200/1",
            "one beneath a shape",
        ),
        (
            "threads/harbour/said-to/U0123ABCD/1796497200.000200",
            "a stamp beneath a shape that ends",
        ),
        ("changes/harbour/channels/C0123ABCD", "another source's"),
    ] {
        let refused = fields(unsound, &json!({})).expect_err("no unit of its source");
        assert!(
            refused.contains("is of a unit shaped as this machine's table says"),
            "{what}: {refused}"
        );
    }
}

#[test]
fn a_table_says_no_name_a_receptor_could_never_be_of() {
    let shape = json!([[["harbour"], "id"]]);
    let field = json!({"latest": "stamp"});
    for name in ["sensed", "mycelium", "node"] {
        let refused = sources(&one(name, &shape, &field)).expect_err("no source's name");
        assert_eq!(
            refused,
            format!(
                "`sources` says {name}, which no receptor can be of: it is where what cells \
                 are told rests, or a name the node itself speaks as"
            )
        );
    }
    assert!(
        sources(&one("slack", &shape, &field)).is_ok(),
        "a source one of the seven receptors is of may be said: that receptor then reads \
         for cells too"
    );
}

#[test]
fn a_table_past_its_bounds_is_refused_whole() {
    let shape = json!([[["harbour"], "id"]]);
    let field = json!({"latest": "stamp"});
    let within = one("threads", &shape, &field);
    assert!(sources(&within).is_ok(), "a small table is taken");
    let source = json!({"units": shape, "fields": field});
    assert!(
        sources(&many(MOST_SOURCES, &source).to_string()).is_ok(),
        "as is one of the most sources"
    );
    let words = |count: usize| -> Value {
        let named = many(count, &json!(null));
        Value::Array(
            named
                .as_object()
                .expect("named")
                .keys()
                .map(|w| json!(w))
                .collect(),
        )
    };
    for (text, why) in [
        (
            many(MOST_SOURCES + 1, &source).to_string(),
            "says 17 sources, and at most 16 are taken",
        ),
        (
            one("threads", &json!([]), &field),
            "threads has 1 to 8 shapes of unit, not 0",
        ),
        (
            one(
                "threads",
                &json!(vec![json!([["harbour"], "id"]); 9]),
                &field,
            ),
            "threads has 1 to 8 shapes of unit, not 9",
        ),
        (
            one("threads", &json!([[]]), &field),
            "unit 1 of threads has 1 to 8 levels, not 0",
        ),
        (
            one(
                "threads",
                &json!([[["harbour"], "id"], vec!["id"; 9]]),
                &field,
            ),
            "unit 2 of threads has 1 to 8 levels, not 9",
        ),
        (
            one("threads", &shape, &json!({})),
            "threads has 1 to 16 fields, not 0",
        ),
        (
            one("threads", &shape, &many(MOST_FIELDS + 1, &json!("count"))),
            "threads has 1 to 16 fields, not 17",
        ),
        (
            one("threads", &shape, &json!({"kind": words(MOST_WORDS + 1)})),
            "the field kind of threads is of no kind",
        ),
        (
            one("threads", &shape, &json!({"kind": []})),
            "the field kind of threads is of no kind",
        ),
        (
            one("threads", &json!([[words(MOST_WORDS + 1), "id"]]), &field),
            "unit 1 of threads holds a level that is neither",
        ),
        (
            one("threads", &json!([[[], "id"]]), &field),
            "unit 1 of threads holds a level that is neither",
        ),
    ] {
        let refused = sources(&text).expect_err("a table past a bound");
        assert!(refused.contains(why), "{text} says why: {refused}");
    }
    assert!(
        sources(&one("threads", &shape, &many(MOST_FIELDS, &json!("count")))).is_ok(),
        "the most fields are taken"
    );
    let deepest = json!(vec![json!(vec!["id"; 8]); MOST_SHAPES]);
    assert!(
        sources(&one("threads", &deepest, &field)).is_ok(),
        "as are the most shapes, each of the most levels"
    );
    assert!(
        sources(&one(
            "threads",
            &json!([[words(MOST_WORDS), "id"]]),
            &json!({"kind": words(MOST_WORDS)})
        ))
        .is_ok(),
        "and the most words"
    );
}

#[test]
fn a_table_names_its_sources_fields_and_words_as_a_sense_writes_them() {
    let shape = json!([[["harbour"], "id"]]);
    let field = json!({"latest": "stamp"});
    for (text, why) in [
        (
            one("Threads", &shape, &field),
            "source 1 of `sources` is named by none",
        ),
        (
            one("threads2", &shape, &field),
            "source 1 of `sources` is named by none",
        ),
        (
            one("averyveryverylongsource", &shape, &field),
            "source 1 of `sources` is named by none",
        ),
        (
            one("changes", &shape, &field),
            "says changes, which is the node's own",
        ),
        (
            r#"{"threads": {"units": [[["harbour"], "id"]], "fields": {"latest": "stamp"}},
                "threads": {"units": [[["quay"], "id"]], "fields": {"latest": "count"}}}"#
                .to_owned(),
            "`sources` says threads twice",
        ),
        (
            r#"{"threads": {"units": [[["harbour"], "id"]],
                "fields": {"latest": "stamp", "latest": "count"}}}"#
                .to_owned(),
            "threads says the field latest twice",
        ),
        (
            one("threads", &shape, &json!({"Latest": "stamp"})),
            "field 1 of threads is named by none",
        ),
        (
            one("threads", &shape, &json!({"reply_count": "count"})),
            "field 1 of threads is named by none",
        ),
        (
            one("threads", &shape, &json!({"on": "count"})),
            "field 1 of threads is named by none",
        ),
        (
            one("threads", &shape, &json!({"kind": ["Channel"]})),
            "the field kind of threads is of no kind",
        ),
        (
            one("threads", &shape, &json!({"kind": ["a channel"]})),
            "the field kind of threads is of no kind",
        ),
        (
            one("threads", &shape, &json!({"kind": ["channel", "channel"]})),
            "the field kind of threads is of no kind",
        ),
        (
            one("threads", &shape, &json!({"kind": ["channel", 7]})),
            "the field kind of threads is of no kind",
        ),
        (
            one("threads", &json!([[["Harbour"], "id"]]), &field),
            "unit 1 of threads holds a level that is neither",
        ),
        (
            one("threads", &json!([[["-harbour"], "id"]]), &field),
            "unit 1 of threads holds a level that is neither",
        ),
        (
            one("threads", &json!([[["h".repeat(33)], "id"]]), &field),
            "unit 1 of threads holds a level that is neither",
        ),
        (
            r#"{"threads": {"units": [[["harbour"], "id"]], "fields": {"latest": "stamp"},
                "reader": "/bin/sh"}}"#
                .to_owned(),
            "unknown field `reader`",
        ),
        (
            r#"{"threads": {"fields": {"latest": "stamp"}}}"#.to_owned(),
            "missing field `units`",
        ),
        (r#"["threads"]"#.to_owned(), "things by name"),
    ] {
        let refused = sources(&text).expect_err("a table naming what none is named by");
        assert!(refused.contains(why), "{text} says why: {refused}");
    }
}

#[test]
fn a_kind_is_one_this_build_has_and_never_a_pattern_the_table_gives() {
    let shape = json!([[["harbour"], "id"]]);
    for kind in ["count", "time", "stamp", "hex", "id"] {
        let text = one("threads", &shape, &json!({"held": kind}));
        assert!(sources(&text).is_ok(), "{kind} is a kind of this build");
    }
    for unknown in [
        json!("text"),
        json!("string"),
        json!("words"),
        json!("any"),
        json!("[a-z]+"),
        json!(".*"),
        json!("Count"),
        json!({"pattern": ".*"}),
        json!({"kind": "id", "longest": 4096}),
        json!(7),
        json!(null),
    ] {
        let text = one("threads", &shape, &json!({"held": unknown}));
        let refused = sources(&text).expect_err("a kind this build has none of");
        assert!(
            refused.contains("the field held of threads is of no kind"),
            "{unknown}: {refused}"
        );
    }
    for level in [
        json!("count"),
        json!("time"),
        json!("hex"),
        json!("[A-Z]+"),
        json!({"pattern": ".*"}),
    ] {
        let text = one(
            "threads",
            &json!([[["harbour"], level]]),
            &json!({"held": "id"}),
        );
        let refused = sources(&text).expect_err("a level this build has none of");
        assert!(
            refused.contains("unit 1 of threads holds a level that is neither"),
            "{level}: {refused}"
        );
    }
}

#[test]
fn no_kind_holds_words_a_person_wrote() {
    // Whatever a table names a field's kind, a reader can't say a
    // sentence through it: none holds a space, and the only lowercase
    // letters held are hex's or a word the table itself listed.
    let kinds = [
        Kind::Count,
        Kind::Time,
        Kind::Stamp,
        Kind::Hex,
        Kind::Id,
        Kind::Words(BTreeSet::from(["channel".to_owned(), "thread".to_owned()])),
    ];
    for kind in &kinds {
        for prose in [
            "ship it at noon",
            "ship-it-at-noon",
            "shipitatnoon",
            "Ship It",
            "SHIP IT",
            "SHIP-IT-AT-NOON",
            "SHIP_IT_AT_NOON",
            "SHIP.IT",
            "channel thread",
            "channels",
            "",
            " ",
            "12 34",
            "1.2 ",
            "deadbeef cafe",
            "héllo",
            "a\nb",
        ] {
            assert_eq!(kind.held(&json!(prose)), None, "{kind} holds {prose:?}");
        }
    }
    // What is left a reader to choose: an id is one run of capitals
    // and digits, which names a thing and parts no word from the next.
    assert_eq!(
        Kind::Id.held(&json!("SHIPITATNOON")),
        Some("SHIPITATNOON".to_owned()),
        "one run of capitals is an id, the most of a reader's own a kind holds"
    );
    let said = [
        (&kinds[0], json!(1_234)),
        (&kinds[1], json!("2026-12-05T20:00:00Z")),
        (&kinds[2], json!("1796497200.000200")),
        (&kinds[3], json!("0bc687f")),
        (&kinds[4], json!("C0123ABCD")),
        (&kinds[5], json!("thread")),
    ];
    for (kind, value) in said {
        let held = kind.held(&value).expect("a value of its kind");
        assert!(
            crate::sense::is_value(&held),
            "{kind} is held as a term's value is written: {held}"
        );
    }
}

#[test]
fn a_sense_its_source_can_never_answer_is_told_so() {
    let threads = threads();
    let answers = |said: &str| threads.answers(&Sense::parse(said).expect("a sense"));
    for sound in [
        "threads/harbour".to_owned(),
        "threads/harbour/channels".to_owned(),
        CHANNEL.to_owned(),
        THREAD.to_owned(),
        format!("{THREAD} on=latest,replies"),
        format!("{CHANNEL} kind=thread,nothing"),
        format!("{CHANNEL} replies=0"),
        format!("{CHANNEL} where=C0123ABCD"),
    ] {
        assert_eq!(answers(&sound), Some(Ok(())), "{sound}");
    }
    for (unsound, why) in [
        ("threads/quay".to_owned(), "threads holds no such unit"),
        (
            "threads/harbour/channels/general".to_owned(),
            "threads holds no such unit",
        ),
        (format!("{THREAD}/1"), "threads holds no such unit"),
        (format!("{CHANNEL} on=title"), "threads has no field title"),
        (format!("{CHANNEL} text=hello"), "threads has no field text"),
        (
            format!("{CHANNEL} kind=dock"),
            "the field kind of threads holds one of channel, thread, and its term names none",
        ),
        (
            format!("{CHANNEL} replies=many"),
            "the field replies of threads holds a count, and its term names none",
        ),
        (
            format!("{CHANNEL} replies=007"),
            "the field replies of threads holds a count, and its term names none",
        ),
    ] {
        let refused = answers(&unsound)
            .expect("a source the table says")
            .expect_err("none it answers");
        assert!(refused.contains(why), "{unsound}: {refused}");
    }
    assert_eq!(
        answers("vault/pages/12"),
        None,
        "a source the table doesn't say is none it knows the fields of"
    );
}

#[test]
fn what_rested_is_kept_only_where_the_table_would_still_take_it() {
    let threads = threads();
    let line = json!({"unit": THREAD, "fields": {"latest": "1796497260.000300", "replies": "12"}});
    let said = rested(line.as_object().expect("a line")).expect("read by its shape");
    assert_eq!(said.unit.to_string(), THREAD);
    assert!(
        threads.keeps(&said.unit, &said.fields),
        "one its source left"
    );
    for (unkept, what) in [
        (
            json!({"unit": THREAD, "fields": {"title": "hello"}}),
            "a field its source has none of",
        ),
        (
            json!({"unit": THREAD, "fields": {"replies": "007"}}),
            "a count not held as one is",
        ),
        (
            json!({"unit": "threads/harbour/channels/general", "fields": {}}),
            "a unit of no shape",
        ),
        (
            json!({"unit": "vault/pages/12", "fields": {}}),
            "a source the table doesn't say",
        ),
    ] {
        let said = rested(unkept.as_object().expect("a line")).expect("read by its shape");
        assert!(!threads.keeps(&said.unit, &said.fields), "{what}");
    }
    for (unread, what) in [
        (
            json!({"unit": THREAD, "fields": {"latest": "a b"}}),
            "a value no term could name",
        ),
        (
            json!({"unit": THREAD, "fields": {"latest": ["1.2"]}}),
            "a list",
        ),
        (
            json!({"unit": THREAD, "fields": {"La test": "1.2"}}),
            "a field no key names",
        ),
        (
            json!({"unit": "changes/git.example/jsama/tern/12", "fields": {}}),
            "a change, which is read as the node's own source is",
        ),
        (json!({"unit": THREAD}), "one with no fields"),
    ] {
        assert_eq!(rested(unread.as_object().expect("a line")), None, "{what}");
    }
}
