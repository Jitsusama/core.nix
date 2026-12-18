//! What a worker's own node says under its machine's name.
//!
//! The owner's seat, 10 December 2026 (91392fa1): a room's node says
//! in its own voice how a carry it took on ended, to the session at
//! home that ordered it, and holds no presence, so home waited two
//! minutes on each such line for a presence no node holds and took
//! none: 97 in an hour. An end takes what the node of the worker at
//! the far end of its own link says under that machine's name, where
//! something held that worker to the name before it said one, and
//! nothing else under a node's.
//!
//! Our council on that change (000015, F50, F51, F62), the same day:
//! it took such a line from a worker whose key was pinned from a way
//! passed on, from one a line of the SSH file reached, and from one
//! a program reached under a name it was first to say, each of which
//! holds a far end to no more than its own hello.
//!
//! A worker's node tells the machine that made it, too, of the
//! carries that left that worker, which that machine keeps under
//! the worker's name where its own node held the worker to the
//! name before it said one, by a make that booked the name or by
//! its program's dial of a place that is the name, and of no
//! machine's but the worker's own.

use super::*;

mod order_stands;
// And what a made machine's end tells of the carries its node owes
// the machine that made it past their day.
mod owed_home;
// What a link says and keeps of the carries a worker swears to.
mod sworn;

/// How a test shapes the connection skiff's end runs over.
type Shaped = fn(Connection) -> Connection;

/// What lets a worker's link in at skiff.
#[derive(Clone, Copy)]
enum LetIn {
    /// The realm alone: no key.
    Unkeyed,
    /// A key a hand pinned to the worker's name.
    AHandsKey,
    /// A key pinned to the worker's name from a way passed on.
    AWaysKey,
}

/// A link of skiff's with `machine`, a worker, over a connection as
/// `shaped` makes it, let in as `by` says, the machine having said its
/// hello and that it has nothing: skiff's store and the machine's two
/// halves of the link.
async fn skiff_hearing_a_worker(
    machine: &'static str,
    shaped: Shaped,
    by: LetIn,
) -> (Memory, ReadHalf<DuplexStream>, WriteHalf<DuplexStream>) {
    let skiff = Memory::default();
    let (far_reading, far_writing, _) = links_as_a_worker(&skiff, machine, shaped, by).await;
    (skiff, far_reading, far_writing)
}

