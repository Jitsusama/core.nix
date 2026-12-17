//! What a call does with the voices kept on this machine (store.rs):
//! which of its voices take a kept voice's name, and what it keeps of a
//! voice for the calls after it.
//!
//! A voice is named first by who was in the Meet as it spoke
//! (presence.rs). One that leaves numbered then takes the name of the
//! person whose kept voice it clearly is (mod.rs): only where the
//! call's people are known from the Meet or the Tuple call itself, so
//! they're on it and not only asked, never a name the Meet says the
//! voice can't be, and never one another voice's lines are under
//! already, since two voices that sound unlike aren't both one person's.
//! The transcript says which names came that way, and the journal how
//! near each voice was to those kept, in numbers alone.
//!
//! A call keeps a voice only where it's a Meet with one other person in
//! it, whose far end is then theirs, which is what the measure keeps
//! from, and only from what was heard by the Meet's last look, since
//! someone may have joined after it. The Meet's people are those it
//! gave a name for: someone in it under no name, or one of asterisks
//! alone, isn't among them (the google daemon and meet.rs each pass such a one
//! by), so a Meet of three can read as one of two and its far end be
//! kept as the named one's. A voice named among several isn't
//! kept, since voices told apart each hold a little of the others; nor
//! is a Tuple call's, nor that of someone only invited, who may not be
//! who came; nor any of a call Joel stopped the transcribing of, which
//! is how he honours someone asking not to be written down (hear.rs
//! keeps those from here). A call stopped after an earlier leg of it
//! kept a voice lets that voice go (`let_go`).
//!
//! Someone in a Meet twice, as from a second device, is on its record
//! twice, and can't be told from two people of one name, so on that
//! call their kept voice names nobody (mod.rs).

use dictation::transcript::Line;
use dictation::voices::Heard;

use super::store::{Keeping, Keeps};
use super::{Kept, Largest, Sound};
use crate::book::{Attendance, Record};
use crate::meeting::Known;
use crate::presence::Who;

/// What a call's voices are held against to be named from voices kept:
/// how each sounds, by its number, and the kept voices to name from.
pub struct FromKept<'a> {
    pub sounds: &'a [Sound],
    pub kept: &'a [Kept],
}

/// Gives each voice with lines left unnamed the name of the person whose
/// kept voice it clearly is (`kept::who`), of those the Meet or the
/// Tuple call has on the call `record` is of, or the Meet was `seen` to
/// have in; never a name the Meet says the voice can't be, by what
/// `in_meet` holds of each voice, where the Meet says anything, nor one
/// another voice's lines are under already. Which voices took which
/// names is given back.
pub fn name(
    lines: &mut [Line],
    record: &Record,
    seen: &Attendance,
    in_meet: Option<&[Who]>,
    from: &FromKept,
) -> Vec<(usize, String)> {
    if !matches!(record.known, Some(Known::Meet | Known::Tuple)) {
        return Vec::new();
    }
    let mut present: Vec<&str> = record.people.iter().map(String::as_str).collect();
    for person in &seen.present {
        if !present.contains(&person.name.as_str()) {
            present.push(&person.name);
        }
    }
    let who = super::who(from.sounds, from.kept, &present);
    let mut named = Vec::new();
    for (voice, (sound, who)) in from.sounds.iter().zip(who).enumerate() {
        let mut theirs = lines.iter().filter(|line| line.voice == Some(voice));
        if theirs.next().is_none_or(|line| line.name.is_some()) {
            continue;
        }
        let can_be = |name: &str| match in_meet.and_then(|in_meet| in_meet.get(voice)) {
            None => true,
            Some(Who::Is(sure) | Who::Likely(sure)) => sure == name,
            Some(Who::MayBe(any)) => any.iter().any(|one| one == name),
        };
        let carried = |name: &str| {
            let mut others = lines.iter().filter(|line| line.voice != Some(voice));
            others.any(|line| line.name.as_deref() == Some(name))
        };
        let name = who.filter(|&name| can_be(name) && !carried(name));
        eprintln!("{}", weighed(sound, from.kept, name.is_some()));
        if let Some(name) = name {
            for line in lines.iter_mut().filter(|line| line.voice == Some(voice)) {
                line.name = Some(name.to_owned());
            }
            named.push((voice, name.to_owned()));
        }
    }
    named
}

