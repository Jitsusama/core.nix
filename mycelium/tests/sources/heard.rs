//! A word another program said is read by the crate's one reader of
//! a heard word (src/heard.rs), never by `serde_json`'s own reader of
//! a value. That reader takes a map keyed by a name the library keeps
//! to itself for the text under it, and fails where no text is
//! there, so one odd word costs its reader the whole record, and a
//! word kept that way is said again as another word than was heard.
//!
//! Two spellings hand a word to the library's reader, and each is
//! counted by the file: a call of a value's own reader, bare or
//! through an `Option`, a `Vec` or a map, and a field or a variant
//! of a type that derives its reading, typed as a value, that names
//! no reader of its own. Until none is left, what stands is held to
//! the file's line in `../library-readers.txt`: no file may hold
//! another count than its line, so a count only falls.
//!
//! What is read is text, a line at a time. A field's attributes, on
//! the lines before it, are read with it, and so they are with a
//! type the formatter laid on the lines after its name. A value
//! under another name, as a type alias gives it, a derive a macro
//! writes and a reading written by hand are not seen.

use std::collections::BTreeMap;
use std::path::Path;

use super::{before_its_tests, src, uncommented, walk};

/// The list of how many times each file hands a word to the
/// library's reader, under the crate.
const WAITING: &str = "tests/library-readers.txt";

/// Whether `written`, a type or a path as a source writes it, names
/// the library's value: `Value` as a whole name, or the raw one.
fn names_a_value(written: &str) -> bool {
    written.match_indices("Value").any(|(at, name)| {
        let before = written[..at].chars().next_back();
        let after = written[at + name.len()..].chars().next();
        let whole =
            |near: Option<char>| !near.is_some_and(|one| one.is_alphanumeric() || one == '_');
        (whole(before) || written[..at].ends_with("Raw")) && whole(after)
    })
}

/// The path that ends where `before` does: the names, colons and
/// angle brackets up to there, with the spaces and commas between a
/// pair of brackets.
fn path_before(before: &str) -> &str {
    let mut open = 0_usize;
    let mut starts = before.len();
    for (at, one) in before.char_indices().rev() {
        let within = match one {
            '>' => {
                open += 1;
                true
            }
            '<' if open > 0 => {
                open -= 1;
                true
            }
            ' ' | ',' => open > 0,
            ':' | '_' => true,
            other => other.is_alphanumeric(),
        };
        if !within {
            break;
        }
        starts = at;
    }
    &before[starts..]
}

/// How many calls in `code` hand a word to the library's reader of a
/// value: each `::deserialize(` whose path names a value.
fn calls(code: &str) -> usize {
    code.lines()
        .map(|line| {
            line.match_indices("::deserialize(")
                .filter(|(at, _)| names_a_value(path_before(&line[..*at])))
                .count()
        })
        .sum()
}

/// Whether `line` opens a type: a struct or an enum, whoever may see
/// it.
fn opens_a_type(line: &str) -> bool {
    let named = line.trim_start();
    let named = named.strip_prefix("pub").map_or(named, |rest| {
        let rest = rest.trim_start();
        match rest.strip_prefix('(') {
            Some(seen) => seen.split_once(')').map_or(rest, |(_, rest)| rest),
            None => rest,
        }
    });
    let named = named.trim_start();
    named.starts_with("struct ") || named.starts_with("enum ")
}

/// How many fields and variants in `code` are read as a value by the
/// library's reader: each line of a type that derives `Deserialize`
/// that names a value and whose attributes name no reader of its
/// own. The attributes are a field's until a line ends it, with a
/// comma, a brace or a semicolon.
fn fields(code: &str) -> usize {
    let mut found = 0;
    // The attributes written since the last line that was none.
    let mut attributes = String::new();
    // How many braces and brackets of an attribute are still open.
    let mut attribute_open = 0_i32;
    // How deep in a deriving type's braces the line is, none outside.
    let mut depth: Option<i32> = None;
    for line in code.lines() {
        let written = line.trim();
        if attribute_open > 0 || written.starts_with("#[") {
            attributes.push_str(written);
            attribute_open += opened(written, '[', ']');
            continue;
        }
        if written.is_empty() {
            continue;
        }
        let reads_itself =
            attributes.contains("deserialize_with") || attributes.contains("with = \"");
        match depth {
            None if opens_a_type(line) => {
                if attributes.contains("derive(") && attributes.contains("Deserialize") {
                    if names_a_value(written) {
                        found += 1;
                    }
                    let open = opened(written, '{', '}');
                    depth = (open > 0).then_some(open);
                }
            }
            None => {}
            Some(open) => {
                if names_a_value(written) && !reads_itself {
                    found += 1;
                }
                let open = open + opened(written, '{', '}');
                depth = (open > 0).then_some(open);
            }
        }
        if written.ends_with([',', '{', '}', ';']) {
            attributes.clear();
        }
    }
    found
}

