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
    /// The journal line for this, its node's words made plain as a
    /// line of a give makes its own, and each name said closed
    /// ([`closed`]) and as a shell takes it, a step past a give's
    /// line, since this line alone tells a person to type one. It is
    /// told each time the machine is left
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
    /// stands rightly. Where a name isn't [`whole`], the words typed
    /// would name another machine or stop, so the drop is named
    /// without them, with the realm it was asked in where that is
    /// whole, since a drop typed without it is asked of mycelium's
    /// own, and with which of the three isn't as the line shows it.
    /// The line's opening says a name that isn't whole with a blank
    /// where what isn't drawn stood, cut where it is long and in a
    /// shell's quotes, so it doesn't read there as another's, what
    /// it holds is typed as a word and never as a command, and one
    /// of nothing drawn stands as empty quotes; the line then says,
    /// whether or not a copy is held, that the name is as near as it
    /// can show it. A realm that isn't whole is said the same way.
    /// Any other is told plainly: one of Joel's own machines answers
    /// so each time it is asked.
    pub(super) fn line(&self) -> String {
        let what = self.gift.said();
        let near = |word: &str| typed(&one_line(&closed(word), " "));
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
        let names = [
            (whole(&self.machine), "the machine's name"),
            (whole(&self.name), "the stop's name"),
        ];
        if !self.held {
            let warned = self.gift == Gift::Stop && self.said.is_some();
            let nearly = nearly(&names).map_or_else(String::new, |nearly| format!("; {nearly}"));
            return format!("{}{left}{nearly}", if warned { "<4>" } else { "" });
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
        let Some(nearly) = nearly(&[names[0], names[1], (told, "the realm")]) else {
            return format!(
                "<4>{left}, {stands} mycelium{realm} stops drop -- {} {}, typed on the \
                 machine that made it, whose word alone its node takes",
                typed(&self.machine),
                typed(&self.name)
            );
        };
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
             it{within}, and after a -- with the machine's name and the stop's whole; \
             {nearly}"
        )
    }
}

/// Whether a line can tell `word` to the letter, as a word to type:
/// it holds only the letters, digits and marks of ASCII that are
/// drawn, with single blanks between, and making it plain for a line
/// and closing it change nothing of it. So one cut short, one holding
/// a character no terminal draws, two blanks together or a blank at
/// either end, which no eye counts in a journal, isn't whole; nor is
/// one holding a letter from outside ASCII, which may be drawn as
/// another's is, or not at all, for all this can tell. Such a name
/// loses only the drop spelled out for it.
fn whole(word: &str) -> bool {
    word.chars().all(|one| one.is_ascii_graphic() || one == ' ')
        && one_line(word, " ") == word
        && closed(word) == word
}

