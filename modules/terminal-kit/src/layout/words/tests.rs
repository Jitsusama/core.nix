use super::*;

#[test]
fn a_name_gives_way_at_a_whole_word_and_says_so() {
    // A first word past the room is shortened in its middle, so a
    // name still fits and still shows both its ends.
    assert_eq!(
        cut("switch the system now", 18),
        "switch the system\u{2026}"
    );
    assert_eq!(cut("switch the system now", 5), "sw\u{2026}ch");
    assert_eq!(cut("status", 6), "status");
}

#[test]
fn a_cut_never_ends_on_a_small_word() {
    assert_eq!(
        cut("Put Machine, Programs and To-Do on the Terminal Kit", 37),
        "Put Machine, Programs and To-Do…"
    );
    assert_eq!(cut("Map From the Network", 14), "Map…");
    assert_eq!(
        cut("Read Only the Asked Play So a Turn", 30),
        "Read Only the Asked Play…"
    );
    assert_eq!(
        cut("switch the system now", 12),
        "switch…",
        "a small word was left before the cut"
    );
    assert_eq!(cut("The Thing", 6), "The…", "the first word went");
}

#[test]
fn a_long_path_keeps_its_ends_and_parts_at_slashes() {
    let path = "~/.cache/pi/agentic-harness.pi/quest-workspace/QEST-20261029-6QB521/tmp/run-48";
    assert_eq!(
        shortened(path, 40),
        "~/\u{2026}/QEST-20261029-6QB521/tmp/run-48"
    );
    assert_eq!(
        shortened(path, 48),
        "~/.cache/pi/\u{2026}/QEST-20261029-6QB521/tmp/run-48"
    );
    assert_eq!(shortened(path, 24), "~/.cache/pi/\u{2026}/tmp/run-48");
    assert_eq!(shortened(path, 20), "~/\u{2026}/tmp/run-48");
    assert_eq!(
        shortened("/var/lib/a-very-long-file-name.zst", 16),
        "/var/li\u{2026}name.zst"
    );
    assert_eq!(shortened(path, 100), path);
    for room in 1..90 {
        assert!(width(&shortened(path, room)) <= room.max(2), "at {room}");
    }
}

#[test]
fn a_word_too_long_for_its_line_is_shortened_not_broken() {
    let words =
        "Cleared ~/.cache/pi/agentic-harness.pi/quest-workspace/QEST-1/tmp/run-48 (16 KiB).";
    assert_eq!(
        wrapped(words, 30),
        [
            "Cleared",
            "~/.cache/\u{2026}/QEST-1/tmp/run-48",
            "(16 KiB)."
        ]
    );
    // With room enough left beside it, the word before keeps it company.
    assert_eq!(
        wrapped(words, 50),
        [
            "Cleared ~/\u{2026}/quest-workspace/QEST-1/tmp/run-48",
            "(16 KiB)."
        ]
    );
}

#[test]
fn a_word_sharing_a_hung_first_line_is_shortened_to_that_line_s_room() {
    let words =
        "Cleared ~/.cache/pi/agentic-harness.pi/quest-workspace/QEST-1/tmp/run-48 (16 KiB).";
    // The first line has 40 cells past its inset and the lines under it
    // 38, so the path beside Cleared has 32 cells to keep, where the
    // hang's measure would leave it 30 and cut a folder more.
    assert_eq!(
        hanging(words, 2, Room::Cells(42)),
        [
            "  Cleared ~/.cache/pi/\u{2026}/QEST-1/tmp/run-48",
            "    (16 KiB)."
        ],
        "the path beside Cleared was cut to the hang's room"
    );
}

#[test]
fn a_word_cut_to_the_hang_still_shares_a_first_line_it_fits() {
    // Ten cells are left beside the first word, under the 24 a word
    // needs to share a line, so it's cut to the ten its own line would
    // give it, and those fit the first line, where it stays. What's left
    // beside a one-cell word and its own line's measure are both ten, as
    // the hang is two cells, so this pins where the word stays rather
    // than which of the two it was cut to.
    assert_eq!(
        hanging("a bbbbbbbbbbbbbbbbbbbbb", 0, Room::Cells(12)),
        ["a bbbb\u{2026}bbbbb"]
    );
    // Beside a two-cell word nine are left, and it's cut to its own
    // line's ten, which no longer fit the first line, so it goes down,
    // hung, at those ten, rather than cut again to the nine left.
    assert_eq!(
        hanging("ab bbbbbbbbbbbbbbbbbbbbb", 0, Room::Cells(12)),
        ["ab", "  bbbb\u{2026}bbbbb"]
    );
}

