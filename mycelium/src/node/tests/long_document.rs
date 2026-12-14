//! A document past what one answer holds, asked of a node a piece an
//! ask: the pieces make the text whole, each writes within one answer,
//! a text written since its first piece is sent no piece of, and a
//! piece is held to every term a document is sent on.

use serde_json::{Value, json};

use super::agent_machines::answers;
use super::*;

/// The quest whose plan is asked for.
const QUEST: &str = "QEST-20261116-KESTRL";

/// Its plan, by the name its hypha lists.
const PLAN: &str = "plans/PLAN-20261116-HOVERS.md";

/// The most bytes one answer holds of a document, as the node has it.
const ONE_ANSWER: usize = 256 * 1024;

/// What a refusal of a piece ends on: the ask that begins again.
const AGAIN: &str = "ask again with `begins` 0 and no `hash`";

/// A text of `lines` lines, each its number and sixty letters: long
/// enough past four thousand lines that no one answer holds it.
fn lined(lines: usize) -> String {
    let each = |line: usize| format!("{line:06} {}\n", "hovering ".repeat(7));
    (0..lines).map(each).collect::<Vec<String>>().concat()
}

/// A node on skiff whose store, in `dir`, holds the quest with a
/// README opening with `front` and its plan saying `plan`.
fn holding(dir: &Path, front: &str, plan: impl AsRef<[u8]>) -> Shared<Memory> {
    let store = dir.join("quests");
    fs::create_dir_all(store.join(QUEST).join("plans")).expect("the quest's folders");
    let readme = format!("{front}# Teach Kestrel to Hover\n");
    fs::write(store.join(QUEST).join("README.md"), readme).expect("its README");
    fs::write(store.join(QUEST).join(PLAN), plan).expect("its plan");
    let mut node = made_for(dir, &[]);
    let index = Arc::new(hyphae::Hyphae::at(Some(store.clone())));
    node.documents = Arc::new(document::Documents::of(Some(store), Arc::clone(&index)));
    node.hyphae = index;
    node
}

/// A node as [`holding`] has it, the quest active and marked for
/// nothing.
fn hovering(dir: &Path, plan: impl AsRef<[u8]>) -> Shared<Memory> {
    holding(dir, "---\nstatus: active\n---\n", plan)
}

/// What the node answers an ask for the piece of the plan that begins
/// `begins` bytes in, saying `hash` where it says one: what stands
/// under `Ok` and `Hypha`, or the refusal's words.
async fn piece(node: &Shared<Memory>, begins: usize, hash: Option<&str>) -> Result<Value, String> {
    let mut asked = json!({"quest": QUEST, "document": PLAN, "begins": begins});
    if let Some(hash) = hash {
        asked["hash"] = json!(hash);
    }
    let mut answered = answers(node, json!({"HyphaPiece": asked})).await;
    match answered.get("Err").and_then(Value::as_str) {
        Some(why) => Err(why.to_owned()),
        None => Ok(answered["Ok"]["Hypha"].take()),
    }
}

/// The text, the length and the hash the piece in `answer` says.
fn said(answer: &Value) -> (&str, u64, &str) {
    let piece = &answer["document"]["Piece"];
    let text = piece["text"].as_str().expect("a piece's text");
    let of = piece["of"].as_u64().expect("the whole text's length");
    (text, of, piece["hash"].as_str().expect("its hash"))
}

/// Every piece of the plan, asked one after another as a reader asks
/// them, each from where the one before ended under the first's hash.
async fn pieces(node: &Shared<Memory>) -> Vec<Value> {
    let first = piece(node, 0, None).await.expect("the first piece");
    let (text, of, hash) = said(&first);
    let (mut read, hash) = (text.len(), hash.to_owned());
    let of = usize::try_from(of).expect("a length");
    let mut all = vec![first];
    while read < of {
        let next = piece(node, read, Some(&hash))
            .await
            .expect("the next piece");
        read += said(&next).0.len();
        all.push(next);
    }
    all
}

