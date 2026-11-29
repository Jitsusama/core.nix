//! The switch's reader: what the switch's system service runs, apart from
//! net's daemon, since signing in to the switch takes its admin password,
//! which lets its holder change the switch. Each minute it reads the four
//! status pages, System Info first, and signs in only when System Info
//! holds no status, as once the switch's session has ended: the sign-in is
//! plain HTTP, so each one puts the password on the home network in the
//! clear.
//! It writes only what the pages show, as a report (sources/switch.rs),
//! for net's daemon to read; never the password or the sign-in.

use std::fs;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use ureq::Agent;

use crate::model::SourceState;
use crate::sources::switch::{self, Pages, Report};
use crate::time;

/// How often the switch is read, as often as net's daemon reads its report.
const EVERY: Duration = Duration::from_secs(60);

/// How long one page may take.
const PAGE: Duration = Duration::from_secs(5);

/// How long the sign-in may take. The real switch answered its sign-in
/// as a failure in 13 of 25 rounds on 15 Nov, far more often than it drops
/// a page, so it may take longer over it than over a page; a slow answer
/// needn't end the round either, since the next read is what tells.
const SIGN_IN: Duration = Duration::from_secs(20);

/// How many times every request is made before the switch reads as
/// unreachable, past which only one it has just hung up on is asked again,
/// and the first pause between tries; a round signs in at most this often
/// too. The switch's web server closes
/// about one connection in four without a reply, at times twice running
/// (5 of 20 asks on 15 Nov), so a round of nine requests asked twice each
/// mostly lost one; five tries leave each about a 1 in 1000 chance. The
/// pause doubles after each, since its drops come in bursts: on 17 Nov it
/// hung up on all five tries of one page, 300 ms apart, twice in 40
/// minutes, and answered the next round each time.
const TRIES: usize = 5;
const PAUSE: Duration = Duration::from_millis(300);

/// How long a round asks the switch again, and how its pauses grow. A
/// hang-up means its web server took the connection, so the switch is up:
/// from 00:00 on 28 Nov to 10:40 on 29 Nov its pages read as unreachable
/// 144 times while it answered every ping, each time five hang-ups running
/// over 4.5 s, and each time the next round answered, 61 to 66 s later. So
/// every request is made `TRIES` times, and one it only hangs up on is
/// asked again past that until the round's 45 s are spent, the pause
/// doubling from 300 ms and stopping at 4.8 s, which asks about once each
/// 5 s through a burst. A request that fails any other way stops at
/// `TRIES`, so a switch that's off isn't waited on longer. Every page read
/// in a round, after a sign-in too, shares the round's time, not 45 s a
/// page. So hang-ups lengthen a round by at most 45 s and a last ask of up
/// to `PAGE`; past that, each page still to read gets only its `TRIES`, as
/// every page did before. The sign-ins keep their own `TRIES`.
struct Patience {
    pause: Duration,
    longest: Duration,
    round: Duration,
}

const PATIENCE: Patience = Patience {
    pause: PAUSE,
    longest: Duration::from_millis(4800),
    round: Duration::from_secs(45),
};

/// What a connection the switch closed without a reply is called.
const HUNG_UP: &str = "it closed the connection without a reply";

/// The switch's one account; its name can't be changed on these switches'
/// status pages, only its password.
const USER: &str = "admin";

pub fn run(address: &str) -> Result<(), String> {
    let folder = std::env::var_os("RUNTIME_DIRECTORY").map_or_else(
        || {
            Path::new(switch::REPORT)
                .parent()
                .map_or_else(PathBuf::new, Path::to_path_buf)
        },
        PathBuf::from,
    );
    let report = folder.join("report.json");
    let agent = agent();
    let mut told = None;
    loop {
        let said = round(
            &agent,
            address,
            password().as_deref(),
            time::now(),
            &PATIENCE,
        );
        // Each change of state goes to the journal, so a spell that has
        // passed can still be told apart by its reason. The reason never
        // holds the password: `kind` keeps only the failure's kind.
        let now = (said.state, said.reason.clone());
        if told.as_ref() != Some(&now) {
            eprintln!("{}", journalled(&said));
            told = Some(now);
        }
        let written = serde_json::to_string_pretty(&said).map_err(|error| error.to_string())?;
        write(&report, &(written + "\n"))
            .map_err(|error| format!("can't write the report: {error}"))?;
        thread::sleep(EVERY);
    }
}

/// The journal's line for what a round read: its state, and why.
fn journalled(report: &Report) -> String {
    let state = serde_json::to_value(report.state)
        .ok()
        .and_then(|state| state.as_str().map(str::to_owned))
        .unwrap_or_default();
    match report.reason.as_deref() {
        Some(why) => format!("the switch reads {state}: {why}"),
        None => format!("the switch reads {state}"),
    }
}

