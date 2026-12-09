//! The key list: every key the portal takes, under the place it works
//! in, as `:help` answers in his editor. It is read from the file the
//! key map reads (`chords`), in that file's order and words, so it
//! lists no key the portal doesn't take and says none another way
//! than the launcher's Shortcuts does. The finder floats it as one
//! more of its lists (`finder::Lists::Keys`): a place is a row, and
//! each key that works there a row set in under it, so what's typed
//! finds a key by its chord, by what it does or by where it works.

use std::sync::OnceLock;

use terminal_kit::layout::width;

use crate::chords;

/// Where a key works that the file gives no place: the portal's own
/// mode, once the keys are taken from the cell.
const NORMAL: &str = "in Normal";

/// The squares a key's row is set in under its place, and those
/// between a chord and what it does.
const INSET: usize = 2;

/// A row of the key list: a place keys work in, or a key under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What tells it from every other row: its place, and after that
    /// its chord where it's a key.
    pub key: String,
    /// The row's words: a place as a sentence starts, or a chord and
    /// what it does, set in, every row's from one column.
    pub says: String,
    /// Where it works, in the file's words.
    pub place: String,
    /// The chord and what it does, where the row is a key.
    pub pressed: Option<(String, String)>,
    /// How many keys are listed under it, where the row is a place.
    pub holds: usize,
}

impl Row {
    /// A place's row over `holds` keys.
    fn place(place: &str, holds: usize) -> Self {
        let mut letters = place.chars();
        let first = letters.next().map(|first| first.to_ascii_uppercase());
        Self {
            key: place.to_owned(),
            says: first.into_iter().chain(letters).collect(),
            place: place.to_owned(),
            pressed: None,
            holds,
        }
    }

    /// A key's row, its chord given `wide` squares.
    fn pressed(place: &str, chord: &str, does: &str, wide: usize) -> Self {
        let (inset, gap) = (" ".repeat(INSET), " ".repeat(INSET));
        Self {
            key: format!("{place}\n{chord}"),
            says: format!("{inset}{chord:<wide$}{gap}{does}"),
            place: place.to_owned(),
            pressed: Some((chord.to_owned(), does.to_owned())),
            holds: 0,
        }
    }

    /// Whether the row holds every one of some words, whatever the
    /// case: a key by its chord, what it does or where it works.
    fn answers(&self, words: &[String]) -> bool {
        let Some((chord, does)) = &self.pressed else {
            return false;
        };
        let said = format!("{chord} {does} {}", self.place).to_lowercase();
        words.iter().all(|word| said.contains(word))
    }

    /// What Return on the row says, since a row here opens nothing
    /// and does no key: where its key is pressed, or that the keys
    /// under a place work there.
    pub fn only_read(&self) -> String {
        let place = &self.place;
        match &self.pressed {
            Some((chord, _)) => format!("nothing to open: {chord} is pressed {place}"),
            None => format!("nothing to open: the keys under it work {place}"),
        }
    }
}

/// Whether `key` is that of a key's row under the row of `place`.
pub fn under(key: &str, place: &str) -> bool {
    let chord = key.strip_prefix(place);
    chord.is_some_and(|chord| chord.starts_with('\n'))
}

/// The keys as rows, in the file's order: each chord, what it does
/// and where it works.
fn read(every: &[[String; 3]]) -> Vec<Row> {
    let wide = every.iter().map(|[chord, ..]| width(chord)).max();
    let wide = wide.unwrap_or(0);
    every
        .iter()
        .map(|[chord, does, when]| {
            let place = if when.is_empty() { NORMAL } else { when };
            Row::pressed(place, chord, does, wide)
        })
        .collect()
}

/// Some keys under their places: the places in the order the first
/// key of each is listed in, each over its keys in theirs.
fn placed(keys: Vec<Row>) -> Vec<Row> {
    let mut places: Vec<(String, Vec<Row>)> = Vec::new();
    for key in keys {
        match places.iter_mut().find(|(place, _)| *place == key.place) {
            Some((_, under)) => under.push(key),
            None => places.push((key.place.clone(), vec![key])),
        }
    }
    let rows = places.into_iter().flat_map(|(place, under)| {
        let head = Row::place(&place, under.len());
        std::iter::once(head).chain(under)
    });
    rows.collect()
}

/// The portal's keys as it is built with them, a row each.
fn keys() -> &'static [Row] {
    static KEYS: OnceLock<Vec<Row>> = OnceLock::new();
    KEYS.get_or_init(|| read(&chords::every()))
}

/// How many rows the list holds with nothing typed.
pub fn holds() -> usize {
    answering("").len()
}

