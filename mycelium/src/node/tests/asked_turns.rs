//! The tests of what turns asked at a node's socket may cost its own
//! dials (RETRIES.md): whatever asks there, a window's join or a
//! loop that never ends, takes every other start at the most while
//! a dial of the node's own waits, fills five of a room's seven,
//! is counted as one where it names machines the node keeps no way
//! to, and has a way dialled early once in ten minutes. Head 2 of
//! 9 December 2026 gave each ask a start of its own, and two asks
//! a second held every dial of the node's own for as long as they
//! came. Time stands still in each but for what the test waits on.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

use super::one_budget::{Fails, Reached, SECOND, WREN, answered, keeping, socket_in, turns_asked};
use super::*;
use crate::link::refused::Bringing;

/// Asks the budget of `bringing` a turn four times a second from
/// now, each at a machine of its own, until what is returned is
/// dropped.
fn asking_without_end(bringing: &Bringing) -> impl Drop {
    struct Asking(tokio::task::JoinHandle<()>);
    impl Drop for Asking {
        fn drop(&mut self) {
            self.0.abort();
        }
    }
    let budget = bringing.budget().clone();
    Asking(tokio::spawn(async move {
        for asked in 0_u64..=u64::MAX {
            tokio::time::sleep(SECOND / 4).await;
            let _ = budget.counted(&format!("asked-{asked}"));
        }
    }))
}