fn agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(PAGE))
        .user_agent("Mozilla/5.0")
        // Signed out, the switch answers 401 with its sign-in page, which
        // is an answer, not a failure: the parse tells it from a status.
        .http_status_as_error(false)
        .build()
        .into()
}

/// The password systemd hands the service, if it's been given one.
fn password() -> Option<String> {
    let folder = std::env::var_os("CREDENTIALS_DIRECTORY")?;
    let said = fs::read_to_string(Path::new(&folder).join("switch-password")).ok()?;
    let said = said.trim_end_matches(['\n', '\r']).to_owned();
    (!said.is_empty()).then_some(said)
}

/// One round: the pages as they come, and a sign-in and a second read only
/// when they hold no status. A sign-in the switch answered and the pages
/// still hold no status was refused, so the password isn't sent again; one
/// it didn't answer may still have started the session, so only the read
/// after it says whether to send it again.
fn round(
    agent: &Agent,
    address: &str,
    password: Option<&str>,
    now: u64,
    patience: &Patience,
) -> Report {
    let until = Instant::now() + patience.round;
    let report = |state, reason: Option<String>, status| Report {
        schema: switch::SCHEMA.into(),
        read_at: now,
        state,
        reason,
        status,
    };
    let first = match pages(agent, address, patience, until) {
        Ok(first) => first,
        Err(why) => return report(SourceState::Unreachable, Some(why), None),
    };
    if let Ok(status) = switch::parse(&first) {
        return report(SourceState::Answering, None, Some(status));
    }
    let Some(password) = password else {
        return report(
            SourceState::SignedOut,
            Some("no password is set for it".into()),
            None,
        );
    };
    let mut unanswered = "";
    for _ in 0..TRIES {
        let answered = sign_in(address, password);
        match pages(agent, address, patience, until).map(|pages| switch::parse(&pages)) {
            Ok(Ok(status)) => return report(SourceState::Answering, None, Some(status)),
            Ok(Err(why)) if answered.is_ok() => {
                return report(
                    SourceState::SignedOut,
                    Some(format!("its sign-in was refused: {why}")),
                    None,
                );
            }
            Ok(Err(_)) => unanswered = answered.err().unwrap_or_default(),
            Err(why) => return report(SourceState::Unreachable, Some(why), None),
        }
        thread::sleep(patience.pause);
    }
    report(
        SourceState::Unreachable,
        Some(format!("its sign-in didn't answer: {unanswered}")),
        None,
    )
}

/// Each status page, one at a time, since the switch drops a reply when
/// asked for two at once. A System Info page that holds no status ends the
/// read there: signed out, the switch may hang up on every other page
/// rather than serve its sign-in form, as it did for 16 rounds on 17 Nov,
/// and a read that waited on them would never reach the sign-in.
fn pages(
    agent: &Agent,
    address: &str,
    patience: &Patience,
    until: Instant,
) -> Result<Pages, String> {
    let mut pages = Pages::new();
    for page in switch::PAGES {
        let url = format!("http://{address}/{page}.htm");
        let text = again(patience, until, || {
            let text = agent
                .get(&url)
                .call()
                .and_then(|mut answer| answer.body_mut().read_to_string())
                .map_err(|error| kind(&error))?;
            if text.is_empty() {
                Err("it sent an empty page")
            } else {
                Ok(text)
            }
        })
        .map_err(|why| format!("its {} page didn't answer: {why}", switch::plainly(page)))?;
        let signed_out = page == "SystemInfoRpm" && !switch::holds_status(&text);
        pages.insert(page.to_owned(), text);
        if signed_out {
            break;
        }
    }
    Ok(pages)
}