/// How many more of `opens` than of `closes` `written` holds.
fn opened(written: &str, opens: char, closes: char) -> i32 {
    let count = |one: char| i32::try_from(written.matches(one).count()).unwrap_or(i32::MAX);
    count(opens) - count(closes)
}

/// How many times `source`, a file's text, hands a word to the
/// library's reader outside its tests and its comments.
fn handed(source: &str) -> usize {
    let code = uncommented(&before_its_tests(source));
    calls(&code) + fields(&code)
}

/// How many times each file may hand a word to the library's reader,
/// by `list`: each line a path, a count above nought and the keeper
/// who owes its going, in the paths' order; a line that opens with
/// `#` and a blank one are passed over.
fn waiting(list: &str) -> Result<BTreeMap<&str, usize>, String> {
    let mut lets = BTreeMap::new();
    let mut above = "";
    for line in list.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let said: Vec<&str> = line.split(' ').collect();
        let count = said.get(1).and_then(|count| count.parse::<usize>().ok());
        let (Some(count), [path, _, keeper]) = (count.filter(|count| *count > 0), &said[..]) else {
            return Err(format!(
                "«{line}» is not a path, a count above 0 and a keeper with one space between"
            ));
        };
        if keeper.is_empty() || *path <= above {
            return Err(format!("«{line}» is not after the line above it"));
        }
        above = path;
        lets.insert(*path, count);
    }
    Ok(lets)
}

/// What is wrong where `held`, how many times each file hands a word
/// to the library's reader, is not what `lets` lists: a line for
/// each file that differs, saying what to write.
fn wrongs(held: &BTreeMap<String, usize>, lets: &BTreeMap<&str, usize>) -> Vec<String> {
    let mut wrongs = Vec::new();
    for (path, count) in held {
        match lets.get(path.as_str()) {
            Some(listed) if listed == count => {}
            Some(listed) if listed > count => wrongs.push(format!(
                "{path} holds {count} where its line says {listed}: lower its line to {count}"
            )),
            listed => wrongs.push(format!(
                "{path} holds {count} where its line lets {}: read the word through \
                 crate::heard::word, or give the field a reader of its own that does",
                listed.copied().unwrap_or(0)
            )),
        }
    }
    for path in lets.keys() {
        if !held.contains_key(*path) {
            wrongs.push(format!("{path} holds none: its line goes"));
        }
    }
    wrongs
}

// The one reader was written after a machine's record was lost,
// with every machine in the answer, to a word of one key read by
// the library's reader; two more keys read the same way were found
// only by a review a head later, since nothing counted them.
#[test]
fn each_file_hands_the_librarys_reader_what_its_line_says() {
    let crate_at = Path::new(env!("CARGO_MANIFEST_DIR"));
    let list = std::fs::read_to_string(crate_at.join(WAITING)).expect("the list of counts");
    let lets = waiting(&list).unwrap_or_else(|why| panic!("{WAITING}: {why}"));
    let mut found = Vec::new();
    walk(&src(), &["tests", "tests.rs"], &mut found);
    assert!(
        found.contains(&src().join("heard.rs")),
        "the crate's sources are walked, the one reader's own among them: {found:?}"
    );
    let held: BTreeMap<String, usize> = found
        .iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let under = path.strip_prefix(crate_at).expect("a file under the crate");
            let count = handed(&text);
            (count > 0).then(|| (under.display().to_string(), count))
        })
        .collect();
    let wrongs = wrongs(&held, &lets);
    assert!(
        wrongs.is_empty(),
        "a word another program said is read by the one reader of a heard word; {WAITING} \
         holds what still waits, and its counts only fall: {wrongs:#?}"
    );
}

#[test]
fn a_call_of_a_values_own_reader_is_counted_whatever_holds_the_value() {
    for (line, count) in [
        ("let said = serde_json::Value::deserialize(said)?;", 1),
        ("Ok(match Value::deserialize(from)? {", 1),
        ("let said = Option::<Value>::deserialize(said)?;", 1),
        ("Vec::<serde_json::Value>::deserialize(said)?", 1),
        ("BTreeMap::<String, Value>::deserialize(said)?", 1),
        (
            "Option::<Box<serde_json::value::RawValue>>::deserialize(said)?",
            1,
        ),
        ("a(Value::deserialize(b)?, Value::deserialize(c)?)", 2),
        ("let said = String::deserialize(said)?;", 0),
        ("let said = Values::deserialize(said)?;", 0),
        ("let said = HeardValue::deserialize(said)?;", 0),
        ("let value = Plain::deserialize(said)?;", 0),
        ("let said = crate::heard::word(said)?;", 0),
        (
            "fn value(said: Value) -> bool { Kind::deserialize(said) }",
            0,
        ),
    ] {
        assert_eq!(calls(line), count, "in «{line}»");
    }
}

