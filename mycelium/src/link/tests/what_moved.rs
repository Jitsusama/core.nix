//! What a far end hears as a change of presence wakes a link that
//! last said one session's word alone.
//!
//! A link woken so weighs only the sessions that moved where nothing
//! else it tells by has. These cases hold what it says after such a
//! wake to what a pass over every session says: a session that
//! begins and one that ends are said, a lease taken goes at once,
//! and a word of the other end's own session moves what that end
//! reads of this machine's. And they hold such a wake to weighing
//! the session that moved and no other, of this machine's own and
//! of those living elsewhere that the link tells as stubs, and to
//! weighing none for a word of the other end's own session that
//! leaves it working in the quests it worked in.
//!
//! A worker's link with a worker beside it is held to the same: it
//! tells that worker few of its sessions, and which it tells turns
//! on who lives here and never on what one of them says. So a word
//! of a session it tells is weighed alone, with no walk of every
//! presence for the machines this one links, and a word of one it
//! leaves untold is weighed by none and said by none.

use super::*;

/// How many sessions live on skiff in these cases.
const SESSIONS: usize = 12;

/// The presence of skiff's session numbered `nth`, titled `title`.
fn cell(nth: usize, title: &str) -> Value {
    json!({"session": format!("cell{nth:02}"), "addresses": [format!("CELL{nth:02}")],
           "groups": [format!("#quest/q{nth:02}")], "title": title, "state": "idle",
           "doing": "its work"})
}

/// Whether `frame` is a presence of `session` that says `title`.
fn titled(frame: &Frame, session: &str, title: &str) -> bool {
    matches!(frame, Frame::Presence { session: said, body, .. }
        if said == session && body["title"] == title)
}

/// Each session `heard` says a presence or an end of, in the order
/// said.
fn said_of(heard: &[Frame]) -> Vec<&str> {
    let named = heard.iter().filter_map(|frame| match frame {
        Frame::Presence { session, .. } | Frame::Ended { session } => Some(session.as_str()),
        _ => None,
    });
    named.collect()
}

/// Whether `store` keeps a presence of the lane, kestrel's session,
/// that says `said` at `at`, a pointer into its body.
fn lane_says(store: &Memory, at: &str, said: &str) -> bool {
    let mut all = store.presences().into_iter();
    all.any(|one| {
        one.session == "lane" && one.body.pointer(at).and_then(Value::as_str) == Some(said)
    })
}

/// Has [`SESSIONS`] sessions live on `skiff` and links it with
/// kestrel, a worker, which has heard each of them, the pace of each
/// passed since: the end, kestrel's half to say on and what kestrel
/// hears.
async fn linked_with_a_worker(
    skiff: &Memory,
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    WriteHalf<DuplexStream>,
    tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
) {
    for nth in 0..SESSIONS {
        skiff.start_here(&format!("cell{nth:02}"), cell(nth, "a title"), true);
    }
    let as_a_worker = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), as_a_worker, None);
    says(&mut far_writing, &opening("kestrel")).await;
    let mut lines = BufReader::new(far_reading).lines();
    let last = format!("cell{:02}", SESSIONS - 1);
    heard_until(&mut lines, |frame| presence_of(frame, &last)).await;
    // Each was said as the link opened, and a word of one waits out
    // no pace from here on.
    time_passes(paced::PACE).await;
    (skiff_end, far_writing, lines)
}

/// Has skiff's first session say another title and waits until
/// `lines` say it: the one session a pass then had to weigh.
async fn one_says_another_title(
    skiff: &Memory,
    lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
) {
    skiff.start_here("cell00", cell(0, "another title"), true);
    heard_until(lines, |frame| titled(frame, "cell00", "another title")).await;
}

// A change to one session's presence wakes every link of a node,
// and each weighed every session it tells of to find all but that
// one as it had judged them: a node of many links spent most of
// what its links cost it so.
#[tokio::test(start_paused = true)]
async fn a_word_of_one_session_here_has_a_link_weigh_that_one_alone() {
    let skiff = Memory::default();
    let (_skiff_end, _far_writing, mut lines) = linked_with_a_worker(&skiff).await;
    built::taken("weighed");

    one_says_another_title(&skiff, &mut lines).await;

    let weighed = built::taken("weighed");
    assert_eq!(
        weighed, 1,
        "one of {SESSIONS} sessions moved, and the link weighed {weighed} to say it"
    );
}

