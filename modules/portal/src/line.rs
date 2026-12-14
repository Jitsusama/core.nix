//! The portal's one line, under the cell. It opens with the mode, on
//! the row's first square, where the eye starts the line and nothing
//! beside it moves as the mode changes (Joel, 2026-11-05: "the mode
//! should be 3 letters, in caps, and in a place where they are more
//! obvious and not lost with other things"). How the cell stands is
//! pi's own to say, and so are its folder, its model and its branch
//! while pi draws its status line: the line says none of them under
//! it again. Once pi draws no line of its own under a portal, the
//! line says pi's instead ([`Pi`], line/footer.rs), its left after
//! the mode and its right before all the portal says there, so one
//! line stands under the cell as one does in his editor (Joel,
//! 2026-12-12: "i have a lot of details as part of pi and not part
//! of the vi interface still"). For a day it opened with the cell's name, strong, as
//! his editor's status line opens with what the buffer is, the mode
//! after it; a session's name is a title, not a file's path, and
//! it read as one no line of Vi's holds (Joel, 2026-12-12: "I have
//! a title in a place I would never see in vi"). The cell is named
//! large over its screen as the window comes to show it
//! (window/named.rs) and in the finder's list, and the row is never
//! empty for want of it, since Normal is named too. It has
//! no ground of its own, whoever has the keys: its words lie on the
//! terminal's, as the words of his editor's status line lie on
//! Neovim's, from the row's first square to its last, which are
//! where the cell's own line starts and ends. A square in from there
//! it read as part of that line and out of line with it (Joel,
//! 2026-12-10: "it is indent from the pi status bar inwards and has
//! no cleean visual distinction"), and as a bar on a shade of the
//! theme's it covered the terminal's own ground and any picture
//! behind it and told him nothing more (Joel, 2026-12-10, of that
//! bar: "it adds a black background that would ruin any terminal
//! wallpaper and does nothing else").
//! What tells it from the cell's line is the ink of its words: the
//! mode in the accent, as his editor's line names one, and its hints
//! muted. It names every mode in three capitals, "NOR", "INS",
//! "VIS", "V-L" and "CMD", Normal too and while a command, a place
//! or a search is typed on the row under it, and none only under the
//! finder, whose prompt says where the keys go. For a day it named
//! the mode as his editor's line does (modules/neovim/status.lua), a
//! whole word in small letters and nothing in Normal, on his word
//! that things should look more as his Neovim is set up; that read
//! as less of Vi's line, not more (Joel, 2026-12-12, of what looks
//! less like Vi: "the mode is no longer caps and 3 letter"). While
//! the keys are the cell's it names that at the left as the mode it
//! is in his editor, Insert, in the
//! place and the ink it names any other: it said the chord that
//! gives Normal there instead, and read as another line than the one
//! Normal has (Joel, 2026-12-11: "we need to have insert mode have
//! the same mode line like other modes instead of saying Esc
//! normal"). Escape leaves Insert in his editor and isn't said; the
//! chord is still named after the mode, muted, where the terminal
//! can't tell his Escape from the cell's own and it's another, which
//! nothing else would say. Once the keys are the window's it says at
//! the left how far back the cell is scrolled, after the mode
//! where one is named, and at the right, muted and before
//! all else there as his editor's line has them, how much is
//! selected or which match the cursor is on, then how many cells
//! need him and how many are stuck, each a mark and a number as his
//! editor's line counts what's wrong in a buffer ([`counted`]). The
//! right side says the same of the cells whoever has
//! the keys, as the right of his editor's line reads alike in every
//! mode: in Insert it counted the cell shown among them and said
//! where it stood, "2 of 7 need you", and then it named the chord
//! that opens the next after the counts, and either way the part
//! that says who needs him read one way in Insert and another out
//! of it (Joel, 2026-12-11: "i don't like how the needs you part of
//! the bar changes wheter i am in insert, normal or ex mode"). The
//! order a cell stands in is the finder's list's to say, and the
//! chord the leader's float's and the keys' list's. It says nothing
//! the desktop says (docs/design.md, One Home for Each Fact).
//!
//! Under it lies one row more, as his editor's command line lies
//! under its status line (Joel, 2026-12-11: "I also want the Ex line
//! to be below the status line like normal neovim"). It's empty
//! until a command, a place asked for or a search is typed, and then
//! holds that after its prompt ([`typed`]); the line over it names
//! the mode and goes on saying what it says in Normal, as his
//! editor's does. A note for the moment is said on that row too,
//! while nothing is typed on it ([`noted`]), and not in the counts'
//! place, where only what a place is asked for is still said.
//!
//! Short of room it gives way in one order, each thing going without a
//! trace: that a newer portal is installed, then pi's parts one at a
//! time by the rank pi gives each, then
//! the chord to Normal and how far back the cell is scrolled,
//! then the stuck count. The count that needs
//! him goes last of the counts, then which match or how much is
//! selected, which outlasts them as it's what he asked for last, and
//! the mode never: where he is goes whole, and no count is said in
//! its place. Words in the counts' place, a note or a node gone
//! silent, give way as the counts do, to their fewest words and then
//! whole, and are never drawn over what's at their left. A note is
//! what the line has to say for the moment and is gone at his next
//! key, whichever key wrote it, so with no room for it beside where
//! he is its fewest words are said without that, and with no room
//! even so they are cut at a whole word, since a note may hold what
//! he typed and be longer than any line. A note with no room for a
//! dozen squares of it leaves the line as it reads with none, where
//! he is and all, and a note while the keys are the cell's takes
//! the chord's place after the mode: the one said there names the
//! chord to Normal in its own words.
//!
//! Long because what gives way to what is tested here beside it, a
//! width of window at a time.

use terminal_kit::layout::{cut, one_line, width};

use crate::cells::Standing;
use crate::frame::{Frame, Style};
// A selection's kind goes by another name here, where a span is a
// run of the line's words drawn one way.
use crate::modes::Span as Selects;
use crate::seek::{MOST, Place};
use crate::select::Picked;
use crate::theme::Theme;

mod footer;

pub use footer::Footer;

/// Where the keys go, as the line says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode<'a> {
    /// To the cell: named as his editor names Insert, with nothing
    /// said of the cell that its own program says.
    Cell,
    /// To the finder floating over the cell, whose prompt says where
    /// the keys go: the line names no mode.
    Finder,
    /// To the finder's list once the typing has stopped: named as
    /// Normal is, with nothing said of a search of the cell under it.
    List,
    /// To the portal: standing on the cell and acting on it.
    Normal,
    /// To the portal, a selection standing on the cell's screen: named
    /// by its kind, of letters or of whole lines.
    Selecting(Selects),
    /// To the portal's command line, with what's typed on it after
    /// its colon.
    Command(&'a str),
    /// To the command line while it asks where new work begins, with
    /// the place typed on it: its prompt says what is asked, as his
    /// editor's does where a command asks.
    Place(&'a str),
    /// To the search line, with the pattern typed on it, sought on
    /// from the cursor or back from it.
    Search { typed: &'a str, back: bool },
}

/// One part of the line the cell's own program would draw under it:
/// its words as that program lays them out, and its turn to give
/// way, the greatest going first, so the line gives up the parts
/// that program's own would at the same width.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub words: String,
    pub rank: u8,
    pub tone: Tone,
}

/// How much a part wants him, by that program's word: nothing, a
/// look when he can, or one now. That program draws its own line's
/// marks in the colour of how much each wants him, so a check that
/// failed reads red on it; said here all in one ink, the one line
/// would hide what its two rows showed. A tone buys no place: a part
/// gives way by its rank alone, which is that program's to set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Quiet,
    Warning,
    Alert,
}

impl Tone {
    /// The theme's role a part of this tone is drawn in: the two the
    /// portal's own counts wear their marks in, and muted, as all the
    /// line's hints are.
    const fn role(self) -> &'static str {
        match self {
            Self::Quiet => "muted",
            Self::Warning => "warning",
            Self::Alert => "alert",
        }
    }
}

/// The line the cell's own program would draw under it, said here
/// while it draws none: its left after the mode and its right before
/// all the portal says there, each part two squares from the next, as
/// that program parts them, and muted but for one that wants him
/// ([`Tone`]). Both are empty while the
/// program draws its own line, so nothing is said twice
/// (docs/design.md, One Home for Each Fact).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pi<'a> {
    pub left: &'a [Part],
    pub right: &'a [Part],
}

impl Pi<'_> {
    fn parts(&self) -> usize {
        self.left.len() + self.right.len()
    }

    /// Whether each part still stands once `gone` of them have given
    /// way, the left's and then the right's. The greatest rank goes
    /// first, and of two alike the one laid out later.
    fn stands(&self, gone: usize) -> (Vec<bool>, Vec<bool>) {
        let ranks = self.left.iter().chain(self.right).map(|part| part.rank);
        let mut order: Vec<(u8, usize)> = ranks.zip(0..).collect();
        order.sort_unstable_by(|a, b| b.cmp(a));
        let mut stands = vec![true; self.parts()];
        for (_, at) in order.into_iter().take(gone) {
            stands[at] = false;
        }
        let right = stands.split_off(self.left.len());
        (stands, right)
    }
}

/// What the line says.
#[derive(Clone, Copy, Debug)]
pub struct Says<'a> {
    pub mode: Mode<'a>,
    /// How the cell shown stands, so no count is said of it alone
    /// where no other cell stands so.
    pub standing: Standing,
    /// The chord that takes the keys from the cell, which the line
    /// names while they're the cell's where it isn't [`ESCAPE`].
    pub leaves: Option<&'a str>,
    /// How many lines back the cell's screen is scrolled.
    pub back: usize,
    /// Where the match Normal's cursor stands on is among all a search
    /// found, as his editor's line says it: "2 of 17".
    pub found: Option<Place>,
    /// How much is selected, as his editor's line says it while he
    /// selects, in the place it says a match's: "3 lines".
    pub picked: Option<Picked>,
    /// How many cells need Joel, and how many are stuck, anywhere; none
    /// while the node isn't answering, since a count last heard is no
    /// count now.
    pub wanting: Option<(usize, usize)>,
    /// Words for the moment, in the counts' place, as parts the line
    /// joins: what a key with no meaning here would do instead, or the
    /// commands that could finish the one being typed.
    pub note: Option<&'a [String]>,
    /// Whether the note is said whole or not at all, as the leader's
    /// verbs are: half of them would name a verb as though it were
    /// the only one. Any other note with no room is cut short.
    pub whole: bool,
    /// Whether a newer portal is installed than the one drawing this
    /// line, which it says last at its right until he opens the
    /// portal again ([`crate::newer`]).
    pub newer: bool,
    /// The cell's own program's line, while that program draws none.
    pub pi: Pi<'a>,
}

