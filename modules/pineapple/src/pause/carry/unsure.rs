//! What the journal is told of a machine the press's road asked a
//! stop on everything whose records, once it had answered, left it
//! unsure that a resume undoes the machine (src/pause/both.rs):
//! nothing is noted of how it took the stop, so one line says it,
//! aside from the look's gives.

use super::super::both::Unsure;
use super::super::one_line;
use super::super::reach::Reached;
use super::look::BROKE;

/// What the journal is told, once, of the machine `one` asked the
/// stop kept under `name` whose records left it unsure, once the
/// machine had answered, that a resume undoes it, and `why`: the
/// realm it was asked in, in brackets after the machine's name,
/// each said as a give's line that names no words to type says it
/// (`Reached::said`), closed, in quotes where it is more than one
/// bare word or reads as no name, and marked where it isn't whole
/// (`words/names.rs`), so a
/// machine reads here as on a give's lines, and, ahead of
/// the machine's own words of how it failed, that it answered that
/// it holds the stop or that the ask `failed`. An ask fares one way
/// or the other (`Took::recorded`), and nothing else tells which
/// once nothing is noted. The record is said by its path: one that
/// can't be read with why, and a pause that isn't there or names
/// the stop no longer with what that costs, that no resume of the
/// stop has the machine to undo by it. It is no failed give,
/// which is told as tried again: the road reads whom to ask from
/// both records, so it asks no machine of the stop while they read
/// so. What the carrier itself gives then is its own to tell.
pub(super) fn told(name: &str, one: &Reached, failed: Option<&str>, why: &Unsure) -> String {
    let (fared, how) = match failed {
        None => ("which it answered that it holds", String::new()),
        Some(said) => (
            "an ask that failed",
            format!("; it failed so: {}", one_line(said, BROKE)),
        ),
    };
    let record = |path: &std::path::Path| one_line(&path.display().to_string(), " ");
    let lost = "so no resume of the stop has the machine to undo by it";
    let unsure = match why {
        Unsure::Unread { path, why } => format!(
            "{} can't be read now ({})",
            record(path),
            one_line(why, " ")
        ),
        Unsure::Gone(path) => format!(
            "what its press paused, {}, is kept here no longer, {lost}",
            record(path)
        ),
        Unsure::Nameless(path) => format!(
            "what its press paused, {}, names the stop no longer, {lost}",
            record(path)
        ),
    };
    format!(
        "<4>asked {} the stop {}, {fared}, and couldn't note that: {unsure}, and the \
         press's road asks no machine of the stop while that is so{how}",
        one.said(),
        one_line(name, " ")
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{Reached, Unsure, told};

    #[test]
    fn a_machine_asked_a_stop_whose_records_then_dont_say_is_told_as_its_ask_fared() {
        let one = Reached {
            machine: "room\n1".to_owned(),
            realm: Some("work\n2".to_owned()),
            asked: true,
        };
        let kept = PathBuf::from("/state/stops/stop\nall-1.json");
        let unread = "and couldn't note that: /state/stops/stop all-1.json can't be read now \
                      (no record here), and the press's road asks no machine of the stop \
                      while that is so";
        let why = Unsure::Unread {
            path: kept,
            why: "no record\nhere".to_owned(),
        };
        let rows = [
            (None, "which it answered that it holds", ""),
            (
                Some("no link\n<0>reaches it"),
                "an ask that failed",
                "; it failed so: no link; <0>reaches it",
            ),
        ];
        for (failed, fared, how) in rows {
            assert_eq!(
                told("stop\nall-1", &one, failed, &why),
                format!(
                    "<4>asked (not to the letter) 'room 1' (in (not to the letter) 'work 2') \
                     the stop stop all-1, {fared}, {unread}{how}"
                ),
                "the realm it was asked in and how the ask fared are told ahead of \
                 anything the machine said, and how it failed last, on the one line, \
                 with the record that went unread by its path and why, each made \
                 plain, since nothing else tells them once nothing is noted; and a \
                 machine or a realm the line can't show to the letter is marked \
                 and in quotes, as a give's line says it"
            );
        }
    }

    #[test]
    fn a_machine_of_more_than_a_word_is_told_in_quotes_and_one_of_no_name_in_words() {
        let why = Unsure::Gone(PathBuf::from("/state/paused/stop-all-1.json"));
        let work = Some("work");
        let rows = [
            ("my  room", work, "(not to the letter) 'my room' (in work)"),
            ("my room", work, "'my room' (in work)"),
            ("room (in work)", None, "'room (in work)'"),
            ("\u{200b}", work, "a machine with no usable name (in work)"),
            ("", None, "a machine with no usable name"),
        ];
        for (machine, realm, said) in rows {
            let one = Reached {
                machine: machine.to_owned(),
                realm: realm.map(str::to_owned),
                asked: true,
            };
            let told = told("stop-all-1", &one, None, &why);
            assert!(
                told.starts_with(&format!("<4>asked {said} the stop stop-all-1, ")),
                "a machine {machine:?} is said as the list of machines a resume owes \
                 says it, so its name can't pass for the line's own words, one \
                 calling itself by a realm's brackets reads as no machine found in \
                 that realm, and one of no name reads as one thing ahead of the \
                 stop: {told}"
            );
        }
    }

    #[test]
    fn a_pause_gone_or_naming_the_stop_no_longer_is_told_as_leaving_no_resume_the_machine() {
        let one = Reached {
            machine: "bare".to_owned(),
            realm: None,
            asked: true,
        };
        let kept = PathBuf::from("/state/paused/stop-all-1.json");
        let rows = [
            (Unsure::Gone(kept.clone()), "is kept here no longer"),
            (Unsure::Nameless(kept), "names the stop no longer"),
        ];
        for (why, how) in rows {
            assert_eq!(
                told("stop-all-1", &one, None, &why),
                format!(
                    "<4>asked bare the stop stop-all-1, which it answered that it holds, and \
                     couldn't note that: what its press paused, /state/paused/stop-all-1.json, \
                     {how}, so no resume of the stop has the machine to undo by it, and the \
                     press's road asks no machine of the stop while that is so"
                ),
                "a pause that named the machine as asked and does so no longer is said \
                 by its path, with what that costs: a resume undoes by that record"
            );
        }
    }
}
