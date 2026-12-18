//! The side of a look: all its session says of it, wrapped to the
//! side's width and cut nowhere, so he can act from the list without
//! opening each (Joel, 2026-12-11, of `:Looks`, as his steward
//! passed it on: "most of the text is cut off and it doesn't give me
//! good deetail"). It says what the look is, how it stands and for
//! how long, what happened and why that matters to him, what
//! Return does on the row he is on, each answer it offers on a row
//! of its own with what follows that answer under it, the cell that
//! points him at it by its whole name, and then what it points at,
//! whole.
//!
//! Every other row of the finder has six rows of preview. A look's
//! side takes as many as it has words for: beside the list all the
//! float's rows, and under the list the rows the list leaves empty
//! as well as its own six, growing up from the float's foot so it
//! stands where a preview does while six rows hold it. Where its
//! words still outrun its rows the last row says how many more
//! lines there are, and none is cut to fit: a word longer than a
//! row, a path or an address among what its session says, is broken
//! across rows and not shortened in its middle as wrapped words
//! are elsewhere, since no other row says the letters left out.
//!
//! Those lines are reached by the keys that page the preview of his
//! editor's finder, Shift+Down and Shift+Up (fzf-lua's own, which
//! his configuration leaves as they come): a page on begins at the
//! first line not yet shown, the first row then saying how many
//! lines are above as the last says how many more, and the last
//! page ends with the side's last line on its last row.

use terminal_kit::layout::{ITEMS, MARK, one_line, width, wrapped};

use super::{Inks, PREVIEW, mark};
use crate::cells::Standing;
use crate::frame::{Frame, Style};
use crate::looks::{Kind, Look, answer};
use crate::theme::Theme;

/// The squares what follows an answer is set in from its label.
const UNDER: u16 = 2;

/// What Return does on a look whose answers are picked from here,
/// and on the row of its own list that opens it where its session
/// calls opening it nothing.
const LISTS: &str = "pick an answer";
const OPENS: &str = "open it";

/// Which row a look's side is drawn for, since what Return does
/// there is the row's and not the look's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum On {
    /// The look's own row in the list of looks.
    Listed,
    /// A row of the look's own list, a level in: the choice it is,
    /// or none on the row that opens the look.
    Within(Option<usize>),
}

/// Where a look's side may be drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    /// Its first square, and how many it has across.
    pub first: u16,
    pub across: u16,
    /// The row a preview starts on, the first row the side may start
    /// on where a preview's rows don't hold it, and the row after
    /// its last.
    pub top: u16,
    pub free: u16,
    pub end: u16,
}

/// How a row of the side is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Strong,
    Text,
    Muted,
}

/// One row of a look's side.
#[derive(Debug, PartialEq, Eq)]
enum Row {
    /// A row of shade between two parts.
    Gap,
    /// Words, so many squares in.
    Said(Tone, u16, String),
    /// How the look stands, after the mark of what waits on him.
    Stood(String),
}

/// The rows of a side being laid, each no wider than `room`.
struct Laying {
    rows: Vec<Row>,
    room: usize,
}

impl Laying {
    /// Says words whole, on as many rows as they take, `inset`
    /// squares in.
    fn say(&mut self, tone: Tone, inset: u16, words: &str) {
        let within = self.room.saturating_sub(usize::from(inset)).max(1);
        let lines = wrapped(&fitted(words, within), within).into_iter();
        self.rows
            .extend(lines.map(|line| Row::Said(tone, inset, line)));
    }

    /// Leaves a row of shade, where words stand over it.
    fn part(&mut self) {
        if !matches!(self.rows.last(), None | Some(Row::Gap)) {
            self.rows.push(Row::Gap);
        }
    }
}

/// An address or a path whole, on as many rows as it takes. It has
/// no words to break between, and shortening its middle would
/// leave him nothing to open it by.
fn broken(said: &str, room: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for letter in one_line(said).chars() {
        let line = lines.last_mut().expect("it holds a line");
        let wide = width(line) + width(letter.encode_utf8(&mut [0; 4]));
        if wide > room && !line.is_empty() {
            lines.push(String::new());
        }
        lines.last_mut().expect("it holds a line").push(letter);
    }
    lines
}

