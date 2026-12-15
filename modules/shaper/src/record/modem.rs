//! The cable modem's own word on the line, kept in the record beside the
//! reflectors' delays, so a fault the reflectors meet says in the same
//! file whether the line saw it too: each channel's power, signal to noise
//! and error counts, how the modem registered, how long it has been up,
//! and its log where that changed.
//!
//! It's read every five minutes, and at once when the reflectors start
//! losing probes, though never twice within a minute, on a thread of its
//! own, so a modem slow to answer never holds a probe back. The pages are
//! those a Hitron CODA answers with JSON under `/data/`; a page that
//! doesn't answer, or not as JSON, is kept as null, so a modem of another
//! make costs a few refused asks and records nothing of note. Only a
//! network that names its modem in `jitsusama.shaper.networks` has it read
//! (src/networks.rs), since the address is a cable modem's on that line
//! alone and anything's on another.

use serde_json::{Map, Value, json};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// How often the modem is read while nothing asks for it sooner.
const EVERY: Duration = Duration::from_secs(300);
/// The least time between two reads, however often loss asks.
const APART: Duration = Duration::from_secs(60);
/// How long a page may take to connect, and each read or write of it.
const WAIT: Duration = Duration::from_secs(3);
/// The most of an answer read: a CODA's largest page, its log of twenty
/// entries, was 4.5 KB on 15 December, so this holds a log many times
/// that. An answer past it is cut and read as null. It's kept near what
/// a page is because anything on a network that copies the router's
/// address answers here, and each answer goes into the record's file.
const MOST_BYTES: u64 = 64 << 10;
/// The pages read, each by the name its answer is kept under.
const PAGES: [(&str, &str); 7] = [
    ("system", "/data/getSysInfo.asp"),
    ("init", "/data/getCMInit.asp"),
    ("down", "/data/dsinfo.asp"),
    ("up", "/data/usinfo.asp"),
    ("down_ofdm", "/data/dsofdminfo.asp"),
    ("up_ofdm", "/data/usofdminfo.asp"),
    ("docsis", "/data/getCmDocsisWan.asp"),
];
/// The modem's log, kept only when it differs from the last kept.
const LOG: &str = "/data/status_log.asp";
/// Of the last this many reflector probes, `LOSS_BAR` lost asks for a read
/// at once: past what a reflector or two dropping now and then comes to,
/// and under the half lost while a path past the router failed.
const LOSS_OF: usize = 20;
const LOSS_BAR: usize = 6;

/// The modem's address as a socket takes it, `host:port`, from the address
/// its pages answer at as written (`http://host` or `http://host:port`),
/// or none for one written otherwise.
pub fn address(written: &str) -> Option<String> {
    let host = written.strip_prefix("http://")?.trim_end_matches('/');
    if host.is_empty() || host.contains(['/', '@', ' ']) {
        return None;
    }
    Some(if host.contains(':') {
        host.to_owned()
    } else {
        format!("{host}:80")
    })
}

/// The body of an HTTP answer whose status is 200, or none.
pub fn body(answer: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(answer).ok()?;
    let (head, body) = text.split_once("\r\n\r\n")?;
    let mut status = head.lines().next()?.split_whitespace();
    (status.next()?.starts_with("HTTP/") && status.next()? == "200").then_some(body)
}

/// The page `path` of the modem at `at`, read as JSON, or none.
fn page(at: &str, path: &str) -> Option<Value> {
    let to = at.to_socket_addrs().ok()?.next()?;
    let mut stream = TcpStream::connect_timeout(&to, WAIT).ok()?;
    stream.set_read_timeout(Some(WAIT)).ok()?;
    stream.set_write_timeout(Some(WAIT)).ok()?;
    // The ask goes in one write: `write!` on a bare stream sends each piece
    // of its format as a packet of its own.
    let ask = format!("GET {path} HTTP/1.0\r\nHost: {at}\r\nConnection: close\r\n\r\n");
    stream.write_all(ask.as_bytes()).ok()?;
    let mut answer = Vec::new();
    stream.take(MOST_BYTES).read_to_end(&mut answer).ok()?;
    serde_json::from_str(body(&answer)?.trim()).ok()
}

