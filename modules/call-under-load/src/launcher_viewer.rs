//! What the launcher's lines say of an opening over a picture or video
//! viewer, which is that viewer's command line and not his chord for
//! the launcher: which lines are such an opening's, told by its frame's
//! line, and what each is counted as, apart from his chord's. Held to
//! no bar, it still shows a hang of the shell's: one a second or more
//! until it could be used is timed by the hour as his chord's is.

use super::{Ended, HUNG, LONGEST, Read, Said, USABLE_WITHIN, cut};

/// An opening over a viewer whose frame's line was read, until the two
/// lines that follow it are: the one on screen and the one that tells
/// it usable or not. The launcher writes the first as niri answers and
/// the second at a tick of its own watch, so either may come first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewer {
    /// When its frame's line was written, in s.
    took: f64,
    /// Whether its line on screen was read.
    shown: bool,
    /// Whether the line that tells it usable or not was.
    told: bool,
}

impl Viewer {
    /// One whose frame's line was written at `took` s, neither of its
    /// later lines read yet.
    pub(super) fn begun(took: f64) -> Self {
        Self {
            took,
            shown: false,
            told: false,
        }
    }
}

impl Read {
    /// Whether a line written at `at` s is the viewer's opening's own:
    /// the one `on_screen`, or the one that tells it usable or not,
    /// each owed once after its frame's line, in either order. The
    /// frame's word is kept until both were read. A second line of
    /// either kind is another opening's, its own frame's line lost, and
    /// so is one written past the longest an opening is watched, as
    /// where the shell started again between them: each ends the word
    /// and is no viewer's.
    pub(super) fn viewers(&mut self, at: f64, on_screen: bool) -> bool {
        let Some(mut viewer) = self.over_viewer.take() else {
            return false;
        };
        let soon = at - viewer.took <= LONGEST / 1000.0;
        let read = if on_screen {
            &mut viewer.shown
        } else {
            &mut viewer.told
        };
        if !soon || *read {
            return false;
        }
        *read = true;
        if !(viewer.shown && viewer.told) {
            self.over_viewer = Some(viewer);
        }
        true
    }

    /// Counts what a line `said` of an opening over a viewer apart from
    /// his chord's, saying whether it did: a usable time no opening
    /// takes, and a line reworded past its wait, are left to be counted
    /// as any opening's, and counted as a viewer's besides, so the
    /// hour doesn't take one for a chord's opening that said whether
    /// it could be used. One never told usable keeps the earliest its
    /// line says where that is past the bar: it was at least that
    /// late, and a second or more late it is timed (`viewer_hangs`).
    /// One whose earliest time is under a second, or that says none,
    /// and that ran a second or more, or sat behind a stall, is
    /// counted as slow: held to no bar, it would otherwise hide a hang
    /// of the shell's. Its `text` is kept where it is the first to
    /// say no time past the bar, or the first to say one.
    pub(super) fn of_a_viewer(&mut self, said: Said, text: &str) -> bool {
        match said {
            Said::OnScreen(ms) => {
                self.viewer_shown_over += usize::from(ms > LONGEST);
                self.viewer_shown.push(ms.min(LONGEST));
            }
            Said::Usable(ms) if ms <= LONGEST => self.viewer.push(ms),
            Said::Untold(waited, how) if how != Ended::Reworded => {
                self.viewer_untold += 1;
                let least = match how {
                    Ended::Before(before) | Ended::Stalled(before) => before.min(waited),
                    Ended::Unbounded | Ended::Reworded => 0.0,
                };
                if least > USABLE_WITHIN {
                    self.viewer_over += usize::from(least > LONGEST);
                    self.viewer_late.push(least.min(LONGEST));
                }
                let hung = waited >= HUNG || matches!(how, Ended::Stalled(_));
                if hung && least < HUNG {
                    self.viewer_slow += 1;
                    let first = if least <= USABLE_WITHIN {
                        &mut self.first_slow
                    } else {
                        &mut self.first_viewer_slow
                    };
                    first.get_or_insert_with(|| cut(text));
                }
            }
            _ => {
                self.viewer_unread += 1;
                return false;
            }
        }
        true
    }

    /// The ms until each opening over a viewer could be used that ran a
    /// second or more, told usable or by the earliest its line says: a
    /// hang of the shell's whoever opened the launcher.
    #[must_use]
    pub fn viewer_hangs(&self) -> Vec<f64> {
        let took = self.viewer.iter().chain(&self.viewer_late);
        took.copied().filter(|ms| *ms >= HUNG).collect()
    }
}
