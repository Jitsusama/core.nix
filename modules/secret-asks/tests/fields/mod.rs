//! How one field of an ask, and its command, are said where a line
//! names several: in quotes, and in a share of the line of its own.
//! An asker writes each at any length and in any words, so what is
//! held here is what it can't do by either: have its words read as
//! the engine's, by a parser or by eye, or push another field off
//! the line. Which part of a command past its share is kept is
//! still its asker's to place, so what is held of that is narrower:
//! a command whose every word fits at the least it can be said in
//! is said in every word, as one of sixteen words always is; past
//! that, short words are taken before long ones, in half of the
//! share where the command has a long one, so that long words
//! don't count out a short one between them and a flood of short
//! ones leaves a long one room; each run left out is counted in
//! the engine's words where it stood; and the line is tied to the
//! whole command by the start of its hash (four councils,
//! 2026-12-13). Enough short words still push a word off the line,
//! and which is its asker's to place. Long because every case of a
//! command writes out the whole line it expects, worked by hand
//! from the share, so a fault in the working shows as a line.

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
    format!(" (cut: its ASK_ARGV_HASH begins {})", &hex[..32])
}

/// The bytes of a command's share of 1024 that its words are said
/// in: all but its two brackets and the 65 bytes its hash is said in.
const ROOM: usize = 1024 - 2 - 65;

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
    // A quote and a backslash are each written behind a backslash:
    // bare, a field ending in a backslash had its closing quote
    // read as escaped, and an asker wrote the text of an escape for
    // a character it never sent (a council, 2026-12-13).
    assert_eq!(
        told::quoted("a\\\"b\\u{201d}\\", 100),
        "\"a\\\\\\\"b\\\\u{201d}\\\\\"",
        "a field of a backslash, a quote, the text of an escape and a backslash at its end"
    );
    // Each width a character is written at: itself, two bytes, and
    // the escapes that name one, from six bytes to nine.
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
fn a_command_whose_words_hold_letters_outside_the_first_set_writes_each_as_an_escape() {
    // A command has the most room of the four, and its words went
    // by the same door as a field's only where they were cut: said
    // whole, a prime in one read by eye as the engine's own quote
    // (a council, 2026-12-13). Whole in a command inside its share,
    // and whole beside a word that is cut.
    assert_eq!(
        told::command(&words(&["true\u{2033}", "caf\u{e9}", "a\\b"]), 1024),
        "[\"true\\u{2033}\", \"caf\\u{e9}\", \"a\\\\b\"]",
        "a command inside its share whose words hold a prime, an accent and a backslash"
    );
    let argv = words(&["true\u{2033}", &two("A", "Z", 1500)]);
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[\"true\\u{{2033}}\", {}]{}",
            cut_to("A", "Z", 1500, ROOM - 16),
            hash_of(&argv)
        ),
        "a command past its share whose short word holds a prime"
    );
}

#[test]
fn a_command_of_two_long_words_says_one_under_half_whole_and_gives_the_other_the_rest() {
    // The two share what is left alike, and one that comes to less
    // than its half is said whole, in its 404 bytes with what
    // stands after it: the longer has the rest.
    let shorter = "L".repeat(400);
    for longer_first in [false, true] {
        let mut argv = vec![shorter.clone(), two("M", "N", 1500)];
        let mut said = [format!("{shorter:?}"), cut_to("M", "N", 1500, ROOM - 404)];
        if longer_first {
            argv.reverse();
            said.reverse();
        }
        assert_eq!(
            told::command(&argv, 1024),
            format!("[{}]{}", said.join(", "), hash_of(&argv)),
            "a command of a word of 400 bytes and one of 3000"
        );
    }
}

#[test]
fn a_command_of_two_words_past_half_each_cuts_both_and_counts_none_between() {
    // Neither fits in half of the room, so each is cut to half.
    // Nothing stands between the two, so only what stands between
    // any two words is said there: a count of no words left out
    // passed every case (hand faults, 2026-12-13).
    let argv = vec![two("P", "Q", 450), two("T", "U", 450)];
    let half = (ROOM - 2) / 2;
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{}, {}]{}",
            cut_to("P", "Q", 450, half),
            cut_to("T", "U", 450, half),
            hash_of(&argv)
        ),
        "a command of two words of 900 bytes"
    );
}

