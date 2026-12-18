//! A night's count on a machine that names a share of stall to rest
//! at (`account.rests_while_stalled`): while all its work stood
//! waiting on a disk for that share of the last minute or more, by
//! the kernel's own word, the count rests where it is and goes on
//! from there once the share falls, since its own reading is most of
//! that share on a quiet machine and a machine may judge by it
//! whether it has room for more work. Linux only, as the other cases
//! of a night are, and as the kernel's word is.

use crate::counting_by_night::{NIGHT, declaring, heard_only, hearing, until};
use crate::counting_rests::reading;
use crate::daemon::{Home, walks};
use disk_guard::accounting::kept;
use std::fs;
use std::sync::atomic::Ordering;

const RESTS: &str = "rests where it is while the machine's work waits on its disks";
const GOES_ON: &str = "goes on from where it rested, its disks keeping less work waiting";

/// Has the kernel of `home`'s machine say that all work stood waiting
/// on a disk for `share` hundredths of the last minute, in one move,
/// so a count that looks meanwhile reads the word before or after.
fn stalled(home: &Home, share: &str) {
    let pressure = home.root.join("proc/pressure");
    fs::create_dir_all(&pressure).unwrap();
    let said = format!(
        "some avg10=0.00 avg60=0.00 avg300=0.00 total=1\n\
         full avg10=0.00 avg60={share} avg300=0.00 total=1\n"
    );
    fs::write(pressure.join("io.next"), said).unwrap();
    fs::rename(pressure.join("io.next"), pressure.join("io")).unwrap();
}

#[test]
fn a_night_s_count_rests_while_work_waits_on_the_disks_and_goes_on_where_it_was() {
    let home = Home::new();
    stalled(&home, "5.00");
    let mut config = declaring(&home);
    config.account.rests_while_stalled = Some(5.0);
    let mut guard = home.guard(config);
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard);
    until(&mut guard, NIGHT, &|| heard.lock().unwrap().len() == 1);
    heard_only(&heard, &[RESTS]);
    // Work waits still, so the count that said it rests is answered
    // nothing until the case has the share fall.
    assert!(
        !reading.answered.load(Ordering::Relaxed),
        "a count was answered to read on, or to stop, while work waited still"
    );
    assert_eq!(walks(&home, "account"), [0u8; 0], "nothing is cut short");
    stalled(&home, "4.99");
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &[RESTS, GOES_ON]);
    assert_eq!(
        reading.asked.load(Ordering::Relaxed),
        1,
        "it went on from where it was, and wasn't begun again"
    );
    let walk = &walks(&home, "account")[0];
    assert_eq!(walk.get("cut_short"), None, "and it ran through: {walk}");
    assert_eq!(kept(&home.root.join("state")).len(), 1, "its count kept");
}

// A machine that names no share is asked nothing of any stall: its
// count reads through whatever the kernel says of its disks.
#[test]
fn a_machine_that_names_no_share_reads_through_any_stall() {
    let home = Home::new();
    stalled(&home, "100.00");
    let mut guard = home.guard(declaring(&home));
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &[]);
    assert_eq!(reading.asked.load(Ordering::Relaxed), 1, "counted once");
}

// A machine whose kernel keeps no such word, as one built without it,
// is told so once and counts on.
#[test]
fn a_share_named_where_the_kernel_keeps_none_is_said_and_rests_no_count() {
    let home = Home::new();
    let mut config = declaring(&home);
    config.account.rests_while_stalled = Some(5.0);
    let mut guard = home.guard(config);
    let heard = hearing(&mut guard);
    let reading = reading(&mut guard);
    until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
    heard_only(&heard, &["proc/pressure/io, won't read ("]);
    assert_eq!(reading.asked.load(Ordering::Relaxed), 1, "counted once");
}