/// Signs in, once. The switch ties the session to the address asking, and
/// its answer says nothing reliable, so the next read is what tells.
fn sign_in(address: &str, password: &str) -> Result<(), &'static str> {
    // Written by hand rather than through ureq, which sends a body after
    // its headers: the switch's web server reads a request in one read, so
    // it saw a sign-in with no body and hung up on every one. This goes in
    // one write, with the Referer and Origin the switch's own page sends.
    let body = format!(
        "username={}&password={}&logon=Login",
        form(USER),
        form(password)
    );
    let request = format!(
        "POST /logon.cgi HTTP/1.1\r\nHost: {address}\r\nUser-Agent: Mozilla/5.0\r\n\
         Referer: http://{address}/\r\nOrigin: http://{address}\r\n\
         Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    let at = if address.contains(':') {
        address.to_owned()
    } else {
        format!("{address}:80")
    };
    let to = at
        .to_socket_addrs()
        .ok()
        .and_then(|mut all| all.next())
        .ok_or("its address doesn't resolve")?;
    let mut stream = TcpStream::connect_timeout(&to, PAGE).map_err(|error| io_kind(&error))?;
    stream
        .set_write_timeout(Some(PAGE))
        .and_then(|()| stream.set_read_timeout(Some(SIGN_IN)))
        .and_then(|()| stream.write_all(request.as_bytes()))
        .map_err(|error| io_kind(&error))?;
    // Any answer at all counts as answered; the read after it decides
    // whether the session started.
    let mut first = [0; 1];
    match stream.read(&mut first) {
        Ok(0) => Err(HUNG_UP),
        Ok(_) => Ok(()),
        Err(error) => Err(io_kind(&error)),
    }
}

/// A form value as a browser encodes it: letters, digits and `-_.*` as
/// they are, a space as `+`, and every other byte as `%XX`.
fn form(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => {
                char::from(byte).to_string()
            }
            b' ' => "+".to_owned(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

/// What kind of failure a request met, in net's words. Only the kind is
/// said: ureq's own words could carry what was sent, the password included.
fn kind(error: &ureq::Error) -> &'static str {
    match error {
        ureq::Error::Timeout(_) => "it took too long",
        ureq::Error::Io(error) => io_kind(error),
        ureq::Error::Protocol(_)
        | ureq::Error::Http(_)
        | ureq::Error::LargeResponseHeader(..)
        | ureq::Error::BodyExceedsLimit(_) => "its answer couldn't be read",
        _ => "the connection failed",
    }
}

/// What kind of failure a connection met, in the same words.
fn io_kind(error: &io::Error) -> &'static str {
    use io::ErrorKind;
    match error.kind() {
        ErrorKind::ConnectionRefused => "it refused the connection",
        ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::UnexpectedEof => {
            HUNG_UP
        }
        ErrorKind::TimedOut | ErrorKind::WouldBlock => "it took too long",
        _ => "the connection failed",
    }
}

/// Makes one request until the switch answers it, the pause between tries
/// growing as `longer` says. It's made `TRIES` times however late in the
/// round; while it only hangs up, it's asked again past that until a pause
/// would end past `until`, and once it has failed any other way, it stops
/// at `TRIES`, or at once if it has been made that often.
fn again<T>(
    patience: &Patience,
    until: Instant,
    mut ask: impl FnMut() -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    let mut tries = 0;
    let mut only_hung_up = true;
    let mut pause = patience.pause;
    loop {
        let why = match ask() {
            Ok(answer) => return Ok(answer),
            Err(why) => why,
        };
        tries += 1;
        only_hung_up &= why == HUNG_UP;
        let spent = Instant::now() + pause > until;
        if tries >= TRIES && (!only_hung_up || spent) {
            return Err(why);
        }
        thread::sleep(pause);
        pause = longer(pause, patience);
    }
}

/// The pause after `pause`: twice it, up to the longest.
fn longer(pause: Duration, patience: &Patience) -> Duration {
    (pause * 2).min(patience.longest)
}

/// Writes a file whole, so net's daemon never reads half of one.
fn write(file: &Path, contents: &str) -> io::Result<()> {
    let fresh = file.with_extension("json.new");
    fs::write(&fresh, contents)?;
    fs::rename(fresh, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    const PASSWORD: &str = "a test password & more";

    /// A stand-in switch on a loopback port: it serves the contract's pages
    /// once signed in with `PASSWORD`, and the sign-in form until then, and
    /// keeps every request it was sent. Like the real switch's web server,
    /// it reads a request in one read and hangs up on one whose body hasn't
    /// come with it: the reader's sign-in, sent as headers then body, was
    /// closed without a reply every time on 15 Nov.
    fn switch_on_loopback(signed_in: bool) -> (String, Arc<Mutex<Vec<String>>>) {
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
                | Behaves::SilentlyOverTheSignIn => false,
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
    fn round(agent: &Agent, address: &str, password: Option<&str>, now: u64) -> Report {
        super::round(agent, address, password, now, &PATIENCE)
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
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK);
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
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &QUICK);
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
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &patience);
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
        let report = super::round(&agent(), &address, Some(PASSWORD), 10, &patience);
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
    fn a_switch_that_doesnt_answer_reads_as_unreachable() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        let address = listener.local_addr().expect("its address").to_string();
        drop(listener);
        let report = round(&agent(), &address, Some(PASSWORD), 10);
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
}
