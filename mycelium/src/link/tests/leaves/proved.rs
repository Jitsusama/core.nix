//! Whether a line says its sender was proved as it crosses a link.
//! A node writes `from_proved` into a line as it is sent, where it
//! proved the asking process to be the session the line names. A
//! session's account writes the mesh's folder on a machine where
//! it runs as the person, so a file there may say the key too. An
//! end sends the key only for a line its node keeps as proved, and
//! keeps so a line another machine's end sent with it.

use super::*;

/// The key a node writes into a line whose sender it proved.
const KEY: &str = "from_proved";

/// Lays in `skiff`'s store a line that says its sender was proved,
/// the `n`th, sent `ms_ago`, as a session writing the folder
/// could; its id.
fn laid_as_proved(skiff: &Memory, ms_ago: i64, n: usize) -> String {
    let id = recent(ms_ago, "TIDE01", n);
    let mut body = json!({"id": id, "from": "TIDE01", "to": ["@WREN09"], "text": "a line"});
    body[KEY] = json!(true);
    skiff.send_here(&id, body);
    id
}

// A line laid in the folder is read by an end at a catch-up and as
// its change is told. Either way it goes, as every line does, and
// says nothing of its sender where it arrives.
#[tokio::test]
async fn a_line_laid_in_the_store_as_proved_crosses_a_link_without_the_key() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let before = laid_as_proved(&skiff, 3_000, 0);
    apart_since(&skiff, &kestrel, 60_000);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&kestrel, |store| store.message(&before).is_some()).await;
    let live = laid_as_proved(&skiff, 0, 1);
    until(&kestrel, |store| store.message(&live).is_some()).await;

    for (id, road) in [(&before, "a catch-up"), (&live, "a change told")] {
        let arrived = kestrel.message(id).expect("it arrived");
        assert_eq!(
            arrived.get(KEY),
            None,
            "{road} sent a key its node never wrote: {arrived}"
        );
    }
}

// A line wren's end sends with the key is wren's node's word, so
// skiff keeps it as proved and its own link with kestrel sends it
// on saying so: a line marked where it was said arrives marked two
// machines on.
#[tokio::test]
async fn a_line_another_machines_end_sent_as_proved_is_sent_on_as_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (dir.path(), true), SIBLING).await;
    let id = recent(0, "wren-1", 0);
    let mut body = json!({"id": id, "from": "wren-1", "to": ["@WCJQSG"], "text": "done"});
    body[KEY] = json!(true);
    let said = Frame::Message {
        id: id.clone(),
        body,
        path: Vec::new(),
    };
    says(&mut writing, &[reached_by("wren-1", &[]), said]).await;
    until(&skiff, |store| store.message(&id).is_some()).await;

    apart_since(&skiff, &kestrel, 60_000);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&kestrel, |store| store.message(&id).is_some()).await;
    let arrived = kestrel.message(&id).expect("it arrived");
    assert_eq!(
        arrived.get(KEY),
        Some(&json!(true)),
        "wren's node's word was lost on the way: {arrived}"
    );
}
