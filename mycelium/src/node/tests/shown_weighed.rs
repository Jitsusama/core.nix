//! How an agents' machine's word of a session on the machine beside it is
//! weighed before a list shows it ([`super::shown_alone`]): as an agents'
//! machine's end says it, against every name a session held goes by, by its
//! newest word alone, said once where it is let go, and answered apart from
//! the node's one thread.

use super::shown_alone::{home, names, runs, said_of, tells, told};
use super::*;

/// This node's own session `s-own`, going by OWNADR.
fn holds_its_own(store: &Memory) {
    let own = json!({"session": "s-own", "addresses": ["OWNADR"], "groups": [],
                     "busy": false, "state": "listening",
                     "at": jiff::Timestamp::now().to_string(),
                     "owner": {"pid": P7003, "startTicks": started_at(P7003)}});
    store.start_here("s-own", own, true);
}

// An agents' machine's end says each presence with the leases it holds,
// which for a stub are none, said as a list of none. The first head took
// only a frame that said no list at all as saying nothing beside who the
// session is, which no end says: every word a real machine told would have
// been let go.
#[tokio::test]
async fn one_told_as_a_machines_end_says_it_with_a_list_of_no_leases_is_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    let link::Frame::Presence { session, body, .. } = tells("s-wren", "WRENAA", "wren") else {
        panic!("a room's word is a presence");
    };
    let as_said = link::Frame::Presence {
        session,
        body,
        leases: Some(Vec::new()),
        held: None,
        stuck: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
        started_on: crate::wire::StartedOnSaid::default(),
    };
    tern.says(&[as_said]).await;

    let listed = skiff.lists_one("s-wren").await;
    assert_eq!(
        (&listed.machine[..], &listed.address[..]),
        ("wren", "WRENAA"),
        "it is listed as living on wren: {listed:?}"
    );
}

// What a node says a session is stuck on is kept by no end, so a
// worker's word of a session elsewhere that bears it says no more
// that is taken than one without, and is listed as that one is.
#[tokio::test]
async fn one_that_says_its_session_stuck_is_listed_as_one_that_says_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let stuck = json!({"Presence": {
        "session": "s-stuck",
        "body": {"session": "s-stuck", "addresses": ["s-stuck"], "groups": [],
                 "relayedFrom": "wren"},
        "stuck": {"why": "its turn ended on a question", "since": 1_000, "by": "node"},
    }});
    let stuck: link::Frame = serde_json::from_value(stuck).expect("a presence reads");
    tern.says(&[stuck, tells("s-wren", "WRENAA", "wren")]).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    let mut listed: Vec<_> = (all.iter())
        .filter(|one| one.machine == "wren")
        .map(|one| &one.id[..])
        .collect();
    listed.sort_unstable();
    assert_eq!(
        listed,
        ["s-stuck", "s-wren"],
        "a worker's word of a session on wren that says it stuck besides, listed beside \
         one that says no such word"
    );
}

