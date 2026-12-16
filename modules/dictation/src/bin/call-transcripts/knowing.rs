//! How well call-transcripts names the far end's voices from voices kept
//! on earlier calls (known.rs), measured on the series series.nix lays
//! out: each a run of meetings of the same people. A series' first
//! meeting gives each of its people alone, as a call with only them on it
//! would, and what known.rs would keep of that far end is kept under
//! their name. Each later meeting is then heard as a call with everyone
//! there from its start, so who was in the Meet says nothing of who spoke
//! (presence.rs), its far end's voices are told apart as hear.rs tells a
//! call's whose Meet says how many were on it, and each voice is named as
//! known.rs names it, held against every voice kept, of every series.
//!
//! Two numbers are kept, as naming.rs keeps them: of the far end's speech
//! in voices given a name, how much is that person's, and of the far
//! end's speech, how much is given a name. A voice given the name of
//! anyone but whoever holds most of it fails the check outright.
//!
//! Each meeting is named a second time for each person on its far end
//! with that person's voice not kept, as a call with someone on it for
//! the first time is. Their voice has no name to take, so any name it is
//! given is another's: one such voice fails the check too.
//!
//! It measures the rule where a voice is kept from one call, on headsets
//! in one room, days apart at most. A person on another microphone, a
//! voice kept years before, or two people on a call who sound more alike
//! than any two of these twelve may each be named less, or wrongly, and
//! nothing here measures them.

use std::collections::HashMap;
use std::path::Path;

use dictation::voices::{self, Voices};

use crate::apart;
use crate::known::{self, Kept, Sound};
use crate::naming::{Names, report, wrong};
use crate::score::{self, Meeting, meetings, percent};

/// A series of the set: its name, its people, and its later meetings'
/// sides, as `sides` names them.
struct Series {
    name: String,
    people: Vec<String>,
    sides: String,
}

/// A later meeting heard as a call.
struct Call {
    name: String,
    /// The far end's people, by the names their voices are kept under.
    far: Vec<String>,
    /// How each of its voices sounds.
    sounds: Vec<Sound>,
    /// Whose speech each of its voices holds, in samples, by those names.
    held: Vec<HashMap<String, usize>>,
    /// The far end's speech, in samples, in a voice or in none.
    speech: usize,
}

/// Names the voices of each later meeting of each series in `set`, told
/// apart with the speaker model in `model`, from the voices kept of each
/// series' people alone; says how well for each and for the set; and
/// fails when the set names right less than `floors`' first, in tenths of
/// a percent, of what it names, or names less than its second of the
/// speech, or gives any voice a name not its own, with everyone's voice
/// kept or with any one person's not.
pub fn known(model: &Path, set: &Path, floors: Option<(usize, usize)>) -> Result<(), String> {
    let mut speaker = Voices::load(model, None)?;
    let mut kept = Vec::new();
    let mut calls = Vec::new();
    for series in series(set)? {
        let folder = set.join(&series.name);
        for person in &series.people {
            let name = kept_as(&series.name, person);
            match alone(&folder, person, &mut speaker)? {
                Some(sound) => {
                    println!("{name}: kept, from {} pieces", sound.pieces());
                    kept.push(Kept { name, sound });
                }
                None => println!("{name}: not kept, too little of one voice was heard"),
            }
        }
        for meeting in &meetings(&folder, &series.sides)? {
            calls.push(call(&series, meeting, &mut speaker)?);
        }
    }
    let mut all = Names::default();
    for call in &calls {
        let (named, voices) = name(call, &kept);
        println!("{}: {voices}", call.name);
        println!("{}", report(&call.name, &named));
        all.add(named);
    }
    println!("{}", report("all", &all));
    if all.speech == 0 {
        return Err(format!("{} has no far-end speech to name", set.display()));
    }
    let unkept = unkept(&calls, &kept);
    println!("{}", report("with one person's voice not kept", &unkept));
    let Some((right, named)) = floors else {
        return Ok(());
    };
    if all.wrong > 0 || unkept.wrong > 0 {
        return Err(format!(
            "{} voices were given the name of someone who isn't most of what they hold, and {} \
             more when the voice of someone on the call wasn't kept",
            all.wrong, unkept.wrong
        ));
    }
    let (got_right, got_named) = (all.right_tenths(), all.named_tenths());
    let said = format!(
        "of what it named, {} was named right, and {} of the speech was given a name",
        percent(got_right),
        percent(got_named)
    );
    if got_right < right || got_named < named {
        Err(format!(
            "{said}, short of the {} and {} it must",
            percent(right),
            percent(named)
        ))
    } else {
        println!(
            "{said}, within the {} and {} it must",
            percent(right),
            percent(named)
        );
        Ok(())
    }
}

