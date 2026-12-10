//! What the reviver makes of /proc/zoneinfo and asks of the jobs slice,
//! case by case, with each line it says held word for word.
//!
//! Long because the journal's lines are what the asks are counted by, so
//! each case holds its lines whole beside the steps that bring them, and
//! they share the zones a laptop printed.

use super::*;

/// A fresh folder of the test's own, standing in for the jobs slice.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("revive-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// A reviver asking of `folder` on a kernel of 4 KiB pages.
fn reviver(folder: &Path) -> Reviver {
    Reviver::new(folder, Some(4096))
}

/// What the jobs slice standing in `folder` was last asked for, in
/// bytes.
fn asked(folder: &Path) -> u64 {
    fs::read_to_string(folder.join("memory.reclaim"))
        .unwrap()
        .parse()
        .unwrap()
}

/// /proc/zoneinfo's shape for two nodes, cut to what it says of each
/// one's give-up: `node_0`'s flag, then `node_1`'s. Its second node
/// is 156,534 pages short of its high watermark, 611 MiB, so a
/// give-up here asks for [`WHOLE`] from the first.
fn zoneinfo(node_0: u8, node_1: u8) -> String {
    format!(
        "Node 0, zone      DMA\n  per-node stats\n      nr_inactive_anon 3890471\n  \
         node_unreclaimable:  {node_0}\n  start_pfn:           1\n  \
         pages free     2785\n        min      3\n        high     41\n\
         Node 1, zone   Normal\n  per-node stats\n  \
         pages free     19119\n        min      16467\n        high     175653\n  \
         node_unreclaimable:  {node_1}\n"
    )
}

/// One populated zone as /proc/zoneinfo prints it, with the lines
/// around its room that aren't its room: its counters, and each
/// processor's own `high:` after the zone's.
fn zone(name: &str, free: u64, high: u64, managed: u64, flag: u8) -> String {
    format!(
        "Node 0, zone {name:>8}\n  per-node stats\n      nr_inactive_anon 3890471\n  \
         pages free     {free}\n        boost    0\n        min      {min}\n        \
         low      {low}\n        high     {high}\n        promo    {promo}\n        \
         spanned  16217088\n        present  16217088\n        managed  {managed}\n        \
         cma      0\n        protection: (0, 0, 0, 0, 0)\n      nr_free_pages {free}\n      \
         nr_zone_inactive_anon 3890471\n  pagesets\n    cpu: 0\n              \
         count: 512\n              high:  29760\n              batch: 63\n              \
         high_min: 3720\n              high_max: 29760\n    cpu: 1\n              \
         count: 21\n              high:  29760\n              batch: 63\n  \
         node_unreclaimable:  {flag}\n  start_pfn:           1048576\n",
        min = high / 6,
        low = high / 2,
        promo = high + high / 3,
    )
}

/// /proc/zoneinfo as a laptop of 62 GiB printed it on 10 December:
/// one node of three populated zones and an empty Movable one, its
/// DMA32 zone with `dma32` pages free against a high watermark of
/// 2,476, its Normal zone with `normal` against 96,055, and every
/// populated zone saying `flag`.
fn zones(dma32: u64, normal: u64, flag: u8) -> String {
    format!(
        "{}{}{}Node 0, zone  Movable\n  pages free     0\n        boost    0\n        \
         min      32\n        low      32\n        high     32\n        promo    32\n        \
         spanned  0\n        present  0\n        managed  0\n        cma      0\n        \
         protection: (0, 0, 0, 0, 0)\n",
        zone("DMA", 2_777, 21, 3_840, flag),
        zone("DMA32", dma32, 2_476, 410_739, flag),
        zone("Normal", normal, 96_055, 15_917_972, flag),
    )
}

/// The same with DMA32 as it stood, 63,491 pages free, and its
/// Normal zone with `free`.
fn laptop(free: u64, flag: u8) -> String {
    zones(63_491, free, flag)
}

#[test]
fn a_node_that_gave_up_is_seen() {
    assert!(
        hopeless(&zoneinfo(1, 1)),
        "node_unreclaimable: 1 on both nodes is a give-up"
    );
    assert!(
        !hopeless(&zoneinfo(0, 0)),
        "node_unreclaimable: 0 on both nodes is no give-up"
    );
}

