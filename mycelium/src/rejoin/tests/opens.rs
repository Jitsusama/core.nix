//! A join that waits for a window as it opens, and the session it
//! keeps beside its hold.

use super::*;

// A window found open waits for no word its node has not said
// yet: one that took the join's watch and has said nothing is
// not waited for, and the join goes on knowing no session,
// which the try that follows watches for.
#[test]
fn a_window_found_open_waits_for_no_node_that_has_said_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    recorded_as(dir.path(), 0);
    let watch = node_of_one_watch(dir.path(), None);
    let (mut over, tell) = join_of_a_hold(dir.path());

    let ended = waits_as_its_window_opens(&mut over, watch, &tell);

    assert_eq!(ended, None, "the window is joined");
    let seen = over
        .windows
        .as_ref()
        .and_then(|windows| windows.session.as_ref());
    assert_eq!(seen, None, "no session was seen");
    assert!(
        !hold::named::seat(dir.path(), "win1").exists(),
        "and none is kept"
    );
}

// 10 December 2026: the runtime marks a socket as holding
// something between a task's turns and never within one, and
// one not so marked is not read, while a hold's record is read
// as it stands. A join held up inside one turn, its node
// answering and its window opening meanwhile, so found the
// window open with the node's listing unread in the socket, and
// went on knowing no session: an older seat kept beside the
// hold was believed for that whole try, and a session learnt
// from a kept seat went by its hold's id (2 of 1800 runs of
// the window cases; 9 of some 700 runs of two of them, 64 at
// once). Here the node answers and the window opens inside one
// turn of the join, before it looks at either.
#[test]
fn a_window_found_open_finds_the_session_its_node_listed_already() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    recorded_as(dir.path(), 0);
    let watch = node_of_one_watch(dir.path(), Some(listing_it_as("idle")));
    let (mut over, tell) = join_of_a_hold(dir.path());

    let ended = waits_as_its_window_opens(&mut over, watch, &tell);

    assert_eq!(ended, None, "the window is joined");
    let seen = over
        .windows
        .as_ref()
        .and_then(|windows| windows.session.as_ref());
    assert_eq!(
        seen.map(|session| (session.id.as_str(), session.name.as_str())),
        Some(("0e50", "Harbour work")),
        "the session its node had listed was seen, by its title"
    );
    let kept = std::fs::read_to_string(hold::named::seat(dir.path(), "win1"));
    assert_eq!(
        kept.ok().as_deref(),
        Some("0e50 skiff 5e55\n"),
        "and is kept beside the hold"
    );
}

// The same turn, the node having listed the session as ended:
// the join says so and ends its hold, as it does where it reads
// its node's word before its window opens. It found the window
// open first, and ran its words at a session that had ended.
#[test]
fn a_window_found_open_ends_on_the_end_its_node_said_already() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    recorded_as(dir.path(), 0);
    let watch = node_of_one_watch(dir.path(), Some(listing_it_as("ended")));
    let (mut over, tell) = join_of_a_hold(dir.path());

    let ended = waits_as_its_window_opens(&mut over, watch, &tell);

    assert_eq!(ended, Some(0), "the hold ends, its session having ended");
    assert!(
        !hold::named::seat(dir.path(), "win1").exists(),
        "and no session is kept"
    );
}

// What the last read as a window is found open may end the
// watch by is a move falling due too: the node had listed the
// session in its hold and then on kestrel, with no words that
// join it there, and the time such a listing stands before it
// is taken for a move ran out inside the turn the window opened
// in. The join takes the move as due, keeping the machine it
// can't follow to so that is said once, and joins the window as
// it would have a turn earlier; the line it says is not held
// here. Without that last read the move is not heard before the
// window is joined. The join is turned after
// what goes on beside it: it has read all its node said by the
// second turn after that was written, and it looks at its record
// before the runtime has looked at its clock, which is stopped
// and moved by hand, so the case waits out no time.
#[test]
fn a_window_found_open_is_joined_where_a_move_fell_due_that_cant_be_followed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    recorded_as(dir.path(), 0);
    let there = serde_json::json!({"SessionsChanged": {"sessions": [{
        "id": "0e50",
        "address": "HARBOR",
        "machine": "kestrel",
        "title": "Harbour work",
        "groups": [],
        "state": "idle",
        "held": "ke57",
        "at": "2026-11-16T10:05:00Z",
    }]}});
    let listed = format!("{}\n{there}", listing_it_as("idle"));
    let mut watch = node_of_one_watch(dir.path(), Some(listed));
    let (mut over, tell) = join_of_a_hold(dir.path());
    // A listing elsewhere stands five seconds before it is a move.
    over.returns_within = Duration::from_secs(5) * FOLLOWED_AFTER_PART;
    let (record, tell) = (dir.path().to_owned(), &tell);
    let opens = async move {
        watch.asked.recv().await.expect("the node is asked");
        watch.goes.send(()).expect("the node goes on");
        let kept = watch.went.recv().expect("the node went on");
        tokio::task::yield_now().await;
        tokio::task::yield_now().await;
        recorded_as(&record, 1);
        tell.send(()).expect("the join is told");
        tokio::time::pause();
        tokio::time::advance(Duration::from_millis(5001)).await;
        kept
    };

    let ended = waits_beside(&mut over, opens);

    assert_eq!(ended, None, "the window is joined");
    let seen = over
        .windows
        .as_ref()
        .and_then(|windows| windows.session.as_ref());
    assert_eq!(
        seen.map(|session| (session.id.as_str(), session.unreached.as_deref())),
        Some(("0e50", Some("kestrel"))),
        "the move was taken as due, to a machine it can't follow to"
    );
}