#[test]
fn items_sharing_a_hung_first_line_fill_that_line_s_room() {
    // The first line holds 11 cells and the lines under it 9, so both
    // items fit the first, where the hang's measure would send the
    // second down.
    assert_eq!(
        hanging("aaaa \u{b7} bbbb", 0, Room::Cells(11)),
        ["aaaa \u{b7} bbbb"],
        "the items on the first line were measured to the hang's room"
    );
}

#[test]
fn an_item_too_long_for_a_line_keeps_the_dot_before_it() {
    // The second item breaks across lines, its first words sharing the
    // first line after the dot that parts it from the item before.
    assert_eq!(
        wrapped("up \u{b7} one two three four five six", 14),
        ["up \u{b7} one two", "three four", "five six"]
    );
}

#[test]
fn a_last_word_is_never_left_alone_on_its_line() {
    assert_eq!(
        wrapped("the guard clears some once idle", 26),
        ["the guard clears some", "once idle"]
    );
    // A figure keeps its unit, so it isn't parted to keep company.
    assert_eq!(
        wrapped("it holds 412 GB now", 15),
        ["it holds 412 GB", "now"]
    );
    // A run's break took its dot, so its items are never run together.
    assert_eq!(
        wrapped("on / \u{b7} filling \u{b7} exhausted", 14),
        ["on / \u{b7} filling", "exhausted"]
    );
}

#[test]
fn a_paragraph_keeps_its_inset_on_every_line() {
    assert_eq!(
        paragraph("one two three four", 4, Room::Cells(14)),
        ["    one two", "    three four"]
    );
    assert_eq!(
        paragraph("one two three four", 4, Room::Unbounded),
        ["    one two three four"]
    );
}

#[test]
fn hung_words_wrap_at_the_room_the_lead_leaves_to_the_cell() {
    // After a lead of 2, 17 cells leave 15. The first line's words fill
    // those 15 exactly, so a room one cell narrower parts them. The
    // second's with the next word come to 16, so a room one cell wider
    // takes that word up. A wrap a cell off either way draws the 17-cell
    // room as one of the others, so the first assert is the one that
    // catches it; the other two fail first only when the sentence or the
    // wrap's rules move it off its edges. Only the first two lines are
    // read, since they carry both edges, and the lines after them turn on
    // the rule that no last word is left alone, which has its own case.
    let said = "a card failed a power change and won't wake until the next boot";
    let edges = |cells| -> Vec<String> {
        hung(said, 2, Room::Cells(cells))
            .lines()
            .take(2)
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        edges(17),
        ["a card failed a", "  power change"],
        "hung words didn't wrap at exactly the room the lead leaves"
    );
    assert_eq!(
        edges(16),
        ["a card failed", "  a power change"],
        "the sentence's first line no longer fills the room the lead leaves to the cell"
    );
    assert_eq!(
        edges(18),
        ["a card failed a", "  power change and"],
        "the sentence's second line and its next word no longer come to a cell past the room"
    );
}