/// Words with each one wider than `room` broken into pieces a row
/// holds, so wrapping them shortens none: the letters a word loses
/// from its middle to fit are said nowhere else, and the side is
/// where he reads what a look says whole.
fn fitted(words: &str, room: usize) -> String {
    let flat = one_line(words);
    let pieces = flat.split(' ').flat_map(|word| {
        if width(word) > room {
            broken(word, room)
        } else {
            vec![word.to_owned()]
        }
    });
    pieces.collect::<Vec<String>>().join(" ")
}

/// What a look is in a word or a few: that it asks him to pick or
/// wants words of his, both where it takes either, and where those
/// are given, here only a pick of a look its session can be told
/// of; and else its kind. A to-do says its kind alone: what it
/// offers is that it is done, which is no pick among answers.
fn kind(look: &Look) -> &'static str {
    let (picks, words) = (!look.offers.choices.is_empty(), look.offers.words);
    match (look.kind, look.cut) {
        (Kind::ToDo, _) => look.kind.word(),
        (Kind::Asked, _) if answer::offered(look) && words => {
            "asks you to pick, or :Answer and your words"
        }
        _ if answer::offered(look) && words => "asks you to pick, or wants your words in its cell",
        _ if answer::offered(look) => "asks you to pick",
        _ if picks && words => "asks you to pick or wants your words, in its cell",
        _ if picks => "asks you to pick, in its cell",
        _ if words => "wants your words, answered in its cell",
        (Kind::File, true) => "file, its start",
        (kind, _) => kind.word(),
    }
}

/// What Return does with a look on the row the side is drawn for:
/// in the list of looks it opens it, or lists its answers where
/// they're picked from here; a level in it opens it or picks the
/// row's answer, said after how much of what it tells was cut, so
/// none is picked over a body taken for whole. Nothing where its
/// session calls opening it nothing and it is opened from the list.
fn returns(look: &Look, on: On) -> Option<String> {
    let act = look.offers.act.as_deref();
    let does = match on {
        On::Listed if answer::offered(look) => LISTS.to_owned(),
        On::Listed => act?.to_owned(),
        On::Within(None) => act.unwrap_or(OPENS).to_owned(),
        On::Within(Some(nth)) => {
            let choice = look.offers.choices.get(nth)?;
            let cut = look.offers.cut();
            let cut = cut.map(|cut| format!("{ITEMS}{cut}"));
            format!("pick \"{}\"{}", choice.label, cut.unwrap_or_default())
        }
    };
    Some(format!("Return: {does}"))
}

/// Every row a look's side has to say on the row it is drawn for,
/// `room` squares across.
fn said(look: &Look, on: On, room: usize) -> Vec<Row> {
    let rows = Vec::new();
    let mut side = Laying { rows, room };
    side.say(Tone::Strong, 0, &look.title);
    let stood = match look.ago.as_str() {
        "" => kind(look).to_owned(),
        ago => format!("{}{ITEMS}{ago} ago", kind(look)),
    };
    let mut stood = wrapped(&stood, room.saturating_sub(MARK).max(1)).into_iter();
    side.rows.extend(stood.next().map(Row::Stood));
    let inset = u16::try_from(MARK).unwrap_or(0);
    let rest = stood.map(|line| Row::Said(Tone::Text, inset, line));
    side.rows.extend(rest);
    side.part();
    // What became of an answer of his, over all its session says.
    if let Some(back) = &look.offers.back {
        side.say(Tone::Text, 0, back);
        side.part();
    }
    // An empty line is the break its writer left between two
    // parts, as a panel's body has them.
    for told in &look.offers.told {
        if told.is_empty() {
            side.part();
        } else {
            side.say(Tone::Text, 0, told);
        }
    }
    side.part();
    if let Some(does) = returns(look, on) {
        side.say(Tone::Text, 0, &does);
    }
    // Its answers are a part of their own: under what Return does
    // they read as what it does, which a level in is one of them.
    side.part();
    for choice in &look.offers.choices {
        side.say(Tone::Strong, 0, &choice.label);
        if let Some(follows) = &choice.follows {
            side.say(Tone::Muted, UNDER, follows);
        }
    }
    side.part();
    side.say(Tone::Muted, 0, &look.by);
    // A question points at nothing but its cell, named already.
    let whole = broken(&look.target, room.max(1)).into_iter();
    let whole = whole.filter(|line| !line.is_empty());
    side.rows
        .extend(whole.map(|line| Row::Said(Tone::Text, 0, line)));
    if look.kind == Kind::File {
        // The first of a file's lines that say something: all of
        // the file a look carries.
        side.part();
        for line in look.lines().filter(|line| !line.trim().is_empty()) {
            side.say(Tone::Text, 0, &line);
        }
    }
    side.rows
}

