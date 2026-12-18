//! A sprout that says the kind of work it hands over: where the
//! word goes, in each shape of seed and in the command a rule moves
//! the sprout with, what it never is, that a model named stands in
//! its place, and what is said where the seed that carries it is
//! left out.

use super::*;

/// The key a sprout says the kind under, and its seed hands it to
/// its session under.
const KIND: &str = "kind";

/// What a seed left out says of the kind its sprout said.
const WENT: &str = "the kind of work it hands over goes with its seed, so its session is \
                    handed none";

/// What a seed says of the kind a sprout said beside a model.
const MODEL_STANDS: &str = "the kind of work it hands over is left out of its seed, since it \
                            names the model its session runs on, and that model stands";

/// The hypha one sprout below names for its session to work, and
/// another as the id its hypha is made under.
const HYPHA: &str = "QEST-20261207-K3STR1";

/// What the sprout of `words` on `tern` starts that says `more`
/// beside them, as a socket of osprey's node reads it.
pub(super) fn started_saying(words: &[&str], more: &serde_json::Value) -> Sprouted {
    let mut asked = serde_json::json!({"words": words, "folder": "src/rows", "on": "tern"});
    let said = asked.as_object_mut().expect("an object");
    said.extend(more.as_object().expect("an object").clone());
    let asked: Sprout = serde_json::from_value(asked)
        .unwrap_or_else(|why| panic!("a sprout may say {more}: {why}"));
    let home = Path::new("/home/kestrel");
    starting(&asked, home, home, "osprey", &Held::of(&[], &[]))
        .unwrap_or_else(|refused| panic!("a sprout saying {more} starts: {refused:?}"))
}

/// What a seed left out says of words one unit past what a session
/// reads.
pub(super) fn left_out_for_its_words() -> String {
    format!(
        "its seed is left out, its id with it: {} UTF-16 units of words, past the \
         {SEED_MOST} a session reads, so its first words alone make the hypha, and a \
         session of it started again can't tell it made one",
        SEED_MOST + 1
    )
}

/// What a seed left out says where its session was told one unit
/// past what a session reads, of a seed that held what `went` says
/// went with it.
pub(super) fn left_out_for_what_it_was_told(went: &str) -> String {
    format!(
        "its seed is left out, its id with it: {} UTF-16 units it was told, past the \
         {SEED_MOST} a session reads, so its first words alone make the hypha, and a \
         session of it started again can't tell it made one, {went}",
        SEED_MOST + 1
    )
}

// The machine a session starts on knows which model does each kind
// of work there, and the cell that hands the work over knows only
// its kind. So the kind rides in the seed, which the session's
// harness reads on that machine, and nothing else of the start
// moves: the session is told what it ever was, the start has no
// such key for a node handing it on to read, and the command names
// no model, which a machine without that model would begin nothing
// by.
#[test]
fn the_kind_a_sprout_hands_over_goes_in_its_seed_and_nowhere_else() {
    let words = ["tidy", "the", "rows"];
    let plain = started_saying(&words, &serde_json::json!({})).start;
    let asked = started_saying(&words, &serde_json::json!({KIND: "build"}));

    let seed = seed_given(&asked.start).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        serde_json::json!({"v": 1, "words": "tidy the rows", "id": id, KIND: "build"}),
        "its seed is of the first shape, and says the kind beside what it ever held"
    );
    assert_eq!(
        first_text(&asked.start),
        first_text(&plain),
        "its session is told first what one saying no kind is, word for word"
    );
    assert_eq!(
        asked.start.command.len(),
        plain.command.len(),
        "its command has the words one saying no kind has, and no model after them: {:?}",
        asked.start.command
    );
    let said = serde_json::to_value(&asked.start).expect("a start is JSON");
    assert_eq!(said.get(KIND), None, "its start has no such key: {said}");
    assert!(
        is_a_sprouts(&asked.start.command),
        "its command is a sprout's own: {:?}",
        asked.start.command
    );
    assert_eq!(
        seed_hash(&asked.start.command),
        Some(hash_of("tidy the rows", "")),
        "and its seed is counted by its words and link, as one saying no kind is"
    );
    assert_eq!(
        asked.left_out.reasons,
        Vec::<String>::new(),
        "which leaves nothing out"
    );
    assert_eq!(
        seed_given(&plain).expect("a seed").get(KIND),
        None,
        "a sprout saying no kind hands its session none"
    );
}

// A session that works a hypha already made is handed a seed of
// another shape, and its work has a kind as any has, so that shape
// says the kind too.
#[test]
fn a_sprout_naming_the_hypha_it_works_hands_the_kind_over_in_a_seed_of_that_shape() {
    let more = serde_json::json!({"quest": HYPHA, KIND: "study"});
    let asked = started_saying(&["tidy", "the", "rows"], &more);

    let seed = seed_given(&asked.start).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        serde_json::json!({
            "v": 2, "words": "tidy the rows", "quest": HYPHA, "id": id, KIND: "study",
        }),
        "its seed is of the shape that names the hypha, and says the kind beside it"
    );
    assert_eq!(
        asked.left_out.reasons,
        Vec::<String>::new(),
        "which leaves nothing out"
    );
}

