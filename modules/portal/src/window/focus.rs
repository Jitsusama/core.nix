//! The focus of the window's terminal, as the cell shown hears of
//! it. A program in a cell may ask its terminal to say when it
//! gains and loses the focus, and the window is that terminal: a
//! session's harness asks so, and says by it whether Joel is
//! looking at the session.
//!
//! A terminal says its focus only as it changes, and the window's
//! own says nothing as the window opens. So a cell shown in a
//! window that had the focus all along was told nothing, and its
//! session never read as looked at until he went to another window
//! and came back. The cell shown is told instead as a terminal that
//! shows several programs tells each: where the focus is as the
//! cell first asks, and each change after, once.
//!
//! A cell he leaves for another is hung up on and told nothing more
//! by the window: that its terminal has gone is its node's to say.
//!
//! The focus is also how the window knows he is away from it. A
//! window runs the program it opened with, so what an update
//! mended reached him only at a `:restart` he had to know to
//! type. Once its terminal has been without the focus for five
//! minutes, a window with a newer portal installed starts that one
//! in its place ([`crate::again`]), where nothing he would see is
//! lost by it: no key of his waiting on the next, the cell at its
//! newest, no record over it, and nothing he asked for still on
//! its way. What he had typed to the cell is the cell's and not
//! the window's, so a window left with the keys the cell's goes
//! too, and the one in its place has them the cell's again. That
//! one says so on the row under the line, and is without the focus
//! as this one was.
//!
//! The journal says of such a start what the window knows, that
//! its terminal was out of focus five minutes, and nothing of
//! him: one of 2026-12-13 was written down as begun with him
//! away while he sat at the desk, in another window.
//!
//! A terminal left in front keeps the focus however long he is
//! gone from the desk: an update of 2026-12-12 stood an hour
//! behind a window he had left so, until he came back and typed
//! `:restart`. So a window that keeps the focus is taken as left
//! once nothing of his has reached it for fifteen minutes, no key,
//! no pointer and no paste, and begins again where the same holds
//! of what it would lose. It is the longer wait because he may be
//! sat watching a cell work: what he would see is one frame drawn
//! anew and the row that says so. The one in its place has the
//! focus as this one had.
//!
//! And the focus is what the desktop's shell is told he looks at
//! the cell by ([`crate::shows`]), which rings no bell for one he
//! looks at. A focus passes over a window on its way to another,
//! carried by the pointer where the focus follows it: one such
//! pass of 2026-12-14 was said as his look for 1.3 s. So a focus
//! the terminal gains is his look only once it has stood a
//! glance's length, or at once at a key, a press of the pointer
//! or a paste of his; the pointer crossing the window is no more
//! than the pass itself.

use std::io::Write;
use std::time::{Duration, Instant};

use alacritty_terminal::term::TermMode;
use crossterm::event::{Event, KeyEventKind, MouseEvent, MouseEventKind};

use super::{Told, Window};
use crate::journal::keys::By;
use crate::modes::Mode;
use crate::{keys, newer};

/// How long the terminal is without the focus before he is taken
/// to be away from it.
pub(super) const AWAY: Duration = Duration::from_secs(300);

/// How long a terminal that keeps the focus goes with nothing of
/// his reaching the window before he is taken to be away from it
/// all the same.
pub(super) const STILL: Duration = Duration::from_mins(15);

/// How long a focus the terminal gains stands before he is taken
/// to look at the window, with nothing of his reaching it sooner.
pub(super) const GLANCE: Duration = Duration::from_secs(2);

/// Whether he is taken to look at the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    /// Its terminal is without the focus.
    Away,
    /// Its terminal gained the focus, and he looks at it from this
    /// time where it has the focus still.
    From(Instant),
    /// He looks at it.
    Here,
}

