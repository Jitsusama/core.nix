//! How typing's cases forge a row of the socket table: a listener
//! whose name's tail reads as a row of its own, walked to a name the
//! kernel lists ahead of the listeners it is to be mistaken for.

use std::os::unix::net::UnixListener;

/// A listener bound at the abstract name `name`.
pub(super) fn listening_at(name: &[u8]) -> std::io::Result<UnixListener> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::SocketAddr;
    SocketAddr::from_abstract_name(name).and_then(|at| UnixListener::bind_addr(&at))
}

/// What one name tried for a forged row met in the socket table.
#[derive(Debug, PartialEq, Eq)]
enum Met {
    /// A squatter's own row isn't listed, which is the table's doing
    /// whatever it shows of the forged row.
    Unsquatted,
    /// Every squatter's row is listed, and none reads as the forged one.
    Unforged,
    /// Every forged row comes behind the first squatter's.
    Behind,
    /// Every forged row comes ahead of every squatter's.
    Ahead,
    /// One forged row comes ahead of every squatter's, and another
    /// behind the first of them.
    Both,
}

/// What `table` shows of the row `fake` and of the rows of the
/// listeners at `names`. The squatters' rows are looked for first: a
/// table showing neither was laid to the forging, when the squatter's
/// plain row, bound by the same call, was missing too (a council,
/// 2026-12-13).
fn met(table: &[u8], fake: &str, names: &[Vec<u8>]) -> Met {
    let rows: Vec<&[u8]> = table.split(|byte| *byte == b'\n').collect();
    let mut first = usize::MAX;
    for name in names {
        let own = [b" @".as_slice(), name.as_slice()].concat();
        let Some(at) = rows
            .iter()
            .position(|row| *row != fake.as_bytes() && row.ends_with(&own))
        else {
            return Met::Unsquatted;
        };
        first = first.min(at);
    }
    let forged = |row: &&[u8]| *row == fake.as_bytes();
    match (rows.iter().position(forged), rows.iter().rposition(forged)) {
        (Some(lead), Some(last)) if lead < first && last > first => Met::Both,
        (Some(lead), _) if lead < first => Met::Ahead,
        (Some(_), _) => Met::Behind,
        (None, _) => Met::Unforged,
    }
}

/// What the names tried for a forged row met, so a setup that can't
/// forge a row at all says so, where each kind of miss ended in the one
/// sentence and was taken for chance (a council, 2026-12-13).
#[derive(Default)]
struct Tried {
    names: u32,
    unbound: u32,
    /// Why the first name that couldn't be bound couldn't.
    unbound_for: Option<std::io::Error>,
    /// Why the table couldn't be read, which no other name mends.
    unread_for: Option<std::io::Error>,
    unforged: u32,
    unsquatted: u32,
    behind: u32,
}

impl Tried {
    /// The sentence a walk that found no name ahead fails with. It
    /// names the kernel, which is what settles a table ordered another
    /// way, and says the daemon was never asked: only this file reads
    /// the table here, so the fault is the case's own setup.
    fn said(&self) -> String {
        let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .unwrap_or_else(|why| format!("unread ({why})"));
        let kernel = kernel.trim();
        let why = |held: Option<&std::io::Error>| {
            held.map_or_else(|| "no error".to_owned(), ToString::to_string)
        };
        format!(
            "no forged row came ahead of the squatters' among {} names, on kernel {}, and the \
             daemon was never asked: {} couldn't be bound (the first for {}), {} found a \
             squatter's row missing from the table, {} found those and no row reading as the \
             forged one, {} wrote theirs behind a squatter's, and the table's reading ended \
             the walk with {}",
            self.names,
            kernel,
            self.unbound,
            why(self.unbound_for.as_ref()),
            self.unsquatted,
            self.unforged,
            self.behind,
            why(self.unread_for.as_ref()),
        )
    }
}

