//! What of its notes a look of the carrier can't go by, as the journal
//! is told it (`look.rs`). A note of what each machine was given of a
//! stop (`note.rs`) that is there and reads as none names no machine:
//! the look gives no machine that stop's resume, or its end, and a
//! stop that stands is owed afresh to each machine it goes to now,
//! its note written anew with those alone, and left as it is where
//! this daemon has no machine to give a copy of the stop, which its
//! line says: Joel's stop on everything is such a one where each
//! machine listed is one its press holds, or one left unasked
//! within the hour (`reached` in `every.rs`), though it stands on
//! them, and though this daemon asks one by the press's road
//! (`press_later` there), which writes the press's record and no
//! note. Only one its press holds is never noted: one left unasked
//! is asked by its node again an hour on (`ask_again` there) and
//! noted for that, and its note, written anew, is forgotten where
//! it answers again that the act isn't for it, so the line ends
//! with the note. A machine that waits to be tried is one to give a copy,
//! and is noted before it is asked, which ends the line as well:
//! the line says a machine noted, not one asked.
//! Taking the note away ends that line too, and with it goes the
//! stamp the stop was last sent under, which a note that is JSON
//! keeps though it reads as none (`note.rs`), so the stop given
//! afresh is then ordered by the clock alone, or, where it is
//! Joel's on everything, no sooner than its press's latest
//! (`floor` in `every.rs`). That give writes the
//! note before it asks a machine, so the look tells these ahead of
//! its gives (`look.rs`): a restart among them finds a note that
//! reads. The notes' folder where
//! it doesn't list whole shows no stop as kept here no longer, so the
//! look ends none; nor does it show which notes are there, so none
//! in it is said to read as none, whatever opening its path answers:
//! a note is one the folder names. And a plan that names no mycelium
//! that is there, as the daemon read it when it started
//! (src/bin/pineapple.rs), reaches no
//! machine a note names, which is said once, of the folder, and not
//! of each note in it, and only while a machine is owed something by
//! what is noted, or the folder doesn't list whole, when what is
//! owed isn't known: a machine that reaches no other, or whose notes
//! say each machine holds each stop as it is kept here, is told
//! nothing. The daemon looks under such a plan as under any other
//! (src/serve.rs), giving nothing. Its line says what ends it: a
//! daemon started under a plan that names one, or, where the
//! folder lists, the notes taken away, with what that costs: a
//! machine noted in them is given nothing, no resume and no end,
//! until it is given the stop afresh, as a daemon under a plan
//! that names a mycelium gives a stop that stands to each machine
//! listed.
//! Until this was said, each passed in silence at
//! every look, and only a resume typed, or `pineapple stops`, named
//! such a note by its path (`resume_owed` in `kept.rs`).
//!
//! A note's line says why it reads as none (`unread` in `note.rs`):
//! a person told to write one that names each machine is told what
//! is amiss in the one there, and how a note names a machine. Each
//! line is worded to be said whole, under the most the journal
//! keeps of one (`one_line`), at a state folder and a stop's name
//! as long as they get, which a case holds.
//!
//! Each is told again hourly while it stays so, and a path's words
//! that change at most four times an hour (`Rations` in `look.rs`). A
//! note is one stop's, kept only while a machine holds the stop or is
//! owed something of it, so an hour's lines are a few for each such
//! stop at most. Nothing is said of a note this daemon holds in mind
//! where it took no write, whatever stands in its file's place: the
//! look goes by what is in mind, and the journal was told when the
//! write failed.

use std::path::Path;

use serde_json::Value;

use super::every;
use super::kept::{listed, stands};
use super::note;
use super::{CARRIED, Carrier};
use crate::pause::tending::TELLS_AN_HOUR;

impl Carrier {
    /// What a look can't go by of the notes under `state`, where the
    /// live stops kept there are `stops`, those kept no longer are
    /// `gone`, and the plan names a mycelium or not (`reaches`).
    /// Each opens with the path it is of and ": ", which is what its
    /// lines are rationed by, and says what follows for the machines
    /// given a stop. A note that reads as none under a record that
    /// is there and isn't live says nothing: no machine is given
    /// anything of that stop while its record reads so, whatever its
    /// note says. Nor does one the folder doesn't name.
    pub(super) fn cant_go_by(
        &self,
        reaches: bool,
        state: &Path,
        stops: &[(String, Value)],
        gone: &[String],
    ) -> Vec<String> {
        let folder = state.join(CARRIED);
        let noted = listed(&folder);
        let unlisted = noted.as_ref().err();
        let unread = |name: &str| {
            let there = |all: &Vec<String>| all.iter().any(|one| one == name);
            let told = noted.as_ref().is_ok_and(there) && !self.unwritten.contains_key(name);
            told.then(|| note::unread(state, name)).flatten()
        };
        let mut whys = Vec::new();
        if !reaches {
            // Owed something: the end of a stop kept here no longer,
            // or a stop as it stands now, by a note that names a
            // machine holding anything else or that reads as none.
            let owed = |(name, record): &(String, Value)| {
                let held = self.given(state, name).machines;
                unread(name).is_some() || held.iter().any(|(_, holds)| holds != record)
            };
            if unlisted.is_some() || !gone.is_empty() || stops.iter().any(owed) {
                let unknown = unlisted.map_or_else(
                    || TAKEN_AWAY.to_owned(),
                    |error| {
                        format!(
                            "; nor does the folder list whole, so what is owed isn't known: \
                             {error}"
                        )
                    },
                );
                whys.push(of_plan(&folder, &unknown));
            }
            return whys;
        }
        if let Some(error) = unlisted {
            whys.push(format!(
                "{}: it doesn't list whole, so a stop kept here no longer may be ended on \
                 no machine given it, and a note there that reads as none is told of no \
                 further: {error}",
                folder.display()
            ));
        }
        // Each stop the look gives, and then each it ends, in order
        // of name: what it reads a note for.
        let live = stops.iter().map(|(name, record)| (name, Some(record)));
        let ended = gone.iter().map(|name| (name, None));
        for (name, record) in live.chain(ended) {
            let Some(why) = unread(name) else {
                continue;
            };
            let follows = match record {
                Some(record) if stands(record) => afresh(name),
                Some(_) => unowed("the resume", name),
                None => unowed("the end", name),
            };
            let note = folder.join(format!("{name}.json"));
            whys.push(of_note(&note, &why, &follows));
        }
        whys
    }
}

