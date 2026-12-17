//! Which lists the kernel ranks a group's pages by, read as the sorter
//! starts and again at each look of its askers, and the file cache a
//! group's `memory.stat` then counts on the lists idle cache sits on.
//!
//! Both of the sorter's askers for idle cache, the reviver's
//! (`src/revive/asks.rs`) and the giver of ended work's
//! (`src/leftovers.rs`), size an ask by what a group counts as inactive.
//! That count is the multi-gen LRU's, whose inactive is every page but
//! the newest two generations'. Where the kernel ranks pages by its older
//! two lists, a file read once counts about half inactive, and cache read
//! twice stays on the active list however long ago, until reclaim moves
//! it over as an ask goes. On 15 December 2026, under the older lists,
//! the jobs slice counted 3,247 MiB inactive, 3,503 active and 327
//! mapped: 2,920 MiB idle by the inactive alone, and 6,423 by both. So
//! under the older lists both are counted, as the call summarizer counts
//! them (`modules/dictation/src/bin/call-transcripts/freed.rs`), and
//! which the kernel ranks by is read by its rule.
//!
//! The line said at the start names the count taken. The switch is a
//! setting an administrator may turn while the machine runs, as a trial
//! of the other ranking does, and the kernel says nothing to a watcher
//! when it turns. Counted as at its start, a sorter under a kernel
//! turned from the older lists to the generations would take the larger
//! count, an ask by which may outrun what is idle and go on to the
//! pages programs map. So each asker reads the switch again at each of
//! its looks ([`Followed`]), a file of seven bytes beside the
//! `zoneinfo` or the `memory.stat`s the look reads anyway, counts by
//! what it reads from that look on, and the first to see it turned
//! says so, once.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Where the kernel says whether its multi-gen LRU is on.
pub const SWITCH: &str = "/sys/kernel/mm/lru_gen/enabled";

/// The lists a kernel ranks a group's pages by, which decide what its
/// `memory.stat` counts as inactive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lists {
    /// The multi-gen LRU's generations: inactive is all but the newest.
    Generations,
    /// The older active and inactive lists: idle cache sits on both.
    Older,
}

impl Lists {
    /// The lists a kernel ranks by whose switch is the file at `switch`,
    /// and the line that says so: the older ones where it says its
    /// multi-gen LRU is off or has no such file, having been built
    /// without it, and the generations where it says it's on. Where what
    /// it says can't be read, or reads as no number, the generations
    /// too: theirs is the smaller count of idle cache, and an ask past
    /// what is idle goes on to what programs use.
    pub fn read(switch: &Path) -> (Lists, String) {
        let both = "Idle cache is counted on both the kernel's lists, the active with the inactive";
        let alone = "Idle cache is counted as the inactive alone";
        let at = switch.display();
        match fs::read_to_string(switch) {
            Ok(enabled) => {
                let reads = enabled.trim();
                match Lists::said_by(reads) {
                    Some(Lists::Older) => (
                        Lists::Older,
                        format!("{both}: its multi-gen LRU is off ({at} reads {reads})."),
                    ),
                    Some(Lists::Generations) => (
                        Lists::Generations,
                        format!(
                            "{alone}: the kernel ranks pages by its multi-gen LRU ({at} reads \
                             {reads})."
                        ),
                    ),
                    None => (
                        Lists::Generations,
                        format!(
                            "{alone}, the smaller count: {at} reads {reads:?}, which is no \
                             number."
                        ),
                    ),
                }
            }
            Err(why) if why.kind() == io::ErrorKind::NotFound => (
                Lists::Older,
                format!("{both}: this kernel has no multi-gen LRU (no {at})."),
            ),
            Err(why) => (
                Lists::Generations,
                format!("{alone}, the smaller count: {at} can't be read ({why})."),
            ),
        }
    }

    /// The lists a kernel ranks by whose switch reads `enabled`, a mask
    /// in hexadecimal whose first bit is the switch; none where that
    /// reads as no number.
    fn said_by(enabled: &str) -> Option<Lists> {
        let mask = enabled.trim().trim_start_matches("0x");
        let mask = u32::from_str_radix(mask, 16).ok()?;
        Some(if mask & 1 == 0 {
            Lists::Older
        } else {
            Lists::Generations
        })
    }

    /// The bytes of file cache `stat`, a cgroup's `memory.stat`, counts
    /// on the lists idle cache sits on: the inactive list alone under
    /// the generations, and the active with it under the older lists.
    /// Or why it can't be said.
    pub fn cache(self, stat: &str) -> Result<u64, String> {
        let inactive = stat_of(stat, "inactive_file")?;
        match self {
            Lists::Generations => Ok(inactive),
            Lists::Older => Ok(inactive.saturating_add(stat_of(stat, "active_file")?)),
        }
    }