// A plan of half a megabyte, too long for one answer, comes whole
// where it is asked a piece an ask: each piece begins where the one
// before ended, says one hash
// and one length, ends on a line's end while more follows, and writes
// within what one answer holds; the first rides beside the quest's
// record and no later one does.
#[tokio::test]
async fn a_document_past_one_answer_comes_whole_a_piece_an_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let plan = lined(8_000);
    let node = hovering(dir.path(), &plan);

    let whole_asked = answers(&node, json!({"Hypha": {"quest": QUEST, "document": PLAN}})).await;
    assert_eq!(
        whole_asked["Ok"]["Hypha"]["document"],
        json!({"Kept": "Long"}),
        "asked for whole, it is kept as too long: {whole_asked}"
    );
    let all = pieces(&node).await;

    let whole: String = all.iter().map(|one| said(one).0).collect();
    assert_eq!(
        whole.len(),
        plan.len(),
        "the pieces are as long as the plan"
    );
    assert!(whole == plan, "and say it letter for letter");
    assert!(all.len() > 1, "in more than one piece: {}", all.len());
    let (_, of, hash) = said(&all[0]);
    let mut begins = 0;
    for (nth, one) in all.iter().enumerate() {
        let (text, length, hashed) = said(one);
        assert_eq!(
            one["document"]["Piece"]["begins"],
            json!(begins),
            "piece {nth} begins where the one before ended"
        );
        assert_eq!((length, hashed), (of, hash), "piece {nth} says one text");
        let written = serde_json::to_string(text).expect("JSON").len();
        assert!(
            written <= ONE_ANSWER + 2,
            "piece {nth} writes within one answer: {written}"
        );
        let last = nth + 1 == all.len();
        assert!(
            last || text.ends_with('\n'),
            "piece {nth}, with more to follow, ends on a line's end"
        );
        assert_eq!(
            one["record"].is_null(),
            nth > 0,
            "the record rides beside the first piece alone: piece {nth}"
        );
        begins += text.len();
    }
    assert_eq!(
        all[0]["record"]["id"],
        json!(QUEST),
        "the quest's own record"
    );
    assert_eq!(
        of,
        u64::try_from(plan.len()).expect("a length"),
        "its length"
    );
}

// Half of one text and half of another read as a whole one. A node
// keeps nothing between pieces, so the reader says back the hash its
// first piece gave, and a plan written since is sent no piece of: the
// refusal names the plan and ends on the ask that begins again. A
// plan short enough by then is whole to an ask that begins again, and
// no piece to one that reads on.
#[tokio::test]
async fn a_document_written_since_its_first_piece_is_sent_no_piece_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = hovering(dir.path(), lined(8_000));
    let first = piece(&node, 0, None).await.expect("the first piece");
    let (text, _, hash) = said(&first);
    let (read, hash) = (text.len(), hash.to_owned());
    let written = format!(
        "{PLAN} of {QUEST} was written since its first piece was read, so no piece of the \
         older text is sent: {AGAIN}"
    );
    let plan = dir.path().join("quests").join(QUEST).join(PLAN);

    fs::write(&plan, lined(8_001)).expect("written again, a line longer");
    assert_eq!(
        piece(&node, read, Some(&hash)).await,
        Err(written.clone()),
        "the next piece of a plan written since is refused"
    );
    let again = piece(&node, 0, None).await.expect("begun again");
    assert_ne!(said(&again).2, hash, "and begun again it says another hash");

    fs::write(&plan, "# Short Now\n").expect("written again, short");
    assert_eq!(
        piece(&node, read, Some(&hash)).await,
        Err(written),
        "nor is a piece sent of one short enough by now"
    );
    let whole = piece(&node, 0, None).await.expect("begun again");
    assert_eq!(
        whole["document"],
        json!({"Said": "# Short Now\n"}),
        "which an ask that begins again is sent whole"
    );
}

