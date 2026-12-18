//! The tests of how each key of a machine's record that another
//! node may say in a shape this build doesn't know is read: a word
//! this build knows is kept, and one past reading, one shaped as the
//! map `serde_json` hands a word's text under, or one in another
//! shape costs the record only itself, from text, from a reader that
//! held the record whole first and from a value.

use serde_json::{Value, json};

use super::hears_a_word_of_any_shape::{NAME, kept_alone, named, said_alone};
use super::says_what_it_was_built_from::held_first;
use crate::facts::Machine;

/// The keys a record keeps as they were said, whatever their shape.
const KEPT_AS_SAID: [&str; 2] = ["updated", "taken"];

/// The keys a record reads into a shape of its own.
const TYPED: [&str; 7] = [
    "accelerators",
    "declared",
    "disk_band",
    "health",
    "reached",
    "work_disk",
    "stops_and_starts",
];

/// What each reader of a record keeps under `key` where the record
/// says `word` there and no other word under that key: read from
/// text, under each reader that holds the record whole first, and
/// from a value, one the one reader made of the text, since
/// `serde_json` makes a value of a map of that name by reading the
/// text under it. It fails where the word costs any of them the
/// record.
pub(super) fn kept_by_each(key: &str, word: &str) -> Vec<(&'static str, Value)> {
    let record = said_alone(key, word);
    let mut kept = vec![("text", kept_alone(key, word))];
    for (reader, read) in held_first(&record) {
        let machine =
            read.unwrap_or_else(|why| panic!("{word} as {key} under {reader} costs it: {why}"));
        assert_eq!(machine.name, "tern", "the rest of the record with it");
        kept.push((
            reader,
            serde_json::to_value(machine).expect("a record")[key].clone(),
        ));
    }
    let mut text = serde_json::Deserializer::from_str(&record);
    let value = crate::heard::word(&mut text).expect("a record's text");
    let machine: Machine = serde_json::from_value(value)
        .unwrap_or_else(|why| panic!("{word} as {key} from a value costs it: {why}"));
    kept.push((
        "a value",
        serde_json::to_value(machine).expect("a record")[key].clone(),
    ));
    kept
}

/// The record of a machine that says `word` under `key`, read from
/// text and said again.
fn said_again(key: &str, word: &str) -> Value {
    let machine: Machine = serde_json::from_str(&said_alone(key, word))
        .unwrap_or_else(|why| panic!("{word} as {key} costs the record: {why}"));
    serde_json::to_value(machine).expect("a record")
}

// A word past reading, a number past any counted or a word nested
// deeper than is read, costs a record read from text only itself
// under the keys a record keeps as said and the ones it reads into a
// shape of its own: each reads as it does where null is said. A
// list of accelerators that holds such a word is past reading
// whole, where one whose kind is null is left out and the log told.
#[test]
fn a_word_past_reading_under_a_kept_or_a_typed_key_costs_a_record_only_itself() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for key in KEPT_AS_SAID.into_iter().chain(TYPED) {
        let nothing = kept_alone(key, "null");
        for word in ["1e999", deep.as_str()] {
            assert_eq!(kept_alone(key, word), nothing, "{word:.20} as {key}");
        }
    }
    for key in KEPT_AS_SAID {
        let again = said_again(key, "1e999");
        assert_eq!(again.get(key), None, "{key} past reading is not said again");
    }
    let told = || -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.starts_with("an accelerator's kind was said as"))
            .collect()
    };
    assert_eq!(
        kept_alone("accelerators", "[{\"kind\":1e999,\"driver\":\"xe\"}]"),
        Value::Null,
        "a list that holds a kind past reading is past reading whole"
    );
    assert!(
        told().is_empty(),
        "and nothing is told of a kind: {:?}",
        told()
    );
    assert_eq!(
        kept_alone("accelerators", "[{\"kind\":null,\"driver\":\"xe\"}]"),
        json!([]),
        "an accelerator whose kind is null is left out"
    );
    assert_eq!(
        told(),
        [
            "an accelerator's kind was said as nothing, which this build doesn't know and \
             is left out"
        ],
        "and the log is told of it"
    );
}