#[test]
fn a_hanging_paragraph_keeps_its_first_line_s_room_and_hangs_the_rest() {
    let words = "one two three four five";
    assert_eq!(
        hanging(words, 2, Room::Cells(15)),
        ["  one two three", "    four five"],
        "the first line gave up the cells only the lines under it hang by"
    );
    assert_eq!(
        hanging(words, 2, Room::Unbounded),
        ["  one two three four five"],
        "into a pipe a hanging paragraph is one line at its inset"
    );
    // An item, a piece and a widowed word each fall, at some room,
    // between the first line's measure and the rest's, so one set to
    // the wrong measure runs a hung line past the room. Below the
    // hang's own floor, a line under the first is a cell of words.
    let cases = [
        (words, 2),
        ("aaaa · bbbbbbbbbbb · cc", 0),
        ("412 GB free · nvme0n1 · Samsung", 2),
        ("a screen of 1272 × 768 pixels and more", 2),
        ("aa bb cccc dddd", 0),
    ];
    for (said, inset) in cases {
        let longest = said.split_whitespace().map(width).max().unwrap_or(0);
        for room in 0..30 {
            let lines = hanging(said, inset, Room::Cells(room));
            for (at, line) in lines.iter().enumerate() {
                // The first line draws a cell of words past its inset, and
                // each under it a cell past the hang.
                let most = room.max(inset + 1 + if at == 0 { 0 } else { GAP });
                assert!(width(line) <= most, "{line:?} passed {most} cells");
                assert!(
                    !line.trim().is_empty(),
                    "{said:?} drew an empty line at {room}"
                );
            }
            // Where every word fits a hung line, none is cut, lost or
            // said twice. The dot between two items is left out where a
            // line breaks between them, so it isn't counted.
            let words = |text: &str| -> Vec<String> {
                text.split_whitespace()
                    .filter(|word| *word != "·")
                    .map(str::to_owned)
                    .collect()
            };
            if room >= inset + GAP + longest {
                assert_eq!(
                    words(&lines.join(" ")),
                    words(said),
                    "{said:?} lost or changed a word at {room}"
                );
            }
            // A run's dot goes with its break, so no line ends or starts
            // on one, and where no item breaks between its words, each
            // gap between items is either a dot or a line's end.
            for line in &lines {
                let line = line.trim();
                assert!(
                    !line.starts_with('·') && !line.ends_with('·'),
                    "{said:?} left a line on its dot at {room}: {lines:?}"
                );
            }
            // An item breaks only when it's wider than a hung line, so
            // past that its dots are counted though its words are many.
            let items: Vec<&str> = said.split(ITEMS).collect();
            let widest = items.iter().map(|item| width(item)).max().unwrap_or(0);
            if items.len() > 1 && room >= inset + GAP + widest {
                let dots = lines
                    .iter()
                    .map(|line| line.matches('·').count())
                    .sum::<usize>();
                assert_eq!(
                    dots + lines.len() - 1,
                    items.len() - 1,
                    "{said:?} lost or doubled a dot at {room}: {lines:?}"
                );
            }
        }
    }
}

#[test]
fn a_figure_parts_from_a_joining_word_after_it() {
    // "6 on" isn't a figure and its unit, so the name before it fits
    // whole and the line breaks after the figure.
    assert_eq!(
        wrapped(
            "tablet 1 connected to Den eero Pro 6 on 5.2 GHz channel 52.",
            38
        ),
        [
            "tablet 1 connected to Den eero Pro 6",
            "on 5.2 GHz channel 52."
        ]
    );
}

#[test]
fn words_wrap_at_items_first_and_hold_a_figure_to_its_unit() {
    assert_eq!(
        wrapped("412 GB free \u{b7} nvme0n1 \u{b7} Samsung", 22),
        ["412 GB free \u{b7} nvme0n1", "Samsung"]
    );
    assert_eq!(
        wrapped("a screen 1272 \u{d7} 768 wide", 12),
        ["a screen", "1272 \u{d7} 768", "wide"]
    );
}

#[test]
fn a_rate_is_held_to_its_figure_as_a_unit_is() {
    // A rate's unit is longer than a unit's, but a line that ends on
    // "10.3" and begins the next on "Mb/s" reads as a bare number.
    assert_eq!(
        wrapped("which let 10.3 Mb/s through", 14),
        ["which let", "10.3 Mb/s", "through"]
    );
    assert_eq!(
        wrapped("read 12 KiB/s here", 8),
        ["read", "12 KiB/s", "here"]
    );
    // As load-proof says a line's rate.
    assert_eq!(
        wrapped("up 9.8 Mbit/s down", 11),
        ["up", "9.8 Mbit/s", "down"]
    );
    // A rate says what it counts, however long its name, as a disk
    // row's requests do.
    assert_eq!(
        wrapped("took 5 requests/s now", 12),
        ["took", "5 requests/s", "now"]
    );
    // A stop after it doesn't hide it.
    assert_eq!(
        wrapped("it let 10.3 Mb/s. Then", 11),
        ["it let", "10.3 Mb/s.", "Then"]
    );
    // Nor does a lone last word take it from its figure.
    assert_eq!(
        wrapped("it let 10.3 Mb/s through", 16),
        ["it let 10.3 Mb/s", "through"]
    );
    // A word as long that isn't a rate still parts from a figure,
    // as does one with anything but letters before its "/s".
    assert_eq!(wrapped("took 5 with it", 7), ["took 5", "with it"]);
    assert_eq!(wrapped("took 5 a.b/s now", 7), ["took 5", "a.b/s", "now"]);
}

