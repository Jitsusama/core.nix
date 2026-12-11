//! What the reviver makes of /proc/zoneinfo's text and of the kernel's
//! page: which nodes gave up, how far short their zones are, and what a
//! first ask comes to.

use super::*;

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