// A word shaped as the map `serde_json` hands a word's text under
// costs no reader its record under those keys. A key kept as said
// reads it as none said, over a count and over text, and never as
// the word the text would be; a typed key reads it as none said;
// and an accelerator's kind so shaped is left out, never read as
// the kind its text names.
#[test]
fn a_word_under_the_private_name_costs_no_record_under_a_kept_or_a_typed_key() {
    let text = json!({NAME: "{\"step\":1}"}).to_string();
    for key in KEPT_AS_SAID {
        for word in [named("5"), text.clone()] {
            for (reader, kept) in kept_by_each(key, &word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
            }
        }
    }
    for key in TYPED {
        for word in [named("5"), named("\"filling\"")] {
            for (reader, kept) in kept_by_each(key, &word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
            }
        }
    }
    let kind = format!(
        "[{{\"kind\":{},\"driver\":\"xe\"}}]",
        named("\"\\\"gpu\\\"\"")
    );
    for (reader, kept) in kept_by_each("accelerators", &kind) {
        assert_eq!(kept, json!([]), "a kind under that name, from {reader}");
    }
}

// A record says a kept word again, so one that is or holds a map of
// the private name, however deep, is none said: said again, it
// would cost a reader that takes a record with `serde_json`'s own
// reader of a value its whole answer. What the record says again is
// read by that reader, and a word that holds no such map is said
// again as it was.
#[test]
fn a_kept_word_that_holds_the_private_name_is_passed_on_to_no_reader() {
    let within = format!("{{\"step\":[{{\"why\":{}}}]}}", named("5"));
    let listed = format!("[7,{}]", named("\"x\""));
    for key in KEPT_AS_SAID {
        for word in [named("5"), named("\"{}\""), within.clone(), listed.clone()] {
            let again = said_again(key, &word);
            assert_eq!(again.get(key), None, "{word} as {key} is not said again");
            let read = serde_json::from_str::<Value>(&again.to_string());
            assert_eq!(
                read.map_err(|why| why.to_string()),
                Ok(again),
                "the record said again of {word} as {key}, by the library's own reader"
            );
        }
        let plain = "{\"step\":[{\"why\":5}]}";
        let again = said_again(key, plain);
        assert_eq!(
            again.get(key),
            Some(&json!({"step": [{"why": 5}]})),
            "{key} that holds no such map is said again as it was"
        );
    }
}

