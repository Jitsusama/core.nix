//! The tests of what the kernel answers when asked which address
//! this machine would send from, and of what a watch says by it.
//! Kept apart from `../../moved.rs` so that file stays under eight
//! hundred lines.

use super::*;

/// What the kernel answers of a socket bound to `near` and sending
/// to `far`, or that it can't be asked.
fn kernel_says(near: IpAddr, far: IpAddr) -> io::Result<Option<IpAddr>> {
    sends_from(near, far)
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
async fn a_watch_dropped_before_it_looks_says_no_line() {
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
/// once `asked` has answered for each kind.
fn taken(last: Sends, asked: impl Fn(IpAddr, IpAddr) -> io::Result<Option<IpAddr>>) -> Sends {
    Sends::by(last, asked)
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

/// A watch of a machine that sends from `2001:db8::5` and from the
/// address under `192.0.2.0` whose last part `older` holds, looked
/// at each second, whose kernel can be asked only while `older`
/// holds one; and the count it keeps.
fn watched_while(older: &Arc<Mutex<Option<u8>>>) -> (Watching, watch::Receiver<u64>) {
    let (moved, older) = (Moved::default(), Arc::clone(older));
    let count = moved.moves();
    let kernel = move |near: IpAddr, _: IpAddr| -> io::Result<Option<IpAddr>> {
        let Some(last) = *older.lock().expect("what it answers") else {
            return Err(io::Error::other("no file is to be had"));
        };
        Ok(Some(if near.is_ipv4() {
            IpAddr::V4(Ipv4Addr::new(192, 0, 2, last))
        } else {
            newer(5)
        }))
    };
    let sends = move |last| Sends::by(last, &kernel);
    (moved.watch_by(sends, Duration::from_secs(1)), count)
}

// Pins of what stands. Nothing held that a watch hands what it last
// said to its next asking, so one that handed on nothing passed
// every test, and with it a kernel that can't be asked a while was
// a move again. The newer kind's keeping was held by none either.
// The address moves once before the kernel goes unasked, so a watch
// that handed on what it first said for good is told apart too.
#[tokio::test(start_paused = true)]
async fn a_watch_whose_kernel_cant_be_asked_a_while_says_and_counts_no_move() {
    let older = Arc::new(Mutex::new(Some(9)));
    let (_watching, moves) = watched_while(&older);
    tokio::time::sleep(Duration::from_millis(2_500)).await;
    *older.lock().expect("what it answers") = Some(7);
    tokio::time::sleep(Duration::from_secs(2)).await;
    let once = said_moved();
    assert_eq!((once.len(), *moves.borrow()), (1, 1), "the one move");
    *older.lock().expect("what it answers") = None;
    tokio::time::sleep(Duration::from_secs(5)).await;
    *older.lock().expect("what it answers") = Some(7);
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(
        (said_moved(), *moves.borrow()),
        (once, 1),
        "five seconds unasked and five asked again: what it last said stood throughout"
    );
}

#[test]
fn a_newer_kind_that_cant_be_asked_keeps_what_it_last_said_too() {
    let last = Sends {
        v6: Some(newer(5)),
        ..at([192, 0, 2, 9])
    };
    let newer_unasked = |near: IpAddr, _: IpAddr| -> io::Result<Option<IpAddr>> {
        if near.is_ipv6() {
            Err(io::Error::other("no file is to be had"))
        } else {
            Ok(None)
        }
    };
    assert_eq!(
        taken(last, newer_unasked),
        Sends {
            v4: None,
            v6: Some(newer(5)),
        },
        "the newer kind stands as it was, and the older has no way now"
    );
}

// The keeping is by kind, and held so by nothing: where one kind's
// asking fails before its first answer, the machine reads as having
// none of that kind alone.
#[test]
fn a_kind_never_answered_that_cant_be_asked_reads_as_none_of_that_kind() {
    let older = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 9));
    let newer_unasked = |near: IpAddr, _: IpAddr| -> io::Result<Option<IpAddr>> {
        if near.is_ipv6() {
            Err(io::Error::other("no file is to be had"))
        } else {
            Ok(Some(older))
        }
    };
    assert_eq!(
        taken(Sends::default(), newer_unasked),
        Sends {
            v4: Some(older),
            v6: None,
        },
        "the older kind is answered, and the newer has nothing kept to stand"
    );
}

// A limit that stands: until its first answer a watch has nothing
// to keep, so a kernel that can't be asked from the start reads as
// a machine with no address at each asking, four here, and its
// first address after as a move.
#[tokio::test(start_paused = true)]
async fn a_first_asking_that_fails_reads_as_no_address_and_the_answer_after_as_a_move() {
    let asked = Arc::new(Mutex::new(None));
    let (_watching, moves) = watched_while(&asked);
    tokio::time::sleep(Duration::from_millis(2_500)).await;
    assert_eq!(
        said_watched(),
        ["this machine's own addresses are watched: it sends from no address"]
    );
    *asked.lock().expect("what it answers") = Some(9);
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        said_moved(),
        [
            "this machine's own addresses moved: it sends from 192.0.2.9 and 2001:db8::5 now, \
             where it sent from no address"
        ]
    );
    assert_eq!(*moves.borrow(), 1);
}