#[test]
fn one_node_that_gave_up_is_enough() {
    // kswapd runs per node, so one node that gave up stalls whatever
    // allocates from it, however well the other reclaims.
    assert!(
        hopeless(&zoneinfo(1, 0)),
        "node 0 at 1 and node 1 at 0 is a give-up, though node 1 reclaims"
    );
    assert!(
        hopeless(&zoneinfo(0, 1)),
        "node 0 at 0 and node 1 at 1 is a give-up, though node 0 reclaims"
    );
}

#[test]
fn a_page_is_what_the_kernel_says_it_is() {
    // The kernel hands every program its page size at its start, in a
    // list of pairs of words, the one numbered 6 being the page's bytes:
    // a second road to the figure, which no name of sysconf's is on.
    const AT_PAGESZ: usize = 6;
    const WORD: usize = size_of::<usize>();
    let handed = fs::read("/proc/self/auxv").expect("the kernel's list for this program reads");
    let words: Vec<usize> = handed
        .as_chunks::<WORD>()
        .0
        .iter()
        .map(|bytes| usize::from_ne_bytes(*bytes))
        .collect();
    let told = words
        .as_chunks::<2>()
        .0
        .iter()
        .find_map(|[name, bytes]| (*name == AT_PAGESZ).then_some(*bytes))
        .expect("the list holds the page's size");
    assert_eq!(
        page(),
        u64::try_from(told).ok(),
        "sysconf's page is the one the kernel handed this program"
    );
}

#[test]
fn free_pages_kept_for_contiguous_use_are_not_room() {
    // The kernel takes a zone's free pages kept for contiguous
    // allocations off its free pages before it holds them to a
    // watermark for kswapd, so a zone over its high mark only by those
    // is short all the same.
    let zone = zone("Normal", 100_000, 96_055, 15_917_972, 1);
    assert_eq!(short(&zone), Some(0), "100,000 free of a 96,055 high");
    let kept = zone.replace("nr_free_pages 100000", "nr_free_cma  51200");
    assert_eq!(
        short(&kept),
        Some(96_055 - (100_000 - 51_200)),
        "100,000 free, 51,200 of them kept for contiguous use, is 47,255 short of 96,055"
    );
    let more = zone.replace("nr_free_pages 100000", "nr_free_cma  200000");
    assert_eq!(
        short(&more),
        Some(96_055),
        "more kept than free leaves none free, not a count below nought"
    );
}

#[test]
fn a_node_is_short_by_what_its_zones_lack_of_their_high_marks() {
    assert_eq!(
        short(&laptop(23_044, 1)),
        Some(96_055 - 23_044),
        "Normal at 23,044 free of a 96,055 high is 73,011 pages short; DMA and DMA32 \
         are over theirs"
    );
    assert_eq!(
        short(&laptop(494_674, 1)),
        Some(0),
        "Normal at 494,674 free is over its high, so the node is short of nothing"
    );
    assert_eq!(
        short(&zoneinfo(1, 1)),
        Some(175_653 - 19_119),
        "zones that name nothing managed still count"
    );
}

#[test]
fn every_zone_short_of_its_mark_counts() {
    assert_eq!(
        short(&zones(1_000, 23_044, 1)),
        Some((2_476 - 1_000) + (96_055 - 23_044)),
        "DMA32 1,476 pages short and Normal 73,011 short are 74,487 short together"
    );
    let two_nodes = |flag| {
        format!(
            "{}{}",
            zone("Normal", 90_000, 96_055, 15_917_972, 1),
            zone("Normal", 95_000, 96_055, 15_917_972, flag).replace("Node 0", "Node 1"),
        )
    };
    assert_eq!(
        short(&two_nodes(1)),
        Some((96_055 - 90_000) + (96_055 - 95_000)),
        "a node 6,055 pages short and another 1,055 short are 7,110 short together"
    );
    assert_eq!(
        short(&two_nodes(0)),
        Some(96_055 - 90_000),
        "a node whose kswapd is at work is under its high mark as a matter of course: \
         only the node that gave up, 6,055 pages short, counts"
    );
}

