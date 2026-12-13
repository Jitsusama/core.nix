//! How one field of an ask, and its command, are said where a line
//! names several: in quotes, and in a share of the line of its own.
//! An asker writes each at any length and in any words, so what is
//! held here is what it can't do by either: have its words read as
//! the engine's, push another field off the line, or choose which
//! part of a long command is kept (a council, 2026-12-13).

use secret_asks::told;

/// A command's words as an ask holds them.
fn words(said: &[&str]) -> Vec<String> {
    said.iter().map(|&word| word.to_owned()).collect()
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
    // A byte more, and each end keeps half of the 60 bytes its most
    // leaves once a mark's worth is taken.
    let past = format!("{}{}", "a".repeat(49), "z".repeat(50));
    assert_eq!(
        told::quoted(&past, 100),
        format!("{:?} (cut 39 bytes) {:?}", "a".repeat(30), "z".repeat(30)),
        "a field that comes to a byte past its most in quotes"
    );
}

#[test]
fn a_cut_falls_inside_no_escape_and_what_is_kept_stays_within_its_most() {
    // A quote is written as two bytes, so a count of the field's own
    // bytes kept twice what was meant, and a cut between the two left
    // a quote that closed nothing.
    let quotes = "\"".repeat(200);
    let said = told::quoted(&quotes, 100);
    assert_eq!(
        said,
        format!(
            "{:?} (cut 170 bytes) {:?}",
            "\"".repeat(15),
            "\"".repeat(15)
        ),
        "a field of quotes past its most"
    );
    assert!(
        said.len() <= 100,
        "a field of quotes held to 100 bytes is said in {}",
        said.len()
    );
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
            said.chars().all(|one| one.is_ascii_graphic() || one == ' '),
            "a field of every mark that ends or turns a line, held to {most} bytes: {said:?}"
        );
    }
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
    // The short words are said whole and the long one is given what
    // they leave: of 1024 bytes, eight go on brackets and what stands
    // between three words, a mark's worth is kept back, and the two
    // short words take ten.
    let script = format!("{}{}", "A".repeat(1500), "Z".repeat(1500));
    let argv = words(&["bash", "-c", &script]);
    let most = 1024 - 8 - 40 - 10;
    let room = most - 40;
    let (head, tail) = (room - room / 2, room / 2);
    assert_eq!(
        told::command(&argv, 1024),
        format!(
            "[\"bash\", \"-c\", {:?} (cut {} bytes) {:?}]",
            "A".repeat(head),
            3000 - head - tail,
            "Z".repeat(tail)
        ),
        "a command whose last word is past what the others leave it"
    );
}

#[test]
fn a_command_of_many_words_keeps_eight_from_each_end_and_counts_the_rest() {
    let argv: Vec<String> = (0..400).map(|at| format!("word-{at}")).collect();
    let end = |from: usize| {
        argv[from..from + 8]
            .iter()
            .map(|word| format!("{word:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    assert_eq!(
        told::command(&argv, 1024),
        format!("[{} (cut 384 words) {}]", end(0), end(392)),
        "a command of 400 words"
    );
    // One word more than the two ends keep is one word left out,
    // and said as one.
    let argv: Vec<String> = (0..17)
        .map(|at| format!("word-{at}-{}", "x".repeat(80)))
        .collect();
    let said = told::command(&argv, 1024);
    assert!(
        said.len() <= 1024
            && said.contains("\" (cut 1 word) \"")
            && said.starts_with("[\"word-0-")
            && said.ends_with("x\"]"),
        "a command of 17 long words, held to 1024 bytes: {said}"
    );
}

#[test]
fn a_command_of_long_words_stays_within_its_share_whatever_their_count() {
    // Each shape is one an asker may write: one word, as many as are
    // kept from both ends, one more than that, and a great many, each
    // word long, and words of quotes alone, which are written at
    // twice their length.
    let long = "S".repeat(5000);
    let quotes = "\"".repeat(5000);
    for (count, word) in [
        (1, &long),
        (16, &long),
        (17, &long),
        (300, &long),
        (16, &quotes),
    ] {
        let argv = vec![word.clone(); count];
        let said = told::command(&argv, told::MOST_COMMAND);
        assert!(
            said.len() <= told::MOST_COMMAND && said.starts_with('[') && said.ends_with(']'),
            "a command of {count} words of 5000 bytes is said in {} bytes: {said}",
            said.len()
        );
    }
}
