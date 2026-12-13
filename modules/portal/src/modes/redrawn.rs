//! His editor's key that draws its window again, whole: Ctrl+L,
//! apart from the rest of Normal's keys since that file is long.
//! Here it said it wasn't here, so a window another program had
//! written over had no key that drew it right again.

use super::{Does, Seek};

/// What Ctrl+L does in Normal: the window is drawn again whole, and
/// a search's matches are lit no more, as after his editor's `:noh`
/// (redrawn.neovim.txt, what Neovim 0.12.6 with no configuration did
/// by it). While he selects it draws again and no more: the matches
/// stay lit there, and what he selected stays his. A count before it
/// changes nothing, and the cursor stays where it is.
pub(super) fn again(selects: bool) -> Vec<Does> {
    let unlit = (!selects).then_some(Does::Seek(Seek::Unlights));
    unlit.into_iter().chain([Does::Redraws]).collect()
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyCode;

    use super::super::tests::{letter, normal, noted};
    use super::*;
    use crate::pressed::{CONTROL, key, pressed};

    /// What Neovim 0.12.6 with no configuration did by each run of
    /// keys over three lines, its search lighting what it finds:
    /// whether the matches were lit after, the mode it was left in
    /// and where its cursor stood.
    const REDRAWN: &str = include_str!("redrawn.neovim.txt");

    /// What his editor was left as by `keys`.
    fn left(keys: &str) -> Option<&'static str> {
        let keys = format!("{keys} -> ");
        REDRAWN.lines().find_map(|line| line.strip_prefix(&keys))
    }

    #[test]
    fn ctrl_l_lights_a_search_s_matches_no_more_as_his_editor_s_and_says_nothing() {
        assert_eq!(left("/two<CR>"), Some("lit n 1,4"), "his editor's search");
        for counted in ["", "3"] {
            let asked = format!("/two<CR>{counted}<C-l>");
            assert_eq!(left(&asked), Some("unlit n 1,4"), "his editor's {asked}");
            let mut modes = normal();
            let mut keys: Vec<_> = counted.chars().map(letter).collect();
            keys.push(key(KeyCode::Char('l'), CONTROL));
            let did = pressed(&mut modes, &keys);
            let unlights = Does::Seek(Seek::Unlights);
            assert_eq!(did, [unlights, Does::Redraws], "what {counted}Ctrl+L did");
            let said = noted(&modes);
            assert!(said.is_empty(), "{counted}Ctrl+L said {said:?}");
        }
    }

    #[test]
    fn ctrl_l_over_a_selection_leaves_it_and_the_matches_as_his_editor_s_does() {
        for began in ['v', 'V'] {
            let asked = format!("/two<CR>{began}<C-l>");
            let stays = format!("lit {began} 1,4");
            assert_eq!(left(&asked), Some(stays.as_str()), "his editor's {asked}");
            let mut modes = normal();
            let keys = [letter(began), key(KeyCode::Char('l'), CONTROL)];
            let did = pressed(&mut modes, &keys);
            let unlights = Does::Seek(Seek::Unlights);
            assert!(!did.contains(&unlights), "{began} Ctrl+L unlit the matches");
            assert_eq!(did.len(), 2, "{began} Ctrl+L did {did:?}");
            let drew = did.last() == Some(&Does::Redraws);
            assert!(drew, "{began} Ctrl+L drew nothing again: {did:?}");
            assert!(modes.selects().is_some(), "Ctrl+L ended the selection");
            let said = noted(&modes);
            assert!(said.is_empty(), "{began} Ctrl+L said {said:?}");
        }
    }
}