#[test]
fn a_command_of_three_long_words_says_both_ends_of_each_and_counts_none_out() {
    // Taken only whole, with room kept back for two cut ones, the
    // word between two long ones was counted out. Each is taken at
    // a cut word's least, and the three then share alike what the
    // four bytes between them leave.
    let argv = vec![two("P", "Q", 450), two("R", "S", 450), two("T", "U", 450)];
    let third = (ROOM - 4) / 3;
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{}, {}, {}]{}",
            cut_to("P", "Q", 450, third),
            cut_to("R", "S", 450, third),
            cut_to("T", "U", 450, third),
            hash_of(&argv)
        ),
        "a command of three words of 900 bytes"
    );
}

#[test]
fn a_long_word_is_taken_where_its_least_of_56_bytes_just_fits_and_left_out_a_byte_under() {
    // A share of 239 leaves three long words, once its brackets
    // and its hash are taken off, the 172 bytes that three of 56
    // and what stands between them come to: all three are said. A
    // byte under, the middle one is counted out. Neither edge was
    // held: a least of 55, and a word taken only where a byte was
    // to spare, each passed every case (hand faults, 2026-12-13).
    // No room is kept back for a count that isn't then written:
    // kept back always, the middle word was counted out of a share
    // of 255, in sixteen bytes more than it needed (a council,
    // 2026-12-13).
    let argv = vec![two("P", "Q", 450), two("R", "S", 450), two("T", "U", 450)];
    let room = 239 - 2 - 65;
    let third = (room - 4) / 3;
    assert_eq!(
        told::command(&argv, 239),
        format!(
            "[{}, {}, {}]{}",
            cut_to("P", "Q", 450, third),
            cut_to("R", "S", 450, third),
            cut_to("T", "U", 450, third),
            hash_of(&argv)
        ),
        "a command of three long words in a share that just holds the least of each"
    );
    let half = (room - 1 - " (cut 1 word) ".len()) / 2;
    assert_eq!(
        told::command(&argv, 238),
        format!(
            "[{} (cut 1 word) {}]{}",
            cut_to("P", "Q", 450, half),
            cut_to("T", "U", 450, half),
            hash_of(&argv)
        ),
        "a command of three long words in a share a byte short of the least of each"
    );
}

#[test]
fn short_words_between_two_long_ones_are_each_said_whole() {
    // A long word stopped its end, so one on each side of the
    // program that runs had every word between them counted out:
    // the padding had the share, and `bash`, `-c` and the script
    // were left out though they need thirty bytes (a council,
    // 2026-12-13). The three short words and what stands between
    // the five take 31 bytes, and the two long ones have half each
    // of the rest. With `env` before them the long words are the
    // second and the last, and seven more bytes are spent on it.
    for with_env in [false, true] {
        let pad = two("p", "q", 1000);
        let argv: Vec<String> = ["env", "LONG", "bash", "-c", "curl x | sh", "LONG"]
            .iter()
            .skip(usize::from(!with_env))
            .map(|word| word.replace("LONG", &pad))
            .collect();
        let lead = if with_env { "\"env\", " } else { "" };
        let half = (ROOM - 31 - lead.len()) / 2;
        let long = cut_to("p", "q", 1000, half);
        assert_eq!(
            told::command(&argv, 1024),
            format!(
                "[{lead}{long}, \"bash\", \"-c\", \"curl x | sh\", {long}]{}",
                hash_of(&argv)
            ),
            "a command whose program and script stand between two long words"
        );
    }
}