#[test]
fn a_zone_that_manages_nothing_is_short_of_nothing() {
    // An empty Movable zone has no free page and a high watermark of
    // 32 all the same, on every machine: 32 pages short forever.
    assert_eq!(
        short(&laptop(96_055, 1)),
        Some(0),
        "Movable, 0 free of a 32 high with 0 managed, is left out"
    );
}

#[test]
fn a_processors_own_high_is_not_the_zones() {
    // Each processor's list prints `high:  29760` after the zone's
    // own `high     96055`. Read as the zone's, Normal at 23,044
    // free would be 6,716 pages short, not 73,011.
    let text = laptop(23_044, 1);
    assert!(
        text.contains("high:  29760") && text.contains("high_max: 29760"),
        "the fixture holds the per-processor lines this must pass over"
    );
    assert_eq!(short(&text), Some(73_011));
}

#[test]
fn a_text_that_cannot_be_read_is_short_of_none_not_nought() {
    assert_eq!(short(""), None, "no zone at all");
    assert_eq!(
        short("node_unreclaimable:  1\n"),
        None,
        "a flag under no zone"
    );
    assert_eq!(
        short(&laptop(23_044, 1).replace("high     96055", "above    96055")),
        None,
        "a zone whose high watermark goes by another name"
    );
    assert_eq!(
        short(&laptop(23_044, 1).replace("pages free     23044", "pages free     many")),
        None,
        "a zone whose free pages aren't a number"
    );
    assert_eq!(
        short("Node 0, zone   Normal\n  pages free     5\n"),
        None,
        "a text cut off in its last zone, before the high watermark"
    );
}

#[test]
fn a_first_ask_is_twice_what_the_node_is_short_of() {
    assert_eq!(
        sized(73_011 * 4096),
        73_011 * 4096 * 2,
        "285 MiB short asks for 570 MiB"
    );
    assert_eq!(sized(0), LEAST, "short of nothing still asks the least");
    assert_eq!(
        sized(100 * 4096),
        LEAST,
        "100 pages short is under the least, so the least is asked"
    );
    assert_eq!(
        sized(156_534 * 4096),
        WHOLE,
        "611 MiB short would be 1,222 MiB, so the whole is asked"
    );
    assert_eq!(
        sized(1 << 63),
        WHOLE,
        "a figure whose double is past counting asks the whole, not what it wraps to"
    );
}

#[test]
fn a_first_ask_that_would_leave_under_the_least_is_the_whole() {
    assert_eq!(
        sized(480 << 20),
        960 << 20,
        "480 MiB short asks for 960 MiB, which leaves the least, 64 MiB, to ask for after"
    );
    assert_eq!(
        sized((480 << 20) + 4096),
        WHOLE,
        "a page more would leave 8 KiB under the least, so the whole is asked at once"
    );
    assert_eq!(
        sized(131_071 * 4096),
        WHOLE,
        "a page under 512 MiB short would leave two pages, so the whole is asked at once"
    );
}

#[test]
fn a_give_up_asks_the_jobs_slice_for_memory_back() {
    let folder = folder("asks");
    let mut reviver = reviver(folder.as_path());
    assert!(
        reviver.step(&zoneinfo(1, 1), Instant::now()),
        "a give-up is asked of at once"
    );
    assert_eq!(
        asked(folder.as_path()),
        WHOLE,
        "a node 611 MiB short asks for the whole gibibyte"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 611 MiB short of its high marks, so the jobs slice \
          gave back 1024 MiB to bring it back."
        ]
    );
}

#[test]
fn a_give_up_with_room_to_spare_asks_for_the_least() {
    let folder = folder("least");
    let mut reviver = reviver(folder.as_path());
    assert!(
        reviver.step(&laptop(494_674, 1), Instant::now()),
        "a give-up is asked of at once, room or no room"
    );
    assert_eq!(
        asked(folder.as_path()),
        LEAST,
        "free over every high mark asks for 64 MiB, not a gibibyte"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 0 MiB short of its high marks, so the jobs slice \
          gave back 64 MiB to bring it back."
        ]
    );
}