// A session living on another machine is told to each worker's
// link as a stub, so its word wakes them all and moves one stub of
// each.
#[tokio::test(start_paused = true)]
async fn a_word_of_a_session_living_elsewhere_has_a_link_weigh_its_stub_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = home_of_workers(8);
    let (_skiff_end, _far_writing, mut lines) =
        home_with_a_made(&skiff, dir.path(), "wren007").await;
    // The link forgot which stubs it chose as it first told of each,
    // and chooses them anew at its next pass, which this tick brings.
    tern_ticks(&skiff, 0).await;
    time_passes(paced::PACE).await;
    built::taken("weighed");

    let retitled = json!({"session": "tern01", "addresses": [], "groups": [],
                          "title": "another title"});
    (skiff.put_presence("tern01", "tern", &retitled)).expect("a session kept");
    heard_until(&mut lines, |frame| titled(frame, "tern01", "another title")).await;

    let weighed = built::taken("weighed");
    assert_eq!(
        weighed, 1,
        "one of nine sessions living elsewhere moved, and the link weighed {weighed} to say it"
    );
}

// A session that begins is one no pass has said, and one that ends
// is one a pass says no more: neither is a word of a session that
// lives on, and each is said all the same.
#[tokio::test(start_paused = true)]
async fn a_session_that_begins_or_ends_after_one_said_another_word_is_said() {
    let skiff = Memory::default();
    let (_skiff_end, _far_writing, mut lines) = linked_with_a_worker(&skiff).await;
    one_says_another_title(&skiff, &mut lines).await;

    skiff.start_here("zed", json!({"session": "zed"}), true);
    let begun = heard_until(&mut lines, |frame| presence_of(frame, "zed")).await;
    skiff.start_here("cell01", cell(1, "a title"), false);
    let ends = |frame: &Frame| matches!(frame, Frame::Ended { session } if session == "cell01");
    let ended = heard_until(&mut lines, ends).await;

    assert_eq!(
        (said_of(&begun), said_of(&ended)),
        (vec!["zed"], vec!["cell01"]),
        "the one that began is said, then the one that ended, and no other session with them"
    );
}

// A lease moves no presence, and the session that took it goes at
// once, whichever session's word the pass before it said.
#[tokio::test(start_paused = true)]
async fn a_lease_taken_after_one_said_another_word_goes_at_once() {
    let skiff = Memory::default();
    let (_skiff_end, _far_writing, mut lines) = linked_with_a_worker(&skiff).await;
    one_says_another_title(&skiff, &mut lines).await;
    let said_at = tokio::time::Instant::now();

    skiff.hold_here(
        "cell02",
        json!({"session": "cell02", "leases": [{"kind": "change", "subject": "a"}]}),
    );
    let heard = heard_until(&mut lines, |frame| presence_of(frame, "cell02")).await;

    assert!(
        matches!(
            heard.last(),
            Some(Frame::Presence { leases: Some(leases), .. }) if leases.len() == 1
        ),
        "the lease cell02 took went with its presence: {heard:?}"
    );
    let waited = said_at.elapsed();
    assert!(
        waited < paced::PACE,
        "it went {waited:?} after the word before it, and waited on no pace"
    );
}

