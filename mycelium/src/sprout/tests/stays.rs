//! A sprout that says why its session stays on the machine it
//! starts on: where the why goes, in each shape of seed and in the
//! command a rule moves the sprout with, what it never is, that it
//! is said beside whatever else a seed holds, and what is said
//! where the seed that carries it is left out.

use super::kind::{left_out_for_its_words, left_out_for_what_it_was_told, started_saying};
use super::*;

/// The key a sprout says the why under, and its seed hands it to
/// its session under.
const STAYS: &str = "stays";

/// A why, as a sprout below says it.
const WHY: &str = "it drives the browser on this desk";

/// What a seed left out says of the why its sprout said.
const WENT: &str = "why it stays goes with its seed, so its session is carried as any other";

/// The hypha one sprout below names for its session to work, and
/// another as the id its hypha is made under.
const HYPHA: &str = "QEST-20261207-K3STR1";

// Which sessions leave a machine is settled on that machine, by
// what each session there says of itself, and a session knows why
// it stays only if its start told it. So the why rides in the seed,
// which the session's harness reads as it starts, and nothing else
// of the start moves: the session is told what it ever was, and the
// start has no such key, so a node handing it on needs no word of
// it and none keeps one.
#[test]
fn why_a_sprouts_session_stays_goes_in_its_seed_and_nowhere_else() {
    let words = ["tidy", "the", "rows"];
    let plain = started_saying(&words, &serde_json::json!({})).start;
    let asked = started_saying(&words, &serde_json::json!({STAYS: WHY}));

    let seed = seed_given(&asked.start).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        serde_json::json!({"v": 1, "words": "tidy the rows", "id": id, STAYS: WHY}),
        "its seed is of the first shape, and says the why beside what it ever held"
    );
    assert_eq!(
        first_text(&asked.start),
        first_text(&plain),
        "its session is told first what one saying no why is, word for word"
    );
    assert_eq!(
        asked.start.command.len(),
        plain.command.len(),
        "its command has the words one saying no why has: {:?}",
        asked.start.command
    );
    let said = serde_json::to_value(&asked.start).expect("a start is JSON");
    assert_eq!(said.get(STAYS), None, "its start has no such key: {said}");
    assert!(
        is_a_sprouts(&asked.start.command),
        "its command is a sprout's own: {:?}",
        asked.start.command
    );
    assert_eq!(
        seed_hash(&asked.start.command),
        Some(hash_of("tidy the rows", "")),
        "and its seed is counted by its words and link, as one saying no why is"
    );
    assert_eq!(
        asked.left_out.reasons,
        Vec::<String>::new(),
        "which leaves nothing out"
    );
    assert_eq!(
        seed_given(&plain).expect("a seed").get(STAYS),
        None,
        "a sprout saying no why hands its session none"
    );
}

// A session that works a hypha already made is handed a seed of
// another shape, and it stays for the reason any does, so that
// shape says the why too.
#[test]
fn a_sprout_naming_the_hypha_it_works_says_why_it_stays_in_a_seed_of_that_shape() {
    let more = serde_json::json!({"quest": HYPHA, STAYS: WHY});
    let asked = started_saying(&["tidy", "the", "rows"], &more);

    let seed = seed_given(&asked.start).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        serde_json::json!({
            "v": 2, "words": "tidy the rows", "quest": HYPHA, "id": id, STAYS: WHY,
        }),
        "its seed is of the shape that names the hypha, and says the why beside it"
    );
    assert_eq!(
        asked.left_out.reasons,
        Vec::<String>::new(),
        "which leaves nothing out"
    );
}

