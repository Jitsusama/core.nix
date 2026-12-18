//! The kernel's counts of the shaper's queues and counters, read over
//! netlink in the shaper's own process rather than by starting `tc` or
//! `nft` for each. The shaper reads them several times a step, five steps
//! a second, and on 16 December the programs it started for them took
//! three quarters of the 8% of a core it spent. Each read answers in the
//! shape the program printed with `-j`, so what reads it (src/qdisc.rs,
//! src/held.rs, src/cost.rs, src/pin.rs, src/classes/agents.rs) reads it
//! as before, and a read that fails says so as the program would have.
//! The routes, rules and addresses it follows are read so too (`routes.rs`).
//! The control loop takes the queue values before printing, to read them
//! several ways from one sample. TCP send queues and the ruleset generation
//! need no JSON.

use std::ffi::CString;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Map, Value, json};

mod routes;
pub use routes::{V4, V6, addresses, defaults, in_table, rules};

/// A netlink message's header, `struct nlmsghdr`, in bytes.
const HEADER: usize = 16;

/// A queue's message before its attributes, `struct tcmsg`, in bytes.
const TCMSG: usize = 20;

/// A netfilter message before its attributes, `struct nfgenmsg`, in bytes.
const NFGENMSG: usize = 4;

/// The message types that end a dump or say it failed (`linux/netlink.h`).
const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;

/// A request for every entry there is: `NLM_F_REQUEST | NLM_F_DUMP`.
const ASK_ALL: u16 = 0x1 | 0x300;

/// The type bits of an attribute's type, its nested and byte-order flags
/// left out (`NLA_TYPE_MASK`).
const TYPE_BITS: u16 = 0x3fff;

/// Asks for the queues (`linux/rtnetlink.h`), and a queue's attributes.
const RTM_GETQDISC: u16 = 38;
const TCA_KIND: u16 = 1;
const TCA_STATS2: u16 = 7;

/// The parent a root queue names (`TC_H_ROOT`).
const ROOT: u32 = 0xffff_ffff;

/// A queue's statistics, nested in `TCA_STATS2` (`linux/gen_stats.h`).
const STATS_BASIC: u16 = 1;
const STATS_QUEUE: u16 = 3;
const STATS_APP: u16 = 4;
const STATS_PKT64: u16 = 8;

/// CAKE's tins, nested in its statistics, each nested by its number from
/// one (`linux/pkt_sched.h`).
const CAKE_STATS_TIN_STATS: u16 = 10;

/// Each of a tin's counts that something reads, by its attribute, under
/// the name `tc -s -j` prints it with (iproute2's `q_cake.c`).
const TIN_COUNTS: [(u16, &str); 10] = [
    (2, "sent_packets"),
    (3, "sent_bytes"),
    (4, "drops"),
    (6, "ack_drops"),
    (8, "ecn_mark"),
    (11, "backlog_bytes"),
    (18, "peak_delay_us"),
    (19, "avg_delay_us"),
    (21, "sparse_flows"),
    (22, "bulk_flows"),
];

/// Asks `nf_tables` for its objects (`linux/netfilter/nfnetlink.h` and
/// `nf_tables.h`): the subsystem, the message, the family and version.
const NFNL_SUBSYS_NFTABLES: u16 = 10;
const NFT_MSG_GETOBJ: u16 = 19;
const NFPROTO_INET: u8 = 1;
const NFNETLINK_V0: u8 = 0;

/// An object's attributes, and a counter's, whose numbers are big-endian.
const NFTA_OBJ_TABLE: u16 = 1;
const NFTA_OBJ_NAME: u16 = 2;
const NFTA_OBJ_TYPE: u16 = 3;
const NFTA_OBJ_DATA: u16 = 4;
const NFT_OBJECT_COUNTER: u32 = 1;
const NFTA_COUNTER_BYTES: u16 = 1;
const NFTA_COUNTER_PACKETS: u16 = 2;

/// Tells one dump's answers from any other's.
static SEQUENCE: AtomicU32 = AtomicU32::new(1);

/// `device`'s queues with their statistics, as `tc -s -j qdisc show dev`
/// prints them: each queue's kind, handle, parent or root, its bytes,
/// packets, drops, backlog and length, and a CAKE's tins. A device that
/// isn't there is said as tc says it, which src/main.rs reads as none.
pub fn qdiscs(device: &str) -> Result<String, String> {
    queues(device).map(|all| Value::Array(all).to_string())
}