#[test]
fn a_figure_held_too_wide_for_its_line_parts_rather_than_shortens() {
    // Shortened to fit, the figure would lose its digits, which are
    // what the line is read for.
    assert_eq!(
        wrapped("up 9.8 Mbit/s down", 6),
        ["up 9.8", "Mbit/s", "down"]
    );
}

#[test]
fn words_cut_wrapped_or_shortened_stay_on_one_line() {
    let name = "Den\neero\tPro\u{2029}6";
    assert_eq!(
        wrapped(name, 80),
        ["Den eero Pro 6"],
        "wrapped words kept a break"
    );
    assert_eq!(cut(name, 80), "Den eero Pro 6", "a cut name kept a break");
    assert_eq!(cut(name, 10), "Den eero\u{2026}", "a cut name kept a break");
    assert_eq!(
        shortened("~/a\nb/c", 80),
        "~/a b/c",
        "a shortened word kept a break"
    );
}

#[test]
fn every_mark_that_reorders_text_is_kept_from_the_terminal() {
    // Unicode's own lists, not `unseen`'s: Bidi_Control, and the
    // Default_Ignorable_Code_Point characters that shape nothing, each
    // range by its ends.
    let marks = [
        '\u{061c}',
        '\u{200e}',
        '\u{200f}',
        '\u{202a}',
        '\u{202b}',
        '\u{202c}',
        '\u{202d}',
        '\u{202e}',
        '\u{2066}',
        '\u{2067}',
        '\u{2068}',
        '\u{2069}',
        '\u{200b}',
        '\u{2060}',
        '\u{2061}',
        '\u{2062}',
        '\u{2063}',
        '\u{2064}',
        '\u{feff}',
        '\u{034f}',
        '\u{17b4}',
        '\u{17b5}',
        '\u{206a}',
        '\u{206f}',
        '\u{3164}',
        '\u{ffa0}',
        '\u{fff0}',
        '\u{fffb}',
        '\u{1bca0}',
        '\u{1bca3}',
        '\u{1d173}',
        '\u{1d17a}',
        '\u{e0000}',
        '\u{e0001}',
        '\u{e0002}',
        '\u{e001f}',
        '\u{e0080}',
        '\u{e00ff}',
        '\u{e01f0}',
        '\u{e0fff}',
    ];
    for mark in marks {
        let words = format!("abc{mark}def");
        assert_eq!(drawn(&words), "abcdef", "{mark:?} reached the terminal");
        assert_eq!(one_line(&words), "abcdef", "{mark:?} reached the terminal");
        // In JSON it's kept as its escape, which reads back as it was.
        let written = serde_json::to_string(&words).unwrap_or_default();
        let escaped = json_escaped(&written);
        assert!(!escaped.contains(mark), "{mark:?} reached it in JSON");
        assert_eq!(
            serde_json::from_str::<String>(&escaped).ok(),
            Some(words),
            "{mark:?} read back from JSON as something else"
        );
    }
    assert_eq!(
        drawn("a\u{2028}b\u{2029}c"),
        "a b c",
        "a Unicode separator made a line break"
    );
    assert_eq!(
        drawn("a\u{b}b\u{c}c\u{85}d"),
        "a b c d",
        "a character that parts words ran them together"
    );
    let shaping = "\u{ad}\u{200c}\u{200d}\u{fe0f}\u{1160}\u{180b}";
    assert_eq!(
        drawn(shaping),
        shaping,
        "a character that shapes was dropped"
    );
}