// The same of each word that says more, which the first head's case
// held with a list of no leases among them: a fence, a time, a group,
// a lease, a holder, a starter, a hold stood in before or a return is
// no word of who a session is, and a list of no leases is no lease.
// The last two came with the words themselves, and our council
// 000150 (F31, F35, F40, F44) found no case said either beside a
// worker's word.
#[tokio::test]
async fn one_that_says_a_lease_or_more_is_listed_nowhere_and_one_of_no_leases_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let more = |session: &str, field: &str, value: Value| {
        let mut body = json!({"session": session, "addresses": [session], "groups": [],
                              "relayedFrom": "wren"});
        body[field] = value;
        told(body)
    };
    let beside = |session: &str, leases: Option<Vec<Value>>, held: bool, started_by: bool| {
        let body = json!({"session": session, "addresses": [session], "groups": [],
                          "relayedFrom": "wren"});
        link::Frame::Presence {
            session: session.to_owned(),
            body,
            leases,
            held: held.then(|| "e0d4".to_owned()),
            stuck: None,
            started_by: started_by.then(|| "OAR001".to_owned()),
            held_before: Vec::new(),
            returning: None,
            started_on: crate::wire::StartedOnSaid::default(),
        }
    };
    let lease = json!({"kind": "changing", "what": "src/link/shown.rs"});
    let unheld = |session: &str, before: &[&str], back: bool| {
        let body = json!({"session": session, "addresses": [session], "groups": [],
                          "relayedFrom": "wren"});
        let returning = back.then(|| {
            let waits = json!({"state": "waits", "was": "e0d3"});
            Box::<record::Returning>::new(serde_json::from_value(waits).expect("a return"))
        });
        link::Frame::Presence {
            session: session.to_owned(),
            body,
            leases: None,
            held: None,
            stuck: None,
            started_by: None,
            held_before: before.iter().map(|id| (*id).to_owned()).collect(),
            returning,
            started_on: crate::wire::StartedOnSaid::default(),
        }
    };

    let said = [
        more("s-fenced", "fence", json!("strict")),
        more("s-timed", "at", json!(jiff::Timestamp::now().to_string())),
        more("s-grouped", "groups", json!(["#repo/mycelium"])),
        beside("s-leased", Some(vec![lease]), false, false),
        beside("s-held", None, true, false),
        beside("s-started", None, false, true),
        unheld("s-before", &["e0d3"], false),
        unheld("s-returning", &[], true),
        beside("s-unleased", Some(Vec::new()), false, false),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    let mut listed: Vec<_> = (all.iter())
        .filter(|one| one.machine == "wren")
        .map(|one| &one.id[..])
        .collect();
    listed.sort_unstable();
    assert_eq!(
        listed,
        ["s-unleased", "s-wren"],
        "one that says a fence, a time, a group, a lease, a holder, a starter, a hold \
         stood in before or a return is no word of who a session is, and one that says a \
         list of no leases says no more"
    );
}

// Council 000166 (F2, F19): a session goes by a name in either case
// (`Session::goes_by`), and the first head matched byte for byte, so a
// room could list a row as `ownadr` beside this node's own OWNADR.
#[tokio::test]
async fn one_going_by_a_held_sessions_address_in_another_case_is_listed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    holds_its_own(&store);
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    let said = [
        tells("s-else", "ownadr", "wren"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    assert!(
        !names(&all, "s-else"),
        "none is listed by the address its own goes by, in whatever case: {all:?}"
    );
}

// Council 000166 (F3, F12, F19): a session that says no address is
// listed by its id, and one answers to its id as to an address. So a
// row's id is weighed against the addresses held, and its addresses
// against the ids held.
#[tokio::test]
async fn one_whose_id_or_address_is_another_name_of_a_session_held_is_listed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    holds_its_own(&store);
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    let by_its_id = told(json!({
        "session": "OWNADR", "addresses": [], "groups": [], "relayedFrom": "wren",
    }));
    let said = [
        by_its_id,
        tells("s-other", "S-OWN", "wren"),
        tells("s-wren", "WRENAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-wren").await;
    let all = skiff.lists().await;
    assert!(
        !names(&all, "OWNADR"),
        "none is listed under an id its own session goes by as an address: {all:?}"
    );
    assert!(
        !names(&all, "s-other"),
        "nor by an address that is its own session's id: {all:?}"
    );
}

// HBZALA's row on the first head (its 125e6edb): a row once kept stood
// on when the same room's later word of that session was let go at the
// door, so the list showed what the room no longer said.
#[tokio::test]
async fn one_whose_later_word_is_let_go_leaves_the_list() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    tern.says(&[tells("s-wren", "WRENAA", "wren")]).await;
    skiff.lists_one("s-wren").await;

    let fenced = told(json!({
        "session": "s-wren", "addresses": ["WRENAA"], "groups": [],
        "relayedFrom": "wren", "fence": "agent",
    }));
    tern.says(&[fenced, tells("s-mark", "MARKAA", "wren")])
        .await;

    skiff.lists_one("s-mark").await;
    let all = skiff.lists().await;
    assert!(
        !names(&all, "s-wren"),
        "its newest word said more than who it is, so no word of it is listed: {all:?}"
    );
}

// Council 000166 (F31): each word let go was a line in the node's log,
// and a room says its word of a session again each time that
// session's state moves. On Joel's laptop, with some seventy rooms
// linked, that is a line for every such move of every session a room
// tells of that the node can't take.
#[tokio::test]
async fn a_word_let_go_is_said_once_however_often_its_worker_machine_says_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let before = crate::lines::said().len();

    let on_skiff = |state: &str| {
        told(json!({
            "session": "s-here-7q", "addresses": ["HEREAA"], "groups": [],
            "relayedFrom": "skiff", "state": state,
        }))
    };
    let said = [
        on_skiff("working"),
        on_skiff("listening"),
        on_skiff("working"),
        tells("s-mark", "MARKAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-mark").await;
    let said: Vec<String> = (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains("tern told of s-here-7q "))
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the log says once that tern's word of it isn't taken: {said:?}"
    );
}

