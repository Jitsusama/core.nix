//! A machine left out of one of Joel's stops on everything, and the
//! one journal line that tells of it. The carrier leaves a machine out
//! where its node answers that the act isn't for it (carry/every.rs):
//! the carrier runs nothing there in the act's place, since the
//! press's run is the press's own. Where the stop's press kept its
//! record here and it stands, the press is had to ask the machine by
//! its own road, which tells how that went in a line of its own
//! (src/pause/later.rs), and the line says so. Of any other, as a
//! stop pressed elsewhere or one whose press couldn't keep its
//! record, nothing here asks the machine the stop until such a
//! record is kept, as a look keeps one afresh for a stop said here
//! (src/pause/afresh.rs): the line says that, and is the only word
//! anywhere that the machine was passed over. It is a warning in the
//! two cases where
//! the answer or the note itself tells that agents' work may then run
//! on or stay stopped with nothing the carrier does to change that.
//! An answer with no words is told plainly, though it is what a room another
//! machine made gives as well as one of Joel's own: such a room is
//! its maker's to stop, by the stop that machine holds, and nothing
//! here tells the two apart. The line is held in memory from the
//! answer to the look's end, when the journal is told, and the note
//! is written without the machine before that: a restart in between
//! loses the line, and the machine, asked again where the stop
//! stands, is then told of plainly, with no word of a copy.

use super::Gift;
use super::look::BROKE;
use crate::pause::words::closed;
use crate::pause::{one_line, typed};

/// A machine left out of one of Joel's stops on everything, its node
/// having answered that the act isn't for it: asked for no copy of
/// the stop for an hour, and noted as holding nothing of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// The stop's file name here, without `.json`.
    pub name: String,
    /// The machine, by mycelium's name.
    pub machine: String,
    /// The realm it was asked in; none for mycelium's own default.
    pub realm: Option<String>,
    /// What was asked of it.
    pub gift: Gift,
    /// What its node said, where the answer came with words of whose
    /// it was.
    pub said: Option<String>,
    /// Whether it was noted as holding a copy it took from here,
    /// which may stand there still.
    pub held: bool,
    /// Whether the press's road asks it the stop: the stop's press
    /// kept its record here, and it stands with no pause undone
    /// (src/pause/later.rs). Of a resume or an end, never.
    pub road: bool,
}