/// The control loop uses several counts from each read. Keep the queues
/// together rather than printing them and parsing them for each count.
pub fn queues(device: &str) -> Result<Vec<Value>, String> {
    let index = index_of(device).ok_or_else(|| format!("Cannot find device \"{device}\""))?;
    let mut ask = [0; TCMSG];
    ask[4..8].copy_from_slice(&index.to_ne_bytes());
    let answers = dump(libc::NETLINK_ROUTE, RTM_GETQDISC, &ask)
        .map_err(|e| format!("reading {device}'s queues: {e}"))?;
    let queues: Vec<Value> = answers
        .iter()
        .filter_map(|body| queue(body))
        .filter(|(on, _)| *on == index)
        .map(|(_, queue)| queue)
        .collect();
    Ok(queues)
}

/// Every counter in the inet table `table`, as `nft -j list counters table
/// inet` prints them.
pub fn counters(table: &str) -> Result<String, String> {
    listed(table, None)
}

/// The counter `name` in the inet table `table`, as `nft -j list counter
/// inet` prints it, or why not where it isn't there.
pub fn counter(table: &str, name: &str) -> Result<String, String> {
    listed(table, Some(name))
}

fn listed(table: &str, name: Option<&str>) -> Result<String, String> {
    let mut ask = vec![NFPROTO_INET, NFNETLINK_V0, 0, 0];
    let mut called = table.as_bytes().to_vec();
    called.push(0);
    put(&mut ask, NFTA_OBJ_TABLE, &called);
    put(&mut ask, NFTA_OBJ_TYPE, &NFT_OBJECT_COUNTER.to_be_bytes());
    let kind = (NFNL_SUBSYS_NFTABLES << 8) | NFT_MSG_GETOBJ;
    let answers = dump(libc::NETLINK_NETFILTER, kind, &ask)
        .map_err(|e| format!("reading table inet {table}'s counters: {e}"))?;
    let found: Vec<Value> = answers
        .iter()
        .filter_map(|body| counted(body))
        .filter(|c| c["table"] == table && name.is_none_or(|name| c["name"] == name))
        .map(|c| json!({ "counter": c }))
        .collect();
    if let Some(name) = name
        && found.is_empty()
    {
        return Err(format!(
            "Error: No such file or directory: counter {name} in table inet {table}"
        ));
    }
    Ok(json!({ "nftables": found }).to_string())
}

/// The VPN's flows as `nft -j list set inet <table> vpn_ends` prints
/// them, without starting nft every five seconds just to read this set.
pub fn flows(table: &str) -> Option<String> {
    const NFT_MSG_GETSETELEM: u16 = 13;
    let mut ask = vec![NFPROTO_INET, NFNETLINK_V0, 0, 0];
    put(&mut ask, 1, CString::new(table).ok()?.as_bytes_with_nul());
    put(&mut ask, 2, b"vpn_ends\0");
    let kind = (NFNL_SUBSYS_NFTABLES << 8) | NFT_MSG_GETSETELEM;
    flows_in(&dump(libc::NETLINK_NETFILTER, kind, &ask).ok()?)
}

fn field(bytes: &[u8], wanted: u16) -> Option<&[u8]> {
    attributes(bytes)
        .into_iter()
        .find_map(|(kind, data)| (kind == wanted).then_some(data))
}

/// Each key in `vpn_ends` is an IPv4 address followed by two ports,
/// all in network order, each padded to a full word. A malformed reply
/// must never tell the pin that a live flow is gone.
fn flows_in(messages: &[Vec<u8>]) -> Option<String> {
    const ELEMENTS: u16 = 3;
    const KEY: u16 = 1;
    const DATA_VALUE: u16 = 1;
    let mut found = Vec::new();
    for body in messages {
        let elements = field(body.get(NFGENMSG..)?, ELEMENTS)?;
        for (_, element) in attributes(elements) {
            let key = field(field(element, KEY)?, DATA_VALUE)?;
            let key: &[u8; 12] = key.try_into().ok()?;
            let ip = std::net::Ipv4Addr::new(key[0], key[1], key[2], key[3]);
            let port = u16::from_be_bytes([key[4], key[5]]);
            let from = u16::from_be_bytes([key[8], key[9]]);
            found.push(json!({"concat": [ip, port, from]}));
        }
    }
    Some(json!({"nftables": [{"set": {"elem": found}}]}).to_string())
}

