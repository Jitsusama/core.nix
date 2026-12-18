//! What a worker's node keeps of the quests it read from the machine
//! it hangs from, so a session reads them again while that machine
//! gives no answer.

/// Whether a disk of `size` bytes with `free` of them left to write
/// is too full to take one more copy. Nothing keeps a copy at this
/// commit, so no disk is said to be: the case below fails until what
/// keeps one judges a disk by it.
pub(in crate::node) const fn full(size: u64, free: u64) -> bool {
    let _ = (size, free);
    false
}

#[cfg(test)]
mod tests {
    use super::full;

    // KP0L6A's term for the kept store, 18 December: «the keep stops
    // taking at 63% of the machine's disk», the mark his disks are
    // held under with room to spare.
    #[test]
    fn a_disk_at_its_fill_takes_no_more_copies() {
        let gib = 1024 * 1024 * 1024_u64;
        assert!(
            !full(1000 * gib, 371 * gib),
            "a disk 62.9% used takes a copy"
        );
        assert!(
            full(1000 * gib, 370 * gib),
            "a disk 63% used takes none: nothing is kept past it"
        );
        assert!(full(1000 * gib, 0), "nor does one with nothing left");
        assert!(
            full(0, 0),
            "nor one of no size, which is no disk to fill"
        );
    }
}