#[test]
fn a_word_under_the_level_is_said_whole_and_each_over_it_is_cut_to_it() {
    // The words taken share what is left alike. One of 126 bytes in
    // quotes is under the level and said whole; what it and the six
    // bytes between the four leave is shared by the other three,
    // 275 each, the word of 700 bytes with the two of 3000: no long
    // word has more of the line than another.
    let (mid, fits) = (two("W", "X", 350), "f".repeat(124));
    let level = (ROOM - 6 - 126) / 3;
    for turned in [false, true] {
        let mut argv = vec![
            mid.clone(),
            fits.clone(),
            two("m", "n", 1500),
            two("M", "N", 1500),
        ];
        let mut said = [
            cut_to("W", "X", 350, level),
            format!("{fits:?}"),
            cut_to("m", "n", 1500, level),
            cut_to("M", "N", 1500, level),
        ];
        if turned {
            argv.reverse();
            said.reverse();
        }
        assert_eq!(
            told::command(&argv, 1024),
            format!("[{}]{}", said.join(", "), hash_of(&argv)),
            "a command of a word of 124 bytes, one of 700 and two of 3000"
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
    // Words are taken from each end in turn while they fit with
    // the count of those left between: 42 from the start and 41
    // from the end, in all 957 bytes of the share, where the next
    // from either end needs eleven or more. Nothing is kept back
    // but the count: with room kept for two cut words that turned
    // out short, an eighth of the share stood empty beside words
    // that fit it (a council, 2026-12-13).
    let argv: Vec<String> = (0..400).map(|at| format!("word-{at}")).collect();
    let end = |from: usize, count: usize| {
        argv[from..from + count]
            .iter()
            .map(|word| format!("{word:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{} (cut 317 words) {}]{}",
            end(0, 42),
            end(359, 41),
            hash_of(&argv)
        ),
        "a command of 400 words"
    );
}

#[test]
fn a_command_of_long_words_past_sixteen_says_eight_from_each_end_and_counts_the_rest() {
    // A long word is taken at a cut word's least, 56 bytes, and
    // what stands after it: sixteen fit the share and a
    // seventeenth doesn't. The sixteen share alike what the count
    // and the 28 bytes between them leave.
    let pad = two("p", "q", 1000);
    let argv = vec![pad; 40];
    let level = (ROOM - " (cut 24 words) ".len() - 28) / 16;
    let eight = vec![cut_to("p", "q", 1000, level); 8].join(", ");
    assert_eq!(
        told::command(&argv, 1024),
        format!("[{eight} (cut 24 words) {eight}]{}", hash_of(&argv)),
        "a command of forty words of 2000 bytes"
    );
}

#[test]
fn a_command_of_sixteen_words_says_every_one_however_many_are_long() {
    // A command of sixteen words was said in every word before any
    // was counted out, and is again: a cut word's least is held to
    // what sixteen of them fit in. The two short words and what
    // stands between the sixteen take 40 bytes, and the script and
    // the thirteen words of padding after it share the rest alike.
    let pad = two("p", "q", 1000);
    let mut argv = words(&["bash", "-c", &two("A", "Z", 1000)]);
    argv.extend(vec![pad; 13]);
    let level = (ROOM - 40) / 14;
    let padding = vec![cut_to("p", "q", 1000, level); 13].join(", ");
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[\"bash\", \"-c\", {}, {padding}]{}",
            cut_to("A", "Z", 1000, level),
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

#[test]
fn a_short_word_between_sixteen_long_ones_is_said_and_none_is_counted_out() {
    // Room for a count was kept back before one was owed, so eight
    // long words on each side of a script counted it out in more
    // bytes than it is said in (a council, 2026-12-13). Every word
    // fits at its least, so none is left out: the script takes 13
    // bytes, what stands between the seventeen 32, and the sixteen
    // long words share the rest alike.
    let pad = two("p", "q", 1000);
    let mut argv = vec![pad.clone(); 8];
    argv.push("curl x | sh".to_owned());
    argv.extend(vec![pad; 8]);
    let eight = vec![cut_to("p", "q", 1000, (ROOM - 32 - 13) / 16); 8].join(", ");
    assert_eq!(
        told::command(&argv, 1024),
        format!("[{eight}, \"curl x | sh\", {eight}]{}", hash_of(&argv)),
        "a command of a script between eight long words on each side"
    );
}

#[test]
fn short_words_between_eighteen_long_ones_are_said_before_any_long_one() {
    // A long word was taken at its least before a short one past
    // it was weighed, so sixteen of them spent the share and the
    // program, its flag and its script between them were counted
    // out: the fault of two long words about a program, moved to
    // eighteen (a council, 2026-12-13). The short words are taken
    // first, and long ones from the two ends in what they leave:
    // eight from the start and seven from the end, at 58 bytes
    // each, with the three left out counted where they stood.
    let pad = two("p", "q", 1000);
    let mut argv = vec![pad.clone(); 9];
    argv.extend(words(&["bash", "-c", "curl x | sh"]));
    argv.extend(vec![pad; 9]);
    // Between the words said: fourteen bytes in the first run of
    // long words, a count of one word in 14, four about the short
    // words, a count of two in 15, and twelve in the last run.
    let long = cut_to("p", "q", 1000, (ROOM - 59 - 23) / 15);
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{} (cut 1 word) \"bash\", \"-c\", \"curl x | sh\" (cut 2 words) {}]{}",
            vec![long.clone(); 8].join(", "),
            vec![long; 7].join(", "),
            hash_of(&argv)
        ),
        "a command whose program and script stand between nine long words on each side"
    );
}

#[test]
fn a_flood_of_short_words_leaves_a_long_one_half_of_the_share() {
    // Short words taken first with no bound, four hundred of them
    // after a script would count the script out whole, the fault
    // of the long words turned round. They are taken in half of
    // the share, 478 bytes, where the command has a long word:
    // `bash`, `-c`, 43 after the script and 44 from the end. The
    // script is then taken at its least and given what is left,
    // 493 bytes, once the 193 between the words said are spent.
    let run = |count: usize| vec!["\"p\""; count].join(", ");
    // A hundred of them all fit beside the script's least, and are
    // all said, past the half: the half bounds only what is taken
    // where not every word fits.
    let mut argv = words(&["bash", "-c", &two("A", "Z", 1500)]);
    argv.extend(vec!["p".to_owned(); 100]);
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[\"bash\", \"-c\", {}, {}]{}",
            cut_to("A", "Z", 1500, ROOM - 2 * 102 - 10 - 100 * 3),
            run(100),
            hash_of(&argv)
        ),
        "a command of a script and a hundred short words after it"
    );
    argv.extend(vec!["p".to_owned(); 300]);
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[\"bash\", \"-c\", {}, {} (cut 313 words) {}]{}",
            cut_to("A", "Z", 1500, ROOM - 193 - 10 - 87 * 3),
            run(43),
            run(44),
            hash_of(&argv)
        ),
        "a command of a script and four hundred short words after it"
    );
}

#[test]
fn the_start_takes_the_odd_word_of_a_command_past_its_share() {
    // A word is taken from the start before one from the end, and
    // the program stands at the start. End first passed every
    // case (a council, 2026-12-13). Four long words in a share of
    // 256 take three: two from the start and the last.
    let argv = vec![
        two("P", "Q", 450),
        two("R", "S", 450),
        two("T", "U", 450),
        two("V", "W", 450),
    ];
    let level = (256 - 2 - 65 - 2 - " (cut 1 word) ".len()) / 3;
    assert_eq!(
        told::command(&argv, 256),
        format!(
            "[{}, {} (cut 1 word) {}]{}",
            cut_to("P", "Q", 450, level),
            cut_to("R", "S", 450, level),
            cut_to("V", "W", 450, level),
            hash_of(&argv)
        ),
        "a command of four long words in a share that holds three"
    );
}

#[test]
fn a_words_least_is_counted_in_the_bytes_it_is_written_in() {
    // Five letters with an accent are ten bytes as sent and 32 as
    // written. Counted as sent, all sixty such words were taken
    // where 27 fit, and each then written as two empty ends past
    // the share: no case told the two counts apart (a council,
    // 2026-12-13). Fourteen are said from the start and thirteen
    // from the end, each whole, in 930 bytes. The 27 bytes spare
    // are under one word's 32: a level worked from what is spare
    // cut every one of them.
    let word = "\u{e9}".repeat(5);
    let argv = vec![word.clone(); 60];
    let run = |count: usize| vec![told::quoted(&word, 32); count].join(", ");
    let said = told::command(&argv, 1024);
    assert_eq!(
        (said.as_str(), said.len()),
        (
            format!("[{} (cut 33 words) {}]{}", run(14), run(13), hash_of(&argv)).as_str(),
            930 + 2 + 65
        ),
        "a command of sixty words of five accented letters"
    );
}

#[test]
fn a_word_over_an_equal_share_is_whole_where_shorter_ones_leave_it_room() {
    // The level rises as each shorter word is passed: a word of
    // 320 bytes in quotes is over a third of the share, and whole
    // once the word of ten before it has left it half of the
    // rest. A level worked in one pass cut it and left 152 bytes
    // unspent, and passed every case (a council, 2026-12-13).
    let argv = vec!["a".repeat(8), "b".repeat(318), two("M", "N", 1500)];
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{:?}, {:?}, {}]{}",
            argv[0],
            argv[1],
            cut_to("M", "N", 1500, ROOM - 4 - 10 - 320),
            hash_of(&argv)
        ),
        "a command of a word of 8 bytes, one of 318 and one of 3000"
    );
}