/// That each of `names` that isn't whole, as its flag tells, is said
/// as near as the line can show it; nothing where each is whole.
fn nearly(names: &[(bool, &str)]) -> Option<String> {
    let odd: Vec<&str> = names
        .iter()
        .filter_map(|(whole, word)| (!whole).then_some(*word))
        .collect();
    let (last, rest) = odd.split_last()?;
    let (odd, are, each) = if rest.is_empty() {
        ((*last).to_owned(), "is", "it")
    } else {
        (format!("{} and {last}", rest.join(", ")), "are", "them")
    };
    Some(format!(
        "{odd} {are} said here as near as this line can show {each}, not to the letter"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pause::SAID_MOST;

    const ASKED_AGAIN: &str = "so no copy is given it from here, and it is asked again in an \
                               hour while the stop stands";
    const NO_FOLDER: &str = "its node, asked first, said mycelium: no-folder";
    const MACHINE: &str = "the machine's name is said here as near as this line can show \
                           it, not to the letter";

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

    #[test]
    fn a_drop_is_named_without_words_the_line_would_tell_as_other_than_they_are() {
        const BARE: &str = "a person ends such a copy by mycelium stops drop, typed on the \
                            machine that made it, and after a -- with the machine's name \
                            and the stop's whole; ";
        const STOP: &str = "the stop's name is said here as near as this line can show it, \
                            not to the letter";
        let long = "r".repeat(SAID_MOST + 1);
        for (machine, name, odd) in [
            // A hidden mark, a name cut short and a break in a name.
            ("room\u{200b}", "stop-all-1", MACHINE),
            (long.as_str(), "stop-all-1", MACHINE),
            ("room", "stop\nall", STOP),
            // What no terminal draws: a soft hyphen, a selector, a
            // filler the kit keeps from a terminal and one it lets by.
            ("ro\u{ad}om", "stop-all-1", MACHINE),
            ("room", "room\u{fe0f}", STOP),
            ("room\u{3164}", "stop-all-1", MACHINE),
            ("room\u{1160}", "stop-all-1", MACHINE),
            // Blanks no eye counts: one that is no space, two
            // together and one at an end.
            ("a\u{a0}room", "stop-all-1", MACHINE),
            ("a  room", "stop-all-1", MACHINE),
            ("room ", "stop-all-1", MACHINE),
            // A letter from outside ASCII, which may be drawn as
            // another's is or not at all: one with an accent, one of
            // another script that draws as an `o`, a notehead that
            // is blank by design, and one that is no character.
            ("b\u{fc}ro", "stop-all-1", MACHINE),
            ("r\u{43e}om", "stop-all-1", MACHINE),
            ("room", "stop-all-1\u{1d159}", STOP),
            ("room\u{ffff}", "stop-all-1", MACHINE),
            (
                "ro\u{ad}om",
                "stop\nall",
                "the machine's name and the stop's name are said here as near as this line \
                 can show them, not to the letter",
            ),
        ] {
            assert_eq!(
                drop_of(machine, name, None),
                format!("{BARE}{odd}"),
                "a name the line can't tell as it is, cut short, holding a character no \
                 terminal draws, blanks no eye counts or a letter from outside ASCII, \
                 would be typed as another's, so the drop is given without it and the \
                 line says which name isn't as it shows it, for {machine:?} {name:?}"
            );
        }
    }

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
    fn a_name_that_isnt_whole_opens_the_line_closed_cut_and_as_a_shell_takes_it() {
        let long = "r".repeat(SAID_MOST + 1);
        let cut = one_line(&long, " ");
        for (machine, name, opening, why) in [
            (
                "ro\u{ad}om",
                "stop-all-1",
                "<4>left 'ro om' out of the resume of stop-all-1".to_owned(),
                "a blank stands where what no terminal draws stood, so the name doesn't \
                 read as another machine's",
            ),
            (
                "room",
                "stop-all-1\u{ad}x",
                "<4>left room out of the resume of 'stop-all-1 x'".to_owned(),
                "the stop's name is closed as the machine's is",
            ),
            (
                long.as_str(),
                "stop-all-1",
                format!("<4>left '{cut}' out of the resume of stop-all-1"),
                "a long name keeps its start and its end alone",
            ),
            (
                "x\u{200b}$(cmd)",
                "stop-all-1",
                "<4>left 'x $(cmd)' out of the resume of stop-all-1".to_owned(),
                "what a shell would run stands in quotes, so copied it is a word",
            ),
            (
                "\u{200b}",
                "\u{ad}\u{fe0f}",
                "<4>left '' out of the resume of ''".to_owned(),
                "a name of nothing drawn stands as empty quotes, not as nothing",
            ),
        ] {
            assert_eq!(
                opening_of(machine, name),
                opening,
                "{why}, for {machine:?} {name:?}"
            );
        }
        assert_eq!(
            left("ro\u{ad}om", Gift::Stop, None).line(),
            format!(
                "left 'ro om' out of the stop stop-all-1: its node takes no word of this \
                 machine's, {ASKED_AGAIN}; the machine's name is said here as near as this \
                 line can show it, not to the letter"
            ),
            "where no copy is held and no drop is named, the line still says a name it \
             shows is not to the letter"
        );
        let nothing = LeftOut {
            realm: Some("\u{ad}".to_owned()),
            held: true,
            ..left("\u{200b}", Gift::Resume, None)
        };
        assert_eq!(
            nothing.line(),
            "<4>left '' out of the resume of stop-all-1: its node takes no word of this \
             machine's, so it is asked nothing more of it, though it is noted as holding a \
             copy it took from here, which may stand there with nothing here to end it; a \
             person ends such a copy by mycelium stops drop, typed on the machine that \
             made it with --realm ahead of stops and the realm it was asked in, said here \
             as '', and after a -- with the machine's name and the stop's whole; the \
             machine's name and the realm are said here as near as this line can show \
             them, not to the letter",
            "a name and a realm of nothing drawn are shown as empty, which is as near as \
             the line can show them"
        );
    }

    #[test]
    fn a_drop_named_without_its_words_says_the_realm_where_that_reads_as_it_is() {
        const AFTER: &str = ", and after a -- with the machine's name and the stop's whole; ";
        const REALM: &str = "the realm is said here as near as this line can show it, not \
                             to the letter";
        let by = "a person ends such a copy by mycelium stops drop, typed on the machine \
                  that made it with --realm";
        for (machine, realm, within, odd) in [
            (
                "room",
                "work\u{200b}",
                " ahead of stops and the realm it was asked in, said here as work",
                REALM.to_owned(),
            ),
            (
                "room",
                "wo\u{ad}rk",
                " ahead of stops and the realm it was asked in, said here as 'wo rk'",
                REALM.to_owned(),
            ),
            (
                "room",
                "my  realm",
                " ahead of stops and the realm it was asked in, said here as 'my realm'",
                REALM.to_owned(),
            ),
            (
                "room",
                "a\u{200b}, typed with -- $(x)",
                " ahead of stops and the realm it was asked in, said here as 'a , typed \
                 with -- $(x)'",
                REALM.to_owned(),
            ),
            (
                "room\u{200b}",
                "my realm",
                " 'my realm' ahead of stops",
                MACHINE.to_owned(),
            ),
            (
                "room\u{200b}",
                "work\u{200b}",
                " ahead of stops and the realm it was asked in, said here as work",
                "the machine's name and the realm are said here as near as this line can \
                 show them, not to the letter"
                    .to_owned(),
            ),
        ] {
            assert_eq!(
                drop_of(machine, "stop-all-1", Some(realm)),
                format!("{by}{within}{AFTER}{odd}"),
                "a drop typed without its realm is asked of mycelium's own, so the bare \
                 drop names the realm as a shell takes it where that reads as it is, and \
                 where it doesn't says it as near as it can, in quotes that end it, and \
                 that it is so said, for {machine:?} {realm:?}"
            );
        }
        let all = drop_of("room\u{200b}", "stop\nall", Some("work\u{200b}"));
        assert!(
            all.ends_with(
                "; the machine's name, the stop's name and the realm are said here as near \
                 as this line can show them, not to the letter"
            ),
            "each word that isn't as the line shows it is named: {all}"
        );
    }
}