/// The ruleset's generation changes on each commit, even a reload that
/// puts back the same table with empty sets. Ask for the acknowledgement
/// too: unlike a dump the reply alone carries no end marker.
pub fn generation() -> Option<u32> {
    const NFT_MSG_GETGEN: u16 = 16;
    const REQUEST_ACK: u16 = 1 | 4;
    let kind = (NFNL_SUBSYS_NFTABLES << 8) | NFT_MSG_GETGEN;
    let replies = request(libc::NETLINK_NETFILTER, kind, REQUEST_ACK, &[0; NFGENMSG]).ok()?;
    generation_in(replies.first()?)
}

fn generation_in(body: &[u8]) -> Option<u32> {
    const NFTA_GEN_ID: u16 = 1;
    let bytes = field(body.get(NFGENMSG..)?, NFTA_GEN_ID)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

/// Linux's TCP-specific diagnostic dump walks the established socket
/// table once for both families. The newer family-specific request and
/// the two proc files each walk the same table twice.
pub fn established() -> io::Result<Vec<Vec<u8>>> {
    const TCPDIAG_GETSOCK: u16 = 18;
    // struct inet_diag_req (linux/inet_diag.h): all addresses and ports,
    // then idiag_states, one bit for TCP_ESTABLISHED.
    let mut ask = [0; 60];
    ask[52..56].copy_from_slice(&2_u32.to_ne_bytes());
    dump(libc::NETLINK_SOCK_DIAG, TCPDIAG_GETSOCK, &ask)
}

/// Adds an attribute of `kind` holding `payload` to `message`, padded to
/// the four bytes the next one starts on.
fn put(message: &mut Vec<u8>, kind: u16, payload: &[u8]) {
    let length = u16::try_from(4 + payload.len()).unwrap_or(u16::MAX);
    message.extend(length.to_ne_bytes());
    message.extend(kind.to_ne_bytes());
    message.extend(payload);
    message.resize(aligned(message.len()), 0);
}

/// `n` rounded up to the four bytes netlink aligns everything to.
const fn aligned(n: usize) -> usize {
    (n + 3) & !3
}

/// Each attribute in `bytes`, by its type, and its payload. One whose
/// length runs past what's there ends the list there.
fn attributes(mut bytes: &[u8]) -> Vec<(u16, &[u8])> {
    let mut all = Vec::new();
    while let (Some(length), Some(kind)) = (half_at(bytes, 0), half_at(bytes, 2)) {
        let length = usize::from(length);
        if length < 4 || length > bytes.len() {
            break;
        }
        all.push((kind & TYPE_BITS, &bytes[4..length]));
        bytes = &bytes[aligned(length).min(bytes.len())..];
    }
    all
}

fn half_at(bytes: &[u8], at: usize) -> Option<u16> {
    let half = bytes.get(at..at + 2)?;
    Some(u16::from_ne_bytes(half.try_into().ok()?))
}

fn word_at(bytes: &[u8], at: usize) -> Option<u32> {
    let word = bytes.get(at..at + 4)?;
    Some(u32::from_ne_bytes(word.try_into().ok()?))
}

fn long_at(bytes: &[u8], at: usize) -> Option<u64> {
    let long = bytes.get(at..at + 8)?;
    Some(u64::from_ne_bytes(long.try_into().ok()?))
}

/// A count the kernel gives in its own byte order, four bytes or eight.
fn count(payload: &[u8]) -> Option<u64> {
    match payload.len() {
        4 => word_at(payload, 0).map(u64::from),
        8 => long_at(payload, 0),
        _ => None,
    }
}

/// A count `nf_tables` gives, eight bytes, big-endian.
fn big_count(payload: &[u8]) -> Option<u64> {
    Some(u64::from_be_bytes(payload.try_into().ok()?))
}

/// A name the kernel gives, its NUL left off.
fn text(payload: &[u8]) -> String {
    let named = payload.split(|byte| *byte == 0).next().unwrap_or_default();
    String::from_utf8_lossy(named).into_owned()
}

/// A handle as tc prints it: `2:` for a queue, `1:2` for a class, in hex.
fn handle(h: u32) -> String {
    let (major, minor) = (h >> 16, h & 0xffff);
    match (major, minor) {
        (0, minor) => format!(":{minor:x}"),
        (major, 0) => format!("{major:x}:"),
        (major, minor) => format!("{major:x}:{minor:x}"),
    }
}

/// A queue as `tc -s -j qdisc show` prints it, from the body of the
/// kernel's message for it, with the index of the device it's on.
fn queue(body: &[u8]) -> Option<(u32, Value)> {
    let (on, own, parent) = (word_at(body, 4)?, word_at(body, 8)?, word_at(body, 12)?);
    let mut queue = Map::new();
    queue.insert("handle".into(), json!(handle(own)));
    if parent == ROOT {
        queue.insert("root".into(), json!(true));
    } else if parent != 0 {
        queue.insert("parent".into(), json!(handle(parent)));
    }
    let mut kind = String::new();
    let mut app = None;
    for (attribute, payload) in attributes(body.get(TCMSG..)?) {
        match attribute {
            TCA_KIND => kind = text(payload),
            TCA_STATS2 => app = statistics(payload, &mut queue),
            _ => {}
        }
    }
    // Only CAKE's own statistics are attributes; another queue's are a
    // struct of its own, which would read as nonsense.
    if let Some(app) = app.filter(|_| kind == "cake") {
        queue.insert("tins".into(), Value::Array(tins(app)));
    }
    queue.insert("kind".into(), json!(kind));
    Some((on, Value::Object(queue)))
}

/// Puts a queue's counts in `queue`, answering its kind's own statistics,
/// which only its kind says how to read.
fn statistics<'a>(nested: &'a [u8], queue: &mut Map<String, Value>) -> Option<&'a [u8]> {
    let mut app = None;
    for (attribute, payload) in attributes(nested) {
        match attribute {
            STATS_BASIC => {
                queue.insert("bytes".into(), json!(long_at(payload, 0)));
                queue.insert("packets".into(), json!(word_at(payload, 8)));
            }
            STATS_PKT64 => {
                queue.insert("packets".into(), json!(count(payload)));
            }
            STATS_QUEUE => {
                let fields = [("qlen", 0), ("backlog", 4), ("drops", 8), ("requeues", 12)];
                for (name, at) in fields {
                    queue.insert(name.into(), json!(word_at(payload, at)));
                }
                queue.insert("overlimits".into(), json!(word_at(payload, 16)));
            }
            STATS_APP => app = Some(payload),
            _ => {}
        }
    }
    app
}

