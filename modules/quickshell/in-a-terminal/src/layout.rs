//! What the launcher shows, laid out for a terminal as the launcher lays
//! it on the card: a place's or a row's head, Home's at home, its drawer's
//! facts and words when it has a drawer, and then its rows, its acts left
//! to `launcher do` and `--json`, since a terminal can't press them, each its glyph in its hue, its
//! name, what it holds after it in muted, and its side, right-aligned in one
//! column. Type is the material: only the title is bold, and space alone
//! groups, one empty line between the drawer's groups and between the
//! drawer and the rows. It fits the terminal's width: a row's count and then
//! its side give way by whole items from their ends, and a name is cut
//! only at a whole word. A side the launcher says stays (its `sideItems`)
//! is cut at a whole word as the card cuts it, what follows it kept. Into
//! a pipe nothing gives way, since a pipe has no width to fit.

use std::env;
use std::io::{self, IsTerminal};

use serde_json::Value;
use unicode_width::UnicodeWidthStr;

use crate::look::Look;
use crate::words::Words;

/// How a run of items is joined, on a row as in the launcher.
const ITEMS: &str = " \u{b7} ";

/// How a cut name ends.
const CUT: &str = "\u{2026}";

/// How a path's steps are said in its head, as the launcher's field says
/// them.
pub const CRUMB: &str = " \u{203a} ";

/// The least room between what a row says and its side, and between a
/// fact's label and its value.
const GAP: usize = 2;

/// The widest a drawer's words are set, a reading measure, however wide
/// the terminal.
const MEASURE: usize = 80;

/// How wide the terminal is, in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room(pub usize);

impl Room {
    /// The room a pipe has: all there is, so no record gives way.
    pub const WHOLE: Self = Self(usize::MAX);

    /// Stdout's width: `COLUMNS` where someone asked for one, as neither
    /// zsh nor bash exports it; else, into a pipe, all there is, so each
    /// record stays whole on its line (docs/commands.md: "Into a pipe
    /// nothing gives way"), where it was fitted to eighty and a cell
    /// reading the desktop through a pipe read Now's side as nothing
    /// (2026-12-11); else what the terminal says, else eighty.
    pub fn of_stdout() -> Self {
        let asked = env::var("COLUMNS")
            .ok()
            .and_then(|columns| columns.parse().ok());
        let terminal = io::stdout().is_terminal();
        Self::from(asked, terminal, || terminal_width(1))
    }

    /// The room from the width `asked` for, whether the stream is a
    /// `terminal`, and what the terminal `says` its width is.
    fn from(asked: Option<usize>, terminal: bool, says: impl Fn() -> Option<usize>) -> Self {
        let width = |width: &usize| *width > 0;
        if let Some(asked) = asked.filter(width) {
            return Self(asked);
        }
        if !terminal {
            return Self::WHOLE;
        }
        Self(says().filter(width).unwrap_or(80))
    }
}

/// What the terminal on a file descriptor says its width is.
fn terminal_width(fd: i32) -> Option<usize> {
    #[repr(C)]
    struct WindowSize {
        rows: u16,
        columns: u16,
        across: u16,
        down: u16,
    }
    unsafe extern "C" {
        fn ioctl(fd: i32, request: u64, ...) -> i32;
    }
    const TIOCGWINSZ: u64 = 0x5413;
    let mut size = WindowSize {
        rows: 0,
        columns: 0,
        across: 0,
        down: 0,
    };
    // SAFETY: TIOCGWINSZ writes one winsize, which WindowSize lays out as
    // the kernel does, into memory this frame owns, and reads nothing else.
    let done = unsafe { ioctl(fd, TIOCGWINSZ, &raw mut size) };
    (done == 0 && size.columns > 0).then_some(usize::from(size.columns))
}

/// A string's width in cells.
fn width(words: &str) -> usize {
    UnicodeWidthStr::width(words)
}

/// A field of a JSON object as words, or none.
fn said<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Everything the desktop showed, as lines for a terminal: with
/// `every_drawer`, each row's drawer after the rows, as Tab would open it,
/// two empty lines apart, since one already parts a drawer's own groups.
pub fn shown(shown: &Value, look: &Look, room: Room, words: &Words, every_drawer: bool) -> String {
    let mut out = place(shown, look, room, words);
    if every_drawer {
        for row in shown
            .get("rows")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(drawer) = row.get("drawer").filter(|drawer| drawer.is_object()) {
                let blocks = drawn(drawer, row, look, room, words);
                out.push_str(if out.is_empty() { "" } else { "\n\n" });
                out.push_str(&joined(blocks));
            }
        }
    }
    out
}

