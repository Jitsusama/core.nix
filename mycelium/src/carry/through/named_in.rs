//! Which process the system's list of locks names as holding a done
//! file.

/// How the system's list of locks says the kind of lock a done file
/// is held by ([`super::held`]).
const HELD_AS: &str = "FLOCK";

/// The process `locks`, the system's list of locks as Linux says it
/// in `/proc/locks`, names as holding the file at the device and
/// inode `stands` by the kind of lock a done file is held by
/// ([`HELD_AS`]): the first such, as only one can hold it. A line
/// reads `1: FLOCK  ADVISORY  WRITE 4242 fd:01:5767 0 EOF`, the
/// device's two numbers in hex; one that only waits for a lock has
/// `->` after its number and is passed over, as is one of another
/// kind, of another file, or that says no process or no place.
pub(super) fn named_in(locks: &str, stands: (u32, u32, u64)) -> Option<u32> {
    locks.lines().find_map(|line| {
        let mut words = line.split_whitespace().skip(1);
        if words.next() != Some(HELD_AS) {
            return None;
        }
        // Past whether it is advised and what it bars.
        let process = words.nth(2)?.parse().ok()?;
        let mut place = words.next()?.split(':');
        let major = u32::from_str_radix(place.next()?, 16).ok()?;
        let minor = u32::from_str_radix(place.next()?, 16).ok()?;
        let inode = place.next()?.parse().ok()?;
        ((major, minor, inode) == stands).then_some(process)
    })
}