/// The record's line for a read made `at`, in ms, for the reason `asked`,
/// of `pages` by name, and the log where it changed since the last kept.
pub fn line(at: u64, asked: &str, pages: Map<String, Value>, log: Option<Value>) -> Value {
    let mut line = json!({ "at": at, "asked": asked });
    line["modem"] = Value::Object(pages);
    if let Some(log) = log {
        line["log"] = log;
    }
    line
}

/// The last reflector probes, lost or not, saying when enough are lost to
/// read the modem at once.
#[derive(Default)]
pub struct Losses {
    last: VecDeque<bool>,
}

impl Losses {
    /// Counts a probe, `lost` or answered, and says whether the last
    /// `LOSS_OF` hold `LOSS_BAR` lost.
    pub fn heard(&mut self, lost: bool) -> bool {
        self.last.push_back(lost);
        if self.last.len() > LOSS_OF {
            self.last.pop_front();
        }
        self.last.iter().filter(|l| **l).count() >= LOSS_BAR
    }
}

/// The modem's reads, made on a thread of their own, which ends when this
/// is dropped.
pub struct Reader {
    ask: Sender<()>,
    told: Receiver<Value>,
}

impl Reader {
    /// Starts reading the modem at `at`, `host:port`, at once.
    pub fn start(at: String) -> Self {
        let (ask, asked) = mpsc::channel();
        let (tell, told) = mpsc::channel();
        thread::spawn(move || reading(&at, &asked, &tell));
        Reader { ask, told }
    }

    /// Asks for a read now, which waits until a minute after the last.
    pub fn ask(&self) {
        let _ = self.ask.send(());
    }

    /// The record's line for a read made since this was last asked, if any.
    pub fn told(&self) -> Option<Value> {
        self.told.try_recv().ok()
    }
}