/// Scotland's flag: the waving flag, the tags that spell gbsct and the
/// one that ends them.
const SCOTLAND: &str = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";

/// Tags that spell a word nothing draws, "ignore" here, which what reads
/// a terminal's text or a parser's string would still be given.
const HIDDEN: &str = "\u{e0069}\u{e0067}\u{e006e}\u{e006f}\u{e0072}\u{e0065}";

/// Holds each of the words to what's drawn of them, on a line and in
/// JSON, where the only tags left unescaped are those drawn and a
/// parser reads the words back whole.
fn draws_only(cases: Vec<(String, String)>) {
    let tags = |words: &str| {
        let tag = |c: &char| ('\u{e0020}'..='\u{e007f}').contains(c);
        words.chars().filter(tag).count()
    };
    for (words, shown) in cases {
        assert_eq!(drawn(&words), shown, "{words:?} drew a tag no flag spells");
        assert_eq!(
            one_line(&words),
            shown,
            "{words:?} drew a tag no flag spells"
        );
        let written = serde_json::to_string(&words).unwrap_or_default();
        let escaped = json_escaped(&written);
        assert_eq!(
            tags(&escaped),
            tags(&shown),
            "{words:?} kept a tag no flag spells in JSON: {escaped}"
        );
        assert_eq!(
            serde_json::from_str::<String>(&escaped).ok(),
            Some(words),
            "the words read back from JSON as something else"
        );
    }
}

#[test]
fn a_tag_character_reaches_a_terminal_only_where_it_spells_a_flag() {
    let scotland = SCOTLAND;
    // England's and Wales's, the other two a flag is drawn for.
    let england = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}";
    let wales = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0077}\u{e006c}\u{e0073}\u{e007f}";
    for flag in [scotland, england, wales] {
        // Alone, after words, and straight after another.
        let named = format!("{flag} den {flag}{flag}");
        assert_eq!(drawn(&named), named, "a flag lost its tags");
        assert_eq!(one_line(&named), named, "a flag lost its tags");
        let written = serde_json::to_string(&named).unwrap_or_default();
        assert!(
            matches!(json_escaped(&written), Cow::Borrowed(_)),
            "a flag's tags were escaped in JSON"
        );
    }
    let hidden = HIDDEN;
    draws_only(vec![
        // After a letter, with the tag that ends a run and without.
        (format!("den{hidden}"), "den".to_owned()),
        (format!("den{hidden}\u{e007f}"), "den".to_owned()),
        // After a flag that has ended.
        (
            format!("{scotland}{hidden}\u{e007f} den"),
            format!("{scotland} den"),
        ),
        // After a flag whose run never ends, or ends before it began.
        (format!("\u{1f3f4}{hidden} den"), "\u{1f3f4} den".to_owned()),
        (
            "\u{1f3f4}\u{e007f}\u{e0067}\u{e007f} den".to_owned(),
            "\u{1f3f4} den".to_owned(),
        ),
        // Each end of the block alone, and a second flag's run after a
        // first that spelled nothing.
        (
            "a\u{e0020}b\u{e007e}c\u{e007f}d".to_owned(),
            "abcd".to_owned(),
        ),
        (
            format!("\u{1f3f4}\u{e0067}{scotland}"),
            format!("\u{1f3f4}{scotland}"),
        ),
    ]);
}

