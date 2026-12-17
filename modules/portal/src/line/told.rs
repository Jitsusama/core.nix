//! What the line's right side tells of the cells: the counts, each a
//! mark and a number as his editor's line counts what's wrong in a
//! buffer, or the words in their place, a note for the moment or a
//! node gone silent. Four are counted: the cells that need him,
//! the cells that are stuck, then muted the looks that ask nothing
//! of him and open from the looks list, and last the buffers whose
//! sessions ended that he hasn't looked at since, which nothing
//! lasting said (Joel, 2026-12-14: "i had a number of cells that
//! left ostiole … and i have no clue why"). A look that asks
//! nothing is counted and its cell is not: the key that goes to the
//! next cell that needs him passes that cell, and a count of it
//! would name a cell the key never reaches.

use terminal_kit::layout::one_line;

use super::{Given, STEPS, Says, Span, apart, marked, separator};
use crate::cells::Standing;
use crate::frame::Style;
use crate::theme::Theme;

/// What the right side counts of one standing: every such cell, the
/// figure the launcher and the map give, as a number alone after its
/// mark, which is how his editor's line counts what's wrong in a
/// buffer (Joel, 2026-12-12: "the x more need you feels quite
/// different from what my neovim config looks like"). It said the
/// count in words, "6 more need you", and left the shown cell out of
/// it; a number with no word can't say one was left out, so none is.
/// Nothing while none is elsewhere: the cell in the window says how
/// it stands itself, and a count of it alone would tell him of no
/// other.
fn counted(count: usize, shown: bool) -> usize {
    let elsewhere = count.saturating_sub(usize::from(shown));
    if elsewhere == 0 { 0 } else { count }
}

/// What the right side tells of the cells: the counts, or the words in
/// their place, a note for the moment or a node gone silent. The
/// counts are the same whoever has the keys. The buffers that ended
/// and the looks are counted only after their marks, a number alone
/// being no count of anything, and give way with the stuck count.
pub(super) fn told(says: &Says, theme: &Theme, given: Given) -> Vec<Span> {
    let text = Style::inked(theme.ink("text"));
    let muted = Style::inked(theme.ink("muted"));
    let bare = given.steps >= STEPS;
    if let Some(note) = says.note {
        // A note's first part is what it has to say; the rest is what
        // could be done instead, which goes before the stuck count.
        let separator = separator(theme);
        let parts = if bare {
            &note[..note.len().min(1)]
        } else {
            note
        };
        return vec![(one_line(&parts.join(&separator)).into_owned(), muted)];
    }
    let Some((needs, stuck)) = says.wanting else {
        let mut spans: Vec<Span> = marked(theme, &["caution"], "warning").into_iter().collect();
        let words = if bare {
            "node silent"
        } else {
            "the node isn't answering"
        };
        spans.push((words.to_owned(), muted));
        return spans;
    };
    let needs = counted(needs, says.standing == Standing::NeedsYou);
    let stuck = counted(stuck, says.standing == Standing::Stuck);
    let count = |mark: Option<Span>, count: usize| -> Vec<Span> {
        mark.into_iter()
            .chain([(count.to_string(), text)])
            .collect()
    };
    let mut spans = Vec::new();
    if needs > 0 {
        spans = count(marked(theme, &["waitsOnJoel", "on"], "alert"), needs);
    }
    if stuck > 0 && !given.stuck {
        apart(
            &mut spans,
            count(marked(theme, &["caution"], "warning"), stuck),
        );
    }
    let look = marked(theme, &["look"], "muted");
    if let Some(mark) = look.filter(|_| says.looks > 0 && !given.stuck) {
        apart(&mut spans, count(Some(mark), says.looks));
    }
    let stopped = marked(theme, &["stopped"], "muted");
    if let Some(mark) = stopped.filter(|_| says.ended > 0 && !given.stuck) {
        apart(&mut spans, count(Some(mark), says.ended));
    }
    spans
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::super::tests::shown;
    use super::*;

    /// A theme with the counts' marks, or all but the last's.
    fn theme(stopped: bool) -> Theme {
        let marks = [
            ("waitsOnJoel", "W"),
            ("caution", "!"),
            ("look", "L"),
            ("stopped", "#"),
        ];
        Theme::of(&[], &marks[..if stopped { 4 } else { 3 }])
    }

    /// What the right side tells of three buffers ended.
    fn tells(says: &Says, stopped: bool, given: Given) -> String {
        let says = Says { ended: 3, ..*says };
        let told = told(&says, &theme(stopped), given);
        told.into_iter().map(|(words, _)| words).collect()
    }

    #[test]
    fn the_buffers_that_ended_are_counted_last_and_after_their_mark_alone() {
        let says = shown(Standing::Quiet);
        let whole = Given::default();
        assert_eq!(
            tells(&says, true, whole),
            "W 7  ! 2  # 3",
            "the three counts"
        );
        assert_eq!(tells(&says, false, whole), "W 7  ! 2", "a count of no mark");
        let none = Says {
            wanting: Some((0, 0)),
            ..says
        };
        assert_eq!(tells(&none, true, whole), "# 3", "the one count alone");
    }

    #[test]
    fn the_looks_are_counted_after_the_stuck_and_give_way_with_them() {
        let says = Says {
            looks: 4,
            ..shown(Standing::Quiet)
        };
        let whole = Given::default();
        let all = "W 7  ! 2  L 4  # 3";
        assert_eq!(tells(&says, true, whole), all, "the four counts");
        // Alone, its mark is drawn muted and its number as any count's.
        let none = Says {
            wanting: Some((0, 0)),
            ..says
        };
        let inks = [("muted", Color::Grey), ("text", Color::White)];
        let alone = told(&none, &Theme::of(&inks, &[("look", "L")]), whole);
        let drawn = [
            ("L ".to_owned(), Style::inked(Color::Grey)),
            ("4".to_owned(), Style::inked(Color::White)),
        ];
        assert_eq!(alone, drawn, "the looks alone");
        // A terminal that draws no such mark is told no bare number.
        let unmarked = Theme::of(&[], &[("waitsOnJoel", "W")]);
        let unstuck = Says {
            wanting: Some((7, 0)),
            ..says
        };
        let bare = told(&unstuck, &unmarked, whole);
        let words: String = bare.into_iter().map(|(words, _)| words).collect();
        assert_eq!(words, "W 7", "looks with no mark");
        let narrow = Given {
            stuck: true,
            ..Given::default()
        };
        assert_eq!(tells(&says, true, narrow), "W 7", "on a bar too narrow");
        let silent = Says {
            wanting: None,
            ..says
        };
        let said = "! the node isn't answering";
        assert_eq!(tells(&silent, true, whole), said, "under a silent node");
    }

    #[test]
    fn the_buffers_that_ended_give_way_with_the_stuck_and_to_words() {
        let says = shown(Standing::Quiet);
        let narrow = Given {
            stuck: true,
            ..Given::default()
        };
        assert_eq!(tells(&says, true, narrow), "W 7", "on a bar too narrow");
        let note = ["E492: Not an editor command: x".to_owned()];
        let noted = Says {
            note: Some(&note),
            ..says
        };
        let whole = Given::default();
        assert_eq!(tells(&noted, true, whole), note[0], "beside a note");
        let silent = Says {
            wanting: None,
            ..says
        };
        let said = "! the node isn't answering";
        assert_eq!(
            tells(&silent, true, whole),
            said,
            "under a node gone silent"
        );
    }
}
