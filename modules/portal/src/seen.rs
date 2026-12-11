//! What Joel has seen of each cell: the turn it had last taken while
//! a window showed it, kept in a file of the realm's under the state
//! folder. The node says when each cell last took a turn and nothing
//! of what he has looked at, so the portal keeps that itself, and the
//! finder lists as changed each cell he was in that has taken a turn
//! since. A cell no window has shown isn't one he left, and is never
//! among them: every cell there is has its own list. Once the node
//! says what he has seen, this file gives way to it.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::cells;
use crate::last;
use crate::node;
use crate::wrote;

/// The most of the file that is read, in bytes: past what the most
/// cells kept could fill, each an address and an instant.
const LONGEST: u64 = 64 * 1024;

/// The most cells the file keeps. Past it the ones whose last turns
/// are oldest are let go: a cell that has taken none since that many
/// others have is one he follows no more.
const MOST: usize = 512;

/// What he has seen of each cell, and where that's kept.
#[derive(Debug, Default)]
pub struct Seen {
    /// The realm's file, or none where nothing names a state folder or
    /// a realm: what he saw is then held for as long as the window is,
    /// and nothing is kept or read.
    file: Option<PathBuf>,
    /// The turn each cell had last taken as a window last showed it,
    /// by its address, as `cells::instant` puts it; empty where it had
    /// taken none.
    turns: HashMap<String, String>,
}

impl Seen {
    /// What the file of `realm` under the state folder holds. A realm
    /// whose name isn't a plain one names no file, since such a name
    /// would be read here as a path out of the folder.
    pub fn of(state: Option<&Path>, realm: Option<&str>) -> Self {
        let realm = realm.filter(|realm| node::plain(realm));
        let mut seen = Self {
            file: state
                .zip(realm)
                .map(|(state, realm)| state.join("portal/seen").join(realm)),
            turns: HashMap::new(),
        };
        seen.read();
        seen
    }

    /// Takes in what the file holds now, which another window of the
    /// realm's may have written since: of two turns seen of one cell
    /// the later stands. A file that can't be read, or holds something
    /// else, adds nothing.
    pub fn read(&mut self) {
        let Some(file) = &self.file else { return };
        let mut kept = String::new();
        // A link there is no file of the portal's: what it names
        // isn't read, so it is never written back where another
        // could read it.
        let read =
            wrote::opened(file).and_then(|file| file.take(LONGEST).read_to_string(&mut kept));
        if read.is_err() {
            return;
        }
        // A line the most that's read cuts short would say an earlier
        // turn than was seen, and its cell changed: only the lines
        // that end are taken.
        let whole = kept.rsplit_once('\n').map_or("", |(whole, _)| whole);
        for line in whole.lines() {
            let mut words = line.split_whitespace();
            // A first word that is no plain address is nothing this
            // wrote, and what's read is written back at the next
            // cell seen: the line is left out, so no word of
            // another's making is ever written as his.
            if let Some(address) = words.next().filter(|word| node::plain(word)) {
                // No second word is a cell seen before it took any
                // turn. One that isn't an instant is nothing this
                // wrote: read as no turn it would list its cell as
                // changed for good, so the line is left out.
                let turn = words.next().map_or(Some(String::new()), cells::instant);
                if let Some(turn) = turn {
                    self.take(address, turn);
                }
            }
        }
    }

    /// Holds `turn` as the last seen of the cell at `address` where
    /// it's later than the one held, or none is, and says whether it
    /// did.
    fn take(&mut self, address: &str, turn: String) -> bool {
        match self.turns.get_mut(address) {
            Some(seen) if *seen >= turn => false,
            Some(seen) => {
                *seen = turn;
                true
            }
            None => {
                self.turns.insert(address.to_owned(), turn);
                true
            }
        }
    }

