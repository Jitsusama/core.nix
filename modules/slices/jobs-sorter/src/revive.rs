//! Brings back the kernel's reclaim thread, kswapd, after it gives up.
//!
//! kswapd gives up on a node after 16 runs that reclaim nothing, and from
//! then on every program that needs a page reclaims it itself, stalling
//! as it does. Since 7.2 the give-up is cleared only once the node is
//! balanced, its free memory over the high watermark, so that throttling
//! at a cgroup's `memory.high` can't keep reviving a kswapd that can't
//! balance. But a program reclaims only what it needs, which keeps free
//! memory near the min watermark, under high, so a give-up outlasts
//! whatever caused it, until a lump of memory comes free at once. On 2
//! November one ended in the OOM killer with 20 GB of clean file cache
//! and 117 GB of swap free.
//!
//! So while the node has given up, this asks the jobs slice, agents' work,
//! to give memory back through its `memory.reclaim`: reclaim that makes
//! progress clears the give-up once the node is balanced. What follows
//! says «the slice» of every ask, as each was of the jobs slice at
//! first; whose idle cache is asked for now is said further down, and
//! what comes off programs is the jobs slice's still.
//!
//! A give-up's first ask is sized to what the node is short of. Until 10
//! December every ask was [`WHOLE`], and that day the jobs slice gave a
//! gibibyte back 9 to 29 times an hour, 6 TB since the boot by its own
//! count of pages taken so. In an hour watched a second at a time, two of
//! four give-ups began with free memory over every zone's high watermark,
//! once five times over, one began 132 MiB under it and one 285 MiB under,
//! beside a 10 GB read in the slice. What the slice gives back comes off
//! its file cache, read again from the drive when wanted, and off its
//! programs, which go to swap: two asks ten seconds apart put 363 MiB in
//! the swap file. So the first ask is [`MARGIN`] times what the zones
//! of the nodes that gave up lack of their high watermarks, [`LEAST`]
//! at the least, and [`WHOLE`] at the most.
//!
//! Whether so little brings kswapd back where a gibibyte did, and keeps
//! it back, isn't known, so wherever the sized ask may not have been
//! enough the give-up gets the gibibyte it had before. One still
//! standing at the next look is asked for the rest of [`WHOLE`], a look
//! late. One that begins within [`AGAIN`] of the last coming back is
//! asked for [`WHOLE`] from the first, and its line says how soon it
//! came. How much of either may come off programs is said further
//! down. Where the zones' room can't be read, the first ask is
//! [`WHOLE`]. A sized ask the slice fell short of is followed by no
//! rest: a slice that couldn't give the less has no more to give, and
//! the give-up waits [`SPACED`] as it did before sizing.
//!
//! Each line says what was asked, and the line that ends a give-up says
//! how far short it began, how many asks it took, how many of them fell
//! short and how much in all, so the journal counts how often the sized
//! ask was enough. It was where a give-up ends «asked once, for» under
//! 1024 MiB, with no «besides», and none begins «again» within
//! [`AGAIN`] after it: a line
//! that begins so names what the one before was asked in all, so it
//! says a sized ask didn't hold, where the ending before it has no
//! «besides». The give-ups an hour are read
//! beside that count, against the 9 to 29 of 10 December, since a
//! smaller ask may bring the next sooner than [`AGAIN`] sees. The
//! seconds a line gives count from when an ask was made, so the time
//! the ask itself took is among them, but for how long ago idle cache
//! gave less, which counts from the kernel's answer.
//!
//! Each ask comes off the slice's idle cache first: what its
//! `memory.stat` counts as inactive cache, less all that is mapped,
//! dirty or being written back, is asked for alone (`swappiness=0`),
//! and only what is left of the ask is asked the plain way, which the
//! kernel shares between cache and programs. Where the kernel ranks
//! pages by its older two lists, the active cache is counted with the
//! inactive, here and for every group below (`src/lists.rs` says why,
//! and which the kernel ranks by is read again at each look).
//! Until 11 December every
//! ask was the plain one: in the first forty minutes after a boot nine
//! asks, 6,231 MiB in all, left 3.8 GiB of the slice's programs in
//! swap and 1.5 GiB in memory, with 8.9 GiB of inactive cache still in
//! the slice. A page of cache frees the node as well as a page of a
//! program does, and is read back from the drive only if wanted, where
//! a program's page is written to swap and faulted back as soon as the
//! program runs on. The ask for cache alone is held to a floor under
//! what is idle, since the mapped, the dirty and the inactive may be
//! the same pages or others, because one that falls short goes on to
//! the pages programs map, their own code among them, before it says
//! so. The floor bounds how much is asked, not which pages: the
//! kernel takes them cgroup by cgroup under the slice, coldest first.
//!
//! The floor can still be more than the kernel gives: work runs in
//! the slice as it is read, every program reclaims for itself during
//! a give-up, the giver of ended work's cache (`src/leftovers.rs`)
//! asks the same cgroups for the same pages on a thread of its own,
//! and, where the jobs slice's own count sizes the ask, a cgroup
//! under it with a floor of its own keeps what that count takes in.
//! Where the kernel gives less, or takes no such ask, the whole ask
//! is made the plain way, held as said further down, so no give-up is
//! left with less than the plain ask gave it, only later: the plain
//! ask waits for the kernel to answer the one for cache, and the line
//! says how long that took. For [`AGAIN`] after the kernel says idle
//! cache gave less, every ask of the same trouble goes the plain way:
//! the give-up's own asks, and those of one come back within
//! [`AGAIN`] of its end. So a give-up asked every few seconds, or
//! come straight back, pays that wait once, and one that lasts for
//! hours is asked for its cache again, since what made an answer
//! short (running work, the giver's own ask) may pass. Where it never
//! does, each short answer in a row doubles how long the cache is
//! left alone, up to [`ALONE`], so a give-up of six hours waits on a
//! short answer under thirty times, not at each of its eighty or so
//! asks; one whose cache meets an ask now and then waits more often,
//! since a met ask ends the row. A row lasts as long as the trouble,
//! however far apart its asks fall and whatever each was for. It
//! ends, and the cache's time alone with it, at an ask the cache
//! meets and at the first ask of a give-up that begins [`AGAIN`] or
//! more after the last ended: that one is asked for its cache first,
//! as every give-up was before, and a short answer to it is the first
//! of a row. Left alone, an ask gets what the plain way gives and no
//! more: the part a short cache ask would have given besides is gone.
//! Its line says how long ago the kernel's short answer came, counted
//! from that answer, and how long from then the cache is left alone.
//!
//! The idle cache is asked of each group right under the user's
//! service, the group that holds the jobs slice and every slice
//! beside it, but the two the unit names as never asked: of the
//! agents', the background's and each other that `AT_ONCE`'s note in
//! `src/revive/each.rs` names, whose `memory.reclaim` the user may
//! write as the jobs slice's. At first it was asked of the jobs slice
//! alone. On 11 December, between 14:45 and 14:57 UTC, kswapd gave up
//! nine times on one machine, with about 30 GB of idle file cache on
//! it each time. Each slice's idle cache, in MiB, as read before the
//! first of the nine and before the last:
//!
//! | slice      | first | last  |
//! | ---------- | ----- | ----- |
//! | jobs       | 3,176 | 81    |
//! | agents     | 6,827 | 6,971 |
//! | background | 3,815 | 4,133 |
//! | app        | 2,291 | 2,339 |
//!
//! The asks took what they were sized to from the one slice that had
//! least and left the rest, and once its idle cache was spent they
//! went on to its programs: 4.1 GB was swapped out on the machine.
//! kswapd itself had stopped scanning, not failed at what it scanned:
//! in twenty-second steps it scanned 108,495 pages and stole 103,179,
//! then 200 and 81, then none, while programs reclaiming for
//! themselves took 12 GB of the same idle cache in 17 s; why isn't
//! known. That day, by hand and as the user, an ask for 256 MiB of
//! cache alone of the user's service itself was answered in 0.111 s,
//! raised the Normal zone's free memory by 257 MiB, and took its
//! pages from jobs and background. And as read on the machine this
//! is for at 19:13 UTC, while the jobs slice's idle cache fell from
//! 6,532 MiB to 39 in twenty minutes of give-ups, background held
//! 6,378 MiB of idle cache, agents 2,541, app 2,019 and the session
//! 540, and three of the last five give-ups took 741, 859 and 700 MiB
//! off cache and programs alike: the jobs slice's programs in memory
//! went from 2,327 MiB to 733, with 3,134 MiB of it in swap.
//!
//! So the ask for cache alone reaches the groups beside the jobs
//! slice. It is not one write to the user's service, sized by that
//! group's own count, for four reasons that are the kernel's shape.
//! None was measured on a machine. Three shapes this stands on are
//! asked of a real kernel, of the series modules/kernel builds, by
//! tests/vm/admin/slices/asked-cache-vm-test.py, whose tests are
//! named beside each here. An ask made of a group doesn't see that
//! group's own `memory.min` and `memory.low`, which guard it only
//! from reclaim that begins above it
//! (`test_a_slices_own_floors_keep_nothing_from_an_ask_of_it`): the
//! service and the slices over it keep floors, so such an ask can
//! take what the machine's own reclaim would have left. A group's
//! `memory.stat` sums all under it, the cache under floors nested
//! inside it too, which is counted and can't be given, so an ask
//! sized by it falls on mapped and active pages elsewhere: where
//! such an ask falls, no test asks. A soft floor right under the
//! group asked is taken from once nothing unkept is left, and the
//! kernel answers that as an ask met, not a short one
//! (`test_a_floor_inside_a_slice_keeps_its_cache_until_no_other_is_left`,
//! which has the floor keep its cache until then). And the kernel
//! takes from whichever group under the one asked it likes, so no
//! line could say which gave: that one stays unmeasured.
//!
//! Each group is asked through its own `memory.reclaim`
//! (`src/revive/each.rs`), for no more than its figure
//! (`src/revive/floors.rs`): for a group with none inside, the lesser
//! of its idle cache and what it holds above the greater of its own
//! floors; for one with groups inside, its own idle cache less what
//! the floors inside it keep, each group inside worked out the same
//! way, `DEEPEST` groups deep at the most, and no more than it holds
//! above its own floors. A group's own count is used, not the sum of
//! the groups inside, because cache that ended units left stays in it
//! under no floor, the third shape that test asks
//! (`test_cache_an_ended_unit_left_stays_in_its_slices_count_and_is_given`).
//! A floor of `max` keeps all. Every group the
//! walk reaches is weighed at each ask, and the group with the most
//! is asked first, each for what is still wanted or its figure,
//! until the ask is met, no group has a mebibyte left, or `AT_ONCE`
//! groups have been asked. Each write is held besides to what its
//! group holds above its own floors and to the least that the user's
//! service and each group over it holds above its own, all read just
//! before that write: a figure is as old as the walk and the writes
//! since, and the asks between them are to take nothing those floors
//! keep, with a group out of the asking taking none of that from the
//! next. Where the floors of the service or of a group over it can't
//! be read, what the asks may take without reaching under them isn't
//! known, so the asks are held to nothing while that is so, as a
//! group's are whose own floors can't be read. The groups the unit
//! names as never asked, the apps' and the session's, which hold what
//! the person touches, are asked for none: above a floor is what
//! reclaim may take, not what it would, and the machine's own reclaim
//! spreads over every group by size where these asks reach the
//! account alone, so their share is left to it.
//!
//! Weighing the groups is a walk of every group under each that may
//! be asked, four files read of each before the ask's first write,
//! where at first an ask read one file. It is made on the thread
//! whose asks bring kswapd back, as memory is short, and how many
//! groups there are is the account's to choose. For a day the walk
//! stopped at the first groups by name that covered the ask. That
//! left a group that covered it and then answered short, failed its
//! write or had fallen to its floor with no group behind it at that
//! ask, and the rest went to the jobs slice as on 11 December, so
//! the walk doesn't stop there. One ask's walk weighs no more than
//! `WIDEST` groups in all, a guard against a tree far wider than
//! any seen: its note in `src/revive/floors.rs` has the tree
//! measured and what a walk of it cost. No one group spends that:
//! each group right under the service is walked inside with half of
//! what is then left. What lies past a group's share counts as kept
//! by a floor, as what lies past `DEEPEST` does, so that group is
//! asked for none at that ask, and the groups after it by name are
//! read all the same. That is said once of the group, and in the
//! line of each ask it happens at, so no ask's line reads as if a
//! group not read to its end had held too little. An ask's line
//! says how long the look at the groups took before its first
//! write, and how long its writes after that, the plain one among
//! them, each where it was over a tenth of a second: a walk that
//! takes seconds is seen in the journal, where the lines timed only
//! a short answer.
//!
//! The kernel's own count is the test of the floors inside a group:
//! its `memory.events` counts each time a soft floor in it is taken
//! from, and is read straight before and straight after the write.
//! A group whose count rose across its ask, or whose answer was
//! short, is left alone as is said above of the jobs slice's idle
//! cache, by itself: the row, the time alone and its doubling are
//! each group's own, and the groups beside it are asked on. The jobs
//! slice keeps one row for its short answers, whichever way its
//! cache was asked for, as a group or by its own count: both are
//! writes to its one file, so a short answer to either leaves it
//! alone for both, and doubles the time alone the other began. That
//! row ends at an ask it meets by its own count, and at an ask it
//! meets as a group that leaves nothing to ask by its own count,
//! all that was wanted given or under a mebibyte left of what it
//! counted: where no floor holds its ask as a group that is every
//! ask it meets, and a row only its own count ended would double
//! across any number of them. It ends at no other ask it meets as
//! a group: held by the floors, that one is for what it holds
//! above them, often little and met, and ended there each short
//! answer by its own count would be the first of a row, so a
//! give-up that lasts would wait on it at every ask. A floor in it
//! taken from keeps a row apart, which leaves it unasked as a group
//! alone and doubles no time its short answers began; of any group,
//! a short answer doubles only a short answer's row. A count that
//! can't be read after the write leaves the group alone as a rise
//! does, the test not having passed, unless the group is gone by
//! then, which keeps no floor.
//!
//! That count is of any reclaim, not of this ask alone. While
//! kswapd has given up every program reclaims for itself, and the
//! giver of ended work's cache asks the same cgroups on its own
//! thread, so a rise across an ask may be another reclaimer's, and
//! the group is then left alone for what its own ask didn't do.
//! That errs toward asking less, never more: the floors are safe,
//! and the rest of the ask goes the plain way sooner. How often it
//! happens on a machine isn't known. The journal counts it: each
//! line that says «a floor in X was taken from as it gave» is one
//! rise, whoever's it was. Such a line, and one that says the count
//! couldn't be read, says X «gave back» so much «of idle cache» and
//! not «above its floors»: the ask was sized to what X held above
//! them, and the one thing read after it says some of what it took
//! may have come from under one.
//!
//! Only a refusal that can't pass takes a group out for as long as
//! the sorter runs: a write refused for want of leave, or of words
//! the kernel takes, since neither changes under a running sorter. A
//! group gone by its write, its file there no more or answering «no
//! such device», is passed over at that ask without a word, as one
//! that ends mid-read is, and a group of its name is looked at again
//! at the next: a slice's cgroup is there only while something runs
//! in it, as tests/vm/admin/slices/asked-cache-vm-test.py has it. A
//! write that fails any other way is that ask's failure, and the
//! group is asked again at the next. One whose files can't be read,
//! or that doesn't count its floors taken from, is asked for none
//! while that is so. Each of these but the group gone is said once,
//! in a line of its own, however often it clears and comes back while
//! the sorter runs: the line of one that may says it is said once.
//! Said of the jobs slice's own folder, such a line says it is not
//! asked as a group above its floors and is asked by its own count
//! all the same, as it is at that very ask.
//! A write that failed is said in the line of each ask it failed at
//! too, so no ask's line reads as if that group had held too little
//! to ask for, long after the line said once. A group out for as
//! long as the sorter runs, and one whose files can't be read, is
//! named in the line of each ask that leaves it out, for the same
//! reason (`src/revive/out.rs`).
//! What is asked the plain way is asked of the jobs slice and of no
//! other group, so no ask of this takes a page of a program's own
//! memory, which no file backs and which goes to swap, outside the
//! jobs slice. It promises no more than that. An ask for cache alone
//! keeps the kernel off that memory only: which pages of cache it
//! takes is the kernel's to choose, the figure bounding how much is
//! asked and not which, so in a group beside the jobs slice as in
//! the jobs slice it may take file pages a program has mapped, its
//! own code among them. Whether any go at these asks wasn't measured.
//!
//! The user's service is the jobs slice's parent, read off the
//! slice's path ([`Reviver::wide`] says why). Groups that can't be
//! listed for want of leave are looked for no more while the sorter
//! runs; for any other reason, they are looked for again at the next
//! ask.
//!
//! No ask is less for cache first than one made of the jobs slice
//! alone, as every ask was at first: that one asked for all the jobs
//! slice's own `memory.stat` counts as idle, whatever its floors,
//! before anything came off its programs. So once the groups have
//! been asked, whatever came of it, what is still wanted is asked of
//! the jobs slice's own idle cache by that count, and only what that
//! leaves is asked the plain way. That is so where the groups gave a
//! part, where the floors over them cut their asks or left nothing to
//! ask them for, where one answered short, where each had under a
//! mebibyte above its floors, where the jobs slice was no group to
//! ask, and where no group may be asked or they can't be listed,
//! which is said once. What the jobs slice gave as a group at that
//! ask comes off its own count first, so the same cache is not asked
//! for twice. Twice it was not so over a part of that, and there an
//! ask took programs where one made before any group was asked took
//! cache. Declining the ask for cache alone kept nothing a floor
//! keeps: the plain ask is made of the jobs slice too, inside the
//! user's service, and sees none of them. Where the floors over the
//! groups leave under a mebibyte as an ask begins, no group is looked
//! at, and the ask's own line says so, and whose floors. A floor in
//! the jobs slice taken from across an ask of it as a group leaves it
//! unasked for what it holds above its floors, and asked by its own
//! count all the same.
//!
//! Each ask's line names each group that gave and what was asked of
//! it, in the order asked, then what the jobs slice gave by its own
//! count, and the jobs slice for the rest: by the one name every line
//! has for it where it gave as a group too, being one cgroup. Cache
//! charged to no group under the root, 11.7 GiB of it idle on that
//! machine at 19:13 UTC, is out of the reach of any group's ask, and
//! so of this.
//!
//! What comes off cache and programs alike is held to the need at a
//! give-up's first two asks: no more than the shortfall read at that
//! look is sized to, less what idle cache gave at that ask, and
//! nothing where the cache gave that much. Until it was, the rest of
//! a gibibyte, and the gibibyte of a give-up come straight back, went
//! the plain way wherever idle cache ran out, on the thought that
//! more reclaimed keeps kswapd back longer. On that 11 December
//! every give-up idle cache alone met, at 64, 524, 602, 619 and
//! 1,024 MiB given, came back within a second or two, and a gibibyte
//! held it back no longer than less did: it gave up again 1 s, 4 s,
//! 7 s and 32 s after asks of 1,024 MiB. One that began 4 s after
//! the last came back, 90 MiB short, took 602 MiB of idle cache and
//! 421 MiB more off cache and programs alike, and the jobs slice's
//! swap rose 253 MiB in those ten seconds; its programs in memory
//! fell from 2,198 MiB to 76 in 24 minutes. So the gibibyte, and the
//! rest of one, are
//! what idle cache may be asked for, and programs are asked only for
//! the shortfall. A give-up that outlasts two asks is asked from its
//! third as it was before, so none is left with less than it had,
//! only later, and where the shortfall can't be read no ask is held.
//! The line of an ask so held says what the shortfall was and what
//! it is sized to.
//!
//! An ask counts once in what a give-up was asked in all, however it
//! was split, at what was asked: what idle cache gave and what was
//! asked the plain way, which a held ask makes less than it was
//! sized to. The line that ends a give-up says how much of that the
//! idle cache alone gave, and «besides» how much was asked of idle
//! cache that gave less before the ask was made the plain way:
//! such a give-up was asked for more than it was sized to, so it is
//! left out of the count of sized asks that were enough. Each ask's
//! own line says which way it went and, where it wasn't for cache
//! first, why. The ending says where groups under the user's
//! service were asked, and how much of the idle cache the jobs slice
//! gave by its own count.
//!
//! After that a give-up is asked at most once every [`SPACED`],
//! so one that lasts doesn't empty the jobs slice, and each ask the
//! give-up outlasts doubles the wait before the next, up to [`LONGEST`]:
//! on 8 November free memory sat at 70 MB for hours, and an ask every
//! 5 s, 599 in six hours, kept the sorter reclaiming at a whole core and
//! pushed agents' work into swap without clearing anything.
//!
//! A give-up is said besides into the count the agents' harness keeps of
//! the machine's own pains, once and late, as `src/revive/watch.rs` says.