// A reader that asks amiss is told so in words that end on the ask
// that works: a piece past the first with no hash, one that would
// begin past the text's end, and one that would begin inside a
// letter.
#[tokio::test]
async fn a_piece_asked_where_none_begins_or_with_no_hash_is_refused_on_the_ask_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A letter of three bytes opens the plan.
    let plan = format!("\u{2603}{}", lined(8_000));
    let node = hovering(dir.path(), &plan);
    let first = piece(&node, 0, None).await.expect("the first piece");
    let hash = said(&first).2.to_owned();

    assert_eq!(
        piece(&node, 3, None).await,
        Err(format!(
            "a piece of {PLAN} of {QUEST} past its first is asked with the `hash` its first \
             piece gave, and this ask says none, so no piece is sent: {AGAIN}"
        )),
        "a piece past the first asked with no hash"
    );
    for nowhere in [1, plan.len(), plan.len() + 9] {
        assert_eq!(
            piece(&node, nowhere, Some(&hash)).await,
            Err(format!(
                "no piece of {PLAN} of {QUEST} begins at byte {nowhere}, so none is sent: {AGAIN}"
            )),
            "a piece asked to begin at byte {nowhere}"
        );
    }
    let after = piece(&node, 3, Some(&hash))
        .await
        .expect("after the letter");
    assert!(
        said(&after).0.starts_with("000000 "),
        "one that begins between two letters is sent: {after}"
    );
}

// A piece is of a text that would be sent whole were it shorter: each
// ask reads the plan whole and judges it whole, so no piece leaves a
// plan that holds a token past where the piece ends, a plan of a quest
// that keeps its documents home, one that is no text, one its hypha
// doesn't name, or one past the most a node sends in pieces.
#[tokio::test]
async fn a_piece_is_held_to_every_term_a_document_is_sent_on() {
    let token = format!("\nkes_{}\n", "a1B2c3".repeat(6));
    let kept = |answer: Result<Value, String>| answer.map(|mut answer| answer["document"].take());
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = hovering(dir.path(), lined(8_000) + &token);
    assert_eq!(
        kept(piece(&node, 0, None).await),
        Ok(json!({"Kept": "Token"})),
        "a token on the plan's last line keeps its first piece"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = holding(dir.path(), "---\ndocuments: home\n---\n", lined(8_000));
    assert_eq!(
        kept(piece(&node, 0, None).await),
        Ok(json!({"Kept": "Home"})),
        "a quest that keeps its documents home sends no piece"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let beside = dir.path().join("quests").join(QUEST).join("attachments");
    fs::create_dir_all(&beside).expect("the quest's attachments");
    fs::write(beside.join("NOTES.md"), "a note\n").expect("a note there");
    let node = hovering(dir.path(), lined(8_000) + "\0");
    assert_eq!(
        piece(&node, 0, None).await,
        Err("the document isn't text".to_owned()),
        "a byte of nothing past the first piece makes it no text"
    );
    // The first is no file; the second is one that stands in the
    // quest's folder and its hypha doesn't name; the rest are the
    // words of views, which name no document a piece is of.
    let others = "plans/PLAN-20261116-OTHERS.md";
    for name in [others, "attachments/NOTES.md", "open", "cell", "cells"] {
        let asked = json!({"quest": QUEST, "document": name, "begins": 0});
        let unnamed = answers(&node, json!({"HyphaPiece": asked})).await;
        assert_eq!(
            unnamed,
            json!({"Err": "the quest's hypha names no such document"}),
            "a piece of {name}, which its hypha doesn't name"
        );
    }

    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = hovering(dir.path(), lined(60_000));
    assert_eq!(
        kept(piece(&node, 0, None).await),
        Ok(json!({"Kept": "Long"})),
        "a plan past four mebibytes is kept as too long, a piece asked or not"
    );
}

// A piece's bound is what it writes, not what it holds: a control
// letter writes as six bytes and a quote as two, so a plan of them
// comes in pieces far shorter than one answer's bytes of text, each
// still within one answer as written, cut between two letters where
// no line ends.
#[tokio::test]
async fn a_piece_of_letters_that_write_long_still_writes_within_one_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let plan = "\u{1}\"\u{e9}".repeat(120_000);
    let node = hovering(dir.path(), &plan);

    let all = pieces(&node).await;

    let whole: String = all.iter().map(|one| said(one).0).collect();
    assert!(whole == plan, "the pieces say the plan letter for letter");
    for (nth, one) in all.iter().enumerate() {
        let written = serde_json::to_string(said(one).0).expect("JSON").len();
        assert!(
            written <= ONE_ANSWER + 2,
            "piece {nth} writes within one answer: {written}"
        );
    }
    assert!(
        all.len() >= 4,
        "480,000 bytes that write as 1,200,000 come in four pieces or more: {}",
        all.len()
    );
}