/// Whether the window's terminal has the focus, and what the cell
/// shown has been told of it.
#[derive(Debug)]
pub(super) struct Focus {
    /// Whether the terminal has it, as far as it has said: it says
    /// nothing as the window opens, when it's taken to have it.
    pub(super) has: bool,
    /// Which join was told last and what, since it asked to hear.
    /// A cell shown in another's place runs before it's first
    /// looked at here, and may have asked by then: the join's
    /// number keeps what the one before was told from being its.
    said: Option<(u64, bool)>,
    /// When the window next looks at whether to begin again: as
    /// long after its terminal lost the focus as he is away in, or
    /// after the last thing of his to reach it as he is still in.
    looks: Instant,
    /// Whether he is taken to look at the window, which its
    /// terminal having the focus doesn't say by itself.
    look: Look,
    /// Whether the terminal had the focus as the journal was last
    /// told where he looks.
    told: bool,
}

impl Focus {
    /// The focus of a window opened at `now`, or begun in the
    /// place of one left in front.
    pub(super) fn taken(now: Instant) -> Self {
        let (has, said, looks) = (true, None, now + STILL);
        let (look, told) = (Look::Here, has);
        Self {
            has,
            said,
            looks,
            look,
            told,
        }
    }

    /// The focus of a window that took another's place at `now`
    /// while he was away from it: its terminal says nothing as it
    /// opens, and is without the focus still.
    pub(super) fn left(now: Instant) -> Self {
        let (has, said, looks) = (false, None, now + AWAY);
        let (look, told) = (Look::Away, has);
        Self {
            has,
            said,
            looks,
            look,
            told,
        }
    }

    /// Takes what the terminal said of the focus at `at`.
    fn heard(&mut self, has: bool, at: Instant) {
        self.has = has;
        self.looks = at + if has { STILL } else { AWAY };
        self.look = match (has, self.look) {
            (false, _) => Look::Away,
            (true, Look::Away) => Look::From(at + GLANCE),
            (true, look) => look,
        };
    }

    /// Takes that a key, a press of the pointer or a paste of his
    /// reached the window: where its terminal has the focus he
    /// looks at it, however lately it gained it.
    fn acted(&mut self) {
        if self.has {
            self.look = Look::Here;
        }
    }

    /// Takes that the time is `now`: a focus gained that has stood
    /// a glance's length by then is his look.
    fn stood(&mut self, now: Instant) {
        if self.settles().is_some_and(|at| at <= now) {
            self.look = Look::Here;
        }
    }

    /// Whether he is taken to look at the window.
    pub(super) fn watched(&self) -> bool {
        self.look == Look::Here
    }

    /// When a focus gained comes to be his look, while it isn't
    /// yet: the window is woken then to say so.
    pub(super) fn settles(&self) -> Option<Instant> {
        match self.look {
            Look::From(at) => Some(at),
            Look::Away | Look::Here => None,
        }
    }

    /// Takes that something of his reached the window at `at`: he
    /// is at it, whatever its terminal said last.
    fn reached(&mut self, at: Instant) {
        self.looks = at + STILL;
    }

    /// When the window is next to look at whether to begin again.
    pub(super) fn looks(&self) -> Instant {
        self.looks
    }

    /// Whether he has been away long enough by `now`: a look that
    /// puts the next off as long as what is installed is read for.
    fn away(&mut self, now: Instant) -> bool {
        let due = now >= self.looks;
        if due {
            self.looks = now + newer::EVERY;
        }
        due
    }

    /// Whether the focus has changed hands since the journal was
    /// last told where he looks, which it is taken as told now.
    fn moved(&mut self) -> bool {
        let moved = self.has != self.told;
        self.told = self.has;
        moved
    }

    /// What the cell of this join is owed now, where anything:
    /// where the focus is, as it's first seen asking and as the
    /// focus changes. One that doesn't ask is owed nothing, and is
    /// owed it anew when it next asks.
    fn owes(&mut self, join: u64, asks: bool) -> Option<bool> {
        if !asks {
            self.said = None;
            return None;
        }
        let says = (join, self.has);
        (self.said != Some(says)).then(|| {
            self.said = Some(says);
            self.has
        })
    }
}

impl<Out: Write> Window<Out> {
    /// Tells the cell shown where the focus is, where it asked to
    /// hear and wasn't told so already. One that stops asking is
    /// told again when it next asks, as a harness begun again is.
    pub(super) fn says_the_focus(&mut self) {
        let asks = self.joined.mode().contains(TermMode::FOCUS_IN_OUT);
        if let Some(has) = self.focus.owes(self.join, asks) {
            self.joined.write(keys::focus(has));
        }
    }