/// The name a series' person's voice is kept under: the series beside
/// their letter, since every series calls its people A to D.
fn kept_as(series: &str, person: &str) -> String {
    format!("{series} {person}")
}

/// The set's series, by name, each with its people by name.
fn series(set: &Path) -> Result<Vec<Series>, String> {
    let mut all = Vec::new();
    for folder in folders(set)? {
        let name = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut people: Vec<String> = listed(&folder.join("voices"))?
            .iter()
            .filter_map(|file| {
                let file = file.file_name()?.to_string_lossy().into_owned();
                file.strip_suffix(".ref").map(str::to_owned)
            })
            .collect();
        people.sort_unstable();
        let sides = score::read(&folder.join("sides"))?;
        all.push(Series {
            name,
            people,
            sides,
        });
    }
    if all.is_empty() {
        return Err(format!("{} holds no series", set.display()));
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(all)
}

fn listed(folder: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect())
}

fn folders(set: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    Ok(listed(set)?
        .into_iter()
        .filter(|path| path.is_dir())
        .collect())
}

/// What known.rs would keep of `person` of the series in `folder`, heard
/// alone as a call's far end.
fn alone(folder: &Path, person: &str, speaker: &mut Voices) -> Result<Option<Sound>, String> {
    let voices = folder.join("voices");
    let said = voices.join(format!("{person}.ref"));
    let reference =
        score::reference(&score::read(&said)?).map_err(|e| format!("{}: {e}", said.display()))?;
    let call = Meeting {
        name: person,
        mine: "",
        reference,
        sounds: [
            Vec::new(),
            score::sound(&voices.join(format!("{person}.wav")))?,
        ],
    };
    let (heard, _) = apart::cut(&call, speaker)?;
    Ok(known::alone(&heard))
}

/// A later `meeting` of `series` heard as a call: its far end's voices,
/// told apart as hear.rs tells a call's whose Meet says how many were on
/// it, and whose speech each holds.
fn call(series: &Series, meeting: &Meeting, speaker: &mut Voices) -> Result<Call, String> {
    let (heard, cuts) = apart::cut(meeting, speaker)?;
    let far: Vec<String> = series
        .people
        .iter()
        .filter(|person| person.as_str() != meeting.mine)
        .map(|person| kept_as(&series.name, person))
        .collect();
    let grouped = voices::group(&heard, Some(far.len()));
    let voices = grouped.iter().flatten().max().map_or(0, |most| most + 1);
    let sounds = (0..voices)
        .map(|voice| {
            Sound::of(
                heard
                    .iter()
                    .zip(&grouped)
                    .filter(|(piece, of)| piece.worded && **of == Some(voice))
                    .map(|(piece, _)| piece.embedding.as_slice()),
            )
        })
        .collect();
    let of: Vec<usize> = cuts.iter().map(|cut| cut.take).collect();
    let as_grouped: Vec<Option<usize>> = cuts
        .iter()
        .map(|cut| cut.heard.and_then(|at| grouped[at]))
        .collect();
    let voice_of = dictation::pieces::within_takes(&of, &as_grouped);
    let mut held: Vec<HashMap<String, usize>> = vec![HashMap::new(); voices];
    let mut speech = 0;
    for (cut, voice) in cuts.iter().zip(&voice_of) {
        speech += cut.speakers.values().sum::<usize>();
        if let Some(voice) = *voice {
            for (person, &samples) in &cut.speakers {
                *held[voice]
                    .entry(kept_as(&series.name, person))
                    .or_default() += samples;
            }
        }
    }
    Ok(Call {
        name: meeting.name.to_owned(),
        far,
        sounds,
        held,
        speech,
    })
}

