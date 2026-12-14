//! Where a `HomeKit` accessory listens, asked of the accessory itself.
//!
//! An accessory picks a new port each time it starts (an ecobee moved from
//! one to another on a restart), and says it only over mDNS. Asking the
//! whole network on 224.0.0.251 needs port 5353 open to answers, which a
//! firewall may not leave; so the question goes to the accessory's own
//! address, from a port of net's, with the unicast-answer bit set, and the
//! accessory answers net directly (RFC 6762's section 5.5).

use std::io;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// The service every `HomeKit` accessory on IP advertises, by its labels.
const SERVICE: [&[u8]; 3] = [b"_hap", b"_tcp", b"local"];

/// What a caller needs of the advert. Verify, and every act after it,
/// dials the port alone; only pair reads the TXT's flags, so only pair
/// waits for a TXT sent apart from its SRV.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    Port,
    Flags,
}

/// What an accessory says of itself: its port, its pairing name, and
/// whether it's open to pairing now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advertised {
    pub port: u16,
    pub id: Option<String>,
    pub pairable: Pairable,
    pub model: Option<String>,
}

/// What an advert says of taking a pairing, by its TXT's `sf`: HAP's
/// status flags, a byte whose lowest bit says the accessory is paired
/// with nothing. Its other bits (no Wi-Fi set up, a fault found) say
/// nothing of pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pairable {
    /// Its flags say it's paired with nothing, so it takes a pairing.
    Open,
    /// Its flags say something holds it.
    Closed,
    /// Its TXT came without flags.
    Unsaid,
    /// Its flags aren't a byte written in decimal digits.
    Unread,
    /// No TXT came while net asked.
    Untold,
}

impl Pairable {
    /// What the TXT strings `txt`, if any came, say of taking a pairing.
    fn of(txt: Option<&[String]>) -> Self {
        let Some(txt) = txt else {
            return Pairable::Untold;
        };
        let Some(flags) = said(txt, "sf") else {
            return Pairable::Unsaid;
        };
        // HAP writes its byte of flags in decimal digits alone; Rust's
        // parse would take a leading plus as well, which no accessory sends.
        let digits = !flags.is_empty() && flags.bytes().all(|byte| byte.is_ascii_digit());
        match flags.parse::<u8>() {
            Ok(flags) if digits && flags & 1 == 1 => Pairable::Open,
            Ok(_) if digits => Pairable::Closed,
            _ => Pairable::Unread,
        }
    }
}

/// The value the TXT strings `txt` give `key`, the first where a key is
/// given twice; DNS-SD's keys are read whatever their case (RFC 6763's
/// section 6.4).
fn said(txt: &[String], key: &str) -> Option<String> {
    txt.iter().find_map(|pair| {
        let (named, value) = pair.split_once('=')?;
        named.eq_ignore_ascii_case(key).then(|| value.to_owned())
    })
}

/// The question for every `_hap._tcp` instance, asking a unicast answer.
fn question() -> Vec<u8> {
    asking(&SERVICE, 12)
}

/// The question of DNS's record `kind` for the name `labels`, asking a
/// unicast answer.
fn asking<L: AsRef<[u8]>>(labels: &[L], kind: u8) -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in labels {
        let label = label.as_ref();
        // `read_name` takes no label past DNS's 63 bytes, and ours are
        // far shorter.
        out.push(u8::try_from(label.len()).unwrap_or(63));
        out.extend(label);
    }
    out.push(0);
    // In class IN, with the top bit asking a unicast answer.
    out.extend([0, kind, 0x80, 1]);
    out
}

