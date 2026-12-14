//! The tests of the switch's reader: rounds against a stand-in for the
//! switch's web server that hangs up, drops, stalls and signs in as the
//! real one has been read doing, and the rule for asking again.

use super::*;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub(super) const PASSWORD: &str = "a test password & more";

/// The hardware address the stand-in switch answers from, with a letter
/// in it, so its case can differ.
pub(super) const MAC: &str = "02:00:00:00:00:3a";

/// The hardware address of a box at the switch's address that isn't it.
pub(super) const ANOTHER: &str = "02:00:00:00:00:99";

/// At home: the switch's address answers from the hardware address the
/// switch last served its status from.
const HOME: Here<'static> = Here {
    known: Kept::Is(MAC),
    there: |_| Some(MAC.to_owned()),
};

/// A stand-in switch on a loopback port: it serves the contract's pages
/// once signed in with `PASSWORD`, and the sign-in form until then, and
/// keeps every request it was sent. Like the real switch's web server,
/// it reads a request in one read and hangs up on one whose body hasn't
/// come with it: the reader's sign-in, sent as headers then body, was
/// closed without a reply every time on 15 Nov.
pub(super) fn switch_on_loopback(signed_in: bool) -> (String, Arc<Mutex<Vec<String>>>) {
    stand_in(signed_in, Behaves::Well)
}

/// How the stand-in's web server behaves.
#[derive(Clone, Copy, PartialEq)]
enum Behaves {
    Well,
    /// It closes about one connection in three without a reply, at
    /// random but the same each run, before acting on what was asked, as
    /// the real switch's web server closes about one in four. A fixed
    /// rhythm would fall in step with the round's requests.
    Flakily,
    /// It starts the session, then answers the sign-in only after longer
    /// than a page may take.
    SlowlyOverTheSignIn,
    /// It starts the session, then closes the sign-in's connection
    /// without a reply.
    SilentlyOverTheSignIn,
    /// It closes the sign-in's connection without a reply and starts no
    /// session, so a round tries again.
    IgnoresTheSignIn,
    /// Signed out, it serves System Info as its sign-in form but closes
    /// every other page's connection without a reply, as the real switch
    /// was read doing for 16 rounds from 03:10 on 17 Nov.
    HangsUpSignedOut,
    /// Signed in or not, it closes Port Statistics' connection without a
    /// reply, as the real switch did for one round at 03:51 on 17 Nov.
    HangsUpOnPortStatistics,
    /// It closes its first this many connections without a reply, then
    /// answers, as the real switch's bursts of hang-ups ran past five
    /// tries 144 times from 28 Nov to 29 Nov and ended within the minute.
    HangsUpAtFirst(usize),
    /// It closes each page's connections without a reply for this long
    /// from when that page is first asked for, then answers it.
    HangsUpOnEachPageFor(Duration),
    /// Signed out, it closes every page's connection without a reply
    /// for this long from when it starts, then serves System Info as its
    /// sign-in form; signed in, it closes every page's connection
    /// without a reply.
    HangsUpAWhileThenSignedIn(Duration),
}

/// What the stand-in knows of a request when it judges whether to hang up.
struct Asked<'a> {
    path: &'a str,
    session: bool,
    nth: usize,
    since_opened: Duration,
    since_first_of_page: Duration,
}

impl Behaves {
    fn hangs_up(self, asked: &Asked) -> bool {
        let page = asked.path.ends_with("Rpm.htm");
        match self {
            Behaves::HangsUpSignedOut => {
                !asked.session && page && asked.path != "/SystemInfoRpm.htm"
            }
            Behaves::HangsUpOnPortStatistics => asked.path == "/PortStatisticsRpm.htm",
            Behaves::HangsUpAtFirst(count) => asked.nth < count,
            Behaves::HangsUpOnEachPageFor(burst) => asked.since_first_of_page < burst,
            Behaves::HangsUpAWhileThenSignedIn(burst) => {
                page && (asked.session || asked.since_opened < burst)
            }
            Behaves::Well
            | Behaves::Flakily
            | Behaves::SlowlyOverTheSignIn
            | Behaves::SilentlyOverTheSignIn
            | Behaves::IgnoresTheSignIn => false,
        }
    }
}