    /// Notes that a window shows the cell at `address`, which has last
    /// taken `turn`, or none. It's written only where that's news, so
    /// a cell that sits before him unchanged writes nothing, and what
    /// other windows of the realm's saw meanwhile is kept with it.
    pub fn saw(&mut self, address: &str, turn: Option<&str>) {
        // An address is one word wherever the node gives one; anything
        // else couldn't be read back as the line it was written on.
        let word = !address.is_empty() && !address.contains(char::is_whitespace);
        if !word || !self.take(address, turn.unwrap_or_default().to_owned()) {
            return;
        }
        self.read();
        self.write();
    }

    /// Notes what was seen of the cell at `from` as seen of it at
    /// `to`, the address the node holds its session under now: a cell
    /// named anew is the one he was in, and a turn it takes since is
    /// still news of it. Where `to` has a turn seen already the later
    /// of the two stands. `from` names no cell any more, so it's
    /// dropped rather than left to fill the file; another window of
    /// the realm's that has it in hand and follows nothing writes it
    /// back, where it's let go with the oldest once the file is full.
    pub fn follows(&mut self, from: &str, to: &str) {
        self.read();
        let Some(turn) = self.turns.remove(from) else {
            return;
        };
        self.take(to, turn);
        self.write();
    }

    /// Writes what's held over the realm's file, the cells whose
    /// last turns are latest first and no more of them than it keeps.
    fn write(&self) {
        let Some(file) = &self.file else { return };
        let mut cells: Vec<(&String, &String)> = self.turns.iter().collect();
        cells.sort_by(|one, other| other.1.cmp(one.1).then(one.0.cmp(other.0)));
        let mut lines = String::new();
        for (address, turn) in cells.into_iter().take(MOST) {
            // Writing to a string can't fail.
            let _ = writeln!(lines, "{address} {turn}");
        }
        last::write_whole(file, &lines);
    }

    /// Whether the cell at `address`, which has last taken `turn`, has
    /// taken one since a window last showed it. A cell none has shown
    /// hasn't, nor one that says no turn.
    pub fn changed(&self, address: &str, turn: Option<&str>) -> bool {
        let seen = self.turns.get(address).map(String::as_str);
        seen.zip(turn).is_some_and(|(seen, turn)| turn > seen)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::last::State;

    const NINE: &str = "2026-12-08T09:00:00.000000000";
    const TEN: &str = "2026-12-08T10:00:00.000000000";

    /// What a window of the realm `home` has seen, under `state`.
    fn home(state: &State) -> Seen {
        Seen::of(Some(&state.0), Some("home"))
    }

    #[test]
    fn a_cell_he_was_in_has_changed_once_it_takes_a_turn_later_than_the_one_seen() {
        let mut seen = Seen::default();
        assert!(!seen.changed("GATE01", Some(TEN)), "a cell never shown");
        seen.saw("GATE01", Some(NINE));
        assert!(!seen.changed("GATE01", Some(NINE)), "the turn he saw");
        assert!(seen.changed("GATE01", Some(TEN)), "a later turn");
        assert!(!seen.changed("GATE01", None), "a cell that says no turn");
        assert!(!seen.changed("MIRROR", Some(TEN)), "another cell");
        seen.saw("GATE01", Some(TEN));
        assert!(!seen.changed("GATE01", Some(TEN)), "seen again since");
        // A record read late says the turn before: what he saw stands.
        seen.saw("GATE01", Some(NINE));
        assert!(!seen.changed("GATE01", Some(TEN)), "an older turn seen");
    }

    #[test]
    fn a_cell_seen_before_it_took_any_turn_has_changed_at_its_first() {
        let mut seen = Seen::default();
        seen.saw("GATE01", None);
        assert!(!seen.changed("GATE01", None), "no turn yet");
        assert!(seen.changed("GATE01", Some(NINE)), "its first turn");
    }

    #[test]
    fn what_he_saw_is_read_back_by_the_realm_s_next_window_and_no_other_realm_s() {
        let state = State::of("seen-kept");
        let mut seen = home(&state);
        seen.saw("GATE01", Some(NINE));
        seen.saw("MIRROR", None);
        let next = home(&state);
        assert!(next.changed("GATE01", Some(TEN)), "the gate wasn't kept");
        assert!(next.changed("MIRROR", Some(NINE)), "the mirror wasn't kept");
        let other = Seen::of(Some(&state.0), Some("work"));
        assert!(
            !other.changed("GATE01", Some(TEN)),
            "another realm's cells aren't this one's"
        );
        let left: Vec<_> = fs::read_dir(state.0.join("portal/seen"))
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "nothing written beside the file is left");
    }

