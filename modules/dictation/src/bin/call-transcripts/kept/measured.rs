//! How well call-transcripts names the far end's voices from voices kept
//! on earlier calls (mod.rs), measured on the series series.nix lays
//! out: each a run of meetings of the same people. A series' first
//! meeting gives each of its people alone, as a call with only them on it
//! would, and what mod.rs would keep of that far end is kept under
//! their name. Each later meeting is then heard as a call with everyone
//! there from its start, so who was in the Meet says nothing of who spoke
//! (presence.rs), its far end's voices are told apart as hear.rs tells a
//! call's whose Meet says how many were on it, and each voice is named as
//! mod.rs names it, held against every voice kept, of every series.
//!
//! Two numbers are kept, as naming.rs keeps them: of the far end's speech
//! in voices given a name, how much is that person's, and of the far
//! end's speech, how much is given a name. A voice given the name of
//! anyone but whoever holds most of it fails the check outright.
//!
//! Each meeting is then named again once for each person kept of its
//! far end, from their kept voice alone, as a call where everyone else
//! is on one for the first time, whose voices have no name to take, so
//! that any name they are given is another's. Every other person kept
//! can only stand between a voice and a name (mod.rs): a voice given a
//! name under any voices kept is given it under that person's alone. So
//! these are the runs a wrong name is likeliest in, and one voice wrongly
//! named in any of them fails the check too. They name no less than every
//! voice kept did, or that reasoning no longer holds of the rule, which
//! fails the check as well.
//!
//! In those runs the person kept is on the call, and where their own
//! voice is heard near their kept one the rule gives no other voice
//! their name whatever it sounds like. So each meeting is named once
//! more for each person kept who isn't on its far end, from their kept
//! voice alone, with them held to be on the call: someone in the Meet
//! who says nothing, beside voices that are all new. Every name given
//! there is wrong, and one fails the check.
//!
//! Each later meeting's far end is three people's, and it says of each
//! whether mod.rs would keep it as one person's all the same, as it
//! would for a call that held it to be: where one of them says nearly all
//! of it, nothing heard tells them from someone alone. That fails
//! nothing; it counts how often the rule would be wrong were it trusted
//! with a far end several share.
//!
//! It measures the rule where a voice is kept from one call, on headsets
//! in one room, days apart at most. A person on another microphone, a
//! voice kept years before, or two people on a call who sound more alike
//! than any two of these twelve may each be named less, or wrongly, and
//! nothing here measures them.

use std::collections::HashMap;
use std::path::Path;

use dictation::voices::{self, Heard, Voices};

use crate::apart::{self, Cut};
use crate::kept::{self, Kept, Largest, Sound};
use crate::naming::{Names, report, tenths, wrong};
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
    /// Whether mod.rs would keep its far end as one person's.
    as_one: bool,
}