#[test]
fn a_give_up_short_of_room_asks_for_its_shortfall() {
    let folder = folder("sized");
    let mut reviver = reviver(folder.as_path());
    assert!(
        reviver.step(&laptop(23_044, 1), Instant::now()),
        "a give-up 285 MiB short is asked of at once"
    );
    assert_eq!(
        asked(folder.as_path()),
        73_011 * 4096 * 2,
        "73,011 pages short asks for twice that"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
          gave back 570 MiB to bring it back."
        ]
    );
}

#[test]
fn a_shortfall_is_counted_in_the_kernels_own_pages() {
    // 6,000 pages short is 23 MiB where a page is 4 KiB and 93 MiB
    // where it is 16 KiB, as on a laptop whose graphics need them.
    let small = folder("small-pages");
    let mut reviver = Reviver::new(small.as_path(), Some(4096));
    assert!(
        reviver.step(&laptop(90_055, 1), Instant::now()),
        "a give-up on 4 KiB pages is asked of at once"
    );
    assert_eq!(
        asked(small.as_path()),
        LEAST,
        "twice 23 MiB is under the least"
    );
    let large = folder("large-pages");
    let mut reviver = Reviver::new(large.as_path(), Some(16_384));
    assert!(
        reviver.step(&laptop(90_055, 1), Instant::now()),
        "a give-up on 16 KiB pages is asked of at once"
    );
    assert_eq!(
        asked(large.as_path()),
        6_000 * 16_384 * 2,
        "twice 93 MiB is asked whole"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 93 MiB short of its high marks, so the jobs slice \
          gave back 187 MiB to bring it back."
        ]
    );
}

#[test]
fn a_give_up_whose_room_cannot_be_read_asks_for_the_whole() {
    let unread = laptop(494_674, 1).replace("high     96055", "above    96055");
    let folder = folder("unread");
    let mut reviver = reviver(folder.as_path());
    assert!(
        reviver.step(&unread, Instant::now()),
        "a give-up whose zones can't be read is asked of at once"
    );
    assert_eq!(
        asked(folder.as_path()),
        WHOLE,
        "a zone with no high watermark to read asks as it did before sizing"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, how far short of its high marks can't be read, so the \
          jobs slice gave back 1024 MiB to bring it back."
        ]
    );
    let pageless = self::folder("pageless");
    let mut reviver = Reviver::new(pageless.as_path(), None);
    assert!(
        reviver.step(&laptop(494_674, 1), Instant::now()),
        "a give-up on pages of no known size is asked of at once"
    );
    assert_eq!(
        asked(pageless.as_path()),
        WHOLE,
        "a kernel that won't say its page size asks as it did before sizing"
    );
    assert_eq!(
        reviver.said,
        [
            "The kernel won't say how many bytes a page is, so each time kswapd gives up the \
             jobs slice is asked for 1024 MiB, sized to nothing.",
            "kswapd gave up reclaiming, how far short of its high marks can't be read, so the \
             jobs slice gave back 1024 MiB to bring it back.",
        ],
        "the first line, said once at the start, tells this from a zoneinfo that can't be read"
    );
}

#[test]
fn a_give_up_that_outlasts_its_sized_ask_gets_the_rest_of_the_whole() {
    const {
        assert!(
            SPACED.as_secs() == 5,
            "these steps are timed for a 5 s SPACED"
        );
    };
    let folder = folder("then-the-rest");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&laptop(23_044, 1), at(0)),
        "asked at 0 s, 570 MiB for 285 short"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(1)),
        "asked at 1 s, the next look, the give-up still standing"
    );
    assert_eq!(
        asked(folder.as_path()),
        WHOLE - 73_011 * 4096 * 2,
        "the second ask is what the first left of a gibibyte, 453 MiB, not a gibibyte more"
    );
    assert!(
        !reviver.step(&laptop(23_044, 1), at(5)),
        "not at 5 s, 4 s into the SPACED wait that follows a whole gibibyte"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(6)),
        "asked at 6 s, SPACED after the gibibyte was made up"
    );
    assert_eq!(asked(folder.as_path()), WHOLE, "and for a whole gibibyte");
    assert!(
        !reviver.step(&laptop(23_044, 1), at(15)),
        "not at 15 s, 9 s into a doubled 10 s wait"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(16)),
        "asked at 16 s, once the doubled wait was out"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), at(18)),
        "the give-up cleared at 18 s: no ask"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice \
             gave back 570 MiB to bring it back.",
            "kswapd gave up reclaiming and stayed so 1 s after the jobs slice was asked for \
             570 MiB, so the jobs slice gave back 453 MiB to bring it back.",
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             453 MiB, so the jobs slice gave back 1024 MiB to bring it back.",
            "kswapd gave up reclaiming and stayed so 10 s after the jobs slice was asked for \
             1024 MiB, so the jobs slice gave back 1024 MiB to bring it back.",
            "kswapd came back 18 s after giving up, 285 MiB short of its high marks: the jobs \
             slice was asked 4 times, for 3072 MiB in all, last 2 s before.",
        ]
    );
}

