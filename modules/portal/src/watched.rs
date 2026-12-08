//! A cell's screen, and how it's left between the looks taken at it.
//!
//! The screen holds a view that's back still as lines scroll off its
//! top, and counts them: how far back the view is grows by each. A
//! view of its newest it lets go with the cell, and once it holds all
//! the lines it keeps it says of no line more that one scrolled off,
//! so nothing looking at it afterwards could count what the cell
//! added. A long session is past that for most of its life.
//!
//! So a view of the newest that he's to be kept on is left one line
//! back while nobody looks. The screen then holds and counts it as it
//! does any view that's back, and it's taken that line forward again
//! before anyone looks: what's read here, and what he sees, is never
//! that line off.
//!
//! Only a look that says so leaves it that way, having put him where
//! he's kept; any other leaves the screen as it found it. And a
//! screen that cleared what scrolled off is found with its view on
//! its newest all the same: lines drawn again after that aren't
//! lines added, so it's left there until a look says otherwise.
//!
//! The screen counts a scroll under a line fixed at its top too, for
//! any view that's back, though nothing scrolls off by it: a view
//! left so goes back by those as one he scrolled back himself does.
//! No session draws that way on its own screen.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Scroll;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Term, TermMode};

/// A cell's screen, which the thread that reads the cell writes on
/// and the window looks at.
pub struct Watched<T> {
    screen: Arc<FairMutex<Term<T>>>,
    /// Whether the look now taken is to leave a view of the newest a
    /// line back.
    wards: AtomicBool,
    /// Whether the cell's own screen was left so.
    warded: AtomicBool,
    /// Whether a look has found a screen left so on its newest all
    /// the same, since that was last asked.
    cleared: AtomicBool,
}

impl<T: EventListener> Watched<T> {
    pub fn new(screen: Term<T>) -> Self {
        Self {
            screen: Arc::new(FairMutex::new(screen)),
            wards: AtomicBool::new(false),
            warded: AtomicBool::new(false),
            cleared: AtomicBool::new(false),
        }
    }

    /// The screen as the thread that writes on it takes it, which
    /// sees it as it was left.
    pub fn written(&self) -> Arc<FairMutex<Term<T>>> {
        Arc::clone(&self.screen)
    }

    /// Says, within a look, whether it's to leave a view of the
    /// cell's newest held on its lines: he's been put where he's
    /// kept, or is kept nowhere. A look that says neither leaves the
    /// screen as it found it.
    pub fn ward(&self, on: bool) {
        self.wards.store(on, Ordering::Relaxed);
    }

    /// Whether the cell has cleared what scrolled off a screen left a
    /// line back, since this was last asked: one full again by the
    /// next look shows it no other way.
    pub fn found_cleared(&self) -> bool {
        self.cleared.swap(false, Ordering::Relaxed)
    }

    /// Takes the screen for a look or a change, as it would stand had
    /// it never been left a line back.
    pub fn lock(&self) -> Looked<'_, T, impl DerefMut<Target = Term<T>> + '_> {
        let mut screen = self.screen.lock();
        // A full-screen program's screen keeps nothing that scrolls
        // off: it was the cell's own that was left a line back, and
        // it's that one put right, once it's the one shown again.
        let own = !screen.mode().contains(TermMode::ALT_SCREEN);
        let warded = own && self.warded.swap(false, Ordering::Relaxed);
        // Found on its newest, it cleared what scrolled off. And one
        // whose keys went back to the cell over a full-screen
        // program's screen was out of reach then: it's the cell's
        // newest that the cell's keys are typed at.
        let his = screen.mode().contains(TermMode::VI);
        let held = warded && his && screen.grid().display_offset() != 0;
        if held {
            screen.grid_mut().scroll_display(Scroll::Delta(-1));
        } else if warded {
            self.cleared.store(true, Ordering::Relaxed);
            screen.grid_mut().scroll_display(Scroll::Bottom);
        }
        self.ward(held);
        Looked {
            screen,
            watched: self,
        }
    }
}

