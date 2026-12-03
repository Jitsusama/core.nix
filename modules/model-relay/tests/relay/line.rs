//! The line beneath the relay: while the machine sends near its limit,
//! requests nobody waits on go up in turn under a ceiling, one the person
//! waits on goes at once, and those waiting go as soon as the line has
//! room again.
//!
//! Its own file because the line is read apart from everything else the
//! relay does, from a count the tests write themselves.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use bytes::Bytes;
use http_body_util::Full;
use hyper::{Request, StatusCode};

use super::{LISTENS_WITHIN, Origin, Relay, ask, handed_to, origin};

/// How fast the tests' line goes up while full, in bytes each
/// `WRITTEN_EVERY`: 80 Mbit/s, past the relay's limit even on a machine
/// too busy to write it as often as asked.
const WRITTEN_FULL: u64 = 100_000;
/// How often the tests' count of bytes sent moves.
const WRITTEN_EVERY: Duration = Duration::from_millis(10);
/// What each request nobody waits on carries: 8 s of the ceiling's turn,
/// so the second's turn is far past what the person's request takes.
const AN_AGENTS_BODY: usize = 4 * 1024 * 1024;
/// How long the agents' requests are given to reach the relay whole
/// before the person's is sent.
const REACHED_WITHIN: Duration = Duration::from_millis(500);
/// The most an agent's send waits in the test of cut turns, told the
/// relay, far short of a turn uncut.
const HELD_AT_MOST: &str = "1";
/// How long three agents' requests take on a line full throughout, each
/// held at most `HELD_AT_MOST`, with room for their bodies to go.
const CUT_TURNS_WITHIN: Duration = Duration::from_secs(4);
/// When the last of three agents' requests would go with its turn uncut:
/// two turns of `AN_AGENTS_BODY` behind the first, which goes at once.
const UNCUT_TURNS_END: Duration = Duration::from_secs(16);
/// Ten of the line's readings at a ping a second, past the three that
/// turn it full.
const READINGS_PAST: Duration = Duration::from_millis(500);
/// When the second of two agents' requests would go with its turn come:
/// one turn of `AN_AGENTS_BODY` behind the first, which goes at once.
const SECOND_TURN: Duration = Duration::from_secs(8);
/// How long a stopped relay takes to let an agent's request waiting on the
/// line go, with room for its body to go up.
const LET_GO_WITHIN: Duration = Duration::from_secs(3);

/// A count of bytes the machine sent, moving as a full line's does until
/// it's stopped, written whole each time so the relay never reads half.
struct Sending {
    count: PathBuf,
    going: Arc<AtomicBool>,
}

impl Sending {
    /// A count in `folder`, moving as a full line's.
    fn full(folder: &Path) -> Sending {
        let count = folder.join("tx_bytes");
        let next = folder.join("tx_bytes.next");
        std::fs::write(&count, "0").expect("a count");
        let going = Arc::new(AtomicBool::new(true));
        let still = Arc::clone(&going);
        let written = count.clone();
        std::thread::spawn(move || {
            let mut sent = 0;
            while still.load(Ordering::Relaxed) {
                sent += WRITTEN_FULL;
                std::fs::write(&next, sent.to_string()).expect("the next count");
                std::fs::rename(&next, &written).expect("the count moved in");
                std::thread::sleep(WRITTEN_EVERY);
            }
        });
        Sending { count, going }
    }

    /// Stops the count moving, as a line with room again.
    fn quiet(&self) {
        self.going.store(false, Ordering::Relaxed);
    }
}

/// A request for `path` naming `origin`, carrying `size` bytes, marked as
/// the person waiting on it when `attended`.
fn asked(origin: &Origin, path: &str, size: usize, attended: bool) -> Request<Full<Bytes>> {
    let mut asked = Request::builder()
        .method("POST")
        .uri(path)
        .header("host", origin.address.to_string())
        .header("content-length", size.to_string());
    if attended {
        asked = asked.header("x-pi-attended", "1");
    }
    asked
        .body(Full::new(Bytes::from(vec![b'x'; size])))
        .expect("a request")
}

