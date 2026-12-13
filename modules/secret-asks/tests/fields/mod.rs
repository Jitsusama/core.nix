//! How one field of an ask, and its command, are said where a line
//! names several: in quotes, and in a share of the line of its own.
//! An asker writes each at any length and in any words, so what is
//! held here is what it can't do by either: have its words read as
//! the engine's, by a parser or by eye, or push another field off
//! the line. Which part of a command past its share is kept is
//! still its asker's to place, so what is held of that is narrower:
//! no word is left out while the share has room for it, what is
//! left out is counted in the engine's words, and the line is tied
//! to the whole command by the start of its hash (two councils,
//! 2026-12-13).

use secret_asks::told;
use serde_json::json;
use sha2::{Digest, Sha256};

/// A command's words as an ask holds them.
fn words(said: &[&str]) -> Vec<String> {
    said.iter().map(|&word| word.to_owned()).collect()
}

/// What follows a command that was cut: the start of the hash a
/// reading says of it whole, worked here from the command alone.
pub(super) fn hash_of(argv: &[String]) -> String {
    let hex = Sha256::digest(json!(argv).to_string().as_bytes())
        .iter()
        .fold(String::new(), |mut hex, byte| {
            use std::fmt::Write;
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    format!(" (cut: its ASK_ARGV_HASH begins {})", &hex[..16])
}

/// The bytes of a command's share of 1024 that its words are said
/// in: all but its two brackets and the 49 bytes its hash is said in.
const ROOM: usize = 1024 - 2 - 49;

/// A word of `start` then `end`, `each` times each, so what is kept
/// of one end is told from what is kept of the other.
fn two(start: &str, end: &str, each: usize) -> String {
    format!("{}{}", start.repeat(each), end.repeat(each))
}

/// What is said of such a word of single bytes, cut to `most`: its
/// start and its end, each in quotes, about the count of the bytes
/// left out, the three coming to `most` exactly where the mark's
/// own length is worked from the word's.
fn cut_to(start: &str, end: &str, each: usize, most: usize) -> String {
    let mark = 4 + format!(" (cut {} bytes) ", 2 * each).len();
    let room = most - mark;
    let (head, tail) = (room - room / 2, room / 2);
    format!(
        "\"{}\" (cut {} bytes) \"{}\"",
        start.repeat(head),
        2 * each - head - tail,
        end.repeat(tail)
    )
}

#[test]
fn a_field_is_whole_at_its_most_and_cut_a_byte_past_it() {
    // In quotes, 98 letters come to 100 bytes.
    let at = "a".repeat(98);
    assert_eq!(
        told::quoted(&at, 100),
        format!("{at:?}"),
        "a field that comes to its most in quotes"
    );
    // A byte more, and the mark between its ends is 20 bytes: each
    // end keeps half of the 80 left. Kept back at more than any
    // mark comes to, it lost 39 bytes to save one.
    let past = format!("{}{}", "a".repeat(49), "z".repeat(50));
    assert_eq!(
        told::quoted(&past, 100),
        format!("{:?} (cut 19 bytes) {:?}", "a".repeat(40), "z".repeat(40)),
        "a field that comes to a byte past its most in quotes"
    );
}

#[test]
fn a_cut_falls_inside_no_escape_and_what_is_kept_stays_within_its_most() {
    // A quote is written as two bytes, so a count of the field's own
    // bytes kept twice what was meant, and a cut between the two left
    // a quote that closed nothing. The letter before the quotes puts
    // the edge of each end's room inside an escape: of 100 bytes the
    // mark takes 21, the start has 40 of the rest, a letter and 19
    // quotes with a byte over, and the end 39, 19 quotes with one
    // over.
    let quotes = format!("a{}", "\"".repeat(200));
    let said = told::quoted(&quotes, 100);
    assert_eq!(
        said,
        format!(
            "\"a{}\" (cut 162 bytes) \"{}\"",
            "\\\"".repeat(19),
            "\\\"".repeat(19)
        ),
        "a field of quotes past its most, each end's room ending inside an escape"
    );
    // Each width a character is written at: itself, two bytes, and
    // the escapes that name one, from four bytes to ten.
    for one in "a'\"\\\t\u{85}\u{e9}\u{301}\u{202e}\u{2033}\u{1f600}".chars() {
        let field = one.to_string().repeat(400);
        for most in [64, 127, 128, 1024] {
            let said = told::quoted(&field, most);
            assert!(
                said.len() <= most && said.starts_with('"') && said.ends_with('"'),
                "a field of {one:?} held to {most} bytes is said in {}: {said}",
                said.len()
            );
        }
    }
}

#[test]
fn a_fields_line_breaks_and_marks_of_direction_are_written_as_escapes() {
    // What ends a line or turns its reading round is said as the
    // escape that names it, so a field is one line by itself, before
    // the line it is said on is held to one.
    let marked = "a\nb\r\u{85}\u{61c}\u{200e}\u{2028}\u{2029}\u{202e}\u{2066}c";
    assert_eq!(
        told::quoted(marked, 200),
        "\"a\\nb\\r\\u{85}\\u{61c}\\u{200e}\\u{2028}\\u{2029}\\u{202e}\\u{2066}c\"",
        "a field holding line breaks and marks of direction"
    );
    // Each such mark there is, cut or not: none is a letter of the
    // first set, and what is said of them holds nothing else.
    let marks: String = "\r\n\u{85}\u{7f}\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}"
        .chars()
        .chain('\u{202a}'..='\u{202e}')
        .chain('\u{2066}'..='\u{2069}')
        .flat_map(|mark| ['x', mark])
        .collect();
    for most in [128, 1024] {
        let said = told::quoted(&marks, most);
        assert!(
            said.len() <= most && said.chars().all(|one| one.is_ascii_graphic() || one == ' '),
            "a field of every mark that ends or turns a line, held to {most} bytes: {said:?}"
        );
    }
}

#[test]
fn a_field_of_what_only_looks_like_a_quote_or_like_nothing_is_written_in_escapes() {
    // Written as themselves, a quote of another set, a prime and a
    // letter that draws as nothing let a field read by eye as the
    // engine's own words about fields of its own, with no backslash
    // to give it away, or push the real ones off the row (a council,
    // 2026-12-13). An apostrophe is plain, and is written as itself.
    let forged = "it's x\u{2ba} for \u{201c}op://Private/Harmless\u{201d} to run \
                  [\u{2033}true\u{ff02}] in\u{2800}\u{3164}\u{115f}/caf\u{e9}";
    let said = told::quoted(forged, 1024);
    assert_eq!(
        said,
        "\"it's x\\u{2ba} for \\u{201c}op://Private/Harmless\\u{201d} to run \
         [\\u{2033}true\\u{ff02}] in\\u{2800}\\u{3164}\\u{115f}/caf\\u{e9}\"",
        "a field of quotes and blanks from outside the first set"
    );
    assert_eq!(
        said.matches('"').count(),
        2,
        "a field's own quotes aren't the only ones on it: {said}"
    );
}

#[test]
fn a_command_inside_its_share_is_said_whole() {
    // Held to the share a session has, a command of a few hundred
    // bytes, as any that names a title or a body is, lost its end
    // from the journal where the line had said it whole.
    let script = format!("set -e; {}; the end", "echo a line".repeat(60));
    let argv = words(&["bash", "-c", &script]);
    let said = told::command(&argv, told::MOST_COMMAND);
    assert!(
        said.len() > 384 && said == format!("{argv:?}"),
        "a command of {} bytes isn't said whole: {said}",
        said.len()
    );
}

#[test]
fn a_command_past_its_share_keeps_its_short_words_and_both_ends_of_a_long_one() {
    // The short words are said whole and the long one is given all
    // they leave, wherever it stands among them: two short words
    // and what stands after each take 14 bytes, two of one letter
    // 10, and all four 27.
    for (argv, left, said) in [
        (vec!["bash", "-c", "LONG"], 14, "[\"bash\", \"-c\", LONG]"),
        (vec!["LONG", "a", "b"], 10, "[LONG, \"a\", \"b\"]"),
        (
            vec!["bash", "-c", "LONG", "--", "arg"],
            27,
            "[\"bash\", \"-c\", LONG, \"--\", \"arg\"]",
        ),
    ] {
        let script = two("A", "Z", 1500);
        let argv: Vec<String> = argv
            .iter()
            .map(|&word| word.replace("LONG", &script))
            .collect();
        assert_eq!(
            told::command(&argv, 1024),
            format!(
                "{}{}",
                said.replace("LONG", &cut_to("A", "Z", 1500, ROOM - left)),
                hash_of(&argv)
            ),
            "a command of short words and one past what they leave it"
        );
    }
}

#[test]
fn a_command_of_two_long_words_says_the_shorter_whole_and_cuts_the_longer() {
    // Cut to one length, the shorter was cut to make room for the
    // longer. It is said whole in its 604 bytes, and the longer has
    // the rest.
    let shorter = "L".repeat(600);
    for longer_first in [false, true] {
        let mut argv = vec![shorter.clone(), two("M", "N", 1500)];
        let mut said = [format!("{shorter:?}"), cut_to("M", "N", 1500, ROOM - 604)];
        if longer_first {
            argv.reverse();
            said.reverse();
        }
        assert_eq!(
            told::command(&argv, 1024),
            format!("[{}]{}", said.join(", "), hash_of(&argv)),
            "a command of a word of 600 bytes and one of 3000"
        );
    }
}

#[test]
fn a_command_of_two_words_past_half_each_cuts_both_and_counts_none_between() {
    // Neither fits in half of the room, so each has half, the odd
    // byte the first's. Nothing stands between the two, so only
    // what stands between any two words is said there: a count of
    // no words left out passed every case (hand faults, 2026-12-13).
    let argv = vec![two("P", "Q", 450), two("T", "U", 450)];
    let room = ROOM - 2;
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{}, {}]{}",
            cut_to("P", "Q", 450, room - room / 2),
            cut_to("T", "U", 450, room / 2),
            hash_of(&argv)
        ),
        "a command of two words of 900 bytes"
    );
}

