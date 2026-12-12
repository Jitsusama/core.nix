//! A sprout that names no quest, whose session makes one as it ever
//! did, word for word.

use super::*;

/// What a session that makes a quest of the words `tidy the rows`
/// is told first, where no cell is named as the one it came from.
const MAKES_A_QUEST: &str = "The person sprouted this session from their words: \"tidy the \
    rows\". Make them a quest of its own now: call quest create with kind quest, priority \
    driving, a title of your own drawn from them, and note set to their words as they said \
    them. No quest is loaded here, so it is made at the top of the tree and loaded. The \
    whole quest is yours: plan it, build it, merge what passes its checks, and tell the \
    person what it needs from them as it comes, each line saying the work, why it exists, \
    where it stands and what you ask. Nobody else loads it.";

// The lead's ruling of 11 December 2026 on a sprout that names the
// quest its session works: one that names none is as it was, word
// for word, and its seed is of the first shape, which every
// harness laid makes a quest from.
#[test]
fn a_sprout_naming_no_quest_has_its_session_make_one_from_a_seed_of_the_first_shape() {
    let home = Path::new("/home/kestrel");
    let asked = starting(
        &sprouting("tidy the rows", Some("src/rows"), Some("tern")),
        home,
        home,
        "osprey",
        &Held::of(&[], &[]),
    )
    .expect("it starts")
    .start;

    assert_eq!(
        first_text(&asked),
        MAKES_A_QUEST,
        "told to make a quest, whole"
    );
    let seed = seed_given(&asked).expect("a seed");
    let id = seed["id"].clone();
    assert_eq!(
        seed,
        serde_json::json!({"v": 1, "words": "tidy the rows", "id": id}),
        "its seed is of the first shape and names no quest"
    );
    let said = serde_json::to_value(&asked).expect("a start is JSON");
    assert_eq!(said.get("quest"), None, "nor does its start: {said}");
}