/// Blocks as lines, one empty line between each, ending with a newline
/// where there's anything at all.
fn joined(blocks: Vec<Vec<String>>) -> String {
    let mut out = blocks
        .into_iter()
        .filter(|block| !block.is_empty())
        .map(|block| block.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// A place or a row: its head or drawer, and the rows it holds.
fn place(shown: &Value, look: &Look, room: Room, words: &Words) -> String {
    let mut blocks: Vec<Vec<String>> = Vec::new();
    let rows: Vec<&Value> = shown
        .get("rows")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().collect())
        .unwrap_or_default();
    let row = shown.get("row").filter(|row| row.is_object());
    if row.is_none() {
        // What `find` typed heads what it found, as the field holds it.
        let typed = shown.get("found").and_then(Value::as_str);
        blocks.push(vec![look.title(typed.unwrap_or(words.home()))]);
    }
    if let Some(row) = row {
        if let Some(drawer) = row.get("drawer").filter(|drawer| drawer.is_object()) {
            blocks.extend(drawn(drawer, row, look, room, words));
        } else {
            blocks.push(vec![head(shown, look)]);
            // A row holding nothing says itself, its side among it.
            if rows.is_empty() {
                blocks.push(listed(&[row], look, room));
            }
        }
    }
    if !rows.is_empty() {
        blocks.push(listed(&rows, look, room));
    }
    joined(blocks)
}

/// Where a row is, as the launcher's field says it: the steps before it in
/// muted, and its name as the title.
fn head(shown: &Value, look: &Look) -> String {
    let steps: Vec<&str> = shown
        .get("in")
        .and_then(Value::as_array)
        .map(|steps| steps.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    match steps.split_last() {
        None => String::new(),
        Some((last, [])) => look.title(last),
        Some((last, before)) => {
            format!(
                "{}{}",
                look.ink("muted", &format!("{}{CRUMB}", before.join(CRUMB))),
                look.title(last)
            )
        }
    }
}

/// A drawer as blocks: its head (the eyebrow in muted, the title), its
/// facts, its words, and the moment's groups of facts.
fn drawn(drawer: &Value, row: &Value, look: &Look, room: Room, words: &Words) -> Vec<Vec<String>> {
    let mut head = Vec::new();
    let eyebrow = said(drawer, "eyebrow");
    if !eyebrow.is_empty() {
        head.push(look.ink("muted", eyebrow));
    }
    let title = match said(drawer, "title") {
        "" => said(row, "name"),
        title => title,
    };
    head.push(look.title(title));
    let mut blocks = vec![head];
    if let Some(facts) = drawer.get("facts").and_then(Value::as_array) {
        blocks.extend(facts_laid(facts, look, room, words));
    }
    let body = said(drawer, "body");
    if !body.is_empty() {
        let measure = room.0.min(MEASURE);
        let lines = body
            .lines()
            .flat_map(|line| wrapped(line, measure))
            .map(|line| look.ink("text", &line));
        blocks.push(lines.collect());
    }
    for group in drawer
        .get("groups")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(facts) = group.as_array() {
            blocks.extend(facts_laid(facts, look, room, words));
        }
    }
    blocks
}

/// Facts as blocks, a heading starting a block of its own: each label in
/// muted in one column, its value in text beside it, a value not read yet
/// as the drawer's placeholder, in muted. Where the labels would take
/// more than half the room, each value goes under its label.
fn facts_laid(facts: &[Value], look: &Look, room: Room, words: &Words) -> Vec<Vec<String>> {
    let labels = facts
        .iter()
        .filter(|fact| fact.get("heading").is_none())
        .map(|fact| width(said(fact, "label")))
        .max()
        .unwrap_or(0);
    let beside = labels + GAP <= room.0 / 2;
    let column = if beside { labels + GAP } else { GAP };
    let mut blocks: Vec<Vec<String>> = vec![Vec::new()];
    for fact in facts {
        if let Some(heading) = fact.get("heading").and_then(Value::as_str) {
            if blocks.last().is_some_and(|block| !block.is_empty()) {
                blocks.push(Vec::new());
            }
            push(&mut blocks, look.ink("muted", heading));
            continue;
        }
        let label = said(fact, "label");
        let (value, role) = match fact.get("value").and_then(Value::as_str) {
            Some(value) => (value.to_string(), "text"),
            None => (words.waiting(), "muted"),
        };
        let qualifier = said(fact, "qualifier");
        let mut lines = wrapped(&value, room.0.saturating_sub(column).max(1)).into_iter();
        let first = lines.next().unwrap_or_default();
        let mut first = look.ink(role, &first);
        if !qualifier.is_empty() {
            first = format!("{first} {}", look.ink("muted", qualifier));
        }
        let inset = " ".repeat(column);
        if beside {
            let pad = " ".repeat(column - width(label));
            push(
                &mut blocks,
                format!("{}{pad}{first}", look.ink("muted", label)),
            );
        } else {
            push(&mut blocks, look.ink("muted", label));
            push(&mut blocks, format!("{inset}{first}"));
        }
        for line in lines {
            push(&mut blocks, format!("{inset}{}", look.ink(role, &line)));
        }
    }
    blocks
        .into_iter()
        .filter(|block| !block.is_empty())
        .collect()
}

fn push(blocks: &mut [Vec<String>], line: String) {
    if let Some(block) = blocks.last_mut() {
        block.push(line);
    }
}

/// One row as it's laid: its glyph, name, count and side, before inking.
struct Laid<'a> {
    glyph: String,
    hue: &'a str,
    name: String,
    count: String,
    side: String,
    items: Vec<Item>,
    side_role: &'static str,
}

