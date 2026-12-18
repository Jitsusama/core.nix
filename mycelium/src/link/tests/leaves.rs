//! A line that waits on the judge of what leaves a machine: one
//! that bears a word the judge is asked of crosses a link only
//! once its node marked it in the store as one that may leave.
//!
//! The term of 16 December 2026 (the steward's f6b8ce88): no
//! session's words leave a machine a person works at unless the
//! session is shown to be its realm's work, judged by the one judge
//! every such road passes, failing closed. A line a person typed,
//! sent on as a need, is laid in the mesh's folder by its session's
//! harness, where an end reads it as soon as its node does. So each
//! place an end sends a line of its own machine from is held here:
//! as its change is told and at a catch-up, where one sent ahead of
//! its sayer's presence is said again, and where a machine reads
//! its own lines back for the one that made it.
//!
//! A machine made to work asks its judge nothing, so an end there
//! reads no mark. And an end another machine dialled runs apart
//! from its node, whose marks are in the node's memory alone: it
//! keeps them by the watch it holds of its node (20JEF4's finding
//! of 16 December 2026, a5da35c5: without that every such line
//! stopped at each machine that is dialled).

mod apart;
mod proved;
mod struck;

use super::node_away::goes;
use super::said_stuck::{dialled_by_skiff, watched_node};
use super::*;
use crate::store::leaves::Marked as _;

/// Says on `skiff` a line that bears `word`, the `n`th, sent
/// `ms_ago`, and answers its id.
fn bearing(skiff: &Memory, ms_ago: i64, n: usize, word: &str) -> String {
    let id = recent(ms_ago, "TIDE01", n);
    let mut body = json!({"id": id, "from": "TIDE01", "to": ["@WREN09"], "text": "a line"});
    body["bears"] = json!(word);
    skiff.send_here(&id, body);
    id
}

/// Says a line that bears nothing on `skiff`, the `n`th, and waits
/// until `kestrel` holds it: every line said before it has been
/// read by skiff's end by then.
async fn passed(skiff: &Memory, kestrel: &Memory, n: usize) {
    let plain = recent(0, "WCJQSG", n);
    said(skiff, &plain, "@20KSI7");
    until(kestrel, |store| store.message(&plain).is_some()).await;
}

// A catch-up as a link opens and the change a watch tells both
// read a line by the one sending. One not marked yet is passed
// over and noted as nothing, so the change its mark's landing
// tells sends it; one marked to stay, and one that says a word
// this build doesn't know whatever is marked, never go.
#[tokio::test]
async fn a_line_that_waits_on_the_judge_crosses_only_once_marked_to_leave() {
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    let unjudged = bearing(&skiff, 3_000, 0, "typed-line");
    let stays = bearing(&skiff, 3_000, 1, "typed-line");
    let cleared = bearing(&skiff, 3_000, 2, "typed-line");
    let unknown = bearing(&skiff, 3_000, 3, "voice-note");
    skiff.mark_leaves(&stays, false);
    skiff.mark_leaves(&cleared, true);
    skiff.mark_leaves(&unknown, true);
    apart_since(&skiff, &kestrel, 60_000);
    let _link = linked(&skiff, &kestrel, 1 << 16);
    until(&kestrel, |store| store.message(&cleared).is_some()).await;
    passed(&skiff, &kestrel, 10).await;
    let held = |ids: &[&String]| -> Vec<bool> {
        (ids.iter())
            .map(|id| kestrel.message(id).is_some())
            .collect()
    };
    assert_eq!(
        held(&[&unjudged, &stays, &unknown]),
        [false, false, false],
        "a catch-up sent one not marked yet, one marked to stay or one of a word unknown"
    );

    let live = bearing(&skiff, 0, 4, "typed-line");
    passed(&skiff, &kestrel, 11).await;
    assert_eq!(
        kestrel.message(&live),
        None,
        "one said while the link stands went before its node marked it"
    );

    skiff.mark_leaves(&unjudged, true);
    skiff.mark_leaves(&live, true);
    until(&kestrel, |store| {
        store.message(&unjudged).is_some() && store.message(&live).is_some()
    })
    .await;
    passed(&skiff, &kestrel, 12).await;
    assert_eq!(
        held(&[&stays, &unknown]),
        [false, false],
        "and what stays went with them"
    );
}

