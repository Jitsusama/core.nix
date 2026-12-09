//! The record's lines set again to a terminal's width. The machine that
//! keeps the record wraps it at a hundred columns, wider than many
//! terminals, so what it wrapped is put back together and set to the
//! room, each line at the inset it was written at.
//!
//! The record is plain text, so what was one line there is read from its
//! shape: a line carries on the one before it where that one was wrapped,
//! which is where the next line's first word would have run it past the
//! hundredth column, and it sits at the inset a carried-on line has, two
//! cells further in under a line that opens with a dash. A line that
//! holds two spaces together is a row, a name and what's beside it, and
//! is left as written where it fits. Read so, a record whose words are
//! set a hundred columns wide comes back as it was written.
//!
//! A shape can't say everything. Two paragraphs written back to back,
//! the first's last line nearly full, look like one wrapped paragraph;
//! so a line under one that ends a sentence opens a line of its own,
//! which at worst leaves a short line where one sentence ran on. No
//! reading of the shape drops a word: a word wider than its line is
//! broken across lines rather than cut to fit, and the test below holds
//! every letter of the record at every width. One mark does go: a dot
//! between two spaces parts the items of a run to the kit, which lets a
//! line break take it, as in every command's lists.

use terminal_kit::layout::{self, Room};

/// The column the record is wrapped at where it's written.
const WRITTEN: usize = 100;

/// What opens a line that lists an item.
const DASH: &str = "- ";

/// The furthest in a line is set. The record's deepest sits six cells
/// in; the words are another machine's, and a line set as far in as it
/// was written could be made to carry a mebibyte of spaces.
const DEEPEST: usize = 16;

/// The most bytes of marks measured with the letter they ride on. A
/// picture with the marks that make it, or a flag with its tags, takes
/// fewer; past it a mark is measured apart, so a record of marks alone
/// is measured once however many it holds.
const RIDES: usize = 32;

/// What ends a sentence, or opens what follows it.
const CLOSES: [char; 4] = ['.', '?', '!', ':'];

/// One piece of the record, as it was before it was wrapped.
#[derive(Debug, PartialEq, Eq)]
enum Piece {
    /// An empty line.
    Gap,
    /// Words that wrap: where they sit, and whether a dash opens them.
    Words {
        inset: usize,
        listed: bool,
        words: String,
    },
    /// A name and what's beside it, as written.
    Row { inset: usize, written: String },
}

/// Whether a line only counts what a list left out, as `and 7 more`: it
/// sits under the last item, at the inset of that item's wrapped lines,
/// and is a line of its own.
fn counts_the_rest(body: &str) -> bool {
    let words: Vec<&str> = body.split(' ').collect();
    matches!(words.as_slice(), ["and", count, "more"]
        if !count.is_empty() && count.bytes().all(|digit| digit.is_ascii_digit()))
}

/// The record's lines as the pieces they were wrapped from.
fn pieces(lines: &[String]) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    // How wide the line before was, nought where there was none, and
    // whether it ended a sentence.
    let (mut before, mut closed) = (0, false);
    for line in lines {
        let body = line.trim();
        let inset = (line.len() - line.trim_start().len()).min(DEEPEST);
        if body.is_empty() {
            pieces.push(Piece::Gap);
            (before, closed) = (0, false);
            continue;
        }
        let first = body.split(' ').next().unwrap_or(body);
        // A line wider than the record is wrapped at was never wrapped.
        let wrapped =
            (1..=WRITTEN).contains(&before) && before + 1 + layout::width(first) > WRITTEN;
        let ended = closed;
        (before, closed) = (layout::width(line), body.ends_with(CLOSES));
        let lists = body.starts_with(DASH);
        if wrapped
            && !lists
            && !counts_the_rest(body)
            && let Some(Piece::Words {
                inset: under,
                listed,
                words,
            }) = pieces.last_mut()
            // Under a listed item the further inset says it carries on;
            // at the same inset only a sentence left open does.
            && (if *listed { inset == *under + DASH.len() } else { inset == *under && !ended })
        {
            words.push(' ');
            words.push_str(body);
        } else if lists {
            pieces.push(Piece::Words {
                inset,
                listed: true,
                words: body[DASH.len()..].trim_start().to_owned(),
            });
        } else if body.contains("  ") {
            pieces.push(Piece::Row {
                inset,
                written: body.to_owned(),
            });
        } else {
            pieces.push(Piece::Words {
                inset,
                listed: false,
                words: body.to_owned(),
            });
        }
    }
    pieces
}

