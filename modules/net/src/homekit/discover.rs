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
/// whether it's open to pairing now (`sf=1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advertised {
    pub port: u16,
    pub id: Option<String>,
    pub pairable: Option<bool>,
    pub model: Option<String>,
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

/// What the answer `packet` says of a `_hap._tcp` instance, if it says its
/// port; its TXT, when there, says the rest.
pub fn read(packet: &[u8]) -> Option<Advertised> {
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
    let mut txt: Vec<String> = Vec::new();
    for _ in 0..records {
        let (owner, next) = read_name(packet, at)?;
        let head = packet.get(next..next + 10)?;
        let kind = u16::from_be_bytes([head[0], head[1]]);
        let length = usize::from(u16::from_be_bytes([head[8], head[9]]));
        let data = packet.get(next + 10..next + 10 + length)?;
        if owner.ends_with(SERVICE) && owner != SERVICE {
            match kind {
                33 if data.len() >= 6 => port = Some(u16::from_be_bytes([data[4], data[5]])),
                16 => txt = strings(data),
                _ => {}
            }
        }
        at = next + 10 + length;
    }
    let said = |key: &str| {
        txt.iter()
            .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('=').map(str::to_owned))
    };
    Some(Advertised {
        port: port?,
        id: said("id"),
        pairable: said("sf").map(|sf| sf == "1"),
        model: said("md"),
    })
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

/// What the accessory at `address` says of itself.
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
    while Instant::now() < until {
        socket.send_to(&question(), (address, 5353))?;
        let asked = Instant::now();
        while asked.elapsed() < AGAIN {
            match socket.recv_from(&mut buffer) {
                Ok((length, from)) if from.ip() == address => {
                    if let Some(advertised) = read(&buffer[..length]) {
                        return Ok(advertised);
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
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "it didn't say where it listens for HomeKit",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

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
                pairable: Some(true),
                model: Some("ECB501".to_owned()),
            }),
            "the SRV's port and the TXT's id, sf and md"
        );
    }

    #[test]
    fn only_an_accessory_saying_sf_1_is_open_to_pairing() {
        let pairable =
            |txt: Option<&[&str]>| read(&answered(txt)).map(|advertised| advertised.pairable);
        assert_eq!(
            pairable(Some(&["id=02:00:00:00:A0:01", "sf=0"])),
            Some(Some(false)),
            "sf=0 is paired already"
        );
        assert_eq!(pairable(None), Some(None), "no TXT says nothing of it");
        assert_eq!(
            read(&answered(None)).map(|advertised| advertised.port),
            Some(37995),
            "the SRV alone still says where it listens"
        );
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
