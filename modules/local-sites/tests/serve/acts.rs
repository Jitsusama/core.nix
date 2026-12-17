//! An act asked of a feed (../serve.rs runs these): refused to a page on
//! a plain name, which still reads, and on a feed that names no act;
//! each of the seven sent the node as the steer the server writes, with
//! nothing of the page's own beside the act, its address and a talk's
//! words; a second for a session refused while the first waits; one the
//! node never took told apart from one it took and never answered; the
//! node's own refusal told with its why; and acts counted among the asks
//! a daemon may keep waiting. Before any of it a page's `hello` says what
//! it may ask: the feed's acts on the acting name, none on a plain name
//! with where it may, and none with nowhere on a feed that names none.
//! And after each a line is kept: who asked what, and what came of it.

use std::net::TcpStream;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tungstenite::WebSocket;

use super::acting::{LIVE, live_origin};
use super::proving::proven;
use super::stand_in::{
    BIDS, BIDS_BY, Does, Full, HELD, HUNG_UP_ON, MACHINE, NOBODY, NOBODY_BY, StandIn, UNHEARD,
};
use super::{Served, ask, opened, own_page, served, told};

/// Every act the node is asked.
pub const EVERY: [&str; 6] = ["pause", "resume", "wake", "park", "stop", "close"];

/// Every act a feed may take: those, and a talk and an answer, which
/// are asked of the launcher's daemon.
pub const TAKEN: [&str; 8] = [
    "pause", "resume", "wake", "park", "stop", "close", "talk", "answer",
];

/// The socket the launcher's daemon is asked at, in a server's folder.
pub const AGENTS: &str = "agents.sock";

/// How long the node has to take and answer an act, as the server holds
/// it (src/act.rs), counted from when the server took the act in, which
/// is after a case asked it.
const ACT_PATIENCE: Duration = Duration::from_secs(5);

/// A page the acting name served, reading `feed`.
pub fn live_page(served: &Served, feed: &str) -> WebSocket<TcpStream> {
    let (page, _) = opened(served.port, LIVE, feed, &live_origin(served))
        .expect("a page on the acting name is admitted");
    page
}

/// Asks `act` for the session at `address`, under `id`, as a page does.
pub fn act(page: &mut WebSocket<TcpStream>, id: u64, act: &str, address: &str) {
    ask(
        page,
        &json!({"id": id, "ask": "act", "act": act, "address": address}),
    );
}

/// The error a page is answered under `id`, by its code and its words.
fn error(id: u64, code: &str, message: &str) -> Value {
    json!({"id": id, "error": {"code": code, "message": message}})
}

/// What `page` is answered when it says hello.
pub fn hello(page: &mut WebSocket<TcpStream>) -> Value {
    ask(page, &json!({"id": 1, "ask": "hello"}));
    told(page)
}

#[test]
fn a_page_on_the_acting_name_is_told_the_acts_its_feed_takes() {
    let served = served("hello-acts");
    let said = hello(&mut live_page(&served, "acts"));
    assert_eq!(
        said["acts"],
        json!(["pause", "resume", "wake", "park", "stop", "close"]),
        "a page whose browser nothing proves wasn't told its feed's acts, all but the \
         two that speak as the person: {said}"
    );
    assert_eq!(
        said.get("acting"),
        None,
        "a page on the acting name was told to go somewhere to act: {said}"
    );
}

#[test]
fn a_page_on_a_plain_name_is_told_no_act_and_where_it_may_ask_one() {
    let served = served("hello-plain");
    let said = hello(&mut own_page(&served, "acts"));
    assert_eq!(
        said["acts"],
        json!([]),
        "a page barred from acting was told an act it may ask: {said}"
    );
    assert_eq!(
        said["acting"],
        json!(live_origin(&served)),
        "a page on a plain name wasn't told the origin that may act: {said}"
    );
}