// 10 December 2026 (our council 000153): what writes a seat
// again that couldn't be written went on for the session it
// began with, whatever the join came to know since, and a try
// that began knowing another made nothing of its own to write
// that while the older stood. So the older session was the one
// written once the seat could be, and nothing wrote the newer
// before a try after that. Here a session's seat can't be
// written, the join comes to know another, the seat can be
// written again, and a try begins. The seat is read a moment
// before the newer is due: what was to write the older, left
// standing beside what writes the newer, had written by then,
// and the case passed all the same since the newer is written
// last (our council 000154).
#[tokio::test(start_paused = true)]
async fn a_session_unlisted_is_written_as_the_session_known_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut over, _tell) = join_of_a_hold(dir.path());
    let mut windows = over.windows.take().expect("the hold's windows");
    let (node, target) = (over.node.clone(), over.target.clone());
    let seat = hold::named::seat(dir.path(), "win1");
    // A folder under the name a session kept is written by first, so no
    // write of it lands.
    let writing = dir.path().join(".win1.seat");
    std::fs::create_dir(&writing).expect("the seat's first name is taken");
    // What writes it again tries each 30 to 59 seconds.
    let again = Duration::from_secs(30);
    windows.session = Some(SessionListed::of("0e50", "Harbour work".to_owned()));
    windows.learns(&node, "skiff", &target, again);
    // Two and a half of those waits pass: every try in them finds the
    // name taken.
    tokio::time::sleep(again * 5 / 2).await;
    assert!(!seat.exists(), "the seat couldn't be written");

    windows.session = Some(SessionListed::of("0e51", "Harbour work".to_owned()));
    std::fs::remove_dir(&writing).expect("the name is free again");
    windows.learns(&node, "skiff", &target, again);
    let due = again + spread(again);
    // To a millisecond short of when the newer is due to be written.
    tokio::time::sleep(due.saturating_sub(Duration::from_millis(1))).await;
    assert!(!seat.exists(), "the older session is written by nothing");
    // And a millisecond past it: the try that writes the newer has run.
    tokio::time::sleep(Duration::from_millis(2)).await;

    let kept = std::fs::read_to_string(&seat);
    assert_eq!(
        kept.ok().as_deref(),
        Some("0e51 skiff 5e55\n"),
        "the session known since is the one kept"
    );
}

// The same loss while a join's words run (our council 000153):
// what was still to write the session the try began with slept
// on while the try's watch heard another in the hold and kept
// that, then woke and wrote its older one over it. Here the
// join knows a session whose seat wasn't written as its window
// opened, its node lists another in the hold while its words
// run, which it keeps, and the last window on the hold then
// closes. The clock is stopped after that and moved past the
// hour and more the older one was to be written after, so the
// case waits out no time.
#[test]
fn a_session_heard_as_words_run_is_not_written_over_by_an_older_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    recorded_as(dir.path(), 1);
    let listed = listing_it_as("idle").replace("0e50", "0e51");
    let mut watch = node_of_one_watch(dir.path(), Some(listed));
    let (mut over, tell) = join_of_a_hold(dir.path());
    let mut windows = over.windows.take().expect("the hold's windows");
    windows.session = Some(SessionListed::of("0e50", "Harbour work".to_owned()));
    let (node, target) = (over.node.clone(), over.target.clone());
    let seat = hold::named::seat(dir.path(), "win1");
    let hour = Duration::from_secs(3600);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    let stopped = runtime.block_on(async {
        windows.learns(&node, "skiff", &target, hour);
        let mut words = tokio::process::Command::new("sleep");
        let words = words.arg("1000").kill_on_drop(true).spawn();
        let mut words = words.expect("words that run");
        let closes = async {
            watch.asked.recv().await.expect("the node is asked");
            watch.goes.send(()).expect("the node goes on");
            let kept = watch.went.recv().expect("the node went on");
            let heard = Some("0e51 skiff 5e55\n");
            while std::fs::read_to_string(&seat).ok().as_deref() != heard {
                tokio::task::yield_now().await;
            }
            recorded_as(dir.path(), 0);
            tell.send(()).expect("the join is told");
            kept
        };
        let runs = over.runs_watched(&mut words, &mut windows);
        let both = async { tokio::join!(closes, runs) };
        let ended = tokio::time::timeout(Duration::from_secs(20), both).await;
        // The node's end of the watch, open until the words' wait ended.
        let (_kept, stopped) = ended.expect("the session is kept and the wait ends");
        tokio::time::pause();
        // Three hours pass on the stopped clock, past when the older one
        // was to be written.
        tokio::time::sleep(hour * 3).await;
        stopped
    });

    assert!(
        matches!(stopped, Ok(Stopped::Closed)),
        "the last window closed"
    );
    let kept = std::fs::read_to_string(&seat);
    assert_eq!(
        kept.ok().as_deref(),
        Some("0e51 skiff 5e55\n"),
        "the session heard is still the one kept"
    );
}