/// A row too wide for the room, as words that wrap: its name, then what
/// was beside it, a space between each. What's beside a name is said
/// after a colon, since the cells that set it apart are gone where it
/// wraps, but for a mark in brackets, which reads as the name's own.
fn narrowed(written: &str) -> String {
    let mut cells = written
        .split("  ")
        .map(str::trim)
        .filter(|cell| !cell.is_empty());
    let name = cells.next().unwrap_or_default();
    let beside = cells.collect::<Vec<&str>>().join(" ");
    if beside.is_empty() {
        name.to_owned()
    } else if beside.starts_with('[') {
        format!("{name} {beside}")
    } else {
        format!("{name}: {beside}")
    }
}

/// The record's lines set to the room: words wrapped to a reading
/// measure at their inset, a listed item's further lines under its
/// words, and a row as written where it fits and wrapped where it
/// doesn't. Into a pipe they're the lines as written, so one read
/// through `grep` is the record's own.
pub fn set(lines: &[String], room: Room) -> Vec<String> {
    match room.cells() {
        Some(cells) => laid(lines, cells, room.for_prose()),
        None => lines.to_vec(),
    }
}

/// Words with none wider than `measure` cells: one that is, such as a
/// link, is broken into runs that fit, a space between them. The kit
/// fits a word too wide for its line by cutting its middle out, and the
/// record's words are said whole.
///
/// A letter is measured with the marks that ride on it, as the kit
/// measures them: a mark that takes no cell can change the cells its
/// letter takes, as the one that makes a sign a picture does, so the
/// break goes before the letter and never between the two. Letters the
/// kit draws as one, such as a picture joined to another, are counted
/// apart here, so a run can be broken a letter early and is never wide.
fn fitted(words: &str, measure: usize) -> String {
    let mut fitted = String::with_capacity(words.len());
    for word in words.split(' ') {
        if !fitted.is_empty() {
            fitted.push(' ');
        }
        // Where the run being fitted opens, where its last letter that
        // takes a cell sits, and the cells the run takes before it.
        let (mut opens, mut rides, mut settled) = (fitted.len(), fitted.len(), 0);
        for letter in word.chars() {
            let before = fitted.len();
            if before - rides >= RIDES || layout::width(letter.encode_utf8(&mut [0; 4])) > 0 {
                settled += layout::width(&fitted[rides..before]);
                rides = before;
            }
            fitted.push(letter);
            if settled + layout::width(&fitted[rides..]) > measure {
                // Before the letter and its marks. Where they are all
                // the run holds, before the mark that made it wide, and
                // nowhere where the letter alone is wider than the line.
                let breaks = if rides > opens {
                    rides
                } else if layout::width(&fitted[rides..before]) <= measure {
                    before
                } else {
                    opens
                };
                if breaks > opens {
                    fitted.insert(breaks, ' ');
                    opens = breaks + 1;
                    rides = opens;
                    settled = 0;
                }
            }
        }
    }
    fitted
}

