//! A session's asks for entries over a link, counted apart from
//! those asked as the machine's: each kind has its own turns at a
//! link's end, so neither takes one from the other.

use super::*;

/// What skiff's end refuses a session's read with while two asked
/// so are being answered over its link.
const AS_SESSIONS_BUSY: &str = "skiff answers 2 asks by sessions for a session's entries over \
                                one link at once, the most: ask again once one has ended";

/// What skiff's end refuses the machine's read with while two
/// asked so are being answered over its link.
const BUSY: &str = "skiff answers 2 asks for a session's entries over one link at once, the \
                    most: ask again once one has ended";

/// What skiff's end refuses a session's follow with while eight
/// asked so are being answered over its link.
const FOLLOWS_AS_SESSIONS_BUSY: &str = "skiff answers 8 asks by sessions to follow a session's \
                                        entries over one link at once, the most: ask without \
                                        following, and follow again once one has ended";

/// What skiff's end refuses the machine's follow with while eight
/// asked so are being answered over its link.
const FOLLOWS_BUSY: &str = "skiff answers 8 asks to follow a session's entries over one link \
                            at once, the most: ask without following, and follow again once \
                            one has ended";

/// The entries of the session `s1` as an ask names them, to follow
/// where `follows`.
fn entries(follows: bool) -> Value {
    if follows {
        json!({"session": "s1", "follow": true})
    } else {
        json!({"session": "s1"})
    }
}

/// Asks skiff's end, as `ask`, for the entries of the session `s1`
/// as the session `s-osprey-01` asks them, to follow where
/// `follows`.
async fn asked_as(skiff: &mut Skiff, ask: u64, follows: bool) {
    let asked = json!({"ask": ask, "asked": entries(follows), "asker": "s-osprey-01"});
    skiff.hears(&json!({ "Entries": asked })).await;
}

/// The ask skiff's node is put for the session `s-osprey-01` on
/// kestrel, the machine that made skiff, to follow where `follows`.
fn for_session(follows: bool) -> Value {
    json!({"EntriesAs": {
        "from": "kestrel", "asker": "s-osprey-01", "asked": entries(follows),
        "proven": true, "made": true,
    }})
}

/// The next `many` asks skiff's node is put, in whatever order
/// their connections brought them.
async fn put_next(skiff: &mut Skiff, many: usize) -> Vec<Value> {
    let mut put = Vec::new();
    for nth in 1..=many {
        let asked = tokio::time::timeout(PATIENCE, skiff.asks.recv())
            .await
            .unwrap_or_else(|_| panic!("wanted its node put ask {nth} of {many}"));
        put.push(asked.expect("the node tells"));
    }
    put
}

// Agents ask in numbers no person does, and one link carries both
// the person's asks and theirs. Counted together, two agents reading
// had the person's own page of a session on that machine refused,
// and the person's two had every agent's. So a link's end counts
// each kind apart: two of each are put to its node, and a third of
// either is refused at once in its own kind's words.
#[tokio::test]
async fn a_sessions_asks_take_turns_of_their_own_and_none_of_the_machines() {
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    skiff.asked(1).await;
    skiff.asked(2).await;

    asked_as(&mut skiff, 3, false).await;
    asked_as(&mut skiff, 4, false).await;
    asked_as(&mut skiff, 5, false).await;
    skiff.asked(6).await;

    assert_eq!(
        skiff.entered().await,
        (5, json!({ "Failed": AS_SESSIONS_BUSY })),
        "wanted the session's third refused first, in its own kind's words"
    );
    assert_eq!(
        skiff.entered().await,
        (6, json!({ "Failed": BUSY })),
        "wanted the machine's third refused as it was"
    );
    let put = put_next(&mut skiff, 4).await;
    let of = |kind: &Value| put.iter().filter(|asked| *asked == kind).count();
    assert_eq!(
        of(&for_machine("kestrel", true)),
        2,
        "wanted both of the machine's put to its node: {put:?}"
    );
    assert_eq!(
        of(&for_session(false)),
        2,
        "wanted two of the session's put to its node beside them: {put:?}"
    );
    assert_eq!(
        skiff.node_asked(),
        [Value::Null; 0],
        "wanted neither third put to its node"
    );
}

// A follow holds its turn for as long as it stands, so the follows
// agents leave open over one link are bounded apart too: eight a
// session asks stand beside the machine's eight, and a ninth of
// either is refused at once in its own kind's words.
#[tokio::test]
async fn a_sessions_follows_take_turns_of_their_own_and_none_of_the_machines() {
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], true).await;
    for ask in 1..=8 {
        skiff.asked_to_follow(ask).await;
    }

    for ask in 9..=17 {
        asked_as(&mut skiff, ask, true).await;
    }
    skiff.asked_to_follow(18).await;

    assert_eq!(
        skiff.entered().await,
        (17, json!({ "Failed": FOLLOWS_AS_SESSIONS_BUSY })),
        "wanted the session's ninth follow refused first, in its own kind's words"
    );
    assert_eq!(
        skiff.entered().await,
        (18, json!({ "Failed": FOLLOWS_BUSY })),
        "wanted the machine's ninth follow refused as it was"
    );
    let put = put_next(&mut skiff, 16).await;
    let of = |kind: &Value| put.iter().filter(|asked| *asked == kind).count();
    assert_eq!(
        of(&to_follow_for("kestrel")),
        8,
        "wanted each of the machine's eight follows put to its node: {put:?}"
    );
    assert_eq!(
        of(&for_session(true)),
        8,
        "wanted eight of the session's follows put to its node beside them: {put:?}"
    );
    assert_eq!(
        skiff.node_asked(),
        [Value::Null; 0],
        "wanted neither ninth put to its node"
    );
}