impl LeftOut {
    /// The journal line for this, its node's words made plain as a
    /// line of a give makes its own, and each name said as a shell
    /// takes it ([`near`]), a step past a give's line, since this
    /// line alone tells a person to type one. It is told each time
    /// the machine is left out, which for a stop is once an hour at
    /// most. It is a warning where the machine's node said, of a
    /// stop, that it was told no folder to keep one in, since a
    /// machine that takes this one's word and keeps no stop runs its
    /// agents on, and where the machine is noted as holding a copy it
    /// took from here: nothing here resumes or ends that copy now, so
    /// the line names the drop a person ends it by, each word as a
    /// shell takes it, and where it is typed: a room's node drops a
    /// record only at the word of the machine that made it. Of a stop
    /// that stands the drop is named for after its resume, since the
    /// machine is asked the stop again in an hour and the drop would
    /// end a copy that stands rightly. Where a name isn't [`whole`],
    /// the words typed would name another machine or stop, so the
    /// drop is named without them, with the realm it was asked in
    /// where that is whole, since a drop typed without it is asked of
    /// mycelium's own. A machine's name or a stop's that isn't whole
    /// is marked ahead of where it is said, whether or not a copy is
    /// held, so the head of a line cut short still says it and
    /// nothing the name holds stands before its mark; the realm it
    /// was asked in stands after the machine in brackets, said as a
    /// name is ([`named_in`]), and one that isn't whole is marked
    /// there and where the drop names it. Any other
    /// is told plainly: one of Joel's own machines answers so each
    /// time it is asked. Of a stop the line says whether the press's
    /// own road asks the machine, or nothing here does. Of the road
    /// it says no more than holds: a machine the road has stopped is
    /// asked nothing more by it, and nothing of its node by the
    /// carrier, which gives to none the press's record names.
    pub(super) fn line(&self) -> String {
        let what = self.gift.said();
        let machine = named_in(near(&self.machine), self.realm.as_deref(), near);
        let name = near(&self.name);
        let said = self.said.as_deref().map_or_else(
            || "its node takes no word of this machine's".to_owned(),
            |said| one_line(said, BROKE),
        );
        let then = match self.gift {
            Gift::Stop if self.road => {
                "so no copy is given it from here: it is the press's own road that asks it \
                 the stop, while it is listed and until it holds it"
            }
            Gift::Stop => {
                "so no copy is given it from here, and nothing here asks it the stop, no \
                 press's record that stands being kept here to ask it by: once one is \
                 kept the press's own road asks it, and until then its node is asked \
                 again in an hour while the stop stands"
            }
            Gift::Resume | Gift::Removal => "so it is asked nothing more of it",
        };
        let left = format!("left {machine} out of {what} {name}: {said}, {then}");
        if !self.held {
            let warned = self.gift == Gift::Stop && self.said.is_some();
            return format!("{}{left}", if warned { "<4>" } else { "" });
        }
        let stands = if self.gift == Gift::Stop {
            "though it is noted as holding a copy it took from here, which may stand \
             there with nothing here to end it unless its node keeps the stop when asked \
             again; once the stop is resumed here a person ends such a copy by"
        } else {
            "though it is noted as holding a copy it took from here, which may stand \
             there with nothing here to end it; a person ends such a copy by"
        };
        let asked = self.realm.as_deref();
        let drop = dropped(stands, asked, &self.machine, &self.name);
        format!("<4>{left}, {drop}")
    }
}

/// `machine`, as a line says it, with the realm it was asked in in
/// brackets after it, as `said` says a name on that line, where it
/// was asked in one: the same machine in two realms reads as two,
/// and a name may be another machine's in each.
pub(super) fn named_in(
    machine: String,
    realm: Option<&str>,
    said: impl Fn(&str) -> String,
) -> String {
    match realm {
        Some(realm) => format!("{machine} (in {})", said(realm)),
        None => machine,
    }
}

/// After `stands`, the drop a person ends by hand the copy `machine`
/// holds of the stop kept here under `name`, asked in the realm
/// `asked`: each word as a shell takes it and where it is typed, or,
/// where a name isn't [`whole`], the drop without them
/// ([`LeftOut::line`] says why). It is the one place the drop is
/// worded: the line of a resume or an end a machine's node refused
/// names it by this too (`by_hand` in `node.rs`). That line marks
/// each name at its head as well (`carried_line` in `look.rs`), and
/// beside a drop named without its words says each again as
/// [`marked`] gives it, where the words to type are read.
pub(super) fn dropped(stands: &str, asked: Option<&str>, machine: &str, name: &str) -> String {
    let realm = asked.map_or_else(String::new, |realm| format!(" --realm {}", typed(realm)));
    let told = asked.is_none_or(whole);
    if told && whole(machine) && whole(name) {
        return format!(
            "{stands} mycelium{realm} stops drop -- {} {}, typed on the \
             machine that made it, whose word alone its node takes",
            typed(machine),
            typed(name)
        );
    }
    let within = match asked {
        None => String::new(),
        Some(_) if told => format!(", with{realm} ahead of stops"),
        Some(asked) => format!(
            ", with --realm ahead of stops and the realm it was asked in, said here as {}",
            near(asked)
        ),
    };
    format!(
        "{stands} mycelium stops drop, typed on the machine that made \
         it{within}, and after a -- with the machine's name and the stop's whole, \
         {UNMARKED}"
    )
}