mod asked;
mod asks;
mod each;
mod floors;
mod once;
mod out;
mod rows;
mod watch;
mod zones;

use crate::lists::Lists;
use asked::{Asked, unasked};
pub use asks::Tell;
use asks::{Gave, Held, Slice};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};
pub use watch::{watch, watching};
pub use zones::{hopeless, page, short};

/// The most that is asked back at once, of the groups under the
/// user's service and the jobs slice between them, in bytes: a
/// gibibyte, more than the high watermark of about 375 MB.
pub const WHOLE: u64 = 1 << 30;

/// The least that is asked back at once, in bytes: where free memory is
/// already over every high watermark, reclaim only has to make progress.
pub const LEAST: u64 = 64 << 20;

/// How many times what the node is short of a give-up's first ask is,
/// since programs go on taking pages while the slice gives them back.
pub const MARGIN: u64 = 2;

/// The time between a give-up's first two asks once its asks have
/// been sized to [`WHOLE`] in all, or it has fallen short of one.
pub const SPACED: Duration = Duration::from_secs(5);

/// How soon after the last give-up ended a new one is taken for the
/// same trouble come back, which what was asked then didn't keep away.
/// It is counted on a clock that stops while the machine sleeps, so a
/// give-up soon after a wake can be taken for one come back: it is
/// asked the gibibyte, of idle cache as one come back is, and goes
/// on with the last one's row, its cache left alone for what was left
/// of that time as the machine slept.
pub const AGAIN: Duration = Duration::from_mins(1);