/// While the line is full, three agents' requests go up in turn, the
/// person's goes before the second of them, and those still waiting go
/// once the line has room, so the house keeps its share of a full line and
/// the person waits on none of the agents.
#[tokio::test(flavor = "current_thread")]
async fn agents_yield_to_a_full_line_and_the_person_goes_first() {
    the_person_goes_first(false).await;
}

/// The person's request goes first through the lend too, since the person
/// may wait on what another machine sends through it.
#[tokio::test(flavor = "current_thread")]
async fn the_person_goes_first_through_the_lend_too() {
    the_person_goes_first(true).await;
}

/// Asks three agents' requests of a relay on a full line, then the
/// person's, through the lend when `through_the_lend`, and checks the person's went
/// first and the agents' once the line had room.
async fn the_person_goes_first(through_the_lend: bool) {
    let folder = tempfile::tempdir().expect("a folder for the count");
    let sending = Sending::full(folder.path());
    let origin = origin().await;
    let host = origin.address.to_string();
    let count = sending.count.to_string_lossy().into_owned();
    let (mut relay, lend) = Relay::start_lending(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--ping-every", "1", "--line", &count],
    );
    relay.heard_by("the line is full", LISTENS_WITHIN);
    let typed_at = if through_the_lend {
        lend
    } else {
        relay.socket.clone()
    };

    let agents: Vec<_> = ["/one", "/two", "/three"]
        .into_iter()
        .map(|path| {
            let socket = relay.socket.clone();
            let request = asked(&origin, path, AN_AGENTS_BODY, false);
            tokio::spawn(async move { ask(&socket, request).await })
        })
        .collect();
    tokio::time::sleep(REACHED_WITHIN).await;
    let person = ask(&typed_at, asked(&origin, "/typed", 5, true)).await;
    let agents_handed: usize = ["/one", "/two", "/three"]
        .into_iter()
        .map(|path| handed_to(&origin, path))
        .sum();
    sending.quiet();
    let mut answered = Vec::new();
    for agent in agents {
        answered.push(agent.await.expect("the agent's ask").status);
    }

    let said = relay.said();
    assert_eq!(
        person.status,
        StatusCode::CREATED,
        "the person's request wasn't answered: {said}"
    );
    assert!(
        agents_handed <= 1,
        "{agents_handed} agents' requests went up before the person's was answered: {said}"
    );
    assert!(
        answered.iter().all(|status| *status == StatusCode::CREATED),
        "an agent's request waiting its turn wasn't answered once the line had room, \
         {answered:?}: {said}"
    );
    assert!(
        said.contains("the line has room again"),
        "the line having room again wasn't said: {said}"
    );
    assert!(
        said.contains("; 2 of agents' sends were held"),
        "the two agents' requests after the first weren't said as held: {said}"
    );
}

/// A line full for longer than a send may wait holds none past it, so the
/// agents' turns, booked under the ceiling far into the future, are cut to
/// the most a send waits and every request still goes up while it's full.
#[tokio::test(flavor = "current_thread")]
async fn no_agents_request_waits_past_the_most_a_turn_holds() {
    let folder = tempfile::tempdir().expect("a folder for the count");
    let sending = Sending::full(folder.path());
    let origin = origin().await;
    let host = origin.address.to_string();
    let count = sending.count.to_string_lossy().into_owned();
    let mut relay = Relay::start_with(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &[
            "--ping-every",
            "1",
            "--line",
            &count,
            "--hold-at-most",
            HELD_AT_MOST,
        ],
    );
    relay.heard_by("the line is full", LISTENS_WITHIN);

    let step = test_pace::Timed::start().short_of(UNCUT_TURNS_END);
    let agents: Vec<_> = ["/one", "/two", "/three"]
        .into_iter()
        .map(|path| {
            let socket = relay.socket.clone();
            let request = asked(&origin, path, AN_AGENTS_BODY, false);
            tokio::spawn(async move { ask(&socket, request).await })
        })
        .collect();
    let mut answered = Vec::new();
    for agent in agents {
        answered.push(agent.await.expect("the agent's ask").status);
    }
    let in_time = step.within(CUT_TURNS_WITHIN);
    // Said before the count goes quiet, so the line was full throughout.
    let said = relay.said();
    sending.quiet();

    assert!(
        answered.iter().all(|status| *status == StatusCode::CREATED),
        "an agent's request on a line full throughout wasn't answered, {answered:?}: {said}"
    );
    assert!(
        in_time,
        "the agents' requests on a line full throughout waited past their cut turns: it {}; \
         {said}",
        step.said(CUT_TURNS_WITHIN)
    );
    assert!(
        !said.contains("the line has room again"),
        "the line had room before the agents' requests went, so nothing cut their turns: {said}"
    );
}