#[test]
fn a_feed_that_names_no_act_sends_no_page_anywhere_to_act() {
    let served = served("hello-no-acts");
    for mut page in [own_page(&served, "node"), live_page(&served, "node")] {
        let said = hello(&mut page);
        assert_eq!(
            said["acts"],
            json!([]),
            "a feed that names no act told a page one: {said}"
        );
        assert_eq!(
            said.get("acting"),
            None,
            "a feed that names no act sent a page off to act: {said}"
        );
    }
}

#[test]
fn a_page_on_a_plain_name_reads_a_feed_and_cant_act_on_it() {
    let served = served("plain-act");
    let mut page = own_page(&served, "acts");
    act(&mut page, 1, "pause", "SKIFF7");
    let only = format!("only a page at http://{LIVE}:{} may act", served.port);
    assert_eq!(
        told(&mut page),
        error(1, "refused", &only),
        "a page on a plain name wasn't told who may act"
    );
    ask(
        &mut page,
        &json!({"id": 2, "ask": "get", "keys": ["session:a"]}),
    );
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "records": [{"key": "session:a", "title": "A"}]}),
        "a page on a plain name no longer reads the feed"
    );
    assert_eq!(
        served.stand_in.steers(),
        [json!(null); 0],
        "an act from a page on a plain name reached the daemon"
    );
}

#[test]
fn a_feed_that_names_no_act_takes_none() {
    let served = served("no-acts");
    let mut page = live_page(&served, "node");
    for (id, name) in (1..).zip(EVERY) {
        act(&mut page, id, name, "SKIFF7");
        assert_eq!(
            told(&mut page),
            error(id, "refused", "this feed takes no act"),
            "{name} on a feed that names no act"
        );
    }
    assert_eq!(
        served.stand_in.steers(),
        [json!(null); 0],
        "an act on a feed that names none reached the daemon"
    );
}

#[test]
fn each_act_reaches_the_node_as_the_steer_the_server_writes() {
    let (served, mut page) = proven("steers", "acts");
    for (id, name) in (1..).zip(EVERY) {
        // Beside the four a page says, everything a steer could be made
        // of, none of which is the page's to say.
        ask(
            &mut page,
            &json!({"id": id, "ask": "act", "act": name, "address": "skiff7",
                "text": "what now?", "from": "machine", "by": "tern", "now": true,
                "to": "kestrel", "at": "then", "want": "w", "value": "v",
                "steer": {"act": "carry", "to": "kestrel", "from": "machine"}}),
        );
        assert_eq!(
            told(&mut page),
            json!({"id": id, "acted": {"act": name, "address": "SKIFF7", "machine": MACHINE}}),
            "{name} wasn't answered as acted, on the machine the node said"
        );
    }
    let mut steers = served.stand_in.steers();
    let park = steers.remove(3);
    let plain = ["pause", "resume", "wake", "stop", "close"].map(|name| {
        json!({"id": 2, "ask": "steer", "address": "SKIFF7",
            "steer": {"act": name, "from": "joel"}})
    });
    assert_eq!(steers, plain, "the plain acts as the node was asked them");
    let at = park["steer"]["at"].as_str().unwrap_or_default().to_owned();
    assert_eq!(
        park,
        json!({"id": 2, "ask": "steer", "address": "SKIFF7",
            "steer": {"act": "park", "at": at, "from": "joel"}}),
        "a park carries its act, when it was asked and who asks, and nothing else"
    );
    let form: Vec<char> = at
        .chars()
        .map(|letter| if letter.is_ascii_digit() { '0' } else { letter })
        .collect();
    assert_eq!(
        form.iter().collect::<String>(),
        "0000-00-00T00:00:00Z",
        "a park's time, {at}, isn't said as the node's own cases say one"
    );
}