/// The most time between two asks while a give-up lasts.
pub const LONGEST: Duration = Duration::from_mins(5);

/// The longest idle cache is left alone after it gave less:
/// fourteen minutes, a minute under three asks of a give-up
/// that lasts, so its third ask finds the time run out whenever the
/// kernel's short answer took under that minute. A quarter of an hour
/// would run out as that ask is made, and the look's grain and the
/// answer's time would say whether the third ask or the fourth tried
/// the cache. How often a short answer repeats on a machine isn't
/// known, and while the cache is left alone every ask is the plain
/// one, so this is kept short until the journal says.
pub const ALONE: Duration = Duration::from_mins(14);

/// How often the give-up is looked for.
pub const EVERY: Duration = Duration::from_secs(1);

/// The bytes a give-up's first ask is for, given the bytes the node is
/// `short` of its high watermarks: [`WHOLE`] where less would leave under
/// [`LEAST`] of it to ask for after.
pub fn sized(short: u64) -> u64 {
    let ask = short.saturating_mul(MARGIN).clamp(LEAST, WHOLE);
    if WHOLE - ask < LEAST { WHOLE } else { ask }
}

/// What a shortfall of `short` bytes holds the plain part of an ask
/// to: no more than a first ask for it would be.
fn held(short: u64) -> Held {
    Held {
        to: sized(short),
        short,
    }
}

