//! How a ride ends, and what becomes of whoever is still aboard.
//!
//! As each ride ends the train takes the way out of a train that
//! stops, its ref on the remote taken back. That asks the remote, for
//! as long as a push's bound at worst, while the unit still goes and
//! reads no riders: a change that boards meanwhile hears a train that
//! goes and starts none. So where one is aboard once the ref is back,
//! and the ride didn't fail, the train rides again. That covers the
//! time the take-back takes, not the moment between this reading and
//! the unit's end, where a boarder still hears a train that goes: its
//! next `ready` starts one.
//!
//! A ride that failed isn't ridden again, which would spin on what
//! failed it, but for one a bound stopped. A remote that gave no
//! answer in time is what a pause mends, and the cut's own push is
//! tried again for the same: ended there, the train left its riders
//! aboard for a link that stalled two minutes. So a ride that was
//! stopped is ridden again after a pause, for as long as a candidate
//! no builder takes is tried (`STOPS_RIDDEN_FOR`), counted from the
//! first of the stops in a row.
//!
//! Who is aboard is read whole (`riders_read`). Where the riders'
//! folder can't be listed a rider may be in it, and `ready` boards
//! each change beside it for that: read as nobody aboard, the train
//! forgot what it yielded to and the asks it owed, and ended. So a
//! ride that ended well rides on, its next turn waiting the folder
//! out, and one that failed forgets nothing.
//!
//! Where the train does stop with riders aboard, each is told so on
//! the mesh, as a landing and a fall are told. A rider is told at
//! boarding to push nothing until it lands, and the one word that its
//! train had ended was a line in the train's log, which no asker
//! reads. Only a `ready` of a change aboard, or of one that boards,
//! starts the train again, which is what each is told to ask.

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use super::{
    Ended, Rider, UNTAKEN_FOR, UNTAKEN_PAUSE, checkout_in, elsewhere, landing, owed, riders_read,
    right_of_way, run_git, told, way_by,
};

/// How long, in seconds, rides a bound stopped are ridden again for,
/// from the first of them in a row, before the train stops with its
/// riders aboard.
const STOPS_RIDDEN_FOR: u64 = UNTAKEN_FOR;

/// The pause between two rides and the clock a ride's end reads, in
/// seconds.
pub(super) type Paced<'a> = (&'a dyn Fn(Duration), &'a dyn Fn() -> u64);

/// Ride as `ride` does under `root` until the train stops, each
/// ride's end taken through the train's own git, in its checkout.
pub(super) fn ride_out(
    root: &Path,
    ride: impl FnMut() -> Result<ExitCode, String>,
) -> Result<ExitCode, String> {
    let checkout = checkout_in(root);
    let git = |arguments: &[&str]| run_git(&checkout, arguments);
    ride_out_by(root, ride, &git, (&std::thread::sleep, &crate::state::now))
}

/// As `ride_out`, the ref on the remote taken back through `git` as
/// each ride ends, and a ride a bound stopped ridden again after
/// `pause`, by the clock `now`.
pub(super) fn ride_out_by(
    root: &Path,
    mut ride: impl FnMut() -> Result<ExitCode, String>,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    (pause, now): Paced<'_>,
) -> Result<ExitCode, String> {
    let mut stopped_since = None;
    loop {
        let ridden = ride();
        right_of_way::run_ends(root);
        way_by(root, &Ended::Otherwise, git);
        let (aboard, unread) = riders_read(root);
        let unlisted = unread.unlisted.is_some();
        if aboard.is_empty() && !unlisted {
            // Nobody is left to tell of a yield, or to ask before a cut.
            elsewhere::yields_no_more(root);
            owed::forgotten(root);
            return ridden;
        }
        let Err(why) = ridden else {
            stopped_since = None;
            say!(
                "merge-net: {} as the ride ended, so the train rides on",
                if unlisted {
                    "its riders couldn't be listed"
                } else {
                    "a change boarded"
                }
            );
            continue;
        };
        if elsewhere::stopped(&why) {
            let since = *stopped_since.get_or_insert_with(now);
            if now().saturating_sub(since) < STOPS_RIDDEN_FOR {
                say!(
                    "merge-net: the ride was stopped with {} aboard, so the train rides again \
                     after a pause: {}",
                    aboard.len(),
                    said(&why)
                );
                pause(UNTAKEN_PAUSE);
                continue;
            }
        }
        if unlisted {
            say!(
                "merge-net: the train's riders couldn't be listed, so one not read is told nothing"
            );
        }
        stops_with(root, &aboard, &why);
        return Err(why);
    }
}

/// Why a ride failed, `why`, as it is said on: one line of at most
/// 300 characters, none of them one that steers a terminal.
fn said(why: &str) -> String {
    landing::one_line(why).replace(char::is_control, "")
}

/// Say that the train under `root` stops with `aboard` still aboard,
/// its ride failed as `why` says, and tell each of them.
fn stops_with(root: &Path, aboard: &[Rider], why: &str) {
    say!(
        "merge-net: the ride failed with {} aboard, who stay aboard and are each told: a \
         ready of one of them, or of a change that boards, starts the train again",
        aboard.len()
    );
    for rider in aboard {
        let word = told::stopped_word(&rider.head, &rider.branch, &said(why));
        told::tell(root, rider.tell.as_deref(), &word);
    }
}
