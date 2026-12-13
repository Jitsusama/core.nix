//! What Normal's leader takes after it. Space is his editor's
//! leader and the window's: it waits for a verb's letter, the ones
//! the key map lists as verbs (`chords`), and any other key after
//! it says it isn't here and names them.
//!
//! Its `i` is his editor's group of keys for its own insides, and
//! waits for one key more (his portal's journal of 11 and 12
//! December 2026 holds "Space i not here" five times). Two of that
//! group's keys have something to show here. `n` shows what the
//! line said before, as `:messages` does, where his editor's shows
//! its notifications so far. `k` shows every key here, where his
//! finds a key by what it does. Any other key after it says it
//! isn't here and names those two, as a key that's no verb is
//! answered after the leader alone.
//!
//! Either names what it takes once it has waited as long as his
//! editor's list of keys does (verbs.rs). Where the leader's verbs
//! are named already its `i` names its own at once, as that list
//! goes on to a group's keys when the group's key is pressed.

use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Does, Mode, Modes, Pressed, Step, named};
use crate::verbs::{self, Lead, Verb};
use crate::{keys, language};

/// The leader's `i` as a pair's first key, while it waits for its
/// own: a letter no key types, so no pair of Vim's is taken for it.
const INSIDE: char = '\u{e000}';

impl Modes {
    /// When what the leader takes, or its `i`, is to be named, while
    /// either waits unnamed.
    pub(super) fn names(&self) -> Option<Instant> {
        match self.pair {
            Some((' ' | INSIDE, pressed)) if !self.lists => Some(pressed + language::which_key()),
            _ => None,
        }
    }