/// The bytes the nodes that gave up in `zoneinfo` are short of their
/// high watermarks, on pages of `page` bytes, or why that can't be
/// said, in a line's words.
fn shortfall(zoneinfo: &str, page: Option<u64>) -> Result<u64, &'static str> {
    match page {
        Some(page) => short(zoneinfo)
            .map(|pages| pages.saturating_mul(page))
            .ok_or("how far short of its high marks can't be read"),
        None => Err("how far short of its high marks can't be said of pages of no known size"),
    }
}

/// `bytes` in whole mebibytes, rounded down, for a line.
fn mib(bytes: u64) -> u64 {
    bytes >> 20
}

/// Where a give-up stands.
struct GaveUp {
    /// When it was first seen.
    began: Instant,
    /// The bytes the node was short of its high watermarks then, or
    /// why that can't be said, in a line's words.
    short: Result<u64, &'static str>,
    /// When it was last asked of.
    asked: Instant,
    /// What each group was last asked for.
    last: Asked,
    /// What its first ask was sized to, in bytes, whatever the
    /// shortfall then held that ask to: the look after is asked for
    /// what this leaves of [`WHOLE`].
    sized: u64,
    /// How many times it has been asked.
    asks: u32,
    /// How many of those asks the jobs slice fell short of, or
    /// refused.
    fell_short: u32,
    /// What each group has been asked for in all: what idle cache
    /// gave and what was asked the plain way, which is less than its
    /// asks were sized to where a shortfall held one.
    in_all: Asked,
    /// How much of that idle cache alone gave, in bytes, whichever
    /// group's.
    of_cache: u64,
    /// What was asked of idle cache that gave less, before the ask
    /// was made the plain way, in bytes: asked besides what was
    /// asked in all.
    besides: u64,
    /// Whether a group under the user's service was asked for idle
    /// cache.
    wide: bool,
    /// The wait before the next ask, once its asks have been sized
    /// to [`WHOLE`] in all or it has fallen short of a sized ask.
    spacing: Duration,
}