    #[test]
    fn what_another_window_saw_meanwhile_is_read_again_and_kept_by_the_next_write() {
        let state = State::of("seen-two");
        let mut one = home(&state);
        one.saw("GATE01", Some(NINE));
        let mut other = home(&state);
        other.saw("MIRROR", Some(NINE));
        other.saw("GATE01", Some(TEN));
        one.saw("ROOMS1", Some(NINE));
        assert!(!one.changed("GATE01", Some(TEN)), "the other saw that turn");
        let next = home(&state);
        for cell in ["GATE01", "MIRROR", "ROOMS1"] {
            assert!(!next.changed(cell, Some(NINE)), "{cell} at nine");
        }
        assert!(next.changed("MIRROR", Some(TEN)), "the mirror was dropped");
        assert!(next.changed("ROOMS1", Some(TEN)), "the rooms were dropped");
    }

    #[test]
    fn what_he_saw_of_a_cell_is_seen_of_it_at_the_address_it_takes() {
        let state = State::of("seen-follows");
        let mut seen = home(&state);
        seen.saw("GATE01", Some(NINE));
        seen.saw("MIRROR", Some(TEN));
        seen.saw("ROOMS1", Some(NINE));
        seen.follows("GATE01", "GATE02");
        assert!(
            seen.changed("GATE02", Some(TEN)),
            "what he saw stayed behind"
        );
        assert!(!seen.changed("GATE02", Some(NINE)), "the turn he saw");
        assert!(
            !seen.changed("GATE01", Some(TEN)),
            "the old address is kept"
        );
        // Shown under its new address already, at a later turn: the
        // later of the two stands, whichever way they meet.
        seen.follows("ROOMS1", "MIRROR");
        assert!(!seen.changed("MIRROR", Some(TEN)), "the earlier turn won");
        seen.follows("MIRROR", "ROOMS2");
        seen.saw("ROOMS3", Some(NINE));
        seen.follows("ROOMS2", "ROOMS3");
        assert!(!seen.changed("ROOMS3", Some(TEN)), "the later turn lost");
        // A cell no window has shown has nothing to follow it.
        seen.follows("NEARBY", "LANES2");
        assert!(!seen.changed("LANES2", Some(TEN)), "seen of no cell");
        // The realm's next window reads the same, and the file holds
        // no address that names no cell.
        let next = home(&state);
        assert!(next.changed("GATE02", Some(TEN)), "it wasn't written");
        let file = state.0.join("portal/seen/home");
        let kept = fs::read_to_string(file).expect("the file kept");
        let cells: Vec<_> = kept
            .lines()
            .filter_map(|line| line.split(' ').next())
            .collect();
        assert_eq!(cells, ["ROOMS3", "GATE02"], "{kept:?}");
    }

    #[test]
    fn a_cell_before_him_unchanged_writes_nothing() {
        let state = State::of("seen-once");
        let mut seen = home(&state);
        seen.saw("GATE01", Some(NINE));
        let file = state.0.join("portal/seen/home");
        fs::remove_file(&file).expect("the file kept");
        seen.saw("GATE01", Some(NINE));
        assert!(!file.exists(), "the same turn was written again");
        seen.saw("GATE01", Some(TEN));
        assert!(file.exists(), "a later turn wasn't written");
    }