#[test]
fn a_field_typed_as_a_value_is_counted_where_its_type_derives_its_reading() {
    let derived = "#[derive(Debug, Deserialize)]\npub struct Machine {\n    pub name: String,\n    \
                   #[serde(default)]\n    pub updated: Option<serde_json::Value>,\n    \
                   pub rest: BTreeMap<String, Value>,\n}\n";
    assert_eq!(fields(derived), 2, "each field typed as a value");
    let read = "#[derive(Deserialize)]\nstruct Machine {\n    #[serde(\n        default,\n        \
                deserialize_with = \"crate::heard::kept\"\n    )]\n    \
                updated: Option<serde_json::Value>,\n    #[serde(with = \"own\")]\n    \
                taken: Value,\n}\n";
    assert_eq!(fields(read), 0, "a field that names its own reader");
    let variants = "#[derive(Serialize, Deserialize)]\npub(crate) enum Response {\n    \
                    Taken(serde_json::Value),\n    Kept { word: Vec<Value> },\n    Gone,\n}\n";
    assert_eq!(fields(variants), 2, "each variant that holds a value");
    let tuple = "#[derive(Deserialize)]\nstruct Word(serde_json::Value);\nstruct Other(Value);\n";
    assert_eq!(
        fields(tuple),
        1,
        "a type that is a value, and not the one after it"
    );
    let split = "#[derive(Deserialize)]\nstruct Machine {\n    \
                 #[serde(deserialize_with = \"crate::heard::kept\")]\n    updated:\n        \
                 Option<serde_json::Value>,\n    taken:\n        Option<serde_json::Value>,\n}\n";
    assert_eq!(
        fields(split),
        1,
        "a type laid under its field's name is read with the field's attributes"
    );
    let by_hand = "#[derive(Debug, Clone)]\nstruct Plain {\n    word: Value,\n}\n\
                   fn of(word: &Value) -> Value {\n    word.clone()\n}\n";
    assert_eq!(
        fields(by_hand),
        0,
        "a type that derives no reading, and no function"
    );
}

#[test]
fn a_sources_tests_and_comments_hand_nothing_to_count() {
    let source = "// let said = Value::deserialize(said)?;\nfn a() {}\n\
                  #[cfg(test)]\nmod tests {\n    fn b() { Value::deserialize(c) }\n}";
    assert_eq!(handed(source), 0, "a comment and a test hand no word");
    let source = "fn a() { Value::deserialize(b) }\n";
    assert_eq!(handed(source), 1, "the code does");
}

#[test]
fn a_list_of_counts_is_read_only_in_order_and_whole() {
    let read = waiting("# why\n\nsrc/a.rs 2 KEEPER\nsrc/b.rs 1 KEEPER\n");
    assert_eq!(
        read,
        Ok(BTreeMap::from([("src/a.rs", 2), ("src/b.rs", 1)])),
        "a list in order"
    );
    for wrong in [
        "src/a.rs 0 KEEPER\n",
        "src/a.rs two KEEPER\n",
        "src/a.rs 2\n",
        "src/a.rs  2 KEEPER\n",
        "src/a.rs 2 KEEPER more\n",
        "src/b.rs 1 KEEPER\nsrc/a.rs 2 KEEPER\n",
        "src/a.rs 1 KEEPER\nsrc/a.rs 2 KEEPER\n",
    ] {
        assert!(waiting(wrong).is_err(), "«{wrong}» is read as a list");
    }
}

#[test]
fn a_file_that_holds_another_count_than_its_line_is_told_what_to_write() {
    let held = BTreeMap::from([
        ("src/as_listed.rs".to_owned(), 2),
        ("src/fewer.rs".to_owned(), 1),
        ("src/more.rs".to_owned(), 3),
        ("src/unlisted.rs".to_owned(), 1),
    ]);
    let lets = BTreeMap::from([
        ("src/as_listed.rs", 2),
        ("src/fewer.rs", 2),
        ("src/gone.rs", 1),
        ("src/more.rs", 2),
    ]);
    let wrongs = wrongs(&held, &lets);
    let opens: Vec<&str> = wrongs
        .iter()
        .map(|wrong| wrong.split(':').next().unwrap_or_default())
        .collect();
    assert_eq!(
        opens,
        [
            "src/fewer.rs holds 1 where its line says 2",
            "src/more.rs holds 3 where its line lets 2",
            "src/unlisted.rs holds 1 where its line lets 0",
            "src/gone.rs holds none",
        ],
        "each file that differs from its line, and no other"
    );
}