// Where the watch of a try hears another session and its
// write fails, the try after writes the one heard (KP0L6A's
// row of 10 December 2026). That what was to write the older
// is let go as the other is heard is held by the case above
// and not here, where the try after lets it go too. The
// seat's own name holds a folder here, so no seat can be named,
// and the name a seat is written by first is a pipe this case
// reads: what the join wrote there is waited for, on no clock,
// and is all that shows its watch heard. The name is then freed
// and a try begins; the clock is stopped and moved past the
// hour and more the newer is written after.
#[test]
fn a_session_heard_that_cant_be_kept_is_written_by_the_try_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    recorded_as(dir.path(), 1);
    let listed = listing_it_as("idle").replace("0e50", "0e51");
    let mut watch = node_of_one_watch(dir.path(), Some(listed));
    let (mut over, tell) = join_of_a_hold(dir.path());
    let mut windows = over.windows.take().expect("the hold's windows");
    windows.session = Some(SessionListed::of("0e50", "Harbour work".to_owned()));
    let (node, target) = (over.node.clone(), over.target.clone());
    let seat = hold::named::seat(dir.path(), "win1");
    std::fs::create_dir_all(seat.join("full")).expect("the seat's name is taken");
    let writing = dir.path().join(".win1.seat");
    let made = std::process::Command::new("mkfifo").arg(&writing).status();
    assert!(made.expect("mkfifo runs").success(), "a pipe is made");
    let (reads, mut read) = mpsc::unbounded_channel();
    let piped = writing.clone();
    std::thread::spawn(move || reads.send(std::fs::read_to_string(piped)));
    let hour = Duration::from_secs(3600);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    let stopped = runtime.block_on(async {
        windows.learns(&node, "skiff", &target, hour);
        let mut words = tokio::process::Command::new("sleep");
        let words = words.arg("1000").kill_on_drop(true).spawn();
        let mut words = words.expect("words that run");
        let closes = async {
            watch.asked.recv().await.expect("the node is asked");
            watch.goes.send(()).expect("the node goes on");
            let kept = watch.went.recv().expect("the node went on");
            let wrote = read.recv().await.expect("the join's write is read");
            assert_eq!(
                wrote.ok().as_deref(),
                Some("0e51 skiff 5e55\n"),
                "the session heard was written, to a seat that can't be named"
            );
            recorded_as(dir.path(), 0);
            tell.send(()).expect("the join is told");
            kept
        };
        let runs = over.runs_watched(&mut words, &mut windows);
        let both = async { tokio::join!(closes, runs) };
        let ended = tokio::time::timeout(Duration::from_secs(20), both).await;
        // The node's end of the watch, open until the words' wait ended.
        let (_kept, stopped) = ended.expect("the session is heard and the wait ends");
        assert!(!writing.exists(), "the join took the pipe away");
        std::fs::remove_dir_all(&seat).expect("the seat's name is free again");
        windows.learns(&node, "skiff", &target, hour);
        tokio::time::pause();
        // Three hours pass on the stopped clock, past when the try after
        // writes the session heard.
        tokio::time::sleep(hour * 3).await;
        stopped
    });

    assert!(
        matches!(stopped, Ok(Stopped::Closed)),
        "the last window closed"
    );
    let kept = std::fs::read_to_string(&seat);
    assert_eq!(
        kept.ok().as_deref(),
        Some("0e51 skiff 5e55\n"),
        "the try after wrote the session heard"
    );
}