/// The rows of a side that `have` rows hold, from the row `from`
/// that it is paged to: all of them where they fit, and else as
/// many as it has, the first saying how many lines are above it
/// where any are and the last how many more there are, each count
/// with the line its row would have held, so neither is ever one.
/// A side paged past its end shows its end.
fn held(mut rows: Vec<Row>, have: usize, from: usize) -> Vec<Row> {
    let all = rows.len();
    if all <= have {
        return rows;
    }
    let from = from.min(all - have);
    let mut shown: Vec<Row> = rows.drain(from..from + have).collect();
    let counts = |count: usize, of: &str| Row::Said(Tone::Muted, 0, format!("{count} {of}"));
    if let Some(first) = shown.first_mut().filter(|_| from > 0) {
        *first = counts(from + 1, "lines above");
    }
    if let Some(last) = shown.last_mut().filter(|_| from + have < all) {
        *last = counts(all + 1 - from - have, "more lines");
    }
    shown
}

/// The row a side of `all` rows begins at some `pages` on from the
/// row `from`, or back where they're fewer than none, in the `have`
/// rows that hold it. A page is what those rows show between the
/// two that count, so the next begins at the first line not yet
/// shown, and the last stops with the last line on the last row.
fn turned(all: usize, have: usize, from: usize, pages: i32) -> usize {
    let last = all.saturating_sub(have);
    let page = have.saturating_sub(2).max(1);
    let by = page.saturating_mul(usize::try_from(pages.unsigned_abs()).unwrap_or(usize::MAX));
    let from = from.min(last);
    if pages < 0 {
        from.saturating_sub(by)
    } else {
        from.saturating_add(by).min(last)
    }
}

/// The row a side as long as `rows` starts on in `at`: where a
/// preview does while a preview's rows hold it, and up from the
/// foot into the rows left empty where they don't.
fn starts(at: Room, rows: usize) -> u16 {
    let needs = u16::try_from(rows).unwrap_or(u16::MAX).max(PREVIEW);
    let highest = at.free.min(at.top);
    at.end.saturating_sub(needs).clamp(highest, at.top)
}

/// The row a look's side begins at in `at` some `pages` on from the
/// row `from`, or back: nothing where `at` holds all it says.
pub(super) fn paged(at: Room, (look, on): (&Look, On), from: usize, pages: i32) -> usize {
    let all = said(look, on, usize::from(at.across)).len();
    let have = usize::from(at.end.saturating_sub(starts(at, all)));
    turned(all, have, from, pages)
}

