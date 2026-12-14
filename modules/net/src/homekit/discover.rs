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

/// The service every `HomeKit` accessory on IP advertises.
const SERVICE: &str = "_hap._tcp.local";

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
/// status flags, a number whose lowest bit says the accessory is paired
/// with nothing. Its other bits (no Wi-Fi set up, a fault found) say
/// nothing of pairing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pairable {
    /// Its flags say it's paired with nothing, so it takes a pairing.
    Open,
    /// Its flags say something holds it.
    Closed,
    /// Its TXT came without flags, or with flags that aren't a number.
    Unsaid,
    /// No TXT came within the ask's time.
    Untold,
}

impl Pairable {
    /// What the TXT strings `txt`, if any came, say of taking a pairing.
    fn of(txt: Option<&[String]>) -> Self {
        let Some(txt) = txt else {
            return Pairable::Untold;
        };
        match said(txt, "sf").and_then(|flags| flags.parse::<u8>().ok()) {
            Some(flags) if flags & 1 == 1 => Pairable::Open,
            Some(_) => Pairable::Closed,
            None => Pairable::Unsaid,
        }
    }
}

/// The value the TXT strings `txt` give `key`; DNS-SD's keys are read
/// whatever their case (RFC 6763's section 6.4).
fn said(txt: &[String], key: &str) -> Option<String> {
    txt.iter().find_map(|pair| {
        let (named, value) = pair.split_once('=')?;
        named.eq_ignore_ascii_case(key).then(|| value.to_owned())
    })
}

/// The question for every `_hap._tcp` instance, asking a unicast answer.
pub fn question() -> Vec<u8> {
    let mut out = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    out.extend(name(SERVICE));
    // PTR, in class IN with the top bit asking a unicast answer.
    out.extend([0, 12, 0x80, 1]);
    out
}

fn name(dotted: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for label in dotted.split('.') {
        // A label of ours is far shorter than 63 bytes.
        out.push(u8::try_from(label.len()).unwrap_or(63));
        out.extend(label.as_bytes());
    }
    out.push(0);
    out
}

/// The name at `at` in `packet`, following compression, and where the
/// record after it starts; none where it runs off the packet or loops.
fn read_name(packet: &[u8], mut at: usize) -> Option<(String, usize)> {
    let mut labels = Vec::new();
    let mut after = None;
    for _ in 0..64 {
        let length = *packet.get(at)?;
        if length == 0 {
            return Some((labels.join("."), after.unwrap_or(at + 1)));
        }
        if length & 0xc0 == 0xc0 {
            after.get_or_insert(at + 2);
            at = usize::from(length & 0x3f) << 8 | usize::from(*packet.get(at + 1)?);
            continue;
        }
        let label = packet.get(at + 1..at + 1 + usize::from(length))?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        at += 1 + usize::from(length);
    }
    None
}

/// What the answers heard so far say of an instance: an accessory may put
/// its SRV and its TXT in datagrams of their own, so each fills in what
/// it carries.
#[derive(Debug, Default)]
struct Heard {
    port: Option<u16>,
    txt: Option<Vec<String>>,
}

impl Heard {
    /// Takes in what the answer `packet` says of a `_hap._tcp` instance;
    /// one that won't read adds nothing.
    fn hear(&mut self, packet: &[u8]) {
        if let Some((port, txt)) = instance(packet) {
            self.port = port.or(self.port);
            self.txt = txt.or(self.txt.take());
        }
    }

    /// Whether both the port and the TXT are in.
    fn whole(&self) -> bool {
        self.port.is_some() && self.txt.is_some()
    }

    /// The instance as heard, once its port is.
    fn advertised(&self) -> Option<Advertised> {
        let txt = self.txt.as_deref();
        let value = |key| txt.and_then(|txt| said(txt, key));
        Some(Advertised {
            port: self.port?,
            id: value("id"),
            pairable: Pairable::of(txt),
            model: value("md"),
        })
    }
}