/// One item of a side the launcher says item by item (Showing.js's
/// shaped): what it says, whether it never gives way whole, whether it
/// gives way by whole words, and how much it's kept, the least going
/// first, where the launcher ranks it.
#[derive(Clone)]
struct Item {
    said: String,
    stays: bool,
    words: bool,
    keep: Option<f64>,
}

/// A row's side item by item, or none where the row says none or they
/// aren't its side as it's said, which then gives way as any side does.
fn items_of(row: &Value, side: &str) -> Vec<Item> {
    let items: Vec<Item> = row
        .get("sideItems")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| Item {
            said: terminal_kit::layout::one_line(said(item, "said")).into_owned(),
            stays: item["stays"] == true,
            words: item["words"] == true,
            keep: item["keep"].as_f64(),
        })
        .collect();
    if side_of(&items) == side {
        items
    } else {
        Vec::new()
    }
}

/// Items as a side says them.
fn side_of(items: &[Item]) -> String {
    items
        .iter()
        .map(|item| item.said.as_str())
        .collect::<Vec<_>>()
        .join(ITEMS)
}

/// Rows, each a line: the glyph in its hue in a column of its own, the
/// name, the count after it, and the side right-aligned at the widest row
/// that fits the room.
fn listed(rows: &[&Value], look: &Look, room: Room) -> Vec<String> {
    // A row is one line, whatever its words hold: a name from outside, as
    // a notice's summary is, kept its line break, and its second line read
    // as another row, among any collection's once `find` lists them side
    // by side (council 000009 over #8548).
    let one_line =
        |row: &Value, key: &str| terminal_kit::layout::one_line(said(row, key)).into_owned();
    let laid: Vec<Laid> = rows
        .iter()
        .map(|row| Laid {
            glyph: terminal_kit::layout::one_line(&look.mark(said(row, "glyph"))).into_owned(),
            hue: said(row, "hue"),
            name: one_line(row, "name"),
            count: one_line(row, "count"),
            side: one_line(row, "side"),
            items: items_of(row, &one_line(row, "side")),
            side_role: if row.get("alerts").and_then(Value::as_bool) == Some(true) {
                "alert"
            } else if row.get("warns").and_then(Value::as_bool) == Some(true) {
                "warning"
            } else {
                "muted"
            },
        })
        .collect();
    let glyphs = laid.iter().map(|row| width(&row.glyph)).max().unwrap_or(0);
    let lead = if glyphs > 0 { glyphs + 1 } else { 0 };
    let natural = |row: &Laid| {
        let left = lead
            + width(&row.name)
            + if row.count.is_empty() {
                0
            } else {
                GAP + width(&row.count)
            };
        left + if row.side.is_empty() {
            0
        } else {
            GAP + width(&row.side)
        }
    };
    let across = laid.iter().map(natural).max().unwrap_or(0).min(room.0);
    laid.into_iter()
        .map(|row| line(row, lead, across, look))
        .collect()
}