/// Names the voices of each later meeting of each series in `set`, told
/// apart with the speaker model in `model`, from the voices kept of each
/// series' people alone; says how well for each and for the set; and
/// fails when the set names right less than `floors`' first, in tenths of
/// a percent, of what it names, or names less than its second of the
/// speech. It fails, whether or not `floors` are given, when any voice is
/// given a name not its own: with everyone's voice kept, with any one
/// voice kept of the call's own far end and no other, or with any one
/// kept of someone else, held to be on the call.
pub fn measure(model: &Path, set: &Path, floors: Option<(usize, usize)>) -> Result<(), String> {
    let mut speaker = Voices::load(model, None)?;
    let mut kept = Vec::new();
    let mut calls = Vec::new();
    for series in series(set)? {
        let folder = set.join(&series.name);
        for person in &series.people {
            let name = kept_as(&series.name, person);
            let Some(largest) = heard_alone(&folder, person, &mut speaker)? else {
                println!("{name}: not kept, no words were heard");
                continue;
            };
            let heard = format!(
                "its largest voice was heard in {} pieces and holds {} of the speech, the next {}",
                largest.sound.pieces(),
                percent(tenths(largest.holds, largest.of)),
                percent(tenths(largest.next, largest.of)),
            );
            match largest.alone() {
                Some(sound) => {
                    println!("{name}: kept; {heard}");
                    kept.push(Kept { name, sound });
                }
                None => println!("{name}: not kept; {heard}"),
            }
        }
        for meeting in &meetings(&folder, &series.sides)? {
            calls.push(call(&series, meeting, &mut speaker)?);
        }
    }
    let mut all = Names::default();
    for call in &calls {
        let (named, voices) = name(call, &kept, None);
        println!("{}: {voices}", call.name);
        println!("{}", report(&call.name, &named));
        if call.as_one {
            let people = call.far.len();
            println!(
                "{}: its far end, {people} people's, would be kept as one person's",
                call.name
            );
        }
        all.add(named);
    }
    println!("{}", report("all", &all));
    if all.speech == 0 {
        return Err(format!("{} has no far-end speech to name", set.display()));
    }
    println!(
        "far ends of several people that would be kept as one person's: {} of {}",
        calls.iter().filter(|call| call.as_one).count(),
        calls.len()
    );
    let one_kept = each_alone(&calls, &kept);
    println!("{}", report("with one kept voice at a time", &one_kept));
    let strangers = each_stranger(&calls, &kept);
    println!(
        "with one kept voice at a time of someone not on the call, held to be on it: {} voices \
         heard over {} runs",
        strangers.voices, strangers.runs
    );
    verdict(&all, &one_kept, strangers.wrong, floors)
}

/// What the measure comes to: an error where any voice was given a name
/// not its own, with every voice kept, as `all` counts, over the runs
/// with one kept voice at a time, as `one_kept` does, or over those with
/// a kept voice of someone not on the call, `strangers` of them, whether
/// or not `floors` are given; an error where the runs with one kept voice
/// at a time named less than every voice kept did, since they are then
/// not the runs a wrong name is likeliest in; then `all` held to
/// `floors`, where they are.
fn verdict(
    all: &Names,
    one_kept: &Names,
    strangers: usize,
    floors: Option<(usize, usize)>,
) -> Result<(), String> {
    let wrong = format!(
        "voices given the name of someone who isn't most of what they hold: {} with every \
         voice kept, {} over the runs with one kept voice at a time, and {strangers} over \
         the runs with a kept voice of someone not on the call",
        all.wrong, one_kept.wrong
    );
    if all.wrong + one_kept.wrong + strangers > 0 {
        return Err(wrong);
    }
    println!("{wrong}");
    if one_kept.named < all.named {
        return Err(format!(
            "the runs with one kept voice at a time named {} samples of speech and every \
             voice kept named {}, so a voice was named that its own person's kept voice \
             alone doesn't name, and those runs aren't where a wrong name is likeliest",
            one_kept.named, all.named
        ));
    }
    floors.map_or(Ok(()), |floors| all.within(floors))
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

/// The largest voice of `person` of the series in `folder`, heard alone
/// as a call's far end, which mod.rs keeps where it is the one voice
/// there; none where no words were heard.
fn heard_alone(
    folder: &Path,
    person: &str,
    speaker: &mut Voices,
) -> Result<Option<Largest>, String> {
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
    Ok(kept::largest(&heard))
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
    Ok(told_apart(meeting.name, &series.name, far, &heard, &cuts))
}

/// The call `name` of `series`, with `far` on its far end, as its pieces
/// `heard` and `cuts` tell it apart: how each voice sounds over its
/// worded pieces, and whose speech it holds, a piece grouped into no
/// voice taking the nearest voice of its take's as a call's lines do, and
/// the speech of one that takes none counted as the far end's all the
/// same; and whether mod.rs would keep the far end as one person's.
fn told_apart(name: &str, series: &str, far: Vec<String>, heard: &[Heard], cuts: &[Cut]) -> Call {
    let grouped = voices::group(heard, Some(far.len()));
    let sounds = kept::of_voices(heard, &grouped);
    let voices = sounds.len();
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
                *held[voice].entry(kept_as(series, person)).or_default() += samples;
            }
        }
    }
    Call {
        name: name.to_owned(),
        far,
        sounds,
        held,
        speech,
        as_one: kept::largest(heard).and_then(Largest::alone).is_some(),
    }
}