#[test]
fn a_give_up_the_sized_ask_clears_is_asked_of_no_more() {
    let folder = folder("cleared");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&laptop(62_220, 1), at(0)),
        "asked at 0 s, sized"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), at(1)),
        "the give-up cleared at 1 s: no ask"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), at(2)),
        "still clear at 2 s: nothing follows a give-up that cleared"
    );
    assert_eq!(
        asked(folder.as_path()),
        (96_055 - 62_220) * 4096 * 2,
        "the one ask was the sized one, 264 MiB"
    );
    let later = 1 + AGAIN.as_secs();
    assert!(
        reviver.step(&laptop(494_674, 1), at(later)),
        "a new give-up, AGAIN after the last came back, is asked of at once"
    );
    assert_eq!(
        asked(folder.as_path()),
        LEAST,
        "and sized afresh, not what was left of the last one's gibibyte"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 132 MiB short of its high marks, so the jobs slice \
             gave back 264 MiB to bring it back.",
            "kswapd came back 1 s after giving up, 132 MiB short of its high marks: the jobs \
             slice was asked once, for 264 MiB in all, last 1 s before.",
            "kswapd gave up reclaiming, 0 MiB short of its high marks, so the jobs slice \
             gave back 64 MiB to bring it back.",
        ]
    );
}

#[test]
fn a_give_up_that_comes_straight_back_gets_the_whole() {
    // A sized ask that brings kswapd back and doesn't keep it back would
    // flap, each flap ending as an ask that was enough: the gibibyte
    // gave more room over the high mark than twice a shortfall does.
    let folder = folder("comes-back");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&laptop(494_674, 1), at(0)),
        "asked at 0 s, sized"
    );
    assert!(
        !reviver.step(&laptop(494_674, 0), at(1)),
        "the give-up cleared at 1 s: no ask"
    );
    let soon = AGAIN.as_secs();
    assert!(
        reviver.step(&laptop(494_674, 1), at(soon)),
        "a give-up a second inside AGAIN of the last coming back is asked of at once"
    );
    assert_eq!(
        asked(folder.as_path()),
        WHOLE,
        "and for the whole gibibyte, though it is short of nothing"
    );
    assert_eq!(
        reviver.said,
        [
            "kswapd gave up reclaiming, 0 MiB short of its high marks, so the jobs slice \
             gave back 64 MiB to bring it back.",
            "kswapd came back 1 s after giving up, 0 MiB short of its high marks: the jobs \
             slice was asked once, for 64 MiB in all, last 1 s before.",
            "kswapd gave up reclaiming again 59 s after it came back, 0 MiB short of its high \
             marks, so the jobs slice gave back 1024 MiB to bring it back.",
        ]
    );
}

#[test]
fn an_ask_the_kernel_refuses_says_so() {
    // A folder where the file should be refuses the write, as the
    // kernel does a reclaim that fell short.
    let folder = folder("refused");
    fs::create_dir_all(folder.as_path().join("memory.reclaim")).unwrap();
    let mut reviver = reviver(folder.as_path());
    assert!(
        reviver.step(&laptop(494_674, 1), Instant::now()),
        "an ask that fell short was still made"
    );
    let [line] = reviver.said.as_slice() else {
        panic!("one line is said, not {:?}", reviver.said);
    };
    assert!(
        line.starts_with(
            "kswapd gave up reclaiming, 0 MiB short of its high marks, and the jobs slice \
             gave back less than 64 MiB: "
        ),
        "the line says the ask fell short, not that it was met: {line}"
    );
}