/// The most names a walk tries. Every bucket is reached within 513
/// names, so sixteen times that leaves a table ordered another way
/// thousands of draws, and ends a setup that can't work in a moment,
/// where 65536 whole readings of a desk's table took a minute to say
/// so (a council, 2026-12-13).
const MOST_NAMES: u16 = 8192;
/// How many names are tried with no row behind and none ahead before
/// the walk ends: a miss that isn't of a row's place is no name's to
/// mend, and a reading torn by another case's sockets is one name's,
/// never hundreds in a row.
const MOST_BLIND: u16 = 512;

/// The name tried `nth` for a row reading as `fake`.
fn forging(nth: u16, fake: &str) -> Vec<u8> {
    [
        b"f".as_slice(),
        nth.to_be_bytes().as_slice(),
        b"\n".as_slice(),
        fake.as_bytes(),
    ]
    .concat()
}

/// A listener at a name whose tail writes `fake` as a row of its own in
/// /proc/net/unix, ahead of the row of each listener at `names`.
///
/// Where a name's row comes in the table is the kernel's to choose, by
/// the name: bucket by bucket, the newest first within one, a name's
/// bucket being the two bytes of its address's 16-bit checksum, one
/// exclusive-ored with the other (worked by hand and held against a 7.3
/// kernel's table, where 300 names came in just that order,
/// 2026-12-13). Names that differ in a decimal count reach only a band
/// of buckets, so with 256 of them none was ahead once (2026-12-13),
/// which failed the case by chance beside a change to another crate,
/// and 4096 only made that rarer. Two raw bytes side by side walk the
/// checksum through every value, so within some hundreds of names one
/// lands in the first bucket, ahead of whatever is there, whatever the
/// squatter's name. Were the table ordered another way, 8192 names
/// are tried before the case fails, saying what they met.
///
/// With the listener ahead comes one whose row is behind the first
/// squatter's: kept, the table reads forged, squatter, forged, so a
/// reader that took the last row for a name meets a forged one as a
/// reader that takes the first does (a council, 2026-12-13). The walk
/// goes on until it holds both. Only where 512 names wrote none behind
/// does the one ahead come alone, which is a lone squatter in the last
/// bucket, about one run in 256.
pub(super) fn forged_ahead(names: &[Vec<u8>], fake: &str) -> Vec<UnixListener> {
    let mut tried = Tried::default();
    let (mut ahead, mut behind) = (None, None);
    for nth in 0..MOST_NAMES {
        if tried.unread_for.is_some() || (nth >= MOST_BLIND && tried.behind == 0) {
            break;
        }
        tried.names += 1;
        let forging = match listening_at(&forging(nth, fake)) {
            Ok(forging) => forging,
            Err(why) => {
                tried.unbound += 1;
                tried.unbound_for.get_or_insert(why);
                continue;
            }
        };
        let table = match std::fs::read("/proc/net/unix") {
            Ok(table) => table,
            Err(why) => {
                tried.unread_for = Some(why);
                continue;
            }
        };
        match met(&table, fake, names) {
            Met::Both => {
                return [Some(forging), ahead, behind]
                    .into_iter()
                    .flatten()
                    .collect();
            }
            Met::Ahead => {
                ahead.get_or_insert(forging);
            }
            Met::Behind => {
                tried.behind += 1;
                behind.get_or_insert(forging);
            }
            Met::Unsquatted => tried.unsquatted += 1,
            Met::Unforged => tried.unforged += 1,
        }
    }
    ahead.map_or_else(|| panic!("{}", tried.said()), |ahead| vec![ahead])
}

