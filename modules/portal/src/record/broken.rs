//! A line of the page as the rows it takes on a terminal, broken
//! where its words part. A terminal left to break a line cuts it at
//! its last square, mid-word, and goes on from its first: a page of
//! paragraphs then reads as a wall with no left edge (Joel,
//! 2026-12-11: ":Record mode looks fucking weird"). pi breaks a
//! paragraph at its words and keeps the edge, and so does this.
//!
//! A row after a line's first goes on under the line's first word,
//! which for an item of a list is the word after its mark, so a
//! list still reads as one and code keeps its depth. A word wider
//! than a row is broken at the row's end, never shortened: the page
//! is copied from, and nothing of the talk is left out of it.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// One row of a line: how many squares it's set in by, and the
/// bytes of the line it holds, so what draws the row can give each
/// run of it the face the line gave that run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Piece {
    pub inset: usize,
    pub from: usize,
    pub to: usize,
}

/// The rows `text` takes at `cells` squares a row: itself where it
/// fits, and else broken at its spaces, each row after the first
/// set in as far as the line's first word is.
pub(super) fn broken(text: &str, cells: usize) -> Vec<Piece> {
    if cells == 0 || text.width() <= cells {
        let whole = Piece {
            inset: 0,
            from: 0,
            to: text.len(),
        };
        return vec![whole];
    }
    // A line set in past half the row has no room left to be read
    // in, so it gives up the depth it can't afford.
    let deepest = cells / 2;
    let lead = text.len() - text.trim_start_matches(' ').len();
    let under = (lead + hung(&text[lead..])).min(deepest);
    let mut rows = Vec::new();
    let mut row = Row::at(lead.min(deepest), lead);
    let mut at = lead;
    while at < text.len() {
        let rest = &text[at..];
        let gap = rest.len() - rest.trim_start_matches(' ').len();
        let end = rest[gap..]
            .find(' ')
            .map_or(rest.len(), |space| gap + space);
        let word = &rest[gap..end];
        if word.is_empty() {
            break;
        }
        let start = at + gap;
        at += end;
        // A gap between two words of a row is kept as wide as it
        // was written, since a table's columns are set by them.
        if row.worded && row.wide + gap + word.width() <= cells {
            row.to = at;
            row.wide += gap + word.width();
            continue;
        }
        if row.worded {
            rows.push(std::mem::replace(&mut row, Row::at(under, start)).piece());
        }
        let mut here = start;
        for letter in word.chars() {
            let takes = letter.width().unwrap_or(0);
            if row.worded && row.wide + takes > cells {
                rows.push(std::mem::replace(&mut row, Row::at(under, here)).piece());
            }
            here += letter.len_utf8();
            row.to = here;
            row.wide += takes;
            row.worded = true;
        }
    }
    rows.push(row.piece());
    rows
}

/// How many squares the mark a line opens with takes, its space
/// with it: a list's dash, star or plus, a number with its dot or
/// bracket, or a quote's angle or the rule
/// it's shown as. None where it opens with a word.
fn hung(line: &str) -> usize {
    let Some((mark, rest)) = line.split_once(' ') else {
        return 0;
    };
    if rest.is_empty() {
        return 0;
    }
    let counts = |digits: &str| {
        (1..=3).contains(&digits.len()) && digits.bytes().all(|digit| digit.is_ascii_digit())
    };
    let numbered = mark.strip_suffix(['.', ')']).is_some_and(counts);
    if matches!(mark, "-" | "*" | "+" | ">" | "│") || numbered {
        mark.width() + 1
    } else {
        0
    }
}

/// A row as it's filled.
struct Row {
    inset: usize,
    from: usize,
    to: usize,
    wide: usize,
    /// Whether it holds a letter yet, past what it's set in by.
    worded: bool,
}

impl Row {
    /// An empty row set in by `inset`, to hold the line from `from`.
    fn at(inset: usize, from: usize) -> Self {
        Self {
            inset,
            from,
            to: from,
            wide: inset,
            worded: false,
        }
    }

    fn piece(&self) -> Piece {
        Piece {
            inset: self.inset,
            from: self.from,
            to: self.to,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of a line as they'd read on a terminal.
    fn drawn(text: &str, cells: usize) -> Vec<String> {
        let row = |piece: &Piece| {
            let held = &text[piece.from..piece.to];
            format!("{}{held}", " ".repeat(piece.inset))
        };
        broken(text, cells).iter().map(row).collect()
    }

    #[test]
    fn a_line_that_fits_is_one_row_and_a_longer_one_breaks_where_its_words_part() {
        assert_eq!(drawn("It passed.", 10), ["It passed."], "it fits");
        assert_eq!(drawn("", 10), [""], "a blank line is a row");
        let rows = drawn("the first nameable build is due", 12);
        assert_eq!(rows, ["the first", "nameable", "build is due"]);
        // Nothing of the line is left out, and no row is too wide.
        let long = "word ".repeat(400);
        let rows = drawn(long.trim_end(), 139);
        assert!(rows.iter().all(|row| row.width() <= 139), "{rows:?}");
        assert_eq!(rows.join(" "), long.trim_end(), "every word, in order");
        assert_eq!(drawn("never broken", 0), ["never broken"], "no width");
    }

    #[test]
    fn a_row_goes_on_under_the_first_word_of_its_line() {
        let code = drawn("    let gate = run(the, whole, gate);", 20);
        assert_eq!(
            code,
            ["    let gate =", "    run(the, whole,", "    gate);"]
        );
        let item = drawn("- Main is at the 1432nd, no red.", 16);
        assert_eq!(item, ["- Main is at the", "  1432nd, no", "  red."]);
        let numbered = drawn("12. Main is at the 1432nd.", 14);
        assert_eq!(numbered, ["12. Main is at", "    the", "    1432nd."]);
        let quoted = drawn("> said on a worker machine", 12);
        assert_eq!(quoted, ["> said on a", "  worker", "  machine"]);
        let ruled = drawn("│ said on a worker machine", 12);
        assert_eq!(ruled, ["│ said on a", "  worker", "  machine"]);
        // A dash between words is no mark, nor is a version's dot.
        assert_eq!(hung("- "), 0, "a mark with nothing after it");
        assert_eq!(hung("1.5.0 is the newest"), 0, "a version");
        assert_eq!(drawn("one - two three", 9), ["one - two", "three"]);
    }

    #[test]
    fn a_word_wider_than_a_row_is_broken_at_the_rows_end_and_none_of_it_lost() {
        let path = "/nix/store/mcvw6mmm4r505b9h8hh33zxzjk3452gc-monaspace";
        let rows = drawn(&format!("see {path} now"), 20);
        let wanted = [
            "see",
            "/nix/store/mcvw6mmm4",
            "r505b9h8hh33zxzjk345",
            "2gc-monaspace now",
        ];
        assert_eq!(rows, wanted);
        // A letter two squares wide never straddles a row's end.
        assert_eq!(drawn("日本語日本語", 5), ["日本", "語日", "本語"]);
    }

    #[test]
    fn a_line_set_in_past_half_the_row_gives_up_its_depth_and_a_gap_keeps_its_width() {
        let deep = format!("{}let deep = 1 + 2;", " ".repeat(30));
        let rows = drawn(&deep, 16);
        assert_eq!(rows[0], "        let deep");
        assert!(rows.iter().all(|row| row.width() <= 16), "{rows:?}");
        let table = drawn("name    size   kept", 14);
        assert_eq!(table, ["name    size", "kept"], "the gap as written");
        assert_eq!(drawn("ends in spaces   ", 8), ["ends in", "spaces"]);
    }
}