#[test]
fn a_sized_ask_that_fell_short_is_followed_by_no_rest_and_is_not_counted_as_enough() {
    const {
        assert!(
            SPACED.as_secs() == 5,
            "these steps are timed for a 5 s SPACED"
        );
    };
    let folder = folder("fell-short");
    fs::create_dir_all(folder.as_path().join("memory.reclaim")).unwrap();
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&laptop(23_044, 1), at(0)),
        "asked at 0 s, sized, and refused"
    );
    assert!(
        !reviver.step(&laptop(23_044, 1), at(1)),
        "not at 1 s: a slice that fell short of 570 MiB is not asked for the rest of a gibibyte"
    );
    assert!(
        reviver.step(&laptop(23_044, 1), at(5)),
        "asked at 5 s, SPACED after the first, as before sizing"
    );
    assert!(
        !reviver.step(&laptop(461_199, 0), at(7)),
        "the give-up cleared at 7 s: no ask"
    );
    let [first, second, ended] = reviver.said.as_slice() else {
        panic!("three lines are said, not {:?}", reviver.said);
    };
    assert!(
        first.contains("and the jobs slice gave back less than 570 MiB: "),
        "the first ask says it fell short: {first}"
    );
    assert!(
        second.starts_with(
            "kswapd gave up reclaiming and stayed so 5 s after the jobs slice was asked for \
             570 MiB, and the jobs slice gave back less than 1024 MiB: "
        ),
        "the second ask is the whole gibibyte: {second}"
    );
    assert_eq!(
        ended,
        "kswapd came back 7 s after giving up, 285 MiB short of its high marks: the jobs \
         slice was asked 2 times, 2 of them falling short, for 1594 MiB in all, last 2 s before."
    );

    let once = self::folder("fell-short-once");
    fs::create_dir_all(once.as_path().join("memory.reclaim")).unwrap();
    let mut reviver = self::reviver(once.as_path());
    assert!(
        reviver.step(&laptop(494_674, 1), at(0)),
        "asked at 0 s, for the least, and refused"
    );
    assert!(
        !reviver.step(&laptop(494_674, 0), at(1)),
        "the give-up cleared by itself at 1 s: no ask"
    );
    assert_eq!(
        reviver.said.last().map(String::as_str),
        Some(
            "kswapd came back 1 s after giving up, 0 MiB short of its high marks: the jobs \
             slice was asked once, which fell short, for 64 MiB in all, last 1 s before."
        ),
        "an ask the slice refused doesn't end as one that was enough"
    );
}

#[test]
fn each_look_says_its_lines_in_the_journal_and_keeps_none() {
    let folder = folder("turn");
    let zoneinfo = folder.as_path().join("zoneinfo");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let mut journal = Vec::new();
    fs::write(&zoneinfo, laptop(23_044, 1)).unwrap();
    reviver.turn(&zoneinfo, began, &mut journal);
    fs::write(&zoneinfo, laptop(461_199, 0)).unwrap();
    reviver.turn(&zoneinfo, began + Duration::from_secs(1), &mut journal);
    assert_eq!(
        String::from_utf8(journal).unwrap(),
        "kswapd gave up reclaiming, 285 MiB short of its high marks, so the jobs slice gave \
         back 570 MiB to bring it back.\n\
         kswapd came back 1 s after giving up, 285 MiB short of its high marks: the jobs \
         slice was asked once, for 570 MiB in all, last 1 s before.\n",
        "each line reaches the journal, one to a line, in the look that made it"
    );
    assert!(
        reviver.said.is_empty(),
        "a line once said is kept no longer: {:?}",
        reviver.said
    );
    assert_eq!(
        asked(folder.as_path()),
        73_011 * 4096 * 2,
        "the look that read the give-up asked for it"
    );

    let mut journal = Vec::new();
    let mut pageless = Reviver::new(folder.as_path(), None);
    pageless.turn(&folder.as_path().join("no-such-file"), began, &mut journal);
    assert_eq!(
        String::from_utf8(journal).unwrap(),
        "The kernel won't say how many bytes a page is, so each time kswapd gives up the jobs \
         slice is asked for 1024 MiB, sized to nothing.\n",
        "a look that can't read its text still says what there is to say"
    );
}