fn stand_in(signed_in: bool, behaves: Behaves) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
    let address = listener.local_addr().expect("its address").to_string();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&heard);
    thread::spawn(move || {
        let mut session = signed_in;
        let opened = Instant::now();
        let mut dice: u32 = 0x9e37_79b9;
        let mut first_asked: HashMap<String, Instant> = HashMap::new();
        for (nth, stream) in listener.incoming().enumerate() {
            let Ok(mut stream) = stream else { return };
            let mut buffer = [0; 8192];
            let read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]).into_owned();
            let (headers, body) = request.split_once("\r\n\r\n").unwrap_or((&request, ""));
            let length = headers
                .lines()
                .find_map(|line| {
                    let line = line.to_ascii_lowercase();
                    let value = line.strip_prefix("content-length:")?;
                    value.trim().parse().ok()
                })
                .unwrap_or(0);
            if body.len() < length {
                kept.lock().expect("the log").push(format!("cut {request}"));
                continue;
            }
            let body = body.to_owned();
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            if behaves == Behaves::Flakily && dice.is_multiple_of(3) {
                kept.lock()
                    .expect("the log")
                    .push(format!("dropped {request}"));
                continue;
            }
            let path = request.split_whitespace().nth(1).unwrap_or("/").to_owned();
            let asked_for = first_asked.entry(path.clone()).or_insert_with(Instant::now);
            let asked = Asked {
                path: &path,
                session,
                nth,
                since_opened: opened.elapsed(),
                since_first_of_page: asked_for.elapsed(),
            };
            if behaves.hangs_up(&asked) {
                kept.lock()
                    .expect("the log")
                    .push(format!("hung up {request}"));
                continue;
            }
            kept.lock().expect("the log").push(request);
            if path == "/logon.cgi" && behaves == Behaves::IgnoresTheSignIn {
                continue;
            }
            if path == "/logon.cgi" {
                session = body.contains("password=a+test+password+%26+more");
                match behaves {
                    Behaves::SlowlyOverTheSignIn => thread::sleep(PAGE + PAUSE),
                    Behaves::SilentlyOverTheSignIn => continue,
                    _ => {}
                }
            }
            let page = path.trim_start_matches('/').trim_end_matches(".htm");
            let text = if session && switch::PAGES.contains(&page) {
                fs::read_to_string(format!(
                    "{}/contract/switch/{page}.htm",
                    env!("CARGO_MANIFEST_DIR")
                ))
                .expect("the contract has the page")
            } else {
                "<html><form action=logon.cgi></form></html>".to_owned()
            };
            let _ = write!(
                stream,
                "HTTP/1.0 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{text}",
                text.len()
            );
        }
    });
    (address, heard)
}

fn signed_in(heard: &Arc<Mutex<Vec<String>>>) -> usize {
    heard
        .lock()
        .expect("the log")
        .iter()
        .filter(|request| request.starts_with("POST /logon.cgi"))
        .count()
}

/// A round with the reader's own patience, as most tests read one.
pub(super) fn round(agent: &Agent, address: &str, password: Option<&str>, now: u64) -> Report {
    super::round(agent, address, password, now, &PATIENCE, &HOME)
}

/// Patience a test can sit through: a round of a second, its pauses a
/// few milliseconds, so a switch that keeps hanging up is given up on
/// quickly.
const QUICK: Patience = Patience {
    pause: Duration::from_millis(1),
    longest: Duration::from_millis(4),
    round: Duration::from_secs(1),
};

/// No pauses and a round of a few seconds, so only the count of tries
/// ends a request's asking, and a request asked without end fails in
/// seconds rather than a minute.
const UNHURRIED: Patience = Patience {
    pause: Duration::ZERO,
    longest: Duration::ZERO,
    round: Duration::from_secs(5),
};