/// As [`skiff_hearing_a_worker`], a link with a skiff that stands
/// already, as one a worker opens again is: the worker's two halves
/// of it, and the task that runs skiff's end.
async fn links_as_a_worker(
    skiff: &Memory,
    machine: &'static str,
    shaped: Shaped,
    by: LetIn,
) -> DialledIn {
    let store = skiff.clone();
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let made = Connection {
        worker: true,
        ..shaped(connection(reading, writing))
    };
    let link = tokio::spawn(async move {
        let by_its_key = Proven {
            by: realm("skiff"),
            far: machine.to_owned(),
        };
        match by {
            LetIn::Unkeyed => run(store, &realm("skiff"), made, None, None).await,
            LetIn::AHandsKey => run(store, &by_its_key, made, None, None).await,
            LetIn::AWaysKey => run(store, &FromAWay(by_its_key), made, None, None).await,
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(
        &mut far_writing,
        &[Frame::Hello(realm(machine).hello()), have],
    )
    .await;
    (far_reading, far_writing, link)
}

/// A finding `id` signed `from`, told to a session at home, as a
/// node tells one how the carry it ordered ended.
fn found(id: &str, from: &str) -> Frame {
    Frame::Message {
        id: id.to_owned(),
        body: json!({"id": id, "from": from, "to": ["@WCJQSG"], "intent": "finding",
                     "text": "the carry you ordered was refused"}),
        path: Vec::new(),
    }
}

/// A connection as this node's dial of a machine a make of its
/// booked as sand-box-1 makes it: by a provider's program, the way
/// pinned to that name before the machine says one.
fn booked_by_a_make(connection: Connection) -> Connection {
    let name = "sand-box-1".to_owned();
    Connection {
        named: Some(Arc::new(OnceLock::from(name.clone()))),
        booked: Some(name),
        ..dialled_by_a_program(connection)
    }
}

/// What skiff keeps of a finding sand-box-1's node signs with its
/// name, the machine reached over a connection as `shaped` makes it and let
/// in as `by` says: who it is from and which worker said it. A machine is
/// named with dashes and its node says its name with each an underscore, as
/// the 97 were signed.
async fn kept_of_its_node(shaped: Shaped, by: LetIn) -> Option<(String, String)> {
    let (skiff, _reading, mut writing) = skiff_hearing_a_worker("sand-box-1", shaped, by).await;
    let (nodes, after) = (recent(0, "MYCELIUM", 1), recent(0, "SAK9FZ", 2));
    says(
        &mut writing,
        &[
            found(&nodes, "mycelium@sand_box_1"),
            present("sak9fz"),
            found(&after, "SAK9FZ"),
        ],
    )
    .await;
    // A link takes its frames in turn, so once the line after is
    // kept, the one before it was taken or it waits.
    until(&skiff, |store| store.message(&after).is_some()).await;
    let kept = skiff.message(&nodes)?;
    Some((
        kept["from"].as_str()?.to_owned(),
        kept["worker"].as_str()?.to_owned(),
    ))
}

/// What is kept of a machine's node's line taken as it comes: under the
/// node's name, labelled the worker's as any line of its is.
fn as_its_nodes() -> (String, String) {
    ("mycelium@sand_box_1".to_owned(), "sand-box-1".to_owned())
}

// The machine that made an agents' machine reaches it by a provider's
// program, over a way its make booked under that machine's name: how home
// reaches every machine it made.
#[tokio::test]
async fn a_machine_its_makers_program_reached_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(booked_by_a_make, LetIn::Unkeyed).await,
        Some(as_its_nodes()),
        "what the node of a room reached by a provider's program said is kept as it comes"
    );
}

#[tokio::test]
async fn a_worker_a_key_pinned_to_its_name_let_in_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(as_it_came, LetIn::AHandsKey).await,
        Some(as_its_nodes()),
        "what the node of a worker a key proved said is kept as it comes"
    );
}

// A key pinned from a way passed on is the word of whichever machine
// passed the way on, so a machine beside could pin its own key to a name
// and be heard as that machine's node.
#[tokio::test]
async fn a_worker_let_in_by_a_key_pinned_from_a_way_passed_on_speaks_as_no_node() {
    assert_eq!(
        kept_of_its_node(as_it_came, LetIn::AWaysKey).await,
        None,
        "a line signed as its node by a worker a way's key let in waits for a presence"
    );
}

// A line of the SSH file pins the first name said over it and
// nothing before it, afresh at each start of its node.
#[tokio::test]
async fn a_worker_a_line_of_the_ssh_file_reached_speaks_as_no_node() {
    assert_eq!(
        kept_of_its_node(dialled_by_a_line, LetIn::Unkeyed).await,
        None,
        "a line signed as its node by a worker a line reached waits for a presence"
    );
}

// A program's way that no make booked a name for takes the first
// name said over it: the far end's own hello.
#[tokio::test]
async fn a_worker_a_program_reached_under_a_name_it_was_first_to_say_speaks_as_no_node() {
    assert_eq!(
        kept_of_its_node(dialled_by_a_program, LetIn::Unkeyed).await,
        None,
        "a line signed as its node by a worker first to say its name waits for a presence"
    );
}

/// Whether skiff keeps neither of `signed`, each a line signed as a
/// node, that `machine` says over a connection as `shaped` makes it,
/// ahead of a line of a session of its own, once that one is kept:
/// each waits for a presence, as any line whose sender holds none
/// does.
async fn waits_as_any_other(machine: &'static str, shaped: Shaped, signed: [&str; 2]) -> bool {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker(machine, shaped, LetIn::Unkeyed).await;
    let ids = [recent(0, "MYCELIUM", 1), recent(0, "MYCELIUM", 2)];
    let after = recent(0, "SAK9FZ", 3);
    says(
        &mut writing,
        &[
            found(&ids[0], signed[0]),
            found(&ids[1], signed[1]),
            present("sak9fz"),
            found(&after, "SAK9FZ"),
        ],
    )
    .await;
    until(&skiff, |store| store.message(&after).is_some()).await;
    ids.iter().all(|id| skiff.message(id).is_none())
}

