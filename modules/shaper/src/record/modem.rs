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
//!
//! Only what the modem measured of the line and how it registered is
//! kept (`KEPT`), each field and row held short, and the log's entries
//! held short without the hardware or IP addresses or file names in them,
//! in any of the forms they're written in (`unaddressed`): the record is
//! readable by every account on the machine, and its serial, hardware
//! addresses, the addresses it was leased and its provider's file names
//! say who and where the line is, not how it did. No more than
//! `READS_A_DAY` reads are kept in a day's file, counting those it held
//! before the shaper last started, and loss asks for `LOSS_A_DAY` of them
//! at most, so the five-minute reads go on through a long fault; the first
//! read refused of each kind is said, so a quiet modem isn't taken for a
//! reader that stopped. Each page kept prints to `MOST_KEPT` bytes at
//! most, so whatever answers at the address writes about 50 MiB a day at
//! worst and can't fill the disk.
//!
//! Long because its tests, near half of it, walk each bound a stranger at
//! the address meets, and the forms an address in the log is written in.

use serde_json::{Map, Value, json};
use std::collections::VecDeque;
use std::io::{BufRead, ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// How often the modem is read while nothing asks for it sooner.
const EVERY: Duration = Duration::from_secs(300);
/// The least time between two reads, however often loss asks.
const APART: Duration = Duration::from_secs(60);
/// How long a page may take to connect, and each read or write of it.
const WAIT: Duration = Duration::from_secs(3);
/// How long a page may take whole: an answer let out a byte at a time,
/// each within `WAIT`, would otherwise hold the reads for days.
const WITHIN: Duration = Duration::from_secs(10);
/// The most of an answer read, its head and body together: a CODA's
/// largest page, its log of twenty entries, was 4.5 KB on 15 December, so
/// this holds a log many times that. An answer past it is read as null.
/// It's kept near what a page is because anything on a network that copies
/// the router's address answers here.
const MOST_BYTES: usize = 64 << 10;
/// The most bytes a page's kept part prints to, as the record writes it,
/// or it's kept as null. What's kept can print longer than it was read, as
/// an escaped character or a number written anew does, and a CODA's down
/// page of 32 channels prints to about 6 KB.
const MOST_KEPT: usize = 16 << 10;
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
/// The fields kept of each page's rows, by the page's name: what a CODA
/// measured of the line, how it registered, how long it has been up and
/// what it carried. Its serial, hardware and IP addresses, gateway and
/// provider's file name are left out, as is any field a page gains later.
/// Each page's fields are written as one line, apart by spaces.
const KEPT: [(&str, &str); 7] = [
    (
        "system",
        "systemUptime systemTime swVersion hwVersion WRecPkt WSendPkt LRecPkt LSendPkt",
    ),
    (
        "init",
        "hwInit findDownstream ranging dhcp timeOfday downloadCfg registration eaeStatus \
         bpiStatus networkAccess trafficStatus",
    ),
    (
        "down",
        "portId channelId frequency modulation signalStrength snr dsoctets correcteds uncorrect",
    ),
    (
        "up",
        "portId channelId frequency bandwidth modtype scdmaMode signalStrength",
    ),
    (
        "down_ofdm",
        "receive ffttype Subcarr0freqFreq plclock ncplock mdc1lock plcpower SNR dsoctets \
         correcteds uncorrect",
    ),
    (
        "up_ofdm",
        "uschindex state frequency digAtten digAttenBo channelBw repPower repPower1_6 fftVal",
    ),
    ("docsis", "NetworkAccess CmIpLeaseDuration"),
];
/// The fields kept of each of the log's entries.
const LOGGED: &str = "index time type priority event";
/// The most rows kept of a page: a CODA bonds 32 downstream channels at
/// most, and the log holds twenty entries, newest first, so a longer one
/// keeps its newest.
const MOST_ROWS: usize = 40;
/// The most characters kept of a field: a CODA's longest seen, the state
/// of its key exchange (`bpiStatus`), is 32 while all is well and longer
/// while it authorizes again, which is when it's wanted whole.
const LONGEST_FIELD: usize = 64;
/// The most characters kept of a log entry's event: its longest seen on
/// 15 December was 150 with its addresses.
const LONGEST_EVENT: usize = 200;
/// What an address in a log event is said as.
const SAID: &str = "(an address)";
/// What a file's name in a log event is said as.
const FILED: &str = "(a file)";
/// The most bytes an address is read to: an IPv6 address ending in IPv4's
/// form, the longest written, is 45.
const LONGEST_ADDRESS: usize = 45;
/// Where each log event's hardware addresses begin: every one a CODA
/// logged on 15 December ended with them.
const ADDRESSES: &str = ";CM-MAC=";
/// The most reads kept in a day's file: one each five minutes is 288, and
/// loss asks for more while the line fails.
const READS_A_DAY: u32 = 400;
/// The most of a day's reads loss may ask for: what `READS_A_DAY` holds
/// past one each five minutes, so a day of loss, which asks once a minute,
/// leaves those. Without it, 140 minutes of loss spent the day.
const LOSS_A_DAY: u32 = 112;
/// A day in ms, as the record's files are each a UTC day's.
const MS_A_DAY: u64 = 86_400_000;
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
    page_within(at, path, WITHIN)
}