// What a machine reaches is said again by its record, so a network
// said under the private name is left out, as is one said with no
// yes or no: the rest is kept under every reader, the log is told
// once, and what the record says again is read by the library's
// own reader of a value, which fails on a record that still holds a
// map that opens with that name. What is no map is none said, and
// the log is told of that by its shape alone, text as text and never
// by its words; the name alone over the text of a map names no
// network; and a word of networks alone tells the log nothing.
#[test]
fn a_network_under_the_private_name_or_with_no_yes_or_no_is_left_out_alone() {
    let still = format!("{{\"reached\":{{\"{NAME}\":true}}}}");
    let read = serde_json::from_str::<Value>(&still).map_err(|why| why.to_string());
    assert!(
        read.is_err(),
        "the library's own reader reads a map that opens with the name: {read:?}"
    );
    let told = || -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.starts_with("what a machine reaches was said as"))
            .collect()
    };
    let good = "{\"home\":true,\"office\":false}";
    for (word, whole) in [
        (good, json!({"home": true, "office": false})),
        ("{}", Value::Null),
    ] {
        for (reader, kept) in kept_by_each("reached", word) {
            assert_eq!(kept, whole, "{word} read from {reader}");
        }
    }
    assert!(
        told().is_empty(),
        "a word of networks alone tells the log nothing: {:?}",
        told()
    );
    let word = format!("{{\"{NAME}\":true,\"home\":true,\"lab\":7,\"office\":false}}");
    for (reader, kept) in kept_by_each("reached", &word) {
        assert_eq!(
            kept,
            json!({"home": true, "office": false}),
            "{word} read from {reader}"
        );
    }
    let again = said_again("reached", &word);
    let read = serde_json::from_str::<Value>(&again.to_string());
    assert_eq!(
        read.map_err(|why| why.to_string()),
        Ok(again),
        "the record said again of {word}, by the library's own reader"
    );
    let named = "what a machine reaches was said as a network under the name one library \
                 keeps for a word's own text, which this build doesn't know and reads without it";
    let left_out = "what a machine reaches was said as a network with no yes or no, which this \
                    build doesn't know and reads without it";
    assert_eq!(
        told(),
        [named, left_out],
        "the log is told once of each thing left out, by what it was"
    );
    for (reader, kept) in kept_by_each("reached", "7") {
        assert_eq!(kept, Value::Null, "a count read from {reader}");
    }
    let no_map = "what a machine reaches was said as a number, which this build doesn't know \
                  and reads as none said";
    assert_eq!(
        told(),
        [named, left_out, no_map],
        "and once of what is no map"
    );
    for word in ["\"home\"", "\"lab\""] {
        for (reader, kept) in kept_by_each("reached", word) {
            assert_eq!(kept, Value::Null, "the text {word} read from {reader}");
        }
    }
    let text = "what a machine reaches was said as text, which this build doesn't know and \
                reads as none said";
    assert_eq!(
        told(),
        [named, left_out, no_map, text],
        "text is told once as text, whatever its words"
    );
    let lone = json!({NAME: "{\"home\":true}"}).to_string();
    for (reader, kept) in kept_by_each("reached", &lone) {
        assert_eq!(
            kept,
            Value::Null,
            "the name over a map's text read from {reader}"
        );
    }
}

// A word told by its shape is told on a list of its own: nine
// shapes, more than an hour's lines of states unknown here, are
// each told, and leave eight such states their lines.
#[test]
fn a_word_told_by_its_shape_spends_no_line_a_state_unknown_here_is_told_by() {
    let told = |opens: &str| {
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.starts_with(opens)).count()
    };
    for word in ["7", "\"cove\"", "[7]", "true"] {
        kept_alone("reached", word);
    }
    for word in ["7", "\"full\"", "[7]", "true", "{}"] {
        kept_alone("work_disk", word);
    }
    assert_eq!(
        told("what a machine reaches was said as") + told("a machine's work disk was said as"),
        9,
        "four shapes of what is reached and five of a work disk are each told"
    );
    for at in 0..8 {
        kept_alone("state", &format!("\"later{at}\""));
    }
    assert_eq!(
        told("a machine's state was said as"),
        8,
        "eight states unknown here are each told after nine shapes were"
    );
}

// A list of accelerators that holds one in no shape of one is none
// said whole, and the log is told of no kind left out of it: each
// is judged for its shape before any is told of.
#[test]
fn accelerators_read_as_none_said_tell_of_no_kind_left_out_of_them() {
    let word = "[{\"kind\":\"later\",\"driver\":\"xe\"},7]";
    assert_eq!(
        kept_alone("accelerators", word),
        Value::Null,
        "a list that holds a count is read as accelerators"
    );
    let told = crate::lines::said_holding("an accelerator's kind was said as");
    assert!(
        told.is_empty(),
        "the log is told of a kind left out of a list read as none said: {told:?}"
    );
}