// Only its hello says who an end is where no key let it in and no
// dial of this node's reached it, so a name it says for itself
// earns it no node's voice.
#[tokio::test]
async fn a_worker_only_its_hello_names_speaks_as_no_node() {
    assert!(
        waits_as_any_other("tern", as_it_came, ["mycelium@tern", "mycelium@wren"]).await,
        "a line signed as a node by a worker only its hello names waits for a presence"
    );
}

// A worker's node is that machine's and no other's, and is heard
// under the one spelling a node writes its name in.
#[tokio::test]
async fn a_worker_speaks_as_no_other_machines_node_nor_in_another_spelling() {
    let signed = ["mycelium@wren", "mycelium@sand-box-1"];
    assert!(
        waits_as_any_other("sand-box-1", booked_by_a_make, signed).await,
        "a line signed as another machine's node, or as its own spelled another way, waits"
    );
}

/// A connection as this node's dial by a provider's program makes
/// it where the place it dialled is the name sand-box-1.
fn placed_by_its_name(connection: Connection) -> Connection {
    Connection {
        way: Some("provider sand-box-1".to_owned()),
        ..dialled_by_a_program(connection)
    }
}

// Whoever told this node of the place wrote the name, and the
// provider carried the link to it.
#[tokio::test]
async fn a_worker_at_a_place_that_is_its_name_has_its_node_heard_under_its_name() {
    assert_eq!(
        kept_of_its_node(placed_by_its_name, LetIn::Unkeyed).await,
        Some(as_its_nodes()),
        "what the node of a worker dialled at a place of its name said is kept as it comes"
    );
}

// The owner's seat on that change (a2e959fa): nothing from outside
// is ever kept as this node's own voice, since a far end that says
// this machine's name is turned away before any line of it is
// judged.
#[tokio::test]
async fn a_far_end_that_says_this_machines_name_is_turned_away_before_it_says_a_line() {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let made = Connection {
        worker: true,
        ..dialled_by_a_program(connection(reading, writing))
    };
    let ran =
        tokio::spawn(
            async move { run(Memory::default(), &realm("skiff"), made, None, None).await },
        );
    let (_far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &[Frame::Hello(realm("skiff").hello())]).await;
    let refused = within_patience(ran)
        .await
        .expect("the link ends")
        .expect("the link's task ends whole")
        .expect_err("a hello that names this machine is refused");
    assert!(
        refused
            .to_string()
            .contains("which never links with itself"),
        "the refusal says a machine never links with itself: {refused}"
    );
}

/// A line the node of `from` tells of a carry it made: its session
/// `session`, on [`CARRIED`], left for `to`.
fn left_for(from: &str, to: &str, session: &str) -> Value {
    json!({
        "at": "2026-11-16T08:05:00Z", "by": "WCJQSG", "session": session,
        "address": "QN3P7B", "quest": CARRIED, "from": from, "to": to,
        "why": "it needs the camera", "left": true,
    })
}

/// Says `carries` as sand-box-1's node tells of its carries, over
/// `writing`, and waits until skiff has kept them or let them go: a
/// link takes its frames in turn, so once line `n` of a session of
/// the worker's, said after them, is kept, they were judged.
async fn tells_of(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    carries: Vec<Value>,
    n: usize,
) {
    let after = recent(0, "SAK9FZ", n);
    let telling = Frame::Carries { carries };
    says(
        writing,
        &[telling, present("sak9fz"), found(&after, "SAK9FZ")],
    )
    .await;
    until(skiff, |store| store.message(&after).is_some()).await;
}

/// What skiff keeps under sand-box-1's name of the carries it told.
fn kept_as_told(skiff: &Memory) -> Vec<Value> {
    let mut told = skiff.told_carries();
    told.remove("sand-box-1").unwrap_or_default()
}