/// One row's line, fitted to `across` cells: its count gives way first,
/// then its side, each by whole items from its end, then its name at a
/// whole word. A side said item by item gives way as [`fitted`] says.
fn line(row: Laid, lead: usize, across: usize, look: &Look) -> String {
    let Laid {
        glyph,
        hue,
        name,
        count,
        side,
        items,
        side_role,
    } = row;
    let mut count = count;
    let mut side = side;
    let mut name = name;
    let needs = |name: &str, count: &str, side: &str| {
        lead + width(name)
            + if count.is_empty() {
                0
            } else {
                GAP + width(count)
            }
            + if side.is_empty() {
                0
            } else {
                GAP + width(side)
            }
    };
    while needs(&name, &count, &side) > across && !count.is_empty() {
        count = fewer(&count);
    }
    if items.is_empty() {
        while needs(&name, &count, &side) > across && !side.is_empty() {
            side = fewer(&side);
        }
    } else if needs(&name, &count, &side) > across {
        let fits = fitted(items, across.saturating_sub(needs(&name, &count, "") + GAP));
        // Where no item fits, what the side's own string keeps is said,
        // as one item's "paused" of its "paused · 1:00".
        while fits.is_empty() && needs(&name, &count, &side) > across && !side.is_empty() {
            side = fewer(&side);
        }
        if !fits.is_empty() {
            side = fits;
        }
    }
    if needs(&name, &count, &side) > across {
        let room = across.saturating_sub(needs("", &count, &side));
        name = cut(&name, room);
    }
    let mut out = String::new();
    if lead > 0 {
        out.push_str(&look.ink(hue, &glyph));
        out.push_str(&" ".repeat(lead - width(&glyph)));
    }
    out.push_str(&look.ink("text", &name));
    let mut used = lead + width(&name);
    if !count.is_empty() {
        out.push_str(&" ".repeat(GAP));
        out.push_str(&look.ink("muted", &count));
        used += GAP + width(&count);
    }
    if !side.is_empty() {
        out.push_str(&" ".repeat(across.saturating_sub(used + width(&side)).max(GAP)));
        out.push_str(&look.ink(side_role, &side));
    }
    out
}

/// A side said item by item, in `room` cells. An item that doesn't stay
/// goes whole, the least kept first, as the card drops it (Reading.js's
/// keptItems). Then the one that gives way by words is cut at a whole
/// word, what follows it kept, as Now's "1 more" is. The card stops
/// there and runs over; a terminal can't, so where that doesn't fit the
/// first of these that does is said: the words cut beside fewer of the
/// rest, the least kept gone first, so Now's minutes go before how many
/// more wait; then the rest with no words, as where a title's first word
/// is too long for the line, so a row with something waiting never reads
/// as calm while its count fits; then the words cut alone; then nothing.
fn fitted(mut items: Vec<Item>, room: usize) -> String {
    let fits = |items: &[Item]| width(&side_of(items)) <= room;
    while !fits(&items) {
        let Some(at) = least(&items, |item| !item.stays) else {
            break;
        };
        items.remove(at);
    }
    if fits(&items) {
        return side_of(&items);
    }
    let worded = items.iter().position(|item| item.words);
    let mut alone = String::new();
    let mut beside = items.clone();
    while let Some(at) = beside.iter().position(|item| item.words) {
        let rest = width(&side_of(&beside)) - width(&beside[at].said);
        let short = cut(&beside[at].said, room.saturating_sub(rest));
        if rest + width(&short) <= room && beside.len() > 1 {
            beside[at].said = short;
            return side_of(&beside);
        }
        if rest + width(&short) <= room {
            alone = short;
        }
        let Some(gone) = least(&beside, |item| !item.words) else {
            break;
        };
        beside.remove(gone);
    }
    if let Some(at) = worded {
        items.remove(at);
    }
    while !items.is_empty() && !fits(&items) {
        let gone = least(&items, |_| true).unwrap_or(0);
        items.remove(gone);
    }
    if items.is_empty() {
        alone
    } else {
        side_of(&items)
    }
}