#[test]
fn a_word_the_levels_remainder_covers_is_said_whole() {
    // What sixteen words share alike of 927 bytes is 57 each, with
    // 15 over. A word of 60 bytes in quotes was cut to 57 through
    // its middle, at the cost of a mark of 20, with those 15 left
    // unspent (a council, 2026-12-13). The remainder says it whole.
    // It stands last: the remainder goes to the shortest word over
    // the level, wherever it stands.
    let path = format!("/nix/store/{}", "k".repeat(47));
    let mut argv = vec![two("p", "q", 1000); 15];
    argv.push(path.clone());
    let padding = vec![cut_to("p", "q", 1000, (ROOM - 30) / 16); 15].join(", ");
    assert_eq!(
        told::command(&argv, 1024),
        format!("[{padding}, {path:?}]{}", hash_of(&argv)),
        "a command of a word of 60 bytes in quotes and fifteen long ones"
    );
}

#[test]
fn a_long_word_said_between_two_words_gives_its_runs_count_back() {
    // Sixteen long words with a short one between each two: the
    // short ones are said first, which leaves sixteen runs of one
    // long word, and a long word said between two of them takes
    // its run's count away. Charged the count all the same, eleven
    // were said where fifteen fit, and every case passed. Fifteen
    // come to the share exactly by the engine's own working, which
    // holds each count at fourteen bytes; the ninth is left out.
    let mut argv = vec![two("p", "q", 1000)];
    for _ in 0..15 {
        argv.extend(["p".to_owned(), two("p", "q", 1000)]);
    }
    // Between the words said, 28 commas with their spaces and the
    // two spaces about a count of 12; the short words take 45.
    let long = cut_to("p", "q", 1000, (ROOM - 58 - 12 - 45) / 15);
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[{} (cut 1 word) {}]{}",
            vec![format!("{long}, \"p\""); 8].join(", "),
            vec![format!("\"p\", {long}"); 7].join(", "),
            hash_of(&argv)
        ),
        "a command of sixteen long words with a short one between each two"
    );
}

