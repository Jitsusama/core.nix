//! Which words under an id kept as another's a link's log counts:
//! the kept word with nothing but its label gone, and no other. And
//! that the count is said by the clock while the link stands.

use super::*;

/// A message `from` said under `id`, whose text is `text`.
fn body(id: &str, from: &str, text: &str) -> Value {
    json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": text})
}

/// The frame that says `body` under `id`.
fn message(id: &str, body: Value) -> Frame {
    Frame::Message {
        id: id.to_owned(),
        body,
        path: Vec::new(),
    }
}

/// Skiff's store, keeping each of `held` as a word a session on
/// osprey said, `done`.
fn keeping(held: &[String]) -> Memory {
    let skiff = Memory::default();
    for id in held {
        skiff.send_here(id, said_on_worker(body(id, "HBZALA", "done"), "osprey"));
    }
    skiff
}

/// A link's far end as a worker's, which tern plays.
fn a_workers(connection: Connection) -> Connection {
    Connection {
        worker: true,
        ..connection
    }
}

// Our council on the count (000020: F2, F12): every kind of other
// words spent the one count, so a worker that said sixteen it cared
// nothing for had each try after them go unnamed, and what a journal
// said of a room found to be another's was a number. Only the kept
// word bare of its label, which aims at nothing, is counted.
#[tokio::test]
async fn other_words_in_earnest_are_named_each_behind_sixteen_bare_of_their_label() {
    let held: Vec<String> = (1..=19).map(|n| recent(0, "HBZALA", n)).collect();
    let last = recent(0, "SAK9FZ", 20);
    let skiff = keeping(&held);
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), a_workers, None);
    says(&mut far_writing, &opening("tern")).await;
    // Sixteen bare of their label, then another text, then the label
    // kept over another text, then one more bare of its label. The
    // last is its own session's, so all before it are judged once it
    // is held.
    let mut again: Vec<Frame> = (held[..16].iter())
        .map(|id| message(id, body(id, "HBZALA", "done")))
        .collect();
    let mut relabelled = said_on_worker(body(&held[17], "HBZALA", "done"), "osprey");
    relabelled["text"] = json!("[said on osprey, a worker machine] undone");
    again.extend([
        message(&held[16], body(&held[16], "HBZALA", "undone")),
        message(&held[17], relabelled),
        message(&held[18], body(&held[18], "HBZALA", "done")),
        present("sak9fz"),
        message(&last, body(&last, "SAK9FZ", "last")),
    ]);
    says(&mut far_writing, &again).await;
    until(&skiff, |store| store.message(&last).is_some()).await;
    let refused = "which a worker can't write over";
    let said = crate::lines::said().into_iter();
    let said: Vec<String> = said.filter(|line| line.contains(refused)).collect();
    let whole = |id: &String| {
        let line = format!(
            "tern said {id} again in other words, kept here as said on osprey, {refused}, \
             so it isn't taken"
        );
        said.iter().filter(|said| said.ends_with(&line)).count()
    };
    assert!(
        said.len() == 18 && held[..18].iter().all(|id| whole(id) == 1),
        "the two in earnest are named whole past the sixteen, each with its id: {said:?}"
    );
    drop((far_reading, far_writing));
    let _ = skiff_end.await;
    let ended = "tern's link ended with 1 more it said again in other words";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|line| line.contains(ended)).count(),
        1,
        "and the one bare of its label past them is counted: {said:?}"
    );
}

// Our council (000020: F1, F6): only the link's end was seen to say
// the count, and the rooms that said such words keep their links for
// days. The count is said at a keep once its time is up, though no
// more is said, and the link's end then says none.
#[tokio::test]
async fn a_count_of_words_bare_of_their_label_is_said_by_the_clock_while_the_link_stands() {
    let held: Vec<String> = (1..=17).map(|n| recent(0, "HBZALA", n)).collect();
    let last = recent(0, "SAK9FZ", 18);
    let skiff = keeping(&held);
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), a_workers, None);
    says(&mut far_writing, &opening("tern")).await;
    let mut again: Vec<Frame> = (held.iter())
        .map(|id| message(id, body(id, "HBZALA", "done")))
        .collect();
    again.extend([
        present("sak9fz"),
        message(&last, body(&last, "SAK9FZ", "last")),
    ]);
    says(&mut far_writing, &again).await;
    until(&skiff, |store| store.message(&last).is_some()).await;
    // The time the lines said whole are counted over passes, and
    // tern says no more.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(601)).await;
    tokio::time::resume();
    let counted = said_holding("tern said 1 more again in other words").await;
    assert!(
        counted.ends_with(
            "each under an id kept here as another's and none of them taken, unsaid past 16 \
             such lines each 10 minutes"
        ),
        "the count says what was counted: {counted}"
    );
    drop((far_reading, far_writing));
    let _ = skiff_end.await;
    let said = crate::lines::said();
    let counts = |words: &str| said.iter().filter(|line| line.contains(words)).count();
    assert_eq!(
        (
            counts("tern said 1 more again in other words"),
            counts("tern's link ended with")
        ),
        (1, 0),
        "it is said the once, by the clock, and the link's end says none: {said:?}"
    );
}