/// The page `path` of the modem at `at`, read as JSON, or none where it
/// isn't whole `within` the time given or runs past `MOST_BYTES`.
fn page_within(at: &str, path: &str, within: Duration) -> Option<Value> {
    let by = Instant::now() + within;
    let to = at.to_socket_addrs().ok()?.next()?;
    let mut stream = TcpStream::connect_timeout(&to, WAIT).ok()?;
    stream.set_write_timeout(Some(WAIT)).ok()?;
    // The ask goes in one write: `write!` on a bare stream sends each piece
    // of its format as a packet of its own.
    let ask = format!("GET {path} HTTP/1.0\r\nHost: {at}\r\nConnection: close\r\n\r\n");
    stream.write_all(ask.as_bytes()).ok()?;
    let mut answer = Vec::new();
    let mut piece = [0; 4_096];
    loop {
        let left = by.checked_duration_since(Instant::now())?;
        stream.set_read_timeout(Some(left.min(WAIT))).ok()?;
        match stream.read(&mut piece) {
            Ok(0) => break,
            Ok(read) => answer.extend_from_slice(&piece[..read]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
        if answer.len() > MOST_BYTES {
            return None;
        }
    }
    serde_json::from_str(body(&answer)?.trim()).ok()
}

/// `kept` where it prints to `MOST_KEPT` bytes at most, or null.
fn bounded(kept: Value) -> Value {
    if kept.to_string().len() <= MOST_KEPT {
        kept
    } else {
        Value::Null
    }
}

/// `field` held to `longest` characters where it's a string, kept where
/// it's a number, and none where it's anything else.
fn short(field: &Value, longest: usize) -> Option<Value> {
    match field {
        Value::String(text) => Some(Value::String(text.chars().take(longest).collect())),
        Value::Number(_) => Some(field.clone()),
        _ => None,
    }
}

/// The rows of `page`, each held to the fields `kept` names, made short,
/// or null where it isn't a list of rows, as another make's page isn't.
fn rows(page: &Value, kept: &str, longest: usize) -> Value {
    let Some(rows) = page.as_array() else {
        return Value::Null;
    };
    rows.iter()
        .take(MOST_ROWS)
        .map(|row| {
            let fields = row.as_object().into_iter().flatten();
            Value::Object(
                fields
                    .filter(|(name, _)| kept.split_whitespace().any(|one| one == *name))
                    .filter_map(|(name, field)| Some((name.clone(), short(field, longest)?)))
                    .collect(),
            )
        })
        .collect()
}

/// What of the page called `name` is kept: its rows' measures alone,
/// within `MOST_KEPT`.
fn measured(name: &str, page: &Value) -> Value {
    KEPT.iter()
        .find(|(page_name, _)| *page_name == name)
        .map_or(Value::Null, |(_, kept)| {
            bounded(rows(page, kept, LONGEST_FIELD))
        })
}

/// What of the modem's log is kept: each entry's index, time, kind and
/// priority held short as a page's fields are, and its event cut where
/// its hardware addresses begin, within `MOST_KEPT`; in each, an address
/// or a file's name is said as one. The event is cut before it's made
/// short, so a long one can't carry its addresses into what's kept.
fn logged(log: &Value) -> Value {
    let mut kept = rows(log, LOGGED, usize::MAX);
    for entry in kept.as_array_mut().into_iter().flatten() {
        for (name, field) in entry.as_object_mut().into_iter().flatten() {
            match field {
                Value::String(event) if name == "event" => {
                    let said = event
                        .find(ADDRESSES)
                        .map_or(event.as_str(), |at| &event[..at]);
                    *event = unaddressed(said, LONGEST_EVENT);
                }
                Value::String(text) => *text = unaddressed(text, LONGEST_FIELD),
                _ => {}
            }
        }
    }
    bounded(kept)
}

/// `text` with each address in it said as one: a hardware address of six
/// pairs of hex digits joined by colons or dashes, of three fours joined
/// by dots, or of twelve hex digits standing alone, and an IP address, of
/// four numbers joined by dots or of hex joined by colons; and each file's
/// name (`filed_at`), as a provider's config file's is in every DHCP
/// renewal a CODA logs. It's read only until `longest` characters are
/// said, so a page past any real log costs no more to read than one.
fn unaddressed(text: &str, longest: usize) -> String {
    let bytes = text.as_bytes();
    let mut said = String::with_capacity(text.len().min(longest));
    let mut count = 0;
    let mut at = 0;
    while at < bytes.len() && count < longest {
        if let Some(width) = address_at(bytes, at) {
            said.push_str(SAID);
            count += SAID.len();
            at += width;
        } else if let Some(width) = filed_at(bytes, at) {
            said.push_str(FILED);
            count += FILED.len();
            at += width;
        } else {
            // A char past ASCII is copied whole: an address is ASCII, so
            // none starts inside one.
            let width = text[at..].chars().next().map_or(1, char::len_utf8);
            said.push_str(&text[at..at + width]);
            count += 1;
            at += width;
        }
    }
    said.chars().take(longest).collect()
}

/// How many of `bytes` an address starting at `at` takes, or none where
/// none starts there. Every form but six pairs joined stands alone, with
/// no letter or digit beside it, so a number or a word that only holds
/// hex digits is kept.
fn address_at(bytes: &[u8], at: usize) -> Option<usize> {
    let rest = bytes.get(at..)?;
    let rest = &rest[..rest.len().min(LONGEST_ADDRESS)];
    if rest.get(..17).is_some_and(hardware) {
        return Some(17);
    }
    let beside = |byte: Option<&u8>, joins: &[u8]| {
        byte.is_some_and(|byte| byte.is_ascii_alphanumeric() || joins.contains(byte))
    };
    let before = at.checked_sub(1).and_then(|before| bytes.get(before));
    let alone =
        |width: usize, joins: &[u8]| !beside(before, joins) && !beside(bytes.get(at + width), &[]);
    let dotted = rest.get(..14).is_some_and(|fourteen| {
        fourteen.iter().enumerate().all(|(place, byte)| {
            if place % 5 == 4 {
                *byte == b'.'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
    });
    if dotted && alone(14, b".") {
        return Some(14);
    }
    let bare = rest
        .get(..12)
        .is_some_and(|twelve| twelve.iter().all(u8::is_ascii_hexdigit));
    if bare && alone(12, b"") {
        return Some(12);
    }
    let four = unended(run(rest, |byte| byte.is_ascii_digit() || byte == b'.'));
    if numbers(four) && alone(four.len(), b".") {
        return Some(four.len());
    }
    // An IPv6 address may end in IPv4's form, as ::ffff:10.0.0.7 does.
    let six = unended(run(rest, |byte| {
        byte.is_ascii_hexdigit() || byte == b':' || byte == b'.'
    }));
    let six = match six.iter().rposition(|byte| *byte == b':') {
        Some(last) if six.contains(&b'.') && !numbers(&six[last + 1..]) => {
            run(rest, |byte| byte.is_ascii_hexdigit() || byte == b':')
        }
        _ => six,
    };
    // Six colons part seven groups, as a whole IPv6 address has eight.
    let groups = six.split(|byte| *byte == b':').count();
    let wide = (six.windows(2).any(|pair| pair == b"::") && six.iter().any(u8::is_ascii_digit))
        || groups > 6;
    (wide && alone(six.len(), b":")).then_some(six.len())
}

/// How many of `bytes` a file's name starting at `at` takes, or none: a
/// word, at the start or after a space, ending in a dot and two to four
/// letters, with two characters or more before the dot, as
/// `file-modem.cfg` or a server's `www.example.net` does. A version or a
/// number ends in a digit, and `e.g.` has one letter before its dot, so
/// they're kept; what ends the word as a sentence's dot or comma does
/// isn't the name's.
fn filed_at(bytes: &[u8], at: usize) -> Option<usize> {
    let before = at.checked_sub(1).and_then(|before| bytes.get(before));
    if before.is_some_and(|byte| !byte.is_ascii_whitespace()) {
        return None;
    }
    let mut word = run(bytes.get(at..)?, |byte| !byte.is_ascii_whitespace());
    while let Some((last, shorter)) = word.split_last()
        && b".,;:)".contains(last)
    {
        word = shorter;
    }
    let dot = word.iter().rposition(|byte| *byte == b'.')?;
    let (name, kind) = (&word[..dot], &word[dot + 1..]);
    (name.len() >= 2 && (2..=4).contains(&kind.len()) && kind.iter().all(u8::is_ascii_alphabetic))
        .then_some(word.len())
}

/// `bytes` without the dots that end them: a dot that ends a sentence
/// isn't the address's.
fn unended(mut bytes: &[u8]) -> &[u8] {
    while let Some(shorter) = bytes.strip_suffix(b".") {
        bytes = shorter;
    }
    bytes
}

/// The longest start of `bytes` whose every byte is `kind`.
fn run(bytes: &[u8], kind: impl Fn(u8) -> bool) -> &[u8] {
    let end = bytes
        .iter()
        .position(|byte| !kind(*byte))
        .unwrap_or(bytes.len());
    &bytes[..end]
}

/// Whether `bytes` are four numbers to 255 joined by dots, as an IPv4
/// address is written.
fn numbers(bytes: &[u8]) -> bool {
    let parts: Vec<&[u8]> = bytes.split(|byte| *byte == b'.').collect();
    parts.len() == 4
        && parts.iter().all(|part| {
            (1..=3).contains(&part.len())
                && std::str::from_utf8(part)
                    .ok()
                    .and_then(|number| number.parse::<u16>().ok())
                    .is_some_and(|number| number <= 255)
        })
}

/// Whether `bytes`, seventeen, are a hardware address.
fn hardware(bytes: &[u8]) -> bool {
    bytes.iter().enumerate().all(|(at, byte)| {
        if at % 3 == 2 {
            *byte == b':' || *byte == b'-'
        } else {
            byte.is_ascii_hexdigit()
        }
    })
}

/// The record's line for a read made `at`, in ms, for the reason `asked`,
/// of `pages` by name, and the log where it differs from the last written
/// (`changed`).
pub fn line(at: u64, asked: &str, pages: Map<String, Value>, log: Option<Value>) -> Value {
    let mut line = json!({ "at": at, "asked": asked });
    line["modem"] = Value::Object(pages);
    if let Some(log) = log {
        line["log"] = log;
    }
    line
}

/// The log to write of one read, `log`, null where it couldn't be read:
/// itself where it differs from the last `written`, which it becomes, and
/// none where it doesn't. A log that couldn't be read is written as null
/// once, so a line without one always means the last written still holds,
/// and one read again after it is written again.
fn changed(written: &mut Option<Value>, log: Value) -> Option<Value> {
    if written.as_ref() == Some(&log) {
        return None;
    }
    *written = Some(log.clone());
    Some(log)
}

/// The record's line for a read made `at`, in ms, for the reason `asked`,
/// that was refused: the first of its kind in a day, past which the
/// modem's lines of that kind stop until the day ends. Without it a
/// reader of the day couldn't tell the quiet from a reader that stopped.
pub fn refused(at: u64, asked: &str) -> Value {
    json!({ "at": at, "asked": asked, "refused": true })
}

/// How many of the record's `lines` are the modem's reads, and how many
/// of those loss asked for.
pub fn kept_reads(lines: impl BufRead) -> (u32, u32) {
    let (mut reads, mut losses) = (0_u32, 0_u32);
    for line in lines.lines().map_while(Result::ok) {
        if line.contains("\"modem\":") {
            reads = reads.saturating_add(1);
            losses = losses.saturating_add(u32::from(line.contains("\"asked\":\"loss\"")));
        }
    }
    (reads, losses)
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
    /// Starts reading the modem at `at`, `host:port`, at once, its reads
    /// kept in the record's `folder`.
    pub fn start(at: String, folder: PathBuf) -> Self {
        let (ask, asked) = mpsc::channel();
        let (tell, told) = mpsc::channel();
        thread::spawn(move || {
            // Today's file is counted here rather than by the recording,
            // which a day's 60 MB would hold back from its first probe.
            let today = super::day_file(&folder, std::time::SystemTime::now());
            let (reads, losses) = std::fs::File::open(today)
                .map_or((0, 0), |file| kept_reads(std::io::BufReader::new(file)));
            let day = Day {
                since_1970: super::now_ms() / MS_A_DAY,
                reads,
                losses,
                ..Day::default()
            };
            reading(&at, day, (&asked, &tell));
        });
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

/// The reads kept in one of the record's days, by its count since 1970:
/// all of them, those loss asked for, and whether a refusal of a loss's
/// read or a due one has been said since this started.
#[derive(Default)]
struct Day {
    since_1970: u64,
    reads: u32,
    losses: u32,
    loss_said: bool,
    due_said: bool,
}

/// What became of a read asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Taken {
    Kept,
    /// Refused, `first` where it's the first of its kind refused since
    /// the day began or this started, which is said.
    Refused {
        first: bool,
    },
}

impl Day {
    /// Whether a read made on `day`, which `loss` asked for or not, is
    /// kept: one of the first `READS_A_DAY` in its day's file, and of
    /// loss's, one of its first `LOSS_A_DAY`.
    fn read(&mut self, day: u64, loss: bool) -> Taken {
        if day != self.since_1970 {
            *self = Day {
                since_1970: day,
                ..Day::default()
            };
        }
        if self.reads < READS_A_DAY && (!loss || self.losses < LOSS_A_DAY) {
            self.reads += 1;
            self.losses += u32::from(loss);
            return Taken::Kept;
        }
        let said = if loss {
            &mut self.loss_said
        } else {
            &mut self.due_said
        };
        Taken::Refused {
            first: !std::mem::replace(said, true),
        }
    }
}

/// Reads the modem at `at` when due or `asked`, counting from those
/// already kept on `day`, and tells each line, until either end of the two
/// goes.
fn reading(at: &str, mut day: Day, (asked, tell): (&Receiver<()>, &Sender<Value>)) {
    let mut last: Option<Instant> = None;
    let mut written: Option<Value> = None;
    loop {
        let due = last.map_or(Duration::ZERO, |l| EVERY.saturating_sub(l.elapsed()));
        let why = match asked.recv_timeout(due) {
            Ok(()) if last.is_some_and(|l| l.elapsed() < APART) => continue,
            Ok(()) => "loss",
            Err(RecvTimeoutError::Timeout) => "due",
            Err(RecvTimeoutError::Disconnected) => return,
        };
        last = Some(Instant::now());
        match day.read(super::now_ms() / MS_A_DAY, why == "loss") {
            Taken::Kept => {}
            Taken::Refused { first: false } => continue,
            Taken::Refused { first: true } => {
                if tell.send(refused(super::now_ms(), why)).is_err() {
                    return;
                }
                continue;
            }
        }
        let pages = PAGES
            .iter()
            .map(|(name, path)| {
                let read = page(at, path).map_or(Value::Null, |read| measured(name, &read));
                ((*name).to_owned(), read)
            })
            .collect();
        let log = page(at, LOG).map_or(Value::Null, |log| logged(&log));
        let log = changed(&mut written, log);
        if tell.send(line(super::now_ms(), why, pages, log)).is_err() {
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
        let refusal = refused(1_700_000_000_000, "loss").to_string();
        assert!(
            crate::replay::parse(&refusal).is_none() && kept_reads(refusal.as_bytes()) == (0, 0),
            "a refused read's line was read as a sample or counted as a read"
        );
    }

    #[test]
    fn only_a_page_s_measures_are_kept_never_who_or_where_the_line_is() {
        let system = json!([{
            "systemUptime": "150h:12m:09s",
            "WRecPkt": "12345",
            "serialNumber": "SERIAL0001",
            "rfMac": "02:00:00:00:00:e0",
            "wanIp": "10.0.0.7",
            "lanIp": "10.0.0.1",
        }]);
        assert_eq!(
            measured("system", &system),
            json!([{ "systemUptime": "150h:12m:09s", "WRecPkt": "12345" }]),
            "a serial, hardware or IP address was kept"
        );
        let docsis = json!([{
            "NetworkAccess": "Permitted",
            "CmIpAddress": "10.0.0.8",
            "CmGateway": "10.0.0.9",
            "Configname": "provider-file.cfg",
        }]);
        assert_eq!(
            measured("docsis", &docsis),
            json!([{ "NetworkAccess": "Permitted" }]),
            "a leased address or the provider's file name was kept"
        );
        assert_eq!(
            measured("down", &json!([{ "snr": "40.366", "newField": "x" }])),
            json!([{ "snr": "40.366" }]),
            "a field no CODA page had was kept"
        );
        assert_eq!(
            measured("nowhere", &docsis),
            Value::Null,
            "a page not read was kept"
        );
    }

    #[test]
    fn a_page_of_another_make_or_past_its_bounds_is_kept_short_or_null() {
        assert_eq!(
            measured("down", &json!({ "snr": "40" })),
            Value::Null,
            "a page not a list of rows was kept"
        );
        let long = "9".repeat(500);
        let rows: Vec<Value> = (0..100)
            .map(|_| json!({ "snr": long, "uncorrect": [1] }))
            .collect();
        let kept = measured("down", &Value::Array(rows));
        let kept = kept.as_array().expect("rows kept");
        assert_eq!(kept.len(), MOST_ROWS, "rows past the bound were kept");
        assert_eq!(
            kept[0],
            json!({ "snr": "9".repeat(LONGEST_FIELD) }),
            "a field was kept past its length, or a field not a string or number was kept"
        );
    }

    #[test]
    fn a_log_entry_is_kept_without_its_hardware_addresses() {
        let log = json!([
            {
                "index": 1,
                "time": "12/14/26 10:58:59",
                "event": "REGISTRATION COMPLETE - Waiting for Operational status;\
                           CM-MAC=02:00:00:00:00:e0;CMTS-MAC=02:00:00:00:00:e1;CM-QOS=1.1;",
                "owner": "someone",
            },
            {
                "index": 2,
                "type": "02:00:00:00:00:e5",
                "event": "MAC Addr: 02-00-00-00-00-E1 lost",
            },
            { "index": 3, "event": "é".repeat(300) },
            {
                "index": 4,
                "time": "x".repeat(100),
                "type": "y".repeat(100),
                "priority": 3,
                "event": "Lease 10.0.0.7. Router fe80::200:ff:fe00:e2 dotted 0200.0000.00e3 \
                           bare 0200000000E4 kept 10:58:59 v1.1 CM-QOS 123456789012345 \
                           999.0.0.1 dead:beef mapped ::ffff:10.0.0.8.",
            },
            // A CODA's own words, as modules/net/contract/modem holds them.
            {
                "index": 5,
                "event": "DHCP Renew - lease parameters tftp file-modem.cfg modified;\
                           CM-MAC=02:00:00:00:10:01;CMTS-MAC=02:00:00:00:10:02;",
            },
            {
                "index": 6,
                "event": "SW file bac1020000000010.bin from www.example.net, failed. \
                           P1.6hi N/A. e.g. v3.1 ok.",
            },
        ]);
        let kept = logged(&log);
        assert_eq!(
            kept[0],
            json!({
                "index": 1,
                "time": "12/14/26 10:58:59",
                "event": "REGISTRATION COMPLETE - Waiting for Operational status",
            }),
            "an entry's addresses or a field not logged were kept"
        );
        assert_eq!(
            (&kept[1]["event"], &kept[1]["type"]),
            (
                &json!("MAC Addr: (an address) lost"),
                &json!("(an address)")
            ),
            "an address inside an event, or in a field beside it, was kept"
        );
        assert_eq!(
            (&kept[4]["event"], &kept[5]["event"]),
            (
                &json!("DHCP Renew - lease parameters tftp (a file) modified"),
                &json!("SW file (a file) from (a file), failed. P1.6hi N/A. e.g. v3.1 ok.")
            ),
            "a file's or a server's name was kept, or a word, a version or a code was taken \
             for one"
        );
        assert_eq!(
            kept[2]["event"],
            "é".repeat(LONGEST_EVENT),
            "an event was kept past its length"
        );
        assert_eq!(
            kept[3],
            json!({
                "index": 4,
                "time": "x".repeat(LONGEST_FIELD),
                "type": "y".repeat(LONGEST_FIELD),
                "priority": 3,
                "event": "Lease (an address). Router (an address) dotted (an address) \
                           bare (an address) kept 10:58:59 v1.1 CM-QOS 123456789012345 \
                           999.0.0.1 dead:beef mapped (an address).",
            }),
            "an IP address or a hardware address of another form was kept, a time, a \
             version or a number was taken for one, or a field was kept past its length"
        );
    }

    #[test]
    fn no_more_than_a_day_s_reads_are_kept_until_the_day_passes() {
        let mut day = Day {
            since_1970: 7,
            ..Day::default()
        };
        let kept = (0..READS_A_DAY + 5)
            .filter(|_| day.read(7, false) == Taken::Kept)
            .count();
        assert_eq!(
            kept,
            usize::try_from(READS_A_DAY).expect("a count"),
            "reads past a day's were kept"
        );
        assert_eq!(
            day.read(8, false),
            Taken::Kept,
            "a read the next day wasn't kept"
        );
        let mut restarted = Day {
            since_1970: 7,
            reads: READS_A_DAY - 1,
            ..Day::default()
        };
        let reads = [restarted.read(7, false), restarted.read(7, false)];
        assert_eq!(
            reads,
            [Taken::Kept, Taken::Refused { first: true }],
            "a restart kept a read past the day's, or the day's last wasn't kept"
        );
    }

    // A day of loss asks once a minute, which would spend the day in 140
    // minutes and leave the rest of it with no read at all.
    #[test]
    fn loss_spends_only_its_own_share_of_a_day_and_its_first_refusal_is_said() {
        let mut day = Day {
            since_1970: 7,
            ..Day::default()
        };
        let losses: Vec<Taken> = (0..LOSS_A_DAY + 3).map(|_| day.read(7, true)).collect();
        let kept = losses.iter().filter(|read| **read == Taken::Kept).count();
        assert_eq!(
            (kept, losses[kept], losses[kept + 1]),
            (
                usize::try_from(LOSS_A_DAY).expect("a count"),
                Taken::Refused { first: true },
                Taken::Refused { first: false }
            ),
            "loss kept past its share, or its first refusal wasn't said once"
        );
        let due = (0..READS_A_DAY)
            .filter(|_| day.read(7, false) == Taken::Kept)
            .count();
        assert_eq!(
            due,
            usize::try_from(READS_A_DAY - LOSS_A_DAY).expect("a count"),
            "the five-minute reads didn't have the rest of the day once loss spent its share"
        );
        assert!(
            due >= 288,
            "a day past loss's share holds fewer than one read each five minutes"
        );
    }

    #[test]
    fn a_day_s_reads_are_counted_from_the_modem_s_lines_in_its_file() {
        let file = concat!(
            "{\"at\":1,\"rtt\":12.5,\"rx\":3}\n",
            "{\"asked\":\"due\",\"at\":2,\"modem\":{\"down\":null}}\n",
            "{\"at\":3,\"network\":\"modem\"}\n",
            "{\"asked\":\"loss\",\"at\":4,\"log\":null,\"modem\":{}}\n",
            "{\"asked\":\"due\",\"at\":5,\"mod",
        );
        assert_eq!(
            kept_reads(file.as_bytes()),
            (2, 1),
            "a sample, a network named modem or a cut line was counted, or a read or a \
             loss's wasn't"
        );
    }

    #[test]
    fn a_log_is_written_where_it_differs_from_the_last_written_null_included() {
        let log = json!([{ "index": 1, "event": "DHCP Renew" }]);
        let mut written = None;
        let wrote: Vec<Option<Value>> = [log.clone(), log.clone(), Value::Null, Value::Null, log]
            .into_iter()
            .map(|read| changed(&mut written, read))
            .collect();
        let log = json!([{ "index": 1, "event": "DHCP Renew" }]);
        assert_eq!(
            wrote,
            [Some(log.clone()), None, Some(Value::Null), None, Some(log)],
            "a failed read was taken for the log unchanged, or a log read again wasn't written"
        );
    }

    #[test]
    fn a_page_whose_kept_part_prints_past_the_bound_is_kept_as_null() {
        let entry = |event: &str| json!({ "index": 1, "event": event });
        let real: Vec<Value> = (0..20).map(|_| entry("DHCP Renew")).collect();
        assert_ne!(
            logged(&Value::Array(real)),
            Value::Null,
            "a log of twenty entries was taken for one past the bound"
        );
        // Each control character prints as six bytes: 40 entries of 200
        // read 8 KB and print 48 KB.
        let escaped: Vec<Value> = (0..MOST_ROWS)
            .map(|_| entry(&"\u{1}".repeat(LONGEST_EVENT)))
            .collect();
        assert_eq!(
            logged(&Value::Array(escaped)),
            Value::Null,
            "a log printing past the bound was kept"
        );
    }

    /// The log page read from a stand-in that answers one ask with `whole`,
    /// its head and body, a byte every `apart` where that's given, over and
    /// over until the reader stops, and read `within` that long.
    fn served_as(whole: Vec<u8>, apart: Option<Duration>, within: Duration) -> Option<Value> {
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
            let Some(apart) = apart else {
                let _ = stream.write_all(&whole);
                return;
            };
            for piece in whole.iter().cycle() {
                if stream.write_all(&[*piece]).is_err() {
                    return;
                }
                thread::sleep(apart);
            }
        });
        let read = page_within(&at, "/data/status_log.asp", within);
        serving.join().expect("the stand-in ended");
        read
    }

    /// The log page read from a stand-in that answers with a 200 whose body
    /// is `answer`, at once.
    fn served(answer: &str) -> Option<Value> {
        served_as(format!("{HEAD}{answer}").into_bytes(), None, WITHIN)
    }

    const HEAD: &str = "HTTP/1.0 200 OK\r\n\r\n";

    #[test]
    fn a_page_is_read_to_its_bound_and_not_a_byte_past() {
        let entry = r#"{"index":1,"time":"12/14/26 10:58:59","event":"DHCP Renew"}"#;
        let log = format!("[{}]", vec![entry; 200].join(","));
        // Spaces after the log fill the answer to the bound: one past it
        // is refused, though the log before them reads whole.
        let to = |bytes: usize| format!("{log}{}", " ".repeat(bytes - HEAD.len() - log.len()));
        assert_eq!(
            served(&to(MOST_BYTES)).map(|read| read.as_array().map(Vec::len)),
            Some(Some(200)),
            "an answer of the bound's bytes wasn't read whole"
        );
        assert_eq!(
            served(&to(MOST_BYTES + 1)),
            None,
            "an answer a byte past the bound was kept"
        );
    }

    #[test]
    fn a_page_let_out_a_byte_at_a_time_is_given_up_whole() {
        // The stand-in goes on until the reader stops, so a reader with no
        // deadline for the whole page never ends this.
        let answer = format!("{HEAD}[]").into_bytes();
        assert_eq!(
            served_as(
                answer,
                Some(Duration::from_millis(20)),
                Duration::from_millis(500)
            ),
            None,
            "a page let out a byte at a time was read"
        );
    }

    // What a read keeps, through the reader as it runs: a modem that
    // answers every page with its serial, its addresses and a measure.
    #[test]
    fn a_read_keeps_each_page_s_measures_and_never_the_modem_s_serial_or_addresses() {
        let answer = format!(
            "{HEAD}{}",
            json!([{
                "systemUptime": "150h:12m:09s",
                "snr": "40.366",
                "serialNumber": "SERIAL0001",
                "wanIp": "10.0.0.7",
                "event": "DHCP Renew;CM-MAC=02:00:00:00:00:e0;",
            }])
        );
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let at = listener.local_addr().expect("its address").to_string();
        // Seven pages and the log, each asked once.
        let serving = thread::spawn(move || {
            for _ in 0..=PAGES.len() {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut ask = Vec::new();
                let mut piece = [0; 512];
                while !ask.ends_with(b"\r\n\r\n") {
                    match stream.read(&mut piece) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => ask.extend_from_slice(&piece[..n]),
                    }
                }
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        let reader = Reader::start(at, PathBuf::from("/no/record"));
        let read = reader
            .told
            .recv_timeout(Duration::from_secs(30))
            .expect("a read");
        serving.join().expect("the stand-in ended");
        let text = read.to_string();
        assert_eq!(
            (
                &read["modem"]["system"],
                &read["modem"]["down"],
                &read["log"]
            ),
            (
                &json!([{ "systemUptime": "150h:12m:09s" }]),
                &json!([{ "snr": "40.366" }]),
                &json!([{ "event": "DHCP Renew" }])
            ),
            "a read didn't keep its pages' measures and its log's event: {text}"
        );
        assert!(
            ["SERIAL0001", "10.0.0.7", "02:00:00:00:00:e0"]
                .iter()
                .all(|who| !text.contains(who)),
            "a read kept the modem's serial or an address: {text}"
        );
    }

    #[test]
    fn a_modem_that_answers_nothing_is_read_as_null_pages_at_once() {
        // Nothing listens on port 9 here, so each page is refused at once.
        let reader = Reader::start("127.0.0.1:9".into(), PathBuf::from("/no/record"));
        let read = reader
            .told
            .recv_timeout(Duration::from_secs(30))
            .expect("a read");
        assert_eq!(read["asked"], "due");
        assert!(
            PAGES.iter().all(|(name, _)| read["modem"][*name].is_null()),
            "a page no modem answered held {read}"
        );
        assert_eq!(
            read.get("log"),
            Some(&Value::Null),
            "a log no modem answered wasn't written as null"
        );
    }
}