#[test]
fn a_talk_is_asked_of_the_launchers_daemon_and_never_of_the_node() {
    let (served, mut page) = proven("talks", "acts");
    let daemon = StandIn::start(&served.folder.join(AGENTS), &[Does::Answers]);
    // Beside the three a page says, what would say whose words they are
    // or how they go, none of which is the page's to say.
    let talks = |id: u64, address: &str| {
        json!({"id": id, "ask": "act", "act": "talk", "address": address,
            "text": "what now?", "from": "machine", "by": "tern", "now": true,
            "page": false, "surface": "launcher", "keyed": true, "typed": true,
            "steer": {"text": "other words", "from": "machine"}})
    };
    ask(&mut page, &talks(1, "skiff7"));
    assert_eq!(
        told(&mut page),
        json!({"id": 1, "acted": {"act": "talk", "address": "SKIFF7", "machine": MACHINE}}),
        "a talk the daemon steered wasn't told as acted"
    );
    ask(&mut page, &talks(2, NOBODY_BY));
    assert_eq!(
        told(&mut page),
        error(2, "node-refused", NOBODY),
        "a talk the daemon refused wasn't told in the daemon's own words"
    );
    let heard = daemon.heard.lock().expect("what the daemon heard");
    let asked: Vec<&Value> = heard.iter().filter(|one| one["ask"] == "talk").collect();
    let own = |address: &str| json!({"id": 2, "ask": "talk", "address": address, "text": "what now?", "page": true});
    assert_eq!(
        asked,
        [&own("SKIFF7"), &own(NOBODY_BY)],
        "a talk is the daemon's own ask: its words, said to be a page's, and nothing \
         else a page said"
    );
    assert_eq!(
        served.stand_in.steers(),
        [json!(null); 0],
        "a talk reached the node as a steer of the server's own, which names no surface"
    );
}

#[test]
fn an_answer_is_asked_of_the_launchers_daemon_and_never_of_the_node() {
    let (served, mut page) = proven("answers", "acts");
    let daemon = StandIn::start(&served.folder.join(AGENTS), &[Does::Answers]);
    let want = "question@2026-12-14T07:02:03.456Z";
    let answers = |id: u64, address: &str| {
        json!({"id": id, "ask": "act", "act": "answer", "address": address, "want": want,
            "raised": 2, "value": "yes", "text": "and more", "from": "machine",
            "surface": "launcher", "keyed": true, "bid": {"change": "c", "mode": "post"}})
    };
    ask(&mut page, &answers(1, "skiff7"));
    assert_eq!(
        told(&mut page),
        json!({"id": 1, "acted": {"act": "answer", "address": "SKIFF7", "machine": MACHINE}}),
        "a pick the daemon steered wasn't told as acted"
    );
    ask(&mut page, &answers(2, UNHEARD));
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "acted": {"act": "answer", "address": UNHEARD, "kept": true}}),
        "a pick the daemon kept for a session unheard wasn't told as kept"
    );
    ask(&mut page, &answers(3, BIDS_BY));
    assert_eq!(
        told(&mut page),
        error(3, "node-refused", BIDS),
        "a pick the daemon refused wasn't told in the daemon's own words"
    );
    let heard = daemon.heard.lock().expect("what the daemon heard");
    let asked: Vec<&Value> = heard.iter().filter(|one| one["ask"] == "answer").collect();
    let own = |address: &str| {
        json!({"id": 2, "ask": "answer", "address": address, "want": want, "raised": 2,
            "value": "yes"})
    };
    assert_eq!(
        asked,
        [&own("SKIFF7"), &own(UNHEARD), &own(BIDS_BY)],
        "an answer is the daemon's own ask: its want, its raising and the pick, and \
         nothing else a page said"
    );
    assert_eq!(
        served.stand_in.steers(),
        [json!(null); 0],
        "an answer reached the node by the server's own hand"
    );
    let origin = live_origin(&served);
    assert_eq!(
        served.kept(),
        [
            format!("act: answer for SKIFF7, asked by a page at {origin}: done on skiff"),
            format!(
                "act: answer for WREN, asked by a page at {origin}: kept until its session is heard"
            ),
            format!("act: answer for SWIFT, asked by a page at {origin}: node-refused: {BIDS}"),
        ],
        "a line is kept of each answer asked"
    );
}