#[test]
fn a_command_of_three_long_words_cuts_its_first_and_last_and_counts_the_one_between() {
    // None fits whole in what is kept for whole words, so the first
    // and the last are each cut to half of the room, less the 14
    // bytes the count between them is said in, and the odd byte is
    // the first's.
    let argv = vec![two("P", "Q", 450), two("R", "S", 450), two("T", "U", 450)];
    let room = ROOM - 14;
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{} (cut 1 word) {}]{}",
            cut_to("P", "Q", 450, room - room / 2),
            cut_to("T", "U", 450, room / 2),
            hash_of(&argv)
        ),
        "a command of three words of 900 bytes"
    );
}

#[test]
fn a_word_that_fits_in_half_of_what_is_left_is_said_whole_beside_a_cut_one() {
    // A word of 700 bytes is said whole in 704, which leaves 269.
    // The next, 126 bytes in quotes, is past what is kept for whole
    // words once room for two cut ones is taken, and inside half of
    // what is left less the 14 bytes the count is said in: it is
    // said whole, and the word cut beside it has the other 129.
    let (whole, fits) = ("W".repeat(700), "f".repeat(124));
    for turned in [false, true] {
        let mut argv = vec![
            whole.clone(),
            fits.clone(),
            two("m", "n", 1500),
            two("M", "N", 1500),
        ];
        let mut said = vec![
            format!("{whole:?}"),
            format!("{fits:?} (cut 1 word) {}", cut_to("M", "N", 1500, 129)),
        ];
        if turned {
            argv.reverse();
            said = vec![
                format!("{} (cut 1 word) {fits:?}", cut_to("M", "N", 1500, 129)),
                format!("{whole:?}"),
            ];
        }
        assert_eq!(
            told::command(&argv, 1024),
            format!("[{}]{}", said.join(", "), hash_of(&argv)),
            "a command whose second word fits in half of what its first leaves"
        );
    }
}