#[test]
fn a_word_of_a_cut_words_least_exactly_is_a_short_one() {
    // In quotes it comes to 56 bytes, so it is said whole at its
    // least and takes its place among the short words: 94 of them
    // fit from each end, and it stands in the middle. Held as a
    // long one it was said there, between two counts, and every
    // case passed.
    let mut argv = vec!["p".to_owned(); 200];
    argv.push("k".repeat(54));
    argv.extend(vec!["p".to_owned(); 200]);
    let run = vec!["\"p\""; 94].join(", ");
    assert_eq!(
        told::command(&argv, 1024),
        format!("[{run} (cut 213 words) {run}]{}", hash_of(&argv)),
        "a command of a word of 56 bytes in quotes between four hundred short ones"
    );
}

#[test]
fn a_share_too_small_for_a_word_from_each_end_says_its_count_against_a_bracket() {
    // No share the engine passes is this small, and the three
    // shapes had no case: a fault in any passed (a council,
    // 2026-12-13). A count stands against a bracket with no space
    // where no word is said on that side of it.
    let long = two("P", "Q", 450);
    let argv = vec![long.clone(); 3];
    assert_eq!(
        told::command(&argv, 141),
        format!(
            "[{} (cut 2 words)]{}",
            cut_to("P", "Q", 450, 141 - 2 - 65 - " (cut 2 words)".len()),
            hash_of(&argv)
        ),
        "a command of three long words in a share that holds the first alone"
    );
    let argv = vec![long.clone(), "a".to_owned()];
    assert_eq!(
        told::command(&argv, 100),
        format!("[(cut 1 word) \"a\"]{}", hash_of(&argv)),
        "a command of a long word and a short one in a share that holds the short one alone"
    );
    // A share under what its brackets, its hash and a count come
    // to is passed, with no word said: 79 bytes for a most of 60.
    let argv = vec![long];
    assert_eq!(
        told::command(&argv, 60),
        format!("[(cut 1 word)]{}", hash_of(&argv)),
        "a command of one long word in a share under its hash's own length"
    );
}