// A record says what its machine reaches again, so it keeps no more
// of it than 64 networks, the first by name, each named in 64 bytes
// at most: the rest is left out under every reader, and the log is
// told once.
#[test]
fn no_more_networks_are_kept_than_a_record_is_to_say_again() {
    let name = |at: usize| format!("net{at:03}");
    let many: Vec<String> = (0..65).map(|at| format!("\"{}\":true", name(at))).collect();
    let word = format!("{{{}}}", many.join(","));
    for (reader, kept) in kept_by_each("reached", &word) {
        let kept = kept.as_object().expect("networks").clone();
        assert_eq!(kept.len(), 64, "65 networks read from {reader}");
        assert!(
            kept.contains_key(&name(63)),
            "the 64th by name is left out, read from {reader}"
        );
        assert!(
            !kept.contains_key(&name(64)),
            "the 65th by name is kept, read from {reader}"
        );
    }
    let (fits, long) = ("n".repeat(64), "n".repeat(65));
    let word = format!("{{\"{fits}\":true,\"{long}\":false}}");
    for (reader, kept) in kept_by_each("reached", &word) {
        assert_eq!(
            kept,
            json!({fits.clone(): true}),
            "a name of 65 bytes beside one of 64, read from {reader}"
        );
    }
    let told: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.starts_with("what a machine reaches was said as"))
        .collect();
    assert_eq!(
        told,
        [
            "what a machine reaches was said as more than 64 networks, which this build doesn't \
             know and reads the first 64 by name",
            "what a machine reaches was said as a network named in more than 64 bytes, which \
             this build doesn't know and reads without it"
        ],
        "the log is told once of what was left out"
    );
}

// A network said with a number past any counted makes what a
// machine reaches past reading whole, where the record is read
// from text: none of it is kept, a network said well beside it
// among them, the record is kept and the log is told.
#[test]
fn a_network_past_reading_costs_all_that_is_reached_and_no_record() {
    assert_eq!(
        kept_alone("reached", "{\"home\":true,\"lab\":1e999}"),
        Value::Null,
        "a good network beside one past reading"
    );
    let told: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.starts_with("what a machine reaches was said as"))
        .collect();
    assert_eq!(
        told,
        [
            "what a machine reaches was said as null or past reading, which this build \
             doesn't know and reads as none said"
        ],
        "the log is told of a word past reading"
    );
}

/// What a machine declares, with `more` said beside what each one
/// says.
fn declaring(more: &str) -> String {
    format!("{{\"reach\":[],\"outlives\":[],\"costs_money\":false,\"taints\":[]{more}}}")
}

// A record says what its machine declares again, each name and each
// probe of a kind unknown here as it was said. So one that is or
// holds a map of the private name, or whose lists and objects lie
// more than 64 deep, is none declared under every reader, and the
// record that says so again is read by the library's own reader of
// a value and by a machine's, 5 deep in an answer: a probe or an
// agent named by that name, a fence under it, a probe that is that
// name over text 127 deep, which a value's reader would read as the
// word, and a probe 120 deep. One whose lists and objects lie 64
// deep is kept whole, in a record read 63 deep in an answer.
#[test]
fn what_is_declared_is_none_declared_where_no_reader_takes_it_said_again() {
    let by_the_library = |text: &str| {
        serde_json::from_str::<Value>(text)
            .map(|_| ())
            .map_err(|why| why.to_string())
    };
    let probe = |said: &str| declaring(&format!(",\"probes\":{{\"vpn\":{said}}}"));
    let deep_text = serde_json::to_string(&nested(127)).expect("text");
    let none_declared = [
        (
            "a probe named by the private name",
            declaring(&format!(",\"probes\":{}", named("{\"connect\":\"h:1\"}"))),
        ),
        (
            "an agent named by the private name",
            declaring(&format!(",\"agents\":{}", named("\"pi\""))),
        ),
        (
            "an agent named by the private name over text that reads",
            declaring(&format!(",\"agents\":{}", named("\"7\""))),
        ),
        (
            "a fence under the private name",
            declaring(&format!(",\"fence\":{}", named("5"))),
        ),
        (
            "a probe that is the private name over text 127 deep",
            probe(&named(&deep_text)),
        ),
        ("a probe 120 deep", probe(&nested(120))),
        ("a probe 63 deep, the word 65", probe(&nested(63))),
    ];
    for (what, word) in &none_declared {
        for (reader, kept) in kept_by_each("declared", word) {
            assert_eq!(kept, Value::Null, "{what}, read from {reader}");
        }
        let again = said_again("declared", word).to_string();
        let answer = format!("{}{again}{}", "[".repeat(5), "]".repeat(5));
        assert_eq!(
            by_the_library(&answer),
            Ok(()),
            "the record said again of {what}, 5 deep in an answer"
        );
        let read = serde_json::from_str::<Machine>(&again);
        assert_eq!(
            read.map(|machine| machine.name)
                .map_err(|why| why.to_string()),
            Ok("tern".to_owned()),
            "the record said again of {what}, by a machine's reader"
        );
    }
    let word = probe(&nested(62));
    let whole: Value = serde_json::from_str(&word).expect("a word");
    for (reader, kept) in kept_by_each("declared", &word) {
        assert_eq!(kept, whole, "a word 64 deep, read from {reader}");
    }
    let again = said_again("declared", &word);
    let answer = format!("{}{again}{}", "[".repeat(62), "]".repeat(62));
    assert_eq!(
        by_the_library(&answer),
        Ok(()),
        "a record that declares 64 deep, 63 deep in an answer"
    );
}