/// How many times `again` asks before giving up, the request failing in
/// turn as `fails` says, its last failure repeating.
fn asked(patience: &Patience, until: Instant, fails: &[&'static str]) -> usize {
    let mut asked = 0;
    let said: Result<(), _> = again(patience, until, || {
        asked += 1;
        Err(fails[(asked - 1).min(fails.len() - 1)])
    });
    assert!(said.is_err(), "a request that always fails answered");
    asked
}

#[test]
fn with_no_password_it_says_signed_out_and_never_signs_in() {
    let (address, heard) = switch_on_loopback(false);
    let report = round(&agent(), &address, None, 10);
    assert_eq!(report.state, SourceState::SignedOut);
    assert_eq!(report.reason.as_deref(), Some("no password is set for it"));
    assert_eq!(signed_in(&heard), 0, "it signed in with nothing");
}

#[test]
fn it_signs_in_once_when_the_session_has_ended_and_reads_the_status() {
    let (address, heard) = switch_on_loopback(false);
    let report = round(&agent(), &address, Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(report.status.map(|status| status.ports.len()), Some(8));
    assert_eq!(signed_in(&heard), 1);
    let sign_in = heard
        .lock()
        .expect("the log")
        .iter()
        .find(|request| request.starts_with("POST /logon.cgi"))
        .cloned()
        .expect("a sign-in was sent");
    assert!(
        sign_in.contains(&format!("\r\nReferer: http://{address}/\r\n")),
        "the sign-in lacks the Referer the switch's own page sends: {sign_in}"
    );
}

#[test]
fn while_the_session_lasts_it_doesnt_sign_in_again() {
    let (address, heard) = switch_on_loopback(true);
    let report = round(&agent(), &address, Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(signed_in(&heard), 0, "it signed in over a live session");
}

#[test]
fn a_switch_that_drops_connections_is_asked_again_until_it_answers() {
    let (address, heard) = stand_in(false, Behaves::Flakily);
    let report = round(&agent(), &address, Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(report.status.map(|status| status.ports.len()), Some(8));
    assert_eq!(signed_in(&heard), 1, "a sign-in it answered was sent again");
    let dropped = |what: &str| {
        heard
            .lock()
            .expect("the log")
            .iter()
            .any(|request| request.starts_with(&format!("dropped {what}")))
    };
    assert!(dropped("GET"), "the stand-in dropped no page");
    assert!(dropped("POST"), "the stand-in dropped no sign-in");
}

#[test]
fn a_sign_in_answered_slowly_still_reads_the_status() {
    let (address, heard) = stand_in(false, Behaves::SlowlyOverTheSignIn);
    let report = round(&agent(), &address, Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(
        signed_in(&heard),
        1,
        "it signed in again over a session it had"
    );
}

#[test]
fn a_sign_in_closed_without_a_reply_is_judged_by_the_next_read() {
    let (address, heard) = stand_in(false, Behaves::SilentlyOverTheSignIn);
    let report = round(&agent(), &address, Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(
        signed_in(&heard),
        1,
        "it signed in again over a session it had"
    );
}

#[test]
fn a_signed_out_switch_that_hangs_up_on_its_other_pages_is_signed_in_to() {
    let (address, heard) = stand_in(false, Behaves::HangsUpSignedOut);
    let report = round(&agent(), &address, Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(report.status.map(|status| status.ports.len()), Some(8));
    assert_eq!(signed_in(&heard), 1);
}

#[test]
fn a_refused_password_on_a_switch_that_hangs_up_reads_as_signed_out() {
    let (address, heard) = stand_in(false, Behaves::HangsUpSignedOut);
    let report = round(&agent(), &address, Some("not it"), 10);
    assert_eq!(report.state, SourceState::SignedOut, "{:?}", report.reason);
    assert_eq!(
        report.reason.as_deref(),
        Some("its sign-in was refused: its System Info page holds no status, as if signed out")
    );
    assert_eq!(signed_in(&heard), 1, "a refused password was sent again");
}

#[test]
fn a_signed_in_switch_that_hangs_up_on_a_later_page_is_never_signed_in_to() {
    let (address, heard) = stand_in(true, Behaves::HangsUpOnPortStatistics);
    let started = Instant::now();
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK, &HOME);
    assert!(
        started.elapsed() < QUICK.round + PAGE,
        "a round that kept being hung up on took {:?}",
        started.elapsed()
    );
    assert_eq!(
        report.state,
        SourceState::Unreachable,
        "{:?}",
        report.reason
    );
    assert_eq!(
        report.reason.as_deref(),
        Some(
            "its Port Statistics page didn't answer: it closed the connection without a \
             reply"
        )
    );
    assert_eq!(signed_in(&heard), 0, "it signed in over a live session");
}

#[test]
fn a_switch_that_hangs_up_past_five_tries_is_asked_until_it_answers() {
    let (address, heard) = stand_in(true, Behaves::HangsUpAtFirst(TRIES * 2));
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK, &HOME);
    assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
    assert_eq!(report.status.map(|status| status.ports.len()), Some(8));
    assert_eq!(signed_in(&heard), 0, "it signed in over a live session");
}

#[test]
fn a_switch_whose_pages_each_hang_up_for_a_while_shares_one_rounds_time() {
    // Each page's burst fits in a round, but the second page's ends past
    // the round's time once the first has spent most of it. Each margin
    // is a second, for a loaded builder.
    let patience = Patience {
        pause: Duration::from_millis(1),
        longest: Duration::from_millis(1),
        round: Duration::from_secs(3),
    };
    let burst = Duration::from_secs(2);
    let (address, heard) = stand_in(true, Behaves::HangsUpOnEachPageFor(burst));
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &patience, &HOME);
    assert_eq!(
        report.state,
        SourceState::Unreachable,
        "each page was given a round's time: {:?}",
        report.reason
    );
    assert_eq!(
        report.reason.as_deref(),
        Some("its Port Setting page didn't answer: it closed the connection without a reply")
    );
    assert_eq!(signed_in(&heard), 0, "it signed in over a live session");
}

#[test]
fn a_read_after_a_sign_in_shares_the_rounds_time_with_the_read_before_it() {
    // The read before the sign-in spends most of the round, so the read
    // after it ends with the round, not a round later. Each margin is a
    // second, for a loaded builder.
    let patience = Patience {
        pause: Duration::from_millis(1),
        longest: Duration::from_millis(1),
        round: Duration::from_secs(3),
    };
    let burst = Duration::from_secs(2);
    let (address, heard) = stand_in(false, Behaves::HangsUpAWhileThenSignedIn(burst));
    let started = Instant::now();
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &patience, &HOME);
    let took = started.elapsed();
    assert!(
        took < patience.round + burst / 2,
        "the read after the sign-in was given a round of its own: {took:?}"
    );
    assert_eq!(
        report.reason.as_deref(),
        Some("its System Info page didn't answer: it closed the connection without a reply")
    );
    assert_eq!(
        signed_in(&heard),
        1,
        "the read before the sign-in ran out of round"
    );
}

#[test]
fn a_request_hung_up_on_is_asked_again_until_the_round_is_spent() {
    let patience = Patience {
        pause: Duration::from_millis(1),
        longest: Duration::from_millis(1),
        round: Duration::from_millis(200),
    };
    let started = Instant::now();
    let until = started + patience.round;
    let asked = asked(&patience, until, &[HUNG_UP]);
    let took = started.elapsed();
    assert!(asked > TRIES, "a hang-up was asked only {asked} times");
    assert!(
        took + patience.longest >= patience.round,
        "it stopped asking before the round was spent, at {took:?}"
    );
    assert!(
        took < Duration::from_secs(2),
        "it went on asking past the round, for {took:?}"
    );
}

#[test]
fn a_request_once_the_round_is_spent_is_still_made_five_times() {
    for why in [HUNG_UP, "it refused the connection", "it took too long"] {
        assert_eq!(asked(&QUICK, Instant::now(), &[why]), TRIES, "{why}");
    }
}

#[test]
fn a_request_that_fails_otherwise_is_made_at_most_five_times() {
    let until = Instant::now() + UNHURRIED.round;
    for why in ["it refused the connection", "it took too long"] {
        assert_eq!(asked(&UNHURRIED, until, &[why]), TRIES, "{why}");
    }
}

#[test]
fn a_request_that_took_too_long_before_hanging_up_is_made_five_times() {
    let until = Instant::now() + UNHURRIED.round;
    let fails = ["it took too long", HUNG_UP];
    assert_eq!(asked(&UNHURRIED, until, &fails), TRIES);
}

#[test]
fn a_request_hung_up_on_past_five_tries_stops_at_its_first_other_failure() {
    let until = Instant::now() + UNHURRIED.round;
    let mut fails = vec![HUNG_UP; TRIES + 2];
    fails.push("it refused the connection");
    assert_eq!(asked(&UNHURRIED, until, &fails), TRIES + 3);
}

#[test]
fn each_pause_between_tries_doubles_from_the_first_up_to_the_longest() {
    let pauses: Vec<u128> = std::iter::successors(Some(PATIENCE.pause), |pause| {
        Some(longer(*pause, &PATIENCE))
    })
    .take(7)
    .map(|pause| pause.as_millis())
    .collect();
    assert_eq!(pauses, [300, 600, 1200, 2400, 4800, 4800, 4800]);
}

#[test]
fn the_journal_says_the_state_and_why_but_never_the_password() {
    let (address, _) = switch_on_loopback(false);
    let refused = journalled(&round(&agent(), &address, Some("not it"), 10));
    assert_eq!(
        refused,
        "the switch reads signed-out: its sign-in was refused: its System Info page holds \
         no status, as if signed out"
    );
    let answered = journalled(&round(&agent(), &address, Some(PASSWORD), 10));
    assert_eq!(answered, "the switch reads answering");
    assert!(
        !refused.contains("not it") && !answered.contains(PASSWORD),
        "the journal holds a password: {refused} / {answered}"
    );
}

#[test]
fn a_refused_password_reads_as_signed_out_and_is_sent_once() {
    let (address, heard) = switch_on_loopback(false);
    let report = round(&agent(), &address, Some("not it"), 10);
    assert_eq!(report.state, SourceState::SignedOut);
    assert_eq!(signed_in(&heard), 1, "a refused password was sent again");
}

#[test]
fn the_password_is_in_no_report() {
    let (address, _) = switch_on_loopback(false);
    for password in [PASSWORD, "not it"] {
        let report = round(&agent(), &address, Some(password), 10);
        let written = serde_json::to_string(&report).expect("it writes");
        assert!(!written.contains(password), "the report holds the password");
    }
}

#[test]
fn a_box_at_the_address_that_isnt_the_switch_is_never_sent_the_password() {
    let unlisted = "no hardware address is listed for its address, so its password wasn't sent";
    for (known, there, why) in [
        (
            Kept::Is(MAC),
            (|_: &str| Some(ANOTHER.to_owned())) as fn(&str) -> Option<String>,
            "its address answers from 02:00:00:00:00:99, not the switch's \
             02:00:00:00:00:3a, so its password wasn't sent; a switch that was replaced is \
             learned anew once the hardware address kept for it is removed",
        ),
        (Kept::Is(MAC), |_| None, unlisted),
        (Kept::Unlearned, |_| None, unlisted),
        (
            Kept::Lost("is empty"),
            |_| Some(MAC.to_owned()),
            "the hardware address kept for it is empty, so its password wasn't sent until \
             that file is removed",
        ),
    ] {
        let (address, heard) = switch_on_loopback(false);
        let elsewhere = Here { known, there };
        let report = super::round(
            &agent(),
            &address,
            Some(PASSWORD),
            10,
            &PATIENCE,
            &elsewhere,
        );
        assert_eq!(
            report.state,
            SourceState::Unreachable,
            "{:?}",
            report.reason
        );
        assert_eq!(
            report.reason.as_deref(),
            Some(why),
            "it says otherwise why, with {known:?} kept"
        );
        assert_eq!(
            signed_in(&heard),
            0,
            "the password went to another box, with {known:?} kept"
        );
    }
}

#[test]
fn a_box_elsewhere_serving_a_status_then_its_form_is_never_sent_the_password() {
    let known = Kept::Is(MAC);
    let elsewhere = Here {
        known,
        there: |_| Some(ANOTHER.to_owned()),
    };
    let (serving, _) = switch_on_loopback(true);
    let status = super::round(
        &agent(),
        &serving,
        Some(PASSWORD),
        10,
        &PATIENCE,
        &elsewhere,
    );
    assert_eq!(
        (status.state, status.status.is_some()),
        (SourceState::Unreachable, false),
        "another box's status was read as the switch's: {:?}",
        status.reason
    );
    let kept = learned(&status, known, Some(ANOTHER.to_owned()));
    assert_eq!(
        kept, None,
        "a status from another box replaced the switch's address"
    );
    let (form, heard) = switch_on_loopback(false);
    let report = super::round(&agent(), &form, Some(PASSWORD), 70, &PATIENCE, &elsewhere);
    assert_eq!(
        signed_in(&heard),
        0,
        "the box elsewhere was sent the password: {:?}",
        report.reason
    );
}

#[test]
fn the_table_is_asked_again_before_each_sign_in() {
    let (address, heard) = stand_in(false, Behaves::IgnoresTheSignIn);
    // The table lists the switch's own hardware address the first time it's
    // asked, and another box's after, as it would once a lid opened on
    // another network partway through a round.
    let moving = Here {
        known: Kept::Is(MAC),
        there: |_| {
            static ASKED: AtomicUsize = AtomicUsize::new(0);
            let first = ASKED.fetch_add(1, Ordering::Relaxed) == 0;
            Some(if first { MAC } else { ANOTHER }.to_owned())
        },
    };
    let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK, &moving);
    assert_eq!(
        signed_in(&heard),
        1,
        "a sign-in went out once the box at the address had changed"
    );
    assert_eq!(
        report.state,
        SourceState::Unreachable,
        "{:?}",
        report.reason
    );
}

#[test]
fn a_kept_file_is_unlearned_only_where_it_isnt_there() {
    let missing = io::Error::from(io::ErrorKind::NotFound);
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    let denied_why = format!("can't be read: {denied}");
    for (read, kept) in [
        (Err(missing), Kept::Unlearned),
        (Ok("02:00:00:00:00:3A\n".to_owned()), Kept::Is(MAC)),
        (Ok(String::new()), Kept::Lost("is empty")),
        (Ok(" \n".to_owned()), Kept::Lost("is empty")),
        (Err(denied), Kept::Lost(denied_why.as_str())),
    ] {
        let said = format!("{read:?}");
        assert_eq!(kept_as(read).as_deref(), kept, "{said} was read otherwise");
    }
}

#[test]
fn a_switch_never_read_before_is_trusted_and_its_address_in_any_case_is_it() {
    let upper = MAC.to_uppercase();
    for known in [Kept::Unlearned, Kept::Is(upper.as_str())] {
        let (address, heard) = switch_on_loopback(false);
        let here = Here {
            known,
            there: |_| Some(MAC.to_owned()),
        };
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &PATIENCE, &here);
        assert_eq!(report.state, SourceState::Answering, "{:?}", report.reason);
        assert_eq!(signed_in(&heard), 1, "it didn't sign in as {known:?}");
    }
}

#[test]
fn a_status_is_read_unless_its_box_is_known_to_be_another() {
    let another = "its address answers from 02:00:00:00:00:99, not the switch's \
                   02:00:00:00:00:3a, so what it serves isn't read as the switch's; a switch \
                   that was replaced is learned anew once the hardware address kept for it is \
                   removed";
    for (known, there, state, why) in [
        (
            Kept::Is(MAC),
            (|_: &str| Some(ANOTHER.to_owned())) as fn(&str) -> Option<String>,
            SourceState::Unreachable,
            Some(another),
        ),
        (
            Kept::Unlearned,
            |_| Some(ANOTHER.to_owned()),
            SourceState::Answering,
            None,
        ),
        (Kept::Is(MAC), |_| None, SourceState::Answering, None),
        (
            Kept::Is(MAC),
            |_| Some(MAC.to_owned()),
            SourceState::Answering,
            None,
        ),
    ] {
        let (address, heard) = switch_on_loopback(true);
        let here = Here { known, there };
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &PATIENCE, &here);
        assert_eq!(
            (report.state, report.reason.as_deref()),
            (state, why),
            "a live session's status was read otherwise, with {known:?} kept"
        );
        assert_eq!(signed_in(&heard), 0, "it signed in over a live session");
    }
}

