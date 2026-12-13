//! Cases of a bounded connect that a signal interrupts, with no
//! signal: a try that says it was interrupted stands in for one.

use std::cell::RefCell;
use std::io;
use std::time::{Duration, Instant};

use rustix::io::Errno;

/// Makes `connect` until it is taken or fails, giving up at `until`
/// and telling `waits` before each try how long that try may wait:
/// until the fix, one try, since nothing on main makes a connect
/// again or bounds one, so each case builds on main's code.
fn tried(
    until: Instant,
    waits: impl Fn(Duration) -> io::Result<()>,
    mut connect: impl FnMut() -> Result<(), Errno>,
) -> io::Result<()> {
    waits(until.saturating_duration_since(Instant::now()))?;
    Ok(connect()?)
}

// A connect that was interrupted is made again, and taken then.
#[test]
fn a_connect_interrupted_twice_is_made_again_until_it_is_taken() {
    let until = Instant::now() + Duration::from_secs(60);
    let mut tries = 0_u32;

    let ended = tried(
        until,
        |_| Ok(()),
        || {
            tries += 1;
            if tries < 3 { Err(Errno::INTR) } else { Ok(()) }
        },
    );

    ended.expect("taken at the third try");
    assert_eq!(tries, 3, "made again once for each time it was interrupted");
}

// One interrupted at every try is made again only until the bound
// is over, and each try is let wait no longer than was left of the
// bound as it began: made again for the whole bound anew, it would
// never end while signals kept coming. No try is told to wait no
// time at all, which a socket reads as waiting without end.
#[test]
fn a_connect_interrupted_at_every_try_is_given_up_on_as_its_bound_ends() {
    let within = Duration::from_millis(50);
    let until = Instant::now() + within;
    // How many tries were told a wait, the last one told, and
    // whether each was told no longer a wait than the one before.
    let told = RefCell::new((0_u32, within, true));

    let ended = tried(
        until,
        |left| {
            assert!(!left.is_zero(), "a try is made with none of the bound left");
            let mut told = told.borrow_mut();
            *told = (told.0 + 1, left, told.2 && left <= told.1);
            Ok(())
        },
        || Err(Errno::INTR),
    );

    let kind = ended.expect_err("no try was taken").kind();
    assert_eq!(kind, io::ErrorKind::TimedOut, "given up on as timed out");
    assert!(Instant::now() >= until, "and not before the bound was over");
    let (tries, last, never_longer) = told.into_inner();
    assert!(tries > 1, "made again while any of the bound was left");
    assert!(
        never_longer,
        "each try waits no longer than was left of the bound, the last of them {last:?}"
    );
}