impl GaveUp {
    /// How far short the node was when it began, for a line.
    fn was_short(&self) -> String {
        match self.short {
            Ok(bytes) => format!("{} MiB short of its high marks", mib(bytes)),
            Err(why) => why.to_owned(),
        }
    }

    /// The line that says it ended at `now`.
    fn ended(&self, now: Instant) -> String {
        let asks = match (self.asks, self.fell_short) {
            (1, 0) => "once".to_owned(),
            (1, _) => "once, which fell short".to_owned(),
            (asks, 0) => format!("{asks} times"),
            (asks, fell_short) => format!("{asks} times, {fell_short} of them falling short"),
        };
        // Each ask's own line says which group gave what, so this
        // names the two once, and only those that were asked.
        let who = match (self.wide, self.in_all.jobs) {
            (false, _) => "the jobs slice was asked",
            (true, 0) => "the groups under the user's service were asked for idle cache",
            (true, _) => {
                "the groups under the user's service were asked for idle cache and the jobs \
                 slice for the rest"
            }
        };
        let of_cache = match self.of_cache {
            0 => String::new(),
            bytes => format!(", {} MiB of it of idle cache alone", mib(bytes)),
        };
        // What the jobs slice gave of that by its own count, after
        // the groups or where none could be asked: apart from what it
        // gave as a group, above its floors.
        let own = match self.of_cache.saturating_sub(self.in_all.of_groups()) {
            bytes if self.wide && bytes > 0 => {
                format!(
                    ", {} MiB of that the jobs slice's by its own count",
                    mib(bytes)
                )
            }
            _ => String::new(),
        };
        let besides = match self.besides {
            0 => String::new(),
            bytes => format!(
                ", besides {} MiB asked of idle cache that gave less",
                mib(bytes)
            ),
        };
        format!(
            "kswapd came back {} s after giving up, {}: {who} {asks}, \
             for {} MiB in all{of_cache}{own}{besides}, last {} s before.",
            now.duration_since(self.began).as_secs(),
            self.was_short(),
            mib(self.in_all.of_groups().saturating_add(self.in_all.jobs)),
            now.duration_since(self.asked).as_secs()
        )
    }