/// CAKE's tins, in its order, each with the counts `TIN_COUNTS` names.
fn tins(app: &[u8]) -> Vec<Value> {
    attributes(app)
        .into_iter()
        .filter(|(attribute, _)| *attribute == CAKE_STATS_TIN_STATS)
        .flat_map(|(_, all)| attributes(all))
        .map(|(_, tin)| {
            let counts = attributes(tin)
                .into_iter()
                .filter_map(|(attribute, payload)| {
                    let (_, name) = TIN_COUNTS.iter().find(|(a, _)| *a == attribute)?;
                    Some(((*name).to_owned(), json!(count(payload)?)))
                });
            Value::Object(counts.collect())
        })
        .collect()
}

/// A counter as `nft -j` prints it, from the body of `nf_tables`' message
/// for an object, or none for an object that isn't a counter.
fn counted(body: &[u8]) -> Option<Value> {
    let mut counter = Map::new();
    counter.insert("family".into(), json!("inet"));
    let mut is_counter = false;
    for (attribute, payload) in attributes(body.get(NFGENMSG..)?) {
        match attribute {
            NFTA_OBJ_TABLE => {
                counter.insert("table".into(), json!(text(payload)));
            }
            NFTA_OBJ_NAME => {
                counter.insert("name".into(), json!(text(payload)));
            }
            NFTA_OBJ_TYPE => {
                is_counter = payload == NFT_OBJECT_COUNTER.to_be_bytes();
            }
            NFTA_OBJ_DATA => {
                for (inner, count) in attributes(payload) {
                    let name = match inner {
                        NFTA_COUNTER_BYTES => "bytes",
                        NFTA_COUNTER_PACKETS => "packets",
                        _ => continue,
                    };
                    counter.insert(name.into(), json!(big_count(count)));
                }
            }
            _ => {}
        }
    }
    is_counter.then_some(Value::Object(counter))
}