// Two workers carry a session between them over their own link,
// whether the machine that made them answers or not, so that machine
// hears of it from the worker it left alone.
#[tokio::test]
async fn a_worker_a_make_booked_tells_of_the_carries_that_left_it_and_they_are_kept() {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker("sand-box-1", booked_by_a_make, LetIn::Unkeyed).await;
    let told = vec![
        left_for("sand-box-1", "tern", "s1"),
        left_for("sand-box-1", "osprey", "s2"),
    ];
    tells_of(&skiff, &mut writing, told.clone(), 1).await;
    assert_eq!(
        kept_as_told(&skiff),
        told,
        "what a worker a make booked told of its carries is kept under its name"
    );
    tells_of(&skiff, &mut writing, told[1..].to_vec(), 2).await;
    assert_eq!(
        kept_as_told(&skiff),
        told[1..],
        "what it tells next takes the place of what it told before"
    );
    tells_of(&skiff, &mut writing, Vec::new(), 3).await;
    assert_eq!(
        kept_as_told(&skiff),
        Vec::<Value>::new(),
        "and once it tells of none, none is kept"
    );
}

// A node dials each machine a line of its ways names by its
// provider's program at a place that is the machine's name, and
// books none of them: the place held such a worker to its name
// before it said one, as a make's booking does. Its telling
// dropped, the machine that made two such workers gave neither a
// hypha a session carried between them, and the one the session
// left refused its way back.
#[tokio::test]
async fn a_worker_at_a_place_of_its_name_tells_of_the_carries_that_left_it_and_they_are_kept() {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker("sand-box-1", placed_by_its_name, LetIn::Unkeyed).await;
    let left = left_for("sand-box-1", "osprey", "s1");
    tells_of(&skiff, &mut writing, vec![left.clone()], 1).await;
    assert_eq!(
        kept_as_told(&skiff),
        [left],
        "what a worker dialled at a place of its name told of a carry that left it is kept"
    );
    tells_of(&skiff, &mut writing, Vec::new(), 2).await;
    let kept = skiff.told_carries();
    assert!(
        kept.is_empty(),
        "once it tells of none, none is kept under any name: {kept:?}"
    );
}

// A worker tells of what left it. One heard of another machine's
// sessions would have this node read those as gone on a carry, and
// give by a carry the worker never made.
#[tokio::test]
async fn a_worker_that_tells_of_a_carry_that_left_another_machine_has_none_of_it_kept() {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker("sand-box-1", booked_by_a_make, LetIn::Unkeyed).await;
    let stood = vec![left_for("sand-box-1", "tern", "s1")];
    tells_of(&skiff, &mut writing, stood.clone(), 1).await;
    let anothers = vec![
        left_for("sand-box-1", "osprey", "s2"),
        left_for("tern", "osprey", "s3"),
    ];
    let mut unnamed = left_for("sand-box-1", "osprey", "s4");
    unnamed.as_object_mut().expect("a line").remove("from");
    let many = (0..=kept::MOST_TOLD)
        .map(|n| left_for("sand-box-1", "osprey", &format!("s{n}")))
        .collect();
    let refused = [
        (anothers, "one that left another machine"),
        (vec![unnamed], "one that says no machine it left"),
        (many, "more than a machine may tell at once"),
    ];
    for (n, (told, what)) in refused.into_iter().enumerate() {
        tells_of(&skiff, &mut writing, told, n + 2).await;
        assert_eq!(
            kept_as_told(&skiff),
            stood,
            "{what} is refused with all told beside it, and what was kept stays"
        );
    }
}

// Whatever holds a worker to its name, it tells of what left it:
// a line of another machine's carry, or of no machine's, told by
// one dialled at a place that is its name is kept under no name.
#[tokio::test]
async fn a_worker_at_a_place_of_its_name_has_none_kept_of_a_carry_that_left_another() {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker("sand-box-1", placed_by_its_name, LetIn::Unkeyed).await;
    let mut unnamed = left_for("sand-box-1", "osprey", "s2");
    unnamed.as_object_mut().expect("a line").remove("from");
    let anothers = vec![left_for("tern", "osprey", "s1")];
    let unkept = [
        (anothers, "left tern"),
        (vec![unnamed], "names no machine it left"),
    ];
    for (n, (told, what)) in unkept.into_iter().enumerate() {
        tells_of(&skiff, &mut writing, told, n + 1).await;
        let kept = skiff.told_carries();
        assert!(
            kept.is_empty(),
            "a carry that {what}, told by a worker at a place of its name, is kept: {kept:?}"
        );
    }
}