    /// Counts `gave`, what the groups made of an ask.
    fn count(&mut self, gave: &Gave) {
        self.last = Asked::at(gave);
        self.in_all.add(&self.last);
        self.of_cache = self.of_cache.saturating_add(gave.of_cache);
        self.besides = self.besides.saturating_add(gave.short_cache);
        self.wide |= !gave.groups.is_empty();
        if !gave.met {
            self.fell_short = self.fell_short.saturating_add(1);
        }
    }
}

/// Asks of the jobs slice, and of the groups beside it, while a node
/// has given up.
pub struct Reviver {
    slice: Slice,
    /// The bytes in a page of /proc/zoneinfo's counts, where known.
    page: Option<u64>,
    gave_up: Option<GaveUp>,
    /// When the last give-up ended, and what each group had been
    /// asked for in all.
    came_back: Option<(Instant, Asked)>,
    /// Each line to say in the journal, oldest first, until
    /// [`Reviver::turn`] says it.
    said: Vec<String>,
}

impl Reviver {
    /// A reviver asking of the cgroup at `jobs`, on a kernel whose pages
    /// are `page` bytes.
    pub fn new(jobs: &Path, page: Option<u64>) -> Reviver {
        Reviver::telling(
            jobs,
            page,
            Box::new(|reclaim, words| fs::write(reclaim, words)),
        )
    }