// Council 000167 (F1, F26): a room tells its maker who lives on each
// machine it links before the maker has said which of those its own
// links reach, at every opening of its link, and Joel's node links
// every room: each such word was let go with a line in its log, a line
// a session a room at each of some seventy links' openings. The node
// hears of that session itself, so there is nothing to say.
#[tokio::test]
async fn a_word_of_a_machine_this_node_links_itself_is_let_go_with_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern", "gull"], &["gull", "wren"]);
    let [tern, gull] = &mut machines[..] else {
        panic!("two rooms are played");
    };
    gull.opens(&[]).await;
    gull.says(&[runs("s-gull", "GULLAA")]).await;
    skiff.lists_one("s-gull").await;
    tern.opens(&["gull", "wren"]).await;
    let before = crate::lines::said().len();

    let said = [
        tells("s-gull-9k", "GULLBB", "gull"),
        tells("s-mark", "MARKAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-mark").await;
    assert!(
        !names(&skiff.lists().await, "s-gull-9k"),
        "gull says who lives on it, and no other room does"
    );
    let said: Vec<String> = (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains("tern told of s-gull-9k "))
        .collect();
    assert!(
        said.is_empty(),
        "the log says nothing of a word the node's own link answers: {said:?}"
    );
}

// Council 000167 (F4, F18, F27): a word let go was said once for as
// long as its link stood, and a link stands for days: a session that
// ended and was told again, let go for another reason, said nothing,
// and each ended session kept one of the 1,024 places past which no
// word let go is said at all.
#[tokio::test]
async fn a_word_let_go_is_said_again_of_a_session_that_ended_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let before = crate::lines::said().len();

    let on_skiff = || {
        told(json!({
            "session": "s-here-4d", "addresses": ["HEREDD"], "groups": [],
            "relayedFrom": "skiff", "state": "working",
        }))
    };
    let ended = link::Frame::Ended {
        session: "s-here-4d".to_owned(),
    };
    let said = [
        on_skiff(),
        ended,
        on_skiff(),
        tells("s-mark", "MARKAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-mark").await;
    let said: Vec<String> = (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains("tern told of s-here-4d "))
        .collect();
    assert_eq!(
        said.len(),
        2,
        "the log says it of the session told again after it ended: {said:?}"
    );
}

