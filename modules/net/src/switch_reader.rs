//! The switch's reader: what the switch's system service runs, apart from
//! net's daemon, since signing in to the switch takes its admin password,
//! which lets its holder change the switch. Each minute it reads the four
//! status pages, System Info first, and signs in only when System Info
//! holds no status, as once the switch's session has ended: the sign-in is
//! plain HTTP, so each one puts the password on the home network in the
//! clear. Another network may hold the switch's address too, so it signs
//! in only to the hardware address the switch first served its status from.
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
use crate::record::Record;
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

/// Where the kernel lists the hardware address each neighbour answers
/// from, which the service's sandbox still lets it read.
const NEIGHBOURS: &str = "/proc/self/net/arp";

/// The file in the service's state folder keeping the hardware address the
/// switch first served its status from, so a restart or a boot elsewhere
/// still knows it.
const KNOWN: &str = "hardware-address";

/// Whether the box at the switch's address is one a round may send the
/// password to. Another network may use the home's range, another eero
/// home's among them, and a box there may hold the switch's address and
/// serve a page; the sign-in, plain HTTP, would hand it the password, for
/// anyone on that network to read. So a round signs in only where the
/// neighbour table lists, for the address, the hardware address the switch
/// first served its status from. Before it ever has, the first box is
/// trusted, as a machine is set up at home; and where the kept address is
/// lost, no box is.
struct Here<'a> {
    known: Kept<&'a str>,
    /// What the neighbour table lists for an address. It's asked before
    /// each sign-in, once a round's first read has put the address in the
    /// table.
    there: fn(&str) -> Option<String>,
}

/// What the state folder keeps of the switch's hardware address.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kept<T> {
    /// Nothing yet: the switch hasn't served its status since the folder
    /// was made.
    Unlearned,
    Is(T),
    /// A file is there but gives no address, saying why, so the switch was
    /// learned once and which box it was is lost.
    Lost(T),
}

impl Kept<String> {
    fn as_deref(&self) -> Kept<&str> {
        match self {
            Kept::Unlearned => Kept::Unlearned,
            Kept::Is(known) => Kept::Is(known),
            Kept::Lost(why) => Kept::Lost(why),
        }
    }
}

/// What the kept file's `read` says. Only a file that isn't there is
/// unlearned: one that is says the switch was learned, so one empty or
/// unreadable trusts no box until it's removed, rather than trusting the
/// next box at the address as a first use would.
fn kept_as(read: io::Result<String>) -> Kept<String> {
    match read {
        Ok(said) => {
            let said = said.trim().to_lowercase();
            if said.is_empty() {
                Kept::Lost("is empty".into())
            } else {
                Kept::Is(said)
            }
        }
        // Not there until the switch has first served its status.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Kept::Unlearned,
        Err(error) => Kept::Lost(format!("can't be read: {error}")),
    }
}

impl Here<'_> {
    /// Why the password mustn't go to the box at `address`, if it mustn't.
    fn refuses(&self, address: &str) -> Option<String> {
        match (self.known, (self.there)(address)) {
            (Kept::Lost(why), _) => Some(format!(
                "the hardware address kept for it {why}, so its password wasn't sent until that \
                 file is removed"
            )),
            (_, None) => Some(
                "no hardware address is listed for its address, so its password wasn't sent".into(),
            ),
            (Kept::Is(known), Some(there)) if !known.eq_ignore_ascii_case(&there) => Some(format!(
                "its address answers from {there}, not the switch's {known}, so its password \
                 wasn't sent"
            )),
            _ => None,
        }
    }
}

/// What the neighbour table lists for `address` now, as the service reads it.
fn listed(address: &str) -> Option<String> {
    // A table that can't be read lists nothing, which keeps the password
    // back, and the report's reason says no hardware address was listed.
    neighbour(&fs::read_to_string(NEIGHBOURS).ok()?, address)
}

/// The hardware address the neighbour table `table` lists for `address`,
/// in lowercase, where the kernel has heard it answer: where its flags
/// hold `ATF_COM`, 0x2. An address still being asked for is listed with
/// no such flag and a hardware address of zeros.
fn neighbour(table: &str, address: &str) -> Option<String> {
    let host = address.split(':').next().unwrap_or(address);
    table.lines().skip(1).find_map(|line| {
        let mut fields = line.split_whitespace();
        let (ip, _, flags, mac) = (
            fields.next()?,
            fields.next()?,
            fields.next()?,
            fields.next()?,
        );
        let flags = u32::from_str_radix(flags.trim_start_matches("0x"), 16).ok()?;
        (ip == host && flags & 0x2 != 0).then(|| mac.to_lowercase())
    })
}

