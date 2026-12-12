//! The tests of the quest a sprout names at the node's own socket,
//! held to a quest's id before anything of it is judged.
//!
//! The lead's term of 12 December 2026 on the words: a refusal ends
//! on the call that shows its asker what works where it stands, and
//! one a socket makes names its node's own realm in that call.

use super::*;

#[tokio::test]
async fn a_quest_that_is_no_id_is_refused_at_the_nodes_own_socket_naming_its_realms_list() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let mut asked = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout said");
    asked["quest"] = json!("not a quest");
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may name its quest");

    let answered = skiff.sprouted_within(asked, PATIENCE).await;

    let Answer::Refused(refused) = answered else {
        panic!("a quest that is no id is refused by a code: {answered:?}");
    };
    assert_eq!(
        (refused.code, refused.why.as_str()),
        (
            flow::Code::NotACell,
            "\"not a quest\" isn't a quest's id, so nothing was started: the key quest takes \
             one to 40 letters, digits and dashes with no dash first, as a quest's id is \
             written: `mycelium --realm work hyphae list` lists them"
        ),
        "by the code a launcher knows, ending on the call that lists them in its realm"
    );
    assert_eq!(
        fs::read_dir(dir.path().join("held")).map_or(0, Iterator::count),
        0,
        "and nothing was held for it"
    );
}