/// Draws the side of a look in `at`, for the row it is drawn on,
/// from the row `from` of what it says.
pub(super) fn pointed(
    frame: &mut Frame,
    at: Room,
    (look, on, from): (&Look, On, usize),
    theme: &Theme,
    inks: &Inks,
) {
    let Room { first, across, .. } = at;
    let rows = said(look, on, usize::from(across));
    let top = starts(at, rows.len());
    let rows = held(rows, usize::from(at.end.saturating_sub(top)), from);
    let style = |tone: Tone| -> Style {
        match tone {
            Tone::Strong => inks.strong,
            Tone::Text => inks.text,
            Tone::Muted => inks.muted,
        }
    };
    for (row, said) in (top..at.end).zip(&rows) {
        match said {
            Row::Gap => {}
            Row::Said(tone, inset, words) => {
                let room = across.saturating_sub(*inset);
                frame.write(first + inset, row, words, style(*tone), room);
            }
            Row::Stood(words) => {
                let marked = mark(frame, (first, row), across, Standing::NeedsYou, theme, inks);
                let room = across.saturating_sub(marked);
                frame.write(first + marked, row, words, inks.text, room);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    const PAGE: &str = "https://tern.example/plans/the-bar-at-narrow-widths";

    /// The one look a session's presence says, with `more` said of
    /// it, read at noon on the eighth of December 2026.
    fn look(more: &Value) -> Look {
        let mut look = json!({"id": "L7", "title": "The bar at narrow widths", "kind": "page",
            "target": PAGE, "state": "waiting", "at": "2026-12-08T11:48:00Z"});
        for (field, said) in more.as_object().expect("fields") {
            look[field] = said.clone();
        }
        let session = json!({"key": "session:s1", "presence": {"looks": [look]}});
        let named = |_: &str| Some(("BAR001".to_owned(), "Mend the Status Bar".to_owned()));
        let mut looks = crate::looks::among(&[session], 1_796_731_200, named);
        looks.pop().expect("the look is read")
    }

    /// A side's rows as they read, the mark as `W` and a gap as
    /// nothing.
    fn read(rows: &[Row]) -> Vec<String> {
        let read = |row: &Row| match row {
            Row::Gap => String::new(),
            Row::Said(_, inset, words) => format!("{}{words}", " ".repeat(usize::from(*inset))),
            Row::Stood(words) => format!("W {words}"),
        };
        rows.iter().map(read).collect()
    }

    #[test]
    fn a_look_that_says_no_more_is_what_it_is_its_age_its_cell_and_what_it_points_at() {
        let side = read(&said(&look(&json!({})), On::Listed, 60));
        let stood = "W page \u{b7} 12 min ago";
        let plain = [
            "The bar at narrow widths",
            stood,
            "",
            "Mend the Status Bar",
            PAGE,
        ];
        assert_eq!(side, plain);
        // One whose instant can't be read says no age.
        let undated = read(&said(&look(&json!({"at": "then"})), On::Listed, 60));
        assert_eq!(undated[1], "W page");
    }

    #[test]
    fn an_empty_line_of_what_a_look_tells_is_a_gap_between_two_parts() {
        let mut asked = look(&json!({}));
        asked.offers.told = ["The tree is clean.", "", "", "It takes ten minutes."]
            .map(str::to_owned)
            .to_vec();
        let side = read(&said(&asked, On::Listed, 60));
        let told = ["", "The tree is clean.", "", "It takes ten minutes.", ""];
        assert_eq!(side[2..7], told, "two parts, one gap between: {side:?}");
        // What became of an answer of his is a part of its own, first.
        asked.offers.back = Some("Answered at 11:51: untaken".to_owned());
        let side = read(&said(&asked, On::Listed, 60));
        let back = ["", "Answered at 11:51: untaken", "", "The tree is clean."];
        assert_eq!(side[2..6], back, "over what its session tells: {side:?}");
    }

    #[test]
    fn a_to_do_says_its_kind_and_not_that_it_asks_a_pick() {
        let item = json!({"quest": "QEST-1", "id": "sign-in", "title": "Sign in",
            "raisedAt": "2026-12-08T11:48:00Z"});
        let presence = json!({"quest": "QEST-1", "toDos": [item]});
        let session = json!({"key": "session:s1", "state": "working", "presence": presence});
        let named = |_: &str| Some(("BAR001".to_owned(), "Mend the Status Bar".to_owned()));
        let all = crate::looks::todos::beside(Vec::new(), &[session], 1_796_731_200, named);
        let side = read(&said(&all[0], On::Listed, 60));
        assert_eq!(side[0..2], ["To do: Sign in", "W to-do \u{b7} 12 min ago"]);
    }

    #[test]
    fn a_question_points_at_its_cell_alone_and_has_no_row_for_more() {
        let mut asked = look(&json!({}));
        asked.kind = Kind::Asked;
        asked.target = String::new();
        let side = read(&said(&asked, On::Listed, 60));
        let last = side.last().map(String::as_str);
        assert_eq!(last, Some("Mend the Status Bar"), "its last row");
    }

    #[test]
    fn all_a_look_says_is_wrapped_at_its_words_and_its_address_broken_whole() {
        let told = json!({"asks": true, "act": "Try the Bar", "words": true,
            "happened": "The status bar keeps the model and the branch at narrow widths.",
            "matters": "At 76 columns it showed the folder alone.",
            "choices": [{"label": "Keep It", "description": "It stays as it is from now on."},
                {"label": "Roll It Back"}]});
        let side = read(&said(&look(&told), On::Listed, 30));
        let whole = [
            "The bar at narrow widths",
            "W asks you to pick, or wants",
            "  your words in its cell",
            "  12 min ago",
            "",
            "The status bar keeps the model",
            "and the branch at",
            "narrow widths.",
            "At 76 columns it showed the",
            "folder alone.",
            "",
            "Return: pick an answer",
            "",
            "Keep It",
            "  It stays as it is from",
            "  now on.",
            "Roll It Back",
            "",
            "Mend the Status Bar",
            "https://tern.example/plans/the",
            "-bar-at-narrow-widths",
        ];
        assert_eq!(side, whole);
        assert!(
            side.iter().all(|row| width(row) <= 30),
            "a row passed the side"
        );
        // An answer is said strongly and what follows it quietly.
        let rows = said(&look(&told), On::Listed, 30);
        assert_eq!(rows[13], Row::Said(Tone::Strong, 0, "Keep It".to_owned()));
        let follows = "It stays as it is from".to_owned();
        assert_eq!(rows[14], Row::Said(Tone::Muted, UNDER, follows));
        // One whose session nothing here can tell says where its
        // answer is given, and what Return does with it still.
        let mut afar = look(&told);
        afar.address = None;
        let side = read(&said(&afar, On::Listed, 30));
        assert_eq!(side[1], "W asks you to pick or wants");
        assert_eq!(side[2], "  your words, in its cell");
        assert_eq!(side[11], "Return: Try the Bar");
        // One that takes no words of his says a pick alone.
        let mut picks = told.clone();
        picks["words"] = json!(false);
        let side = read(&said(&look(&picks), On::Listed, 30));
        assert_eq!(side[1..3], ["W asks you to pick", "  12 min ago"]);
    }

    #[test]
    fn a_word_longer_than_a_row_is_broken_across_rows_and_loses_no_letter() {
        // A path among what its session says happened, wider than
        // the side: wrapped words shorten such a word in its middle
        // everywhere else, and here no other row would say it.
        let path = "/work/quests/BAR001/attachments/the-bar-at-narrow-widths.md";
        let happened = format!("Its plan is at {path} now.");
        let told = json!({"happened": happened, "asks": true,
            "choices": [{"label": "Keep It", "description": path}]});
        let side = read(&said(&look(&told), On::Listed, 24));
        let broken = [
            "Its plan is at",
            "/work/quests/BAR001/atta",
            "chments/the-bar-at-narro",
            "w-widths.md now.",
        ];
        let at = side.iter().position(|row| row == broken[0]);
        let at = at.expect("what happened is said");
        assert_eq!(side[at..at + 4], broken);
        // What follows an answer is broken to the room it has, set
        // in under its label.
        let follows = [
            "Keep It",
            "  /work/quests/BAR001/at",
            "  tachments/the-bar-at-n",
            "  arrow-widths.md",
        ];
        let at = side.iter().position(|row| row == "Keep It");
        let at = at.expect("its answer is said");
        assert_eq!(side[at..at + 4], follows);
        assert!(
            side.iter().all(|row| width(row) <= 24),
            "a row passed the side"
        );
    }

    #[test]
    fn a_level_in_the_side_says_what_return_does_on_the_row_he_is_on() {
        let told = json!({"asks": true, "act": "Try the Bar",
            "choices": [{"label": "Keep It"}, {"label": "Roll It Back"}]});
        let does = |look: &Look, on: On| {
            let side = read(&said(look, on, 60));
            let at = side.iter().position(|row| row.starts_with("Return: "));
            at.map(|at| side[at..at + 3].join("|"))
        };
        // The list of looks goes in; the level's first row opens
        // the look, by what its session calls that, and each row
        // under it picks its own answer. The answers stand apart
        // from what Return does, the same on every row.
        let asked = look(&told);
        let listed = "Return: pick an answer||Keep It";
        assert_eq!(does(&asked, On::Listed).as_deref(), Some(listed));
        let opens = "Return: Try the Bar||Keep It";
        assert_eq!(does(&asked, On::Within(None)).as_deref(), Some(opens));
        let picks = "Return: pick \"Roll It Back\"||Keep It";
        assert_eq!(does(&asked, On::Within(Some(1))).as_deref(), Some(picks));
        // A row past its answers says nothing of Return.
        assert_eq!(does(&asked, On::Within(Some(2))), None);
        // One whose session calls opening it nothing still says so
        // on the row that opens it.
        let uncalled = look(&json!({"asks": true, "choices": [{"label": "Keep It"}]}));
        let opens = "Return: open it||Keep It";
        assert_eq!(does(&uncalled, On::Within(None)).as_deref(), Some(opens));
    }

    #[test]
    fn a_question_that_takes_his_words_says_how_they_re_given_here() {
        let told = json!({"asks": true, "words": true, "choices": [{"label": "Keep It"}]});
        let mut pointed = look(&told);
        pointed.ago = String::new();
        let mut asked = pointed.clone();
        asked.kind = Kind::Asked;
        let side = read(&said(&asked, On::Listed, 60));
        let how = "W asks you to pick, or :Answer and your words";
        assert_eq!(side[1], how, "a session's own question");
        // A look among what cells point him at takes them in its
        // cell still.
        let side = read(&said(&pointed, On::Listed, 60));
        let there = "W asks you to pick, or wants your words in its cell";
        assert_eq!(side[1], there, "a look");
    }

    #[test]
    fn a_look_that_wants_words_alone_says_where_they_re_given() {
        let wants = look(&json!({"asks": true, "words": true}));
        let side = read(&said(&wants, On::Listed, 60));
        let stood = "W wants your words, answered in its cell \u{b7} 12 min ago";
        assert_eq!(side[1], stood);
        // One that asks no more than to be opened is what it is.
        let opened = read(&said(&look(&json!({"asks": true})), On::Listed, 60));
        assert_eq!(opened[1], "W page \u{b7} 12 min ago");
    }

    #[test]
    fn rows_past_those_it_has_are_counted_on_its_last_and_none_is_cut() {
        let rows = |count: usize| {
            let row = |nth: usize| Row::Said(Tone::Text, 0, format!("line {nth}"));
            (1..=count).map(row).collect::<Vec<Row>>()
        };
        assert_eq!(read(&held(rows(6), 6, 0)).len(), 6);
        assert_eq!(read(&held(rows(6), 6, 0))[5], "line 6");
        let more = read(&held(rows(9), 6, 0));
        assert_eq!(more[4..], ["line 5", "4 more lines"]);
        assert_eq!(read(&held(rows(7), 6, 0))[5], "2 more lines");
        assert_eq!(read(&held(rows(2), 1, 0)), ["2 more lines"]);
        assert_eq!(read(&held(rows(2), 0, 0)), [""; 0]);
    }

    #[test]
    fn a_page_on_begins_at_the_first_line_not_shown_and_the_last_ends_on_the_last_line() {
        let rows = |count: usize| {
            let row = |nth: usize| Row::Said(Tone::Text, 0, format!("line {nth}"));
            (1..=count).map(row).collect::<Vec<Row>>()
        };
        // Twelve lines in six rows: the first page shows five and
        // counts the rest, and the next begins at the sixth, under
        // the row that counts those above with the one it took.
        let first = read(&held(rows(12), 6, 0));
        assert_eq!(
            first,
            [
                "line 1",
                "line 2",
                "line 3",
                "line 4",
                "line 5",
                "7 more lines"
            ]
        );
        let on = turned(12, 6, 0, 1);
        let second = read(&held(rows(12), 6, on));
        let middle = [
            "5 lines above",
            "line 6",
            "line 7",
            "line 8",
            "line 9",
            "3 more lines",
        ];
        assert_eq!(second, middle);
        // The last page stops with the last line on the last row,
        // and no key goes past it, nor any offset.
        let end = turned(12, 6, on, 1);
        let last = [
            "7 lines above",
            "line 8",
            "line 9",
            "line 10",
            "line 11",
            "line 12",
        ];
        assert_eq!(read(&held(rows(12), 6, end)), last);
        assert_eq!(turned(12, 6, end, 1), end);
        assert_eq!(turned(12, 6, 0, i32::MAX), end);
        assert_eq!(read(&held(rows(12), 6, usize::MAX)), last);
        // Back a page from the end begins a page before it, and
        // back again is its top, where no row says a line is above.
        let back = turned(12, 6, end, -1);
        let before = [
            "3 lines above",
            "line 4",
            "line 5",
            "line 6",
            "line 7",
            "5 more lines",
        ];
        assert_eq!(read(&held(rows(12), 6, back)), before);
        assert_eq!(turned(12, 6, back, -1), 0);
        assert_eq!(turned(12, 6, usize::MAX, i32::MIN), 0);
        // A side that holds all it says has nowhere to page to,
        // and one of two rows or fewer still goes on a line.
        assert_eq!(turned(6, 6, 0, 1), 0);
        assert_eq!(read(&held(rows(6), 6, 3)), read(&rows(6)));
        assert_eq!(turned(9, 2, 0, 1), 1);
        assert_eq!(read(&held(rows(9), 1, 8)), ["9 lines above"]);
    }

    #[test]
    fn a_pick_over_what_was_cut_says_how_much_before_it() {
        let told = json!({"asks": true, "act": "Try the Bar",
            "choices": [{"label": "Keep It"}, {"label": "Roll It Back"}]});
        let mut asked = look(&told);
        // A side wide enough that the row is said on one.
        let does = |look: &Look, on: On| {
            let side = read(&said(look, on, 72));
            side.into_iter().find(|row| row.starts_with("Return: "))
        };
        asked.offers.left = 3;
        let many = "Return: pick \"Roll It Back\" \u{b7} 3 more lines were cut from this";
        let picks = does(&asked, On::Within(Some(1)));
        assert_eq!(picks.as_deref(), Some(many), "three lines cut");
        asked.offers.left = 1;
        let one = "Return: pick \"Keep It\" \u{b7} 1 more line was cut from this";
        let picks = does(&asked, On::Within(Some(0)));
        assert_eq!(picks.as_deref(), Some(one), "one line cut");
        // Opening it, and going in to its answers, pick nothing.
        let opens = does(&asked, On::Within(None));
        assert_eq!(opens.as_deref(), Some("Return: Try the Bar"), "no pick");
        let lists = does(&asked, On::Listed);
        assert_eq!(lists.as_deref(), Some("Return: pick an answer"), "no pick");
        // One told whole says the pick alone.
        asked.offers.left = 0;
        let picks = does(&asked, On::Within(Some(0)));
        assert_eq!(picks.as_deref(), Some("Return: pick \"Keep It\""), "whole");
    }
}