/// The machine `machine` and the stop kept under `name`, each as a
/// line marks a name ([`near`]), for a line that names a drop
/// without its words, to stand beside it: nothing where both
/// are [`whole`], and the realm `asked` where one was, since the
/// drop then spells them out.
pub(super) fn marked(asked: Option<&str>, machine: &str, name: &str) -> Option<String> {
    if asked.is_none_or(whole) && whole(machine) && whole(name) {
        return None;
    }
    Some(format!(
        "the machine being {} and the stop {}",
        near(machine),
        near(name)
    ))
}

/// What ends a drop named without its words: where each is read.
/// It names neither mark, so it holds of a name under either.
const UNMARKED: &str = "neither taken from a name this line marks";

/// What marks a name the line shows other than as it is.
const NOT: &str = "(not to the letter)";

/// What marks a name the line shows as it is, and can't tell whether
/// a terminal draws, each shell reads or an eye takes as it is: one
/// holding a single quote, which only an eye misreads ([`whole`]),
/// is marked so too.
const PERHAPS: &str = "(perhaps not to the letter)";

/// What a name of ASCII can't hold and be typed from a line: a
/// backslash and a single quote ([`whole`]).
const UNTYPED: &str = "\\'";

/// Whether a line can tell `word` to the letter, as a word to type:
/// it holds something, only the letters, digits and marks of ASCII
/// that are drawn, but for a backslash and a single quote
/// ([`UNTYPED`]), with single blanks between,
/// and the line shows it [`unchanged`]. So one cut short, one
/// holding a character no terminal draws, two blanks together or a
/// blank at either end, which no eye counts in a journal, isn't
/// whole; nor is one holding
/// a letter from outside ASCII, which may be drawn as another's is,
/// or not at all, for all this can tell; nor one of nothing, which a
/// person types only knowing it is so; nor one holding a backslash,
/// which fish reads inside quotes as an escape, so that the quotes
/// a drop's words are typed in would name another there, or run
/// what follows; nor one holding a single quote, which each shell
/// reads rightly, closed and opened again, and an eye reads as the
/// name's end, so that what follows it would pass for words of the
/// line's own, a realm in its brackets among them. Such a name is
/// marked where the line says it, and loses the drop spelled out
/// for it.
fn whole(word: &str) -> bool {
    let drawn = |one: char| one == ' ' || (one.is_ascii_graphic() && !UNTYPED.contains(one));
    !word.is_empty() && word.chars().all(drawn) && unchanged(word)
}

/// Whether making `word` plain for a line and closing it change
/// nothing of it, so the line shows each character it holds.
fn unchanged(word: &str) -> bool {
    one_line(word, " ") == word && closed(word) == word
}

/// `word` as the line says a name: as a shell takes it where it is
/// [`whole`]. Any other is said cut where it is long, with a blank
/// where what isn't drawn stood and its blanks closed, always in
/// quotes ([`worded`]), so what it holds is typed as a word and
/// never as a command and one of nothing drawn stands as empty
/// quotes. Its mark stands ahead of it, so nothing the name holds,
/// a quote from outside ASCII and words like this line's own among
/// them, is read before the mark, and it reads as no other
/// machine's or stop's: one shown other than as it is isn't to the
/// letter, and one shown as it is may not be drawn or read so.
pub(super) fn near(word: &str) -> String {
    if whole(word) {
        return typed(word);
    }
    let shown = closed(&one_line(word, " "));
    let mark = if shown == word { PERHAPS } else { NOT };
    format!("{mark} {}", worded(&shown))
}

/// `shown` as one word in single quotes for sh, bash, zsh, dash and
/// fish alike: each quote and each backslash of its own stands
/// outside the quotes, where all of them read `\'` as a quote and
/// `\\` as one backslash. Inside them fish alone reads a backslash
/// as an escape, so a name holding `\'` would end the quotes there
/// and run what follows. An empty run of quotes stands where a
/// backslash opens or ends it or two stand together, and reads as
/// nothing.
fn worded(shown: &str) -> String {
    let parts: Vec<String> = shown
        .split('\\')
        .map(|part| part.replace('\'', r"'\''"))
        .collect();
    format!("'{}'", parts.join(r"'\\'"))
}

#[cfg(test)]
mod tests;