/// Lists nested `deep`, the innermost empty.
fn nested(deep: usize) -> String {
    format!("{}{}", "[".repeat(deep), "]".repeat(deep))
}

/// Lists nested `deep`, the innermost holding a count.
fn counted(deep: usize) -> String {
    format!("{}7{}", "[".repeat(deep), "]".repeat(deep))
}

/// Maps nested `deep`, each the one word of the map that holds it,
/// the innermost empty.
fn mapped(deep: usize) -> String {
    let within = deep - 1;
    format!("{}{{}}{}", "{\"a\":".repeat(within), "}".repeat(within))
}

// A record says a kept word again inside what a node answers, and
// the library's reader of text takes values nested 127 deep and no
// deeper. The one reader gives each word a depth of its own, so a
// kept word is held to 64: one so deep is said again as it was, in
// a record that is read where it lies 63 deep in an answer, and one
// deeper is none said under every reader, of lists and of maps,
// whatever the innermost holds, nothing or a count.
#[test]
fn a_kept_word_nests_no_deeper_than_an_answer_that_says_it_again_is_read() {
    let by_the_library = |text: &str| {
        serde_json::from_str::<Value>(text)
            .map(|_| ())
            .map_err(|why| why.to_string())
    };
    assert_eq!(
        by_the_library(&nested(127)),
        Ok(()),
        "the library's reader of text takes 127 deep"
    );
    assert!(
        by_the_library(&nested(128)).is_err(),
        "the library's reader of text takes 128 deep, so the bound buys nothing"
    );
    for key in KEPT_AS_SAID {
        for of in [nested as fn(usize) -> String, mapped, counted] {
            let whole: Value = serde_json::from_str(&of(64)).expect("a word");
            for (reader, kept) in kept_by_each(key, &of(64)) {
                assert_eq!(kept, whole, "{key} nested 64 deep, read from {reader}");
            }
            let again = said_again(key, &of(64));
            let answer = format!("{}{again}{}", "[".repeat(62), "]".repeat(62));
            assert_eq!(
                by_the_library(&answer),
                Ok(()),
                "a record that says {key} 64 deep, 63 deep in an answer"
            );
            for (reader, kept) in kept_by_each(key, &of(65)) {
                assert_eq!(
                    kept,
                    Value::Null,
                    "{key} nested 65 deep, read from {reader}"
                );
            }
        }
    }
}