/// The journal's line for a voice held against those `kept`: how much
/// was heard of it, how far the nearest person kept and the next are,
/// and whether it was `named`. Never a name, so the journal holds
/// nothing of who was on the call.
fn weighed(sound: &Sound, kept: &[Kept], named: bool) -> String {
    let near = match super::nearest(sound, kept).as_slice() {
        [] => "with no voice kept to hold it against".to_owned(),
        [only] => format!("{only:.2} from the one person kept"),
        [nearest, next, ..] => {
            format!("{nearest:.2} from the nearest person kept and {next:.2} from the next")
        }
    };
    let taken = if named {
        "takes their name"
    } else {
        "keeps its number"
    };
    format!(
        "call-transcripts: a voice heard in {} pieces, {near}, {taken}",
        sound.pieces()
    )
}

/// What the transcript says of the names kept voices gave, as `name`
/// gives them back; none when they gave none.
pub fn said_of(named: &[(usize, String)]) -> Option<String> {
    let mut people: Vec<&str> = Vec::new();
    for (_, name) in named {
        if !people.contains(&name.as_str()) {
            people.push(name);
        }
    }
    // Said apart from who was in the Meet, which the note over it gives
    // as where a name comes from.
    let how = "by how they sounded on earlier calls, not by who was in a Meet";
    match people.as_slice() {
        [] => None,
        [one] => Some(format!("{one} is named {how}.")),
        [rest @ .., last] => Some(format!("{} and {last} are named {how}.", rest.join(", "))),
    }
}

/// Keeps how the far end of the call `record` is of sounded, under the
/// name of the one other person on it, for naming their voice on later
/// calls: only for a Meet with one other person in it, whose name isn't
/// Joel's, `me`, and whose far end `heard`, as far as the Meet's last
/// look, was one voice, heard enough (`Largest::alone`). Nothing is kept
/// where the voices kept before couldn't be read, so they aren't written
/// over. What came of it is said in the journal, with no name.
pub fn keep(keeps: &Keeps, record: &Record, me: &str, heard: &[Heard]) {
    let [name] = record.people.as_slice() else {
        return;
    };
    if record.known != Some(Known::Meet) || record.them(me).as_ref() != Some(name) {
        return;
    }
    let key = &record.key;
    let Some(sound) = super::largest(heard).and_then(Largest::alone) else {
        eprintln!(
            "call-transcripts: their side's voice isn't kept, not one voice heard enough, {key}"
        );
        return;
    };
    let pieces = sound.pieces();
    let Some(mut kept) = keeps.read() else {
        return;
    };
    let outcome = match kept.keep(name, record.started, sound) {
        Keeping::Kept => "kept",
        Keeping::Unlike => "not kept, unlike what several calls kept of them",
        Keeping::LetGo => "not kept, and the one call kept of them let go, the two unlike",
    };
    match keeps.write(&kept) {
        Ok(()) => eprintln!(
            "call-transcripts: their side's voice, heard in {pieces} pieces, is {outcome}; {} \
             people are kept, {key}",
            kept.people()
        ),
        Err(why) => eprintln!("call-transcripts: keeping their side's voice: {why}"),
    }
}