// A machine's link tells at its opening of every session on the
// machines it links, before this node has linked them itself, and a
// node that starts beside the store it kept holds most of them: 557
// such lines in one node's first ten minutes, each said once a
// session of its link. The first four a link says in ten minutes
// are whole and the rest are counted, with the first and the last
// of them, as other tellings of a link are.
#[tokio::test]
async fn words_let_go_as_of_sessions_held_here_are_said_whole_for_a_few_and_counted_past_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    holds_its_own(&store);
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let before = crate::lines::said().len();

    // Nine sessions, each going by the address this node's own does.
    let named = |n: usize| format!("s-else-{n}");
    let mut said: Vec<link::Frame> = (0..9).map(|n| tells(&named(n), "OWNADR", "wren")).collect();
    said.push(tells("s-mark", "MARKAA", "wren"));
    tern.says(&said).await;

    skiff.lists_one("s-mark").await;
    let whole: Vec<usize> = (0..9).map(|n| said_of(before, &named(n)).len()).collect();
    assert_eq!(
        whole,
        [1, 1, 1, 1, 0, 0, 0, 0, 0],
        "the first four are said whole, once each, and no other: {:?}",
        crate::lines::said()
    );

    tern.stops().await;
    let counted = "tern's link ended with 5 more sessions it told of as living on machines it \
                   links that this node holds or held itself, by id or by an address; none \
                   was taken; from s-else-4 to s-else-8, kept from the log past 4 such lines \
                   in 10 minutes";
    let ended = tokio::time::timeout(PATIENCE, async {
        while !(crate::lines::said().iter()).any(|line| line.ends_with(counted)) {
            // No event tells a test when a line is said, so it reads
            // the log again.
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    assert!(
        ended.await.is_ok(),
        "the five past them are counted as the link ends: {:?}",
        crate::lines::said()
    );
}

// A machine's link tells of every session on the machines it links,
// and a node runs a link for every machine it reaches, so where each
// link says its first such lines whole a node says a few for every
// link at once. The links of one node say the kind together: one
// link's lines are said, another's inside ten minutes of them are
// counted, and the next line said ends by counting those.
#[tokio::test]
async fn words_let_go_as_of_sessions_held_here_are_said_by_one_link_of_a_node_in_a_while() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    holds_its_own(&store);
    let (skiff, mut machines) = home(dir.path(), &store, &["tern", "gull"], &["wren"]);
    let [tern, gull] = &mut machines[..] else {
        panic!("two machines are played");
    };
    tern.opens(&["wren"]).await;
    gull.opens(&["wren"]).await;
    let before = crate::lines::said().len();

    // Each tells of a session going by the address this node's own
    // does, and then of one that is listed, by when the first is
    // judged.
    let terns = [
        tells("s-else-0", "OWNADR", "wren"),
        tells("s-mark-0", "MARKAA", "wren"),
    ];
    tern.says(&terns).await;
    skiff.lists_one("s-mark-0").await;
    let gulls = [
        tells("s-else-1", "OWNADR", "wren"),
        tells("s-mark-1", "MARKBB", "wren"),
    ];
    gull.says(&gulls).await;
    skiff.lists_one("s-mark-1").await;
    let said = said_of(before, "s-else-0");
    assert_eq!(said.len(), 1, "the first link's is said whole: {said:?}");
    let unsaid: Vec<String> = (crate::lines::said().into_iter().skip(before))
        .filter(|line| line.contains("gull told of s-else-1 "))
        .collect();
    assert!(
        unsaid.is_empty(),
        "the other link's, inside ten minutes of it, is counted and not said: {unsaid:?}"
    );

    let terns = [
        tells("s-else-2", "OWNADR", "wren"),
        tells("s-mark-2", "MARKCC", "wren"),
    ];
    tern.says(&terns).await;
    skiff.lists_one("s-mark-2").await;
    let said = said_of(before, "s-else-2");
    let counted = "kept from the log since a line of this kind was last said: 1 more by this \
                   node's links, counting 1 in all, the first gull's";
    assert!(
        said.len() == 1 && said[0].ends_with(counted),
        "the next line said counts the one kept from the log: {said:?}"
    );
}

/// An agents' machine's word of `lane`, a session on wren, as a machine
/// says it that tells every address its session is judged by: the one it
/// signs with, `own`, and `older` more, the oldest first.
fn tells_by(lane: &str, own: &str, older: usize) -> link::Frame {
    let mut addresses = vec!["SIGN01".to_owned(), own.to_owned()];
    addresses.extend((1..=older).map(|n| format!("PAST{n:02}")));
    told(json!({
        "session": lane, "addresses": addresses, "groups": [],
        "relayedFrom": "wren", "state": "listening", "title": "Draws the lane",
    }))
}

// 3FF1KI's row on the head that cut a room's row to eight (its
// bff1c79d) and council 000177 (F7): no case handed a maker a row of
// exactly eight and showed it kept whole.
#[tokio::test]
async fn one_listing_eight_addresses_is_listed_by_all_eight() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    tern.says(&[tells_by("20261205-0a1b2c3dwren0002", "WREN0002", 6)])
        .await;

    let listed = skiff.lists_one("20261205-0a1b2c3dwren0002").await;
    assert_eq!(
        listed.presence["addresses"],
        json!([
            "SIGN01", "WREN0002", "PAST01", "PAST02", "PAST03", "PAST04", "PAST05", "PAST06"
        ]),
        "a row of eight is kept by other than the eight it says: {listed:?}"
    );
}