// A word in another shape than its key's is none said and costs the
// record nothing else: accelerators that are no list, or hold one
// that is no object, names no kind or names no driver in text; a
// band that is no text; a health that is no health; what it
// reaches that is no map, or names nothing with a yes or a no; a
// work disk that names no size or no free space as a count; a word
// of stopping and starting machines that names no instant it looked
// at.
#[test]
fn a_word_in_another_shape_under_a_typed_key_is_none_said_and_costs_no_record() {
    for (key, words) in [
        (
            "accelerators",
            &[
                "\"gpu\"",
                "7",
                "{\"kind\":\"gpu\",\"driver\":\"xe\"}",
                "[7]",
                "[{\"kind\":\"gpu\"}]",
                "[{\"driver\":\"xe\"}]",
                "[{\"kind\":\"gpu\",\"driver\":7}]",
                "[{\"kind\":\"gpu\",\"driver\":\"xe\"},{\"kind\":\"tpu\"}]",
            ][..],
        ),
        ("disk_band", &["7", "[\"filling\"]", "{}", "true"][..]),
        (
            "health",
            &["\"good\"", "7", "{\"health\":7}", "{\"parts\":{}}", "[]"][..],
        ),
        (
            "reached",
            &[
                "\"home\"",
                "7",
                "[\"home\"]",
                "{\"home\":7}",
                "{\"home\":\"yes\"}",
            ][..],
        ),
        (
            "work_disk",
            &[
                "\"full\"",
                "7",
                "[10,4]",
                "{\"size\":10}",
                "{\"size\":\"10\",\"free\":4}",
            ][..],
        ),
        (
            "stops_and_starts",
            &[
                "\"lately\"",
                "7",
                "[\"2026-12-15T15:00:00Z\"]",
                "{\"looked\":7}",
                "{\"looked\":\"soon\"}",
            ][..],
        ),
    ] {
        for word in words {
            for (reader, kept) in kept_by_each(key, word) {
                assert_eq!(kept, Value::Null, "{word} as {key} read from {reader}");
            }
        }
    }
}

/// Each key a record reads through the one reader of a heard word,
/// with a word of it that a record keeps.
pub(super) const KEYS: [(&str, &str); 19] = [
    (
        "declared",
        "{\"reach\":[],\"outlives\":[],\"costs_money\":false,\"taints\":[]}",
    ),
    ("made_by", "\"osprey\""),
    ("emptied_by", "\"osprey\""),
    ("here_mark", "{\"mark\":\"here\",\"written\":5}"),
    ("beside", "{\"ran\":3}"),
    ("talked", "{\"TERN01\":1}"),
    ("attended", "true"),
    ("keeps_unattended", "true"),
    ("takes_hyph", "true"),
    ("state", "\"ready\""),
    ("held_for", "\"agents\""),
    ("updated", "{\"step\":\"switched\"}"),
    ("taken", "{\"kind\":\"node\"}"),
    ("accelerators", "[{\"kind\":\"gpu\",\"driver\":\"xe\"}]"),
    ("disk_band", "\"filling\""),
    ("health", "{\"health\":\"good\"}"),
    ("reached", "{\"home\":true}"),
    ("work_disk", "{\"size\":10,\"free\":4}"),
    ("stops_and_starts", "{\"looked\":\"2026-12-15T15:00:00Z\"}"),
];

// A word this build knows is kept under each key the one reader
// reads, so a case that finds a word past reading read as null is
// finding it under a key the record reads.
#[test]
fn a_word_a_record_knows_is_kept_under_each_key_the_one_reader_reads() {
    for (key, word) in KEYS {
        let nothing = kept_alone(key, "null");
        for (reader, kept) in kept_by_each(key, word) {
            assert_ne!(kept, nothing, "{word} as {key} read from {reader}");
        }
    }
    assert_eq!(
        kept_alone("kit", "{\"path\":\"/kit\",\"tools\":[],\"made\":5}"),
        json!({"path": "/kit", "tools": [], "made": 5}),
        "a kit keeps when it was made"
    );
}