#[test]
fn nothing_is_asked_while_reclaim_goes_on() {
    let folder = folder("quiet");
    let mut reviver = reviver(folder.as_path());
    assert!(
        !reviver.step(&zoneinfo(0, 0), Instant::now()),
        "no give-up, no ask"
    );
    assert!(
        !folder.as_path().join("memory.reclaim").exists(),
        "with no give-up, memory.reclaim is never written"
    );
}

#[test]
fn a_give_up_that_lasts_is_asked_of_again_only_once_spaced() {
    let folder = folder("spaced");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    assert!(
        reviver.step(&zoneinfo(1, 1), began),
        "a give-up's first ask is at once"
    );
    assert!(
        !reviver.step(&zoneinfo(1, 1), began + Duration::from_secs(1)),
        "1 s after an ask is too soon"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), began + SPACED),
        "SPACED after the first ask comes the second"
    );
}

#[test]
fn a_give_up_that_outlasts_each_ask_is_asked_of_less_and_less() {
    // On 8 November free memory sat at 70 MB under a 686 MB high
    // watermark for hours, and an ask every 5 s, 599 in six hours,
    // kept the sorter reclaiming at a whole core and pushed agents'
    // work into swap without ever clearing the give-up.
    //
    // Every wait these tests name, here and below, is SPACED doubled
    // so many times, so each holds only while SPACED is 5 s.
    const {
        assert!(
            SPACED.as_secs() == 5,
            "these steps are timed for a 5 s SPACED"
        );
    };
    let folder = folder("backs-off");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&zoneinfo(1, 1), at(0)),
        "asked at 0 s, at once"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(5)),
        "asked at 5 s, SPACED after the first"
    );
    assert!(
        !reviver.step(&zoneinfo(1, 1), at(14)),
        "not at 14 s, 9 s into a 10 s wait"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(15)),
        "asked at 15 s, once the doubled 10 s wait was out"
    );
    assert!(
        !reviver.step(&zoneinfo(1, 1), at(34)),
        "not at 34 s, 19 s into a 20 s wait"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(35)),
        "asked at 35 s, once the doubled 20 s wait was out"
    );
    // Each ask after doubles the wait for the next, from 40 s until
    // it reaches LONGEST, where it stays.
    let longest = LONGEST.as_secs();
    let mut asked = 35;
    for wait in [40, 80, 160, longest, longest, longest] {
        let due = asked + wait;
        assert!(
            !reviver.step(&zoneinfo(1, 1), at(due - 1)),
            "not at {} s, 1 s short of the {wait} s wait from {asked} s",
            due - 1
        );
        assert!(
            reviver.step(&zoneinfo(1, 1), at(due)),
            "asked at {due} s, once the {wait} s wait from {asked} s was out"
        );
        asked = due;
    }
}

#[test]
fn a_cleared_give_up_starts_the_spacing_again() {
    let folder = folder("starts-again");
    let mut reviver = reviver(folder.as_path());
    let began = Instant::now();
    let at = |seconds| began + Duration::from_secs(seconds);
    assert!(
        reviver.step(&zoneinfo(1, 1), at(0)),
        "asked at 0 s, at once"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(5)),
        "asked at 5 s, SPACED after the first"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(15)),
        "asked at 15 s, once the doubled 10 s wait was out"
    );
    assert!(
        !reviver.step(&zoneinfo(0, 0), at(16)),
        "the give-up cleared at 16 s: no ask"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(17)),
        "a new give-up at 17 s is asked of at once"
    );
    assert!(
        reviver.step(&zoneinfo(1, 1), at(22)),
        "asked at 22 s: the wait starts again at SPACED, not 20 s"
    );
}