    /// Takes what `told` says of the focus. A key of his, the
    /// pointer or a paste says he is at the window whatever its
    /// terminal said last: one that gained the focus as a window
    /// took another's place said so to neither.
    pub(super) fn hears_the_focus(&mut self, told: &Told) {
        match told {
            Told::Terminal(Event::FocusLost, at) => self.focus.heard(false, *at),
            Told::Terminal(Event::FocusGained, at) => self.focus.heard(true, *at),
            Told::Terminal(Event::Key(_) | Event::Mouse(_) | Event::Paste(_), at) => {
                self.focus.reached(*at);
            }
            _ => {}
        }
        // Whether he looks at it: at once by what his hands did
        // there, which the pointer crossing the window isn't, nor
        // a key let go, which reaches a window that takes the
        // focus as another shuts over a key he holds; and else
        // once the focus has stood, which the window is woken at.
        let crossing = MouseEventKind::Moved;
        match told {
            Told::Terminal(Event::Mouse(MouseEvent { kind, .. }), _) if *kind == crossing => {}
            Told::Terminal(Event::Key(key), _) if key.kind == KeyEventKind::Release => {}
            Told::Terminal(Event::Key(_) | Event::Mouse(_) | Event::Paste(_), at) => {
                self.focus.acted();
                self.touched(*at);
            }
            _ => {}
        }
        if let Told::Woke(at) = told {
            self.focus.stood(*at);
        }
    }

    /// Has the journal say what the desktop's shell is told of
    /// where he looks, where that `changed`, so a bell rung for a
    /// cell can be judged by what the shell had been told by then.
    /// The keys coming to the terminal or leaving it are said too,
    /// though nothing told changes by them: a focus gained is his
    /// look only once it has stood, and one that passed on sooner
    /// is then told from none that came.
    pub(super) fn journals_his_look(&mut self, changed: bool) {
        let moved = self.focus.moved();
        if changed || moved {
            let (looks, keys) = (self.shows.looked(), self.focus.has);
            self.journal.looked(&self.cell, looks, keys);
        }
    }

    /// Whether the newer portal installed takes this one's place
    /// now, at a wake-up come at `now`: he has been away from it
    /// long enough, or still long enough before it, and it holds
    /// nothing he'd find gone that he could see. A window that waits
    /// for its session stays: an update installs a newer portal and
    /// has sessions take up newer tools together, and the portal
    /// begun in its place would join a session not yet there. So
    /// does one left on a session that ended, which the portal
    /// begun in its place could not join, and would close on.
    pub(super) fn begins_again(&mut self, now: Instant) -> bool {
        if !self.focus.away(now) || !self.newer.stands() {
            return false;
        }
        let whose = matches!(self.modes.mode, Mode::Normal | Mode::Cell);
        let his = whose && !self.modes.waits();
        let newest = !self.reads_a_record() && self.joined.back() == 0;
        let asked = self.opening.is_some() || self.buffers.wanted().is_some();
        let waits = self.rejoins.wakes().is_some();
        let coming = asked || waits || self.counts_on().is_some();
        his && newest && !coming && !self.rests_on_an_end()
    }

