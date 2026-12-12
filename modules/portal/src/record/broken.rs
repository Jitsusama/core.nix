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
//!
//! A call or something a session heard is kept to one row, its end
//! left out (`fitted`). There a word too long for the row is
//! shortened in its middle, as a path is: a call is its tool and a
//! path as often as not, and a row cut ahead of the path said
//! `edit` or `bash cd` and no more, for a third of a long session's
//! calls. A long word that words follow leaves them the row past
//! its third: a command run in a tree begins `cd` and the tree's
//! path, which fits a row and left none of it to say what was run.
//! Where words are left out the row ends as the kit cuts a name
//! (`cut`), at a whole word and never after a small one.

use terminal_kit::layout::{cut, one_line, shortened};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// How a row ends that leaves out the rest of its line.
const CUT: &str = "\u{2026}";

/// The fewest squares a word shortened in its middle is given: a
/// file's name, and the mark of what was left out ahead of it.
const LEAST: usize = 12;

/// The part of a row a word is sure of where words follow it: one
/// in this many, and more only as far as they leave it.
const SHARE: usize = 3;

/// A line kept to one row of `cells` squares: its words as far as
/// they fit, and where some were left out the mark of it at the
/// row's end. A word too long for what is left of the row is
/// shortened in its middle to fill it, where enough is left to tell
/// the word by, since a path's end names the thing. One that words
/// follow is shortened to its share of the row where they would
/// else be left out, and the row goes on with them. Where a word
/// neither fits nor can be told by what is left, the line is cut
/// there as the kit cuts a name, which keeps its first word
/// whatever.
pub(super) fn fitted(line: &str, cells: usize) -> String {
    let line = one_line(line);
    if line.width() <= cells {
        return line.into_owned();
    }
    let words: Vec<&str> = line.split(' ').filter(|word| !word.is_empty()).collect();
    // What the words after the one in hand take, a gap before each.
    let mut after: usize = words.iter().map(|word| word.width() + 1).sum();
    let mut kept = String::new();
    let mut read = 0;
    for word in &words {
        after -= word.width() + 1;
        let gap = usize::from(!kept.is_empty());
        let left = cells.saturating_sub(kept.width() + gap + CUT.width());
        let spared = left.saturating_sub(after).max(cells / SHARE);
        let room = if after == 0 { left } else { left.min(spared) };
        if word.width() > room && (kept.is_empty() || room < LEAST) {
            break;
        }
        kept.push_str(&" "[..gap]);
        if word.width() > room {
            kept.push_str(&once(&shortened(word, room)));
        } else {
            kept.push_str(word);
        }
        read += 1;
    }
    if read == words.len() {
        return kept;
    }
    if kept.is_empty() {
        return cut(&line, cells);
    }
    cut(&format!("{kept} {}", words[read..].join(" ")), cells)
}

/// A shortened word with one mark for all that was left out of it.
/// A call's line is kept to a length before its row is, so a path
/// shortened for the one may be shortened again for the other: what
/// is between its first mark and its last is then left out with
/// them, since a part stranded between two says nothing of where
/// in the path it was.
fn once(word: &str) -> String {
    let (Some(first), Some(last)) = (word.find(CUT), word.rfind(CUT)) else {
        return word.to_owned();
    };
    format!("{}{}", &word[..first], &word[last..])
}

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
    fn a_line_kept_to_a_row_shortens_a_word_too_long_for_it_where_enough_is_left() {
        assert_eq!(fitted("bash ls", 20), "bash ls", "it fits");
        let words = "standing Merged the third step in its checks";
        assert_eq!(
            fitted(words, 30),
            "standing Merged the third…",
            "cut at a word"
        );
        // A path keeps its end, which names the thing, and as much
        // of its start as fits beside it.
        let path =
            "/home/kestrel/work/trees/record-shows-markdown/modules/portal/src/record/far.rs";
        let read = format!("read {path}");
        let short = "read /home/kestrel/work/…/modules/portal/src/record/far.rs";
        assert_eq!(fitted(&read, 60), short, "shortened in its middle");
        assert_eq!(fitted(&read, 20), "read /home/…/far.rs", "to its name");
        // One that words follow leaves them the row past its third.
        let then = format!("bash cd {path} && git fetch -q origin");
        let both = "bash cd /…/record/far.rs && git fetch -q origin";
        assert_eq!(fitted(&then, 50), both, "and the words after it read");
        let most = "bash cd /…/far.rs && git fetch -q…";
        assert_eq!(fitted(&then, 39), most, "as far as they fit");
        // It gives up no more than the words after it are short of.
        let near = "bash cd /…/portal/src/record/far.rs && git fetch -q origin";
        assert_eq!(fitted(&then, 60), near, "shortened by what they lack");
        // A word within its share is whole, and the cut is at a word.
        let short = "bash cd /srv/core && git fetch -q origin && git log -1";
        let ended = "bash cd /srv/core && git fetch -q…";
        assert_eq!(fitted(short, 40), ended, "no word of it shortened");
        // Too little is left of the row to tell the path by.
        assert_eq!(fitted(&then, 18), "bash cd…", "the word is left out");
        for cells in 1..=140 {
            let wide = fitted(&then, cells).width();
            assert!(wide <= cells, "{wide} squares in a row of {cells}");
        }
        assert_eq!(fitted("standing", 5), "st…ng", "its first word, whatever");
        // Cut at a word, a row ends as the kit ends a name.
        assert_eq!(fitted(words, 24), "standing Merged…", "no small word");
        // A path shortened for a call's line and again for its row
        // says once that some of it was left out.
        let twice = "read /src/…/a/b/c/d/far.rs";
        assert_eq!(fitted(twice, 25), "read /…/a/b/c/d/far.rs", "one mark");
        // And so does one with a part left between the two.
        let apart = "read /s/…/b/a-rather-long-part/far.rs";
        assert_eq!(fitted(apart, 21), "read /s/…/far.rs", "one mark");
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
