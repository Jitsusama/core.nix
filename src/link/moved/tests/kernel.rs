//! The tests of what the kernel answers when asked which address
//! this machine would send from, and of what a watch says by it.
//! Kept apart from `../../moved.rs` so that file stays under eight
//! hundred lines.

use super::*;

/// What the kernel's asking returned, as an answer it may also
/// refuse to give.
struct Answer(io::Result<Option<IpAddr>>);

impl From<Option<IpAddr>> for Answer {
    fn from(answer: Option<IpAddr>) -> Self {
        Self(Ok(answer))
    }
}

/// What the kernel answers of a socket bound to `near` and sending
/// to `far`, or that it can't be asked.
fn kernel_says(near: IpAddr, far: IpAddr) -> io::Result<Option<IpAddr>> {
    Answer::from(sends_from(near, far)).0
}

/// A newer kind of address, of those kept for documents.
fn newer(last: u16) -> IpAddr {
    IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, last))
}

fn said_watched() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("this machine's own addresses are watched: "))
        .collect()
}

// The loopback is the one way every machine has, so it is the one
// the kernel can be shown answering by: nothing listens at the far
// port. That nothing is sent there is read from the calls, and shown
// by no test.
#[test]
fn the_kernel_says_the_loopback_is_sent_from_over_the_loopback() {
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    assert_eq!(
        kernel_says(IpAddr::V4(Ipv4Addr::UNSPECIFIED), loopback).expect("the kernel is asked"),
        Some(loopback)
    );
}

// No older address has a way to a newer one, on any machine: the one
// no way there that can be shown wherever this runs.
#[test]
fn the_kernel_says_no_way_from_an_older_address_to_a_newer_one() {
    let far = IpAddr::V6(Ipv6Addr::LOCALHOST);
    assert_eq!(
        kernel_says(IpAddr::V4(Ipv4Addr::UNSPECIFIED), far).expect("the kernel is asked"),
        None,
        "no way there is an answer, and no failure of the asking"
    );
}

// Every watch test moved the older address alone, so the newer
// half of a move was held by nothing.
#[tokio::test(start_paused = true)]
async fn a_newer_address_that_moves_is_said_and_counted() {
    let stood = Sends {
        v6: Some(newer(5)),
        ..at([192, 0, 2, 9])
    };
    let said = Arc::new(Mutex::new(stood));
    let (_watching, moves) = watched(&said);
    tokio::time::sleep(Duration::from_secs(2)).await;
    said.lock().expect("what it sends from").v6 = Some(newer(7));
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        said_moved(),
        [
            "this machine's own addresses moved: it sends from 192.0.2.9 and 2001:db8::7 now, \
             where it sent from 192.0.2.9 and 2001:db8::5"
        ]
    );
    assert_eq!(*moves.borrow(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_watch_dropped_before_it_looks_says_nothing_is_watched() {
    let said = Arc::new(Mutex::new(at([192, 0, 2, 9])));
    drop(watched(&said));
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert!(
        said_watched().is_empty(),
        "a watch that never looked says none: {:?}",
        said_watched()
    );
}

#[test]
fn what_a_machine_sends_from_is_said_by_each_kind_it_has() {
    let v6 = IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 5));
    let both = Sends {
        v6: Some(v6),
        ..at([192, 0, 2, 5])
    };
    let newer = Sends {
        v4: None,
        v6: Some(v6),
    };
    assert_eq!(
        [both, at([192, 0, 2, 5]), newer, Sends::default()].map(|sends| sends.to_string()),
        [
            "192.0.2.5 and 2001:db8::5",
            "192.0.2.5",
            "2001:db8::5",
            "no address"
        ]
    );
}

/// What a machine that last sent from `last` is taken to send from
/// once `asked` has answered for each kind. Nothing here can yet
/// say a kernel that can't be asked, so this stands in for how such
/// an asking is read: whatever fails is no address.
fn taken(last: Sends, asked: impl Fn(IpAddr, IpAddr) -> io::Result<Option<IpAddr>>) -> Sends {
    let _ = last;
    let kind = |near, far| asked(near, far).ok().flatten();
    Sends {
        v4: kind(IpAddr::V4(Ipv4Addr::UNSPECIFIED), FAR_V4),
        v6: kind(IpAddr::V6(Ipv6Addr::UNSPECIFIED), FAR_V6),
    }
}

// A socket can't be bound to an address the machine doesn't hold, so
// the kernel is never asked: the one failure of the asking that can
// be shown wherever this runs. It read as no way there.
#[test]
fn a_kernel_that_cant_be_asked_is_told_apart_from_no_way_there() {
    let lacked = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 7));
    let asked = kernel_says(lacked, IpAddr::V4(Ipv4Addr::LOCALHOST));
    assert!(asked.is_err(), "it can't be asked, and says so: {asked:?}");
}

// A machine out of files can't ask its kernel. That read as no
// address, so it was said as a move, and counted as one once the
// files were back, though no address had moved.
#[test]
fn a_kernel_that_cant_be_asked_keeps_what_it_last_said_of_that_kind() {
    let last = Sends {
        v6: Some(newer(5)),
        ..at([192, 0, 2, 9])
    };
    let out_of_files = |near: IpAddr, _: IpAddr| -> io::Result<Option<IpAddr>> {
        if near.is_ipv4() {
            Err(io::Error::other("no file is to be had"))
        } else {
            Ok(None)
        }
    };
    assert_eq!(
        taken(last, out_of_files),
        at([192, 0, 2, 9]),
        "the kind that can't be asked stands, and the one that has no way now has none"
    );
}

// A watch that saw nothing looked the same as a machine that never
// moved: neither said a word.
#[tokio::test(start_paused = true)]
async fn a_watch_says_once_where_the_machine_stands_as_it_starts() {
    let said = Arc::new(Mutex::new(at([192, 0, 2, 9])));
    let (_watching, _moves) = watched(&said);
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(
        said_watched(),
        ["this machine's own addresses are watched: it sends from 192.0.2.9"]
    );
}