/// The screen while it's looked at: left a line back at the look's
/// end where its view is of the newest and he's to be kept on it.
pub struct Looked<'a, T, S: DerefMut<Target = Term<T>>> {
    screen: S,
    watched: &'a Watched<T>,
}

impl<T, S: DerefMut<Target = Term<T>>> Deref for Looked<'_, T, S> {
    type Target = Term<T>;

    fn deref(&self) -> &Term<T> {
        &self.screen
    }
}

impl<T, S: DerefMut<Target = Term<T>>> DerefMut for Looked<'_, T, S> {
    fn deref_mut(&mut self) -> &mut Term<T> {
        &mut self.screen
    }
}

impl<T, S: DerefMut<Target = Term<T>>> Drop for Looked<'_, T, S> {
    fn drop(&mut self) {
        let mode = *self.screen.mode();
        let his = mode.contains(TermMode::VI) && !mode.contains(TermMode::ALT_SCREEN);
        let wards = self.watched.wards.load(Ordering::Relaxed);
        if !his || !wards || self.screen.grid().display_offset() != 0 {
            return;
        }
        // The grid's own view is moved and not the screen's, which
        // would tell the window of it, to look again without end, and
        // bring the cursor and a selection's end into what's shown.
        self.screen.grid_mut().scroll_display(Scroll::Delta(1));
        // A screen nothing has scrolled off has no line to go back,
        // and is found on its newest as one that cleared them is.
        self.watched.warded.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::event::VoidListener;
    use alacritty_terminal::grid::{Dimensions, Scroll};
    use alacritty_terminal::index::{Column, Line, Point};
    use alacritty_terminal::term::test::TermSize;
    use alacritty_terminal::term::{Config, Term};

    use super::Watched;
    use crate::written::goes_on;

    /// How many lines the screens here keep once they've scrolled
    /// off: few, so that a test is past them at once.
    const KEPT: usize = 8;

    /// A screen twenty squares wide and six rows high that keeps
    /// `KEPT` lines, written fourteen and so holding all it keeps,
    /// with the window's own cursor on its fourth row.
    fn watched() -> Watched<VoidListener> {
        let config = Config {
            scrolling_history: KEPT,
            ..Config::default()
        };
        let mut screen = Term::new(config, &TermSize::new(20, 6), VoidListener);
        let lines: Vec<String> = (1..=14).map(|nth| format!("line {nth}")).collect();
        goes_on(&mut screen, &lines.join("\r\n"));
        screen.toggle_vi_mode();
        screen.vi_mode_cursor.point = Point::new(Line(3), Column(0));
        Watched::new(screen)
    }

    /// Takes a look that says whether he's kept where the screen
    /// stands.
    fn says(watched: &Watched<VoidListener>, on: bool) {
        let _look = watched.lock();
        watched.ward(on);
    }

    /// Writes `said` on the screen as the thread that reads the cell
    /// does, which takes no look of the window's.
    fn writes(watched: &Watched<VoidListener>, said: &str) {
        goes_on(&mut watched.written().lock(), said);
    }

    /// How far back the view is and the line the window's own cursor
    /// is on, as a look that says nothing finds them.
    fn stands(watched: &Watched<VoidListener>) -> (usize, i32) {
        let screen = watched.lock();
        (
            screen.grid().display_offset(),
            screen.vi_mode_cursor.point.line.0,
        )
    }

    #[test]
    fn a_warded_view_of_the_newest_is_found_as_far_back_as_the_cell_wrote_on() {
        let watched = watched();
        assert_eq!(watched.lock().history_size(), KEPT, "it keeps more");
        says(&watched, true);
        assert_eq!(stands(&watched), (0, 3), "a look found it a line back");
        writes(&watched, "\r\nline 15\r\nline 16\r\nline 17");
        assert_eq!(stands(&watched), (3, 0));
        // And a view that's back is the screen's to hold, as ever.
        writes(&watched, "\r\nline 18");
        assert_eq!(stands(&watched), (4, -1));
    }

    #[test]
    fn a_view_of_the_newest_no_look_warded_goes_on_with_the_cell() {
        let watched = watched();
        // Said outside a look, it's said of none.
        watched.ward(true);
        assert_eq!(stands(&watched), (0, 3));
        writes(&watched, "\r\nline 15\r\nline 16\r\nline 17");
        assert_eq!(stands(&watched), (0, 0));
        // And said to be kept nowhere, it's let go.
        says(&watched, true);
        says(&watched, false);
        writes(&watched, "\r\nline 18");
        assert_eq!(stands(&watched).0, 0, "a view let go was held");
    }

    #[test]
    fn a_warded_view_goes_on_with_the_cell_once_the_keys_are_the_cell_s() {
        let watched = watched();
        says(&watched, true);
        watched.lock().toggle_vi_mode();
        writes(&watched, "\r\nline 15\r\nline 16\r\nline 17");
        assert_eq!(stands(&watched).0, 0, "the cell's own view was held back");
    }

    #[test]
    fn a_warded_view_goes_on_with_the_cell_once_its_keys_went_back_over_another_screen() {
        let watched = watched();
        says(&watched, true);
        writes(&watched, "\x1b[?1049h");
        watched.lock().toggle_vi_mode();
        writes(&watched, "\x1b[?1049l\r\nline 15\r\nline 16");
        assert_eq!(stands(&watched).0, 0, "the cell's own view was held back");
    }

    #[test]
    fn a_view_that_s_back_is_where_it_was_under_a_full_screen_program_he_s_kept_on() {
        // A look that says he's kept on the other screen leaves the
        // cell's own alone, which has no line to give back for it.
        let watched = watched();
        watched.lock().scroll_display(Scroll::Delta(3));
        writes(&watched, "\x1b[?1049h\x1b[Hother");
        says(&watched, true);
        writes(&watched, "\x1b[?1049l");
        assert_eq!(stands(&watched).0, 3);
    }

    #[test]
    fn a_warded_view_is_found_no_further_back_than_the_lines_kept() {
        // Lines scrolled under a fixed top line are counted, by a
        // screen that keeps none of them.
        let watched = watched();
        writes(&watched, "\x1b[3J\r\nline 15\r\nline 16");
        says(&watched, true);
        let kept = watched.lock().history_size();
        assert_eq!(kept, 2, "the screen kept other than what scrolled off");
        writes(&watched, "\x1b[2;6r\x1b[6;1H\r\na\r\nb\r\nc\r\nd");
        assert_eq!(stands(&watched).0, kept);
    }

    #[test]
    fn a_warded_view_is_on_the_newest_of_a_screen_that_cleared_what_scrolled_off() {
        let watched = watched();
        says(&watched, true);
        assert!(!watched.found_cleared(), "nothing was cleared yet");
        writes(&watched, "\x1b[3J\r\nline 15");
        assert_eq!(stands(&watched).0, 0, "it's back on a cleared screen");
        assert!(watched.found_cleared(), "the screen was cleared unseen");
        assert!(!watched.found_cleared(), "it's said cleared twice");
        writes(&watched, "\r\nline 16");
        assert_eq!(stands(&watched).0, 0, "it's back among lines drawn again");
        writes(&watched, "\r\nline 17");
        assert_eq!(stands(&watched).0, 0, "it's back among lines drawn again");
        // Until a look says anew that he's kept there.
        says(&watched, true);
        writes(&watched, "\r\nline 18");
        assert_eq!(stands(&watched).0, 1);
    }

    #[test]
    fn a_warded_view_is_where_it_was_once_a_full_screen_program_s_screen_is_given_back() {
        let watched = watched();
        says(&watched, true);
        writes(&watched, "\x1b[?1049h\x1b[Hother");
        assert_eq!(stands(&watched).0, 0, "the other screen is back");
        writes(&watched, "\r\nmore of it\x1b[?1049l");
        assert_eq!(stands(&watched), (0, 3));
        // And held from there, as it was before.
        writes(&watched, "\r\nline 15");
        assert_eq!(stands(&watched), (1, 2));
    }
}