/// Reads the modem at `at` when due or `asked`, and tells each line, until
/// either end of the two goes.
fn reading(at: &str, asked: &Receiver<()>, tell: &Sender<Value>) {
    let mut last: Option<Instant> = None;
    let mut kept: Option<Value> = None;
    loop {
        let due = last.map_or(Duration::ZERO, |l| EVERY.saturating_sub(l.elapsed()));
        let why = match asked.recv_timeout(due) {
            Ok(()) if last.is_some_and(|l| l.elapsed() < APART) => continue,
            Ok(()) => "loss",
            Err(RecvTimeoutError::Timeout) => "due",
            Err(RecvTimeoutError::Disconnected) => return,
        };
        last = Some(Instant::now());
        let pages = PAGES
            .iter()
            .map(|(name, path)| ((*name).to_owned(), page(at, path).unwrap_or(Value::Null)))
            .collect();
        let log = page(at, LOG);
        let changed = log
            .as_ref()
            .filter(|log| kept.as_ref() != Some(*log))
            .cloned();
        if log.is_some() {
            kept = log;
        }
        if tell
            .send(line(super::now_ms(), why, pages, changed))
            .is_err()
        {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_modem_is_reached_at_the_address_written_and_port_80_where_none_is() {
        assert_eq!(address("http://10.0.0.1"), Some("10.0.0.1:80".into()));
        assert_eq!(address("http://10.0.0.1/"), Some("10.0.0.1:80".into()));
        assert_eq!(
            address("http://10.0.0.1:8080"),
            Some("10.0.0.1:8080".into())
        );
        for wrong in [
            "https://10.0.0.1",
            "10.0.0.1",
            "http://",
            "http://10.0.0.1/data",
        ] {
            assert_eq!(address(wrong), None, "{wrong} was taken");
        }
    }

    #[test]
    fn only_an_answer_saying_200_gives_its_body() {
        let ok = b"HTTP/1.0 200 OK\r\nServer: GoAhead-Webs\r\n\r\n[{\"snr\":\"40.366\"}]";
        assert_eq!(body(ok), Some("[{\"snr\":\"40.366\"}]"));
        assert_eq!(body(b"HTTP/1.0 404 Not Found\r\n\r\nnone"), None);
        assert_eq!(body(b"HTTP/1.0 200 OK\r\nno end to the head"), None);
        assert_eq!(body(b"SSH-2.0-OpenSSH\r\n\r\n200"), None, "not HTTP");
    }

    #[test]
    fn a_read_is_asked_once_six_of_the_last_twenty_probes_are_lost() {
        let mut losses = Losses::default();
        for _ in 0..19 {
            assert!(!losses.heard(false), "asked with nothing lost");
        }
        for _ in 0..5 {
            assert!(!losses.heard(true), "asked under six lost");
        }
        assert!(losses.heard(true), "six lost of twenty didn't ask");
        for _ in 0..13 {
            losses.heard(false);
        }
        assert!(losses.heard(false), "the six left the twenty early");
        assert!(
            !losses.heard(false),
            "a loss twenty probes past still asked"
        );
    }

    // A line no replay or live reading knows must pass them by, as a
    // pool's change of links does.
    #[test]
    fn a_read_s_line_holds_its_pages_and_a_changed_log_and_no_sample() {
        let pages: Map<String, Value> = [("down".to_owned(), json!([{"uncorrect": "0"}]))]
            .into_iter()
            .collect();
        let read = line(1_700_000_000_000, "loss", pages.clone(), Some(json!([])));
        assert_eq!(read["modem"]["down"][0]["uncorrect"], "0");
        assert_eq!(read["asked"], "loss");
        assert_eq!(read["log"], json!([]));
        assert!(
            crate::replay::parse(&read.to_string()).is_none(),
            "replay read a modem's line as a sample"
        );
        let unchanged = line(1_700_000_000_000, "due", pages, None);
        assert!(unchanged.get("log").is_none(), "an unchanged log was kept");
    }

    /// The log page read from a stand-in that answers one ask with a 200
    /// whose body is `answer`.
    fn served(answer: String) -> Option<Value> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let at = listener.local_addr().expect("its address").to_string();
        let serving = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("an ask");
            // The ask is read to its end: a socket closed with some of it
            // unread is reset, which takes the answer from the reader too.
            let mut ask = Vec::new();
            let mut piece = [0; 512];
            while !ask.ends_with(b"\r\n\r\n") {
                match stream.read(&mut piece) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => ask.extend_from_slice(&piece[..n]),
                }
            }
            // A reader that stops at its bound shuts the rest out.
            let whole = format!("HTTP/1.0 200 OK\r\n\r\n{answer}");
            let _ = stream.write_all(whole.as_bytes());
        });
        let read = page(&at, "/data/status_log.asp");
        serving.join().expect("the stand-in ended");
        read
    }

    #[test]
    fn a_page_is_read_to_many_times_a_real_log_and_no_further() {
        let entry = r#"{"index":1,"time":"12/14/26 10:58:59","event":"DHCP Renew"}"#;
        let log = |entries: usize| format!("[{}]", vec![entry; entries].join(","));
        let real = log(200);
        assert!(real.len() > 10_000, "the long log is {} bytes", real.len());
        assert_eq!(
            served(real).map(|read| read.as_array().map(Vec::len)),
            Some(Some(200)),
            "a log of two hundred entries wasn't read whole"
        );
        let past = log(2_000);
        assert!(
            u64::try_from(past.len()).expect("a length") > MOST_BYTES,
            "the endless log is {} bytes",
            past.len()
        );
        assert_eq!(served(past), None, "an answer past the bound was kept");
    }

    #[test]
    fn a_modem_that_answers_nothing_is_read_as_null_pages_at_once() {
        // Nothing listens on port 9 here, so each page is refused at once.
        let reader = Reader::start("127.0.0.1:9".into());
        let read = reader
            .told
            .recv_timeout(Duration::from_secs(30))
            .expect("a read");
        assert_eq!(read["asked"], "due");
        assert!(
            PAGES.iter().all(|(name, _)| read["modem"][*name].is_null()),
            "a page no modem answered held {read}"
        );
        assert!(
            read.get("log").is_none(),
            "a log no modem answered was kept"
        );
    }
}
