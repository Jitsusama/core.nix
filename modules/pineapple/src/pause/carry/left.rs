//! A machine left out of one of Joel's stops on everything, and the
//! one journal line that tells of it. The carrier leaves a machine out
//! where its node answers that the act isn't for it (carry/every.rs):
//! nothing is run there in the act's place, since the press's run is
//! the press's own, so the line is the only word anywhere that the
//! machine was passed over. It is a warning in the two cases where
//! the answer or the note itself tells that agents' work may then run
//! on or stay stopped with nothing here to change that. An answer
//! with no words is told plainly, though it is what a room another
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
use crate::pause::{one_line, quoted, typed};

/// A machine left out of one of Joel's stops on everything, its node
/// having answered that the act isn't for it: asked nothing more of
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
    /// mycelium's own. A name or a realm that isn't whole is marked
    /// where it is said, whether or not a copy is held, so the head
    /// of a line cut short still says it. Any other is told plainly:
    /// one of Joel's own machines answers so each time it is asked.
    pub(super) fn line(&self) -> String {
        let what = self.gift.said();
        let machine = near(&self.machine);
        let name = near(&self.name);
        let said = self.said.as_deref().map_or_else(
            || "its node takes no word of this machine's".to_owned(),
            |said| one_line(said, BROKE),
        );
        let then = match self.gift {
            Gift::Stop => {
                "so no copy is given it from here, and it is asked again in an hour while \
                 the stop stands"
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
        let realm = asked.map_or_else(String::new, |realm| format!(" --realm {}", typed(realm)));
        let told = asked.is_none_or(whole);
        if told && whole(&self.machine) && whole(&self.name) {
            return format!(
                "<4>{left}, {stands} mycelium{realm} stops drop -- {} {}, typed on the \
                 machine that made it, whose word alone its node takes",
                typed(&self.machine),
                typed(&self.name)
            );
        }
        let within = match asked {
            None => String::new(),
            Some(_) if told => format!(" with{realm} ahead of stops"),
            Some(asked) => format!(
                " with --realm ahead of stops and the realm it was asked in, said here as {}",
                near(asked)
            ),
        };
        format!(
            "<4>{left}, {stands} mycelium stops drop, typed on the machine that made \
             it{within}, and after a -- with the machine's name and the stop's whole, \
             {UNMARKED}"
        )
    }
}

/// What ends a drop named without its words: where each is read.
const UNMARKED: &str = "neither taken from a name this line marks as not to the letter";

/// What marks a name the line shows other than as it is.
const NOT: &str = "(not to the letter)";

/// What marks a name the line shows as it is, and can't tell whether
/// a terminal draws as it is.
const PERHAPS: &str = "(perhaps not to the letter)";

/// Whether a line can tell `word` to the letter, as a word to type:
/// it holds something, only the letters, digits and marks of ASCII
/// that are drawn, with single blanks between, and the line shows it
/// [`unchanged`]. So one cut short, one holding a character no
/// terminal draws, two blanks together or a blank at either end,
/// which no eye counts in a journal, isn't whole; nor is one holding
/// a letter from outside ASCII, which may be drawn as another's is,
/// or not at all, for all this can tell; nor one of nothing, which a
/// person types only knowing it is so. Such a name is marked where
/// the line says it, and loses the drop spelled out for it.
fn whole(word: &str) -> bool {
    !word.is_empty()
        && word.chars().all(|one| one.is_ascii_graphic() || one == ' ')
        && unchanged(word)
}

/// Whether making `word` plain for a line and closing it change
/// nothing of it, so the line shows each character it holds.
fn unchanged(word: &str) -> bool {
    one_line(word, " ") == word && closed(word) == word
}

/// `word` as the line says a name: as a shell takes it where it is
/// [`whole`]. Any other is said with a blank where what isn't drawn
/// stood, cut where it is long, always in a shell's quotes, so what
/// it holds is typed as a word and never as a command and one of
/// nothing drawn stands as empty quotes, and marked there as not to
/// the letter, so it reads as no other machine's or stop's: one the
/// line changed isn't to the letter, and one it shows as it is may
/// not be drawn so.
fn near(word: &str) -> String {
    if whole(word) {
        return typed(word);
    }
    let shown = quoted(&one_line(&closed(word), " "));
    let mark = if unchanged(word) { PERHAPS } else { NOT };
    format!("{shown} {mark}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pause::SAID_MOST;

    const ASKED_AGAIN: &str = "so no copy is given it from here, and it is asked again in an \
                               hour while the stop stands";
    const NO_FOLDER: &str = "its node, asked first, said mycelium: no-folder";
    fn left(machine: &str, gift: Gift, said: Option<&str>) -> LeftOut {
        LeftOut {
            name: "stop-all-1".to_owned(),
            machine: machine.to_owned(),
            realm: None,
            gift,
            said: said.map(str::to_owned),
            held: false,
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
             is told plainly"
        );
        assert_eq!(
            left("bare", Gift::Stop, Some(NO_FOLDER)).line(),
            format!("<4>left bare out of the stop stop-all-1: {NO_FOLDER}, {ASKED_AGAIN}"),
            "one that takes this machine's word and keeps no stop runs its agents on, \
             so it is a warning, with its node's words"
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
            left("a room", Gift::Stop, None).line(),
            format!(
                "left 'a room' out of the stop stop-all-1: its node takes no word of this \
                 machine's, {ASKED_AGAIN}"
            ),
            "a whole name a shell would split is said in quotes with no copy held too, \
             and with no mark, being to the letter"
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
                        the stop's whole, neither taken from a name this line marks as not \
                        to the letter";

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
        let cut = one_line(&long, " ");
        let cut = format!("'{cut}' (not to the letter)");
        let not = |shown: &str| format!("'{shown}' (not to the letter)");
        let perhaps = |shown: &str| format!("'{shown}' (perhaps not to the letter)");
        let stop = "stop-all-1";
        for (machine, name, shown, of) in [
            // A hidden mark at an end, where what is left reads as
            // another machine's name, a name cut short and a break.
            ("room\u{200b}", stop, not("room"), stop.to_owned()),
            ("\u{feff}room", stop, not("room"), stop.to_owned()),
            (long.as_str(), stop, cut, stop.to_owned()),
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
            // together and one at an end. The last two and the long
            // name alone are of ASCII, so they alone show that a name
            // the line changes isn't whole.
            ("a\u{a0}room", stop, not("a room"), stop.to_owned()),
            ("a  room", stop, not("a room"), stop.to_owned()),
            ("room ", stop, not("room"), stop.to_owned()),
            // What a shell would run stands in quotes.
            ("x\u{200b}$(cmd)", stop, not("x $(cmd)"), stop.to_owned()),
            // Nothing drawn, and nothing at all.
            ("\u{200b}", "\u{ad}\u{fe0f}", not(""), not("")),
            ("", stop, perhaps(""), stop.to_owned()),
            // A letter from outside ASCII the line shows as it is,
            // which may be drawn as another's: one with an accent
            // and one of another script that draws as an `o`.
            ("b\u{fc}ro", stop, perhaps("b\u{fc}ro"), stop.to_owned()),
            ("r\u{43e}om", stop, perhaps("r\u{43e}om"), stop.to_owned()),
        ] {
            assert_eq!(
                opening_of(machine, name),
                format!("<4>left {shown} out of the resume of {of}"),
                "a name the line can't tell as it is stands closed, cut and in quotes, \
                 marked where it is said, so it reads as no other's even at the head of \
                 a line cut short, for {machine:?} {name:?}"
            );
            assert_eq!(
                drop_of(machine, name, None),
                BARE,
                "such a name would be typed as another's, so the drop is given without \
                 it, for {machine:?} {name:?}"
            );
        }
        // A notehead that is blank by design and one that is no
        // character: marked one way or the other, and never whole.
        for machine in ["room\u{1d159}", "room\u{ffff}"] {
            let opening = opening_of(machine, stop);
            assert!(
                opening.ends_with("to the letter) out of the resume of stop-all-1"),
                "a letter from outside ASCII is marked however it is shown: {opening}"
            );
            assert_eq!(drop_of(machine, stop, None), BARE, "and its drop is bare");
        }
    }

    #[test]
    fn a_name_that_isnt_whole_is_marked_with_no_copy_held_and_of_a_stop_that_stands() {
        assert_eq!(
            left("ro\u{ad}om", Gift::Stop, None).line(),
            format!(
                "left 'ro om' (not to the letter) out of the stop stop-all-1: its node \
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
                "<4>left room out of the stop 'stop' (not to the letter): {NO_FOLDER}, \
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
                "<4>left 'room' (not to the letter) out of the stop stop-all-1: its node \
                 takes no word of this machine's, {ASKED_AGAIN}, though it is noted as \
                 holding a copy it took from here, which may stand there with nothing \
                 here to end it unless its node keeps the stop when asked again; once the \
                 stop is resumed here a person ends such a copy by mycelium stops drop, \
                 typed on the machine that made it, and after a -- with the machine's \
                 name and the stop's whole, neither taken from a name this line marks as \
                 not to the letter"
            ),
            "of a stop that stands the drop named without its words is for after the \
             resume too"
        );
    }

    #[test]
    fn a_drop_named_without_its_words_says_the_realm_where_that_reads_as_it_is() {
        const AFTER: &str = ", and after a -- with the machine's name and the stop's whole, \
                             neither taken from a name this line marks as not to the letter";
        let by = "a person ends such a copy by mycelium stops drop, typed on the machine \
                  that made it with --realm";
        let said = " ahead of stops and the realm it was asked in, said here as";
        for (machine, realm, within) in [
            (
                "room",
                "work\u{200b}",
                format!("{said} 'work' (not to the letter)"),
            ),
            (
                "room",
                "wo\u{ad}rk",
                format!("{said} 'wo rk' (not to the letter)"),
            ),
            (
                "room",
                "my  realm",
                format!("{said} 'my realm' (not to the letter)"),
            ),
            (
                "room",
                "a\u{200b}, typed with -- $(x)",
                format!("{said} 'a , typed with -- $(x)' (not to the letter)"),
            ),
            ("room", "\u{ad}", format!("{said} '' (not to the letter)")),
            ("room", "", format!("{said} '' (perhaps not to the letter)")),
            (
                "room",
                "b\u{fc}ro",
                format!("{said} 'b\u{fc}ro' (perhaps not to the letter)"),
            ),
            (
                "room\u{200b}",
                "my realm",
                " 'my realm' ahead of stops".to_owned(),
            ),
            (
                "room\u{200b}",
                "work\u{200b}",
                format!("{said} 'work' (not to the letter)"),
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
}
