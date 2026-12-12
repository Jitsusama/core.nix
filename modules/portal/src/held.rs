//! An end held on the screen until Return, where the line asked
//! for one to be (`--hold`, as the launcher's row runs it): a window
//! the launcher opened closes with its command, so what the end said
//! would go before Joel could read it. What lets it go is a key he
//! pressed once he could have read it, and a signal or a terminal
//! gone, which leave nobody to hold it for.

use std::io::{self, IsTerminal, Write};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::terminal;

use crate::window::{self, Told};

/// How long a pause in what's typed ends what was typed before Joel
/// could have read an end said: the half second the window gives a
/// cell it has just opened (modes.rs says why that long).
const UNREAD: Duration = Duration::from_millis(500);

/// What a window hears, and the way to say more to it.
pub type Heard = (Sender<Told>, Receiver<Told>);

/// Whether a key closes a window held on its end: Return, and the two
/// that end a program in a terminal, which reach it as keys here.
fn closes(key: &KeyEvent) -> bool {
    let ends =
        key.modifiers == KeyModifiers::CONTROL && matches!(key.code, KeyCode::Char('c' | 'd'));
    key.kind != KeyEventKind::Release && (key.code == KeyCode::Enter || ends)
}

/// A window held on its end, and when something was last typed at it
/// that Joel typed before he could have read the end: from when the
/// end was said, until half a second passes with nothing typed.
struct Held(Option<Instant>);

impl Held {
    /// Whether something heard lets the window go. A key or a paste
    /// read in the half second after the words were written, or
    /// before, was typed before he could have read them, the Return
    /// that picked the launcher's row among them, and so was all he
    /// typed on from it without a pause of that long: none of it lets
    /// go. A terminal that can't be read, or a signal, leaves nobody
    /// to hold it for.
    fn lets_go(&mut self, heard: &Told) -> bool {
        let (key, at) = match heard {
            Told::Terminal(Event::Key(key), at) if key.kind != KeyEventKind::Release => {
                (Some(key), *at)
            }
            Told::Terminal(Event::Paste(_), at) => (None, *at),
            Told::Deaf | Told::Stop => return true,
            _ => return false,
        };
        if let Some(last) = self.0 {
            if at.saturating_duration_since(last) <= UNREAD {
                self.0 = Some(last.max(at));
                return false;
            }
            self.0 = None;
        }
        key.is_some_and(closes)
    }
}

/// Waits out a window held on its end, said at `shown`, hearing from
/// `told` until something lets it go or nobody is left to say anything.
fn held_for(told: impl IntoIterator<Item = Told>, shown: Instant) {
    let mut held = Held(Some(shown));
    let _ = told.into_iter().find(|heard| held.lets_go(heard));
}

/// Keeps what the end said on the screen until Return, where there's a
/// terminal to read one from.
///
/// The keys come by what the window heard. A thread that reads the
/// terminal is always started here: where a window ran, the thread
/// that read its keys is still waiting on the terminal's next, and the
/// two read through the one reader crossterm keeps under its lock, so
/// each key is heard once whichever takes it, which two readers of the
/// terminal itself couldn't promise. The signals are asked for here
/// too, since with no window run nothing has yet: one that came with
/// the terminal raw and nothing listening would end the portal with it
/// left so. Where a window did ask, each signal is said twice, and
/// the first lets go. They are asked for before the line is said, so
/// the line is a true sign that the hold is listening: a signal sent
/// on seeing it is never one nothing had asked for yet.
pub fn until_return((tell, told): Heard) {
    if !(io::stdin().is_terminal() && io::stderr().is_terminal()) {
        return;
    }
    if window::stops(tell.clone()).is_err() {
        return;
    }
    if writeln!(io::stderr().lock(), "\nReturn closes this window.").is_err() {
        return;
    }
    if terminal::enable_raw_mode().is_err() {
        return;
    }
    let shown = Instant::now();
    window::reads(tell, shown);
    held_for(told.iter(), shown);
    let _ = terminal::disable_raw_mode();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_end_is_closed_by_return_and_by_the_keys_that_end_a_program() {
        let pressed = |code, modifiers| KeyEvent::new(code, modifiers);
        let (none, control) = (KeyModifiers::NONE, KeyModifiers::CONTROL);
        for key in [
            pressed(KeyCode::Enter, none),
            pressed(KeyCode::Char('c'), control),
            pressed(KeyCode::Char('d'), control),
        ] {
            assert!(closes(&key), "{key:?} left the window held");
        }
        let let_go = KeyEvent::new_with_kind(KeyCode::Enter, none, KeyEventKind::Release);
        for key in [
            pressed(KeyCode::Char('c'), none),
            pressed(KeyCode::Char(' '), none),
            pressed(KeyCode::Esc, none),
            let_go,
        ] {
            assert!(!closes(&key), "{key:?} closed a window held for Return");
        }
    }

    /// Return, as a terminal that read it `after` the end was said
    /// says it.
    fn returned(shown: Instant, after: Duration) -> Told {
        let key = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
        Told::Terminal(Event::Key(key), shown + after)
    }

    #[test]
    fn a_held_end_is_let_go_by_no_key_read_before_it_could_have_been_read() {
        let shown = Instant::now();
        let before = shown.checked_sub(Duration::from_secs(1)).unwrap_or(shown);
        let early = Told::Terminal(
            Event::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            before,
        );
        for early in [
            early,
            returned(shown, Duration::ZERO),
            returned(shown, UNREAD),
        ] {
            assert!(
                !Held(Some(shown)).lets_go(&early),
                "a Return read before the end could be let it go"
            );
        }
        let read = UNREAD + Duration::from_millis(1);
        assert!(
            Held(Some(shown)).lets_go(&returned(shown, read)),
            "a Return read once the end could be read kept it held"
        );
        // A signal and a terminal gone each let it go whenever they come.
        for (gone, what) in [(Told::Stop, "a signal"), (Told::Deaf, "a terminal gone")] {
            assert!(Held(Some(shown)).lets_go(&gone), "{what} kept the end held");
        }
        assert!(
            !Held(Some(shown)).lets_go(&Told::Woke(shown + UNREAD * 2)),
            "a clock's waking let the end go"
        );
    }

    #[test]
    fn a_held_end_is_let_go_by_nothing_typed_on_from_before_it_could_be_read() {
        let shown = Instant::now();
        let step = UNREAD * 4 / 5;
        let letter = |after| {
            let key = KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE);
            Told::Terminal(Event::Key(key), shown + after)
        };
        // Return held down, or typed again and again, from before the
        // end was said: each comes sooner than half a second after the
        // last, a paste and a letter among them, and long after the
        // end was said. Then a pause, a letter that closes nothing,
        // and the Return that does, with one more that nobody hears.
        let pasted = Told::Terminal(Event::Paste("y\n".to_owned()), shown + step * 3);
        let heard = [
            returned(shown, step),
            returned(shown, step * 2),
            pasted,
            letter(step * 4),
            returned(shown, step * 5),
            letter(step * 7),
            returned(shown, step * 7),
            returned(shown, step * 8),
        ];
        let mut heard = heard.into_iter();
        held_for(&mut heard, shown);
        assert_eq!(
            heard.count(),
            1,
            "the window wasn't let go by the first Return after a pause, and by that alone"
        );
        // With nobody left to say anything it waits on nothing.
        held_for([returned(shown, Duration::ZERO)], shown);
    }
}
