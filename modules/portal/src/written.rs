//! A screen written as a cell's program writes one, for the tests of
//! what Vim's keys find on it.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::{Processor, StdSyncHandler};

/// A screen twenty squares wide and six rows high that was written
/// `said`.
pub fn screen(said: &str) -> Term<VoidListener> {
    let mut screen = Term::new(Config::default(), &TermSize::new(20, 6), VoidListener);
    goes_on(&mut screen, said);
    screen
}

/// Writes `said` on a screen as its cell's program goes on writing.
pub fn goes_on(screen: &mut Term<VoidListener>, said: &str) {
    let mut reads: Processor<StdSyncHandler> = Processor::new();
    reads.advance(screen, said.as_bytes());
}
