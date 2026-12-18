//! A sprout that names the id its session's quest is made under:
//! where that id goes, what it may not be said with, how a word
//! that is none is refused, and what is said where the seed that
//! carries it is left out.

use super::*;

/// The id the sprouts below name for their sessions' quests to be
/// made under.
const UNDER: &str = "QEST-20261207-K3STR1";

/// What the sprout of `words` on `tern` starts that says `more`
/// beside them, as a socket of osprey's node reads it, or how it
/// is refused.
fn started_saying(words: &[&str], more: &serde_json::Value) -> Result<Sprouted, Refusal> {
    started_on("osprey", words, more)
}

/// As [`started_saying`], judged by the node of the machine `here`.
fn started_on(here: &str, words: &[&str], more: &serde_json::Value) -> Result<Sprouted, Refusal> {
    let mut asked = serde_json::json!({"words": words, "folder": "src/rows", "on": "tern"});
    let said = asked.as_object_mut().expect("an object");
    said.extend(more.as_object().expect("an object").clone());
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may say this");
    let home = Path::new("/home/kestrel");
    starting(&asked, home, home, here, &Held::of(&[], &[]))
}

// Whoever starts a cell can say its address only once its session
// is up and has made its quest, minutes later where a machine is
// made for it. An asker that mints the quest's id itself and names
// it can say the address at once. The id is the harness's to use,
// and it takes one from a seed alone, so the seed carries it and
// nothing else does: the session is told what it ever was, and a
// node the start is handed on to reads no word of it.
#[test]
fn the_id_a_sprout_names_for_its_quest_goes_in_its_seed_and_nowhere_else() {
    let plain = started_saying(&["tidy", "the", "rows"], &serde_json::json!({}))
        .expect("it starts")
        .start;
    let asked = started_saying(
        &["tidy", "the", "rows"],
        &serde_json::json!({"quest_as": UNDER}),
    )
    .expect("it starts");

    let seed = seed_given(&asked.start).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        serde_json::json!({"v": 1, "words": "tidy the rows", "id": id, "quest_as": UNDER}),
        "its seed is of the first shape, and names the id beside what it ever held"
    );
    assert_eq!(
        first_text(&asked.start),
        first_text(&plain),
        "its session is told first what one naming no id is, word for word"
    );
    let said = serde_json::to_value(&asked.start).expect("a start is JSON");
    assert_eq!(
        said.get("quest_as"),
        None,
        "its start has no such key: {said}"
    );
    assert!(
        is_a_sprouts(&asked.start.command),
        "its command is a sprout's own: {:?}",
        asked.start.command
    );
    assert_eq!(
        seed_hash(&asked.start.command),
        Some(hash_of("tidy the rows", "")),
        "and its seed is counted by its words and link, as one naming no id is"
    );
    assert_eq!(
        asked.left_out.reasons,
        Vec::<String>::new(),
        "which leaves nothing out"
    );
    // A node from before the key reads a sprout that names no id as
    // it ever did, since such a one says no such key.
    let unnamed = sprouting("tidy the rows", Some("src/rows"), Some("tern"));
    let said = serde_json::to_value(&unnamed).expect("a sprout is JSON");
    assert_eq!(said.get("quest_as"), None, "left off the wire: {said}");
}

// One names a quest that stands, which the session loads; the other
// an id no quest has, which the session makes one under. A sprout
// saying both asks for two quests, so it is refused whole, by the
// machine whose node read it.
#[test]
fn a_sprout_naming_a_quest_to_work_and_an_id_to_make_one_under_is_refused() {
    let both = serde_json::json!({"quest": "QEST-20261116-42P0R4", "quest_as": UNDER});
    let refused = started_saying(&["tidy"], &both).expect_err("it names both");

    assert_eq!(refused.code, Code::NotACell, "by the code a launcher knows");
    assert_eq!(
        refused.why,
        "osprey takes `quest` or `quest_as` on a sprout, never both, so nothing was started: \
         leave one out",
        "in these words whole"
    );
}

