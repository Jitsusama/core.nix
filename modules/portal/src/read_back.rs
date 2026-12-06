//! What a terminal shows once it has read what a frame wrote, for the
//! tests: the bytes go through a terminal held in memory, so a test reads
//! the squares a person would see rather than the strokes that drew them.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::{Processor, StdSyncHandler};

use crate::cell::Size;

fn terminal(writes: &[&Vec<u8>], columns: u16, rows: u16) -> Term<VoidListener> {
    let size = Size {
        columns,
        rows,
        square: (0, 0),
    };
    let mut terminal = Term::new(Config::default(), &size, VoidListener);
    let mut reader: Processor<StdSyncHandler> = Processor::new();
    for write in writes {
        reader.advance(&mut terminal, write);
    }
    terminal
}

/// Whether each square is bold, row after row.
pub fn bolds(writes: &[&Vec<u8>], columns: u16, rows: u16) -> Vec<bool> {
    let terminal = terminal(writes, columns, rows);
    terminal
        .renderable_content()
        .display_iter
        .map(|square| square.cell.flags.contains(Flags::BOLD))
        .collect()
}

/// Each row's text, without the blanks at its end.
pub fn read_back(writes: &[&Vec<u8>], columns: u16, rows: u16) -> Vec<String> {
    let terminal = terminal(writes, columns, rows);
    let mut lines = vec![String::new(); usize::from(rows)];
    for square in terminal.renderable_content().display_iter {
        let Some(line) = usize::try_from(square.point.line.0)
            .ok()
            .and_then(|row| lines.get_mut(row))
        else {
            continue;
        };
        if !square.cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
            line.push(square.cell.c);
        }
    }
    lines
        .into_iter()
        .map(|line| line.trim_end().to_owned())
        .collect()
}
