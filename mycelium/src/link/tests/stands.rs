//! How sessions stand on a machine, asked over its link: what
//! skiff's end does with the other end's ask.
//!
//! On 10 December 2026 a node told a lane as ended whose session ran
//! yet on the room it was held on. A node answers how a session
//! stands to whoever asks at its socket, and nothing carried that
//! ask between machines, so the node that would tell of a lane
//! couldn't read it first. These tests say the ask by its words, as
//! a build from before it would hear them, and hold the answering
//! end to three things: it hands the ask to its own node as that
//! node hears it from any asker, only for an end something proved,
//! and only where it names no more than a node answers of.

use super::*;

// What sessions use here, asked and handed on the same way.
mod uses;

// A machine's own sessions, asked over its link.
mod sessions_here;

// A window joined back, asked of the end that dialled.
mod joins_back;

// The moves a machine holds, asked over its link by a worker it made.
mod moves_here;

/// What skiff, a machine kestrel made, answers each ask of `asks` that
/// `carrier` makes by the lines `asked`, as JSON, and what its node
/// was asked for them.
pub(super) async fn stands_asked_of_skiff(
    carrier: Carrier,
    asked: &str,
    asks: &[u64],
) -> (Vec<Value>, Vec<Value>) {
    asked_of_skiff(carrier, asked, asks, braking_node).await
}

/// What skiff answers each ask of `asks` that `carrier` makes by the
/// lines `asked`, as JSON, and what the node that `node` stands at
/// its socket was asked for them.
async fn asked_of_skiff(
    carrier: Carrier,
    asked: &str,
    asks: &[u64],
    node: impl FnOnce(&std::path::Path) -> mpsc::UnboundedReceiver<Value>,
) -> (Vec<Value>, Vec<Value>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let starting = steering(&kept);
    let node = node(&starting.node);
    let (lines, far) = skiff_opened_by(carrier, &kept, starting).await;
    answers_of_skiff(lines, far, node, asked, asks).await
}

/// What skiff's end, read by `lines` and told by `far`, answers each
/// ask of `asks` made by the lines `asked`, as JSON, and what `node`
/// heard its node asked for them.
async fn answers_of_skiff(
    mut lines: FarLines,
    mut far: WriteHalf<DuplexStream>,
    mut node: mpsc::UnboundedReceiver<Value>,
    asked: &str,
    asks: &[u64],
) -> (Vec<Value>, Vec<Value>) {
    far.write_all(asked.as_bytes()).await.expect("it asks");
    let mut answers = started_for(&mut lines, asks).await;
    let answers = asks
        .iter()
        .map(|ask| answers.remove(ask).expect("answered"))
        .map(|reply| serde_json::to_value(reply).expect("a reply is JSON"))
        .collect();
    // Each ask is answered only once its node answered or its end
    // refused it, so all the node was asked is heard by now.
    let node_asked = std::iter::from_fn(|| node.try_recv().ok()).collect();
    (answers, node_asked)
}

/// The line that asks, as the ask numbered `ask`, how `sessions`
/// stand.
fn asks_of(ask: u64, sessions: &[String]) -> String {
    format!(
        "{}\n",
        json!({"Stands": {"ask": ask, "sessions": sessions}})
    )
}

// Only the node of the machine a lane was held on reads its holds,
// so the node that would tell of the lane asks it over their link,
// and the end hands the ask to its node as any asker's at its
// socket, for an end something proved to be the machine it says and
// for no other: how a session stands here is said to no end that
// only says a name.
#[tokio::test]
async fn an_ask_how_sessions_stand_is_handed_to_its_node_for_an_end_something_proved_alone() {
    let answered = json!({"Ok": {"Stays": {"machine": "skiff", "stands": "as skiff read it"}}});
    let sessions = ["s-harbour".to_owned(), "s-wren".to_owned()];
    for carrier in [Carrier::Sibling, Carrier::Maker, Carrier::Line] {
        let (answers, asked) = stands_asked_of_skiff(carrier, &asks_of(1, &sessions), &[1]).await;
        assert_eq!(
            answers,
            std::slice::from_ref(&answered),
            "{carrier:?}: what its node answered goes back as it answered"
        );
        assert_eq!(
            asked,
            [json!({"Stands": ["s-harbour", "s-wren"]})],
            "{carrier:?}: its node is asked as any asker at its socket asks it"
        );
    }
    let before = crate::lines::said().len();
    let twice = format!("{}{}", asks_of(1, &sessions), asks_of(2, &sessions));
    let (answers, asked) = stands_asked_of_skiff(Carrier::Unkeyed, &twice, &[1, 2]).await;
    let why = "skiff says how sessions stand here only over a link something proved the \
               other end of, which this one isn't";
    // An end no key proved is refused.
    let said = makers::refused_alike(&answers, &asked, before, why);
    let line = format!(
        "kestrel asked how sessions stand here, refused: {why}; said once a reason while \
         this link stands"
    );
    assert_eq!(
        said,
        [line],
        "and skiff's log says who was refused, and why, once for the two"
    );
}

// The other end chooses what it names, and the node says what it is
// handed. A node answers of 256 sessions an ask at the most, and a
// session is named in 128 bytes at the most, so an ask that names
// more is refused at this end in one fixed line, its node asked
// nothing, and the log says so once while the link stands.
#[tokio::test]
async fn an_ask_how_sessions_stand_that_names_more_than_its_bound_is_refused_at_the_end() {
    let many: Vec<String> = (0..257).map(|one| format!("s-{one}")).collect();
    let long = ["s".repeat(129)];
    let asked = format!("{}{}", asks_of(1, &many), asks_of(2, &long));
    let before = crate::lines::said().len();
    let (answers, node_asked) = stands_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    let why = "skiff takes no ask how sessions stand that names more than 256 of them or \
               one past 128 bytes";
    let said = makers::refused_alike(&answers, &node_asked, before, why);
    assert_eq!(said.len(), 1, "said once for the two: {said:?}");
    // At the bound each is handed on as it was.
    let (many, long) = (&many[..256], ["s".repeat(128)]);
    let asked = format!("{}{}", asks_of(1, many), asks_of(2, &long));
    let (_, node_asked) = stands_asked_of_skiff(Carrier::Maker, &asked, &[1, 2]).await;
    assert_eq!(node_asked.len(), 2, "one that names no more is handed on");
}