/// `call`'s voices named from the voices `kept` and held to the
/// reference; and who each voice was taken to be beside whose speech it
/// holds, so a meeting naming little can be seen to.
fn name(call: &Call, kept: &[Kept]) -> (Names, String) {
    let present: Vec<&str> = call.far.iter().map(String::as_str).collect();
    let who = known::who(&call.sounds, kept, &present);
    let held: Vec<HashMap<&str, usize>> = call
        .held
        .iter()
        .map(|held| held.iter().map(|(name, &n)| (name.as_str(), n)).collect())
        .collect();
    let mut named = Names {
        speech: call.speech,
        ..Names::default()
    };
    for (who, held) in who.iter().zip(&held) {
        if let Some(name) = who {
            named.named += held.values().sum::<usize>();
            named.right += held.get(name).copied().unwrap_or(0);
        }
    }
    named.wrong = wrong(who.iter().copied(), &held);
    let voices: Vec<String> = who
        .iter()
        .zip(&held)
        .zip(&call.sounds)
        .enumerate()
        .map(|(at, ((who, held), sound))| {
            let taken = who.map_or_else(|| "has no name".to_owned(), |name| format!("is {name}"));
            let all: usize = held.values().sum();
            let mut people: Vec<(&str, usize)> = held.iter().map(|(n, &s)| (*n, s)).collect();
            people.sort_unstable();
            let holds: Vec<String> = people
                .iter()
                .map(|(name, samples)| {
                    format!("{name} {}", percent(crate::naming::tenths(*samples, all)))
                })
                .collect();
            format!(
                "Voice {} {taken}, {}, holding {}",
                at + 1,
                nearest(sound, kept),
                holds.join(", ")
            )
        })
        .collect();
    if voices.is_empty() {
        return (named, "no voices".to_owned());
    }
    (named, voices.join("; "))
}

/// How far `sound` is from the two kept voices nearest it, in words, so
/// a voice left unnamed can be seen to be far from everyone or between
/// two.
fn nearest(sound: &Sound, kept: &[Kept]) -> String {
    let mut near: Vec<(f32, &str)> = kept
        .iter()
        .filter_map(|person| Some((sound.apart(&person.sound)?, person.name.as_str())))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let said: Vec<String> = near
        .iter()
        .take(2)
        .map(|(apart, name)| format!("{apart:.2} from {name}"))
        .collect();
    if said.is_empty() {
        return format!("in {} pieces, with no voice kept", sound.pieces());
    }
    format!("in {} pieces, {}", sound.pieces(), said.join(" and "))
}

/// Every call named once for each person on its far end, with every
/// voice `kept` but theirs: what is named then, summed.
fn unkept(calls: &[Call], kept: &[Kept]) -> Names {
    let mut all = Names::default();
    for call in calls {
        for person in &call.far {
            let rest: Vec<Kept> = kept
                .iter()
                .filter(|one| one.name != *person)
                .cloned()
                .collect();
            let (named, voices) = name(call, &rest);
            if named.wrong > 0 {
                println!("{} with {person}'s voice not kept: {voices}", call.name);
            }
            all.add(named);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(embedding: &[f32], pieces: usize) -> Sound {
        Sound::of(std::iter::repeat_n(embedding, pieces))
    }

    /// A call of two voices that sound nothing alike, A's and B's, each
    /// holding a little of the other's speech.
    fn call() -> Call {
        let held = |most: &str, little: &str| {
            HashMap::from([(most.to_owned(), 90), (little.to_owned(), 10)])
        };
        Call {
            name: "call".to_owned(),
            far: vec!["A".to_owned(), "B".to_owned()],
            sounds: vec![sound(&[1.0, 0.0, 0.0], 40), sound(&[0.0, 1.0, 0.0], 40)],
            held: vec![held("A", "B"), held("B", "A")],
            speech: 250,
        }
    }

    fn kept(name: &str, embedding: &[f32]) -> Kept {
        Kept {
            name: name.to_owned(),
            sound: sound(embedding, 40),
        }
    }

    #[test]
    fn a_voice_kept_is_named_and_only_its_own_speech_under_the_name_is_right() {
        let book = [kept("A", &[1.0, 0.0, 0.0]), kept("B", &[0.0, 1.0, 0.0])];
        let (named, _) = name(&call(), &book);
        assert_eq!(
            (named.right, named.named, named.speech, named.wrong),
            (180, 200, 250, 0),
            "two voices kept weren't both named, or another's words under a name counted right"
        );
    }

    #[test]
    fn a_voice_kept_under_anothers_name_is_wrong() {
        let book = [kept("B", &[1.0, 0.0, 0.0]), kept("A", &[0.0, 1.0, 0.0])];
        let (named, _) = name(&call(), &book);
        assert_eq!(
            (named.right, named.wrong),
            (20, 2),
            "voices named for whoever holds a tenth of them weren't counted wrong"
        );
    }

    #[test]
    fn each_person_is_left_out_of_the_kept_voices_in_turn() {
        let book = [kept("A", &[1.0, 0.0, 0.0]), kept("B", &[0.0, 1.0, 0.0])];
        let all = unkept(&[call()], &book);
        assert_eq!(
            (all.right, all.named, all.speech, all.wrong),
            (180, 200, 500, 0),
            "a call of two wasn't named twice, once with each one's voice not kept and the \
             other's named"
        );
    }
}
