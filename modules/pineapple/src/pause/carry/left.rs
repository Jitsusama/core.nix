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
use crate::pause::{one_line, typed};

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
    /// The journal line for this, each part made plain as a line of
    /// a give makes its own. It is told each time the machine is left
    /// out, which for a stop is once an hour at most. It is a warning
    /// where the machine's node said, of a stop, that it was told no
    /// folder to keep one in, since a machine that takes this one's
    /// word and keeps no stop runs its agents on, and where the
    /// machine is noted as holding a copy it took from here: nothing
    /// here resumes or ends that copy now, so the line names the drop
    /// a person ends it by, each word as a shell takes it, and where
    /// it is typed: a room's node drops a record only at the word of
    /// the machine that made it. Of a stop that stands the drop is
    /// named for after its resume, since the machine is asked the
    /// stop again in an hour and the drop would end a copy that
    /// stands rightly. Where making a name plain for the
    /// line changed it, or the name holds a character no terminal
    /// draws, the words typed would name another machine or stop, so
    /// the drop is named without them, with the realm it was asked in
    /// where that can be told as it is, since a drop typed without it
    /// is asked of mycelium's own. Any other is told plainly: one of
    /// Joel's own machines answers so each time it is asked.
    pub(super) fn line(&self) -> String {
        let what = self.gift.said();
        let machine = one_line(&self.machine, " ");
        let name = one_line(&self.name, " ");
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
        let whole = |word: &str| one_line(word, " ") == word && closed(word) == word;
        let asked = self.realm.as_deref();
        let realm = asked.map_or_else(String::new, |realm| format!(" --realm {}", typed(realm)));
        let told = asked.is_none_or(whole);
        if !(whole(&self.machine) && whole(&self.name) && told) {
            let within = match asked {
                None => String::new(),
                Some(_) if told => format!("{realm} ahead of stops, and with"),
                Some(_) => {
                    " --realm ahead of stops and the realm it was asked in, and with".to_owned()
                }
            };
            return format!(
                "<4>{left}, {stands} mycelium stops drop, typed on the machine that made \
                 it with{within} the machine's name and the stop's whole, which this \
                 line doesn't tell"
            );
        }
        format!(
            "<4>{left}, {stands} mycelium{realm} stops drop -- {} {}, typed on the \
             machine that made it, whose word alone its node takes",
            typed(&machine),
            typed(&name)
        )
    }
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
        let line = odd.line();
        assert!(
            line.ends_with(
                "by mycelium --realm 'my realm' stops drop -- 'a room' 'it'\\''s all', \
                 typed on the machine that made it, whose word alone its node takes"
            ),
            "the realm asked in is named, and each word is as a shell takes it: {line}"
        );
    }

    #[test]
    fn a_drop_is_named_without_words_the_line_would_tell_as_other_than_they_are() {
        const NAMES: &str = "the machine's name and the stop's whole, which this line \
                             doesn't tell";
        let hidden = "room\u{200b}";
        let soft = "ro\u{ad}om";
        let drawn = "room\u{fe0f}";
        let long = "r".repeat(SAID_MOST + 1);
        for (machine, name, realm, within) in [
            (hidden, "stop-all-1", None, ""),
            (long.as_str(), "stop-all-1", None, ""),
            ("room", "stop\nall", None, ""),
            (soft, "stop-all-1", None, ""),
            ("room", drawn, None, ""),
            (
                "room",
                "stop-all-1",
                Some(hidden),
                " --realm ahead of stops and the realm it was asked in, and with",
            ),
            (
                "room",
                "stop-all-1",
                Some(soft),
                " --realm ahead of stops and the realm it was asked in, and with",
            ),
            (
                hidden,
                "stop-all-1",
                Some("my realm"),
                " --realm 'my realm' ahead of stops, and with",
            ),
        ] {
            let odd = LeftOut {
                name: name.to_owned(),
                realm: realm.map(str::to_owned),
                held: true,
                ..left(machine, Gift::Resume, None)
            };
            let line = odd.line();
            assert!(
                line.ends_with(&format!(
                    "a person ends such a copy by mycelium stops drop, typed on the \
                     machine that made it with{within} {NAMES}"
                )),
                "a name the line can't tell as it is, cut short or holding a character \
                 no terminal draws, would be typed as another's, so the drop is given \
                 without it, and with the realm asked in where that is told as it is, \
                 for {machine:?} {name:?} {realm:?}: {line}"
            );
        }
    }
}