    /// What a line calls the cache [`Lists::cache`] counts.
    pub fn called(self) -> &'static str {
        match self {
            Lists::Generations => "inactive cache",
            Lists::Older => "cache on either list",
        }
    }

    /// What a line calls a figure of that cache, said after it.
    pub fn listed(self) -> &'static str {
        match self {
            Lists::Generations => "inactive",
            Lists::Older => "on either list",
        }
    }
}

/// The kernel's switch, read again at each look of whoever holds this,
/// and what the last look of any holder read, so a turn of it is said
/// by one holder alone.
#[derive(Clone, Debug)]
pub struct Followed {
    switch: PathBuf,
    /// Whether the last look of any holder read the older lists.
    older: Arc<AtomicBool>,
}

impl Followed {
    /// The switch at `switch`, last read as `lists`.
    pub fn from(switch: &Path, lists: Lists) -> Followed {
        Followed {
            switch: switch.to_path_buf(),
            older: Arc::new(AtomicBool::new(lists == Lists::Older)),
        }
    }

    /// One look by a holder that last counted by `counted`: reads the
    /// switch by [`Lists::read`]'s rule, so one that can't be read is the
    /// generations, the smaller count. The lists to count by from now
    /// where they are other than `counted`, which is then set to them;
    /// and the line that says the kernel's ranking turned, where no
    /// holder's look had read these lists before this one.
    pub fn turned(&self, counted: &mut Lists) -> (Option<Lists>, Option<String>) {
        let (lists, line) = Lists::read(&self.switch);
        let older = lists == Lists::Older;
        let said = (self.older.swap(older, Ordering::SeqCst) != older)
            .then(|| format!("The kernel's ranking of pages turned under the sorter. {line}"));
        let turned = (lists != *counted).then_some(lists);
        *counted = lists;
        (turned, said)
    }
}