    /// A reviver asking of the cgroup at `jobs` through `tell`, on a
    /// kernel whose pages are `page` bytes.
    pub fn telling(jobs: &Path, page: Option<u64>, tell: Tell) -> Reviver {
        let mut said = Vec::new();
        if page.is_none() {
            said.push(
                "The kernel won't say how many bytes a page is, so each ask made when kswapd \
                 gives up is for 1024 MiB, sized to nothing."
                    .to_owned(),
            );
        }
        Reviver {
            slice: Slice::new(jobs, tell),
            page,
            gave_up: None,
            came_back: None,
            said,
        }
    }

    /// The same, asking the groups under the group that holds the
    /// jobs slice, the user's service, for idle cache: the groups
    /// under the jobs slice's parent, the jobs slice among them.
    ///
    /// That group is learnt from the slice's own path and not told on
    /// the command line. The unit names cgroups under its manager's
    /// own, which is that group, and can't name the manager's: its
    /// path holds the account's number, read from /proc as the sorter
    /// starts. So a flag could only say «the one above the jobs
    /// slice», which the slice's path says already, and a second word
    /// that must agree with the first can be wrong, or missing from a
    /// unit written before it, with nothing to say so.
    pub fn wide(mut self) -> Reviver {
        let unasked = unasked(self.slice.wide());
        self.said.extend(unasked);
        self
    }

    /// The same, never asking the groups named `never` for their
    /// idle cache, whether this is said before [`Reviver::wide`] or
    /// after it. That is said once, and only where it took effect:
    /// a reviver that asks no group leaves none unasked by a name.
    pub fn never(mut self, never: &[String]) -> Reviver {
        let unasked = unasked(self.slice.never(never));
        self.said.extend(unasked);
        self
    }