// A place holds a worker to the name that is the place and to no
// other: one that says another name over that way chose it by its
// hello, and what it tells of carries is dropped.
#[tokio::test]
async fn a_worker_that_says_another_name_than_its_place_has_none_kept_of_its_carries() {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker("sand-box-2", placed_by_its_name, LetIn::Unkeyed).await;
    let told = vec![left_for("sand-box-2", "tern", "s1")];
    tells_of(&skiff, &mut writing, told, 1).await;
    let kept = skiff.told_carries();
    assert!(
        kept.is_empty(),
        "a worker dialled at a place of another name had what it told of carries kept: {kept:?}"
    );
}

// A worker tells again, as each link opens, of what stands still,
// and says nothing where nothing does: so what it told over an
// earlier link would be kept for good were it not let go.
#[tokio::test]
async fn what_a_made_worker_told_over_an_earlier_link_is_let_go_as_the_next_opens() {
    let skiff = Memory::default();
    let (reading, mut writing, link) =
        links_as_a_worker(&skiff, "sand-box-1", booked_by_a_make, LetIn::Unkeyed).await;
    let told = vec![left_for("sand-box-1", "tern", "s1")];
    tells_of(&skiff, &mut writing, told.clone(), 1).await;
    assert_eq!(
        kept_as_told(&skiff),
        told,
        "it is kept while its link stands"
    );
    hangs_up((reading, writing, link)).await;
    assert_eq!(
        kept_as_told(&skiff),
        told,
        "and after, until the worker links again"
    );
    let (_reading, mut writing, _link) =
        links_as_a_worker(&skiff, "sand-box-1", booked_by_a_make, LetIn::Unkeyed).await;
    let after = recent(0, "SAK9FZ", 2);
    says(&mut writing, &[present("sak9fz"), found(&after, "SAK9FZ")]).await;
    until(&skiff, |store| store.message(&after).is_some()).await;
    assert_eq!(
        kept_as_told(&skiff),
        Vec::<Value>::new(),
        "a link that opens and tells of none leaves none kept"
    );
}

// An end let in as no worker tells of carries that name any machine,
// and what it told stays kept under the name it said. Left there as a
// worker links under that name, it would read as that worker's word of
// what left it.
#[tokio::test]
async fn what_stood_under_a_name_is_let_go_as_a_worker_links_under_it() {
    let let_in: [(Shaped, LetIn); 3] = [
        (dialled_by_a_program, LetIn::Unkeyed),
        (as_it_came, LetIn::AHandsKey),
        (booked_by_a_make, LetIn::Unkeyed),
    ];
    let skiff = Memory::default();
    for (n, (shaped, by)) in let_in.into_iter().enumerate() {
        skiff
            .put_told_carries("sand-box-1", &[left_for("sand-box-1", "tern", "s1")])
            .expect("what an earlier end told under the name is kept");
        let (reading, mut writing, link) =
            links_as_a_worker(&skiff, "sand-box-1", shaped, by).await;
        let after = recent(0, "SAK9FZ", n + 1);
        says(&mut writing, &[present("sak9fz"), found(&after, "SAK9FZ")]).await;
        until(&skiff, |store| store.message(&after).is_some()).await;
        assert_eq!(
            kept_as_told(&skiff),
            Vec::<Value>::new(),
            "a worker's link opens with nothing told under its name"
        );
        hangs_up((reading, writing, link)).await;
    }
}

