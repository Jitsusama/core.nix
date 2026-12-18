//! Where an end strikes the key that says a line's sender was
//! proved. A node proves who asked for the words a line was sent
//! in, and its end says as a link opens that its node strikes a key
//! it never wrote. A session's account writes the mesh's folder on
//! a machine where it runs as the person, so the file of a line the
//! node proved may be written again there, and an end from before
//! the key sends a file whole. So an end sends the key only on the
//! words its node keeps as proved, and takes it only from an end
//! that says it strikes one.

use super::*;
use crate::link::tests::makers::skiffs_end;

/// The key a node writes into a line whose sender it proved.
const KEY: &str = "from_proved";

/// What an end says in its hello where its node strikes a key it
/// never wrote.
const STRIKES: &str = "proves_from";

/// A line wren's end sends with the key, the `n`th: its id and its
/// frame.
fn said_as_proved(n: usize) -> (String, Frame) {
    let id = recent(0, "wren-1", n);
    let mut body = json!({"id": id, "from": "wren-1", "to": ["@WCJQSG"], "text": "done"});
    body[KEY] = json!(true);
    let said = Frame::Message {
        id: id.clone(),
        body,
        path: Vec::new(),
    };
    (id, said)
}

// Skiff keeps as proved the line wren's end sent with the key. Its
// file written again under the same id, saying other words, goes
// to kestrel as every line does, and without the key.
#[tokio::test]
async fn a_proved_lines_file_written_again_in_other_words_crosses_without_the_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (dir.path(), true), SIBLING).await;
    let (id, said) = said_as_proved(0);
    says(&mut writing, &[reached_by("wren-1", &[]), said]).await;
    until(&skiff, |store| store.message(&id).is_some()).await;

    let mut again = skiff.message(&id).expect("skiff holds the line");
    again["text"] = json!("undone");
    again[KEY] = json!(true);
    skiff.miss(&id, again);
    apart_since(&skiff, &kestrel, 60_000);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&kestrel, |store| store.message(&id).is_some()).await;
    let arrived = kestrel.message(&id).expect("it arrived");
    assert_eq!(
        (arrived.get("text"), arrived.get(KEY)),
        (Some(&json!("undone")), None),
        "words no node proved crossed as proved: {arrived}"
    );
}

// Wren's end is from before the key: its hello says nothing of
// striking one, and it sends a file whole, whoever wrote the key
// into it. Skiff keeps the line it sends, and keeps it without the
// key, so the line goes on to kestrel without it.
#[tokio::test]
async fn a_key_from_an_end_that_doesnt_say_it_strikes_one_is_not_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let (_end, _lines, mut writing) = skiffs_end(
        &skiff,
        (dir.path(), true),
        SIBLING,
        (1 << 16, |connection| connection),
    );
    for frame in SIBLING.opening(&["lane-9"], "link-older") {
        let mut said = serde_json::to_value(&frame).expect("a frame is said");
        if let Some(hello) = said.get_mut("Hello").and_then(Value::as_object_mut) {
            hello.remove(STRIKES);
        }
        let line = format!("{said}\n");
        let written = writing.write_all(line.as_bytes()).await;
        written.expect("the far end speaks");
    }
    until(&skiff, |store| {
        let said = store.presences();
        said.iter().any(|one| one.session == "link-older")
    })
    .await;

    let (id, said) = said_as_proved(0);
    says(&mut writing, &[reached_by("wren-1", &[]), said]).await;
    until(&skiff, |store| store.message(&id).is_some()).await;
    let kept = skiff.message(&id).expect("skiff holds the line");
    assert_eq!(
        kept.get(KEY),
        None,
        "skiff kept the key of an end that strikes none: {kept}"
    );

    apart_since(&skiff, &kestrel, 60_000);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&kestrel, |store| store.message(&id).is_some()).await;
    let arrived = kestrel.message(&id).expect("it arrived");
    assert_eq!(
        arrived.get(KEY),
        None,
        "and sent it on as proved: {arrived}"
    );
}