#[test]
fn a_flag_keeps_only_the_runs_a_font_draws_one_for() {
    let (scotland, hidden) = (SCOTLAND, HIDDEN);
    let mut cases = vec![
        // After a flag, in a run no flag is drawn for, though each is a
        // region's code as the standard writes one: the shortest (usa),
        // the longest (091azbc), Texas's (ustx) and one a letter from
        // Scotland's (gbsco). A row of such flags would spell a sentence.
        (
            "\u{1f3f4}\u{e0075}\u{e0073}\u{e0061}\u{e007f} den".to_owned(),
            "\u{1f3f4} den".to_owned(),
        ),
        (
            "\u{1f3f4}\u{e0030}\u{e0039}\u{e0031}\u{e0061}\u{e007a}\u{e0062}\u{e0063}\u{e007f} den"
                .to_owned(),
            "\u{1f3f4} den".to_owned(),
        ),
        (
            "\u{1f3f4}\u{e0075}\u{e0073}\u{e0074}\u{e0078}\u{e007f} den".to_owned(),
            "\u{1f3f4} den".to_owned(),
        ),
        (
            "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e006f}\u{e007f} den".to_owned(),
            "\u{1f3f4} den".to_owned(),
        ),
        // Scotland's run cut a tag short, a tag too long, and with the
        // words ending before it does.
        (
            "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e007f} den".to_owned(),
            "\u{1f3f4} den".to_owned(),
        ),
        (
            format!(
                "{}\u{e0074}\u{e007f} den",
                scotland.trim_end_matches('\u{e007f}')
            ),
            "\u{1f3f4} den".to_owned(),
        ),
        (format!("den \u{1f3f4}{hidden}"), "den \u{1f3f4}".to_owned()),
        (
            format!("den {}", scotland.trim_end_matches('\u{e007f}')),
            "den \u{1f3f4}".to_owned(),
        ),
    ];
    // Scotland's run with another tag inside it: the space, a capital
    // of its own letter, and the tag that ends a run, come early.
    for odd in ['\u{e0020}', '\u{e0053}', '\u{e007f}'] {
        cases.push((
            format!("\u{1f3f4}\u{e0067}\u{e0062}{odd}\u{e0073}\u{e0063}\u{e0074}\u{e007f} den"),
            "\u{1f3f4} den".to_owned(),
        ));
    }
    cases.extend([
        // In Scotland's run parted by a letter, or by a character the
        // kit drops, which would spell the flag were it read past.
        (
            "\u{1f3f4}\u{e0067}\u{e0062}a\u{e0073}\u{e0063}\u{e0074}\u{e007f}".to_owned(),
            "\u{1f3f4}a".to_owned(),
        ),
        (
            "\u{1f3f4}\u{e0067}\u{e0062}\u{200b}\u{e0073}\u{e0063}\u{e0074}\u{e007f}".to_owned(),
            "\u{1f3f4}".to_owned(),
        ),
    ]);
    draws_only(cases);
}

#[test]
fn a_flag_cut_from_its_tags_leaves_none_of_them() {
    // A tag takes no cell, so a word's end keeps them where the flag
    // before them didn't fit; left, they'd be a run no flag spells.
    let scotland = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";
    assert_eq!(
        shortened(&format!("abcdefghij{scotland}"), 6),
        "abcde\u{2026}",
        "a cut left a flag's tags without the flag"
    );
    assert_eq!(
        shortened(scotland, 1),
        "\u{2026}",
        "a cut left a flag's tags without the flag"
    );
    // The start can part one too, where a word's cells counted whole
    // pass its letters' counted singly, as a heart's and its selector's
    // do: the two ends then meet inside the run.
    let hearts = "\u{2764}\u{fe0f}\u{2764}\u{fe0f}";
    let cut = shortened(&format!("{scotland}{hearts}"), 5);
    assert!(
        cut.contains(scotland)
            || !cut
                .chars()
                .any(|c| ('\u{e0020}'..='\u{e007f}').contains(&c)),
        "a cut inside a flag's run left some of its tags: {cut:?}"
    );
    assert_ne!(
        cut,
        format!("{scotland}{hearts}"),
        "the word fit whole, so nothing was cut"
    );
    // And one that fits whole at either end is kept whole.
    assert_eq!(
        shortened(&format!("abcdefghij{scotland}"), 9),
        format!("abcdef\u{2026}{scotland}"),
        "a cut took a flag's tags from it"
    );
    assert_eq!(
        shortened(&format!("{scotland}abcdefghij"), 8),
        format!("{scotland}\u{2026}fghij"),
        "a cut took a flag's tags from it"
    );
}