// The machine that made a worker hears of a carry between two
// workers from no end but the worker it left, so that worker tells
// it: of what left it and no more, since what its node asks of
// another machine's is that machine's to tell, and once a change,
// since an end from before this drops each telling with a line.
#[tokio::test(start_paused = true)]
async fn a_made_machine_tells_the_machine_that_made_it_of_the_carries_that_left_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    // One skiff's node asks of tern's still: no session left skiff
    // by it.
    let asked = json!({
        "at": "2026-11-16T08:00:00Z", "by": "WCJQSG", "quest": CARRIED,
        "from": "tern", "to": "osprey", "why": "it needs the camera", "left": false,
    });
    let own = left_for("skiff", "tern", "s1");
    let puts = |told: &[Value]| {
        skiff
            .put_told_carries("skiff", told)
            .expect("the carries are kept");
    };
    puts(&[asked.clone(), own.clone()]);
    let (reading, _kestrel, _link) =
        says_it_made_skiff(&skiff, dir.path(), ("kestrel", "walgit")).await;
    let mut lines = BufReader::new(reading).lines();
    let tells = |frame: &Frame| matches!(frame, Frame::Carries { .. });
    let heard = heard_until(&mut lines, tells).await;
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if *carries == [own.clone()]),
        "kestrel, which made skiff, hears of the one that left skiff alone: {heard:?}"
    );
    // Its node's carries change in nothing that left it.
    puts(std::slice::from_ref(&own));
    skiff.start_here("launcher", json!({"session": "launcher"}), true);
    let starts =
        |frame: &Frame| matches!(frame, Frame::Presence { session, .. } if session == "launcher");
    let heard = heard_until(&mut lines, starts).await;
    assert!(
        !heard.iter().any(tells),
        "what left skiff stands as it was told, so nothing is told again: {heard:?}"
    );
    let next = left_for("skiff", "osprey", "s2");
    puts(&[own.clone(), next.clone()]);
    let heard = heard_until(&mut lines, tells).await;
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if *carries == [own, next]),
        "another leaves, and kestrel hears of both: {heard:?}"
    );
    puts(&[asked]);
    let heard = heard_until(&mut lines, tells).await;
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if carries.is_empty()),
        "once none that left skiff is told, kestrel hears of none: {heard:?}"
    );
}

// Quest ids and reasons aren't work, so what any worker tells of
// carries is dropped but that of one this node held to its name
// before it said one, by a make's booking or by a place that is
// the name: its hello, a key, or a way's first name chooses no
// such worker.
#[tokio::test]
async fn a_worker_no_make_booked_tells_of_carries_and_none_is_kept() {
    let let_in: [(Shaped, LetIn); 4] = [
        (dialled_by_a_program, LetIn::Unkeyed),
        (dialled_by_a_line, LetIn::Unkeyed),
        (as_it_came, LetIn::AHandsKey),
        (as_it_came, LetIn::AWaysKey),
    ];
    for (shaped, by) in let_in {
        let (skiff, _reading, mut writing) = skiff_hearing_a_worker("sand-box-1", shaped, by).await;
        tells_of(
            &skiff,
            &mut writing,
            vec![left_for("sand-box-1", "tern", "s1")],
            1,
        )
        .await;
        assert_eq!(
            skiff.told_carries(),
            BTreeMap::new(),
            "a worker no make booked has nothing it told of carries kept"
        );
    }
}

// The mark on what the end that made a machine told is that
// machine's own to write, so no worker's telling bears it, a made
// worker's neither.
#[tokio::test]
async fn a_made_worker_that_tells_of_a_carry_under_its_makers_mark_has_none_kept() {
    let (skiff, _reading, mut writing) =
        skiff_hearing_a_worker("sand-box-1", booked_by_a_make, LetIn::Unkeyed).await;
    let mut marked = left_for("sand-box-1", "tern", "s1");
    marked[crate::carry::MAKERS] = json!(true);
    tells_of(&skiff, &mut writing, vec![marked], 1).await;
    assert_eq!(
        skiff.told_carries(),
        BTreeMap::new(),
        "a carry told under the mark of the end that made a machine is kept of no worker"
    );
}

// An end that says it made a machine, and that no key proved, made
// nobody here: it is any machine beside this one, and hears of this
// node's carries whole as such a machine does, those that left no
// session here among them.
#[tokio::test(start_paused = true)]
async fn an_end_no_key_proved_made_a_machine_hears_of_its_carries_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let asked = json!({
        "at": "2026-11-16T08:00:00Z", "by": "WCJQSG", "quest": CARRIED,
        "from": "tern", "to": "osprey", "why": "it needs the camera", "left": false,
    });
    let told = [asked, left_for("skiff", "tern", "s1")];
    skiff
        .put_told_carries("skiff", &told)
        .expect("the carries are kept");
    let (reading, _kestrel, _link) =
        says_it_made_skiff_let_in(&skiff, dir.path(), ("kestrel", "walgit"), false).await;
    let tells = |frame: &Frame| matches!(frame, Frame::Carries { .. });
    let heard = heard_until(&mut BufReader::new(reading).lines(), tells).await;
    assert!(
        matches!(heard.last(), Some(Frame::Carries { carries }) if *carries == told),
        "an end no key proved hears of each, as any machine beside skiff: {heard:?}"
    );
}