// A line that went ahead of its sayer's presence is owed again
// behind it. One the judge has marked to stay since it went is
// said no second time: what is said again is judged as it is said.
// Skiff's record names no machine that made it, so it is none made
// to work and its end reads the mark.
#[tokio::test(start_paused = true)]
async fn a_line_owed_again_behind_its_sayers_presence_is_judged_as_it_is_said_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    let (_end, mut lines, _writing) = skiff_linking(&skiff, (dir.path(), true), DESK).await;
    time_passes(store::PRESENCE_BEAT * 3).await;
    let sayer = session_of("ebb002", "EBB002", "listening");
    skiff.miss_start("ebb002", sayer, true);
    let (ahead, mut said) = line_to(0, "EBB002", "@WREN09");
    said["bears"] = json!("typed-line");
    skiff.mark_leaves(&ahead, true);
    skiff.send_here(&ahead, said);
    let went = heard_until(&mut lines, |frame| message_of(frame, &ahead)).await;
    assert_eq!(times(&went, &ahead), 1, "it goes once marked: {went:?}");

    skiff.mark_leaves(&ahead, false);
    let came = |heard: &[Frame]| heard.iter().any(|frame| presence_of(frame, "ebb002"));
    let mut heard = keeps_until(&mut lines, came).await;
    assert!(came(&heard), "its sayer's presence was said: {heard:?}");
    heard.extend(through_keeps(&mut lines, 2).await);
    assert_eq!(
        times(&heard, &ahead),
        0,
        "a line marked to stay since it went was said again: {heard:?}"
    );
}

// A machine reads back the lines its own sessions said before its
// link's reach, for the machine that made it. It is one made to
// work, so a typed line among them goes with no mark, as its own
// plain line does; one that bears a word this build doesn't know
// is none of them.
#[tokio::test(start_paused = true)]
async fn a_machine_reads_back_no_line_of_its_own_that_bears_a_word_unknown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = dir.path().join("worker");
    made_by_tern(&machine);
    let skiff = skiff_among_machines();
    let plain = own_said_ago(&skiff, HALF, 0);
    let typed = bearing(&skiff, HALF, 1, "typed-line");
    let unknown = bearing(&skiff, HALF, 2, "voice-note");
    let before = crate::lines::said().len();
    let (_end, mut lines, _writing) = skiff_linking(&skiff, (&machine, true), HOME).await;
    let read = |_: &[Frame]| !said_read_back(before).is_empty();
    let mut heard = keeps_until(&mut lines, read).await;
    heard.extend(through_keeps(&mut lines, 2).await);
    assert_eq!(
        [&plain, &typed, &unknown].map(|id| times(&heard, id)),
        [1, 1, 0],
        "it reads back its own plain line and its typed one, each once, and not the one \
         of a word unknown: {heard:?}"
    );
}

// The ruling that a machine made to work asks its judge nothing is
// held at the end by the node's own test, letter for letter: the
// machine declares itself a worker and its record names the
// machine that made it. Such an end sends a typed line no mark was
// kept of, so a made machine's end that another machine dialled,
// whose store holds none of its node's marks, holds no line back.
// A worker whose record names no maker, and a machine with a maker
// that declares no worker, wait on the mark as any machine a
// person works at does. The node's half is
// `a_machine_made_to_work_marks_a_typed_line_to_leave_and_asks_its_judge_nothing`.
#[tokio::test(start_paused = true)]
async fn only_the_end_of_a_machine_made_to_work_sends_a_typed_line_no_mark_was_kept_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let cases = [
        ("a worker with a maker", true, true, 1),
        ("a worker with none", true, false, 0),
        ("no worker with a maker", false, true, 0),
    ];
    for (n, (case, worker, maker, goes)) in cases.into_iter().enumerate() {
        let machine = dir.path().join(format!("machine-{n}"));
        if maker {
            made_by_tern(&machine);
        }
        let skiff = skiff_among_machines();
        let typed = bearing(&skiff, 1_000, n, "typed-line");
        let (_end, mut lines, _writing) = skiff_linking(&skiff, (&machine, worker), DESK).await;
        let heard = through_keeps(&mut lines, 3).await;
        assert_eq!(times(&heard, &typed), goes, "{case}: {heard:?}");
    }
}

/// A record of the node's `leaves` as its watch says one: the
/// message `id` and whether it `leaves`.
fn marked(id: &str, leaves: bool) -> Value {
    json!({
        "key": format!("leaves:{id}"), "kind": "leaves", "heard": 1_000,
        "message": id, "leaves": leaves,
    })
}

