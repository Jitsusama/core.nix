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

use terminal_kit::layout::{self, Room};

/// The column the record is wrapped at where it's written.
const WRITTEN: usize = 100;

/// What opens a line that lists an item.
const DASH: &str = "- ";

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
    // How wide the line before was, nought where there was none.
    let mut before = 0;
    for line in lines {
        let body = line.trim();
        let inset = line.len() - line.trim_start().len();
        if body.is_empty() {
            pieces.push(Piece::Gap);
            before = 0;
            continue;
        }
        let first = body.split(' ').next().unwrap_or(body);
        // A line wider than the record is wrapped at was never wrapped.
        let wrapped =
            (1..=WRITTEN).contains(&before) && before + 1 + layout::width(first) > WRITTEN;
        before = layout::width(line);
        let lists = body.starts_with(DASH);
        if wrapped
            && !lists
            && !counts_the_rest(body)
            && let Some(Piece::Words {
                inset: under,
                listed,
                words,
            }) = pieces.last_mut()
            && inset == *under + if *listed { DASH.len() } else { 0 }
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

/// The same in a terminal `cells` wide, its words set to `prose`.
fn laid(lines: &[String], cells: usize, prose: Room) -> Vec<String> {
    pieces(lines)
        .into_iter()
        .flat_map(|piece| match piece {
            Piece::Gap => vec![String::new()],
            Piece::Words {
                inset,
                listed: true,
                words,
            } => layout::hanging(&format!("{DASH}{words}"), inset, prose),
            Piece::Words { inset, words, .. } => layout::paragraph(&words, inset, prose),
            Piece::Row { inset, written } if inset + layout::width(&written) <= cells => {
                vec![format!("{}{written}", " ".repeat(inset))]
            }
            Piece::Row { inset, written } => {
                layout::hanging(&narrowed(&written), inset, Room::Cells(cells))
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
    fn a_record_fits_every_width_a_terminal_is_opened_at() {
        let written = lines(WRITTEN_SO);
        for cells in [60, 80, 100, 140] {
            let set_so = set(&written, Room::Cells(cells)).join("\n");
            assert_eq!(
                layout::overrun(&set_so, Room::Cells(cells)),
                None,
                "{cells}"
            );
        }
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