/// The labels of the name at `at` in `packet`, lowered, as DNS compares
/// names whatever their case, following compression; and where the record
/// after it starts. None where it runs off the packet, loops, or uses a
/// kind of label DNS never settled.
fn read_name(packet: &[u8], mut at: usize) -> Option<(Vec<Vec<u8>>, usize)> {
    let mut labels = Vec::new();
    let mut after = None;
    for _ in 0..64 {
        let length = *packet.get(at)?;
        match length & 0xc0 {
            0 if length == 0 => return Some((labels, after.unwrap_or(at + 1))),
            0 => {
                let label = packet.get(at + 1..at + 1 + usize::from(length))?;
                labels.push(label.to_ascii_lowercase());
                at += 1 + usize::from(length);
            }
            0xc0 => {
                after.get_or_insert(at + 2);
                at = usize::from(length & 0x3f) << 8 | usize::from(*packet.get(at + 1)?);
            }
            _ => return None,
        }
    }
    None
}

/// What an instance's answers have given so far.
#[derive(Debug, Default)]
struct Half {
    port: Option<u16>,
    txt: Option<Vec<String>>,
}

/// How many instances an ask keeps halves of, so a sender filling the
/// window with names can't grow it without end; an accessory is one or
/// a few.
const INSTANCES: usize = 16;

/// What the answers heard so far say, by instance. An accessory may put
/// its SRV and its TXT in datagrams of their own, so each fills in its
/// own instance's half, and a half once heard stays as it came. The
/// accessory is the instance whose SRV came first; another at the same
/// address, as a bridge with children has, lends it nothing.
#[derive(Debug, Default)]
struct Heard {
    instances: Vec<(Vec<Vec<u8>>, Half)>,
    first: Option<usize>,
}

impl Heard {
    /// Takes in what the answer `packet` says of `_hap._tcp` instances;
    /// one that won't read adds nothing.
    fn hear(&mut self, packet: &[u8]) {
        let Some(records) = records(packet) else {
            return;
        };
        for (owner, record) in records {
            let at = match self.instances.iter().position(|(named, _)| *named == owner) {
                Some(at) => at,
                None if self.instances.len() < INSTANCES => {
                    self.instances.push((owner, Half::default()));
                    self.instances.len() - 1
                }
                None => continue,
            };
            let half = &mut self.instances[at].1;
            match record {
                Record::Port(port) => {
                    if half.port.is_none() {
                        half.port = Some(port);
                    }
                    if self.first.is_none() {
                        self.first = Some(at);
                    }
                }
                Record::Txt(txt) => {
                    if half.txt.is_none() {
                        half.txt = Some(txt);
                    }
                }
            }
        }
    }

    /// The accessory's instance and its half, once its SRV is in.
    fn accessory(&self) -> Option<&(Vec<Vec<u8>>, Half)> {
        self.instances.get(self.first?)
    }

    /// Whether what's in is all the caller `needs`.
    fn enough(&self, needs: Needs) -> bool {
        self.accessory()
            .is_some_and(|(_, half)| needs == Needs::Port || half.txt.is_some())
    }

    /// The question the next round asks: once the accessory's SRV is in,
    /// its own TXT, which a responder answers though it left it out of
    /// the answer to every instance; before then, every instance.
    fn question(&self) -> Vec<u8> {
        match self.accessory() {
            Some((owner, _)) => asking(owner, 16),
            None => question(),
        }
    }

    /// The accessory as heard, once its port is.
    fn advertised(&self) -> Option<Advertised> {
        let (_, half) = self.accessory()?;
        let txt = half.txt.as_deref();
        let value = |key| txt.and_then(|txt| said(txt, key));
        Some(Advertised {
            port: half.port?,
            id: value("id"),
            pairable: Pairable::of(txt),
            model: value("md"),
        })
    }
}

/// What a record says of its instance: an SRV its port, a TXT its strings.
#[derive(Debug)]
enum Record {
    Port(u16),
    Txt(Vec<String>),
}