    /// The same, counting idle cache as a kernel that ranks pages by
    /// `lists` does (`src/lists.rs`), whether this is said before
    /// [`Reviver::wide`] or after it. One never told counts as under
    /// the generations, the smaller count.
    pub fn counting(mut self, lists: Lists) -> Reviver {
        self.slice.counting(lists);
        self
    }

    /// One look: reads the text at `zoneinfo`, takes a [`Reviver::step`]
    /// at `now` where it can be read, and writes each line there is to
    /// say to `journal`.
    pub fn turn(&mut self, zoneinfo: &Path, now: Instant, journal: &mut impl Write) {
        if let Ok(zoneinfo) = fs::read_to_string(zoneinfo) {
            self.step(&zoneinfo, now);
        }
        for line in self.said.drain(..) {
            // A journal that takes no line stops no ask.
            let _ = writeln!(journal, "{line}");
        }
    }

    /// Looks at `zoneinfo` at `now` and asks for memory back if a
    /// node has given up and the last ask is long enough ago.
    /// A give-up's first ask is [`sized`] to what the node is short of,
    /// or [`WHOLE`] where that can't be read or the last give-up ended
    /// within [`AGAIN`]; one still standing at the next look, its sized
    /// ask met, is asked for what is left of [`WHOLE`]; then [`WHOLE`]
    /// again [`SPACED`] later, then after twice the wait before, up to
    /// [`LONGEST`]. The plain part of each of its first two asks is
    /// held to what the shortfall at that look is sized to. Says
    /// whether it asked.
    pub fn step(&mut self, zoneinfo: &str, now: Instant) -> bool {
        if !hopeless(zoneinfo) {
            if let Some(gave_up) = self.gave_up.take() {
                self.said.push(gave_up.ended(now));
                self.came_back = Some((now, gave_up.in_all.clone()));
            }
            return false;
        }
        let Some(gave_up) = &mut self.gave_up else {
            let short = shortfall(zoneinfo, self.page);
            // A give-up this soon after the last is the same trouble, which
            // what was asked then didn't keep away: it gets the gibibyte,
            // of idle cache.
            let again = self
                .came_back
                .as_ref()
                .map(|(came_back, in_all)| (now.duration_since(*came_back), in_all))
                .filter(|(since, _)| *since < AGAIN);
            let ask = match again {
                Some(_) => WHOLE,
                None => short.map_or(WHOLE, sized),
            };
            let mut gave_up = GaveUp {
                began: now,
                short,
                asked: now,
                last: Asked::default(),
                sized: ask,
                asks: 1,
                fell_short: 0,
                in_all: Asked::default(),
                of_cache: 0,
                besides: 0,
                wide: false,
                spacing: SPACED,
            };
            let why = match again {
                Some((since, in_all)) => format!(
                    "kswapd gave up reclaiming again {} s after it came back with {} in all, {}",
                    since.as_secs(),
                    in_all.said(""),
                    gave_up.was_short()
                ),
                None => format!("kswapd gave up reclaiming, {}", gave_up.was_short()),
            };
            let same = again.is_some();
            let held = short.ok().map(held);
            gave_up.count(&self.slice.ask(ask, held, now, same, &why, &mut self.said));
            self.gave_up = Some(gave_up);
            return true;
        };
        let waited = now.duration_since(gave_up.asked);
        let ask = if gave_up.asks == 1 && gave_up.sized < WHOLE && gave_up.fell_short == 0 {
            // The sized ask was met and didn't bring kswapd back by this
            // look, so the give-up gets the rest of the gibibyte it had
            // before.
            WHOLE - gave_up.sized
        } else {
            if waited < gave_up.spacing {
                return false;
            }
            // The give-up outlasted asks sized to a whole gibibyte, or one
            // the slice fell short of, so this ask waits longer for the next.
            gave_up.spacing = (gave_up.spacing * 2).min(LONGEST);
            WHOLE
        };
        let why = format!(
            "kswapd gave up reclaiming and stayed so {} s after {}",
            waited.as_secs(),
            gave_up.last.said(" was")
        );
        // Its second ask is held as its first was, by what the node is
        // short of now; one that outlasts both is asked as it was before
        // any ask was held, so it is left with no less, only later.
        let held = match gave_up.asks {
            1 => shortfall(zoneinfo, self.page).ok().map(held),
            _ => None,
        };
        gave_up.asked = now;
        gave_up.asks = gave_up.asks.saturating_add(1);
        gave_up.count(&self.slice.ask(ask, held, now, true, &why, &mut self.said));
        true
    }
}

#[cfg(test)]
mod tests;
