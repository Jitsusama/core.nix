//! A worker's line that waited here for its sender's presence and
//! was let go: whoever answers to the name it was signed with is
//! told which line, by which machine, and a way that works.

use super::*;

/// The way that works, which each telling ends on.
const WAY: &str = "If it was yours, say it again; a program that is no session says its line \
                   with `mycelium send --program NAME`.";

/// Skiff's connection as one to a worker, which tern plays.
const WORKER: fn(Connection) -> Connection = |connection| Connection {
    worker: true,
    ..connection
};

/// Each telling `store` holds, under skiff's node's name, of the
/// line `id` let go: whom it is said to and what it says.
fn told_let_go(store: &Memory, id: &str) -> Vec<(Value, String)> {
    let opens = format!("skiff let go of line {id}, said on tern as ");
    (store.message_ids(0).iter())
        .filter_map(|held| store.message(held))
        .filter(|body| body["from"] == json!("mycelium@skiff"))
        .filter_map(|body| {
            let text = body["text"].as_str()?;
            (text.starts_with(&opens)).then(|| (body["to"].clone(), text.to_owned()))
        })
        .collect()
}

// PLS8QX's finding (37638cab), row 1065: an end held a worker's line
// two minutes for a presence, let it go and wrote a line of its own
// log, so the session that said it read the line as sent. The end
// now writes a finding to the name the line was signed with, which
// goes to the worker once a session of its says it is reached by
// that name: the moment saying the line again is taken.
#[tokio::test(start_paused = true)]
async fn a_line_let_go_at_its_time_is_told_to_its_sayer_once_a_session_says_its_name() {
    let skiff = Memory::default();
    let (_skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), WORKER, None);
    let mut lines = BufReader::new(far_reading).lines();
    let (lost, settled) = (recent(0, "LOOKED", 1), recent(0, "another", 2));
    says(&mut far_writing, &tern_opens()).await;
    says(
        &mut far_writing,
        &[
            signed(&lost, "LOOKED"),
            present("another"),
            signed(&settled, "another"),
        ],
    )
    .await;
    until(&skiff, |store| store.message(&settled).is_some()).await;
    tokio::time::advance(waiting::WAITS_FOR + LOOK_EVERY).await;
    let let_go = format!("tern said {lost} as LOOKED, which holds no presence through it");
    said_holding(&format!("{let_go} within 120 s of it")).await;

    let told = told_let_go(&skiff, &lost);
    assert_eq!(told.len(), 1, "one telling of the line let go: {told:?}");
    let (to, text) = &told[0];
    assert_eq!(
        *to,
        json!(["@LOOKED"]),
        "said to the name it was signed with"
    );
    assert!(
        text.contains("it waited 120 s on skiff for a session of tern's that answers to LOOKED")
            && text.contains("so skiff took it no further")
            && text.ends_with(WAY),
        "which line, held by which machine, and a way that works: {text}"
    );

    let one = Frame::presence("one", json!({"session": "one", "addresses": ["LOOKED"]}));
    says(&mut far_writing, &[one]).await;
    let tells = |frame: &Frame| {
        matches!(frame, Frame::Message { body, .. }
            if body["text"].as_str().is_some_and(|said| said.contains(&lost)))
    };
    heard_until(&mut lines, tells).await;
}

// A worker says what it likes, so only so many wait and the oldest
// goes for one more: that one's sayer is told as one whose time ran
// out is, and none that still waits is.
#[tokio::test]
async fn the_oldest_line_let_go_for_one_more_is_told_to_its_sayer() {
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = skiff_over(skiff.clone(), WORKER, None);
    let ids: Vec<String> = (0..=waiting::MOST)
        .map(|n| recent(0, "NOBODY", n))
        .collect();
    let settled = recent(0, "another", waiting::MOST + 1);
    let said: Vec<Frame> = (ids.iter().map(|id| signed(id, "NOBODY")))
        .chain([present("another"), signed(&settled, "another")])
        .collect();
    says(&mut far_writing, &tern_opens()).await;
    says(&mut far_writing, &said).await;
    until(&skiff, |store| store.message(&settled).is_some()).await;

    let told = told_let_go(&skiff, &ids[0]);
    assert_eq!(told.len(), 1, "one telling of the oldest: {told:?}");
    let (to, text) = &told[0];
    assert_eq!(
        *to,
        json!(["@NOBODY"]),
        "said to the name it was signed with"
    );
    assert!(
        text.contains("behind 64 more that waited so") && text.ends_with(WAY),
        "why it went, and a way that works: {text}"
    );
    assert!(
        ids[1..].iter().all(|id| told_let_go(&skiff, id).is_empty()),
        "one that still waits is told as let go"
    );
}

// What a link left waiting as it ended is let go by its machine's
// watch where no link comes for it: no end stands to tell of it, so
// the watch does.
#[tokio::test(start_paused = true)]
async fn a_line_let_go_with_no_link_standing_is_told_to_its_sayer() {
    let skiff = Memory::default();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), WORKER, None);
    let lost = recent(0, "NOBODY", 1);
    says(&mut far_writing, &tern_opens()).await;
    says(&mut far_writing, &[signed(&lost, "NOBODY")]).await;
    said_holding(&format!("said {lost} as NOBODY")).await;
    drop((far_reading, far_writing));
    let _ = skiff_end.await;
    tokio::time::advance(waiting::WAITS_FOR + Duration::from_secs(5)).await;
    said_holding("and no link with it stood").await;

    let told = told_let_go(&skiff, &lost);
    assert_eq!(told.len(), 1, "one telling of the line let go: {told:?}");
    let (to, text) = &told[0];
    assert_eq!(
        *to,
        json!(["@NOBODY"]),
        "said to the name it was signed with"
    );
    assert!(
        text.contains("no link with tern stood 120 s from when it was said") && text.ends_with(WAY),
        "why it went, and a way that works: {text}"
    );
}