/// The way out of the folder's line where the folder lists, and
/// what it costs.
const TAKEN_AWAY: &str = "; taking the notes away ends this line, and a machine in them is \
                          given nothing until given the stop afresh";

/// The line of the notes' `folder` under a plan that names no
/// mycelium that is there, ending as `unknown` has it: with the way
/// out where the folder lists, or with why what is owed isn't known.
fn of_plan(folder: &Path, unknown: &str) -> String {
    format!(
        "{}: the plan this daemon read as it started names no mycelium that is \
         there, so no machine noted there is given what it is owed of a stop \
         until a daemon starts under a plan that names one{unknown}",
        folder.display()
    )
}

/// The line of the note at `note`, which reads as none for `why`,
/// with what `follows` for the machines given its stop.
fn of_note(note: &Path, why: &str, follows: &str) -> String {
    format!(
        "{}: it reads as no note ({why}), so {follows}",
        note.display()
    )
}

/// What follows where the stop kept under `name` stands and its
/// note reads as none, with what ends its line.
fn afresh(name: &str) -> String {
    format!(
        "the stop {name} is owed afresh to each machine it goes to now, and one it goes \
         to no longer is given no more of it; \
         this line ends once a machine is noted for the stop{}, or the note \
         is taken away",
        if every::is(name) { PRESSS } else { "" }
    )
}

/// What the line of Joel's stop on everything says besides of the
/// machine that ends it: one its press holds is given no copy of it
/// here, so none such is ever noted. That isn't so of one the
/// press's road asks, whose node is asked again an hour on and
/// which is noted for that (`ask_again` in `every.rs`).
const PRESSS: &str = ", as none its press holds is";

/// How a note names a machine, as a person writing one by hand is
/// told it: `holds` left out reads as a machine that may hold the
/// stop, which is owed its resume and its end.
const SHAPE: &str = r#"{"machines": [{"machine": NAME, "realm": REALM}]}"#;

/// What follows for `what` of the stop kept under `name`, its resume
/// or its end, where its note reads as none, with both ways a person
/// has out of it: the note isn't written again here, so its line
/// comes back hourly until one is taken.
fn unowed(what: &str, name: &str) -> String {
    format!(
        "no machine noted in it is given {what} of {name}; a note there naming each as \
         {SHAPE} \
         gives it, and taking the note away ends this line and gives none"
    )
}

/// The journal line for `why`, one thing a look couldn't go by, the
/// `nth` told of its path within the hour: it says both ways it is
/// rationed, as the
/// line of a realm that couldn't be listed does.
pub(super) fn told(nth: usize, why: &str) -> String {
    format!(
        "<4>couldn't go by what is noted of the stops other machines were given, told again \
         hourly while it stays so, line {nth} of at most {TELLS_AN_HOUR} in the last hour for \
         its path: {why}"
    )
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::look::BROKE;
    use super::{CARRIED, TAKEN_AWAY, afresh, of_note, of_plan, unowed};
    use crate::pause::one_line;

    #[test]
    fn each_line_is_said_whole_at_a_state_folder_and_a_stops_name_as_long_as_they_get() {
        // A person's state folder, and a stop on everything by the
        // millisecond it was pressed at.
        let name = "stop-all-1796412993123";
        let home = Path::new("/home/a-longer-name/.local/state");
        let folder = home.join("pineapple").join(CARRIED);
        let note = folder.join(format!("{name}.json"));
        let whys = [
            "no JSON",
            "no list of machines",
            "entry 12 names no machine",
            "the realm of entry 12 is no text",
            "not read: Permission denied (os error 13)",
        ];
        let mut lines = vec![of_plan(&folder, TAKEN_AWAY)];
        for why in whys {
            let follows = [
                afresh(name),
                unowed("the resume", name),
                unowed("the end", name),
            ];
            lines.extend(follows.map(|follows| of_note(&note, why, &follows)));
        }
        let cut: Vec<&String> = lines
            .iter()
            .filter(|line| one_line(line, BROKE) != **line)
            .collect();
        assert!(
            cut.is_empty(),
            "the folder's line with its way out, and a note's line for each reason \
             this daemon words and each thing that follows, is said whole: none \
             loses its middle, where what ends it is said, to the most a line \
             keeps of one path's words: {cut:#?}"
        );
    }
}