/// The hardware address to keep after a round, if it's one to keep: the
/// one the address answered from when the round read the switch's status,
/// where none is kept. Only the first: serving a status takes no secret,
/// so a box elsewhere may serve one, and keeping its address in the
/// switch's place would send it the password the round after. A switch
/// that truly changed is learned anew once the kept file is removed.
fn learned(said: &Report, known: Kept<&str>, there: Option<String>) -> Option<String> {
    there.filter(|_| known == Kept::Unlearned && said.status.is_some())
}

pub fn run(address: &str) -> Result<(), String> {
    let folder = std::env::var_os("RUNTIME_DIRECTORY").map_or_else(
        || {
            Path::new(switch::REPORT)
                .parent()
                .map_or_else(PathBuf::new, Path::to_path_buf)
        },
        PathBuf::from,
    );
    let mut report = Record::named(
        folder.join("report.json"),
        "the switch's report",
        "reading the switch on",
    );
    let agent = agent();
    let mut told = None;
    let mut kept = std::env::var_os("STATE_DIRECTORY").map(|folder| {
        Record::named(
            PathBuf::from(folder).join(KNOWN),
            "the switch's hardware address",
            "signing in only to it until a restart",
        )
    });
    // Run with no state folder, by hand, it learns the switch anew each
    // start, as a machine set up at home does once.
    let mut known = kept.as_ref().map_or(Kept::Unlearned, |kept| {
        kept_as(fs::read_to_string(kept.file()))
    });
    match (&known, &kept) {
        (Kept::Lost(why), Some(kept)) => eprintln!(
            "the switch's hardware address at {} {why}: no box is sent its password until that \
             file is removed",
            kept.file().display()
        ),
        (Kept::Unlearned, _) => eprintln!(
            "no hardware address is kept for the switch yet: the first box at {address} to \
             serve its status is kept as it"
        ),
        _ => {}
    }
    // A keep that failed is tried again each round: the file is written
    // only when the switch is learned, so one failure left alone would be
    // first use again at the next start.
    let mut unkept: Option<String> = None;
    loop {
        let here = Here {
            known: known.as_deref(),
            there: listed,
        };
        let said = round(
            &agent,
            address,
            password().as_deref(),
            time::now(),
            &PATIENCE,
            &here,
        );
        if let Some(heard) = learned(&said, known.as_deref(), listed(address)) {
            eprintln!("the switch answers from {heard}, the only box it signs in to now");
            unkept = Some(format!("{heard}\n"));
            known = Kept::Is(heard);
        }
        if let (Some(kept), Some(contents)) = (kept.as_mut(), unkept.take()) {
            if let Some(said) = kept.keep(&contents) {
                eprintln!("{said}");
            }
            if kept.failing() {
                unkept = Some(contents);
            }
        }
        // Each change of state goes to the journal, so a spell that has
        // passed can still be told apart by its reason. The reason never
        // holds the password: `kind` keeps only the failure's kind.
        let now = (said.state, said.reason.clone());
        if told.as_ref() != Some(&now) {
            eprintln!("{}", journalled(&said));
            told = Some(now);
        }
        let written = serde_json::to_string_pretty(&said).map_err(|error| error.to_string())?;
        // A report that can't be written goes stale, which net's daemon
        // reads by its age; stopping here would mend nothing.
        if let Some(said) = report.keep(&(written + "\n")) {
            eprintln!("{said}");
        }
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
/// after it says whether to send it again. The password goes only to the
/// box `here` lets it go to.
fn round(
    agent: &Agent,
    address: &str,
    password: Option<&str>,
    now: u64,
    patience: &Patience,
    here: &Here,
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
        // Asked before each sign-in rather than once a round: a lid closed
        // through one try may open on another network, where the box at
        // the address is another by the next.
        if let Some(why) = here.refuses(address) {
            return report(SourceState::Unreachable, Some(why), None);
        }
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

#[cfg(test)]
#[path = "switch_reader_tests.rs"]
mod tests;
