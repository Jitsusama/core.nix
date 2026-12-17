//! A node told of a join's window: how often, and what each answer
//! leads to.

use super::*;

// A test lead's row of 10 December 2026, and a lead's word of the
// 9th to guard against herds: a node that keeps a join's word of
// its window and lets it go at once was told again a second on,
// every time, by every join on the machine, for as long as that
// went on. A word kept for less than a try that held waits on
// doubling, as one the node never heard does.
#[tokio::test(start_paused = true)]
async fn a_node_that_lets_a_kept_window_go_at_once_is_told_again_ever_more_slowly() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let told = tells(node, "skiff", &target, kitty(), Waits::default());

    let asked = told_at(&listens, &[Duration::ZERO], Duration::from_secs(60)).await;
    drop(told);

    // 1, 2, 4, 8 and 16 s apart, each a part of a second more:
    // six in a minute, where a second apart would be thirty.
    assert!(
        (5..=7).contains(&asked.len()),
        "told again ever more slowly, not a second apart: {asked:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_kept_a_window_as_long_as_a_try_holds_is_told_again_a_second_on() {
    // Kept a second past a try's `held` of 45 s: the first wait
    // again, not the 2 s the doubling had come to.
    let (again, asked) = told_again_after(Duration::from_secs(46)).await;
    assert_eq!(
        again,
        Some(Duration::from_secs(1)),
        "told again a second on: {asked:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_let_a_window_go_just_short_of_a_try_holding_waits_on_doubling() {
    // A test lead's row of 10 December 2026: kept a second short
    // of a try's `held`, the wait goes on as the doubling had
    // come to, 2 s, not back to the first.
    let (again, asked) = told_again_after(Duration::from_secs(44)).await;
    assert_eq!(
        again,
        Some(Duration::from_secs(2)),
        "told again as it doubled: {asked:?}"
    );
}

// A test lead's row of 10 December 2026: the exact times of the
// cases of a join's telling are counted from these waits, so a
// change to one says here first which of them it moves. A window
// asks whether its session runs for `settles`, and the case of
// Ctrl+C pressed a second into that asking leans on it being
// longer than a second.
#[test]
fn the_waits_a_join_tells_its_window_by_are_a_second_doubling_to_thirty() {
    let waits = Waits::default();

    assert_eq!(
        (waits.first, waits.most, waits.held, waits.settles),
        (
            Duration::from_secs(1),
            Duration::from_secs(30),
            Duration::from_secs(45),
            Duration::from_secs(2)
        ),
        "first, most, held and settles"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_says_on_after_keeping_a_window_is_read_to_its_end() {
    // A test lead's row of 10 December 2026: what a node says
    // after it keeps a word is read as bytes, so a long line,
    // none of it text, is read through to the node letting it
    // go, and a word kept 46 s is told again a second on, as one
    // that said nothing more. Read as lines, that first line
    // would end the reading at once, and the join would ask again
    // while the node still kept its word.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let told = tells(node, "skiff", &target, kitty(), Waits::default());

    let (asking, _) = listens.accept().await.expect("told at once");
    let (reading, mut writing) = asking.into_split();
    let mut line = String::new();
    tokio::io::BufReader::new(reading)
        .read_line(&mut line)
        .await
        .expect("the word is read");
    let mut kept = serde_json::to_vec(&Reply::Ok(Response::Joined)).expect("an answer");
    kept.push(b'\n');
    kept.resize(kept.len() + 65536, 0xff);
    kept.push(b'\n');
    writing.write_all(&kept).await.expect("the word is kept");
    // The node keeps the word 46 s, a second past how long a try holds.
    tokio::time::sleep(Duration::from_secs(46)).await;
    let gone = Instant::now();
    drop(writing);

    let (_asking, _) = listens.accept().await.expect("told again");
    let again = gone.elapsed();
    drop(told);

    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    assert_eq!(
        again,
        Duration::from_secs(1) + apart,
        "told again a second on, as a word kept that long"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_refuses_a_window_is_told_of_it_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let mut told = tells(node, "skiff", &target, kitty(), Waits::default());

    let refusal = Reply::Err("no such session".to_owned());
    let asked = answered_at(&listens, &refusal).await;

    assert_eq!(asked, [Duration::ZERO], "told once, then not again");
    assert!(
        telling_returned(&mut told).await,
        "the telling ends with the refusal"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_answers_a_window_otherwise_than_joined_is_told_of_it_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let mut told = tells(node, "skiff", &target, kitty(), Waits::default());

    let otherwise = Reply::Ok(Response::Sessions(Vec::new()));
    let asked = answered_at(&listens, &otherwise).await;

    assert_eq!(asked, [Duration::ZERO], "told once, then not again");
    assert!(
        telling_returned(&mut told).await,
        "the telling ends with the answer"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_not_yet_there_is_told_of_a_window_as_the_doubling_comes_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let target = Target::Held("5e55".to_owned());
    let told = tells(node.clone(), "skiff", &target, kitty(), Waits::default());

    // Tried at once, then 1, 2 and 4 s on, each with its part of a
    // second: none of them reaches a node that comes at 10 s, so
    // the next, 8 s and a part on, is the first it hears.
    tokio::time::sleep(Duration::from_secs(10)).await;
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let asked = told_at(
        &listens,
        &[Duration::from_secs(60)],
        Duration::from_secs(30),
    )
    .await;
    drop(told);

    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    // Heard first 15 s and four parts on, 5 s and four parts
    // after the node came.
    assert_eq!(
        asked,
        [Duration::from_secs(5) + apart * 4],
        "heard first when the doubling came to it: {asked:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_answers_a_window_with_no_reply_is_told_of_it_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let mut told = tells(node, "skiff", &target, kitty(), Waits::default());

    let asked = said_at(&listens, b"no reply at all\n").await;

    assert_eq!(asked, [Duration::ZERO], "told once, then not again");
    assert!(
        telling_returned(&mut told).await,
        "the telling ends with the line"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_that_takes_a_window_and_says_nothing_is_told_of_it_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("work.sock");
    let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
    let target = Target::Held("5e55".to_owned());
    let told = tells(node, "skiff", &target, kitty(), Waits::default());

    // Let go with nothing said, as a node going would: not
    // reached, so tried again as the doubling comes to it.
    let asked = said_at(&listens, b"").await;
    drop(told);

    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    let tries = [0, 1, 3, 7, 15, 31].map(Duration::from_secs);
    let doubled: Vec<Duration> = (0u32..)
        .zip(tries)
        .map(|(each, at)| at + apart * each)
        .collect();
    assert_eq!(asked, doubled, "told again as it doubled");
}