/// The squares kept clear between the line's two sides.
const GAP: usize = 2;

type Span = (String, Style);

fn spans_width(spans: &[Span]) -> usize {
    spans.iter().map(|(words, _)| width(words)).sum()
}

/// A mark and the space after it, which a wide mark needs to be drawn
/// whole (docs/commands.md, A mark and its space); nothing for a mark
/// this terminal doesn't draw.
pub(crate) fn marked(theme: &Theme, names: &[&str], role: &str) -> Option<Span> {
    let mark = theme.mark(names);
    (!mark.is_empty()).then(|| (format!("{mark} "), Style::inked(theme.ink(role))))
}

/// The mark a standing wears and the role it's drawn in: what needs Joel
/// in the alert's, as everything waiting on him is, a stuck cell in the
/// warning's, and one quiet, dormant or out of reach muted.
pub(crate) fn standing_mark(standing: Standing) -> (&'static [&'static str], &'static str) {
    match standing {
        Standing::NeedsYou => (&["waitsOnJoel", "on"], "alert"),
        Standing::Stuck => (&["caution"], "warning"),
        Standing::Moving => (&["running"], "program"),
        Standing::Quiet | Standing::Unsaid => (&["pending"], "muted"),
        Standing::Dormant | Standing::Unreachable => (&["stopped"], "muted"),
    }
}

/// What has given way: how many parts of the cell's own program's
/// line, then how many steps of the line's order have been
/// taken, each keeping what the last gave up, and then whether the
/// stuck count has gone.
#[derive(Clone, Copy, Default)]
struct Given {
    /// How many parts of the cell's own program's line have gone,
    /// which go before anything of the portal's own: they're true of
    /// the cell at his next look, and what the portal says answers a
    /// key of his or says who needs him.
    pi: usize,
    /// 1 once the chord to Normal and how far back have gone, 2 all
    /// but the fewest of the words said in the counts' place.
    steps: u8,
    stuck: bool,
}

/// The steps taken before the stuck count gives way.
const STEPS: u8 = 2;

/// The prompt of the line that asks where new work begins, in the
/// place a command's colon has: what's typed after it is what
/// `++in=` would have named.
const ASKS: &str = "in: ";

/// The fewest squares a note is cut down to: in fewer it's left
/// unsaid, a word or two of it saying nothing.
const LEAST: usize = 12;

/// The chord that leaves Insert in his editor, as the window names
/// it (`chords::leaving`): the one chord to Normal the line needn't
/// say.
const ESCAPE: &str = "Esc";

/// The three capitals the line names a mode by, and none under the
/// finder, whose prompt says where the keys go. What's typed on the
/// row under the line is all one mode to it, whichever prompt it's
/// typed after ([`typed`]).
fn mode_of(mode: Mode) -> Option<&'static str> {
    match mode {
        Mode::Cell => Some("INS"),
        Mode::Finder => None,
        Mode::Normal | Mode::List => Some("NOR"),
        Mode::Selecting(Selects::Letters) => Some("VIS"),
        Mode::Selecting(Selects::Lines) => Some("V-L"),
        Mode::Command(_) | Mode::Place(_) | Mode::Search { .. } => Some("CMD"),
    }
}

fn left(says: &Says, theme: &Theme, given: Given) -> Vec<Span> {
    let muted = Style::inked(theme.ink("muted"));
    let accent = Style::inked(theme.ink("accent"));
    let mut spans = Vec::new();
    let mode = mode_of(says.mode);
    spans.extend(mode.map(|mode| (mode.to_owned(), accent)));
    // A square of nothing parts a mode from what follows it.
    let parted = if mode.is_some() { " " } else { "" };
    // How the cell stands is its own program's to say, and the line's
    // the mode, with how to leave it where that isn't his editor's
    // own way. A note there names the chord in its own words, and
    // twice is once too many.
    if matches!(says.mode, Mode::Cell) {
        let leaves = says
            .leaves
            .filter(|chord| *chord != ESCAPE && given.steps < 1 && says.note.is_none());
        spans.extend(leaves.map(|chord| (format!("{parted}{chord} normal"), muted)));
    } else if given.steps < 1 && says.back > 0 {
        let lines = if says.back == 1 { "line" } else { "lines" };
        spans.push((format!("{parted}{} {lines} back", says.back), muted));
    }
    let (stands, _) = says.pi.stands(given.pi);
    apart(&mut spans, of_pi(says.pi.left, &stands, theme));
    spans
}

/// The parts of the cell's own program's line that still stand, each
/// two squares from the next and whole in the ink of its tone: that
/// program says its words and how much each wants him, and which
/// ink that is is the theme's here.
fn of_pi(parts: &[Part], stands: &[bool], theme: &Theme) -> Vec<Span> {
    let mut spans = Vec::new();
    for (part, _) in parts.iter().zip(stands).filter(|(_, stands)| **stands) {
        // A part of no words takes no place, or the two beside it
        // would stand four squares apart.
        let words = one_line(&part.words).trim().to_owned();
        if !words.is_empty() {
            let ink = Style::inked(theme.ink(part.tone.role()));
            apart(&mut spans, vec![(words, ink)]);
        }
    }
    spans
}

/// Says `part` after `spans`, two squares of nothing between them
/// where both say something.
fn apart(spans: &mut Vec<Span>, part: Vec<Span>) {
    if !part.is_empty() && !spans.is_empty() {
        spans.push((APART.to_owned(), Style::default()));
    }
    spans.extend(part);
}

/// Where he is in what he's doing, which his editor's line says at its
/// right, muted and before all else there: which match Normal's cursor
/// is on of all a search found, "2 of 17", or while he selects how
/// much, "3 lines". It's one or the other, as his editor's is, and
/// nothing where the keys go elsewhere: the finder's list is another
/// list than the one the search went through.
fn placed(says: &Says, theme: &Theme) -> Option<Span> {
    let words = match says.mode {
        Mode::Normal => {
            let Place { nth, of } = says.found?;
            // Past the most that's counted the total says so, as his
            // editor's line does: "3 of 1000+".
            let more = if of > MOST { "+" } else { "" };
            format!("{nth} of {of}{more}")
        }
        Mode::Selecting(_) => says.picked?.said(),
        _ => return None,
    };
    Some((words, Style::inked(theme.ink("muted"))))
}

/// What the right side counts of one standing: every such cell, the
/// figure the launcher and the map give, as a number alone after its
/// mark, which is how his editor's line counts what's wrong in a
/// buffer (Joel, 2026-12-12: "the x more need you feels quite
/// different from what my neovim config looks like"). It said the
/// count in words, "6 more need you", and left the shown cell out of
/// it; a number with no word can't say one was left out, so none is.
/// Nothing while none is elsewhere: the cell in the window says how
/// it stands itself, and a count of it alone would tell him of no
/// other.
fn counted(count: usize, shown: bool) -> usize {
    let elsewhere = count.saturating_sub(usize::from(shown));
    if elsewhere == 0 { 0 } else { count }
}

/// What stands between two parts said side by side on the line.
pub(crate) fn separator(theme: &Theme) -> String {
    format!(" {} ", theme.mark(&["separator"]))
}

/// What parts two things said side by side at the line's right: two
/// squares of nothing and no mark, as his editor's line parts its own
/// (Joel, 2026-12-11: "i want things to look even more how my neovim
/// setup is done"). Each part opens with a mark or a count of its
/// own, which is what tells it from the one before. A note's own
/// parts keep the separator: they're one sentence, not two facts.
const APART: &str = "  ";

/// What the line says of a newer portal installed, in so many words
/// and with what to type about it, since a window runs the program
/// it was opened with until it's closed or started again
/// ([`crate::again`]). Muted, which is what tells it
/// from the counts before it, and unsaid beside a note, which is
/// what the line is for while one stands there.
const NEWER: &str = "newer ostiole: :restart";

fn newer(says: &Says, theme: &Theme) -> Vec<Span> {
    let said = says.newer && says.note.is_none();
    let muted = Style::inked(theme.ink("muted"));
    said.then(|| (NEWER.to_owned(), muted))
        .into_iter()
        .collect()
}

/// The right side: what the cell's own program says at its right,
/// then where he is, then what's told of the cells, then that a
/// newer portal is installed, two squares of nothing between each
/// two that are said.
fn right(says: &Says, theme: &Theme, given: Given) -> Vec<Span> {
    let (_, stands) = says.pi.stands(given.pi);
    let mut spans = of_pi(says.pi.right, &stands, theme);
    let place = placed(says, theme).into_iter().collect();
    for part in [place, told(says, theme, given), newer(says, theme)] {
        apart(&mut spans, part);
    }
    spans
}

/// What the right side tells of the cells: the counts, or the words in
/// their place, a note for the moment or a node gone silent. The
/// counts are the same whoever has the keys.
fn told(says: &Says, theme: &Theme, given: Given) -> Vec<Span> {
    let text = Style::inked(theme.ink("text"));
    let muted = Style::inked(theme.ink("muted"));
    let bare = given.steps >= STEPS;
    if let Some(note) = says.note {
        // A note's first part is what it has to say; the rest is what
        // could be done instead, which goes before the stuck count.
        let separator = separator(theme);
        let parts = if bare {
            &note[..note.len().min(1)]
        } else {
            note
        };
        return vec![(one_line(&parts.join(&separator)).into_owned(), muted)];
    }
    let Some((needs, stuck)) = says.wanting else {
        let mut spans: Vec<Span> = marked(theme, &["caution"], "warning").into_iter().collect();
        let words = if bare {
            "node silent"
        } else {
            "the node isn't answering"
        };
        spans.push((words.to_owned(), muted));
        return spans;
    };
    let needs = counted(needs, says.standing == Standing::NeedsYou);
    let stuck = counted(stuck, says.standing == Standing::Stuck);
    let mut spans = Vec::new();
    if needs > 0 {
        spans.extend(marked(theme, &["waitsOnJoel", "on"], "alert"));
        spans.push((needs.to_string(), text));
    }
    if stuck > 0 && !given.stuck {
        if !spans.is_empty() {
            spans.push((APART.to_owned(), Style::default()));
        }
        spans.extend(marked(theme, &["caution"], "warning"));
        spans.push((stuck.to_string(), text));
    }
    spans
}

