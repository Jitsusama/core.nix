//! A pass beside a disk its step couldn't measure: it gives way to
//! that disk the once, and goes on at the step after.

use crate::daemon::{CALM, Home, wall};
use crate::giving_way_steps::{beside_a_disk, cold_in, last_pass, room};
use crate::surveying::{after, mount, two_disks};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

// A step that can't measure a disk holds it as last measured, and a
// pass elsewhere measures each disk anew as it goes. Left out of what
// the pass gives way to for the one failed measure, a disk grown short
// meanwhile waited the pass out: here the second disk, healthy at the
// first step, answers nothing at each later step's own measure and
// reads nearly full at every measure a pass makes of it. The first
// falls a little over six hours, so its reach is forecast no worse
// than filling: one aimed as for a nearly full disk rests none and
// gives way to no disk as short as that. The step after can't
// measure the second disk either, so it runs no pass there: given
// way to again, the first disk's pass ended at every step for a
// disk no pass could run on, and cleared nothing. It gives way the
// once, and at the third step goes on: the first disk reads nearly
// full at that pass's own measures, so its first rest ends at its
// first look and it rests none after.
#[test]
fn a_guard_s_pass_gives_way_once_to_a_disk_its_step_couldnt_measure() {
    let (first, second) = two_disks();
    let (home, beside) = (Home::within(first), second.path().join("scratch"));
    cold_in(&beside);
    // Whether the disks fill, whether the first reads nearly full
    // within a step, and how many measures each was asked this step.
    let (fills, nearly) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let asked = Arc::new([AtomicU64::new(0), AtomicU64::new(0)]);
    let (filling, pressed, asks) = (Arc::clone(&fills), Arc::clone(&nearly), Arc::clone(&asked));
    let (mut guard, entries) = beside_a_disk(&home, &beside, move |second, _| {
        let nth = asks[usize::from(second)].fetch_add(1, Ordering::Relaxed);
        match (filling.load(Ordering::Relaxed), second, nth) {
            (false, false, _) => Ok(room(31)),
            (false, true, _) => Ok(room(50)),
            (true, true, 0) => Err(io::Error::other("unread")),
            (true, true, _) => Ok(room(10)),
            (true, false, 0) => Ok(room(29)),
            (true, false, _) if pressed.load(Ordering::Relaxed) => Ok(room(15)),
            (true, false, _) => Ok(room(29)),
        }
    });
    let start = wall();
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let whole = entries.iter().filter(|entry| entry.exists()).count();
    fills.store(true, Ordering::Relaxed);
    let mut stepped = |seconds: f64| {
        for disk in asked.iter() {
            disk.store(0, Ordering::Relaxed);
        }
        guard.step(&after(start, seconds), &CALM).unwrap();
        let row = last_pass(&home, "reach");
        let status = home.status();
        let unmeasured = (status["filesystems"].as_array().into_iter().flatten())
            .filter(|disk| disk["unmeasured"].is_object())
            .map(|disk| disk["path"].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>();
        let left = entries.iter().filter(|entry| entry.exists()).count();
        (
            unmeasured,
            left,
            row["gave_way"].as_str().map(str::to_owned),
        )
    };
    let gave = stepped(21_600.0);
    nearly.store(true, Ordering::Relaxed);
    let went_on = stepped(21_605.0);
    let short = format!("{} grown short of room", mount(&beside).display());
    let unread = vec![mount(&beside).display().to_string()];
    assert_eq!(
        (whole, gave, went_on),
        (2, (unread.clone(), 2, Some(short)), (unread, 0, None)),
        "the first step took an entry, or the second couldn't measure the second disk \
         alone; or its pass on the first went on beside the second disk grown short, \
         which the step held as last measured, or its row didn't name it; or the \
         pass of the step after, which couldn't measure that disk either, gave way \
         to it again and left the first disk's entries"
    );
}