// A model named for a session is one somebody chose for it by hand,
// and a session can't always tell that its start named one. So a
// sprout that names a model and says a kind keeps the model: its
// command ends with it as ever, its seed says no kind a harness
// could move the session by, and what was left out says so.
#[test]
fn a_sprout_naming_a_model_keeps_it_and_hands_no_kind_over_saying_so() {
    let model = "anthropic/claude-fable-5-2";
    let more = serde_json::json!({"model": model, KIND: "chore"});
    let asked = started_saying(&["tidy", "the", "rows"], &more);

    let seed = seed_given(&asked.start).expect("a seed");
    assert_eq!(seed.get(KIND), None, "its seed says no kind: {seed}");
    assert_eq!(
        asked.start.command[asked.start.command.len() - 2..],
        ["--model", model],
        "its command ends with the model it names, as ever"
    );
    assert_eq!(
        asked.left_out.reasons,
        [MODEL_STANDS],
        "and what was left out says the model stands"
    );
}

// The id a hypha is made under rides in the same seed, and a sprout
// a cell asks hands work over as the person's does, so the kind is
// said beside each.
#[test]
fn a_kind_is_said_beside_the_id_its_hypha_is_made_under_and_of_a_sprout_a_cell_asks() {
    let more = serde_json::json!({"quest_as": HYPHA, KIND: "chore"});
    let asked = started_saying(&["tidy", "the", "rows"], &more).start;
    let seed = seed_given(&asked).expect("a seed");
    assert_eq!(
        (&seed["quest_as"], &seed[KIND]),
        (&serde_json::json!(HYPHA), &serde_json::json!("chore")),
        "the one seed says the id and the kind: {seed}"
    );

    let more = serde_json::json!({"asker": "4UHC5Q", KIND: "find"});
    let asked = started_saying(&["tidy", "the", "rows"], &more).start;
    let seed = seed_given(&asked).expect("a seed");
    assert_eq!(
        (&seed["from"], &seed[KIND]),
        (&serde_json::json!("4UHC5Q"), &serde_json::json!("find")),
        "a sprout a cell asks says the kind in its seed too: {seed}"
    );
}

// Words past what a session reads leave the seed out, and the kind
// has nowhere else to go. The session starts all the same, on the
// model its machine chooses for any, and what was left out says the
// kind went, so whoever reads the log knows why.
#[test]
fn a_sprout_whose_seed_is_left_out_says_the_kind_went_with_it() {
    let long = "a".repeat(SEED_MOST + 1);
    let asked = started_saying(&[long.as_str()], &serde_json::json!({KIND: "build"}));

    assert_eq!(
        seed_given(&asked.start),
        None,
        "words too long for a seed leave it out"
    );
    assert_eq!(
        asked.left_out.reasons,
        [left_out_for_its_words(), WENT.to_owned()],
        "and what that leaves says why the seed went and that the kind went too"
    );
}

// A seed left out for what its session was told after says the same
// of the kind it held.
#[test]
fn a_seed_left_out_for_what_it_was_told_says_the_kind_went_with_it() {
    let seed = r#"{"v":1,"words":"tidy","id":"sprout-1","kind":"build"}"#;
    let mut said = command("hello", Some(seed));
    let gone = tell_too(&mut said, &"a".repeat(SEED_MOST + 1));

    assert_eq!(
        gone,
        Some(left_out_for_what_it_was_told(WENT)),
        "why it went, and that the kind went with it"
    );
}

// A zone that isn't checked out where its sprout is judged has a
// command written beside the first, which a rule that moves the
// sprout puts in its place: that one's seed says the kind too.
#[test]
fn a_sprout_a_rule_moves_with_its_zone_hands_the_kind_over_still() {
    let (rules, disk) = basin_shared();
    let home = Path::new("/home/kestrel");
    let asked = serde_json::json!({
        "words": ["tidy", "the", "rows"],
        "folder": "wren",
        "on": "tern",
        KIND: "build",
    });
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may say its kind");
    let mut moved = starting(&asked, home, home, "osprey", &disk).expect("it starts");
    let _ = as_declared(&mut moved, &asked, home, (&[], &rules), &disk);

    let zone = Some(PathBuf::from("banks/tools/wren"));
    assert_eq!(moved.start.zone, zone, "the rule moved it, zone and all");
    let seed = seed_given(&moved.start).expect("a seed");
    assert_eq!(
        seed[KIND],
        serde_json::json!("build"),
        "the command it is moved with says the kind in its seed: {seed}"
    );
}

// Such a sprout that names a model too is moved with a command
// whose seed says no kind either, and what it left out is that
// command's: the model stands, said once.
#[test]
fn a_sprout_a_rule_moves_with_its_zone_keeps_the_model_it_names_and_says_so() {
    let (rules, disk) = basin_shared();
    let home = Path::new("/home/kestrel");
    let asked = serde_json::json!({
        "words": ["tidy", "the", "rows"],
        "folder": "wren",
        "on": "tern",
        "model": "anthropic/claude-fable-5-2",
        KIND: "build",
    });
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may say both");
    let mut moved = starting(&asked, home, home, "osprey", &disk).expect("it starts");
    let _ = as_declared(&mut moved, &asked, home, (&[], &rules), &disk);

    let zone = Some(PathBuf::from("banks/tools/wren"));
    assert_eq!(moved.start.zone, zone, "the rule moved it, zone and all");
    let seed = seed_given(&moved.start).expect("a seed");
    assert_eq!(seed.get(KIND), None, "its seed says no kind: {seed}");
    let said = moved.left_out.reasons.iter();
    assert_eq!(
        said.filter(|why| *why == MODEL_STANDS).count(),
        1,
        "what the command it is moved with left out says once that the model stands: {:?}",
        moved.left_out.reasons
    );
}