/// The SRV's port and the TXT's strings the answer `packet` gives a
/// `_hap._tcp` instance, each where it gives one; none where it won't
/// read.
fn instance(packet: &[u8]) -> Option<(Option<u16>, Option<Vec<String>>)> {
    let count = |at: usize| {
        Some(usize::from(u16::from_be_bytes([
            *packet.get(at)?,
            *packet.get(at + 1)?,
        ])))
    };
    let (questions, records) = (count(4)?, count(6)? + count(8)? + count(10)?);
    let mut at = 12;
    for _ in 0..questions {
        at = read_name(packet, at)?.1 + 4;
    }
    let mut port = None;
    let mut txt = None;
    for _ in 0..records {
        let (owner, next) = read_name(packet, at)?;
        let head = packet.get(next..next + 10)?;
        let kind = u16::from_be_bytes([head[0], head[1]]);
        let length = usize::from(u16::from_be_bytes([head[8], head[9]]));
        let data = packet.get(next + 10..next + 10 + length)?;
        if owner.ends_with(SERVICE) && owner != SERVICE {
            match kind {
                33 if data.len() >= 6 => port = Some(u16::from_be_bytes([data[4], data[5]])),
                16 => txt = Some(strings(data)),
                _ => {}
            }
        }
        at = next + 10 + length;
    }
    Some((port, txt))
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

/// How long the accessory has to answer: an ecobee answers in a few
/// milliseconds, and one asleep on Wi-Fi in well under a second.
const ANSWERED: Duration = Duration::from_secs(2);

/// How often the question goes again while unanswered, since a datagram
/// on Wi-Fi can be lost.
const AGAIN: Duration = Duration::from_millis(500);

/// What the accessory at `address` says of itself: at once where an
/// answer carries both its port and its TXT, and otherwise what came by
/// the end of `ANSWERED`, so a TXT sent apart from the SRV is waited for
/// rather than missed.
pub fn ask(address: IpAddr) -> io::Result<Advertised> {
    let socket = UdpSocket::bind(SocketAddr::new(
        if address.is_ipv4() {
            IpAddr::from([0, 0, 0, 0])
        } else {
            IpAddr::from([0u16; 8])
        },
        0,
    ))?;
    socket.set_read_timeout(Some(AGAIN))?;
    let until = Instant::now() + ANSWERED;
    let mut buffer = [0; 9000];
    let mut heard = Heard::default();
    while Instant::now() < until {
        socket.send_to(&question(), (address, 5353))?;
        let asked = Instant::now();
        while asked.elapsed() < AGAIN {
            match socket.recv_from(&mut buffer) {
                Ok((length, from)) if from.ip() == address => {
                    heard.hear(&buffer[..length]);
                    if heard.whole() {
                        return heard.advertised().ok_or_else(unsaid);
                    }
                }
                Ok(_) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(error) => return Err(error),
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
mod tests {
    use super::*;

    /// What the answer `packet` alone says of a `_hap._tcp` instance, if
    /// it says its port; its TXT, when there, says the rest.
    fn read(packet: &[u8]) -> Option<Advertised> {
        let mut heard = Heard::default();
        heard.hear(packet);
        heard.advertised()
    }

    /// An answer as an ecobee gave one, its PTR, SRV and TXT, the SRV's
    /// target compressed as a pointer.
    fn ecobees() -> Vec<u8> {
        answered(Some(&["c#=5", "id=02:00:00:00:A0:01", "md=ECB501", "sf=1"]))
    }

    /// An ecobee's answer with `txt` as its TXT record's strings, or with
    /// no TXT record at all.
    fn answered(txt: Option<&[&str]>) -> Vec<u8> {
        let records = if txt.is_some() { 3 } else { 2 };
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, records, 0, 0, 0, 0];
        let service_at = packet.len();
        packet.extend(name(SERVICE));
        packet.extend([0, 12, 0, 1, 0, 0, 0x11, 0x94]);
        let mut instance = vec![11];
        instance.extend(b"Living Room");
        instance.extend([0xc0, u8::try_from(service_at).expect("fits")]);
        let instance_at = packet.len() + 2;
        packet.extend(u16::try_from(instance.len()).expect("fits").to_be_bytes());
        packet.extend(&instance);
        let pointer = [0xc0, u8::try_from(instance_at).expect("fits")];
        packet.extend(pointer);
        packet.extend([0, 33, 0x80, 1, 0, 0, 0, 120]);
        let srv = [&[0, 0, 0, 0, 0x94, 0x6b][..], &name("ecobee-hall.local")].concat();
        packet.extend(u16::try_from(srv.len()).expect("fits").to_be_bytes());
        packet.extend(srv);
        let Some(txt) = txt else {
            return packet;
        };
        packet.extend(pointer);
        packet.extend([0, 16, 0x80, 1, 0, 0, 0x11, 0x94]);
        let txt: Vec<u8> = txt
            .iter()
            .flat_map(|pair| {
                let mut out = vec![u8::try_from(pair.len()).expect("fits")];
                out.extend(pair.as_bytes());
                out
            })
            .collect();
        packet.extend(u16::try_from(txt.len()).expect("fits").to_be_bytes());
        packet.extend(txt);
        packet
    }

    #[test]
    fn the_question_asks_every_hap_instance_for_a_unicast_answer() {
        let question = question();
        assert_eq!(&question[4..6], [0, 1], "one question");
        assert_eq!(
            &question[question.len() - 4..],
            [0, 12, 0x80, 1],
            "PTR, IN, unicast"
        );
        assert_eq!(
            read_name(&question, 12).map(|(name, _)| name),
            Some(SERVICE.to_owned())
        );
    }

    #[test]
    fn an_ecobees_answer_says_its_port_name_and_pairability() {
        assert_eq!(
            read(&ecobees()),
            Some(Advertised {
                port: 37995,
                id: Some("02:00:00:00:A0:01".to_owned()),
                pairable: Pairable::Open,
                model: Some("ECB501".to_owned()),
            }),
            "the SRV's port and the TXT's id, sf and md"
        );
    }

    #[test]
    fn only_an_accessory_whose_flags_say_it_s_paired_with_nothing_is_open_to_pairing() {
        let pairable =
            |txt: Option<&[&str]>| read(&answered(txt)).map(|advertised| advertised.pairable);
        let rows: [(&[&str], Pairable); 10] = [
            (&["sf=1"], Pairable::Open),
            // A fault found, or no Wi-Fi set up, says nothing of pairing.
            (&["sf=5"], Pairable::Open),
            (&["sf=3"], Pairable::Open),
            (&["SF=1"], Pairable::Open),
            (&["sf=0"], Pairable::Closed),
            (&["sf=4"], Pairable::Closed),
            (&["id=02:00:00:00:A0:01"], Pairable::Unsaid),
            (&["sf="], Pairable::Unsaid),
            (&["sf=0x1"], Pairable::Unsaid),
            (&["sf=-1"], Pairable::Unsaid),
        ];
        for (txt, reads) in rows {
            assert_eq!(pairable(Some(txt)), Some(reads), "{txt:?} misread");
        }
        assert_eq!(
            pairable(None),
            Some(Pairable::Untold),
            "no TXT is said apart from a TXT without flags"
        );
        assert_eq!(
            read(&answered(None)).map(|advertised| advertised.port),
            Some(37995),
            "the SRV alone still says where it listens"
        );
    }

    /// A TXT record alone, for the ecobee's instance, in a datagram of its
    /// own.
    fn txt_alone(txt: &[&str]) -> Vec<u8> {
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        packet.extend(name("Living Room._hap._tcp.local"));
        packet.extend([0, 16, 0x80, 1, 0, 0, 0x11, 0x94]);
        let strings: Vec<u8> = txt
            .iter()
            .flat_map(|pair| {
                [
                    &[u8::try_from(pair.len()).expect("fits")][..],
                    pair.as_bytes(),
                ]
                .concat()
            })
            .collect();
        packet.extend(u16::try_from(strings.len()).expect("fits").to_be_bytes());
        packet.extend(strings);
        packet
    }

    #[test]
    fn an_srv_and_a_txt_sent_apart_are_heard_as_one_advert_in_either_order() {
        let txt = ["id=02:00:00:00:A0:01", "md=ECB501", "sf=1"];
        assert_eq!(read(&txt_alone(&txt)), None, "a TXT alone says no port");
        for order in [
            [answered(None), txt_alone(&txt)],
            [txt_alone(&txt), answered(None)],
        ] {
            let mut heard = Heard::default();
            heard.hear(&order[0]);
            assert!(!heard.whole(), "half an advert was taken for all of it");
            heard.hear(&order[1]);
            assert!(heard.whole(), "the second half didn't complete the advert");
            assert_eq!(
                heard.advertised(),
                read(&ecobees()),
                "the two halves don't say what the whole advert says"
            );
        }
    }

    #[test]
    fn an_answer_cut_short_says_nothing() {
        let packet = ecobees();
        for cut in [5, 20, packet.len() - 3] {
            assert_eq!(read(&packet[..cut]), None, "cut at {cut}");
        }
    }

    #[test]
    fn a_name_pointing_at_itself_is_refused() {
        let packet = [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0xc0, 12];
        assert_eq!(read_name(&packet, 12), None, "a loop isn't a name");
    }
}