    /// The verbs named now, where any are: the leader's with its
    /// `i` under them, or those its `i` takes while that waits.
    pub fn naming(&self) -> Option<&'static [Verb]> {
        let inside = matches!(self.pair, Some((INSIDE, _)));
        let lead = if inside { Lead::Inside } else { Lead::Leader };
        self.lists.then(|| verbs::shown(lead))
    }

    /// What a key does after the leader, or after the leader's `i`.
    /// It's nothing where neither waited, and where the leader is
    /// held or pressed again, which is the leader waiting still.
    /// `listed` is whether the leader's verbs were named as the key
    /// came.
    pub(super) fn led(
        &mut self,
        first: Option<char>,
        key: &KeyEvent,
        (now, listed): (Instant, bool),
    ) -> Option<Vec<Does>> {
        let plain = key.modifiers.difference(KeyModifiers::SHIFT).is_empty();
        let did = match (first?, key.code) {
            (' ' | INSIDE, KeyCode::Esc) => vec![],
            (' ', KeyCode::Char(' ')) if plain => return None,
            (' ', KeyCode::Char('f')) if plain => {
                self.mode = Mode::Find(String::new());
                vec![Does::Choose(Step::First)]
            }
            (' ', KeyCode::Char('w')) if plain => vec![Does::Leave],
            (' ', KeyCode::Char(verb @ ('b' | 'n'))) if plain => {
                // Held, the letter would say it isn't here over the
                // cell opened.
                self.asked = Some((key.code, now, Pressed::Once));
                vec![if verb == 'b' { Does::Back } else { Does::Next }]
            }
            // His editor's key for every key there, and its key
            // for finding one among its insides.
            (' ', KeyCode::Char('?')) | (INSIDE, KeyCode::Char('k')) if plain => {
                self.floated(Does::Keys)
            }
            (' ', KeyCode::Char('i')) if plain => {
                self.pair = Some((INSIDE, now));
                self.lists = listed;
                vec![]
            }
            (INSIDE, KeyCode::Char('n')) if plain => {
                let (clear, newest) = (false, None);
                vec![Does::Messages { clear, newest }]
            }
            // The chord to the next cell that needs him goes there
            // after a chord half pressed, as from Normal.
            (INSIDE, _) if keys::asks_next(key) => return None,
            (waited @ (' ' | INSIDE), _) => {
                let (after, lead) = if waited == INSIDE {
                    ("Space i", Lead::Inside)
                } else {
                    ("Space", Lead::Leader)
                };
                let not_here = format!("{after} {} not here", named(key));
                let takes = verbs::on_a_line(verbs::shown(lead));
                self.note = Some([not_here].into_iter().chain(takes).collect());
                vec![]
            }
            _ => return None,
        };
        Some(did)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::tests::{letter, normal, noted, pi};
    use super::*;
    use crate::pressed::{ALT, CONTROL, NONE, key, pressed};

    #[test]
    fn the_leader_s_i_names_its_keys_once_it_has_waited_and_at_once_where_the_leader_s_were() {
        let which = language::which_key();
        let (led, inside) = (verbs::shown(Lead::Leader), verbs::shown(Lead::Inside));
        assert_ne!(led, inside, "the two leads take the same");
        // Each key the leader's float names that is no verb of its
        // waits for a key of its own, and says nothing.
        let leads = led
            .iter()
            .filter(|lead| !verbs::after(Lead::Leader).contains(lead));
        let leads: Vec<char> = leads.map(|lead| lead.key).collect();
        assert_eq!(leads, ['i'], "the keys the float names as leading on");
        for lead in leads {
            let mut modes = normal();
            assert_eq!(
                pressed(&mut modes, &[letter(' '), letter(lead)]),
                [],
                "{lead}"
            );
            assert_eq!(modes.note, None, "{lead} said something");
            assert!(modes.wakes().is_some(), "{lead} waits for no key");
        }
        // Pressed before the leader's verbs were named, it waits
        // its own time, counted from its own press.
        let mut modes = normal();
        let began = Instant::now();
        let then = began + which / 2;
        assert_eq!(modes.take(&letter(' '), pi(), began), [], "the leader");
        assert_eq!(modes.take(&letter('i'), pi(), then), [], "its i");
        assert_eq!(modes.naming(), None, "named at once");
        assert_eq!(modes.wakes(), Some(then + which), "when it's woken");
        modes.woke(began + which);
        assert_eq!(modes.naming(), None, "named by the leader's time");
        modes.woke(then + which);
        assert_eq!(modes.naming(), Some(inside), "what is named after its wait");
        assert_eq!(modes.wakes(), None, "it asked to be woken once named");
        // A key ends the naming, whether it's one of the two or not.
        let later = then + Duration::from_secs(60);
        assert_eq!(
            modes.take(&letter('x'), pi(), later),
            [],
            "a key that is neither"
        );
        assert_eq!(modes.naming(), None, "still named after a key");
        assert_eq!(modes.wakes(), None, "a wait outlived the key");
        // After the leader's verbs are named, its i names its own at
        // once, and Escape ends that.
        let mut modes = normal();
        assert_eq!(modes.take(&letter(' '), pi(), began), [], "the leader");
        modes.woke(began + which);
        assert_eq!(modes.naming(), Some(led), "the leader's verbs, named");
        assert_eq!(modes.take(&letter('i'), pi(), later), [], "its i");
        assert_eq!(
            modes.naming(),
            Some(inside),
            "its i's weren't named at once"
        );
        assert_eq!(
            modes.take(&key(KeyCode::Esc, NONE), pi(), later),
            [],
            "Escape"
        );
        assert_eq!(
            (modes.naming(), modes.wakes()),
            (None, None),
            "after Escape"
        );
        // And a time that comes with neither waiting names nothing.
        modes.woke(later + which);
        assert_eq!(modes.naming(), None, "named with nothing waiting");
    }

    #[test]
    fn the_leader_s_i_waits_for_n_or_k_and_names_them_to_any_other_key() {
        // It waits and says nothing, as a pair's first key does.
        let mut modes = normal();
        let did = pressed(&mut modes, &[letter(' '), letter('i')]);
        assert_eq!(did, [], "the leader's i did something");
        assert_eq!(modes.note, None, "the leader's i said something");
        assert!(modes.waits(), "the leader's i didn't wait");
        assert_eq!(modes.mode, Mode::Normal, "the leader's i typed");
        // Then n shows what the line said before, every note of it.
        let shows = Does::Messages {
            clear: false,
            newest: None,
        };
        let did = pressed(&mut modes, &[letter('n')]);
        assert_eq!(did, std::slice::from_ref(&shows), "what Space i n did");
        assert_eq!(modes.mode, Mode::Normal, "the mode after Space i n");
        assert!(!modes.waits(), "Space i n left a key waiting");
        // And k every key here, the keys the list's as after Space ?.
        let mut modes = normal();
        let keys = [letter(' '), letter('i'), letter('k')];
        assert_eq!(pressed(&mut modes, &keys), [Does::Keys], "Space i k");
        assert_eq!(modes.mode, Mode::Listed(String::new()), "after Space i k");
        // Any other key isn't here, and the two that are are named.
        let others = [
            (letter('x'), "Space i x not here"),
            (letter('N'), "Space i N not here"),
            (letter(' '), "Space i Space not here"),
            (key(KeyCode::Char('n'), CONTROL), "Space i Ctrl+n not here"),
            (key(KeyCode::Char('k'), CONTROL), "Space i Ctrl+k not here"),
        ];
        for (other, said) in others {
            let mut modes = normal();
            let did = pressed(&mut modes, &[letter(' '), letter('i'), other]);
            assert_eq!(did, [], "{said}, and yet it did something");
            assert_eq!(noted(&modes), [said, "n notes", "k keys"], "its note");
            assert!(!modes.waits(), "after {said} a key still waited");
        }
        // Escape lets it go and says nothing, and the n after it is
        // Normal's own.
        let mut modes = normal();
        let keys = [letter(' '), letter('i'), key(KeyCode::Esc, NONE)];
        assert_eq!(pressed(&mut modes, &keys), [], "Escape after Space i");
        assert_eq!(modes.note, None, "Escape after Space i said something");
        let after = pressed(&mut modes, &[letter('n')]);
        assert!(!after.contains(&shows), "n after Escape was Space i's");
        // The chord to the next cell that needs him is that chord
        // still, and is none of the i's.
        let mut modes = normal();
        let next = key(KeyCode::Char('n'), ALT);
        let did = pressed(&mut modes, &[letter(' '), letter('i'), next]);
        assert_eq!(did, [Does::Next], "Alt+n after Space i");
        assert_eq!(modes.note, None, "Alt+n after Space i said something");
        // An i with no leader before it is no part of this.
        let mut modes = normal();
        let after = pressed(&mut modes, &[letter('i'), letter('n')]);
        assert!(!after.contains(&shows), "i n with no leader showed them");
    }

    #[test]
    fn the_key_map_lists_what_the_leader_s_i_takes() {
        let listed = crate::chords::every();
        let rows = [
            (
                "Space i n",
                "Show what the line said before, as :messages does",
            ),
            ("Space i k", "Show every key here"),
        ];
        for (chord, does) in rows {
            let row = listed.iter().find(|row| row[0] == chord);
            let row = row.unwrap_or_else(|| panic!("the key map has no row for {chord}"));
            assert_eq!(row[1], does, "what the key map says {chord} does");
            assert_eq!(row[2], "", "where the key map says {chord} works");
        }
    }
}