// A key a record keeps as said that says null says nothing: the
// record says no such key again, where it would say a word.
#[test]
fn a_key_kept_as_said_that_says_null_is_not_said_again() {
    for key in KEPT_AS_SAID {
        let again = said_again(key, "null");
        assert_eq!(again.get(key), None, "{key} said as null");
        let again = said_again(key, "7");
        assert_eq!(again.get(key), Some(&json!(7)), "{key} said as a word");
    }
}

// A record read from a value keeps a machine that says what built
// it under the private name: over text that is a word, and over a
// count, it names no commit and costs nothing else.
#[test]
fn a_word_under_the_private_name_costs_no_record_read_from_a_value() {
    let commit = json!({"commit": "0123456789abcdef0123456789abcdef01234567"}).to_string();
    for word in [json!({NAME: commit}).to_string(), named("5")] {
        for (reader, kept) in kept_by_each("built_from", &word) {
            assert_eq!(kept, Value::Null, "{word} read from {reader}");
        }
    }
}

// The one reader, asked of text, hands each plain word as the value
// `serde_json` reads it as: a count is a count and never a map, as
// it would be were numbers handed under a private name of their own.
#[test]
fn a_plain_word_read_from_text_is_the_value_it_is() {
    for word in [
        "7",
        "-7",
        "7.5",
        "true",
        "null",
        "\"x\"",
        "[7,\"x\"]",
        "{\"a\":7}",
    ] {
        let mut text = serde_json::Deserializer::from_str(word);
        let heard = crate::heard::word(&mut text).expect("a word is read");
        let whole: Value = serde_json::from_str(word).expect("a word");
        assert_eq!(heard, whole, "{word}");
    }
}

// The one reader, asked of text, hands a map of the private name as
// the object itself: alone, within a word and within a list, over
// text and over a count.
#[test]
fn a_map_of_the_private_name_read_from_text_is_the_object_itself() {
    for whole in [
        json!({NAME: "7"}),
        json!({NAME: 5}),
        json!({"more": {NAME: "7"}}),
        json!([{NAME: "7"}, {NAME: 5}]),
    ] {
        let word = whole.to_string();
        let mut text = serde_json::Deserializer::from_str(&word);
        let heard = crate::heard::word(&mut text).expect("a word is read");
        assert_eq!(heard, whole, "{word}");
    }
}

// A state past reading is told to the log by itself, before any null
// is said: one line, and a null after it tells no second.
#[test]
fn a_state_past_reading_alone_is_told_to_the_log_and_a_null_after_it_tells_no_second() {
    let of_a_state = || -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.starts_with("a machine's state was said as"))
            .collect()
    };
    let line = "a machine's state was said as null or past reading, which this build \
                doesn't know and reads as out of reach";
    let _ = kept_alone("state", "1e999");
    assert_eq!(of_a_state(), [line], "after the word past reading alone");
    let _ = kept_alone("state", "null");
    assert_eq!(of_a_state(), [line], "and no second line after a null");
}

// A reader that hands a shape JSON has none of, bytes or a count of
// 128 bits, is refused: the one reader builds what JSON holds.
#[test]
fn a_shape_json_has_none_of_is_refused_by_the_one_reader() {
    use serde::de::IntoDeserializer as _;
    use serde::de::value::{BytesDeserializer, Error, U128Deserializer};

    let bytes = BytesDeserializer::<Error>::new(b"x");
    let refused = crate::heard::word(bytes).expect_err("bytes are no word");
    assert!(
        refused.to_string().contains("byte array"),
        "bytes are refused as bytes: {refused}"
    );
    let wide: U128Deserializer<Error> = 7_u128.into_deserializer();
    let refused = crate::heard::word(wide).expect_err("a count of 128 bits is no word");
    assert!(
        refused.to_string().contains("u128"),
        "a wide count is refused as one: {refused}"
    );
}
