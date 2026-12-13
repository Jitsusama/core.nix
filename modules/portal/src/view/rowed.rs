//! A row of the view by its place in it, as his editor's H, M and L
//! name one: where the window's own cursor goes at each, and the
//! line `y` takes to before one.

use alacritty_terminal::index::Line;
use alacritty_terminal::term::Term;

use super::{Bare, Window, gone, show};
use crate::folds::Hidden;
use crate::modes::Put;

/// The row of the view one of the three names: so many rows from
/// its first, the first where none is counted; so many from the
/// last line it shows; or the middle one of the lines it shows,
/// whatever is counted. A count past the view goes on down the
/// screen's lines, or up them, as far as they go.
fn named(window: Window, at: Put, count: u32) -> i32 {
    let last = (window.under() - 1).min(window.lines);
    let by = i32::try_from(count).unwrap_or(i32::MAX).saturating_sub(1);
    match at {
        Put::Top => window.first.saturating_add(by).min(window.lines),
        // Vim's middle: of an even count of lines, the upper of two.
        Put::Middle => window.first + (last - window.first) / 2,
        Put::Bottom => last.saturating_sub(by).max(1),
    }
}

/// Takes the window's own cursor to a row of the view, as his
/// editor's H, M and L do (`named`). The cursor is then kept from
/// the view's edges as it is once a key has moved the view, so with
/// his margin H stops four rows under the first and L four over the
/// last, but at an end of the screen. The view stays, unless the
/// window, looking again as it does after a cursor that went to
/// another line, goes after it: one too short for both margins may.
pub fn onto<T>(screen: &mut Term<T>, hidden: &Hidden, bare: &Bare, at: Put, count: u32) {
    let (window, line) = Window::of(screen, hidden, bare);
    let kept = window.keeps(named(window, at, count));
    if kept != line {
        screen.vi_mode_cursor.point.line = Line(hidden.line(kept) - gone(screen) - 1);
        show(screen, hidden, bare, window.settles(kept));
    }
}

/// The line `y` takes to before H, M or L, counted as the cursor's
/// own `G` counts one, the oldest the screen keeps being the first.
/// It's the row the key names itself and none kept from the view's
/// edges: his editor keeps its margin only where no operator waits,
/// so `y H` takes from the first row shown.
pub fn line_onto<T>(screen: &Term<T>, hidden: &Hidden, bare: &Bare, at: Put, count: u32) -> u32 {
    let (window, _) = Window::of(screen, hidden, bare);
    u32::try_from(hidden.line(named(window, at, count))).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::index::{Column, Point};

    use super::super::bring;
    use super::super::tests::{first_and_cursor, from, written};
    use super::*;
    use crate::modes::{Span, Taken};
    use crate::objects::operated;

    /// What Neovim 0.12.6 copies at `y` before H, M and L, alone
    /// and after counts, in a window of ten rows and of six over
    /// twenty-four lines, with his margin of four and `startofline`
    /// off: from every first line shown and every line its cursor
    /// may hold there. Each ask says the window's rows, its first
    /// line and the cursor's, the keys, the first and the last line
    /// copied, and then the cursor's line and the first shown.
    const ROWED: &str = include_str!("rowed.neovim.txt");

    /// The row a key of the three names, and the count its figures
    /// come to: one before the `y` and one after it are multiplied.
    fn asked(keys: &str) -> (Put, u32) {
        let at = match keys.chars().last() {
            Some('H') => Put::Top,
            Some('M') => Put::Middle,
            _ => Put::Bottom,
        };
        let counts = keys.split(|key: char| !key.is_ascii_digit());
        let count = counts
            .filter_map(|count| count.parse::<u32>().ok())
            .product();
        (at, count)
    }

    #[test]
    fn y_before_h_m_and_l_takes_the_lines_neovim_s_does_and_rests_where_it_does() {
        let hidden = Hidden::default();
        let mut asks = 0;
        for ask in ROWED.split_whitespace() {
            let parts: Vec<&str> = ask.split([',', ';', '=', '-', '@']).collect();
            let &[rows, top, line, keys, first, last, rests, shows] = &parts[..] else {
                panic!("an ask of eight parts: {ask}");
            };
            let number = |part: &str| part.parse::<i32>().expect("a number");
            let (mut screen, bare) = (written(24, rows.parse().expect("rows")), Bare::default());
            from(&mut screen, &bare, number(top) - 1);
            let stands = Line(number(line) - 1 - gone(&screen));
            screen.vi_mode_cursor.point = Point::new(stands, Column(0));
            let (at, count) = asked(keys);
            let to = line_onto(&screen, &hidden, &bare, at, count);
            let took = operated(&screen, screen.vi_mode_cursor.point, Taken::Line, to);
            let held = took.held.map(|((first, last), span)| {
                let line = |square: Point| square.line.0 + gone(&screen) + 1;
                (line(first), line(last), span)
            });
            assert_eq!(
                held,
                Some((number(first), number(last), Span::Lines)),
                "what {ask} copies"
            );
            screen.vi_mode_cursor.point.line = took.goes.line;
            bring(&mut screen, &hidden, &bare);
            assert_eq!(
                first_and_cursor(&screen, &bare),
                (number(shows) - 1, number(rests) - 1),
                "where {ask} rests, and the first row shown then"
            );
            asks += 1;
        }
        assert_eq!(asks, 630, "asks answered");
    }
}