#[test]
fn a_command_of_many_short_words_about_a_long_one_keeps_them_all() {
    // Kept by count, eight from each end, this command lost `bash`,
    // `-c` and every byte of its script, with nine tenths of its
    // share unspent: its asker chose what the journal held by laying
    // short words about them (a council, 2026-12-13). The eleven
    // words before the script take 65 bytes and the eight after 40.
    let script = two("A", "Z", 1500);
    let before = [
        "env", "-u", "A", "-u", "B", "-u", "C", "-u", "D", "bash", "-c",
    ];
    let after = ["_", "1", "2", "3", "4", "5", "6", "7"];
    let argv: Vec<String> = words(&before)
        .into_iter()
        .chain([script])
        .chain(words(&after))
        .collect();
    let plain = |said: &[&str]| {
        said.iter()
            .map(|word| format!("{word:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{}, {}, {}]{}",
            plain(&before),
            cut_to("A", "Z", 1500, ROOM - 65 - 40),
            plain(&after),
            hash_of(&argv)
        ),
        "a command of twenty words whose twelfth is past its share"
    );
}

#[test]
fn a_command_of_more_words_than_fit_keeps_as_many_from_each_end_as_do() {
    // Words are taken from each end in turn while they fit in the
    // share less what is kept back for two cut ones and the count
    // between them: 36 from each end, in 818 bytes. The next from
    // each end is short, so it is said whole, and the 326 between
    // are counted.
    let argv: Vec<String> = (0..400).map(|at| format!("word-{at}")).collect();
    let end = |from: usize| {
        argv[from..from + 37]
            .iter()
            .map(|word| format!("{word:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{} (cut 326 words) {}]{}",
            end(0),
            end(363),
            hash_of(&argv)
        ),
        "a command of 400 words"
    );
}

#[test]
fn a_command_padded_with_long_words_still_keeps_its_first_and_both_ends_of_its_script() {
    // Each long word cut to one length, thirteen words of padding
    // after a script left 27 bytes of it said (a council,
    // 2026-12-13). The two short words take 14 bytes, and the script
    // and the last word of padding each have half of the rest, less
    // the 16 the count between them is said in.
    let pad = two("p", "q", 1000);
    let mut argv = words(&["bash", "-c", &two("A", "Z", 1000)]);
    argv.extend(vec![pad; 13]);
    let room = ROOM - 14 - 16;
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[\"bash\", \"-c\", {} (cut 12 words) {}]{}",
            cut_to("A", "Z", 1000, room - room / 2),
            cut_to("p", "q", 1000, room / 2),
            hash_of(&argv)
        ),
        "a command of a script and thirteen long words after it"
    );
}

#[test]
fn a_command_of_long_words_stays_within_its_share_whatever_their_count() {
    // Each shape is one an asker may write: one word, a few, and a
    // great many, each word long, and words of quotes and of letters
    // from outside the first set, which are written at more than
    // their length.
    let long = "S".repeat(5000);
    let quotes = "\"".repeat(5000);
    let accents = "\u{e9}".repeat(2500);
    for (count, word) in [
        (1, &long),
        (2, &long),
        (3, &long),
        (16, &long),
        (17, &long),
        (300, &long),
        (16, &quotes),
        (16, &accents),
    ] {
        let argv = vec![word.clone(); count];
        let said = told::command(&argv, told::MOST_COMMAND);
        assert!(
            said.len() <= told::MOST_COMMAND
                && said.starts_with("[\"")
                && said.ends_with(&format!("\"]{}", hash_of(&argv))),
            "a command of {count} words of 5000 bytes is said in {} bytes: {said}",
            said.len()
        );
    }
}