/// What a `memory.stat` says of `key`, or why it doesn't.
pub fn stat_of(stat: &str, key: &str) -> Result<u64, String> {
    stat.lines()
        .find_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
        .and_then(|bytes| bytes.trim().parse().ok())
        .ok_or_else(|| format!("its memory.stat names no {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;

    const MIB: u64 = 1 << 20;

    /// The jobs slice's `memory.stat` as it read on 15 December 2026
    /// under the older lists, cut to its file cache: 3,247 MiB inactive,
    /// 3,503 active and 327 mapped.
    fn jobs() -> String {
        format!(
            "anon 1\nfile {}\nfile_mapped {}\nfile_dirty 0\nfile_writeback 0\n\
             inactive_file {}\nactive_file {}\n",
            6750 * MIB,
            327 * MIB,
            3247 * MIB,
            3503 * MIB
        )
    }

    #[test]
    fn the_older_lists_count_the_active_cache_with_the_inactive_and_the_generations_dont() {
        assert_eq!(
            Lists::Generations.cache(&jobs()),
            Ok(3247 * MIB),
            "under the generations the inactive list alone is counted"
        );
        assert_eq!(
            Lists::Older.cache(&jobs()),
            Ok(6750 * MIB),
            "under the older lists the active list's cache wasn't counted with the inactive"
        );
    }

    #[test]
    fn a_stat_that_names_no_active_cache_is_unread_under_the_older_lists_alone() {
        let without = jobs().replace("active_file", "other") + "inactive_file 4\n";
        assert_eq!(
            Lists::Generations.cache(&without),
            Ok(4),
            "the generations' count reads no active list, so it wants none named"
        );
        assert_eq!(
            Lists::Older.cache(&without),
            Err("its memory.stat names no active_file".to_owned()),
            "a memory.stat with no active_file was counted under the older lists as if it had \
             one"
        );
        assert_eq!(
            Lists::Older.cache("active_file 4\n"),
            Err("its memory.stat names no inactive_file".to_owned()),
            "a memory.stat with no inactive_file was counted as if it had one"
        );
    }

    #[test]
    fn a_switch_whose_first_bit_is_off_is_the_older_lists_and_any_other_number_the_generations() {
        for (enabled, lists) in [
            ("0x0007", Some(Lists::Generations)),
            ("0x0001", Some(Lists::Generations)),
            ("0x0000", Some(Lists::Older)),
            // The switch is the first bit alone: its other bits say how the
            // generations are aged, and say nothing while it is off.
            ("0x0006", Some(Lists::Older)),
            ("7", Some(Lists::Generations)),
            ("", None),
            ("yes", None),
        ] {
            assert_eq!(
                Lists::said_by(enabled),
                lists,
                "a switch reading {enabled:?} was taken for other lists"
            );
        }
    }

    #[test]
    fn a_switch_turned_under_its_holders_is_counted_by_each_and_said_by_the_first_alone() {
        let own = own_dir("lists-followed");
        let switch = own.0.join("enabled");
        let at = switch.display().to_string();
        fs::write(&switch, "0x0007\n").unwrap();
        let reviver = Followed::from(&switch, Lists::Generations);
        let giver = reviver.clone();
        let (mut revives_by, mut gives_by) = (Lists::Generations, Lists::Generations);
        assert_eq!(
            reviver.turned(&mut revives_by),
            (None, None),
            "a switch that reads as it did at the start was taken for a turn"
        );
        fs::write(&switch, "0x0000\n").unwrap();
        let turned = format!(
            "The kernel's ranking of pages turned under the sorter. Idle cache is counted on \
             both the kernel's lists, the active with the inactive: its multi-gen LRU is off \
             ({at} reads 0x0000)."
        );
        assert_eq!(
            giver.turned(&mut gives_by),
            (Some(Lists::Older), Some(turned)),
            "the first holder to look after the switch was turned off didn't take the older \
             lists and say so"
        );
        assert_eq!(
            reviver.turned(&mut revives_by),
            (Some(Lists::Older), None),
            "the second holder to look didn't take the older lists, or said the turn again"
        );
        assert_eq!(
            (revives_by, gives_by),
            (Lists::Older, Lists::Older),
            "a holder that took the turn didn't keep it as what it counts by"
        );
        assert_eq!(
            giver.turned(&mut gives_by),
            (None, None),
            "a switch left as it was turned was taken for a second turn"
        );
        // Turned back on, and then unreadable: both are the generations,
        // so only the first is a turn.
        fs::write(&switch, "0x0007\n").unwrap();
        let (lists, said) = reviver.turned(&mut revives_by);
        assert_eq!(
            lists,
            Some(Lists::Generations),
            "a switch turned back on wasn't taken"
        );
        assert!(
            said.as_deref().is_some_and(|line| line.ends_with(&format!(
                "Idle cache is counted as the inactive alone: the kernel ranks pages by its \
                 multi-gen LRU ({at} reads 0x0007)."
            ))),
            "a switch turned back on wasn't said: {said:?}"
        );
        fs::write(&switch, "yes\n").unwrap();
        assert_eq!(
            reviver.turned(&mut revives_by),
            (None, None),
            "a switch that came to read as no number, the generations' count still, was \
             taken for a turn"
        );
        assert_eq!(
            giver.turned(&mut gives_by),
            (Some(Lists::Generations), None),
            "a holder that had not looked since the switch was turned back on didn't take it"
        );
    }

    #[test]
    fn each_way_the_switch_reads_names_the_count_it_took_and_why() {
        let own = own_dir("lists-switch");
        let switch = own.0.join("enabled");
        let at = switch.display().to_string();
        let both = "Idle cache is counted on both the kernel's lists, the active with the inactive";
        let alone = "Idle cache is counted as the inactive alone";
        assert_eq!(
            Lists::read(&switch),
            (
                Lists::Older,
                format!("{both}: this kernel has no multi-gen LRU (no {at}).")
            ),
            "a kernel with no switch has the older lists alone"
        );
        fs::write(&switch, "0x0000\n").unwrap();
        assert_eq!(
            Lists::read(&switch),
            (
                Lists::Older,
                format!("{both}: its multi-gen LRU is off ({at} reads 0x0000).")
            ),
            "a switch turned off is the older lists"
        );
        fs::write(&switch, "0x0007\n").unwrap();
        assert_eq!(
            Lists::read(&switch),
            (
                Lists::Generations,
                format!(
                    "{alone}: the kernel ranks pages by its multi-gen LRU ({at} reads 0x0007)."
                )
            ),
            "a switch turned on is the generations"
        );
        fs::write(&switch, "yes\n").unwrap();
        assert_eq!(
            Lists::read(&switch),
            (
                Lists::Generations,
                format!("{alone}, the smaller count: {at} reads \"yes\", which is no number.")
            ),
            "a switch that reads as no number was taken for the larger count"
        );
        // A folder where the switch should be: there, and unreadable.
        fs::remove_file(&switch).unwrap();
        fs::create_dir(&switch).unwrap();
        let (lists, line) = Lists::read(&switch);
        assert_eq!(
            lists,
            Lists::Generations,
            "a switch that can't be read was taken for the larger count: {line}"
        );
        let opens = format!("{alone}, the smaller count: {at} can't be read (");
        assert!(
            line.starts_with(&opens) && line.ends_with(")."),
            "a switch that can't be read didn't say so, with why: {line}"
        );
    }
}
