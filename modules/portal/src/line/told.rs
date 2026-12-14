//! What the line's right side tells of the cells: the counts, each a
//! mark and a number as his editor's line counts what's wrong in a
//! buffer, or the words in their place, a note for the moment or a
//! node gone silent. Three are counted: the cells that need him,
//! the cells that are stuck, and last and muted the buffers whose
//! sessions ended that he hasn't looked at since, which nothing
//! lasting said (Joel, 2026-12-14: "i had a number of cells that
//! left ostiole … and i have no clue why").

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
/// are counted only after their mark, a number alone being no
/// count of anything, and give way with the stuck count.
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
    let stopped = marked(theme, &["stopped"], "muted");
    if let Some(mark) = stopped.filter(|_| says.ended > 0 && !given.stuck) {
        apart(&mut spans, count(Some(mark), says.ended));
    }
    spans
}