/// The same in a terminal `cells` wide, its words set to `prose`.
fn laid(lines: &[String], cells: usize, prose: Room) -> Vec<String> {
    let reading = prose.cells().unwrap_or(cells);
    // The cells a line of words has at an inset, and under a hang there.
    let line = |room: usize, inset: usize| room.saturating_sub(inset).max(1);
    let hung = |room: usize, inset: usize| line(room, inset + layout::GAP);
    // No line sits further in than half the room, or than leaves a line
    // hung under it the two cells a wide letter takes, so from four
    // cells up every line holds words.
    let deepest = (cells / 2).min(cells.saturating_sub(layout::GAP + 2));
    let held = |piece: Piece| match piece {
        Piece::Words {
            inset,
            listed,
            words,
        } => Piece::Words {
            inset: inset.min(deepest),
            listed,
            words,
        },
        Piece::Row { inset, written } => Piece::Row {
            inset: inset.min(deepest),
            written,
        },
        Piece::Gap => Piece::Gap,
    };
    pieces(lines)
        .into_iter()
        .map(held)
        .flat_map(|piece| match piece {
            Piece::Gap => vec![String::new()],
            Piece::Words {
                inset,
                listed: true,
                words,
            } => {
                let words = fitted(&words, hung(reading, inset));
                layout::hanging(&format!("{DASH}{words}"), inset, prose)
            }
            Piece::Words { inset, words, .. } => {
                layout::paragraph(&fitted(&words, line(reading, inset)), inset, prose)
            }
            Piece::Row { inset, written } if inset + layout::width(&written) <= cells => {
                vec![format!("{}{written}", " ".repeat(inset))]
            }
            Piece::Row { inset, written } => {
                let words = fitted(&narrowed(&written), hung(cells, inset));
                layout::hanging(&words, inset, Room::Cells(cells))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(written: &str) -> Vec<String> {
        written.lines().map(str::to_owned).collect()
    }

    /// A record as the machine that keeps it writes one, wrapped at a
    /// hundred columns: its count, what was read, where the work sits,
    /// and a quest with what it leaves open.
    const WRITTEN_SO: &str = "\
OPEN WORK WITH NO LIVE OWNER: 4 items in 2 quests

Read Tue 8 Dec 20:00 EST from the plans of every open quest (160 hold open items).
Of these: 4 in 2 quests marked driving or active, which is work that should be moving; 22 in 8
quests queued; 31 in 14 quests on the bench or someday, kept for later on purpose.

  1. What you type in                                 4 items in   2 quests
     Likely done and never ticked                     2 items, listed after, not counted above

1. WHAT YOU TYPE IN: 4 items in 2 quests

  Nothing Joel Uses Ever Waits, Proved Under Full Load  [QWERTY]
    4 open, its cell is parked on a laptop, bench, last touched Tue 8 Dec, nearest live cell ASDFGH
    - Measure the memory the desktop's window frames keep, against the 1 GiB bar, and the time the
      graphics driver spends reclaiming it. Needs root at a sitting with you.
    - Lower the shell's protected memory.
      and 2 more
  A Drawer Draws in Time While Joel Types  [ZXCVBN]
    1 open, no cell holds it, active, last touched Fri 4 Dec, sent to ASDFGH 23:04 EST Sun, not yet taken, POIUYT said it is not theirs";

    #[test]
    fn a_record_set_as_wide_as_it_was_written_comes_back_as_written() {
        let written = lines(WRITTEN_SO);
        let mut set_so = laid(&written, WRITTEN, Room::Cells(WRITTEN));
        // The one line written past the hundredth column is wrapped.
        let last = set_so.split_off(written.len() - 1);
        assert_eq!(set_so, written[..written.len() - 1]);
        assert_eq!(last.len(), 2, "{last:?}");
    }

    #[test]
    fn words_wrapped_where_written_are_one_line_where_the_room_holds_them() {
        let set_so = laid(&lines(WRITTEN_SO), 200, Room::Cells(200));
        let whole = "Of these: 4 in 2 quests marked driving or active, which is work that should \
                     be moving; 22 in 8 quests queued; 31 in 14 quests on the bench or someday, \
                     kept for later on purpose.";
        assert!(set_so.contains(&whole.to_owned()), "{set_so:?}");
    }

    /// The letters and figures of some lines, in the order they're read.
    fn letters(lines: &[String]) -> String {
        lines
            .concat()
            .chars()
            .filter(|letter| letter.is_alphanumeric())
            .collect()
    }

    /// A link no narrow terminal holds on a line.
    fn link() -> String {
        format!("https://example.org/{}", "a-long-path/".repeat(12))
    }

    /// A record that ends with words no narrow terminal holds on a line,
    /// one in each kind of piece: a listed item, a row's name, and a
    /// paragraph as far in as a line is set. The paragraph's letters
    /// take two cells each, and so do those of a second listed item,
    /// whose lines hang under its first.
    fn with_wide_words() -> Vec<String> {
        let mut written = lines(WRITTEN_SO);
        written.extend([
            format!("    - Read {} before the sitting.", link()),
            format!("  {}  [QWERTY]", link()),
            format!("    - {} hangs.", "\u{5b57}\u{6f22}".repeat(40)),
            format!(
                "{}See {} first.",
                " ".repeat(DEEPEST),
                "\u{6f22}\u{5b57}".repeat(40)
            ),
        ]);
        written
    }

    /// Every width a terminal is opened at, and some no one would.
    const WIDTHS: [usize; 12] = [4, 5, 6, 7, 8, 20, 40, 60, 80, 100, 140, 200];

    #[test]
    fn a_record_fits_every_width_a_terminal_is_opened_at() {
        let written = with_wide_words();
        for cells in WIDTHS {
            let set_so = set(&written, Room::Cells(cells)).join("\n");
            assert_eq!(
                layout::overrun(&set_so, Room::Cells(cells)),
                None,
                "{cells}"
            );
        }
    }

    #[test]
    fn every_letter_of_the_record_is_said_at_every_width() {
        let written = with_wide_words();
        for cells in WIDTHS {
            let set_so = set(&written, Room::Cells(cells));
            assert_eq!(letters(&set_so), letters(&written), "{cells}");
            // The kit's mark for a word it cut to fit.
            assert!(!set_so.concat().contains('\u{2026}'), "{cells}: {set_so:?}");
        }
    }

    #[test]
    fn a_word_wider_than_its_line_is_broken_and_none_of_it_dropped() {
        assert_eq!(fitted("see abcdefgh now", 3), "see abc def gh now");
        assert_eq!(fitted("as written", 7), "as written");
    }

    /// A sign and the mark that makes it a picture: two cells together,
    /// where each alone takes one and none.
    const PICTURE: &str = "\u{263a}\u{fe0f}";

    #[test]
    fn no_run_of_a_broken_word_is_wider_than_the_kit_measures_it() {
        let pictures = PICTURE.repeat(9);
        // Marks that take no cell, more than are measured with a letter.
        let marked = format!("ab{}cd", "\u{301}".repeat(1_000));
        // A picture and its shade, and three pictures joined as one.
        let shaded = "\u{1f44d}\u{1f3fd}".repeat(6);
        let joined = "\u{1f469}\u{200d}\u{1f469}\u{200d}\u{1f467}".repeat(4);
        // Wide letters among plain ones, and two letters drawn as one.
        let mixed = "ab\u{6f22}\u{5b57}cd\u{6f22}e".repeat(5);
        let tied = "\u{644}\u{627}".repeat(12);
        // A sign whose mark comes after more marks than are measured
        // with it, and a picture with the mark that makes it a sign.
        let late = format!("\u{263a}{}\u{fe0f}", "\u{301}".repeat(16)).repeat(4);
        let plain = "\u{1f44d}\u{fe0e}".repeat(6);
        for word in [
            &pictures, &marked, &shaded, &joined, &mixed, &tied, &late, &plain,
        ] {
            for measure in 2..10 {
                let broken = fitted(word, measure);
                assert_eq!(&broken.replace(' ', ""), word, "{measure}");
                for run in broken.split(' ') {
                    assert!(layout::width(run) <= measure, "{run:?} at {measure}");
                }
            }
        }
        assert_eq!(
            fitted("ab\u{6f22}\u{5b57}cd\u{6f22}e", 3),
            "ab \u{6f22} \u{5b57}c d\u{6f22} e"
        );
        assert_eq!(fitted(&marked, 2), marked.replace("cd", " cd"));
    }

    #[test]
    fn a_mark_stays_with_the_letter_it_rides_on() {
        // The mark is what makes the run too wide, and the break goes
        // before its sign: apart, the sign is drawn as text and the
        // mark opens a line with nothing to ride on.
        assert_eq!(fitted(&format!("a{PICTURE}"), 2), format!("a {PICTURE}"));
        for measure in [2, 3] {
            let broken = fitted(&PICTURE.repeat(9), measure);
            assert!(broken.split(' ').all(|run| run == PICTURE), "{broken:?}");
        }
        assert_eq!(
            fitted(&PICTURE.repeat(9), 4).split(' ').count(),
            5,
            "two pictures a run"
        );
        // One cell holds no picture, so there alone the two are parted.
        assert_eq!(fitted(PICTURE, 1), "\u{263a} \u{fe0f}");
        // A letter wider than its line keeps its mark all the same.
        assert_eq!(fitted("\u{6f22}\u{301}", 1), "\u{6f22}\u{301}");
    }

    #[test]
    fn a_line_far_in_keeps_its_words_in_a_narrow_room() {
        let far = " ".repeat(DEEPEST);
        let words = [format!("{far}far in")];
        assert_eq!(set(&words, Room::Cells(8)), ["    far", "    in"]);
        assert_eq!(set(&words, Room::Cells(40)), words);
        let row = [format!("{far}name  [M]")];
        assert_eq!(set(&row, Room::Cells(12)), ["      name", "        [M]"]);
        assert_eq!(set(&row, Room::Cells(40)), row);
    }

    /// A line of words `wide` cells wide that ends no sentence.
    fn full(wide: usize) -> String {
        let mut line = "word ".repeat((wide - 1) / 5);
        line.push_str(&"x".repeat(wide - line.len()));
        line
    }

    #[test]
    fn a_line_carries_on_only_where_its_first_word_would_not_have_fitted() {
        let fits = [full(96), "xyz and more".to_owned()];
        assert_eq!(pieces(&fits).len(), 2, "a hundred cells hold it: {fits:?}");
        let over = [full(96), "wxyz and more".to_owned()];
        assert_eq!(pieces(&over).len(), 1, "a hundred and one don't: {over:?}");
        // A line written past the hundredth column was never wrapped.
        let past = [full(101), "wxyz and more".to_owned()];
        assert_eq!(pieces(&past).len(), 2, "{past:?}");
    }

    #[test]
    fn a_line_at_another_inset_carries_on_nothing() {
        let deeper = [full(98), "  wxyz and more".to_owned()];
        assert_eq!(pieces(&deeper).len(), 2, "{deeper:?}");
        let listed = [format!("- {}", full(96)), "wxyz and more".to_owned()];
        assert_eq!(pieces(&listed).len(), 2, "{listed:?}");
        let under = [format!("- {}", full(96)), "  wxyz and more".to_owned()];
        assert_eq!(pieces(&under).len(), 1, "{under:?}");
    }

    #[test]
    fn a_line_under_one_that_ends_a_sentence_opens_its_own() {
        for closes in ['.', '?', '!', ':'] {
            let ended = [
                format!("{}{closes}", full(97)),
                "Who is live was read".to_owned(),
            ];
            assert_eq!(pieces(&ended).len(), 2, "{ended:?}");
        }
        let open = [format!("{},", full(97)), "who is live was read".to_owned()];
        assert_eq!(pieces(&open).len(), 1, "{open:?}");
        // Under a listed item the inset says it carries on, whatever ends
        // the line before.
        let listed = [
            format!("- {}.", full(95)),
            "  Needs root at a sitting".to_owned(),
        ];
        assert_eq!(pieces(&listed).len(), 1, "{listed:?}");
    }

    #[test]
    fn the_count_of_what_a_list_left_out_stays_under_a_full_line() {
        let written = [
            format!("    - {}", full(92)),
            "      and 12 more".to_owned(),
        ];
        assert_eq!(pieces(&written).len(), 2, "{written:?}");
        let set_so = set(&written, Room::Cells(80));
        assert_eq!(
            set_so.last().map(String::as_str),
            Some("      and 12 more"),
            "{set_so:?}"
        );
        // Words there that are no count carry the item on.
        let carried = [
            format!("    - {}", full(92)),
            "      and 12 more of them".to_owned(),
        ];
        assert_eq!(pieces(&carried).len(), 1, "{carried:?}");
    }

    #[test]
    fn a_line_is_set_no_further_in_than_a_record_goes() {
        let written = [format!("{}a b c", " ".repeat(100_000))];
        let set_so = set(&written, Room::Cells(80));
        assert_eq!(set_so, [format!("{}a b c", " ".repeat(DEEPEST))]);
    }

    #[test]
    fn wrapped_words_are_put_back_together_and_keep_their_inset() {
        let set_so = set(&lines(WRITTEN_SO), Room::Cells(60));
        let at = set_so
            .iter()
            .position(|line| line.starts_with("    - Measure"))
            .expect("the item is set");
        assert_eq!(
            set_so[at..at + 4],
            [
                "    - Measure the memory the desktop's window frames keep,",
                "      against the 1 GiB bar, and the time the graphics",
                "      driver spends reclaiming it. Needs root at a sitting",
                "      with you.",
            ]
        );
        // The count of what the list left out stays a line of its own.
        assert!(
            set_so.contains(&"      and 2 more".to_owned()),
            "{set_so:?}"
        );
    }

    #[test]
    fn a_line_that_was_not_wrapped_opens_a_line_of_its_own() {
        let set_so = set(&lines(WRITTEN_SO), Room::Cells(80));
        assert!(
            set_so
                .iter()
                .any(|line| line.starts_with("Of these: 4 in 2 quests")),
            "{set_so:?}"
        );
        assert!(
            set_so
                .iter()
                .any(|line| line.starts_with("  A Drawer Draws in Time")),
            "{set_so:?}"
        );
    }

    #[test]
    fn a_row_is_as_written_where_it_fits_and_wrapped_where_it_does_not() {
        let written = lines(WRITTEN_SO);
        let row = "  1. What you type in                                 4 items in   2 quests";
        let wide = set(&written, Room::Cells(80));
        assert!(wide.contains(&row.to_owned()), "{wide:?}");
        let narrow = set(&written, Room::Cells(60));
        assert!(
            narrow.contains(&"  1. What you type in: 4 items in 2 quests".to_owned()),
            "{narrow:?}"
        );
        assert!(
            narrow
                .contains(&"     Likely done and never ticked: 2 items, listed after,".to_owned()),
            "{narrow:?}"
        );
        // A quest's mark in brackets reads as its name's own.
        let titled = set(&written, Room::Cells(40));
        assert!(
            titled.contains(&"    Under Full Load [QWERTY]".to_owned()),
            "{titled:?}"
        );
    }

    #[test]
    fn a_pipe_is_given_the_lines_as_written() {
        let written = lines(WRITTEN_SO);
        assert_eq!(set(&written, Room::Unbounded), written);
    }
}