// The id goes into what a harness reads as a quest's id and says in
// an address, so it is held to the shape a quest's id has, and one
// that is none is refused whole, by the machine whose node read it
// and in the name of the key that said it, shown by no more than
// its first letters, each backtick as its code point.
#[test]
fn an_id_to_make_a_quest_under_that_is_none_is_refused_by_its_key_and_shown_in_part() {
    let wide = "x".repeat(200);
    let ticked = format!("`{}", "y".repeat(60));
    for (under, shown) in [
        ("not an id", "\"not an id\"".to_owned()),
        ("-QEST-1", "\"-QEST-1\"".to_owned()),
        ("", "\"\"".to_owned()),
        (wide.as_str(), format!("{:?}", "x".repeat(22))),
        (ticked.as_str(), format!("\"\\u{{60}}{}\"", "y".repeat(16))),
    ] {
        let refused = started_saying(&["tidy"], &serde_json::json!({"quest_as": under}))
            .expect_err("no id a quest is made under");
        assert_eq!(
            refused.code,
            Code::NotACell,
            "{under:?} is refused by the code a launcher knows"
        );
        assert_eq!(
            refused.why,
            format!(
                "osprey makes no hypha under {shown}, so nothing was started: `quest_as` is \
                 one to 40 letters, digits and dashes, no dash first. Name one so written, or \
                 leave it out and the session mints its own"
            ),
            "{under:?} is refused in these words whole"
        );
    }
}

// A machine made for a session is named in 34 letters, and a
// refusal is one line a reader takes whole, so each of the two
// stays under 240 characters there, whatever word was said: one
// shown at its longest, and one whose every letter is said back
// as six.
#[test]
fn a_refusal_of_the_id_a_quest_is_made_under_is_under_240_where_its_machine_is_34_letters() {
    let machine = "osprey-osprey-osprey-osprey-osprey";
    assert_eq!(machine.len(), 34, "a machine named as one made is");
    let both = serde_json::json!({"quest": "QEST-20261116-42P0R4", "quest_as": UNDER});
    for more in [
        both,
        serde_json::json!({"quest_as": "x".repeat(200)}),
        serde_json::json!({"quest_as": "`".repeat(200)}),
    ] {
        let refused = started_on(machine, &["tidy"], &more).expect_err("it may not be named");
        let (opens, long) = (&refused.why[..35], refused.why.chars().count());
        assert_eq!(opens, format!("{machine} "), "its machine opens it");
        assert!(long < 240, "saying {more}, it is {long} characters");
    }
}

// A cell's brief to another runs to pages, and most are said at
// the socket of a worker's node, which takes 8192 bytes of words.
// A seed holds twice that in UTF-16 units, so a brief of any
// length said there keeps its seed and the id in it, as does one
// twice as long at the node's own socket, and one unit more goes
// unseeded as ever. Held to 4000, a seed left most briefs' ids
// behind, and their askers with an address nothing answers to.
#[test]
fn a_brief_of_pages_keeps_its_seed_and_the_id_its_quest_is_made_under() {
    let named = serde_json::json!({"quest_as": UNDER});
    for units in [8192, 16_384] {
        let brief = "a".repeat(units);
        let asked = started_saying(&[&brief], &named).expect("it starts");
        let seed = seed_given(&asked.start);
        let held = seed.as_ref().map(|seed| {
            let words = seed["words"].as_str().map(str::len);
            (words, seed["quest_as"].clone())
        });
        assert_eq!(
            held,
            Some((Some(units), serde_json::json!(UNDER))),
            "words of {units} units keep their seed, whole, and the id in it"
        );
        assert_eq!(
            asked.left_out.reasons,
            Vec::<String>::new(),
            "words of {units} units leave nothing out"
        );
    }
    let past = "a".repeat(16_385);
    let unseeded = started_saying(&[&past], &named).expect("it starts all the same");
    assert!(
        seed_given(&unseeded.start).is_none(),
        "one unit more goes unseeded"
    );
}

/// What a seed left out says of the id `id` that went with it.
fn goes_with_its_seed(id: &str) -> String {
    format!(
        "the id its hypha was to be made under, {id}, goes with its seed, so its session \
         makes that hypha under an id of its own"
    )
}