#[test]
fn the_neighbour_table_lists_an_address_only_once_heard() {
    // As the kernel writes it, its columns spaced more narrowly.
    let table = "IP address  HW type  Flags  HW address         Mask  Device\n\
                 10.0.0.30   0x1      0x2    02:00:00:00:00:AB  *     wlan0\n\
                 10.0.0.31   0x1      0x0    00:00:00:00:00:00  *     wlan0\n\
                 10.0.0.32   0x1      0x6    02:00:00:00:00:cd  *     wlan0\n";
    for (address, listed) in [
        ("10.0.0.30", Some("02:00:00:00:00:ab")),
        ("10.0.0.30:80", Some("02:00:00:00:00:ab")),
        ("10.0.0.31", None),
        ("10.0.0.32", Some("02:00:00:00:00:cd")),
        ("10.0.0.3", None),
    ] {
        assert_eq!(
            neighbour(table, address).as_deref(),
            listed,
            "{address} is listed otherwise"
        );
    }
    assert_eq!(
        neighbour("", "10.0.0.30"),
        None,
        "an empty table lists something"
    );
}

#[test]
fn the_hardware_address_kept_is_the_first_a_status_was_read_from_and_never_replaced() {
    let read = |status: bool| {
        let (address, _) = switch_on_loopback(status);
        let password = status.then_some(PASSWORD);
        round(&agent(), &address, password, 10)
    };
    let answering = read(true);
    let signed_out = read(false);
    let seen = || Some("02:00:00:00:00:ab".to_owned());
    for (said, known, kept) in [
        (&answering, Kept::Unlearned, Some("02:00:00:00:00:ab")),
        (&answering, Kept::Is(MAC), None),
        (&answering, Kept::Is("02:00:00:00:00:ab"), None),
        (&answering, Kept::Lost("is empty"), None),
        (&signed_out, Kept::Unlearned, None),
    ] {
        assert_eq!(
            learned(said, known, seen()).as_deref(),
            kept,
            "after a round reading {:?} with {known:?} kept",
            said.state
        );
    }
    assert_eq!(
        learned(&answering, Kept::Unlearned, None),
        None,
        "nothing listed was kept"
    );
}

#[test]
fn a_switch_that_doesnt_answer_reads_as_unreachable() {
    // Port 0 is one nothing can listen on, so the kernel refuses it every
    // time; a port freed by a listener of this test's own could be taken by
    // another case's switch, running beside it, before the round reached it.
    let report = round(&agent(), "127.0.0.1:0", Some(PASSWORD), 10);
    assert_eq!(report.state, SourceState::Unreachable);
    assert_eq!(
        report.reason.as_deref(),
        Some("its System Info page didn't answer: it refused the connection")
    );
    let written = serde_json::to_string(&report).expect("it writes");
    assert!(
        !written.contains(PASSWORD),
        "the password reached the report: {written}"
    );
}