// Each word a worker's session says comes home over its link and
// wakes it, and most move no quest that session works in: a step,
// a title, a tick. The link weighed every session it tells of at
// each, to find each as it had judged it.
#[tokio::test(start_paused = true)]
async fn a_word_of_the_other_ends_own_session_in_the_quest_it_was_in_weighs_none() {
    let skiff = Memory::default();
    let (_skiff_end, mut far_writing, mut lines) = linked_with_a_worker(&skiff).await;
    let lane = |doing: &str| {
        let body = json!({"session": "lane", "groups": ["#quest/q03/lane"], "doing": doing});
        Frame::presence("lane", body)
    };
    says(&mut far_writing, &[lane("one thing")]).await;
    // Kept ahead of skiff's word, so the pass that says that word
    // has read the lane and judged by the quest it works in.
    until(&skiff, |store| lane_says(store, "/doing", "one thing")).await;
    one_says_another_title(&skiff, &mut lines).await;
    built::taken("weighed");

    says(&mut far_writing, &[lane("another thing")]).await;
    until(&skiff, |store| lane_says(store, "/doing", "another thing")).await;
    // A word of another of skiff's own after it, that one's first
    // since the link opened, so it waits out no pace: once kestrel
    // hears that, the pass the lane's word woke is behind it.
    skiff.start_here("cell01", cell(1, "another title"), true);
    heard_until(&mut lines, |frame| titled(frame, "cell01", "another title")).await;

    let weighed = built::taken("weighed");
    assert_eq!(
        weighed, 1,
        "the lane said another step in its quest and one session here another title, and \
         the link weighed {weighed} sessions over the two"
    );
}

// What a worker reads of a session here goes by what its own
// sessions work in, so a word of one of its own moves what it is
// told of a session whose presence stood still.
#[tokio::test(start_paused = true)]
async fn a_word_of_the_other_ends_own_session_moves_what_it_reads_of_one_here() {
    let skiff = Memory::default();
    let (_skiff_end, mut far_writing, mut lines) = linked_with_a_worker(&skiff).await;
    let lane = |quest: &str| Frame::presence("lane", json!({"session": "lane", "groups": [quest]}));
    says(&mut far_writing, &[lane("#quest/elsewhere")]).await;
    // Kept ahead of skiff's word, so the pass that says that word
    // has read the lane, and the lane's next word is of no session
    // new to the link, which passes whole whatever it says.
    until(&skiff, |store| lane_says(store, "/session", "lane")).await;
    one_says_another_title(&skiff, &mut lines).await;

    let said_at = tokio::time::Instant::now();
    says(&mut far_writing, &[lane("#quest/q03/lane")]).await;
    let whole = |frame: &Frame| {
        matches!(frame, Frame::Presence { session, body, .. }
            if session == "cell03" && body.get("doing").is_some())
    };
    let heard = heard_until(&mut lines, whole).await;

    assert_eq!(
        said_of(&heard),
        ["cell03"],
        "the session the lane now works under is said whole, and no other with it"
    );
    let waited = said_at.elapsed();
    assert!(
        waited < paced::PACE,
        "it went {waited:?} after the lane's word, which the pass that word woke was to say"
    );
}

/// Has `cells` sessions and a lane live on skiff, a worker, and
/// links it with tern, a worker beside it, which has said what it
/// declares and heard skiff's sessions, the pace of each passed
/// since: what tern hears, and its half to say on.
async fn linked_with_a_worker_beside(
    skiff: &Memory,
    dir: &std::path::Path,
    cells: usize,
) -> (FarLines, WriteHalf<DuplexStream>) {
    for nth in 0..cells {
        skiff.start_here(&format!("cell{nth:02}"), cell(nth, "a title"), true);
    }
    let lane = at_work("lane01", &[], ("look", "2026-12-07T12:46:00Z", 1), false);
    sibling_told_of(skiff, dir, lane).await
}

/// [`linked_with_a_worker_beside`] with as many sessions as a
/// worker tells another, and then one more, `zed`, which tern is
/// left untold of: what tern hears, from past skiff's word that it
/// is.
async fn linked_beside_past_the_most(skiff: &Memory, dir: &std::path::Path) -> FarLines {
    // The lane and the marker its settling starts are two of them.
    let (mut lines, _far) = linked_with_a_worker_beside(skiff, dir, stubs::MOST - 2).await;
    skiff.start_here("zed", json!({"session": "zed", "title": "a title"}), true);
    said_holding("isn't told of zed").await;
    // A word of one tern is told, behind which is all the pass that
    // left zed out said.
    skiff.start_here("cell01", cell(1, "another title"), true);
    heard_until(&mut lines, |frame| titled(frame, "cell01", "another title")).await;
    lines
}