/// Says on `kestrel` a line for skiff's session that bears `word`
/// where one is given, the `n`th, and answers its id.
fn for_skiffs(kestrel: &Memory, n: usize, word: Option<&str>) -> String {
    let (id, mut body) = line_to(n, "KEST01", "@SKIF01");
    if let Some(word) = word {
        body["bears"] = json!(word);
    }
    kestrel.send_here(&id, body);
    id
}

/// Waits until every line kestrel's end had read by now has gone
/// or been passed over: a plain line said after them, the `n`th,
/// is at skiff.
async fn read_so_far(kestrel: &Memory, skiff: &Memory, n: usize) {
    let plain = for_skiffs(kestrel, n, None);
    until(skiff, |store| store.message(&plain).is_some()).await;
}

// An end another machine dialled runs in a process SSH started,
// on a store that isn't its node's, so no mark its node keeps is
// in it. On a machine nothing made it sends a typed line only as
// its node's watch says the line leaves: none before the watch's
// first answer, though the node marked it; each the answer says
// leaves, and never one it says stays; one a later change says
// leaves. A watch that ends takes every mark with it, so none
// outlives the node that judged, and a line said then waits. A
// mark is one run of a node's answer: the line the first node kept
// goes once the node that stands next says it leaves, as of a
// quest mended to name its realm meanwhile, since the end, which
// outlives its node, notes nothing of a line that stayed by its
// mark.
#[tokio::test(start_paused = true)]
async fn an_end_apart_from_its_node_sends_a_typed_line_only_as_its_nodes_watch_says_it_leaves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (skiff, kestrel) = (Memory::default(), Memory::default());
    skiff.start_here("skif01", session_of("skif01", "SKIF01", "listening"), true);
    kestrel.start_here("kest01", session_of("kest01", "KEST01", "listening"), true);
    let (node, watch) = watched_node(&socket, json!({"id": 1, "records": []}));
    let _link = dialled_by_skiff(dir.path(), socket.clone(), (&kestrel, &skiff));
    until(&kestrel, |store| holds(store, "skif01")).await;

    let [leaves, stays, later] = [0, 1, 2].map(|n| for_skiffs(&kestrel, n, Some("typed-line")));
    read_so_far(&kestrel, &skiff, 10).await;
    let at_skiff = |ids: &[&String]| -> Vec<bool> {
        ids.iter().map(|id| skiff.message(id).is_some()).collect()
    };
    assert_eq!(
        at_skiff(&[&leaves, &stays, &later]),
        [false, false, false],
        "a typed line went before the node's watch said anything of it"
    );

    let first = json!({"id": 2, "records": [marked(&leaves, true), marked(&stays, false)]});
    watch.send(first).expect("the node says it");
    until(&skiff, |store| store.message(&leaves).is_some()).await;
    let changed = json!({"id": 2, "gone": [], "changed": [
        {"key": format!("leaves:{later}"), "leaves": true},
    ]});
    watch.send(changed).expect("the node says it");
    until(&skiff, |store| store.message(&later).is_some()).await;
    read_so_far(&kestrel, &skiff, 11).await;
    assert_eq!(
        (skiff.message(&stays), kestrel.marked_leaves(&stays)),
        (None, Some(false)),
        "the one the node's watch says stays went, or was kept as no mark"
    );

    goes(node, &socket).await;
    for _ in 0..600 {
        if kestrel.marked_leaves(&leaves).is_none() {
            break;
        }
        time_passes(Duration::from_millis(100)).await;
    }
    assert_eq!(
        [&leaves, &stays, &later].map(|id| kestrel.marked_leaves(id)),
        [None, None, None],
        "a mark outlived the watch of the node that judged"
    );
    let after = for_skiffs(&kestrel, 3, Some("typed-line"));
    read_so_far(&kestrel, &skiff, 12).await;
    assert_eq!(
        skiff.message(&after),
        None,
        "a typed line said while no watch stands went"
    );

    let (_next, watch) = watched_node(&socket, json!({"id": 1, "records": []}));
    let turned = json!({"id": 2, "records": [marked(&stays, true)]});
    watch.send(turned).expect("the next node says it");
    for _ in 0..1_200 {
        if skiff.message(&stays).is_some() {
            break;
        }
        time_passes(Duration::from_millis(100)).await;
    }
    assert_eq!(
        (skiff.message(&stays).is_some(), skiff.message(&after)),
        (true, None),
        "the line one node kept stayed once the next said it leaves, or one it said \
         nothing of went"
    );
}