// Words too long for a seed go unseeded, and the id with them: the
// session then makes its quest as one naming no id does, under an
// id of its own, which its asker learns only once it is up. That is
// said with what else the seed left out, so the log never says
// other than what went.
#[test]
fn a_seed_left_out_for_its_words_says_the_id_went_with_it() {
    let long = "a".repeat(SEED_MOST + 1);
    let unseeded = started_saying(&[&long], &serde_json::json!({"quest_as": UNDER}))
        .expect("it starts all the same");

    assert_eq!(
        seed_given(&unseeded.start),
        None,
        "words too long go unseeded"
    );
    assert_eq!(
        unseeded.left_out.reasons,
        [
            format!(
                "its seed is left out, its id with it: {} UTF-16 units of words, past the \
                 {SEED_MOST} a session reads, so its first words alone make the hypha, and a \
                 session of it started again can't tell it made one",
                SEED_MOST + 1
            ),
            goes_with_its_seed(UNDER),
        ],
        "and what that leaves says the id went too"
    );
}

// A lane a worker's session sprouts is handed a seed only to carry
// the id, so where that seed is left out the lane is the one naming
// no id: no command of a sprout's own is written for it, and what
// was left out says why the seed went and that the id went with it.
#[test]
fn a_lane_whose_seed_is_left_out_has_no_command_and_says_the_id_went() {
    let long = "a".repeat(SEED_MOST + 1);
    let none = crate::wire::PersonsModel::default();
    let under = (Some(UNDER), &none, (None, None), None);
    let (command, left_out) = Sprouted::lane_made_under(("4UHC5Q", None), &long, None, under);

    assert!(
        command.is_none(),
        "words too long for a seed leave the lane no sprout's command"
    );
    assert_eq!(
        left_out,
        [
            format!(
                "its seed is left out, its id with it: {} UTF-16 units of words, past the \
                 {SEED_MOST} a session reads, so its first words alone make the hypha, and a \
                 session of it started again can't tell it made one",
                SEED_MOST + 1
            ),
            goes_with_its_seed(UNDER),
        ],
        "and what that leaves says why the seed went and that the id went too"
    );
}

// A seed left out for what its session was told after says the same
// of the id it held.
#[test]
fn a_seed_left_out_for_what_it_was_told_says_the_id_went_with_it() {
    let seed = format!(r#"{{"v":1,"words":"tidy","id":"sprout-1","quest_as":"{UNDER}"}}"#);
    let mut said = command("hello", Some(&seed));
    let gone = tell_too(&mut said, &"a".repeat(SEED_MOST + 1));

    assert_eq!(
        gone,
        Some(format!(
            "its seed is left out, its id with it: {} UTF-16 units it was told, past the \
             {SEED_MOST} a session reads, so its first words alone make the hypha, and a \
             session of it started again can't tell it made one, {}",
            SEED_MOST + 1,
            goes_with_its_seed(UNDER)
        )),
        "why it went, and that the id went with it"
    );
}

// A zone that isn't checked out where its sprout is judged has a
// command written beside the first, which a rule that moves the
// sprout puts in its place: that one's seed names the id too.
#[test]
fn a_sprout_a_rule_moves_with_its_zone_names_the_id_for_its_quest_still() {
    let (rules, disk) = basin_shared();
    let home = Path::new("/home/kestrel");
    let asked = serde_json::json!({
        "words": ["tidy", "the", "rows"],
        "folder": "wren",
        "on": "tern",
        "quest_as": UNDER,
    });
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may name the id");
    let mut moved = starting(&asked, home, home, "osprey", &disk).expect("it starts");
    let _ = as_declared(&mut moved, &asked, home, (&[], &rules), &disk);

    let zone = Some(PathBuf::from("banks/tools/wren"));
    assert_eq!(moved.start.zone, zone, "the rule moved it, zone and all");
    let seed = seed_given(&moved.start).expect("a seed");
    assert_eq!(
        seed["quest_as"],
        serde_json::json!(UNDER),
        "the command it is moved with names the id in its seed: {seed}"
    );
}
