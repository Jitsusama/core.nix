//! What a link's log says of a worker that says other words under
//! many ids this machine keeps as another's: the first few whole,
//! each with its id, and the rest counted.

use super::*;

// Home's journal on 9 December 2026: three rooms older than the rule
// that a worker passes on no word it heard read a sibling's day back,
// each word bare of the label home keeps it by, as that sibling's
// link came back: 427 lines, each a try at writing over another's
// word that is never taken. The line is such a try's only trace, so
// the first sixteen in ten minutes are said whole, each with its id,
// and those past them are counted as the link ends.
#[tokio::test]
async fn other_words_past_the_first_few_under_ids_kept_as_anothers_are_counted() {
    let skiff = Memory::default();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(
        skiff.clone(),
        |connection| Connection {
            worker: true,
            ..connection
        },
        None,
    );
    let held: Vec<String> = (1..=20).map(|n| recent(0, "HBZALA", n)).collect();
    let last = recent(0, "SAK9FZ", 21);
    let body =
        |id: &str, from: &str| json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "done"});
    let message = |id: &str, body: Value| Frame::Message {
        id: id.to_owned(),
        body,
        path: Vec::new(),
    };
    // What a session on osprey said, as skiff keeps it and tells it.
    let ospreys = |id: &String| said_on_worker(body(id, "HBZALA"), "osprey");
    for id in &held {
        skiff.send_here(id, ospreys(id));
    }
    says(&mut far_writing, &opening("tern")).await;
    // Tern says each bare of its label, then one of its own
    // session's, so all before it are judged once that is held.
    let mut again: Vec<Frame> = (held.iter())
        .map(|id| message(id, body(id, "HBZALA")))
        .collect();
    again.extend([present("sak9fz"), message(&last, body(&last, "SAK9FZ"))]);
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
        said.len() == 16 && held[..16].iter().all(|id| whole(id) == 1),
        "the first sixteen are said whole, each with its id, and no other: {said:?}"
    );
    let kept: Vec<Option<Value>> = held.iter().map(|id| skiff.message(id)).collect();
    let stands: Vec<Option<Value>> = held.iter().map(|id| Some(ospreys(id))).collect();
    assert_eq!(kept, stands, "and each stands whole as osprey's word");
    drop((far_reading, far_writing));
    let _ = skiff_end.await;
    let ended = "tern's link ended with 4 more it said again in other words, each under an id \
                 kept here as another's and none of them taken, unsaid past 16 such lines each \
                 10 minutes";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|line| line.ends_with(ended)).count(),
        1,
        "the four past them are counted as the link ends: {said:?}"
    );
}