/// Which bucket the kernel files the abstract name `name` under, up to
/// an order of the buckets that is the kernel's own: the two bytes of
/// its address's checksum, one exclusive-ored with the other, as
/// `forged_ahead` says. The address is the family, a zero byte and the
/// name, summed as the kernel sums it, in words of two bytes with the
/// carry folded back in.
fn bucket(name: &[u8]) -> u8 {
    let address = [[1, 0, 0].as_slice(), name].concat();
    let mut sum: u32 = address
        .chunks(2)
        .map(|word| u32::from(word[0]) | (u32::from(word.get(1).copied().unwrap_or(0)) << 8))
        .sum();
    while sum > 0xffff {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    let [low, high, ..] = sum.to_le_bytes();
    low ^ high
}

#[test]
fn a_table_listing_neither_row_is_laid_to_the_table_not_the_forging() {
    let fake = "0: 2 0 10000 1 01 7 @squat";
    let names = [b"squat".to_vec(), b"other".to_vec()];
    let squat = "1: 2 0 10000 1 01 8 @squat";
    let other = "2: 2 0 10000 1 01 9 @other";
    for (table, meets, laid) in [
        (String::new(), Met::Unsquatted, "an empty table"),
        (
            format!("{fake}\n{squat}\n"),
            Met::Unsquatted,
            "a table short of one squatter's row",
        ),
        (
            format!("{squat}\n{other}\n"),
            Met::Unforged,
            "a table with no forged row",
        ),
        (
            format!("{fake}\n{squat}\n{other}\n"),
            Met::Ahead,
            "a forged row ahead of both",
        ),
        (
            format!("{squat}\n{fake}\n{other}\n"),
            Met::Behind,
            "a forged row behind one squatter's and ahead of the other's",
        ),
        (
            format!("{fake}\n{fake}\n{squat}\n{other}\n"),
            Met::Ahead,
            "two forged rows ahead of both",
        ),
        (
            format!("{squat}\n{fake}\n{other}\n{fake}\n"),
            Met::Behind,
            "two forged rows behind the first squatter's",
        ),
        (
            format!("{fake}\n{squat}\n{fake}\n{other}\n"),
            Met::Both,
            "a forged row ahead of both, and another behind the first",
        ),
    ] {
        assert_eq!(
            met(table.as_bytes(), fake, &names),
            meets,
            "what {laid} is taken to show"
        );
    }
}

#[test]
fn the_names_tried_reach_every_bucket_before_a_walk_gives_up() {
    let reached: std::collections::BTreeSet<u8> = (0..=MOST_BLIND)
        .map(|nth| bucket(&forging(nth, "0: 2 0 10000 1 01 7 @squat")))
        .collect();
    assert_eq!(
        reached.len(),
        256,
        "the first 513 names tried reach only these buckets, so a squatter in another \
         is never passed: {reached:?}"
    );
}

#[test]
fn a_forged_row_comes_ahead_of_a_listener_in_every_bucket() {
    // A squatter named by its pid falls in the lowest bucket about one
    // run in 256, so a walk that reached only a band of buckets stayed
    // green nearly every run (a council, 2026-12-13). Here a listener
    // stands in each of the 256, the lowest among them, and the forged
    // row has to come ahead of them all. A zero byte is written to the
    // table as an at sign and a line break breaks a row in two, so a
    // name holding either is never found whole and is passed over.
    let tail = format!("-decoy-{}", std::process::id());
    let mut held = std::collections::BTreeMap::new();
    for walked in (0x0101_u16..=u16::MAX).map(u16::to_be_bytes) {
        if held.len() == 256 {
            break;
        }
        if walked.contains(&0) || walked.contains(&b'\n') {
            continue;
        }
        let name = [b"d".as_slice(), &walked, tail.as_bytes()].concat();
        held.entry(bucket(&name)).or_insert(name);
    }
    let names: Vec<Vec<u8>> = held.into_values().collect();
    assert_eq!(
        names.len(),
        256,
        "the decoys' names reach only so many buckets, so one may stand empty"
    );
    let _decoys: Vec<UnixListener> = names
        .iter()
        .map(|name| listening_at(name).expect("a decoy binds its name"))
        .collect();
    let fake = format!("0: 2 0 10000 1 01 1 @forged{tail}");
    let _forging = forged_ahead(&names, &fake);
}