/// The SRV and TXT records the answer `packet` gives `_hap._tcp`
/// instances, each with its instance's name; none where it won't read.
fn records(packet: &[u8]) -> Option<Vec<(Vec<Vec<u8>>, Record)>> {
    let count = |at: usize| {
        Some(usize::from(u16::from_be_bytes([
            *packet.get(at)?,
            *packet.get(at + 1)?,
        ])))
    };
    let (questions, total) = (count(4)?, count(6)? + count(8)? + count(10)?);
    let mut at = 12;
    for _ in 0..questions {
        at = read_name(packet, at)?.1 + 4;
    }
    let mut out = Vec::new();
    for _ in 0..total {
        let (owner, next) = read_name(packet, at)?;
        let head = packet.get(next..next + 10)?;
        let kind = u16::from_be_bytes([head[0], head[1]]);
        let length = usize::from(u16::from_be_bytes([head[8], head[9]]));
        let data = packet.get(next + 10..next + 10 + length)?;
        let an_instance = owner.len() > SERVICE.len()
            && owner
                .iter()
                .rev()
                .zip(SERVICE.iter().rev())
                .all(|(label, service)| label.as_slice() == *service);
        if an_instance {
            match kind {
                33 if data.len() >= 6 => {
                    out.push((owner, Record::Port(u16::from_be_bytes([data[4], data[5]]))));
                }
                16 => out.push((owner, Record::Txt(strings(data)))),
                _ => {}
            }
        }
        at = next + 10 + length;
    }
    Some(out)
}

/// A TXT record's strings, each its length then its bytes.
fn strings(data: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(&length) = data.get(at) {
        let Some(text) = data.get(at + 1..at + 1 + usize::from(length)) else {
            break;
        };
        out.push(String::from_utf8_lossy(text).into_owned());
        at += 1 + usize::from(length);
    }
    out
}

/// How long each round listens before the question goes again, since a
/// datagram on Wi-Fi can be lost.
const AGAIN: Duration = Duration::from_millis(500);

/// How many rounds an ask makes, two seconds in all: an ecobee answers
/// in a few milliseconds, and one asleep on Wi-Fi in well under a second.
const ROUNDS: usize = 4;

/// What the accessory at `address` says of itself: at once where what's
/// in is all the caller `needs`, and otherwise what came by the last
/// round's end.
pub fn ask(address: IpAddr, needs: Needs) -> io::Result<Advertised> {
    let socket = UdpSocket::bind(SocketAddr::new(
        if address.is_ipv4() {
            IpAddr::from([0, 0, 0, 0])
        } else {
            IpAddr::from([0u16; 8])
        },
        0,
    ))?;
    let mut buffer = [0; 9000];
    gather(
        address,
        needs,
        |question| socket.send_to(question, (address, 5353)).map(|_| ()),
        |until| {
            // Each read waits only what's left of its round, so datagrams
            // arriving through it can't stretch the round.
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            socket.set_read_timeout(Some(left))?;
            match socket.recv_from(&mut buffer) {
                Ok((length, from)) => Ok(Some((buffer[..length].to_vec(), from.ip()))),
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    Ok(None)
                }
                Err(error) => Err(error),
            }
        },
    )
}

/// `ask`'s rounds over `send`, which puts a question to the accessory,
/// and `receive`, which gives the next datagram and its sender until the
/// instant it's given, or none once that has passed. Only what `address`
/// sends is heard.
fn gather(
    address: IpAddr,
    needs: Needs,
    mut send: impl FnMut(&[u8]) -> io::Result<()>,
    mut receive: impl FnMut(Instant) -> io::Result<Option<(Vec<u8>, IpAddr)>>,
) -> io::Result<Advertised> {
    let mut heard = Heard::default();
    for _ in 0..ROUNDS {
        send(&heard.question())?;
        let until = Instant::now() + AGAIN;
        while let Some((packet, from)) = receive(until)? {
            if from == address {
                heard.hear(&packet);
                if heard.enough(needs) {
                    return heard.advertised().ok_or_else(unsaid);
                }
            }
        }
    }
    heard.advertised().ok_or_else(unsaid)
}

fn unsaid() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        "it didn't say where it listens for HomeKit",
    )
}

#[cfg(test)]
#[path = "discover_tests.rs"]
mod tests;