// A worker's store moves at each step and tick of each session on
// it, and each change woke every link it has with a worker beside
// it to weigh every session it tells that worker, and to walk
// every presence for the machines it links: twenty-seven such links
// on a worker of a thousand cells, each finding all but one session
// as it had judged it.
#[tokio::test(start_paused = true)]
async fn a_word_of_one_session_here_has_a_link_with_a_worker_beside_weigh_that_one_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut lines, _far) = linked_with_a_worker_beside(&skiff, dir.path(), SESSIONS).await;
    built::taken("weighed");

    one_says_another_title(&skiff, &mut lines).await;

    let done = built::taken_each(["weighed", "reach"]);
    assert_eq!(
        done,
        [1, 0],
        "one of skiff's sessions said another title, and its link with tern weighed \
         {} sessions to say it and walked every presence {} times for the machines \
         skiff links, which no title moves",
        done[0],
        done[1]
    );
}

// A worker tells another no more than so many of its sessions, and
// a session past them is left untold while those told live. Its
// every word woke the link all the same, to weigh each session the
// link does tell.
#[tokio::test(start_paused = true)]
async fn a_word_of_a_session_a_worker_beside_is_left_untold_of_is_weighed_by_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut lines = linked_beside_past_the_most(&skiff, dir.path()).await;
    built::taken("weighed");

    let retitled = json!({"session": "zed", "title": "another title"});
    skiff.start_here("zed", retitled, true);
    skiff.start_here("cell00", cell(0, "another title"), true);
    let heard = heard_until(&mut lines, |frame| titled(frame, "cell00", "another title")).await;

    let weighed = built::taken("weighed");
    assert_eq!(
        weighed, 1,
        "zed, which tern is left untold of, said another title and then cell00 did, and \
         the link weighed {weighed} sessions over the two"
    );
    assert_eq!(
        said_of(&heard),
        ["cell00"],
        "tern is told of cell00's word and of no other session's"
    );
}

// Which sessions a worker tells another turns on who lives on it.
// A link that weighed one session's word alone has still to say
// one that begins and one that ends.
#[tokio::test(start_paused = true)]
async fn a_session_that_begins_or_ends_is_said_to_a_worker_beside_after_anothers_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut lines, _far) = linked_with_a_worker_beside(&skiff, dir.path(), SESSIONS).await;
    one_says_another_title(&skiff, &mut lines).await;

    skiff.start_here("zed", json!({"session": "zed"}), true);
    let begun = heard_until(&mut lines, |frame| presence_of(frame, "zed")).await;
    assert_eq!(
        said_of(&begun),
        ["zed"],
        "tern is told of the one that began, and of no other session with it"
    );

    skiff.start_here("cell01", cell(1, "a title"), false);
    let ends = |frame: &Frame| matches!(frame, Frame::Ended { session } if session == "cell01");
    let ended = heard_until(&mut lines, ends).await;
    assert_eq!(
        said_of(&ended),
        ["cell01"],
        "and then of the one that ended, and of no other session with it"
    );
}

// A session left untold past the most a worker tells another has
// its place once one told ends, whatever word the link last
// weighed alone: the end changes which sessions are told.
#[tokio::test(start_paused = true)]
async fn a_session_a_worker_beside_was_left_untold_of_is_told_once_one_it_was_told_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let mut lines = linked_beside_past_the_most(&skiff, dir.path()).await;

    // One of those tern is told as who it is alone, so none it is
    // told so comes to be told whole in its place.
    skiff.start_here("cell99", cell(99, "a title"), false);
    let heard = heard_until(&mut lines, |frame| presence_of(frame, "zed")).await;

    let others: Vec<_> = said_of(&heard)
        .into_iter()
        .filter(|said| *said != "cell99")
        .collect();
    assert_eq!(
        others,
        ["zed"],
        "cell99 ended, and tern is told of zed, which has its place, and of no session \
         it was told before"
    );
}