    #[test]
    fn nothing_is_kept_of_what_he_saw_where_no_realm_or_state_folder_names_a_file() {
        let state = State::of("seen-unnamed");
        for (folder, realm) in [
            (Some(state.0.as_path()), None),
            (Some(state.0.as_path()), Some("../elsewhere")),
            (None, Some("home")),
        ] {
            let mut seen = Seen::of(folder, realm);
            seen.saw("GATE01", Some(NINE));
            // The window still holds it for as long as it's open.
            assert!(seen.changed("GATE01", Some(TEN)), "{realm:?} held none");
        }
        assert!(
            !state.0.exists(),
            "something was written with no file named"
        );
    }

    #[test]
    fn a_file_that_holds_something_else_or_is_cut_short_says_no_cell_changed() {
        let state = State::of("seen-odd");
        let folder = state.0.join("portal/seen");
        fs::create_dir_all(&folder).expect("the folder kept in");
        // A line whose turn doesn't read as one is left out, as is a
        // last line that doesn't end; a line with no turn is a cell
        // seen before it took any.
        let odd = format!(
            "\n \nGATE01 yesterday\nDRAWER\nMIRROR {NINE}\nROOMS1 {NINE}\n\
            echo${{IFS}}hi\n../GATE02 {NINE}\nROOMS2 {NINE}"
        );
        fs::write(folder.join("home"), odd).expect("an odd file");
        let seen = home(&state);
        assert!(!seen.changed("GATE01", Some(TEN)), "a turn unread was one");
        assert!(seen.changed("DRAWER", Some(NINE)), "no turn wasn't none");
        assert!(seen.changed("MIRROR", Some(TEN)), "a whole line unread");
        assert!(seen.changed("ROOMS1", Some(TEN)), "a whole line unread");
        assert!(!seen.changed("ROOMS2", Some(TEN)), "a line that didn't end");
        // A first word that is no address is held as no cell, so the
        // next write leaves it behind.
        let mut seen = seen;
        seen.saw("GATE01", Some(TEN));
        let kept = fs::read_to_string(folder.join("home")).expect("the file");
        let mut cells: Vec<&str> = kept
            .lines()
            .filter_map(|line| line.split(' ').next())
            .collect();
        cells.sort_unstable();
        assert_eq!(cells, ["DRAWER", "GATE01", "MIRROR", "ROOMS1"]);
        fs::write(folder.join("home"), [0xff, b'\n']).expect("no words");
        assert!(!home(&state).changed("GATE01", Some(TEN)), "not words");
        // A link where the file goes is not read through: a file of
        // his that holds bare words is no cells he saw.
        let his = state.0.join("his-own");
        fs::write(&his, "GATE01\nMIRROR\n").expect("a file of his");
        fs::remove_file(folder.join("home")).expect("the file");
        std::os::unix::fs::symlink(&his, folder.join("home")).expect("a link");
        assert!(!home(&state).changed("MIRROR", Some(TEN)), "read through");
        fs::remove_file(folder.join("home")).expect("the link");
        fs::write(folder.join("home"), [0xff, b'\n']).expect("no words");
        // An address that isn't one word is never written.
        let mut seen = home(&state);
        seen.saw("two words", Some(NINE));
        seen.saw("", Some(NINE));
        let kept = fs::read(folder.join("home")).expect("the file");
        assert_eq!(kept, [0xff, b'\n'], "an address not a word was written");
    }

    #[test]
    fn the_file_keeps_the_cells_whose_turns_were_seen_last_and_lets_the_oldest_go() {
        let state = State::of("seen-most");
        let mut seen = home(&state);
        for cell in 0..=MOST {
            let minute = cell % 60;
            let hour = cell / 60;
            let turn = format!("2026-12-08T{hour:02}:{minute:02}:00.000000000");
            seen.saw(&format!("CELL{cell}"), Some(&turn));
        }
        let next = home(&state);
        let late = "2026-12-09T00:00:00.000000000";
        assert!(!next.changed("CELL0", Some(late)), "the oldest was kept");
        assert!(next.changed("CELL1", Some(late)), "the next oldest wasn't");
        let last = format!("CELL{MOST}");
        assert!(next.changed(&last, Some(late)), "the newest wasn't");
    }
}