    /// Has a window that took another's place while he was away,
    /// at `now`, say so until his next key, with the `build` it is
    /// where that is known, and be without the focus as that one
    /// was, or with it where that one was left in `front`. The
    /// keys are the cell's where he left that one `typing`, which
    /// the journal is told as keys that stay so: no key of his.
    pub fn began_again(&mut self, now: Instant, build: Option<String>, typing: bool, front: bool) {
        self.focus = if front {
            Focus::taken(now)
        } else {
            Focus::left(now)
        };
        if typing {
            self.modes.mode = Mode::Cell;
            self.says_who_he_types_to(false, By::Before);
        }
        let began = "the ostiole began again on a newer build".to_owned();
        let lost = "marks, registers and jumps are new".to_owned();
        let said = [Some(began), build, Some(lost)];
        self.modes.note = Some(said.into_iter().flatten().collect());
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{AWAY, Focus, STILL};
    use crate::newer;

    #[test]
    fn he_is_away_once_the_focus_has_been_gone_five_minutes_and_is_looked_for_each_minute() {
        let lost = Instant::now();
        let second = Duration::from_secs(1);
        assert_eq!(AWAY, Duration::from_secs(300), "not five minutes");
        let mut focus = Focus::taken(lost);
        assert_eq!(focus.looks(), lost + STILL, "a window in front");
        assert!(!focus.away(lost + AWAY), "away with the focus");
        focus.heard(false, lost);
        assert!(!focus.has, "the loss isn't kept");
        assert_eq!(focus.looks(), lost + AWAY);
        let short = AWAY.saturating_sub(second);
        assert!(!focus.away(lost + short), "away before the time");
        assert!(focus.away(lost + AWAY), "not away at the time");
        // The next look is as far off as what's installed is read for.
        let next = lost + AWAY + newer::EVERY;
        assert_eq!(focus.looks(), next);
        let within = lost + AWAY + newer::EVERY.saturating_sub(second);
        assert!(!focus.away(within), "looked for within the minute");
        assert!(focus.away(next), "not looked for at the minute");
        focus.heard(true, next);
        assert!(focus.has, "the gain isn't kept");
        assert_eq!(focus.looks(), next + STILL, "its look, the focus back");
        // One that took another's place is without it from its start.
        let mut left = Focus::left(lost);
        assert!(!left.has, "it took the focus");
        assert!(!left.away(lost), "away as it began");
        assert!(left.away(lost + AWAY), "not away five minutes on");
    }

    #[test]
    fn he_is_still_once_nothing_of_his_has_reached_a_window_in_front_for_fifteen_minutes() {
        let opened = Instant::now();
        let second = Duration::from_secs(1);
        assert_eq!(STILL, Duration::from_mins(15), "not fifteen minutes");
        let mut focus = Focus::taken(opened);
        let short = STILL.saturating_sub(second);
        assert!(!focus.away(opened + short), "still before the time");
        // Each thing of his that reaches it puts the time off whole,
        // with the focus or without.
        let key = opened + short;
        focus.reached(key);
        assert!(focus.has, "a key took the focus");
        assert!(!focus.away(key + short), "still fifteen minutes less one");
        assert!(focus.away(key + STILL), "not still at the time");
        assert_eq!(focus.looks(), key + STILL + newer::EVERY, "its next look");
        focus.heard(false, key);
        focus.reached(key + second);
        assert!(!focus.has, "a key gave the focus");
        assert_eq!(focus.looks(), key + second + STILL, "a key with it lost");
    }

    #[test]
    fn the_journal_is_owed_the_keys_only_as_they_change_hands_from_where_a_window_began() {
        let now = Instant::now();
        // A window begins with the keys where its terminal is taken
        // to have them, and owes the journal nothing of that.
        let mut front = Focus::taken(now);
        assert!(
            !front.moved(),
            "a window in front owed the keys it began with"
        );
        let mut left = Focus::left(now);
        assert!(
            !left.moved(),
            "a window left owed the keys it began without"
        );
        left.heard(true, now);
        assert!(left.moved(), "the keys coming weren't owed");
        assert!(!left.moved(), "the keys coming were owed twice");
        left.heard(false, now);
        assert!(left.moved(), "the keys going weren't owed");
        assert!(!left.moved(), "the keys going were owed twice");
    }

    #[test]
    fn a_cell_shown_in_another_s_place_is_told_though_it_asked_before_it_was_looked_at() {
        let mut focus = Focus::taken(Instant::now());
        assert_eq!(focus.owes(1, true), Some(true), "the first not told");
        assert_eq!(focus.owes(1, true), None, "the first told twice");
        // The next cell is running by the time the window looks at
        // it, and has asked: no look saw it not asking.
        assert_eq!(focus.owes(2, true), Some(true), "the next not told");
        focus.has = false;
        assert_eq!(focus.owes(2, true), Some(false), "the loss not told");
        assert_eq!(focus.owes(2, false), None, "told though not asking");
        assert_eq!(
            focus.owes(2, true),
            Some(false),
            "not told as it asks again"
        );
    }
}