#[test]
fn a_second_act_for_a_session_is_refused_while_the_first_waits() {
    let served = served("twice-asked");
    let (mut first, mut second) = (live_page(&served, "acts"), live_page(&served, "acts"));
    // The node holds the first. A page's lines are taken in their order,
    // so the first waits by the time its page's next is weighed, and by
    // the time that one is answered, for any other page too.
    act(&mut first, 1, "stop", HELD);
    act(&mut first, 2, "close", &HELD.to_lowercase());
    assert_eq!(
        told(&mut first),
        error(2, "refused", "already asked"),
        "a second act for a session while the first waits"
    );
    act(&mut second, 3, "wake", HELD);
    assert_eq!(
        told(&mut second),
        error(3, "refused", "already asked"),
        "a second act for a session, from another page, while the first waits"
    );
    act(&mut second, 4, "pause", "TERN42");
    assert_eq!(
        told(&mut second)["acted"]["address"],
        "TERN42",
        "an act for another session was held back by the one waiting"
    );
    served.stand_in.lets_go();
    assert_eq!(
        told(&mut first),
        json!({"id": 1, "acted": {"act": "stop", "address": HELD, "machine": MACHINE}}),
        "the first act wasn't answered once the node answered it"
    );
    served.stand_in.lets_go();
    act(&mut second, 5, "resume", HELD);
    assert_eq!(
        told(&mut second)["acted"]["act"],
        "resume",
        "an act for the session once the first was answered"
    );
    // Each act the node heard, in no order: the first's steer and the
    // other session's leave the server on threads of their own.
    let word = |part: &Value| part.as_str().unwrap_or_default().to_owned();
    let steers = served.stand_in.steers();
    let sent = steers.iter().map(|steer| {
        format!(
            "{} {}",
            word(&steer["steer"]["act"]),
            word(&steer["address"])
        )
    });
    let mut sent: Vec<String> = sent.collect();
    sent.sort();
    let owed = [
        "pause TERN42".to_owned(),
        format!("resume {HELD}"),
        format!("stop {HELD}"),
    ];
    assert_eq!(sent, owed, "an act refused as already asked was sent");
}

#[test]
fn an_act_for_a_daemon_that_isnt_there_is_said_never_sent() {
    let served = served("never-sent");
    let mut page = live_page(&served, "gone");
    act(&mut page, 1, "pause", "SKIFF7");
    let answer = told(&mut page);
    let why = answer["error"]["message"].as_str().unwrap_or_default();
    assert_eq!(answer["error"]["code"], "unsteered", "{answer}");
    assert!(why.starts_with("never sent: "), "{answer}");
}

#[test]
fn an_act_for_a_socket_that_takes_no_connection_is_given_up_unsent() {
    let served = served("untaken");
    let full = Full::at(&served.folder.join("full.sock"));
    let mut page = live_page(&served, "shut");
    let asked = Instant::now();
    act(&mut page, 1, "close", "SKIFF7");
    let untaken = "never sent: the node's socket didn't take the connection in five seconds";
    assert_eq!(told(&mut page), error(1, "unsteered", untaken));
    let waited = asked.elapsed();
    assert!(
        waited >= ACT_PATIENCE,
        "an act was given up {waited:?} after it was asked, sooner than {ACT_PATIENCE:?}"
    );
    // Taken at last, long after the page was told: the connection kept
    // waiting is let go with nothing said on it, and only an act asked
    // from now on is sent. Three connections are read to their end by
    // then: the one that filled the socket, the one kept waiting and the
    // second act's.
    let daemon = full.opens(&[Does::Answers]);
    act(&mut page, 2, "pause", "TERN42");
    assert_eq!(told(&mut page)["acted"]["address"], "TERN42");
    daemon.has_read(3);
    let sent: Vec<Value> = daemon.steers();
    let named: Vec<&Value> = sent.iter().map(|steer| &steer["address"]).collect();
    assert_eq!(named, ["TERN42"], "an act given up as never sent was sent");
}