#[test]
fn a_line_to_type_holds_a_tag_only_in_a_flag() {
    // A line offered to type is refused when it wouldn't be drawn as
    // written, so one carrying a tag no flag spells isn't offered.
    let flagged = "net devices \u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";
    assert_eq!(typed(flagged), Some(flagged), "a flag was refused");
    assert_eq!(
        typed("net devices Den\u{e0072}"),
        None,
        "a line carrying a tag no flag spells was offered"
    );
}

#[test]
fn words_blanked_keep_a_flag_whole_and_say_what_is_kept_back_as_a_space() {
    let (scotland, hidden) = (SCOTLAND, HIDDEN);
    // What the kit lets by is left as written, borrowed.
    for whole in [
        scotland,
        "modules/caf\u{e9}/\u{65e5}.nix",
        "\u{1f469}\u{200d}\u{1f4bb}",
    ] {
        assert!(
            matches!(blanked(whole), Cow::Borrowed(_)),
            "{whole:?} lost a letter of its own"
        );
    }
    // What it keeps back is a space each, a line break among them, so
    // the words either side stay apart; a tag is one by where it stands.
    for (wrote, said) in [
        ("a\nb\tc\u{9b}d".to_owned(), "a b c d".to_owned()),
        ("txt.\u{202e}xin".to_owned(), "txt. xin".to_owned()),
        ("den\u{e0072}s".to_owned(), "den s".to_owned()),
        (
            format!("{scotland}{hidden} den"),
            format!("{scotland}       den"),
        ),
        (
            "\u{1f3f4}\u{e0075}\u{e0073}\u{e007f}".to_owned(),
            "\u{1f3f4}   ".to_owned(),
        ),
    ] {
        assert_eq!(blanked(&wrote), said, "{wrote:?} wasn't blanked");
    }
}

#[test]
fn a_walk_lets_by_only_a_flags_own_tags_whatever_a_caller_passes_over() {
    // A caller may pass over what it writes itself between two asks. One
    // that skipped a flag's tags must not have the next characters let
    // by in their place.
    let run = "\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";
    let mut held = Held::default();
    assert!(
        !held.keeps('\u{1f3f4}', run),
        "a flag was kept from the terminal"
    );
    assert!(
        !held.keeps('\u{e0067}', ""),
        "a flag's own tag was kept from it"
    );
    assert!(
        held.keeps('\u{9b}', ""),
        "a control was let by as a flag's tag"
    );
    assert!(
        held.keeps('\u{e0062}', ""),
        "a tag was let by after the run was parted"
    );
}

#[test]
fn json_keeps_its_own_escapes_beside_the_ones_the_kit_writes() {
    // A quote, a backslash and an escape, which JSON's writer escapes,
    // each beside a character it leaves and the kit doesn't: a backslash
    // right before DEL, and the six letters of an escape typed out.
    let words = "a\"\\\u{1b}[31m\u{9b}\\\u{7f}\"\u{202e}\\u202e \u{e9}\u{1f600}\u{e0001}";
    let written = serde_json::to_string(words).unwrap_or_default();
    let escaped = json_escaped(&written);
    assert_eq!(
        escaped,
        "\"a\\\"\\\\\\u001b[31m\\u009b\\\\\\u007f\\\"\\u202e\\\\u202e \u{e9}\u{1f600}\\udb40\\udc01\""
    );
    assert_eq!(
        serde_json::from_str::<String>(&escaped).ok().as_deref(),
        Some(words),
        "the words read back from JSON as something else"
    );
    // Every C1 control, DEL and the two Unicode line breaks.
    for c in ('\u{7f}'..='\u{9f}').chain(['\u{2028}', '\u{2029}']) {
        let written = serde_json::to_string(&format!("a{c}b")).unwrap_or_default();
        let escaped = json_escaped(&written);
        assert_eq!(
            escaped,
            format!("\"a\\u{:04x}b\"", u32::from(c)),
            "{c:?} wasn't written as its escape"
        );
    }
    // What holds nothing to escape is handed back as it came, laid out
    // as it was.
    let plain = "{\n  \"caf\u{e9}\": [\n    \"\u{1f600}\\n\"\n  ]\n}";
    assert!(
        matches!(json_escaped(plain), Cow::Borrowed(same) if same == plain),
        "JSON with nothing the kit keeps was written anew"
    );
}