/// A count it can't read is said, and holds no request back, rather than
/// guess the line full.
#[tokio::test(flavor = "current_thread")]
async fn a_count_it_cant_read_holds_no_request() {
    let folder = tempfile::tempdir().expect("a folder with no count");
    let origin = origin().await;
    let host = origin.address.to_string();
    let count = folder
        .path()
        .join("tx_bytes")
        .to_string_lossy()
        .into_owned();
    let mut relay = Relay::start_with(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--ping-every", "1", "--line", &count],
    );
    relay.heard_by("can't read how much the machine sends", LISTENS_WITHIN);
    // Past the readings that would turn the line full, so a count it can't
    // read taken as full would have said so by the time it's asked.
    tokio::time::sleep(READINGS_PAST).await;

    let agent = ask(&relay.socket, asked(&origin, "/one", 5, false)).await;

    let said = relay.said();
    assert_eq!(
        agent.status,
        StatusCode::CREATED,
        "an agent's request wasn't answered beside a count it couldn't read: {said}"
    );
    assert!(
        !said.contains("the line is full"),
        "a count it couldn't read was taken as a full line: {said}"
    );
}

/// A relay stopped while an agent's request waits its turn on a full line
/// lets it go at once, rather than spend its drain asleep on the turn.
#[tokio::test(flavor = "current_thread")]
async fn a_stop_lets_an_agents_request_waiting_on_the_line_go() {
    let folder = tempfile::tempdir().expect("a folder for the count");
    let sending = Sending::full(folder.path());
    let origin = origin().await;
    let host = origin.address.to_string();
    let count = sending.count.to_string_lossy().into_owned();
    let mut relay = Relay::start_with(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--ping-every", "1", "--line", &count],
    );
    relay.heard_by("the line is full", LISTENS_WITHIN);
    let agents: Vec<_> = ["/one", "/two"]
        .into_iter()
        .map(|path| {
            let socket = relay.socket.clone();
            let request = asked(&origin, path, AN_AGENTS_BODY, false);
            tokio::spawn(async move { ask(&socket, request).await })
        })
        .collect();
    tokio::time::sleep(REACHED_WITHIN).await;

    let step = test_pace::Timed::start().short_of(SECOND_TURN.saturating_sub(REACHED_WITHIN));
    relay.stop();
    let mut answered = Vec::new();
    for agent in agents {
        answered.push(agent.await.expect("the agent's ask").status);
    }
    let in_time = step.within(LET_GO_WITHIN);
    let said = relay.said();
    sending.quiet();

    assert!(
        in_time,
        "an agent's request waiting on the line wasn't let go as the relay stopped: it {}; \
         {said}",
        step.said(LET_GO_WITHIN)
    );
    assert!(
        !said.contains("the line has room again"),
        "the line had room before the relay stopped, so nothing but room let it go: {said}"
    );
    assert!(
        answered
            .iter()
            .all(|status| *status != StatusCode::BAD_GATEWAY),
        "an agent's request let go by a stop failed, {answered:?}: {said}"
    );
}