#[test]
fn an_act_the_node_took_and_never_answered_is_said_to_may_have_gone() {
    let served = served("unanswered");
    let mut page = live_page(&served, "acts");
    act(&mut page, 1, "stop", HUNG_UP_ON);
    let hung_up = "sent, no answer, so it may have gone: it hung up before answering";
    assert_eq!(told(&mut page), error(1, "unanswered", hung_up));
    assert_eq!(
        served.stand_in.steers().len(),
        1,
        "the node was sent the act it hung up on"
    );
    let mut page = live_page(&served, "deaf");
    let asked = Instant::now();
    act(&mut page, 2, "stop", "SKIFF7");
    let silent = "sent, no answer, so it may have gone: the node gave none in five seconds";
    assert_eq!(told(&mut page), error(2, "unanswered", silent));
    let waited = asked.elapsed();
    assert!(
        waited >= ACT_PATIENCE,
        "a silent node was given {waited:?} to answer an act, less than {ACT_PATIENCE:?}"
    );
}

#[test]
fn what_the_node_refuses_is_told_with_its_why() {
    let served = served("node-refused");
    let mut page = live_page(&served, "acts");
    act(&mut page, 1, "wake", NOBODY_BY);
    assert_eq!(told(&mut page), error(1, "node-refused", NOBODY));
}

#[test]
fn each_act_asked_is_kept_in_a_line_saying_who_asked_and_what_came_of_it() {
    let served = served("kept");
    let port = served.port;
    let mut live = live_page(&served, "acts");
    act(&mut live, 1, "pause", "skiff7");
    told(&mut live);
    act(&mut live, 2, "wake", NOBODY_BY);
    told(&mut live);
    let mut plain = own_page(&served, "acts");
    // His words to a session are no part of the line, and a line's end a
    // page says starts no line of its own.
    ask(
        &mut plain,
        &json!({"id": 3, "ask": "act", "act": "stop\nact: close", "address": "SKIFF7",
            "text": "his words"}),
    );
    told(&mut plain);
    assert_eq!(
        served.kept(),
        [
            format!(
                "act: pause for SKIFF7, asked by a page at http://{LIVE}:{port}: \
                 done on {MACHINE}"
            ),
            format!(
                "act: wake for {NOBODY_BY}, asked by a page at http://{LIVE}:{port}: \
                 node-refused: {NOBODY}"
            ),
            format!(
                "act: stop act: close for SKIFF7, asked by a page at \
                 http://localhost:{port}: refused: only a page at http://{LIVE}:{port} may act"
            ),
        ],
        "the server didn't keep a line for each act asked of it"
    );
}

#[test]
fn an_act_counts_among_the_asks_a_daemon_may_keep_waiting() {
    let served = served("crowded-act");
    let _full = Full::at(&served.folder.join("full.sock"));
    let mut page = live_page(&served, "shut");
    // Sixteen asks wait on the socket, each on a thread of its own, so the
    // act past them is told so at once and nothing of it waits.
    for id in 1..=16 {
        ask(
            &mut page,
            &json!({"id": id, "ask": "get", "keys": ["machine:a"]}),
        );
    }
    act(&mut page, 17, "pause", "SKIFF7");
    let crowded = "too many asks already wait on the daemon";
    assert_eq!(told(&mut page), error(17, "unavailable", crowded));
    act(&mut page, 18, "pause", "SKIFF7");
    assert_eq!(
        told(&mut page),
        error(18, "unavailable", crowded),
        "an act that was never asked left its session marked as asked"
    );
}