/// The line's two sides as they fit `room` squares: whole where they
/// do, else with the least given up, in the line's one order.
fn fitted(says: &Says, theme: &Theme, room: usize) -> (Vec<Span>, Vec<Span>) {
    let sides = |given: Given| (left(says, theme, given), right(says, theme, given));
    let fits = |(left, right): &(Vec<Span>, Vec<Span>)| {
        let gap = if left.is_empty() || right.is_empty() {
            0
        } else {
            GAP
        };
        spans_width(left) + gap + spans_width(right) <= room
    };
    // That a newer portal is installed goes before anything else:
    // it's as true at his next look, and nothing he does now.
    if says.newer && !fits(&sides(Given::default())) {
        let unsaid = Says {
            newer: false,
            ..*says
        };
        return fitted(&unsaid, theme, room);
    }
    // The cell's own program's line goes next, a part at a time in
    // that program's own order, before anything the portal says.
    let gone = |pi| Given {
        pi,
        ..Given::default()
    };
    let unfitted = (0..says.pi.parts())
        .find(|pi| fits(&sides(gone(*pi))))
        .unwrap_or(says.pi.parts());
    // A command line's menu gives up the commands it lists last, one
    // at a time, as his editor's menu lists as many as it has room
    // for: half a menu still says what the first of them do.
    if let (Mode::Command(_) | Mode::Place(_), Some([fewer @ .., _])) = (says.mode, says.note)
        && !fewer.is_empty()
        && !fits(&sides(gone(unfitted)))
    {
        let shorter = Says {
            note: Some(fewer),
            ..*says
        };
        return fitted(&shorter, theme, room);
    }
    let mut given = Given {
        pi: unfitted,
        ..Given::default()
    };
    loop {
        let drawn = sides(given);
        if fits(&drawn) {
            return drawn;
        }
        if given.steps == STEPS {
            break;
        }
        given.steps += 1;
    }
    // The stuck count goes next, and then the right side whole.
    given.stuck = true;
    let (left, right) = sides(given);
    let taken = spans_width(&left) + if left.is_empty() { 0 } else { GAP };
    let free = room.saturating_sub(taken);
    let whole = held_to(right, free);
    if whole.is_empty() && says.note.is_some() {
        // A note is gone at his next key and where he is can be read
        // again then: short of room for both, the note's fewest words
        // are said without it, or a key the portal refused would seem
        // to have done nothing. A search gone round an end says so
        // the same way, though the one key wrote both.
        let alone = held_to(told(says, theme, given), free);
        if !alone.is_empty() {
            return (left, alone);
        }
        // Too long even so, as one that holds what he typed or a
        // cell's name may be at any width, it's cut at a whole word:
        // its first words still say what became of his key, which is
        // why every note leads with that, and the name of the cell
        // Tab wrote on a command line by its address still says which
        // cell that is.
        if free >= LEAST
            && !says.whole
            && let Some([said, ..]) = says.note
        {
            let muted = Style::inked(theme.ink("muted"));
            return (left, vec![(cut(said, free), muted)]);
        }
        // A note with no room for that much takes nothing's place:
        // the line says what it would with none.
        let unsaid = Says {
            note: None,
            ..*says
        };
        return fitted(&unsaid, theme, room);
    }
    if whole.is_empty() {
        // Where he is outlasts the counts: it answers the key he
        // pressed last, and the counts are said again once there's room.
        let place = placed(says, theme).into_iter().collect();
        return (left, held_to(place, free));
    }
    (left, whole)
}

/// The right side in the room the left leaves it: whole, or not at all,
/// since half a count or a mark alone says less than nothing. A note
/// too long for the room is cut by the line itself, which knows its
/// first part from the rest.
fn held_to(right: Vec<Span>, room: usize) -> Vec<Span> {
    if spans_width(&right) <= room {
        right
    } else {
        Vec::new()
    }
}

/// What stands for the start of what's typed where it's followed past
/// the row's first square, as a name cut at its end closes.
const OFF: &str = "\u{2026}";

/// What's typed, kept to its end where it's longer than `room`: the
/// words at the caret are the ones he is typing, and a line cut at
/// the row's width hid them (Joel, 2026-12-10: "the Ex line didn't
/// scroll as I was typing so there was no way to see it all"). [`OFF`]
/// takes the place of its start, and no character as wide as two squares is ever halved: the
/// line is a square short there instead.
fn followed(spans: &mut [Span], room: usize) {
    let over = spans_width(spans).saturating_sub(room);
    let Some((typed, _)) = spans.last_mut() else {
        return;
    };
    if over == 0 {
        return;
    }
    let mut gone = 0;
    let end: String = typed
        .chars()
        .skip_while(|character| {
            let goes = gone < over + width(OFF);
            gone += width(character.encode_utf8(&mut [0; 4]));
            goes
        })
        .collect();
    *typed = format!("{OFF}{end}");
}

/// Draws the line on a row of the frame.
pub fn draw(frame: &mut Frame, row: u16, says: &Says, theme: &Theme) {
    // No ground of the line's own in any mode: the terminal's shows
    // through the whole row, and a picture behind it, as they do
    // behind the cell's own line over it. Its words start on the
    // row's first square and end on its last, where the cell's do.
    frame.fill(0, row, frame.columns, Style::default());
    let room = frame.columns;
    let (left, right) = fitted(says, theme, usize::from(room));
    let mut column = 0;
    for (words, style) in &left {
        let rest = room.saturating_sub(column);
        column += frame.write(column, row, words, *style, rest);
    }
    let wide = u16::try_from(spans_width(&right)).unwrap_or(u16::MAX);
    // The right side keeps to the right edge, and never starts before
    // the left's end, whatever was fitted.
    let mut at = room.saturating_sub(wide).max(column);
    for (words, style) in &right {
        let rest = room.saturating_sub(at);
        at += frame.write(at, row, words, *style, rest);
    }
}

/// Draws the row under the line, and says the square the caret stands
/// on while something is typed there, which is `at` letters' bytes
/// into it, or its end: a command after its colon, a
/// place asked for after the prompt that asks it, or a search after
/// the way it goes, as his editor's command line has them under its
/// status line. At any other time the row is empty, but for a note
/// ([`noted`]). It has no ground of its own either.
pub fn typed(frame: &mut Frame, row: u16, mode: Mode, at: usize, theme: &Theme) -> Option<u16> {
    frame.fill(0, row, frame.columns, Style::default());
    let (prompt, typed) = match mode {
        Mode::Command(typed) => (":", typed),
        Mode::Place(typed) => (ASKS, typed),
        Mode::Search { typed, back } => (if back { "?" } else { "/" }, typed),
        _ => return None,
    };
    // The caret stands `at` letters' bytes into what's typed, and at
    // its end where that's no place in it.
    let (before, after) = typed.split_at_checked(at).unwrap_or((typed, ""));
    let text = Style::inked(theme.ink("text"));
    let mut spans = [
        (prompt.to_owned(), Style::inked(theme.ink("accent"))),
        (one_line(before).into_owned(), text),
    ];
    // What's typed before the caret leaves the row's last square to
    // it, and one longer than that is followed to the caret.
    let held = frame.columns.saturating_sub(1);
    followed(&mut spans, usize::from(held));
    let mut column = 0;
    for (words, style) in &spans {
        let rest = held.saturating_sub(column);
        column += frame.write(column, row, words, *style, rest);
    }
    // What follows the caret is read from its square on, as far as
    // the row goes.
    let rest = frame.columns.saturating_sub(column);
    frame.write(column, row, &one_line(after), text, rest);
    Some(column)
}

/// Says a note on the row under the line, where nothing is typed on
/// it: what the portal has to say for the moment, as his editor's
/// messages are said on the row under its status line and never on
/// the line. Said at the line's right it took the counts' place, so
/// what the line says of who needs him came and went by the key
/// (Joel, 2026-12-11: "i don't like how the needs you part of the
/// bar changes"). It starts on the row's first square, as his
/// editor's messages do, in the ink his editor gives one of its kind
/// ([`inked`]). With no room for all of it
/// the parts after its first go, which say what could be done
/// instead, the last of them first and one at a time as the line's
/// menu gives up its commands: a part that says why stays while it
/// has room, whatever follows it. Then its first is cut at a whole
/// word; one that's said `whole` or not at all is left unsaid.
pub fn noted(frame: &mut Frame, row: u16, note: &[String], whole: bool, theme: &Theme) {
    let room = usize::from(frame.columns);
    let separator = separator(theme);
    let fewer = (1..=note.len()).rev();
    let fits = fewer
        .map(|parts| one_line(&note[..parts].join(&separator)).into_owned())
        .find(|said| width(said) <= room);
    let said = match (fits, note) {
        (Some(said), _) => said,
        (None, [first, ..]) if !whole => cut(first, room),
        _ => return,
    };
    let ink = Style::inked(theme.ink(inked(&said)));
    frame.write(0, row, &said, ink, frame.columns);
}

/// The ink a note is said in, by its kind as his editor tells one:
/// an error in the alert's ink and a search gone round an end in the
/// warning's, as his editor's `ErrorMsg` and `WarningMsg` are drawn,
/// and all else in the text's. In one ink a refused command read as
/// a count typed or a place found does (Joel, 2026-12-12: "various
/// edge cases of invalid inputs and shit look way different"). The
/// kind is read from the words themselves: an error opens with his
/// editor's number for it, "E486: ", and the search's with the words
/// his editor says, so whoever says a note needn't say its kind too
/// and a number added to one colours it.
fn inked(said: &str) -> &'static str {
    let numbered = said.strip_prefix('E').is_some_and(|after| {
        let number = after.trim_start_matches(|figure: char| figure.is_ascii_digit());
        number.len() < after.len() && number.starts_with(": ")
    });
    if numbered {
        "alert"
    } else if said.starts_with("search hit ") {
        "warning"
    } else {
        "text"
    }
}

/// The words the line names a mode by ([`mode_of`]).
#[cfg(test)]
pub(crate) const NAMED: [&str; 5] = ["NOR", "INS", "VIS", "V-L", "CMD"];

