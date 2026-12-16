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
// first look and it rests none after, a pass aimed as for a
// filling disk still, which could give way. The measure a step
// makes of a disk is the first asked of it in that step; the
// status isn't read for it, since a pacer's beat, made ten seconds
// into a pass, measures the disk too.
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
        let left = entries.iter().filter(|entry| entry.exists()).count();
        // The band the pass began in, which is what it is aimed by.
        let journal = home.journal();
        let began = journal.iter().rev().find(|line| line["event"] == "start");
        let aimed = began.and_then(|line| line["band"].as_str().map(str::to_owned));
        (
            left,
            row["gave_way"].as_str().map(str::to_owned),
            (aimed, row["rests"].as_u64()),
        )
    };
    let gave = stepped(21_600.0);
    nearly.store(true, Ordering::Relaxed);
    let went_on = stepped(21_605.0);
    let short = format!("{} grown short of room", mount(&beside).display());
    let filling = |rests| (Some("filling".to_owned()), Some(rests));
    assert_eq!(
        (whole, gave, went_on),
        (2, (2, Some(short), filling(0)), (0, None, filling(0))),
        "the first step took an entry; or the second's pass on the first went on \
         beside the second disk grown short, which the step held as last measured, \
         or its row didn't name it; or the pass of the step after, which couldn't \
         measure that disk either, gave way to it again and left the first disk's \
         entries, or was no pass that could give way: aimed as for a nearly full \
         disk, or one that rested"
    );
}