/// Which of the items that `may` go is kept least: the one with the least
/// `keep`, and the first where none says less, as where none says any.
fn least(items: &[Item], may: impl Fn(&Item) -> bool) -> Option<usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| may(item))
        .reduce(|low, next| match (next.1.keep, low.1.keep) {
            (Some(keep), Some(least)) if keep < least => next,
            _ => low,
        })
        .map(|(at, _)| at)
}

/// Items less their last: "a · b · c" as "a · b", and one item as none.
fn fewer(items: &str) -> String {
    items
        .rsplit_once(ITEMS)
        .map(|(kept, _)| kept.to_string())
        .unwrap_or_default()
}

/// A name cut to `room` cells at a whole word, ending in an ellipsis. Its
/// first word is kept whole however long, since a name is never cut
/// inside a word.
fn cut(name: &str, room: usize) -> String {
    if width(name) <= room {
        return name.to_string();
    }
    let mut kept = String::new();
    for word in name.split(' ') {
        let longer = if kept.is_empty() {
            word.to_string()
        } else {
            format!("{kept} {word}")
        };
        if !kept.is_empty() && width(&longer) + width(CUT) > room {
            break;
        }
        kept = longer;
    }
    format!("{kept}{CUT}")
}

/// The mark parting a run's items on a line, which goes with a break.
const APART: &str = " \u{b7} ";

/// Words wrapped to `measure` cells: a run gives way at its items first,
/// the dot going with the break, so no line ends or starts on one, and
/// only an item too long for a line of its own breaks between its words,
/// never parting what `held` keeps together (VKCF3Z, 2026-11-09). A piece
/// longer than the measure stands on its own line, never broken.
fn wrapped(words: &str, measure: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for item in words.split(APART).map(str::trim) {
        if width(&parted(&line, item, APART)) <= measure {
            line = parted(&line, item, APART);
        } else if width(item) <= measure {
            lines.push(std::mem::replace(&mut line, item.to_string()));
        } else {
            // An item's first piece is still parted from the line by its
            // dot; the rest of its pieces by spaces.
            let mut between = APART;
            for piece in held(item) {
                if !line.is_empty() && width(&parted(&line, &piece, between)) > measure {
                    lines.push(std::mem::take(&mut line));
                }
                line = parted(&line, &piece, between);
                between = " ";
            }
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

/// `line` with `more` after it, `between` them where both say something.
fn parted(line: &str, more: &str, between: &str) -> String {
    match (line.is_empty(), more.is_empty()) {
        (true, _) => more.to_string(),
        (false, true) => line.to_string(),
        (false, false) => format!("{line}{between}{more}"),
    }
}

/// The longest a word joining two figures is, as `at` does in `768 at 60
/// Hz`, so one measure reads whole.
const JOINING: usize = 2;

/// What a break mustn't part: one measure, its figures with their units,
/// `\u{d7}` and the short words between them (`1272 \u{d7} 768 at 60 Hz`),
/// and a `\u{b7}` and what it follows, so a line never starts by parting
/// items. Each comes as one piece, its words a space apart.
fn held(words: &str) -> Vec<String> {
    let figure = |word: &str| word.starts_with(|first: char| first.is_ascii_digit());
    let all: Vec<&str> = words.split_whitespace().collect();
    let mut pieces: Vec<String> = Vec::new();
    for (at, word) in all.iter().enumerate() {
        let before = at.checked_sub(1).map(|was| all[was]);
        let joining = |one: &str| one == "\u{d7}" || (one.len() <= JOINING && !figure(one));
        let joins = match before {
            None => false,
            Some(was) => {
                figure(was)
                    || *word == "\u{d7}"
                    || *word == "\u{b7}"
                    || (joining(was)
                        && figure(word)
                        && pieces
                            .last()
                            .is_some_and(|last| last.split(' ').any(figure)))
            }
        };
        match pieces.last_mut() {
            Some(last) if joins => {
                last.push(' ');
                last.push_str(word);
            }
            _ => pieces.push((*word).to_string()),
        }
    }
    pieces
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