/// The index of the device called `name`, or none where there's none.
fn index_of(name: &str) -> Option<u32> {
    let name = CString::new(name).ok()?;
    // SAFETY: the name is NUL-terminated and lives through the call.
    let index = unsafe { libc::if_nametoindex(name.as_ptr()) };
    (index != 0).then_some(index)
}

/// How long the kernel may take to answer a dump before the read gives
/// up: it answers in microseconds, and a step must never wait on one.
const PATIENCE: libc::timeval = libc::timeval {
    tv_sec: 1,
    tv_usec: 0,
};

/// Asks the kernel over the netlink `protocol` for every entry of `kind`
/// that `ask` names, and answers the body of each message it sent back.
fn dump(protocol: libc::c_int, kind: u16, ask: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    request(protocol, kind, ASK_ALL, ask)
}

fn request(protocol: libc::c_int, kind: u16, flags: u16, ask: &[u8]) -> io::Result<Vec<Vec<u8>>> {
    // SAFETY: socket(2) with constant arguments; its result is checked
    // before it's owned. Closed on exec, since the shaper still starts
    // programs, which have no use for it.
    let raw = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_RAW | libc::SOCK_CLOEXEC,
            protocol,
        )
    };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `raw` is a socket just opened, owned by nothing else.
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    let length = libc::socklen_t::try_from(size_of::<libc::timeval>()).unwrap_or(0);
    let patience = PATIENCE;
    // SAFETY: the option's value is a timeval, of the length given.
    let timed = unsafe {
        libc::setsockopt(
            fd.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            (&raw const patience).cast(),
            length,
        )
    };
    if timed < 0 {
        return Err(io::Error::last_os_error());
    }
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let total = u32::try_from(HEADER + ask.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
    let mut message = Vec::with_capacity(HEADER + ask.len());
    message.extend(total.to_ne_bytes());
    message.extend(kind.to_ne_bytes());
    message.extend(flags.to_ne_bytes());
    message.extend(sequence.to_ne_bytes());
    message.extend(0_u32.to_ne_bytes());
    message.extend(ask);
    // SAFETY: the message is valid for its length. An unconnected netlink
    // socket sends to the kernel.
    let sent = unsafe { libc::send(fd.as_raw_fd(), message.as_ptr().cast(), message.len(), 0) };
    if sent < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut bodies = Vec::new();
    let mut buffer = vec![0_u8; 1 << 16];
    loop {
        // SAFETY: the buffer is valid for its length, and only what the
        // kernel says it wrote is read.
        let read =
            unsafe { libc::recv(fd.as_raw_fd(), buffer.as_mut_ptr().cast(), buffer.len(), 0) };
        let read = usize::try_from(read).map_err(|_| io::Error::last_os_error())?;
        if take(&buffer[..read], sequence, &mut bodies)? {
            return Ok(bodies);
        }
    }
}

/// Takes the messages of one read into `bodies`, answering whether the
/// dump ended with them, as it does with a message saying it's done or an
/// error with no error in it; an error with one is answered as that.
fn take(mut read: &[u8], sequence: u32, bodies: &mut Vec<Vec<u8>>) -> io::Result<bool> {
    while let (Some(length), Some(kind), Some(of)) =
        (word_at(read, 0), half_at(read, 4), word_at(read, 8))
    {
        let length = usize::try_from(length).map_err(|_| io::ErrorKind::InvalidData)?;
        if length < HEADER || length > read.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let body = &read[HEADER..length];
        if of == sequence {
            const DUMP_INTERRUPTED: u16 = 0x10;
            if half_at(read, 6).is_some_and(|flags| flags & DUMP_INTERRUPTED != 0) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            match kind {
                NLMSG_DONE | NLMSG_ERROR => {
                    let code = body
                        .get(0..4)
                        .and_then(|code| code.try_into().ok())
                        .map_or(0, i32::from_ne_bytes);
                    return if code == 0 {
                        Ok(true)
                    } else {
                        Err(io::Error::from_raw_os_error(code.saturating_neg()))
                    };
                }
                _ => bodies.push(body.to_vec()),
            }
        }
        read = &read[aligned(length).min(read.len())..];
    }
    Ok(false)
}

#[cfg(test)]
mod tests;