// KP0L6A's term for a maker that keeps eight of a longer row (its
// 15375f38): each name is judged as a row's names always were before
// any is let go, so one that is no address still loses the row, and
// is never cut away unseen among the older ones.
#[tokio::test]
async fn one_listing_a_name_that_is_no_address_is_let_go_however_many_it_lists() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let before = crate::lines::said().len();
    let lane = "20261205-0a1b2c3dwren0003";
    let link::Frame::Presence {
        session, mut body, ..
    } = tells_by(lane, "WREN0003", 10)
    else {
        panic!("a room's word is a presence");
    };
    // The fourth of twelve: among those a row of eight lets go.
    body["addresses"][3] = json!("");

    tern.says(&[told(body), tells("s-mark", "MARKAA", "wren")])
        .await;

    skiff.lists_one("s-mark").await;
    let all = skiff.lists().await;
    assert!(!names(&all, &session), "it is listed nowhere: {all:?}");
    let said = said_of(before, lane);
    assert_eq!(said.len(), 1, "the log says so once: {said:?}");
    assert!(
        said[0].contains("as living on wren, with no list of the addresses it goes by"),
        "in the words of a list that is none: {said:?}"
    );
}

// A room built before 11 December 2026 tells its maker every address
// a session beside it is judged by, sixty-four at most, and its maker
// let a row of more than eight go whole: a session that had taken a
// ninth name showed at no maker until every room was laid again.
// Council 000177 (F16); KP0L6A's 15375f38.
#[tokio::test]
async fn one_an_older_machine_tells_by_more_than_eight_addresses_is_listed_by_eight() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;

    tern.says(&[tells_by("20261205-0a1b2c3dwren0004", "WREN0004", 10)])
        .await;

    let listed = skiff.lists_one("20261205-0a1b2c3dwren0004").await;
    assert_eq!(
        listed.presence["addresses"],
        json!([
            "SIGN01", "WREN0004", "PAST05", "PAST06", "PAST07", "PAST08", "PAST09", "PAST10"
        ]),
        "it is listed by other than the first, its own and the newest six: {listed:?}"
    );
}

// The same change's second term: the log says that an agents' machine tells
// more than a row keeps, so the machines still to be laid again can be
// counted from it, and says it once a link, since such a machine tells so
// of every session of nine names at each move of its state.
#[tokio::test]
async fn a_machine_that_tells_more_than_a_row_keeps_is_said_once_a_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let before = crate::lines::said().len();
    let (first, second) = ("20261205-0a1b2c3dwren0005", "20261205-0a1b2c3dwren0006");

    let said = [
        tells_by(first, "WREN0005", 10),
        tells_by(second, "WREN0006", 20),
        tells_by(first, "WREN0005", 11),
    ];
    tern.says(&said).await;

    skiff.lists_one(second).await;
    let mut said = said_of(before, first);
    said.extend(said_of(before, second));
    assert_eq!(said.len(), 1, "the log says it once a link: {said:?}");
    assert!(
        said[0].contains(&format!(
            "tern told of {first} as living on wren by 12 addresses, and its row keeps 8"
        )),
        "of the first it told so, with how many it said and how many are kept: {said:?}"
    );
}

// Its third: a row is still let go whole past the sixty-four a
// session is judged by, which no honest node says, so the size of a
// frame isn't the only bound on what a worker makes its maker walk;
// and it is let go in words that name the count, where it was said
// to hold no list.
#[tokio::test]
async fn one_listing_more_addresses_than_a_session_is_judged_by_is_let_go_by_its_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut machines) = home(dir.path(), &store, &["tern"], &["wren"]);
    let tern = &mut machines[0];
    tern.opens(&["wren"]).await;
    let before = crate::lines::said().len();
    let lane = "20261205-0a1b2c3dwren0007";

    let said = [
        tells_by(lane, "WREN0007", 63),
        tells("s-mark", "MARKAA", "wren"),
    ];
    tern.says(&said).await;

    skiff.lists_one("s-mark").await;
    let all = skiff.lists().await;
    assert!(!names(&all, lane), "it is listed nowhere: {all:?}");
    let said = said_of(before, lane);
    assert_eq!(said.len(), 1, "the log says so once: {said:?}");
    assert!(
        said[0].contains(
            "as living on wren, by 65 addresses, more than the 64 a session is judged by"
        ),
        "in words that name how many it listed: {said:?}"
    );
}

// Council 000166 (F4, F22, F29): a list asks for these as often as it
// asks for the sessions held, and reads as much; answered on the
// node's one thread, every link's hearing and sending waits behind it.
#[test]
fn a_lists_ask_for_these_is_answered_apart_from_the_nodes_one_thread() {
    assert!(
        read_apart(&Request::Shown),
        "what a list asks is read apart, as the sessions held are"
    );
}