// Why a session stays is nothing of the model it runs on, so a
// model named for it takes no why out of its seed, as it takes the
// kind of work; and the why is said beside the id a hypha is made
// under, the kind of work, and of a sprout a cell asks.
#[test]
fn a_why_is_said_beside_a_model_an_id_a_kind_and_of_a_sprout_a_cell_asks() {
    let model = "anthropic/claude-fable-5-2";
    let more = serde_json::json!({"model": model, "kind": "chore", STAYS: WHY});
    let asked = started_saying(&["tidy", "the", "rows"], &more);
    let seed = seed_given(&asked.start).expect("a seed");
    assert_eq!(
        (seed.get("kind"), &seed[STAYS]),
        (None, &serde_json::json!(WHY)),
        "a sprout naming a model says the why in its seed, and no kind: {seed}"
    );
    assert_eq!(
        asked.start.command[asked.start.command.len() - 2..],
        ["--model", model],
        "its command ends with the model it names, as ever"
    );

    let more = serde_json::json!({"quest_as": HYPHA, "kind": "chore", STAYS: WHY});
    let asked = started_saying(&["tidy", "the", "rows"], &more).start;
    let seed = seed_given(&asked).expect("a seed");
    assert_eq!(
        (&seed["quest_as"], &seed["kind"], &seed[STAYS]),
        (
            &serde_json::json!(HYPHA),
            &serde_json::json!("chore"),
            &serde_json::json!(WHY)
        ),
        "the one seed says the id, the kind and the why: {seed}"
    );

    let more = serde_json::json!({"asker": "4UHC5Q", STAYS: WHY});
    let asked = started_saying(&["tidy", "the", "rows"], &more).start;
    let seed = seed_given(&asked).expect("a seed");
    assert_eq!(
        (&seed["from"], &seed[STAYS]),
        (&serde_json::json!("4UHC5Q"), &serde_json::json!(WHY)),
        "a sprout a cell asks says the why in its seed too: {seed}"
    );
}

// Words past what a session reads leave the seed out, and the why
// has nowhere else to go. What was left out says the why went, so
// whoever reads the log knows the session is carried as any other.
#[test]
fn a_sprout_whose_seed_is_left_out_says_the_why_went_with_it() {
    let long = "a".repeat(SEED_MOST + 1);
    let asked = started_saying(&[long.as_str()], &serde_json::json!({STAYS: WHY}));

    assert_eq!(
        seed_given(&asked.start),
        None,
        "words too long for a seed leave it out"
    );
    assert_eq!(
        asked.left_out.reasons,
        [left_out_for_its_words(), WENT.to_owned()],
        "and what that leaves says why the seed went and that the why went too"
    );
}

// A seed left out for what its session was told after says the same
// of the why it held.
#[test]
fn a_seed_left_out_for_what_it_was_told_says_the_why_went_with_it() {
    let seed = format!(r#"{{"v":1,"words":"tidy","id":"sprout-1","stays":"{WHY}"}}"#);
    let mut said = command("hello", Some(&seed));
    let gone = tell_too(&mut said, &"a".repeat(SEED_MOST + 1));

    assert_eq!(
        gone,
        Some(left_out_for_what_it_was_told(WENT)),
        "why it went, and that the why went with it"
    );
}

// A zone that isn't checked out where its sprout is judged has a
// command written beside the first, which a rule that moves the
// sprout puts in its place: that one's seed says the why too.
#[test]
fn a_sprout_a_rule_moves_with_its_zone_says_why_it_stays_still() {
    let (rules, disk) = basin_shared();
    let home = Path::new("/home/kestrel");
    let asked = serde_json::json!({
        "words": ["tidy", "the", "rows"],
        "folder": "wren",
        "on": "tern",
        STAYS: WHY,
    });
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may say why it stays");
    let mut moved = starting(&asked, home, home, "osprey", &disk).expect("it starts");
    let _ = as_declared(&mut moved, &asked, home, (&[], &rules), &disk);

    let zone = Some(PathBuf::from("banks/tools/wren"));
    assert_eq!(moved.start.zone, zone, "the rule moved it, zone and all");
    let seed = seed_given(&moved.start).expect("a seed");
    assert_eq!(
        seed[STAYS],
        serde_json::json!(WHY),
        "the command it is moved with says the why in its seed: {seed}"
    );
}