/// `call`'s voices named from the voices `kept` and held to the
/// reference, with `also` held to be on the call beside its far end,
/// where someone is; and who each voice was taken to be beside whose
/// speech it holds, so a meeting naming little can be seen to.
fn name(call: &Call, kept: &[Kept], also: Option<&str>) -> (Names, String) {
    let present: Vec<&str> = call.far.iter().map(String::as_str).chain(also).collect();
    let who = kept::who(&call.sounds, kept, &present);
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
                .map(|(name, samples)| format!("{name} {}", percent(tenths(*samples, all))))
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

/// Every call named once for each voice `kept` of someone on its far
/// end, from that voice alone, summed over the runs.
fn each_alone(calls: &[Call], kept: &[Kept]) -> Names {
    let mut all = Names::default();
    for call in calls {
        for one in kept.iter().filter(|one| call.far.contains(&one.name)) {
            let (named, voices) = name(call, std::slice::from_ref(one), None);
            if named.wrong > 0 {
                println!(
                    "{} with only {}'s voice kept: {voices}",
                    call.name, one.name
                );
            }
            all.add(named);
        }
    }
    all
}

/// What the runs with a stranger's kept voice came to: how many there
/// were, how many voices they heard against one, and how many of those
/// were given the stranger's name.
#[derive(Debug, Default, PartialEq, Eq)]
struct Strangers {
    runs: usize,
    voices: usize,
    wrong: usize,
}

/// Every call named once for each voice `kept` of someone not on its far
/// end, from that voice alone, with them held to be on the call, summed
/// over the runs. Whoever they are, they hold none of its far end's
/// speech, so each voice named is named wrongly.
fn each_stranger(calls: &[Call], kept: &[Kept]) -> Strangers {
    let mut all = Strangers::default();
    for call in calls {
        for one in kept.iter().filter(|one| !call.far.contains(&one.name)) {
            let (named, voices) = name(call, std::slice::from_ref(one), Some(one.name.as_str()));
            if named.wrong > 0 {
                println!(
                    "{} with only {}'s voice kept, who isn't on it: {voices}",
                    call.name, one.name
                );
            }
            all.runs += 1;
            all.voices += call.sounds.len();
            all.wrong += named.wrong;
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kept::tests::{kept, sound};

    const A: [f32; 3] = [1.0, 0.0, 0.0];
    const B: [f32; 3] = [0.0, 1.0, 0.0];
    const C: [f32; 3] = [0.0, 0.0, 1.0];

    /// An embedding `apart` from A's, and nearer B's than C's.
    fn from_a(apart: f32) -> [f32; 3] {
        let along = 1.0 - apart;
        [along, (1.0 - along * along).sqrt(), 0.0]
    }

    /// A call of three voices that sound nothing alike, A's, B's and C's,
    /// holding 100, 200 and 400 samples, a tenth of each another's, with
    /// 100 more in no voice.
    fn call() -> Call {
        let held = |most: &str, little: &str, samples: usize| {
            HashMap::from([
                (most.to_owned(), samples * 9 / 10),
                (little.to_owned(), samples / 10),
            ])
        };
        Call {
            name: "call".to_owned(),
            far: vec!["A".to_owned(), "B".to_owned(), "C".to_owned()],
            sounds: vec![sound(&A, 40), sound(&B, 40), sound(&C, 40)],
            held: vec![
                held("A", "B", 100),
                held("B", "C", 200),
                held("C", "A", 400),
            ],
            speech: 800,
            as_one: false,
        }
    }

    fn book() -> [Kept; 3] {
        [kept("A", &A), kept("B", &B), kept("C", &C)]
    }

    #[test]
    fn a_voice_kept_is_named_and_only_its_own_speech_under_the_name_is_right() {
        let (named, _) = name(&call(), &book(), None);
        assert_eq!(
            (named.right, named.named, named.speech, named.wrong),
            (630, 700, 800, 0),
            "three voices kept weren't each named, or another's words under a name counted right"
        );
    }

    #[test]
    fn a_voice_kept_under_anothers_name_is_wrong() {
        let book = [kept("B", &A), kept("C", &B), kept("A", &C)];
        let (named, _) = name(&call(), &book, None);
        assert_eq!(
            (named.right, named.wrong),
            (70, 3),
            "voices named for whoever holds a tenth of them weren't counted wrong"
        );
    }

    #[test]
    fn a_call_is_named_again_from_each_of_its_own_peoples_voices_alone() {
        let mut book = book().to_vec();
        book.push(kept("D", &from_a(0.15)));
        let (all, _) = name(&call(), &book, None);
        assert_eq!(
            all.named, 600,
            "A's voice was named though D's kept voice, D not on the call, is 0.15 from it"
        );
        let alone = each_alone(&[call()], &book);
        assert_eq!(
            (alone.right, alone.named, alone.speech, alone.wrong),
            (630, 700, 2400, 0),
            "the call wasn't named three times, once from each of its own people's kept voice \
             and nobody else's, that person's voice named each time"
        );
    }

    #[test]
    fn a_voice_given_the_name_of_the_only_one_kept_is_counted_wrong() {
        let theirs = from_a(0.3);
        let call = Call {
            name: "call".to_owned(),
            far: vec!["A".to_owned(), "B".to_owned()],
            sounds: vec![sound(&theirs, 40)],
            held: vec![HashMap::from([("B".to_owned(), 100)])],
            speech: 100,
            as_one: false,
        };
        let book = [kept("A", &A), kept("B", &theirs)];
        let (all, _) = name(&call, &book, None);
        assert_eq!(
            (all.right, all.wrong),
            (100, 0),
            "B's voice, at B's kept voice and 0.3 from A's, wasn't named B with both kept"
        );
        let alone = each_alone(&[call], &book);
        assert_eq!(
            (alone.right, alone.named, alone.wrong),
            (100, 200, 1),
            "B's voice, named A with only A's kept, wasn't counted as one wrong name"
        );
    }

    #[test]
    fn a_voice_given_the_name_of_someone_kept_who_isnt_on_the_call_is_counted_wrong() {
        // D's kept voice is 0.15 from A's voice and E's is far from all
        // three; neither is on the call, whose own three are kept too.
        let mut book = book().to_vec();
        book.push(kept("D", &from_a(0.15)));
        book.push(kept("E", &[-1.0, 0.0, 0.0]));
        assert_eq!(
            each_stranger(&[call()], &book),
            Strangers {
                runs: 2,
                voices: 6,
                wrong: 1
            },
            "the call wasn't named twice, once from each kept voice of someone not on it and \
             held to be, or A's voice, named D with only D's kept, wasn't one wrong name"
        );
        assert_eq!(
            each_stranger(&[call()], &book[..3]),
            Strangers::default(),
            "a call was named as from a stranger's kept voice with only its own people kept"
        );
    }

    #[test]
    fn a_wrong_name_fails_the_measure_with_floors_or_without() {
        let clean = Names {
            right: 90,
            named: 100,
            speech: 200,
            wrong: 0,
        };
        let wrong = Names { wrong: 1, ..clean };
        assert_eq!(
            verdict(&clean, &clean, 0, None),
            Ok(()),
            "a measure with no voice named wrongly failed with no floors to hold it to"
        );
        for (all, alone, strangers) in [
            (&wrong, &clean, 0),
            (&clean, &wrong, 0),
            (&clean, &clean, 1),
        ] {
            for floors in [None, Some((0, 0))] {
                assert!(
                    verdict(all, alone, strangers, floors).is_err(),
                    "a voice named wrongly, of {} with every voice kept, {} with one at a time \
                     and {strangers} with a stranger's, passed with floors {floors:?}",
                    all.wrong,
                    alone.wrong
                );
            }
        }
        assert!(
            verdict(&clean, &clean, 0, Some((901, 0))).is_err(),
            "90.0% named right passed a floor of 90.1%"
        );
        assert!(
            verdict(&clean, &clean, 0, Some((900, 501))).is_err(),
            "50.0% of the speech named passed a floor of 50.1%"
        );
        assert_eq!(
            verdict(&clean, &clean, 0, Some((900, 500))),
            Ok(()),
            "90.0% named right and 50.0% named failed floors of as much"
        );
        let less = Names { named: 99, ..clean };
        assert!(
            verdict(&clean, &less, 0, None).is_err(),
            "the runs with one kept voice at a time named less than every voice kept did, \
             and the measure passed as though a wrong name were likeliest in them"
        );
    }

    fn heard(embedding: &[f32], worded: bool) -> Heard {
        Heard {
            embedding: embedding.to_vec(),
            samples: 10,
            worded,
        }
    }

    fn cut(take: usize, heard: Option<usize>, speakers: &[(&str, usize)]) -> Cut {
        Cut {
            take,
            start: take * 10,
            samples: 10,
            heard,
            speakers: speakers
                .iter()
                .map(|&(person, samples)| (person.to_owned(), samples))
                .collect(),
        }
    }

    #[test]
    fn a_calls_voices_hold_the_speech_of_their_takes_and_sound_as_their_worded_pieces() {
        // Twelve takes of A's; twelve of B's, whose first has A talking over
        // it and whose last ends in a piece too short to embed, which is
        // B's voice as the rest of its take is; one of A's with no words
        // heard in it; one too short to embed, which is no voice's; and
        // four of C's, a third voice where the far end is held to be two
        // people's, which is no voice either.
        let mut pieces: Vec<Heard> = (0..12).map(|_| heard(&A, true)).collect();
        pieces.extend((0..12).map(|_| heard(&B, true)));
        pieces.push(heard(&A, false));
        pieces.extend((0..4).map(|_| heard(&C, true)));
        let mut cuts: Vec<Cut> = (0..12).map(|at| cut(at, Some(at), &[("A", 10)])).collect();
        cuts.push(cut(12, Some(12), &[("B", 6), ("A", 4)]));
        cuts.extend((13..24).map(|at| cut(at, Some(at), &[("B", 10)])));
        cuts.push(cut(23, None, &[("A", 5)]));
        cuts.push(cut(24, Some(24), &[]));
        cuts.push(cut(25, None, &[("A", 5)]));
        cuts.extend((26..30).map(|at| cut(at, Some(at - 1), &[("C", 10)])));
        let far = vec!["S A".to_owned(), "S B".to_owned()];
        let call = told_apart("call", "S", far, &pieces, &cuts);
        let pieces_of: Vec<usize> = call.sounds.iter().map(Sound::pieces).collect();
        assert_eq!(
            pieces_of,
            [12, 12],
            "a voice's sound wasn't of its twelve worded pieces alone"
        );
        assert_eq!(
            call.held,
            [
                HashMap::from([("S A".to_owned(), 120)]),
                HashMap::from([("S B".to_owned(), 116), ("S A".to_owned(), 9)]),
            ],
            "a voice didn't hold the speech of its takes, by the names voices are kept under, \
             or a third was told apart where two people are on the far end"
        );
        assert_eq!(
            call.speech, 290,
            "speech in a take given no voice wasn't counted as the far end's"
        );
        assert!(
            !call.as_one,
            "a far end of three voices, none holding half of it, would be kept as one person's"
        );
    }
}