#[tokio::test(start_paused = true)]
async fn turns_asked_without_end_leave_every_other_start_to_the_nodes_own_dials() {
    let began = tokio::time::Instant::now();
    let bringing = Bringing::default();
    let mut node = keeping(12, Fails::Dialling(SECOND), bringing.clone());
    let _asking = asking_without_end(&bringing);
    tokio::time::sleep(Duration::from_secs(30)).await;
    let mut first = BTreeMap::new();
    for (machine, at) in node.dialled(began) {
        first.entry(machine).or_insert(at);
    }
    assert_eq!(
        first.len(),
        12,
        "every way is dialled, though turns are asked four times a second: {first:?}"
    );
    assert_eq!(
        first.values().max(),
        Some(&Duration::from_millis(10_500)),
        "one a second, where nothing asked they went two a second: every other start \
         is kept for the node's own while one of its dials waits"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_that_waited_behind_turns_asked_says_so_once() {
    let bringing = Bringing::default();
    let _node = keeping(16, Fails::Dialling(SECOND), bringing.clone());
    let _asking = asking_without_end(&bringing);
    tokio::time::sleep(Duration::from_secs(120)).await;
    let said: Vec<String> = (crate::lines::said().into_iter())
        .filter(|line| line.contains("starts went to turns asked at this node's socket"))
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the log says once in ten minutes that a way waited behind turns asked: {said:?}"
    );
    assert!(
        said[0].contains("waited 10 seconds for its turn to be dialled while 10 starts"),
        "as the first way dialled after ten starts went to asks is: {said:?}"
    );
}

// A room's sshd adds a second for each connection that ended before
// its login onto one sum for the address it came from, and refuses
// that address once fifteen are summed: about twenty connects that
// died so shut one room to the person's own window on 9 December
// 2026, and every dial a home makes through its tunnel may come from
// one address.
#[tokio::test(start_paused = true)]
async fn twenty_windows_are_given_five_turns_at_a_machine_and_its_link_keeps_two() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let wren = Reached::at("wren", &dialled);
    let store = Memory::default();
    let _node = node(&store, "skiff", vec![wren.clone()], None, &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    tokio::time::timeout(PATIENCE, async {
        while !store.claimed_here().contains("wren") {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link to wren comes up");
    tokio::time::sleep(Duration::from_secs(20)).await;
    while dials.try_recv().is_ok() {}
    let began = tokio::time::Instant::now();
    let turns = turns_asked(&socket, "wren", 20).await;
    let given: Vec<u64> = turns.iter().flatten().copied().collect();
    assert_eq!(
        (given, turns.iter().filter(|turn| turn.is_none()).count()),
        (vec![0, 1_000, 2_000, 3_000, 4_000], 15),
        "the node can't see a window's dial end, so each turn it gives counts as a dial \
         that died before its login: five are given, a second apart, and the fifteen \
         after are told not yet, though the link to wren stands"
    );
    // Wren's link ends, and its way is dialled two seconds on and at
    // each wait after.
    wren.up.store(false, Ordering::Relaxed);
    wren.drops();
    tokio::time::sleep_until(began + Duration::from_secs(14)).await;
    let mut again = Vec::new();
    while let Ok((which, at)) = dials.try_recv() {
        again.push((which, at - began));
    }
    assert_eq!(
        again,
        [
            (WREN, Duration::from_secs(5)),
            (WREN, Duration::from_secs(9))
        ],
        "the last two of wren's seven are its link's own: it is dialled a second after \
         the last turn given and its wait of four seconds after that, where seven \
         turns given held it off until the first was fifteen seconds past"
    );
}

#[tokio::test(start_paused = true)]
async fn machines_the_node_keeps_no_way_to_are_given_their_turns_as_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let _node = alone(&Memory::default(), "skiff", &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    let mut turns = Vec::new();
    for machine in ["gull", "heron", "tern", "gull", "kestrel", "osprey"] {
        let turn = answered(&socket, json!({"DialTurn": {"machine": machine}})).await;
        turns.push(turn["Ok"]["DialTurn"]["In"]["millis"].as_u64());
    }
    assert_eq!(
        turns,
        [
            Some(0),
            Some(1_000),
            Some(2_000),
            Some(3_000),
            Some(4_000),
            None
        ],
        "the node keeps a way to none of them, so they are paced and counted as one \
         machine is, whatever each is named: a second apart, five in fifteen seconds"
    );
}

#[tokio::test(start_paused = true)]
async fn a_machine_asked_at_again_inside_ten_minutes_has_its_way_dialled_early_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let wren = Reached::at("wren", &dialled);
    wren.up.store(false, Ordering::Relaxed);
    let store = Memory::default();
    let _node = node(&store, "skiff", vec![wren.clone()], None, &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    let began = tokio::time::Instant::now();
    // Wren is dialled at once and two, six and fourteen seconds on;
    // at twenty its way waits sixteen seconds, ten of them still to
    // run.
    tokio::time::sleep(Duration::from_secs(20)).await;
    while dials.try_recv().is_ok() {}
    let asks = json!({"DialTurn": {"machine": "wren"}});
    assert_eq!(
        answered(&socket, asks.clone()).await,
        json!({"Ok": {"DialTurn": "NotYet"}})
    );
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(
        answered(&socket, asks.clone()).await,
        json!({"Ok": {"DialTurn": "NotYet"}})
    );
    tokio::time::sleep_until(began + Duration::from_secs(51)).await;
    let mut early = Vec::new();
    while let Ok((_, at)) = dials.try_recv() {
        early.push((at - began).as_secs());
    }
    assert_eq!(
        early,
        [20],
        "the first ask has wren's way dialled without waiting its ten seconds out, and \
         the ask five seconds after it has it dialled no sooner than its wait of 32"
    );
    // The first ask is ten minutes past: the next is a first again.
    tokio::time::sleep_until(began + Duration::from_secs(625)).await;
    while dials.try_recv().is_ok() {}
    let asked = tokio::time::Instant::now();
    let _ = answered(&socket, asks).await;
    let again = tokio::time::timeout(SECOND, dials.recv()).await;
    let again = again.ok().flatten().map(|(_, at)| at - asked);
    assert!(
        again.is_some_and(|after| after < SECOND),
        "and an ask ten minutes after the first has it dialled early again: {again:?}"
    );
}

// The one early dial in ten minutes was spent by a machine's first
// ask whether or not it hurried anything: a window that asked while
// its machine's link stood had no way dialled early once the link
// dropped, and waited out the link's own waits, up to a minute.
#[tokio::test(start_paused = true)]
async fn an_ask_that_hurried_no_way_leaves_its_machine_the_early_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = socket_in(dir.path());
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let wren = Reached::at("wren", &dialled);
    let store = Memory::default();
    let _node = node(&store, "skiff", vec![wren.clone()], None, &socket);
    assert!(ask(socket.clone(), Request::Machines).await.is_ok());
    tokio::time::timeout(PATIENCE, async {
        while !store.claimed_here().contains("wren") {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link to wren comes up");
    tokio::time::sleep(Duration::from_secs(20)).await;
    let asks = json!({"DialTurn": {"machine": "wren"}});
    let turn = answered(&socket, asks.clone()).await;
    assert_eq!(
        turn,
        json!({"Ok": {"DialTurn": {"In": {"millis": 0}}}}),
        "a window that asks while wren's link stands is given its turn, and no way waits \
         to be dialled early for it"
    );
    // Wren goes, and its way is dialled into nothing at longer and
    // longer waits: twenty seconds on it waits eight or more.
    wren.up.store(false, Ordering::Relaxed);
    wren.drops();
    tokio::time::sleep(Duration::from_secs(20)).await;
    while dials.try_recv().is_ok() {}
    let asked = tokio::time::Instant::now();
    assert_eq!(
        answered(&socket, asks).await,
        json!({"Ok": {"DialTurn": "NotYet"}})
    );
    let early = tokio::time::timeout(SECOND, dials.recv()).await;
    let early = early.ok().flatten().map(|(_, at)| at - asked);
    assert!(
        early.is_some_and(|after| after < SECOND),
        "the ask after the drop has wren's way dialled early, the one before it having \
         hurried none: {early:?}"
    );
}
