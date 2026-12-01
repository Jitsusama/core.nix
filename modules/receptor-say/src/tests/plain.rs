use super::*;

#[test]
fn mycelium_s_words_are_logged_as_one_plain_line() {
    assert_eq!(
        plain(
            concat!(
                "  refused:\n\x1b[31mno\tnode\x07\r\n<0>gone ",
                "\u{9b}2J\u{202e}dahs\u{200b}\u{feff}\u{61c}\u{e0041} \n"
            )
            .as_bytes()
        ),
        "refused: [31mno node <0>gone 2Jdahs",
        "mycelium's words kept a control character, a hiding mark or a line break"
    );
    assert_eq!(
        plain("no\u{115f}node\u{1160}is\u{3164}up\u{ffa0}\u{ffa0}yet".as_bytes()),
        "no node is up yet",
        "Hangul's fillers weren't each run one space, as they draw"
    );
    assert_eq!(
        plain(b"cut at \xe2\x80"),
        "cut at \u{fffd}",
        "bytes that aren't UTF-8 weren't replaced"
    );
}

#[test]
fn every_ignorable_range_is_dropped_or_spaced_whole_and_no_further() {
    let letter = |point: u32| char::from_u32(point).expect("a code point");
    let dropped = [
        (0xad, 0xad),
        (0x34f, 0x34f),
        (0x61c, 0x61c),
        (0x17b4, 0x17b5),
        (0x180b, 0x180f),
        (0x200b, 0x200f),
        (0x202a, 0x202e),
        (0x2060, 0x206f),
        (0xfe00, 0xfe0f),
        (0xfeff, 0xfeff),
        (0xfff0, 0xfffb),
        (0x1bca0, 0x1bca3),
        (0x1d173, 0x1d17a),
        (0xe0000, 0xe0fff),
    ];
    let spaced = [(0x115f, 0x1160), (0x3164, 0x3164), (0xffa0, 0xffa0)];
    let ranges = dropped.iter().map(|range| (range, "ab", "dropped"));
    let rows = ranges.chain(spaced.iter().map(|range| (range, "a b", "made a space")));
    for (&(first, last), becomes, done) in rows {
        // Every code point, not the ends alone, so a gap opened inside a
        // range fails as a range made narrower does.
        for within in first..=last {
            assert_eq!(
                plain(format!("a{}b", letter(within)).as_bytes()),
                becomes,
                "U+{within:04X}, in U+{first:04X} to U+{last:04X}, wasn't {done}"
            );
        }
        for beside in [first - 1, last + 1] {
            let kept = letter(beside);
            let spelled = if kept.is_whitespace() {
                "a b".to_owned()
            } else {
                format!("a{kept}b")
            };
            assert_eq!(
                plain(format!("a{kept}b").as_bytes()),
                spelled,
                "U+{beside:04X}, beside U+{first:04X} to U+{last:04X}, was taken out"
            );
        }
    }
}
