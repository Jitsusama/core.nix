//! A machine left out of one of Joel's stops on everything, and the
//! one journal line that tells of it. The carrier leaves a machine out
//! where its node answers that the act isn't for it (carry/every.rs):
//! the carrier runs nothing there in the act's place, since the
//! press's run is the press's own. Where the stop's press kept its
//! record here and it stands, the press is had to ask the machine by
//! its own road, which tells how that went in a line of its own
//! (src/pause/later.rs), and the line says so. Of any other, as a
//! stop pressed elsewhere or one whose press couldn't keep its
//! record, nothing here asks the machine the stop: the line says
//! that, and is the only word anywhere that the machine was passed
//! over. It is a warning in the two cases where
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
    /// nothing the name holds stands before its mark; a realm that
    /// isn't whole is marked so where the drop names it. Any other
    /// is told plainly: one of Joel's own machines answers so each
    /// time it is asked. Of a stop the line says whether the press's
    /// own road asks the machine, or nothing here does. Of the road
    /// it says no more than holds: a machine the road has stopped is
    /// asked nothing more by it, and nothing of its node by the
    /// carrier, which gives to none the press's record names.
    pub(super) fn line(&self) -> String {
        let what = self.gift.said();
        let machine = near(&self.machine);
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
                 press's record that stands being kept here to ask it by: its node is \
                 asked again in an hour while the stop stands"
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

/// After `stands`, the drop a person ends by hand the copy `machine`
/// holds of the stop kept here under `name`, asked in the realm
/// `asked`: each word as a shell takes it and where it is typed, or,
/// where a name isn't [`whole`], the drop without them
/// ([`LeftOut::line`] says why). It is the one place the drop is
/// worded: the line of a resume or an end a machine's node refused
/// names it by this too (`by_hand` in `node.rs`), and that line says
/// each name unmarked, so beside a drop named without its words it
/// says each as [`marked`] gives it.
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
/// line marks a name ([`near`]), for a line that says them unmarked
/// elsewhere and names a drop without its words: nothing where both
/// are [`whole`], since the drop then spells them out.
pub(super) fn marked(machine: &str, name: &str) -> Option<String> {
    if whole(machine) && whole(name) {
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
/// a terminal draws, or each shell reads, as it is.
const PERHAPS: &str = "(perhaps not to the letter)";

/// Whether a line can tell `word` to the letter, as a word to type:
/// it holds something, only the letters, digits and marks of ASCII
/// that are drawn, but for a backslash, with single blanks between,
/// and the line shows it [`unchanged`]. So one cut short, one
/// holding a character no terminal draws, two blanks together or a
/// blank at either end, which no eye counts in a journal, isn't
/// whole; nor is one holding
/// a letter from outside ASCII, which may be drawn as another's is,
/// or not at all, for all this can tell; nor one of nothing, which a
/// person types only knowing it is so; nor one holding a backslash,
/// which fish reads inside quotes as an escape, so that the quotes
/// a drop's words are typed in would name another there, or run
/// what follows. Such a name is marked where the line says it, and
/// loses the drop spelled out for it.
fn whole(word: &str) -> bool {
    let drawn = |one: char| one == ' ' || (one.is_ascii_graphic() && one != '\\');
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
fn near(word: &str) -> String {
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
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    use super::*;
    use crate::pause::SAID_MOST;

    const ASKED_AGAIN: &str = "so no copy is given it from here, and nothing here asks it the \
                               stop, no press's record that stands being kept here to ask it \
                               by: its node is asked again in an hour while the stop stands";
    const NO_FOLDER: &str = "its node, asked first, said mycelium: no-folder";

    fn left(machine: &str, gift: Gift, said: Option<&str>) -> LeftOut {
        LeftOut {
            name: "stop-all-1".to_owned(),
            machine: machine.to_owned(),
            realm: None,
            gift,
            said: said.map(str::to_owned),
            held: false,
            road: false,
        }
    }

    #[test]
    fn a_machine_left_out_of_a_stop_is_told_plainly_unless_its_node_keeps_no_stops() {
        assert_eq!(
            left("mac", Gift::Stop, None).line(),
            format!(
                "left mac out of the stop stop-all-1: its node takes no word of this \
                 machine's, {ASKED_AGAIN}"
            ),
            "a machine that takes no word of this one's, as each of Joel's own answers, \
             is told plainly, with that nothing here asks it the stop where no press's \
             record stands here"
        );
        let asked = LeftOut {
            road: true,
            ..left("mac", Gift::Stop, None)
        };
        assert_eq!(
            asked.line(),
            "left mac out of the stop stop-all-1: its node takes no word of this \
             machine's, so no copy is given it from here: it is the press's own road that \
             asks it the stop, while it is listed and until it holds it",
            "and with that the press's own road asks it where its record stands here"
        );
        assert_eq!(
            left("bare", Gift::Stop, Some(NO_FOLDER)).line(),
            format!("<4>left bare out of the stop stop-all-1: {NO_FOLDER}, {ASKED_AGAIN}"),
            "one that takes this machine's word and keeps no stop runs its agents on, \
             so it is a warning, with its node's words"
        );
    }

    #[test]
    fn names_a_line_says_unmarked_are_said_marked_beside_a_drop_named_without_its_words() {
        assert_eq!(
            (
                marked("room", "stop-all-1"),
                marked("room one", "it's all"),
                marked("r\u{e9}sum\u{e9}", "stop-all-1"),
                marked("room", "two  blanks"),
            ),
            (
                None,
                None,
                Some(
                    "the machine being (perhaps not to the letter) 'r\u{e9}sum\u{e9}' and \
                     the stop stop-all-1"
                        .to_owned()
                ),
                Some(
                    "the machine being room and the stop (not to the letter) 'two blanks'"
                        .to_owned()
                ),
            ),
            "where both names are whole the drop spells them out, so nothing more is \
             said; where either isn't, each is said as a line marks a name"
        );
    }

    #[test]
    fn a_machine_left_out_of_a_resume_or_an_end_is_told_plainly_unless_it_held_a_copy() {
        for (gift, what) in [
            (Gift::Resume, "the resume of"),
            (Gift::Removal, "the end of"),
        ] {
            assert_eq!(
                left("bare", gift, Some("its node\nsaid no")).line(),
                format!(
                    "left bare out of {what} stop-all-1: its node; said no, so it is asked \
                     nothing more of it"
                ),
                "with no copy noted there nothing is left standing, so it is told \
                 plainly, its node's words on the one line"
            );
        }
    }

    #[test]
    fn a_machine_left_out_while_noted_as_holding_a_copy_is_warned_of_with_its_drop() {
        let held = LeftOut {
            held: true,
            ..left("room", Gift::Resume, None)
        };
        assert_eq!(
            held.line(),
            "<4>left room out of the resume of stop-all-1: its node takes no word of this \
             machine's, so it is asked nothing more of it, though it is noted as holding a \
             copy it took from here, which may stand there with nothing here to end it; a \
             person ends such a copy by mycelium stops drop -- room stop-all-1, typed on \
             the machine that made it, whose word alone its node takes",
            "a copy that may stand with nothing here to end it is a warning that names \
             the drop and where it is typed, in mycelium's own realm where none was asked"
        );
        let standing = LeftOut {
            held: true,
            ..left("room", Gift::Stop, None)
        };
        assert_eq!(
            standing.line(),
            format!(
                "<4>left room out of the stop stop-all-1: its node takes no word of this \
                 machine's, {ASKED_AGAIN}, though it is noted as holding a copy it took \
                 from here, which may stand there with nothing here to end it unless its \
                 node keeps the stop when asked again; once the stop is resumed here a \
                 person ends such a copy by mycelium stops drop -- room stop-all-1, typed \
                 on the machine that made it, whose word alone its node takes"
            ),
            "of a stop that stands the drop is named for after its resume, the machine \
             being asked the stop again meanwhile"
        );
        let both = LeftOut {
            held: true,
            road: true,
            ..left("room", Gift::Stop, None)
        };
        assert_eq!(
            both.line(),
            "<4>left room out of the stop stop-all-1: its node takes no word of this \
             machine's, so no copy is given it from here: it is the press's own road that \
             asks it the stop, while it is listed and until it holds it, though it is \
             noted as holding a copy it took from here, which may stand there with \
             nothing here to end it unless its node keeps the stop when asked again; once \
             the stop is resumed here a person ends such a copy by mycelium stops drop -- \
             room stop-all-1, typed on the machine that made it, whose word alone its \
             node takes",
            "and where the press's road asks it, that is said ahead of the copy and its \
             drop"
        );
        let odd = LeftOut {
            name: "it's all".to_owned(),
            realm: Some("my realm".to_owned()),
            held: true,
            ..left("a room", Gift::Removal, None)
        };
        assert_eq!(
            odd.line(),
            "<4>left 'a room' out of the end of 'it'\\''s all': its node takes no word of \
             this machine's, so it is asked nothing more of it, though it is noted as \
             holding a copy it took from here, which may stand there with nothing here \
             to end it; a person ends such a copy by mycelium --realm 'my realm' stops \
             drop -- 'a room' 'it'\\''s all', typed on the machine that made it, whose \
             word alone its node takes",
            "the realm asked in is named, and each word is as a shell takes it, where \
             the line opens as in its drop"
        );
        assert_eq!(
            drop_of("room", "stop-all-1", Some("work")),
            "a person ends such a copy by mycelium --realm work stops drop -- room \
             stop-all-1, typed on the machine that made it, whose word alone its node takes",
            "a realm of one plain word, as a plan names one, is typed as it is"
        );
        // The one shape past the most a line keeps that its cut gives
        // back as it is: told to the letter, so whole.
        let fits = format!("{} ... {}", "a".repeat(SAID_MOST - 100), "b".repeat(100));
        assert_eq!(
            (
                opening_of(&fits, "stop-all-1"),
                drop_of(&fits, "stop-all-1", None)
            ),
            (
                format!("<4>left '{fits}' out of the resume of stop-all-1"),
                format!(
                    "a person ends such a copy by mycelium stops drop -- '{fits}' stop-all-1, \
                     typed on the machine that made it, whose word alone its node takes"
                )
            ),
            "a long name the line shows whole is said with no mark and its drop spelled out"
        );
    }

    /// The line for the machine, the stop and the realm given, held
    /// and left out of a resume, from where it names the drop.
    fn drop_of(machine: &str, name: &str, realm: Option<&str>) -> String {
        let odd = LeftOut {
            name: name.to_owned(),
            realm: realm.map(str::to_owned),
            held: true,
            ..left(machine, Gift::Resume, None)
        };
        let line = odd.line();
        assert!(
            line.starts_with("<4>left "),
            "the line is a warning that opens with who was left out: {line}"
        );
        let from = line.find("a person ends such a copy by ");
        line[from.expect("the line names the drop")..].to_owned()
    }

    const BARE: &str = "a person ends such a copy by mycelium stops drop, typed on the \
                        machine that made it, and after a -- with the machine's name and \
                        the stop's whole, neither taken from a name this line marks";

    /// The line for a machine and a stop so named, held and left out
    /// of a resume, up to what its node is said to have answered.
    fn opening_of(machine: &str, name: &str) -> String {
        let odd = LeftOut {
            name: name.to_owned(),
            held: true,
            ..left(machine, Gift::Resume, None)
        };
        let line = odd.line();
        let upto = line.find(": its node ").expect("the line says its node");
        line[..upto].to_owned()
    }

    #[test]
    fn a_name_that_isnt_whole_is_marked_where_it_is_said_and_its_drop_named_without_it() {
        let long = "r".repeat(SAID_MOST + 1);
        let not = |shown: &str| format!("(not to the letter) '{shown}'");
        let perhaps = |shown: &str| format!("(perhaps not to the letter) '{shown}'");
        let cut = not(&one_line(&long, " "));
        // Two blanks where a long name is cut: what closing them
        // leaves is cut, and closed again where the cut's own blank
        // meets one. The last is that name as the line shows it,
        // which is a name of its own, shown as it is.
        let (head, tail) = ("a".repeat(SAID_MOST - 101), "b".repeat(100));
        let (spread, met) = (format!("{head}  ... {tail}"), format!("{head} ... {tail}"));
        let stop = "stop-all-1";
        for (machine, name, shown, of) in [
            // A hidden mark at an end, where what is left reads as
            // another machine's name, a name cut short and a break.
            ("room\u{200b}", stop, not("room"), stop.to_owned()),
            ("\u{feff}room", stop, not("room"), stop.to_owned()),
            (long.as_str(), stop, cut, stop.to_owned()),
            (spread.as_str(), stop, not(&met), stop.to_owned()),
            (met.as_str(), stop, perhaps(&met), stop.to_owned()),
            ("room", "stop\nall", "room".to_owned(), not("stop all")),
            // What no terminal draws: a soft hyphen, a selector, a
            // filler the kit keeps from a terminal and one it lets by.
            ("ro\u{ad}om", stop, not("ro om"), stop.to_owned()),
            ("room", "room\u{fe0f}", "room".to_owned(), not("room")),
            ("room\u{3164}", stop, not("room"), stop.to_owned()),
            ("room\u{1160}", stop, not("room"), stop.to_owned()),
            (
                "room",
                "stop-all-1\u{ad}x",
                "room".to_owned(),
                not("stop-all-1 x"),
            ),
            // Blanks no eye counts: one that is no space, two
            // together and one at an end. The last two and the three
            // long names above alone are of ASCII, so they alone show
            // that a name the line changes isn't whole.
            ("a\u{a0}room", stop, not("a room"), stop.to_owned()),
            ("a  room", stop, not("a room"), stop.to_owned()),
            ("room ", stop, not("room"), stop.to_owned()),
            // What a shell would run stands in quotes, a quote of
            // its own closed outside them, and a backslash too, which
            // fish reads inside them as an escape.
            ("x\u{200b}$(cmd)", stop, not("x $(cmd)"), stop.to_owned()),
            (
                "x'\u{200b}$(cmd)",
                stop,
                not(r"x'\'' $(cmd)"),
                stop.to_owned(),
            ),
            (
                r"a\';id;\'",
                stop,
                perhaps(r"a'\\''\'';id;'\\''\''"),
                stop.to_owned(),
            ),
            (
                "room",
                r"stop\all",
                "room".to_owned(),
                perhaps(r"stop'\\'all"),
            ),
            // A backslash at either end and two together: each
            // stands outside quotes, with none dropped.
            (r"room\", stop, perhaps(r"room'\\'"), stop.to_owned()),
            (r"\room", stop, perhaps(r"'\\'room"), stop.to_owned()),
            ("room", r"a\\b", "room".to_owned(), perhaps(r"a'\\''\\'b")),
            // Nothing drawn, and nothing at all.
            ("\u{200b}", "\u{ad}\u{fe0f}", not(""), not("")),
            ("", stop, perhaps(""), stop.to_owned()),
            // A letter from outside ASCII the line shows as it is,
            // which may be drawn as another's: one with an accent
            // and one of another script that draws as an `o`.
            ("b\u{fc}ro", stop, perhaps("b\u{fc}ro"), stop.to_owned()),
            ("r\u{43e}om", stop, perhaps("r\u{43e}om"), stop.to_owned()),
            // A quote from outside ASCII with words like the line's
            // own after it: the mark is read before any of them.
            (
                "room\u{2019} out of the resume of stop-all-1",
                stop,
                perhaps("room\u{2019} out of the resume of stop-all-1"),
                stop.to_owned(),
            ),
            // A notehead that is blank by design is in no list of
            // what isn't drawn, so it is shown as it is. What is no
            // character would hide the line from who reads the
            // journal, so it breaks the name as a control does.
            (
                "room\u{1d159}",
                stop,
                perhaps("room\u{1d159}"),
                stop.to_owned(),
            ),
            ("room\u{ffff}", stop, not("room"), stop.to_owned()),
            ("ro\u{fdd0}om", stop, not("ro om"), stop.to_owned()),
        ] {
            assert_eq!(
                opening_of(machine, name),
                format!("<4>left {shown} out of the resume of {of}"),
                "a name the line can't tell as it is stands closed, cut and in quotes, \
                 its mark ahead of it, so it reads as no other's even at the head of a \
                 line cut short, for {machine:?} {name:?}"
            );
            assert_eq!(
                drop_of(machine, name, None),
                BARE,
                "such a name would be typed as another's, so the drop is given without \
                 it, for {machine:?} {name:?}"
            );
        }
    }

    #[test]
    fn a_whole_name_a_shell_would_split_is_quoted_unmarked_with_no_copy_held() {
        assert_eq!(
            left("a room", Gift::Stop, None).line(),
            format!(
                "left 'a room' out of the stop stop-all-1: its node takes no word of this \
                 machine's, {ASKED_AGAIN}"
            ),
            "a whole name a shell would split is said in quotes with no copy held too, \
             and with no mark, being to the letter"
        );
    }

    #[test]
    fn a_name_that_isnt_whole_is_marked_with_no_copy_held_and_of_a_stop_that_stands() {
        assert_eq!(
            left("ro\u{ad}om", Gift::Stop, None).line(),
            format!(
                "left (not to the letter) 'ro om' out of the stop stop-all-1: its node \
                 takes no word of this machine's, {ASKED_AGAIN}"
            ),
            "where no copy is held and no drop is named, the line still marks a name it \
             shows other than as it is"
        );
        let warned = LeftOut {
            name: "stop\u{200b}".to_owned(),
            ..left("room", Gift::Stop, Some(NO_FOLDER))
        };
        assert_eq!(
            warned.line(),
            format!(
                "<4>left room out of the stop (not to the letter) 'stop': {NO_FOLDER}, \
                 {ASKED_AGAIN}"
            ),
            "the stop's name is marked as the machine's is, and the line is a warning \
             as it was"
        );
        let standing = LeftOut {
            held: true,
            ..left("room\u{200b}", Gift::Stop, None)
        };
        assert_eq!(
            standing.line(),
            format!(
                "<4>left (not to the letter) 'room' out of the stop stop-all-1: its node \
                 takes no word of this machine's, {ASKED_AGAIN}, though it is noted as \
                 holding a copy it took from here, which may stand there with nothing \
                 here to end it unless its node keeps the stop when asked again; once the \
                 stop is resumed here a person ends such a copy by mycelium stops drop, \
                 typed on the machine that made it, and after a -- with the machine's \
                 name and the stop's whole, neither taken from a name this line marks"
            ),
            "of a stop that stands the drop named without its words is for after the \
             resume too"
        );
    }

    #[test]
    fn a_drop_named_without_its_words_says_the_realm_where_that_reads_as_it_is() {
        const AFTER: &str = ", and after a -- with the machine's name and the stop's whole, \
                             neither taken from a name this line marks";
        let by = "a person ends such a copy by mycelium stops drop, typed on the machine \
                  that made it, with --realm";
        let said = " ahead of stops and the realm it was asked in, said here as";
        for (machine, realm, within) in [
            (
                "room",
                "work\u{200b}",
                format!("{said} (not to the letter) 'work'"),
            ),
            (
                "room",
                "wo\u{ad}rk",
                format!("{said} (not to the letter) 'wo rk'"),
            ),
            (
                "room",
                "my  realm",
                format!("{said} (not to the letter) 'my realm'"),
            ),
            (
                "room",
                "a\u{200b}, typed with -- $(x)",
                format!("{said} (not to the letter) 'a , typed with -- $(x)'"),
            ),
            // A quote of the realm's own can't end the quotes it
            // is said in.
            (
                "room",
                "a' $(x) '\u{200b}",
                format!(r"{said} (not to the letter) 'a'\'' $(x) '\'''"),
            ),
            ("room", "\u{ad}", format!("{said} (not to the letter) ''")),
            ("room", "", format!("{said} (perhaps not to the letter) ''")),
            (
                "room",
                "b\u{fc}ro",
                format!("{said} (perhaps not to the letter) 'b\u{fc}ro'"),
            ),
            (
                "room\u{200b}",
                "my realm",
                " 'my realm' ahead of stops".to_owned(),
            ),
            // A realm of one plain word, as a plan names one.
            ("room\u{200b}", "work", " work ahead of stops".to_owned()),
            (
                "room\u{200b}",
                "work\u{200b}",
                format!("{said} (not to the letter) 'work'"),
            ),
        ] {
            assert_eq!(
                drop_of(machine, "stop-all-1", Some(realm)),
                format!("{by}{within}{AFTER}"),
                "a drop typed without its realm is asked of mycelium's own, so the bare \
                 drop names the realm as a shell takes it where that reads as it is, and \
                 where it doesn't says it in quotes that end it, marked as a name is, \
                 for {machine:?} {realm:?}"
            );
        }
    }

    /// `quoted` as sh, bash, zsh, dash and fish each read it, where
    /// it holds only what all of them read alike: what stands in
    /// single quotes, as it is, and outside them a backslash ahead
    /// of a quote or of a backslash, as that one character. Nothing
    /// where it holds anything else: a backslash inside quotes,
    /// which fish reads as an escape, quotes left open, or a bare
    /// character, which a shell may read as more than itself.
    fn read_alike(quoted: &str) -> Option<String> {
        let mut word = String::new();
        let mut rest = quoted.chars();
        while let Some(one) = rest.next() {
            match one {
                '\'' => loop {
                    match rest.next()? {
                        '\'' => break,
                        '\\' => return None,
                        inside => word.push(inside),
                    }
                },
                '\\' => match rest.next()? {
                    escaped @ ('\'' | '\\') => word.push(escaped),
                    _ => return None,
                },
                _ => return None,
            }
        }
        Some(word)
    }

    /// The shells a name in quotes is read back by: the build's own
    /// sh, and each other the package names for the script's cases
    /// (`PINEAPPLE_SCRIPT_SHELLS`, dash and busybox's sh there).
    fn shells() -> Vec<PathBuf> {
        let named = std::env::var("PINEAPPLE_SCRIPT_SHELLS").unwrap_or_default();
        let others = named.split(':').filter(|shell| !shell.is_empty());
        std::iter::once("sh")
            .chain(others)
            .map(PathBuf::from)
            .collect()
    }

    #[test]
    fn a_name_in_quotes_is_read_back_as_itself_and_runs_nothing() {
        for shown in [
            "",
            "room",
            "a room",
            "it's",
            "''",
            r"a\';id;\'",
            r"room\",
            r"\room",
            r"a\\b",
            r"\",
            r"'\",
            r"\'",
            "x $(echo ran)",
            "a' $(echo ran) '",
            "`echo ran`",
            "$HOME;echo ran",
            "a\"b",
            "-n",
            "%s*?[a]~",
            "b\u{fc}ro",
        ] {
            let quoted = worded(shown);
            assert_eq!(
                read_alike(&quoted).as_deref(),
                Some(shown),
                "a name in quotes holds only what sh, bash, zsh, dash and fish read alike, \
                 no backslash inside its quotes and none outside them but ahead of a \
                 quote or a backslash, and reads back as the name: {quoted}"
            );
            for shell in shells() {
                let read = Command::new(&shell)
                    .arg("-c")
                    .arg(format!("printf %s {quoted}"))
                    .output()
                    .expect("the shell runs");
                assert_eq!(
                    (
                        String::from_utf8_lossy(&read.stdout).as_ref(),
                        read.status.code()
                    ),
                    (shown, Some(0)),
                    "{} reads {quoted} back as the one word it was made from, and runs \
                     nothing of it",
                    shell.display()
                );
            }
        }
    }
}