/// Lets go what the call `record` is of kept of the people on it, or a
/// call begun within a sitting of it did, once Joel stopped its
/// transcribing: a leg of it that ended before he did may have kept
/// their voice. What went is said in the journal, as a count.
pub fn let_go(keeps: &Keeps, record: &Record) {
    let Some(mut kept) = keeps.read() else {
        return;
    };
    let theirs = record.people.iter();
    let gone = theirs
        .filter(|name| kept.let_go(name, record.started))
        .count();
    if gone == 0 {
        return;
    }
    let key = &record.key;
    match keeps.write(&kept) {
        Ok(()) => eprintln!(
            "call-transcripts: {gone} voices this call kept before its transcribing was \
             stopped are let go, {key}"
        ),
        Err(why) => eprintln!("call-transcripts: letting go a stopped call's voice: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use dictation::mel::RATE;
    use dictation::transcript::Side;

    use super::*;
    use crate::kept::store::tests::keeps;
    use crate::kept::tests::{far_end, kept, sound};
    use crate::presence::Present;

    const ADA: [f32; 3] = [1.0, 0.0, 0.0];
    const BO: [f32; 3] = [0.0, 1.0, 0.0];
    const STARTED: u64 = 1_800_000_000_000;

    /// A call that started at `STARTED`, a Meet's or a Tuple call's or
    /// only an invitation's as `known` says, with `people` on it.
    fn call(people: &[&str], known: Known) -> Record {
        Record {
            key: "call:e1".to_owned(),
            title: "Planning".to_owned(),
            started: STARTED,
            ended: None,
            event: Some("e1".to_owned()),
            person: None,
            account: None,
            people: people.iter().map(|&someone| someone.to_owned()).collect(),
            known: Some(known),
            folder: PathBuf::new(),
            transcript: None,
            opening: None,
            summary: None,
            transcribing: false,
        }
    }

    /// Who the Meet had in, each from the call's start.
    fn seen(people: &[&str]) -> Attendance {
        Attendance {
            present: people
                .iter()
                .map(|&name| Present {
                    name: name.to_owned(),
                    joined: STARTED,
                    left: None,
                })
                .collect(),
            looked: STARTED + 3_600_000,
        }
    }

    /// A line of theirs in each of `voices`, ten seconds apart.
    fn lines(voices: &[usize]) -> Vec<Line> {
        voices
            .iter()
            .enumerate()
            .map(|(at, &voice)| Line {
                side: Side::Theirs,
                start: at * 10 * RATE,
                end: (at * 10 + 5) * RATE,
                text: "Said.".to_owned(),
                voice: Some(voice),
                name: None,
            })
            .collect()
    }

    fn names(lines: &[Line]) -> Vec<Option<&str>> {
        lines.iter().map(|line| line.name.as_deref()).collect()
    }

    #[test]
    fn a_voice_left_numbered_takes_the_name_its_kept_voice_gives() {
        let mut lines = lines(&[0, 1, 0]);
        let from = FromKept {
            sounds: &[sound(&ADA, 12), sound(&BO, 12)],
            kept: &[kept("Ada", &ADA)],
        };
        let call = call(&["Ada", "Bo"], Known::Meet);
        let named = name(&mut lines, &call, &seen(&["Ada", "Bo"]), None, &from);
        assert_eq!(
            names(&lines),
            [Some("Ada"), None, Some("Ada")],
            "the voice at Ada's kept voice wasn't named for her, or Bo's, with none kept, was"
        );
        assert_eq!(
            (named, said_of(&[(0, "Ada".to_owned())]).as_deref()),
            (
                vec![(0, "Ada".to_owned())],
                Some(
                    "Ada is named by how they sounded on earlier calls, not by who was in a Meet."
                )
            ),
            "the voice named wasn't given back, or the transcript's note doesn't say where from"
        );
    }

    #[test]
    fn a_voice_named_already_keeps_the_name_it_has() {
        let mut lines = lines(&[0]);
        lines[0].name = Some("Bo".to_owned());
        let from = FromKept {
            sounds: &[sound(&ADA, 12)],
            kept: &[kept("Ada", &ADA)],
        };
        let call = call(&["Ada", "Bo"], Known::Meet);
        let named = name(&mut lines, &call, &seen(&["Ada", "Bo"]), None, &from);
        assert_eq!(
            (names(&lines), named),
            (vec![Some("Bo")], Vec::new()),
            "a voice the Meet named was named again from a kept voice"
        );
    }

    #[test]
    fn a_call_whose_people_are_only_invited_names_no_voice_from_a_kept_one() {
        let mut lines = lines(&[0, 1]);
        let from = FromKept {
            sounds: &[sound(&ADA, 12), sound(&BO, 12)],
            kept: &[kept("Ada", &ADA)],
        };
        let call = call(&["Ada", "Bo"], Known::Invitation);
        let named = name(&mut lines, &call, &seen(&[]), None, &from);
        assert_eq!(
            (names(&lines), named),
            (vec![None, None], Vec::new()),
            "a voice was named for someone only invited, who may not be on the call"
        );
    }

    #[test]
    fn a_kept_voice_gives_no_name_the_meet_says_the_voice_cant_be() {
        let from = FromKept {
            sounds: &[sound(&ADA, 12)],
            kept: &[kept("Bo", &ADA)],
        };
        let call = call(&["Bo", "Cy", "Di"], Known::Meet);
        let seen = seen(&["Bo", "Cy", "Di"]);
        let cant = [
            Who::MayBe(vec!["Cy".to_owned(), "Di".to_owned()]),
            Who::MayBe(Vec::new()),
            Who::Likely("Cy".to_owned()),
        ];
        for in_meet in cant {
            let mut lines = lines(&[0]);
            let says = std::slice::from_ref(&in_meet);
            name(&mut lines, &call, &seen, Some(says), &from);
            assert_eq!(
                names(&lines),
                [None],
                "a voice the Meet has as {in_meet:?} was named Bo by a kept voice"
            );
        }
        let can = [
            Who::MayBe(vec!["Bo".to_owned(), "Cy".to_owned()]),
            Who::Likely("Bo".to_owned()),
        ];
        for in_meet in can {
            let mut lines = lines(&[0]);
            let says = std::slice::from_ref(&in_meet);
            name(&mut lines, &call, &seen, Some(says), &from);
            assert_eq!(
                names(&lines),
                [Some("Bo")],
                "a voice the Meet has as {in_meet:?} wasn't named Bo by Bo's kept voice"
            );
        }
    }

    #[test]
    fn a_kept_voice_gives_no_name_another_voices_lines_are_under_or_two_go_by() {
        let from = FromKept {
            sounds: &[sound(&BO, 12), sound(&ADA, 12)],
            kept: &[kept("Ada", &ADA)],
        };
        let seen = seen(&["Ada", "Bo"]);
        let (mut under, mut twice) = (lines(&[0, 1]), lines(&[0, 1]));
        under[0].name = Some("Ada".to_owned());
        let once = call(&["Ada", "Bo"], Known::Meet);
        let named = name(&mut under, &once, &seen, None, &from);
        assert_eq!(
            (names(&under), named),
            (vec![Some("Ada"), None], Vec::new()),
            "a second voice, unlike the first, was named Ada beside the one the Meet named her"
        );
        let both = call(&["Ada", "Ada", "Bo"], Known::Meet);
        name(&mut twice, &both, &seen, None, &from);
        assert_eq!(
            names(&twice),
            [None, None],
            "a voice was named Ada on a call two are on as Ada, or one is on twice"
        );
    }

    #[test]
    fn a_tuple_calls_voices_take_kept_voices_names_with_no_meet_to_say_who_was_in() {
        let mut lines = lines(&[0, 1]);
        let from = FromKept {
            sounds: &[sound(&ADA, 12), sound(&BO, 12)],
            kept: &[kept("Ada", &ADA), kept("Bo", &BO)],
        };
        let call = call(&["Ada", "Bo"], Known::Tuple);
        let named = name(&mut lines, &call, &seen(&[]), None, &from);
        assert_eq!(
            names(&lines),
            [Some("Ada"), Some("Bo")],
            "voices at two kept voices weren't named on a Tuple call with both on it"
        );
        assert_eq!(
            said_of(&named).as_deref(),
            Some(
                "Ada and Bo are named by how they sounded on earlier calls, not by who was in a \
                 Meet."
            ),
            "the transcript's note didn't say both names came from kept voices"
        );
    }

    #[test]
    fn someone_the_meet_had_in_and_the_record_hasnt_can_be_named() {
        let mut lines = lines(&[0]);
        let from = FromKept {
            sounds: &[sound(&ADA, 12)],
            kept: &[kept("Ada", &ADA)],
        };
        let call = call(&["Bo", "Cy"], Known::Meet);
        name(&mut lines, &call, &seen(&["Ada"]), None, &from);
        assert_eq!(
            names(&lines),
            [Some("Ada")],
            "a voice wasn't named for someone the Meet was seen to have in"
        );
    }

    #[test]
    fn the_journals_line_for_a_voice_weighed_holds_numbers_and_no_name() {
        let both = [kept("Ada", &ADA), kept("Bo", &BO)];
        let said = [
            weighed(&sound(&ADA, 12), &[], false),
            weighed(&sound(&ADA, 12), &both[..1], true),
            weighed(&sound(&[0.6, 0.8, 0.0], 12), &both, false),
        ];
        let begins = "call-transcripts: a voice heard in 12 pieces,";
        assert_eq!(
            said,
            [
                format!("{begins} with no voice kept to hold it against, keeps its number"),
                format!("{begins} 0.00 from the one person kept, takes their name"),
                format!(
                    "{begins} 0.20 from the nearest person kept and 0.40 from the next, keeps \
                     its number"
                ),
            ],
            "the journal's line for a voice weighed isn't its pieces and distances alone"
        );
    }

    #[test]
    fn a_meet_with_one_other_person_keeps_their_voice_under_their_name() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let ada = call(&["Ada"], Known::Meet);
        keep(&keeps, &ada, "Joel", &far_end(&[(&ADA, 12)]));
        let first = keeps.read().unwrap();
        assert_eq!(
            (first.people(), first.naming()),
            (1, Vec::new()),
            "the far end of a Meet with only Ada in it wasn't kept, or one call named from"
        );
        // A sitting later, so it's another call and not this one rejoined.
        let again = Record {
            started: STARTED + crate::kept::store::SITTING,
            ..ada
        };
        keep(&keeps, &again, "Joel", &far_end(&[(&ADA, 14)]));
        assert_eq!(
            keeps.read().unwrap().naming(),
            [
                Kept {
                    name: "Ada".to_owned(),
                    sound: sound(&ADA, 12)
                },
                Kept {
                    name: "Ada".to_owned(),
                    sound: sound(&ADA, 14)
                }
            ],
            "a second Meet with only Ada in it, sounding as the first, didn't give her voice"
        );
    }

    #[test]
    fn a_call_stopped_lets_go_what_it_kept_of_everyone_on_it_and_nothing_else() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let ada = call(&["Ada"], Known::Meet);
        let earlier = Record {
            started: STARTED - crate::kept::store::SITTING,
            ..ada.clone()
        };
        keep(&keeps, &earlier, "Joel", &far_end(&[(&ADA, 12)]));
        keep(&keeps, &ada, "Joel", &far_end(&[(&ADA, 14)]));
        // Bo joined the leg he stopped, so the record has both by then.
        let_go(&keeps, &call(&["Ada", "Bo"], Known::Meet));
        let left = keeps.read().unwrap();
        assert_eq!(
            (left.people(), left.naming()),
            (1, Vec::new()),
            "a stopped call's voice stayed, or it took what an earlier call kept"
        );
    }

    #[test]
    fn no_voice_is_kept_where_the_far_end_isnt_surely_one_person() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let one = far_end(&[(&ADA, 12)]);
        let not_kept = [
            (call(&["Ada"], Known::Invitation), "someone only invited"),
            (call(&["Ada"], Known::Tuple), "a Tuple call"),
            (call(&["Ada", "Bo"], Known::Meet), "a call of several"),
            (call(&["Joel"], Known::Meet), "someone called what Joel is"),
        ];
        for (call, what) in not_kept {
            keep(&keeps, &call, "Joel", &one);
            let kept = keeps.read().map(|kept| kept.people());
            assert_eq!(kept, Some(0), "a voice was kept from {what}");
        }
        let shared = far_end(&[(&ADA, 14), (&BO, 10)]);
        keep(&keeps, &call(&["Ada"], Known::Meet), "Joel", &shared);
        assert_eq!(
            keeps.read().map(|kept| kept.people()),
            Some(0),
            "a voice was kept from a far end two share"
        );
    }

    #[test]
    fn no_voice_is_kept_over_voices_that_couldnt_be_read() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        // A link where the file goes isn't followed, so isn't read, and a
        // write would put a file in its place.
        std::fs::create_dir_all(keeps.file.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(folder.path().join("elsewhere"), &keeps.file).unwrap();
        keep(
            &keeps,
            &call(&["Ada"], Known::Meet),
            "Joel",
            &far_end(&[(&ADA, 12)]),
        );
        assert!(
            keeps.file.is_symlink(),
            "what couldn't be read of the voices kept was written over"
        );
    }
}