/// A line's two sides, for the cases here and the window's, which read
/// a whole row back. Its left says only a mode by its word and how far
/// back the cell is scrolled, and nothing so far apart as two squares,
/// so the left is what stands before the line's first two squares of
/// nothing where that opens with a mode or ends on how far back, and
/// all the line says is its right where it doesn't: under the finder
/// the left is most often empty, and the right parts what it says by
/// two squares too.
#[cfg(test)]
pub(crate) fn parted(line: &str) -> (&str, &str) {
    let line = line.trim_end();
    let (left, right) = line.split_once("  ").unwrap_or((line, ""));
    let lefts = NAMED.iter().any(|mode| left.starts_with(mode)) || left.ends_with(" back");
    if lefts {
        (left, right.trim_start())
    } else {
        ("", line.trim_start())
    }
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;
    use crate::frame::Held;

    fn theme() -> Theme {
        Theme::of(
            &[("accent", Color::DarkCyan), ("alert", Color::DarkRed)],
            &[
                ("separator", "\u{b7}"),
                ("waitsOnJoel", "W"),
                ("caution", "!"),
            ],
        )
    }

    /// The caret at the end of what's typed, however long that is.
    const END: usize = usize::MAX;

    fn at(columns: u16, says: &Says) -> String {
        let mut frame = Frame::new(columns, 1);
        draw(&mut frame, 0, says, &theme());
        frame.row_text(0)
    }

    /// The line over a cell he is choosing among cells from, under the
    /// finder, the one place it names no mode.
    fn shown(standing: Standing) -> Says<'static> {
        Says {
            mode: Mode::Finder,
            standing,
            leaves: Some(ESCAPE),
            back: 0,
            found: None,
            picked: None,
            wanting: Some((7, 2)),
            note: None,
            whole: false,
            newer: false,
            pi: Pi::default(),
        }
    }

    /// The line while the keys are the cell's.
    fn resting(standing: Standing) -> Says<'static> {
        Says {
            mode: Mode::Cell,
            ..shown(standing)
        }
    }

    /// The line once he has taken the keys.
    fn standing_on(standing: Standing) -> Says<'static> {
        Says {
            mode: Mode::Normal,
            ..shown(standing)
        }
    }

    #[test]
    fn in_insert_it_names_the_mode_and_says_of_the_cells_what_normal_says() {
        let among = resting(Standing::NeedsYou);
        let line = at(80, &among);
        assert_eq!(parted(&line), ("INS", "W 7  ! 2"));
        // Two squares of nothing part the counts and no mark does.
        assert!(!line.contains('\u{b7}'), "a mark parts them: {line:?}");
        // The cells are said as Normal says them, whichever the cell
        // shown is, and Insert adds nothing to them.
        for standing in [Standing::NeedsYou, Standing::Stuck, Standing::Moving] {
            let normal = at(80, &standing_on(standing));
            assert_eq!(
                parted(&at(80, &resting(standing))).1,
                parted(&normal).1,
                "over a cell that stands {standing:?}"
            );
        }
        assert!(
            line.starts_with("INS "),
            "the mode isn't at the line's left: {line:?}"
        );
        assert_eq!(
            line.chars().count(),
            80,
            "the count isn't at the line's right: {line:?}"
        );
        // The only cell that needs him isn't counted while it's the
        // one shown, though the stuck are said, and nothing wanting
        // him leaves the mode alone.
        let alone = Says {
            wanting: Some((1, 2)),
            ..resting(Standing::NeedsYou)
        };
        assert_eq!(parted(&at(80, &alone)).1, "! 2");
        let none = Says {
            wanting: Some((0, 0)),
            ..resting(Standing::Moving)
        };
        assert_eq!(at(80, &none), "INS");
        // A build with no chord to Normal names none.
        let unnamed = Says {
            leaves: None,
            ..among
        };
        assert_eq!(parted(&at(80, &unnamed)), ("INS", "W 7  ! 2"));
        // A chord to Normal that isn't his editor's Escape is said
        // after the mode, as nothing else would say it.
        let other = Says {
            leaves: Some("Ctrl+\\ Ctrl+N"),
            ..among
        };
        assert_eq!(
            parted(&at(80, &other)),
            ("INS Ctrl+\\ Ctrl+N normal", "W 7  ! 2")
        );
    }

    #[test]
    fn in_insert_the_chord_to_normal_goes_first_and_then_the_counts() {
        let says = Says {
            leaves: Some("Ctrl+\\ Ctrl+N"),
            ..resting(Standing::NeedsYou)
        };
        let counts = "W 7  ! 2";
        assert_eq!(
            [34, 33, 13, 12, 8, 7].map(|columns| at(columns, &says)),
            [
                format!("INS Ctrl+\\ Ctrl+N normal  {counts}"),
                format!("INS{}{counts}", " ".repeat(22)),
                format!("INS  {counts}"),
                format!("INS{}W 7", " ".repeat(6)),
                "INS  W 7".to_owned(),
                "INS".to_owned(),
            ]
        );
    }

    #[test]
    fn in_insert_a_silent_node_is_said_beside_the_mode() {
        let silent = Says {
            wanting: None,
            ..resting(Standing::Moving)
        };
        assert_eq!(
            parted(&at(80, &silent)),
            ("INS", "! the node isn't answering")
        );
    }

    #[test]
    fn in_insert_a_note_is_said_beside_the_mode_and_names_the_chord_once() {
        let waits = [
            "typing is dropped until Gate on a Room shows".to_owned(),
            "Ctrl+\\ Ctrl+N takes the keys".to_owned(),
        ];
        let waiting = Says {
            note: Some(&waits),
            leaves: Some("Ctrl+\\ Ctrl+N"),
            ..resting(Standing::NeedsYou)
        };
        let whole = "typing is dropped until Gate on a Room shows \u{b7} \
                     Ctrl+\\ Ctrl+N takes the keys";
        for columns in [200, 80] {
            assert_eq!(
                parted(&at(columns, &waiting)),
                ("INS", whole),
                "{columns} columns name the chord twice, or not at all"
            );
        }
        // Short of room for its first part it's cut at a whole word,
        // and a note with no room at all leaves the line as with none.
        assert_eq!(
            parted(&at(27, &waiting)),
            ("INS", "typing is dropped\u{2026}")
        );
        assert_eq!(parted(&at(16, &waiting)), ("INS", "W 7  ! 2"));
    }

    #[test]
    fn once_the_keys_are_the_window_s_it_names_normal_and_says_who_needs_him_and_no_cell() {
        // Normal is named as any mode is, at the line's left, and the
        // counts stand at its right.
        assert_eq!(
            at(80, &standing_on(Standing::Moving)),
            format!("NOR{}W 7  ! 2", " ".repeat(69))
        );
        // Under the finder its prompt says where the keys go.
        assert_eq!(parted(&at(80, &shown(Standing::Moving))), ("", "W 7  ! 2"));
        // The chord to Normal is said only where it would give it.
        assert_eq!(at(80, &standing_on(Standing::Moving)).find("Shift"), None);
    }

    #[test]
    fn it_gives_way_in_its_one_order_as_the_window_narrows() {
        let says = Says {
            back: 40,
            ..standing_on(Standing::Moving)
        };
        let narrowing = [27, 26, 12, 7].map(|columns| at(columns, &says));
        assert_eq!(
            narrowing.each_ref().map(|line| parted(line)),
            [
                ("NOR 40 lines back", "W 7  ! 2"),
                ("NOR", "W 7  ! 2"),
                ("NOR", "W 7"),
                ("NOR", ""),
            ]
        );
        // One line back is said as one.
        let one = Says { back: 1, ..says };
        assert_eq!(parted(&at(60, &one)).0, "NOR 1 line back");
        // It follows the mode, a square between, whichever is named.
        let selecting = Says {
            mode: Mode::Selecting(Selects::Lines),
            ..says
        };
        assert_eq!(parted(&at(60, &selecting)).0, "V-L 40 lines back");
        // Under the finder it's said with no mode before it.
        let under = Says {
            mode: Mode::Finder,
            ..says
        };
        assert!(
            at(60, &under).starts_with("40 lines back "),
            "how far back isn't at the line's left: {:?}",
            at(60, &under)
        );
    }

    /// The words a line holds.
    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn the_mode_is_never_drawn_over_and_no_word_is_cut_part_way() {
        /// What the line is asked to say at every width.
        fn swept<'a>(
            mode: Mode<'a>,
            note: Option<&'a [String]>,
            wanting: Option<(usize, usize)>,
        ) -> Says<'a> {
            Says {
                mode,
                note,
                wanting,
                back: 1200,
                ..shown(Standing::Moving)
            }
        }
        /// The same with the cursor on a match, said its widest.
        fn lit(says: Says<'_>) -> Says<'_> {
            let found = Some(Place {
                nth: 1000,
                of: MOST + 1,
            });
            Says { found, ..says }
        }
        let stray = ["x not here".to_owned(), "i types".to_owned()];
        let menu = ["q closes".to_owned(), "quit closes".to_owned()];
        let both = Some((7, 2));
        let picked = Some(Picked::Characters(12345));
        let selecting = Mode::Selecting(Selects::Letters);
        let cases = [
            (swept(Mode::Cell, None, both), "INS "),
            (swept(Mode::Cell, Some(&stray), both), "INS "),
            (swept(Mode::Cell, None, None), "INS "),
            // No mode is named under the finder, so there's none to
            // draw over: no word is cut.
            (swept(Mode::Finder, None, both), ""),
            (swept(Mode::Finder, None, None), ""),
            (swept(Mode::Normal, None, both), "NOR "),
            (swept(Mode::Normal, Some(&stray), both), "NOR "),
            (swept(Mode::Normal, None, None), "NOR "),
            (swept(Mode::Command("q"), Some(&menu), both), "CMD "),
            (swept(Mode::Command("q"), None, both), "CMD "),
            // Where he is, beside each thing that can follow it.
            (lit(swept(Mode::Normal, None, both)), "NOR "),
            (lit(swept(Mode::Normal, Some(&stray), both)), "NOR "),
            (lit(swept(Mode::Normal, None, None)), "NOR "),
            (
                Says {
                    picked,
                    ..swept(selecting, None, both)
                },
                "VIS ",
            ),
            (
                Says {
                    picked,
                    ..swept(selecting, Some(&stray), both)
                },
                "VIS ",
            ),
        ];
        for (says, opens) in cases {
            // A note with no room is left out, and the counts are said.
            let unsaid = Says { note: None, ..says };
            let mut whole = words(&at(400, &says));
            whole.extend(words(&at(400, &unsaid)));
            whole.extend(["node", "silent"].map(str::to_owned));
            for columns in 10..=140 {
                let line = at(columns, &says);
                assert!(
                    format!("{line} ").starts_with(opens),
                    "{columns} columns drew over the mode: {line:?}"
                );
                let cut: Vec<String> = words(&line)
                    .into_iter()
                    .filter(|word| !whole.contains(word))
                    .collect();
                assert_eq!(cut, [""; 0], "{columns} columns cut a word: {line:?}");
                assert!(
                    !line.trim_end().ends_with('\u{b7}'),
                    "{columns} columns end on a separator: {line:?}"
                );
                // Its total's "+" is a word's last letter, which the
                // words above would let go unseen.
                assert!(
                    says.found.is_none()
                        || !line.contains(" of ")
                        || line.contains("1000 of 1000+"),
                    "{columns} columns cut the match's place: {line:?}"
                );
            }
        }
    }

    #[test]
    fn words_in_the_counts_place_give_way_as_the_counts_do() {
        let silent = Says {
            wanting: None,
            ..shown(Standing::Moving)
        };
        assert_eq!(
            [54, 18, 10].map(|columns| at(columns, &silent)),
            [
                format!("{}! the node isn't answering", " ".repeat(28)),
                "     ! node silent".to_owned(),
                String::new(),
            ]
        );
        let stray = ["x not here".to_owned(), "i types".to_owned()];
        let noted = Says {
            note: Some(&stray),
            ..standing_on(Standing::Moving)
        };
        let narrowing = [38, 18, 14].map(|columns| at(columns, &noted));
        assert_eq!(
            narrowing.each_ref().map(|line| parted(line)),
            [
                ("NOR", "x not here \u{b7} i types"),
                ("NOR", "x not here"),
                // With no room for it the line reads as with no note.
                ("NOR", "W 7  ! 2"),
            ]
        );
    }

    #[test]
    fn it_names_every_mode_in_three_capitals_and_none_under_the_finder() {
        let counts = "W 7  ! 2";
        assert_eq!(at(80, &shown(Standing::Quiet)).trim_start(), counts);
        let place = Mode::Place("");
        let search = Mode::Search {
            typed: "",
            back: false,
        };
        for (mode, named) in [
            (Mode::Cell, "INS"),
            (Mode::Normal, "NOR"),
            (Mode::List, "NOR"),
            (Mode::Selecting(Selects::Letters), "VIS"),
            (Mode::Selecting(Selects::Lines), "V-L"),
            (Mode::Command(""), "CMD"),
            (place, "CMD"),
            (search, "CMD"),
        ] {
            let says = Says {
                mode,
                ..shown(Standing::Quiet)
            };
            assert_eq!(
                parted(&at(80, &says)),
                (named, counts),
                "the line in {mode:?}"
            );
        }
    }

    #[test]
    fn a_command_line_s_menu_lists_as_many_of_its_commands_as_it_has_room_for() {
        let menu = ["q closes", "noh unlights", "ls lists", "b opens"].map(str::to_owned);
        let says = Says {
            mode: Mode::Command(""),
            note: Some(&menu),
            ..shown(Standing::Quiet)
        };
        let narrowing = [49, 38, 27, 17, 12].map(|columns| at(columns, &says));
        assert_eq!(
            narrowing.each_ref().map(|line| parted(line)),
            [
                (
                    "CMD",
                    "q closes \u{b7} noh unlights \u{b7} ls lists \u{b7} b opens"
                ),
                ("CMD", "q closes \u{b7} noh unlights"),
                ("CMD", "q closes"),
                ("CMD", "q closes"),
                // With no room for one the line says what it would
                // with no menu.
                ("CMD", "W 7"),
            ]
        );
    }

    #[test]
    fn a_cell_s_name_on_a_command_line_is_cut_to_the_room_it_has() {
        let named = [
            "Kelp in an Estuary as a Tidal Garden Breakwater".to_owned(),
            "50 of 50".to_owned(),
        ];
        let says = Says {
            mode: Mode::Command("b YSD6OO"),
            note: Some(&named),
            ..shown(Standing::Quiet)
        };
        let narrowing = [63, 52, 28, 12].map(|columns| at(columns, &says));
        assert_eq!(
            narrowing.each_ref().map(|line| parted(line)),
            [
                (
                    "CMD",
                    "Kelp in an Estuary as a Tidal Garden Breakwater \u{b7} 50 of 50"
                ),
                // Which of how many goes first, and then the name's
                // end: the address alone says less than half a name.
                ("CMD", "Kelp in an Estuary as a Tidal Garden Breakwater"),
                ("CMD", "Kelp in an Estuary as\u{2026}"),
                // With no room for a word or two of it the line says
                // what it would with no name.
                ("CMD", "W 7"),
            ]
        );
    }

    #[test]
    fn a_command_being_typed_is_on_the_row_under_the_line_which_holds_the_caret() {
        let says = Says {
            mode: Mode::Command("qu"),
            ..shown(Standing::Quiet)
        };
        let mut frame = Frame::new(40, 2);
        draw(&mut frame, 0, &says, &theme());
        let caret = typed(&mut frame, 1, says.mode, END, &theme());
        // The line over it names the mode and says of the cells what
        // it says in Normal.
        assert_eq!(parted(&frame.row_text(0)), ("CMD", "W 7  ! 2"));
        assert_eq!(frame.row_text(1), ":qu");
        assert_eq!(caret, Some(3), "the caret isn't after what's typed");
        // A match still under the cursor is left unsaid while he types
        // a command, as his editor's line says none over its own.
        let lit = Says {
            found: Some(Place { nth: 2, of: 17 }),
            picked: Some(Picked::Lines(3)),
            ..says
        };
        assert_eq!(at(40, &lit), at(40, &says));
    }

    #[test]
    fn the_row_under_the_line_is_empty_until_something_is_typed_there() {
        for mode in [
            Mode::Cell,
            Mode::Finder,
            Mode::List,
            Mode::Normal,
            Mode::Selecting(Selects::Lines),
        ] {
            let mut frame = Frame::new(40, 2);
            // What a command left there is gone once it's run.
            typed(&mut frame, 1, Mode::Command("qu"), END, &theme());
            let caret = typed(&mut frame, 1, mode, END, &theme());
            assert_eq!((frame.row_text(1).as_str(), caret), ("", None), "{mode:?}");
        }
    }

    /// What a row of `columns` under a line says of `note`.
    fn under(columns: u16, note: &[&str], whole: bool) -> String {
        let note: Vec<String> = note.iter().map(|part| (*part).to_owned()).collect();
        let mut frame = Frame::new(columns, 2);
        noted(&mut frame, 1, &note, whole, &theme());
        assert_eq!(frame.row_text(0), "", "a note was said on the line");
        frame.row_text(1)
    }

    #[test]
    fn a_note_is_said_on_the_row_under_the_line_from_its_first_square() {
        // All of it where it fits, to the row's last square.
        let unknown = ["no command nonesuch", ":q closes"];
        let all = "no command nonesuch \u{b7} :q closes";
        assert_eq!(under(31, &unknown, false), all);
        // What could be done instead goes first, whole, and then what
        // was done is cut at a whole word.
        assert_eq!(under(30, &unknown, false), "no command nonesuch");
        assert_eq!(under(19, &unknown, false), "no command nonesuch");
        assert_eq!(under(18, &unknown, false), "no command\u{2026}");
        // A note of more parts gives up its last first, one at a
        // time: why a cell is gone stays while it has room, though
        // how its record is read has none.
        let gone = ["no cell: Lanes", "ended 12 min", ":Record 2 reads it"];
        let why = "no cell: Lanes \u{b7} ended 12 min";
        assert_eq!(under(50, &gone, false), format!("{why} \u{b7} {}", gone[2]));
        assert_eq!(under(49, &gone, false), why);
        assert_eq!(under(29, &gone, false), why);
        assert_eq!(under(28, &gone, false), gone[0]);
        // The leader's verbs are said whole or not at all.
        let verbs = ["b back \u{b7} f find \u{b7} n next"];
        assert_eq!(under(24, &verbs, true), verbs[0]);
        assert_eq!(under(23, &verbs, true), "");
    }

    #[test]
    fn a_note_under_the_line_is_in_the_text_s_ink_on_no_ground() {
        let theme = Theme::of(&[("muted", Color::Grey), ("text", Color::White)], &[]);
        let note = ["mark not set".to_owned()];
        let mut frame = Frame::new(40, 2);
        noted(&mut frame, 1, &note, false, &theme);
        // As his editor's messages are: its text, on the terminal's
        // own ground.
        for column in 0..12 {
            let style = frame.get(column, 1).style;
            assert_eq!(
                (style.ink, style.ground),
                (Color::White, Color::Reset),
                "square {column} of a plain note"
            );
        }
    }

    #[test]
    fn an_error_is_in_the_alert_s_ink_and_a_search_gone_round_in_the_warning_s() {
        let theme = Theme::of(
            &[
                ("alert", Color::DarkRed),
                ("warning", Color::DarkYellow),
                ("text", Color::White),
            ],
            &[("separator", "\u{b7}")],
        );
        let ink_of = |note: &[&str], columns: u16| {
            let note: Vec<String> = note.iter().map(|part| (*part).to_owned()).collect();
            let mut frame = Frame::new(columns, 2);
            noted(&mut frame, 1, &note, false, &theme);
            let said = frame.row_text(1);
            let inks: Vec<Color> = (0..said.chars().count())
                .map(|column| {
                    let column = u16::try_from(column).expect("a row is short");
                    frame.get(column, 1).style.ink
                })
                .collect();
            assert!(!inks.is_empty(), "nothing was said of {note:?}");
            let first = inks[0];
            assert!(
                inks.iter().all(|ink| *ink == first),
                "{said:?} is in more inks than one"
            );
            first
        };
        // His editor's errors, each by its number, and all of the
        // row with it: what could be done instead is the same message.
        for error in [
            &["E486: Pattern not found: zz"][..],
            &["E20: Mark not set"],
            &["E86: Buffer 7 does not exist", ":ls lists them"],
        ] {
            assert_eq!(ink_of(error, 60), Color::DarkRed, "{error:?}");
        }
        // Cut short it's an error still.
        assert_eq!(
            ink_of(&["E486: Pattern not found: zz"], 20),
            Color::DarkRed,
            "an error cut to its room"
        );
        // A search that went round an end, either way.
        for round in [
            "search hit BOTTOM, continuing at TOP",
            "search hit TOP, continuing at BOTTOM",
        ] {
            assert_eq!(ink_of(&[round], 60), Color::DarkYellow, "{round:?}");
        }
        // Nothing else is either, though it opens as one does.
        for plain in [
            "2 lines yanked",
            "Esc ends",
            "E: no number",
            "E486 no colon",
            "E486:no space",
            "an E486: within",
            "search for it",
            "3d",
        ] {
            assert_eq!(ink_of(&[plain], 60), Color::White, "{plain:?}");
        }
    }

    #[test]
    fn a_place_asked_for_is_typed_under_the_line_by_a_prompt_of_its_own() {
        let drawn = |columns: u16, says: &Says| {
            let mut frame = Frame::new(columns, 2);
            draw(&mut frame, 0, says, &theme());
            let caret = typed(&mut frame, 1, says.mode, END, &theme());
            (frame.row_text(0), frame.row_text(1), caret)
        };
        // The prompt stands where a command's colon does, the caret
        // after what's typed.
        let asks = Says {
            mode: Mode::Place("~/src/reef"),
            ..shown(Standing::Quiet)
        };
        let (_, under, caret) = drawn(60, &asks);
        assert_eq!((under.as_str(), caret), ("in: ~/src/reef", Some(14)));
        // A place longer than the row is followed to its end.
        let long = Says {
            mode: Mode::Place("~/src/github.com/reef/shoal"),
            ..asks
        };
        let (_, under, caret) = drawn(20, &long);
        assert_eq!(
            (under.as_str(), caret),
            ("in: \u{2026}com/reef/shoal", Some(19))
        );
        // What it asks is said whole where there's room, and gives
        // up its last part first where there isn't, as a menu does.
        let note = ["a folder or a place", "for: mend it", "Esc leaves it"].map(str::to_owned);
        let noted = Says {
            note: Some(&note),
            ..asks
        };
        let (line, ..) = drawn(80, &noted);
        let (left, right) = parted(&line);
        assert_eq!(left, "CMD");
        for part in &note {
            assert!(right.contains(part.as_str()), "{part} unsaid in: {right}");
        }
        let (line, under, _) = drawn(40, &noted);
        let (left, right) = parted(&line);
        assert_eq!((left, under.as_str()), ("CMD", "in: ~/src/reef"));
        assert!(right.starts_with("a folder or a place"), "said: {right}");
        assert!(right.ends_with("for: mend it"), "cut mid-part: {right}");
    }

    #[test]
    fn the_caret_stands_where_a_key_moved_it_and_what_follows_is_read_after_it() {
        let drawn = |columns: u16, line: &'static str, at: usize| {
            let mut frame = Frame::new(columns, 1);
            let caret = typed(&mut frame, 0, Mode::Command(line), at, &theme());
            (frame.row_text(0), caret)
        };
        // The line reads whole, the caret on the letter it's before.
        assert_eq!(drawn(20, "b gate", 2), (":b gate".to_owned(), Some(3)));
        assert_eq!(drawn(20, "b gate", 0), (":b gate".to_owned(), Some(1)));
        assert_eq!(drawn(20, "b gate", 6), (":b gate".to_owned(), Some(7)));
        // A place inside a letter is none in the line: its end.
        assert_eq!(drawn(20, "h\u{e9}", 2), (":h\u{e9}".to_owned(), Some(3)));
        // What's before the caret is followed to it where it's
        // longer than the row, and what's after it is cut at the
        // row's end.
        let long = "Sprout in //areas/core/kelp fix the thing";
        assert_eq!(
            drawn(30, long, 27),
            (":Sprout in //areas/core/kelp f".to_owned(), Some(28)),
            "a caret with room before it"
        );
        assert_eq!(
            drawn(16, long, 27),
            (":\u{2026}eas/core/kelp".to_owned(), Some(15)),
            "a caret past the row's width"
        );
    }

    #[test]
    fn a_command_longer_than_the_row_is_followed_to_its_end_under_the_caret() {
        let long = "Sprout in //areas/core/kelp fix the thing";
        let drawn = |columns: u16, mode: Mode| {
            let mut frame = Frame::new(columns, 1);
            let caret = typed(&mut frame, 0, mode, END, &theme());
            (frame.row_text(0), caret)
        };
        // The row's last square is the caret's, and the mark says the
        // command's start is off the row.
        assert_eq!(
            drawn(16, Mode::Command(long)),
            (":\u{2026}fix the thing".to_owned(), Some(15)),
            "a long command"
        );
        let back = Mode::Search {
            typed: long,
            back: true,
        };
        assert_eq!(
            drawn(16, back),
            ("?\u{2026}fix the thing".to_owned(), Some(15)),
            "a long search"
        );
        // One that just fits is whole, and a letter more is followed.
        assert_eq!(
            drawn(16, Mode::Command("Sprout a thing")),
            (":Sprout a thing".to_owned(), Some(15)),
            "a command as long as its room"
        );
        assert_eq!(
            drawn(16, Mode::Command("Sprout a things")),
            (":\u{2026}rout a things".to_owned(), Some(15)),
            "a command a letter longer"
        );
        // A character two squares wide is never halved: the row is
        // a square short instead.
        assert_eq!(
            drawn(5, Mode::Command("a\u{4e16}\u{754c}b")),
            (":\u{2026}b".to_owned(), Some(3)),
            "a wide character at the cut"
        );
        // A row with no room for a letter of it still holds the
        // prompt and the caret.
        let (row, caret) = drawn(2, Mode::Command(long));
        assert_eq!((row.trim_end(), caret), (":", Some(1)), "a row of two");
    }

    #[test]
    fn a_search_being_typed_is_under_the_line_by_the_way_it_goes() {
        for (back, under) in [(false, "/two"), (true, "?two")] {
            let says = Says {
                mode: Mode::Search { typed: "two", back },
                found: Some(Place { nth: 2, of: 17 }),
                back: 40,
                ..shown(Standing::Quiet)
            };
            let mut frame = Frame::new(60, 2);
            draw(&mut frame, 0, &says, &theme());
            let caret = typed(&mut frame, 1, says.mode, END, &theme());
            // How far back the cell is scrolled is still said at the
            // left, as in Normal, and no match is said.
            assert_eq!(
                parted(&frame.row_text(0)),
                ("CMD 40 lines back", "W 7  ! 2")
            );
            assert_eq!(frame.row_text(1), under);
            assert_eq!(caret, Some(4), "the caret isn't after what's typed");
        }
    }

    #[test]
    fn normal_says_which_match_the_cursor_is_on_as_his_editor_s_line_does() {
        let says = Says {
            found: Some(Place { nth: 2, of: 17 }),
            ..standing_on(Standing::Quiet)
        };
        // It's at the right, before the counts, as his editor's line
        // has it before its diagnostics, and the left says the mode.
        assert_eq!(parted(&at(60, &says)), ("NOR", "2 of 17  W 7  ! 2"));
        // How far back is still said at the left.
        let back = Says { back: 40, ..says };
        assert_eq!(
            parted(&at(60, &back)),
            ("NOR 40 lines back", "2 of 17  W 7  ! 2")
        );
        // With nothing told of the cells it stands alone, at the edge.
        let alone = Says {
            wanting: Some((0, 0)),
            ..says
        };
        assert_eq!(at(20, &alone), format!("NOR{}2 of 17", " ".repeat(10)));
        // Past the most that's counted the total says there are more.
        let many = Says {
            found: Some(Place {
                nth: 3,
                of: MOST + 1,
            }),
            ..says
        };
        assert!(
            parted(&at(60, &many)).1.starts_with("3 of 1000+  W"),
            "a total past the most counted: {:?}",
            at(60, &many)
        );
        // Only Normal says it: the finder's line is over another list.
        let under = Says {
            mode: Mode::Finder,
            ..says
        };
        assert_eq!(at(60, &under).find(" of "), None);
        // Its list, once the typing has stopped, is named as Normal
        // is.
        let list = Says {
            mode: Mode::List,
            ..says
        };
        assert_eq!(parted(&at(60, &list)), ("NOR", "W 7  ! 2"));
        // In Insert the cell is its program's: a match he left the
        // cursor on when he gave the keys back isn't said under it.
        let rest = Says {
            mode: Mode::Cell,
            ..says
        };
        assert_eq!(at(80, &rest), at(80, &resting(Standing::Quiet)));
    }

    #[test]
    fn where_he_is_is_said_muted_as_his_editor_s_line_says_it() {
        let muted = Color::DarkGrey;
        let theme = Theme::of(&[("muted", muted), ("text", Color::White)], &[]);
        let inks = |says: &Says, words: &str| {
            let mut frame = Frame::new(60, 1);
            draw(&mut frame, 0, says, &theme);
            let row = frame.row_text(0);
            let from = row.find(words).expect("the words are on the line");
            let from = u16::try_from(from).expect("a column of the line");
            let wide = u16::try_from(words.len()).expect("a few words");
            (from..from + wide)
                .map(|column| frame.get(column, 0).style.ink)
                .collect::<Vec<_>>()
        };
        let found = Says {
            found: Some(Place { nth: 2, of: 17 }),
            ..standing_on(Standing::Quiet)
        };
        assert_eq!(inks(&found, "2 of 17"), [muted; 7]);
        // The counts after it keep the ink they're said in. This
        // theme draws no marks, so the two numbers stand alone.
        let counts = inks(&found, "7  2");
        assert_eq!(
            (counts[0], counts[3]),
            (Color::White, Color::White),
            "a count isn't in the text's ink after where he is"
        );
        let picked = Says {
            mode: Mode::Selecting(Selects::Lines),
            picked: Some(Picked::Lines(3)),
            ..standing_on(Standing::Quiet)
        };
        assert_eq!(inks(&picked, "3 lines"), [muted; 7]);
    }

    #[test]
    fn where_he_is_outlasts_the_counts_as_the_window_narrows() {
        let says = Says {
            back: 40,
            found: Some(Place { nth: 2, of: 17 }),
            ..standing_on(Standing::Moving)
        };
        let narrowing = [36, 35, 21, 16, 12, 11].map(|columns| at(columns, &says));
        assert_eq!(
            narrowing.each_ref().map(|line| parted(line)),
            [
                ("NOR 40 lines back", "2 of 17  W 7  ! 2"),
                ("NOR", "2 of 17  W 7  ! 2"),
                ("NOR", "2 of 17  W 7"),
                ("NOR", "2 of 17"),
                ("NOR", "2 of 17"),
                // With no room for it the right side says nothing: a
                // count alone there would read as the whole answer.
                ("NOR", ""),
            ]
        );
        // In its last room it keeps the line's gap from the mode.
        let selecting = Says {
            mode: Mode::Selecting(Selects::Lines),
            found: None,
            picked: Some(Picked::Lines(3)),
            ..says
        };
        assert_eq!(at(12, &selecting), "V-L  3 lines");
        assert_eq!(at(11, &selecting), "V-L");
        // A silent node's words give way before it as the counts do.
        let silent = Says {
            wanting: None,
            ..says
        };
        assert_eq!(
            [60, 39, 26].map(|columns| parted(&at(columns, &silent)).1.to_owned()),
            [
                "2 of 17  ! the node isn't answering",
                "2 of 17  ! node silent",
                "2 of 17",
            ]
        );
    }

    #[test]
    fn a_note_with_no_room_beside_where_he_is_is_said_without_it() {
        let stray = ["x not here".to_owned(), "i types".to_owned()];
        let says = Says {
            back: 40,
            found: Some(Place { nth: 2, of: 17 }),
            note: Some(&stray),
            ..standing_on(Standing::Moving)
        };
        let narrowing = [43, 33, 23, 15, 14].map(|columns| at(columns, &says));
        assert_eq!(
            narrowing.each_ref().map(|line| parted(line)),
            [
                ("NOR", "2 of 17  x not here \u{b7} i types"),
                ("NOR", "2 of 17  x not here"),
                // The note is gone at his next key: it's said without
                // where he is rather than not at all.
                ("NOR", "x not here"),
                ("NOR", "x not here"),
                // With no room even so the line reads as with none,
                // and where he is has the room the note hadn't.
                ("NOR", "2 of 17"),
            ]
        );
        // A key refused while he selects is answered the same way.
        let refused = ["i not here", "y yanks", "Esc ends"].map(str::to_owned);
        let selecting = Says {
            mode: Mode::Selecting(Selects::Lines),
            picked: Some(Picked::Lines(3)),
            found: None,
            note: Some(&refused),
            ..says
        };
        assert_eq!(
            [24, 23, 15, 14].map(|columns| parted(&at(columns, &selecting)).1.to_owned()),
            ["3 lines  i not here", "i not here", "i not here", "3 lines"]
        );
        // A search gone round an end says so in one part, written by
        // the key that moved him: it too is said without where he is,
        // then cut at a whole word, and with no room for a dozen
        // squares of it the line is the match's again.
        let round = ["search hit BOTTOM, continuing at TOP".to_owned()];
        let wrapped = Says {
            note: Some(&round),
            ..says
        };
        assert_eq!(
            [50, 49, 41, 40, 17, 16].map(|columns| parted(&at(columns, &wrapped)).1.to_owned()),
            [
                "2 of 17  search hit BOTTOM, continuing at TOP",
                "search hit BOTTOM, continuing at TOP",
                "search hit BOTTOM, continuing at TOP",
                "search hit BOTTOM, continuing at\u{2026}",
                "search hit\u{2026}",
                "2 of 17",
            ]
        );
    }

    #[test]
    fn a_note_too_long_for_the_line_is_cut_at_a_whole_word_unless_it_s_said_whole() {
        // What he typed may be longer than any line: a search that
        // found nothing, and a command the portal doesn't have.
        let missed = ["Pattern not found: the gate that builds on a room".to_owned()];
        let says = Says {
            note: Some(&missed),
            ..standing_on(Standing::Moving)
        };
        assert_eq!(
            [54, 53, 28, 17, 16].map(|columns| parted(&at(columns, &says)).1.to_owned()),
            [
                "Pattern not found: the gate that builds on a room",
                "Pattern not found: the gate that builds\u{2026}",
                "Pattern not found:\u{2026}",
                "Pattern not\u{2026}",
                "W 7  ! 2",
            ]
        );
        // Only its first part is cut: what could be done instead is
        // gone before a word of what was done is.
        let unknown = [
            "no command write the whole of this down".to_owned(),
            ":q closes".to_owned(),
        ];
        let says = Says {
            note: Some(&unknown),
            ..says
        };
        assert_eq!(
            parted(&at(38, &says)).1,
            "no command write the whole\u{2026}"
        );
        // The leader's verbs are said whole or not at all.
        let verbs = ["b back \u{b7} f find \u{b7} n next \u{b7} x close".to_owned()];
        let says = Says {
            note: Some(&verbs),
            whole: true,
            ..says
        };
        assert_eq!(
            [39, 38].map(|columns| parted(&at(columns, &says)).1.to_owned()),
            [
                "b back \u{b7} f find \u{b7} n next \u{b7} x close",
                "W 7  ! 2"
            ]
        );
    }

    #[test]
    fn selecting_is_named_by_its_kind_and_says_how_much_as_his_editor_s_line_does() {
        // The kind in three capitals; how much is in his editor's words.
        let says = Says {
            mode: Mode::Selecting(Selects::Lines),
            picked: Some(Picked::Lines(3)),
            // A match the cursor is on is left unsaid while he selects.
            found: Some(Place { nth: 2, of: 17 }),
            ..standing_on(Standing::Quiet)
        };
        assert_eq!(parted(&at(60, &says)), ("V-L", "3 lines  W 7  ! 2"));
        let letters = Says {
            mode: Mode::Selecting(Selects::Letters),
            picked: Some(Picked::Characters(5)),
            back: 40,
            ..says
        };
        // How far back follows the mode, and after how much is selected
        // the side is normal's: who needs him, and who is stuck.
        assert_eq!(
            parted(&at(60, &letters)),
            ("VIS 40 lines back", "5 characters  W 7  ! 2")
        );
        // Normal says nothing of a selection it doesn't hold.
        let normal = Says {
            mode: Mode::Normal,
            found: None,
            ..says
        };
        assert_eq!(parted(&at(60, &normal)), ("NOR", "W 7  ! 2"));
    }

    #[test]
    fn nothing_wanting_him_leaves_the_right_side_empty() {
        let says = Says {
            wanting: Some((0, 0)),
            ..standing_on(Standing::Dormant)
        };
        // In Normal the mode is then all the line says, and under the
        // finder, where none is named, it's empty.
        assert_eq!(at(80, &says), "NOR");
        let under = Says {
            mode: Mode::Finder,
            ..says
        };
        assert_eq!(at(80, &under), "");
        let resting = Says {
            mode: Mode::Cell,
            ..says
        };
        assert_eq!(at(80, &resting), "INS");
    }

    #[test]
    fn a_newer_portal_installed_is_said_last_and_is_the_first_to_give_way() {
        let says = Says {
            newer: true,
            ..resting(Standing::Moving)
        };
        let counts = "W 7  ! 2";
        // After the counts, two squares of nothing between them.
        let wide = format!("{counts}  newer ostiole: :restart");
        assert_eq!(parted(&at(139, &says)), ("INS", &*wide));
        // As wide as the line whole, it's said: 3, 2, 8, 2, 23.
        assert_eq!(parted(&at(38, &says)), ("INS", &*wide));
        // A square short, it goes whole and neither count does.
        assert_eq!(parted(&at(37, &says)), ("INS", counts));
        // And it's said where there are no counts, and with where
        // he is before it.
        let alone = Says {
            wanting: Some((0, 0)),
            ..says
        };
        assert_eq!(parted(&at(80, &alone)), ("INS", "newer ostiole: :restart"));
        let placed = Says {
            mode: Mode::Normal,
            found: Some(Place { nth: 2, of: 17 }),
            ..alone
        };
        assert_eq!(
            parted(&at(80, &placed)),
            ("NOR", "2 of 17  newer ostiole: :restart")
        );
        // A note at the line's right is what the line is for then.
        let asked = ["where the new work begins".to_owned()];
        let noted = Says {
            mode: Mode::Place(""),
            note: Some(&asked),
            ..alone
        };
        let line = at(80, &noted);
        assert!(line.ends_with("where the new work begins"), "{line:?}");
        assert!(!line.contains("newer"), "said beside a note: {line:?}");
        // One that isn't installed is never said.
        let none = Says {
            newer: false,
            ..says
        };
        assert_eq!(parted(&at(139, &none)), ("INS", counts));
    }

    #[test]
    fn a_count_is_a_number_after_its_mark_and_no_word() {
        let says = Says {
            wanting: Some((1, 0)),
            ..shown(Standing::Moving)
        };
        assert_eq!(
            parted(&at(80, &says)).1,
            "W 1",
            "one cell needing him is said in words"
        );
        let line = at(139, &standing_on(Standing::Moving));
        for word in ["need", "you", "more", "stuck"] {
            assert!(!line.contains(word), "a count says {word:?}: {line:?}");
        }
    }

    #[test]
    fn a_count_is_of_every_cell_and_none_is_said_of_the_shown_cell_alone() {
        for standing in [Standing::NeedsYou, Standing::Stuck, Standing::Moving] {
            assert_eq!(
                parted(&at(80, &shown(standing))).1,
                "W 7  ! 2",
                "not the figure the launcher gives, over a cell that stands {standing:?}"
            );
        }
        let alone = Says {
            wanting: Some((1, 0)),
            ..shown(Standing::NeedsYou)
        };
        for columns in [80, 10] {
            assert_eq!(
                at(columns, &alone),
                "",
                "a cell that alone needs him is counted at {columns} columns"
            );
        }
        let stuck_alone = Says {
            wanting: Some((7, 1)),
            ..shown(Standing::Stuck)
        };
        assert_eq!(
            parted(&at(80, &stuck_alone)).1,
            "W 7",
            "a cell that alone is stuck is counted"
        );
    }

    #[test]
    fn a_node_that_stopped_answering_is_said_in_the_counts_place() {
        let says = Says {
            wanting: None,
            ..standing_on(Standing::Moving)
        };
        assert_eq!(
            parted(&at(80, &says)),
            ("NOR", "! the node isn't answering")
        );
    }

    #[test]
    fn a_note_takes_the_counts_place_and_how_far_back_is_still_said() {
        let note = ["q does nothing".to_owned(), ":q closes".to_owned()];
        let says = Says {
            back: 40,
            note: Some(&note),
            ..standing_on(Standing::Moving)
        };
        assert_eq!(
            parted(&at(100, &says)),
            ("NOR 40 lines back", "q does nothing \u{b7} :q closes")
        );
    }

    #[test]
    fn the_line_has_no_ground_of_its_own_whoever_has_the_keys() {
        let deepest = Color::Rgb {
            r: 0x09,
            g: 0x0f,
            b: 0x0d,
        };
        let sunken = Color::Rgb {
            r: 0x0c,
            g: 0x15,
            b: 0x12,
        };
        // A theme that has shades to give it, and gives it none.
        let theme = Theme::of(&[("deepest", deepest), ("sunken", sunken)], &[]);
        let grounds = |says: &Says| {
            let mut frame = Frame::new(40, 1);
            draw(&mut frame, 0, says, &theme);
            (0..40)
                .filter(|column| frame.get(*column, 0).style.ground == Color::Reset)
                .count()
        };
        let command = Says {
            mode: Mode::Command("q"),
            ..shown(Standing::Moving)
        };
        // A shade under it covered the terminal's own ground, and a
        // picture behind that, at rest and with the keys his alike.
        for says in [
            standing_on(Standing::Moving),
            shown(Standing::Moving),
            command,
            resting(Standing::NeedsYou),
        ] {
            assert_eq!(
                grounds(&says),
                40,
                "a square of the line has a ground while the keys go to {:?}",
                says.mode
            );
        }
    }

    #[test]
    fn the_line_s_words_start_on_the_row_s_first_square_and_end_on_its_last() {
        let says = resting(Standing::NeedsYou);
        let mut frame = Frame::new(60, 1);
        draw(&mut frame, 0, &says, &theme());
        let held = |column: u16| frame.get(column, 0).held.clone();
        assert_eq!(
            [held(0), held(59)],
            [Held::Char('I'), Held::Char('2')],
            "the words don't start and end where the cell's own line does: {:?}",
            frame.row_text(0)
        );
    }

    #[test]
    fn it_opens_with_the_mode_on_the_row_s_first_square_and_names_no_cell() {
        let (strong, accent) = (Color::White, Color::DarkCyan);
        let theme = Theme::of(&[("strong", strong), ("accent", accent)], &[]);
        let typed = Mode::Command("q");
        let lines = Mode::Selecting(Selects::Lines);
        // Each mode's three capitals open the line, in the accent, so
        // nothing beside them moves as the mode changes.
        for (mode, named) in [
            (Mode::Normal, "NOR"),
            (Mode::Cell, "INS"),
            (lines, "V-L"),
            (typed, "CMD"),
        ] {
            let says = Says {
                mode,
                ..shown(Standing::Quiet)
            };
            let mut frame = Frame::new(60, 1);
            draw(&mut frame, 0, &says, &theme);
            let row = frame.row_text(0);
            assert!(row.starts_with(named), "{row:?} doesn't open with {named}");
            let inks: Vec<_> = (0..3)
                .map(|column| frame.get(column, 0).style.ink)
                .collect();
            assert_eq!(inks, [accent; 3], "{named} isn't in the accent");
            // No word of the line is in the ink a buffer's name has.
            let named_in = (0..60).filter(|column| frame.get(*column, 0).style.ink == strong);
            assert_eq!(named_in.count(), 0, "{row:?} names something strong");
        }
        // How far back he reads stands a square after the mode, and
        // opens the line under the finder, where none is named.
        let back = Says {
            back: 12,
            ..standing_on(Standing::Quiet)
        };
        assert_eq!(parted(&at(60, &back)).0, "NOR 12 lines back");
        let under = Says {
            mode: Mode::Finder,
            ..back
        };
        assert!(
            at(60, &under).starts_with("12 lines back  "),
            "{:?}",
            at(60, &under)
        );
        // Nobody needing him, the mode is the whole of the line.
        let alone = Says {
            wanting: Some((0, 0)),
            ..standing_on(Standing::Quiet)
        };
        assert_eq!(at(60, &alone), "NOR");
    }

    /// A part of the cell's own line, as the cases here and the
    /// footer's write one.
    pub(super) fn part(words: &str, rank: u8) -> Part {
        toned(words, rank, Tone::Quiet)
    }

    /// A part that says how much it wants him.
    pub(super) fn toned(words: &str, rank: u8, tone: Tone) -> Part {
        Part {
            words: words.to_owned(),
            rank,
            tone,
        }
    }

    /// A row of `columns` whose left and right ends say these words.
    fn row(columns: usize, left: &str, right: &str) -> String {
        let between = columns - left.len() - right.len();
        format!("{left}{:between$}{right}", "")
    }

    #[test]
    fn the_cell_s_own_line_is_said_after_the_mode_and_before_the_portal_s_right() {
        let left = [part("~/src/core", 2), part("opus high", 1)];
        let right = [part("23%", 0), part("main", 3)];
        let says = Says {
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        let whole = row(139, "INS  ~/src/core  opus high", "23%  main  W 7  ! 2");
        assert_eq!(at(139, &says), whole);
        // The chord to Normal and how far back keep their square after
        // the mode, and that program's left follows two squares on.
        let chord = Says {
            leaves: Some("ctrl+]"),
            ..says
        };
        let line = at(139, &chord);
        assert!(
            line.starts_with("INS ctrl+] normal  ~/src/core  opus high  "),
            "{line:?}"
        );
        let back = Says {
            mode: Mode::Normal,
            back: 3,
            found: Some(Place { nth: 2, of: 17 }),
            newer: true,
            ..says
        };
        let whole = row(
            139,
            "NOR 3 lines back  ~/src/core  opus high",
            "23%  main  2 of 17  W 7  ! 2  newer ostiole: :restart",
        );
        assert_eq!(at(139, &back), whole);
        // Under the finder, where no mode is named, it opens the line.
        let under = Says {
            mode: Mode::Finder,
            ..says
        };
        let line = at(139, &under);
        assert!(line.starts_with("~/src/core  opus high  "), "{line:?}");
    }

    #[test]
    fn the_cell_s_own_line_is_muted_and_held_to_one_row() {
        let muted = Color::DarkGrey;
        let theme = Theme::of(&[("muted", muted), ("accent", Color::DarkCyan)], &[]);
        // A part of no words stands nowhere, and parts none from the next.
        let left = [part(" ", 0), part("a\nb\u{1b}[31mc", 0)];
        let right = [part("main", 0)];
        let says = Says {
            wanting: Some((0, 0)),
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        let mut frame = Frame::new(40, 2);
        draw(&mut frame, 0, &says, &theme);
        let line = frame.row_text(0);
        assert!(line.starts_with("INS  a"), "{line:?}");
        assert!(line.ends_with("  main"), "{line:?}");
        assert!(
            !line.contains('\u{1b}') && !line.contains('\n'),
            "a part's words reached the row as they came: {line:?}"
        );
        assert_eq!(frame.row_text(1), "", "a part's words went past its row");
        let inks: Vec<_> = [5, 36, 39]
            .map(|column| frame.get(column, 0).style.ink)
            .to_vec();
        assert_eq!(
            inks, [muted; 3],
            "a part isn't muted, as all but the mode is: {line:?}"
        );
    }

    #[test]
    fn a_part_that_wants_him_is_drawn_whole_in_the_ink_of_its_tone() {
        let (muted, warning, alert) = (Color::DarkGrey, Color::DarkYellow, Color::DarkRed);
        let inks = [("muted", muted), ("warning", warning), ("alert", alert)];
        let theme = Theme::of(&inks, &[]);
        let left = [part("core", 0), toned("rebase 2/3", 60, Tone::Warning)];
        let right = [toned("x 3", 100, Tone::Alert), part("main", 80)];
        let says = Says {
            wanting: Some((0, 0)),
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        let mut frame = Frame::new(40, 1);
        draw(&mut frame, 0, &says, &theme);
        let line = frame.row_text(0);
        assert_eq!(line, row(40, "INS  core  rebase 2/3", "x 3  main"));
        let ink = |column: u16| frame.get(column, 0).style.ink;
        // Each whole, its space and its count with its mark: a count
        // left muted beside a red mark reads as the next part's.
        assert_eq!([5, 8].map(ink), [muted; 2], "a part that says no tone");
        let rebase: Vec<_> = (11..21).map(ink).collect();
        assert_eq!(rebase, [warning; 10], "one that warns: {line:?}");
        let failed: Vec<_> = (31..34).map(ink).collect();
        assert_eq!(failed, [alert; 3], "one that wants him now: {line:?}");
        assert_eq!([36, 39].map(ink), [muted; 2], "the part after it");
    }

    #[test]
    fn a_tone_buys_no_place_and_a_part_gives_way_by_its_rank_alone() {
        let left = [part("core", 0)];
        let right = [toned("x 3", 9, Tone::Alert), part("main", 2)];
        let says = Says {
            wanting: Some((0, 0)),
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        // 3, 2, 4 at the left, two squares, and 3, 2, 4 at the right.
        assert_eq!(at(20, &says), row(20, "INS  core", "x 3  main"));
        // A square short, the part of the greatest rank goes, though
        // it is the one that wants him now and the others say nothing:
        // which part outlasts which is that program's to say by rank.
        assert_eq!(at(19, &says), row(19, "INS  core", "main"));
    }

    #[test]
    fn the_cell_s_own_line_gives_way_by_rank_before_anything_of_the_portal_s() {
        let left = [part("~/src/core", 2), part("opus high", 1)];
        let right = [part("23%", 0), part("main", 3)];
        let says = Says {
            leaves: Some("ctrl+]"),
            newer: true,
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        let (mode, counts) = ("INS ctrl+] normal", "W 7  ! 2");
        // As wide as all of it, all is said: 17, 2, 10, 2, 9 at the
        // left, two squares, and 3, 2, 4, 2, 8, 2, 23 at the right.
        let all = format!("23%  main  {counts}  newer ostiole: :restart");
        let lefts = format!("{mode}  ~/src/core  opus high");
        assert_eq!(at(86, &says), row(86, &lefts, &all));
        // A square short, that a newer portal is installed goes first.
        let unsaid = format!("23%  main  {counts}");
        assert_eq!(at(85, &says), row(85, &lefts, &unsaid));
        assert_eq!(at(61, &says), row(61, &lefts, &unsaid));
        // Then the part of the greatest rank, wherever it stands.
        let ranked = format!("23%  {counts}");
        assert_eq!(at(60, &says), row(60, &lefts, &ranked));
        assert_eq!(at(55, &says), row(55, &lefts, &ranked));
        // Then the next, and the next, and the last of them.
        let fewer = format!("{mode}  opus high");
        assert_eq!(at(54, &says), row(54, &fewer, &ranked));
        assert_eq!(at(43, &says), row(43, &fewer, &ranked));
        assert_eq!(at(42, &says), row(42, mode, &ranked));
        assert_eq!(at(32, &says), row(32, mode, &ranked));
        assert_eq!(at(31, &says), row(31, mode, counts));
        // Only with none of them left does the portal give up its own.
        assert_eq!(at(27, &says), row(27, mode, counts));
        assert_eq!(at(26, &says), row(26, "INS", counts));
    }

    #[test]
    fn of_two_parts_of_one_rank_the_one_laid_out_later_goes_first() {
        let left = [part("first", 1), part("second", 1)];
        let right = [part("third", 1)];
        let says = Says {
            wanting: Some((0, 0)),
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        // 3, 2, 5, 2, 6 at the left, two squares, and 5 at the right.
        assert_eq!(at(25, &says), row(25, "INS  first  second", "third"));
        assert_eq!(at(24, &says), "INS  first  second");
        assert_eq!(at(17, &says), "INS  first");
        assert_eq!(at(9, &says), "INS");
    }

    #[test]
    fn a_note_at_the_line_s_right_outlasts_the_cell_s_own_line() {
        let left = [part("~/src/core", 1)];
        let right = [part("main", 0)];
        let asked = ["where the new work begins".to_owned()];
        let says = Says {
            mode: Mode::Place(""),
            note: Some(&asked),
            wanting: Some((0, 0)),
            pi: Pi {
                left: &left,
                right: &right,
            },
            ..resting(Standing::Moving)
        };
        let wide = at(80, &says);
        assert!(wide.contains("~/src/core"), "{wide:?}");
        assert!(
            wide.ends_with("main  where the new work begins"),
            "{wide:?}"
        );
        let narrow = at(30, &says);
        assert!(narrow.ends_with("where the new work begins"), "{narrow:?}");
        assert!(
            !narrow.contains("main") && !narrow.contains("core"),
            "a part stood where the note had no room beside it: {narrow:?}"
        );
    }
}