/// The rows that answer what's typed: each key that holds every word
/// of it, under its place, and no place none of whose keys does.
pub fn answering(typed: &str) -> Vec<Row> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    let answers = keys().iter().filter(|key| key.answers(&words));
    placed(answers.cloned().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(chord: &str, does: &str, when: &str) -> [String; 3] {
        [chord, does, when].map(str::to_owned)
    }

    /// What each row says, and how many keys a place's row holds.
    fn said(rows: &[Row]) -> Vec<(&str, usize)> {
        rows.iter()
            .map(|row| (row.says.as_str(), row.holds))
            .collect()
    }

    #[test]
    fn a_key_is_a_row_set_in_under_the_place_it_works_in_and_normal_is_named() {
        let read = read(&[
            key(
                "Shift+Escape",
                "Take the keys",
                "while the cell has the keys",
            ),
            key("j", "Down a line", ""),
            key("Return", "Keep the pattern", "on the search line"),
            key("g g", "To the top", ""),
        ]);
        assert_eq!(
            said(&placed(read)),
            [
                ("While the cell has the keys", 1),
                ("  Shift+Escape  Take the keys", 0),
                ("In Normal", 2),
                ("  j             Down a line", 0),
                ("  g g           To the top", 0),
                ("On the search line", 1),
                ("  Return        Keep the pattern", 0),
            ],
            "the places in the order their first keys are listed in"
        );
    }

    #[test]
    fn the_list_holds_every_key_the_file_lists_once_under_its_place() {
        let every = chords::every();
        let rows = answering("");
        assert_eq!(rows.len(), holds(), "the list holds another count");
        let pressed = |row: &&Row| row.pressed.is_some();
        let (keys, places): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(pressed);
        assert_eq!(keys.len(), every.len(), "a key is no row, or is two");
        assert!(places.len() > 5, "few places: {places:#?}");
        for [chord, does, when] in &every {
            let place = if when.is_empty() { "in Normal" } else { when };
            let rows = keys.iter().filter(|row| {
                row.place == place && row.pressed == Some((chord.clone(), does.clone()))
            });
            assert_eq!(rows.count(), 1, "{chord} {when:?} is listed otherwise");
        }
        // A row is told from every other, so a choice stays on its own.
        for (at, row) in rows.iter().enumerate() {
            let twin = rows[at + 1..].iter().find(|other| other.key == row.key);
            assert_eq!(twin, None, "two rows go by one key");
        }
        // Each place counts the keys under it, and stands over them.
        let mut last = None;
        for row in &rows {
            if row.pressed.is_none() {
                let listed = keys.iter().filter(|key| under(&key.key, &row.key));
                assert_eq!(listed.count(), row.holds, "{} keys", row.says);
                last = Some(row);
            } else {
                let place = last.map(|place| place.place.as_str());
                assert_eq!(place, Some(row.place.as_str()), "{}", row.says);
            }
        }
    }

    #[test]
    fn a_key_is_found_by_its_chord_by_what_it_does_or_by_where_it_works() {
        let found = answering;
        let chords = |rows: &[Row]| -> Vec<String> {
            let pressed = rows.iter().filter_map(|row| row.pressed.clone());
            pressed.map(|(chord, _)| chord).collect()
        };
        assert_eq!(chords(&found("shift+escape")), ["Shift+Escape"]);
        let leaving = found("TAKE the keys from");
        assert_eq!(chords(&leaving), ["Shift+Escape", "Ctrl+\\ Ctrl+N"]);
        // Only the place they work in is a row over them, and it
        // counts the keys that answer, not all it holds.
        assert_eq!(leaving[0].says, "While the cell has the keys");
        assert_eq!(leaving[0].holds, 2, "it counts keys that don't answer");
        assert_eq!(
            leaving.len(),
            3,
            "a place with no key that answers is a row"
        );
        let asked = found("asks whether");
        assert_eq!(chords(&asked), ["Return", "Escape"]);
        assert_eq!(found("no key says this"), [], "a word no key holds");
    }

    #[test]
    fn a_key_s_row_is_under_its_own_place_and_no_other() {
        assert!(under("in the finder\nReturn", "in the finder"));
        assert!(!under("in the finder's list\nj", "in the finder"));
        assert!(!under("in the finder", "in the finder"), "a place itself");
    }

    #[test]
    fn return_on_a_row_says_where_its_key_is_pressed_since_it_opens_nothing() {
        let rows = answering("shift+escape");
        let said: Vec<String> = rows.iter().map(Row::only_read).collect();
        assert_eq!(
            said,
            [
                "nothing to open: the keys under it work while the cell has the keys",
                "nothing to open: Shift+Escape is pressed while the cell has the keys",
            ]
        );
    }
}
