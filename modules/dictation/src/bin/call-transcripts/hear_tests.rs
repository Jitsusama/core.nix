//! The cases of hearing a call, kept beside `hear` so they reach its
//! private parts. Long because it is only cases, each pinning one step of
//! hearing a call: a take's pieces and words, its voices and its names.

use std::path::PathBuf;

use super::*;
use crate::book::Book;
use crate::kept::store::tests::keeps;
use crate::meet::Seen;
use crate::meeting::Known;

const SECOND: usize = 16_000;

fn line(side: Side, at: usize, voice: Option<usize>) -> Line {
    Line {
        side,
        start: at * SECOND,
        end: (at + 5) * SECOND,
        text: "Said.".to_owned(),
        voice,
        name: None,
    }
}

const ADA: [f32; 2] = [1.0, 0.0];
const BO: [f32; 2] = [0.0, 1.0];

/// Hears each take into `writing`, one piece of 5 s, a line of theirs
/// with a word at its start for each said, each 5 s on by how many lines
/// there are, and never before the last line ends.
fn hear_takes(writing: &mut Writing, takes: &[([f32; 2], bool)]) {
    for &(voice, said) in takes {
        let at = writing.lines.len();
        let line_at = said.then_some(at);
        let after = writing.lines.iter().map(|line| line.end).max().unwrap_or(0);
        let start = ((20 + 5 * at) * SECOND).max(after);
        let words = if said {
            vec![word("Said.", start)]
        } else {
            Vec::new()
        };
        writing.heard(line_at, &words, vec![(voice.to_vec(), start, 5 * SECOND)]);
        if said {
            writing.lines.push(Line {
                start,
                end: start + 5 * SECOND,
                ..line(Side::Theirs, 0, None)
            });
            writing.words.insert(at, words);
        }
    }
}

/// A call heard in one sitting: Ada, Bo, Joel, Ada again, a take of
/// Bo's Parakeet heard no words in, and Bo again.
fn sitting(earlier: Vec<Line>, whole: bool) -> Writing {
    let mut writing = Writing {
        lines: earlier,
        whole,
        ..Writing::default()
    };
    hear_takes(&mut writing, &[(ADA, true), (BO, true)]);
    writing.lines.push(line(Side::Mine, 10, None));
    hear_takes(&mut writing, &[(ADA, true), (BO, false), (BO, true)]);
    writing
}

fn voices(writing: &Writing) -> Vec<Option<usize>> {
    writing.lines.iter().map(|line| line.voice).collect()
}

#[test]
fn each_line_heard_is_given_its_takes_voice() {
    let mut writing = sitting(Vec::new(), true);
    give_voices(&mut writing, None);
    assert_eq!(
        voices(&writing),
        [Some(0), Some(1), None, Some(0), Some(1)],
        "Ada's and Bo's lines weren't given their own voices, or Joel's was given one"
    );
}

/// A take whose embedding is `degrees` round from the first axis.
fn at(degrees: f32) -> [f32; 2] {
    let radians = degrees.to_radians();
    [radians.cos(), radians.sin()]
}

#[test]
fn a_take_with_no_words_helps_tell_the_voices_apart() {
    // Ada's two lines are 0.62 apart, too far to be one voice alone,
    // but a take of hers between them with no words is 0.17 from
    // each, and joined to one it brings the other within 0.6.
    let (first, between, second, bo) = (at(0.0), at(33.8), at(67.67), at(180.0));
    let mut helped = Writing::default();
    hear_takes(
        &mut helped,
        &[(first, true), (between, false), (second, true), (bo, true)],
    );
    give_voices(&mut helped, None);
    let mut unhelped = Writing::default();
    hear_takes(&mut unhelped, &[(first, true), (second, true), (bo, true)]);
    give_voices(&mut unhelped, None);
    assert_eq!(
        voices(&helped),
        [Some(0), Some(0), Some(1)],
        "Ada's lines weren't one voice with her wordless take between them"
    );
    assert_eq!(
        voices(&unhelped),
        [Some(0), Some(1), Some(2)],
        "Ada's lines were one voice without the wordless take, so it proved nothing"
    );
}

fn word(text: &str, at: usize) -> Word {
    Word {
        text: text.to_owned(),
        at,
        level: 0.0,
    }
}

/// A call of Ada's line, Bo's, and a take of 6 s, 40 s in, its first
/// piece Ada's and its second Bo's, heard as the daemon hears them.
fn ada_into_bo() -> Writing {
    let mut writing = Writing {
        whole: true,
        ..Writing::default()
    };
    hear_takes(&mut writing, &[(ADA, true), (BO, true)]);
    hear_take(
        &mut writing,
        40,
        &[ADA, BO],
        &[("Done.", 1), ("Not", 4), ("yet.", 5)],
    );
    writing
}

/// Hears a take into `writing` `at` seconds into the call, a 3 s piece
/// in each of `voices`, its line spelling `said`, each word that many
/// seconds into the take.
fn hear_take(writing: &mut Writing, at: usize, voices: &[[f32; 2]], said: &[(&str, usize)]) {
    let start = at * SECOND;
    let index = writing.lines.len();
    let words: Vec<Word> = said
        .iter()
        .map(|&(text, from)| word(text, start + from * SECOND))
        .collect();
    let pieces = voices
        .iter()
        .enumerate()
        .map(|(i, voice)| (voice.to_vec(), start + 3 * i * SECOND, 3 * SECOND))
        .collect();
    writing.heard(Some(index), &words, pieces);
    let text: Vec<&str> = said.iter().map(|&(text, _)| text).collect();
    writing.lines.push(Line {
        start,
        end: start + 3 * voices.len() * SECOND,
        text: text.join(" "),
        ..line(Side::Theirs, at, None)
    });
    writing.words.insert(index, words);
}

fn said_by(writing: &Writing) -> Vec<(&str, Option<usize>)> {
    writing
        .lines
        .iter()
        .map(|line| (line.text.as_str(), line.voice))
        .collect()
}

#[test]
fn a_take_that_runs_from_one_voice_into_another_is_split_between_them() {
    let mut writing = ada_into_bo();
    give_voices(&mut writing, None);
    let start = 40 * SECOND;
    let lines = said_by(&writing);
    assert_eq!(
        lines,
        [
            ("Said.", Some(0)),
            ("Said.", Some(1)),
            ("Done.", Some(0)),
            ("Not yet.", Some(1)),
        ],
        "the take running from Ada into Bo wasn't split between their voices"
    );
    assert_eq!(
        writing.lines[3].start,
        start + 3 * SECOND,
        "Bo's part doesn't start where his piece does, so the Meet names it by the wrong time"
    );
}

/// A take of 9 s, 40 s in, Ada's for two pieces and Bo's for the last,
/// heard after one take of each.
fn ada_then_bo() -> Writing {
    let mut writing = Writing {
        whole: true,
        ..Writing::default()
    };
    hear_takes(&mut writing, &[(ADA, true), (BO, true)]);
    let timed = [
        ("We", 0),
        ("could", 1),
        ("ship", 2),
        ("it", 3),
        ("today.", 4),
        ("Not", 6),
        ("yet.", 7),
    ];
    hear_take(&mut writing, 40, &[ADA, ADA, BO], &timed);
    writing
}

/// What of Joel's side is written once the others' echo is left out,
/// built on the calls above.
#[path = "hear_echo_tests.rs"]
mod echoes;

#[test]
fn a_takes_pieces_are_timed_from_the_call_and_a_failing_one_left_out() {
    // A 13 s take 40 s in: pieces of 3, 3, 3 and 4 s, two failing apart.
    let samples = vec![0.0; 13 * SECOND];
    let mut tried = 0;
    let (embedded, failed) = embed_take(40 * SECOND, &samples, |_| {
        tried += 1;
        match tried {
            2 => Err("refused".to_owned()),
            3 => Err("busy".to_owned()),
            _ => Ok(Some(ADA.to_vec())),
        }
    });
    let timed: Vec<(usize, usize)> = embedded
        .iter()
        .map(|&(_, at, samples)| (at / SECOND, samples / SECOND))
        .collect();
    assert_eq!(
        timed,
        [(40, 3), (49, 4)],
        "the pieces kept weren't timed from the call's start, or the failing ones weren't left out"
    );
    assert_eq!(
        failed.as_deref(),
        Some("2 of 4 pieces' voice not heard: refused"),
        "the take's failures weren't told in one line with the first one's reason"
    );
    let (_, none) = embed_take(40 * SECOND, &samples, |_| Ok(None));
    assert_eq!(
        none, None,
        "a take with no failing piece was told as failing"
    );
}

#[test]
fn a_piece_is_worded_only_where_a_word_was_said_in_it() {
    let mut writing = Writing::default();
    hear_take(&mut writing, 40, &[ADA, ADA, ADA], &[("Done.", 1)]);
    let worded: Vec<bool> = writing.heard.iter().map(|heard| heard.worded).collect();
    assert_eq!(
        worded,
        [true, false, false],
        "a piece no word was said in counted as speech"
    );
}

#[test]
fn a_piece_of_a_take_with_no_line_is_never_worded() {
    // A take of only hesitation: its words tidied to none, so no line.
    let mut writing = Writing::default();
    let start = 40 * SECOND;
    writing.heard(
        None,
        &[word("Um.", start)],
        vec![(ADA.to_vec(), start, 3 * SECOND)],
    );
    assert!(
        !writing.heard[0].worded,
        "a take of only hesitation counted as speech"
    );
}

#[test]
fn a_piece_of_only_hesitation_in_a_take_with_a_line_isnt_worded() {
    // Bo's backchannel in Ada's take is never a line of its own, since
    // splitting folds a run of hesitation into its neighbour, so it
    // mustn't count toward Bo's being a voice either.
    let mut writing = Writing::default();
    let start = 40 * SECOND;
    let said = [
        word("Ship", start),
        word("it.", start + SECOND),
        word("Mm-hmm.", start + 3 * SECOND),
    ];
    let pieces = vec![
        (ADA.to_vec(), start, 3 * SECOND),
        (BO.to_vec(), start + 3 * SECOND, 3 * SECOND),
    ];
    writing.heard(Some(0), &said, pieces);
    let worded: Vec<bool> = writing.heard.iter().map(|heard| heard.worded).collect();
    assert_eq!(
        worded,
        [true, false],
        "a piece holding only hesitation counted as speech"
    );
}

#[test]
fn a_piece_holding_only_the_end_of_a_note_isnt_worded() {
    // A note Parakeet writes across the cut between two pieces stays
    // whole with the run it opened in when the take is split, so its end
    // is never a line of its own, and mustn't count toward Bo's being a
    // voice either.
    let mut writing = Writing::default();
    let start = 40 * SECOND;
    let said = [
        word("Fine.", start),
        word("(wind", start + 2 * SECOND),
        word("blowing)", start + 3 * SECOND),
    ];
    let pieces = vec![
        (ADA.to_vec(), start, 3 * SECOND),
        (BO.to_vec(), start + 3 * SECOND, 3 * SECOND),
    ];
    writing.heard(Some(0), &said, pieces);
    let worded: Vec<bool> = writing.heard.iter().map(|heard| heard.worded).collect();
    assert_eq!(
        worded,
        [true, false],
        "a piece holding only the end of a note counted as speech"
    );
}

#[test]
fn words_in_a_piece_left_unembedded_word_the_piece_before() {
    // Splitting gives the words of a piece the speaker model left out to
    // the run before it, so they count toward that piece's voice here
    // too, or the two would disagree about who spoke.
    let mut writing = Writing::default();
    let start = 40 * SECOND;
    let said = [
        word("Mm.", start),
        word("Not", start + 4 * SECOND),
        word("yet.", start + 5 * SECOND),
    ];
    let pieces = vec![
        (ADA.to_vec(), start, 3 * SECOND),
        (BO.to_vec(), start + 6 * SECOND, 3 * SECOND),
    ];
    writing.heard(Some(0), &said, pieces);
    let worded: Vec<bool> = writing.heard.iter().map(|heard| heard.worded).collect();
    assert_eq!(
        worded,
        [true, false],
        "words in a piece left unembedded didn't word the piece before"
    );
}

#[test]
fn a_piece_in_no_voice_takes_its_takes_voice_and_stays_in_its_line() {
    let mut writing = Writing {
        whole: true,
        ..Writing::default()
    };
    let both = [(ADA, true), (BO, true)];
    hear_takes(&mut writing, &[both, both, both].concat());
    // A sound like no one's, too little of the call to be a voice, in the
    // middle of a take of Ada's.
    let odd = [-0.7, -0.7];
    let timed = [
        ("We", 0),
        ("could", 1),
        ("ship", 4),
        ("it", 5),
        ("today.", 7),
    ];
    hear_take(&mut writing, 60, &[ADA, odd, ADA], &timed);
    give_voices(&mut writing, None);
    let ada = writing.lines[0].voice;
    assert!(ada.is_some(), "Ada's takes weren't given a voice");
    assert_eq!(
        said_by(&writing).last(),
        Some(&("We could ship it today.", ada)),
        "a piece grouped into no voice cut Ada's line, or took it from her"
    );
}

#[test]
fn a_call_taken_up_after_a_restart_splits_only_the_lines_heard_since() {
    // Read back from the file before any was told apart: no pieces, no
    // voices.
    let earlier = vec![
        line(Side::Theirs, 0, None),
        line(Side::Mine, 5, None),
        line(Side::Theirs, 10, None),
    ];
    let mut writing = sitting(earlier.clone(), false);
    hear_take(
        &mut writing,
        80,
        &[ADA, BO],
        &[("Done.", 1), ("Not", 4), ("yet.", 5)],
    );
    give_voices(&mut writing, None);
    assert_eq!(
        writing.lines[..3],
        earlier[..],
        "a line read back was changed"
    );
    let ada = writing.lines[3].voice;
    let bo = writing.lines[4].voice;
    let tail: Vec<(&str, Option<usize>)> = said_by(&writing).split_off(writing.lines.len() - 2);
    assert_eq!(
        tail,
        [("Done.", ada), ("Not yet.", bo)],
        "the take heard since the restart wasn't split between Ada and Bo"
    );
    let of: Vec<Option<usize>> = writing.pieces.iter().map(|piece| piece.line).collect();
    let last = writing.lines.len();
    assert_eq!(
        of[of.len() - 2..],
        [Some(last - 2), Some(last - 1)],
        "the split take's pieces don't say which lines they're of"
    );
}

#[test]
fn a_call_rejoined_after_a_split_numbers_its_new_lines_past_it() {
    let mut writing = ada_into_bo();
    give_voices(&mut writing, None);
    hear_takes(&mut writing, &[(ADA, true)]);
    give_voices(&mut writing, None);
    assert_eq!(
        said_by(&writing),
        [
            ("Said.", Some(0)),
            ("Said.", Some(1)),
            ("Done.", Some(0)),
            ("Not yet.", Some(1)),
            ("Said.", Some(0)),
        ],
        "a take heard after a rejoin wasn't given its own voice past the split"
    );
    let lines_of: Vec<Option<usize>> = writing.pieces.iter().map(|piece| piece.line).collect();
    assert_eq!(
        lines_of,
        [Some(0), Some(1), Some(2), Some(3), Some(4)],
        "the pieces don't say which lines they're of after the rejoin"
    );
    let mut keys: Vec<usize> = writing.words.keys().copied().collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [0, 1, 2, 3, 4],
        "the words aren't kept by their lines"
    );
}

/// A take heard as scripted: these words, given once, and a failure for
/// a take after it.
struct Scripted {
    words: Option<Vec<Word>>,
}

/// What's `heard`, with timings no case reads, or a failure if nothing.
fn took<T>(heard: Option<T>) -> Result<(T, Timings), String> {
    let took = Timings {
        mel: Duration::ZERO,
        encoder: Duration::ZERO,
        decoder: Duration::ZERO,
        tokens: 0,
    };
    Ok((heard.ok_or("the encoder failed")?, took))
}

impl Hears for Scripted {
    fn words(&mut self, _: &[f32]) -> Result<(Vec<Word>, Timings), String> {
        took(self.words.take())
    }

    fn device(&self) -> &'static str {
        "CPU"
    }
}

#[test]
fn a_takes_words_find_the_pieces_they_were_said_in() {
    // Parakeet times a take's words from the take's start and its pieces
    // are timed from the call's, so words left unmoved 40 s in would all
    // fall in the take's first piece, and a later voice would get none.
    let start = 40 * SECOND;
    let said = vec![word("Not", 0), word("yet.", 4 * SECOND)];
    let mut scripted = Scripted { words: Some(said) };
    let (text, words) = transcribe_take(&mut scripted, start, &[]).unwrap();
    assert_eq!(
        text.as_deref(),
        Some("Not yet."),
        "the words didn't spell the take"
    );
    assert_eq!(
        words,
        [word("Not", 40 * SECOND), word("yet.", 44 * SECOND)],
        "a word wasn't moved by where its take starts in the call"
    );
    let mut writing = Writing::default();
    let pieces = vec![
        (ADA.to_vec(), start, 3 * SECOND),
        (BO.to_vec(), start + 3 * SECOND, 3 * SECOND),
    ];
    writing.heard(Some(0), &words, pieces);
    let worded: Vec<bool> = writing.heard.iter().map(|heard| heard.worded).collect();
    assert_eq!(
        worded,
        [true, true],
        "a piece didn't find the word said in it"
    );
}

#[test]
fn a_take_that_isnt_heard_says_why() {
    // Either side's take is heard by its words, so one case holds both;
    // the daemon leaves the take out (the next case).
    let mut failing = Scripted { words: None };
    assert_eq!(
        transcribe_take(&mut failing, 40 * SECOND, &[]),
        Err("the encoder failed".to_owned()),
        "a take that wasn't heard didn't say why"
    );
}

/// Hears `takes` takes as the daemon does, through its own steps: a model
/// loaded when none is kept and no failed load is being waited out, the
/// next of `models` each time, none being a load that fails, and let go
/// by how its take went. Which takes were heard, and those a load was
/// tried for.
fn heard_through(takes: usize, models: Vec<Option<Scripted>>) -> (Vec<bool>, Vec<usize>) {
    let (mut speech, mut loads, mut tried) = (None, Loads::default(), Vec::new());
    let mut models = models.into_iter();
    let heard = (0..takes)
        .map(|take| {
            let load = || {
                tried.push(take);
                let why = "The speech model didn't load: the device was lost";
                models.next().flatten().ok_or_else(|| why.to_owned())
            };
            let Ok(hears) = loads.model(&mut speech, load) else {
                return false;
            };
            let (_, failed) = heard_or_left_out(transcribe_take(hears, 0, &[]));
            loads.after(&mut speech, failed.as_deref());
            failed.is_none()
        })
        .collect();
    (heard, tried)
}

/// A model that loads, hears its first take and fails every one after,
/// as on a device lost once it's heard.
fn lost() -> Scripted {
    Scripted {
        words: Some(vec![word("Yes.", 0)]),
    }
}

/// A model that loads broken, failing every take.
fn broken() -> Scripted {
    Scripted { words: None }
}

/// A model that doesn't load.
const REFUSED: Option<Scripted> = None;

#[test]
fn a_model_that_heard_and_then_fails_is_loaded_afresh() {
    // A lost device fails every take its model is given until it's let
    // go, so a model that heard a take and then failed is loaded again
    // for the next, which hears; it's loaded once more, not on every take.
    assert_eq!(
        heard_through(3, vec![Some(lost()), Some(lost())]),
        (vec![true, false, true], vec![0, 2]),
        "a model that failed after hearing wasn't loaded afresh once"
    );
}

#[test]
fn a_model_loaded_afresh_that_fails_is_waited_out_then_loaded_again() {
    // Kept, a model loaded afresh that fails its first take would be
    // given every take after it, to fail each: it's let go, and loaded
    // again a take later, which hears.
    assert_eq!(
        heard_through(5, vec![Some(lost()), Some(broken()), Some(lost())]),
        (vec![true, false, false, false, true], vec![0, 2, 4]),
        "a model loaded afresh that failed its first take was kept, or loaded again at once"
    );
}

#[test]
fn a_load_that_fails_is_tried_again_only_after_a_wait() {
    // With no model kept, every take of either side would load it again
    // on the hear thread, the takes backing up behind each load: once a
    // load fails, the next take is waited out, and the one after loads.
    assert_eq!(
        heard_through(5, vec![Some(lost()), REFUSED, Some(lost())]),
        (vec![true, false, false, false, true], vec![0, 2, 4]),
        "a load that failed was tried again at once, or never"
    );
}

#[test]
fn a_load_that_keeps_failing_is_waited_out_longer_to_a_bound() {
    // Each load in a row that fails is waited out twice as long as the
    // one before, to at most 16 takes, so a device that comes back is
    // heard again within the call; a model broken from its load is
    // waited out as one that doesn't load is.
    let broken_from_load = (0..60).map(|_| Some(broken())).collect();
    let refused = (0..60).map(|_| REFUSED).collect();
    for (models, kind) in [(broken_from_load, "broken"), (refused, "refused")] {
        let (heard, tried) = heard_through(60, models);
        assert_eq!(
            tried,
            [0, 2, 5, 10, 19, 36, 53],
            "a load that kept failing, {kind}, wasn't waited out by 1, 2, 4, 8, then 16 takes"
        );
        assert!(heard.iter().all(|&heard| !heard), "a {kind} model heard");
    }
}

#[test]
fn a_model_that_hears_again_is_waited_out_as_little_as_ever() {
    // A take heard ends the run of loads that failed, so the next that
    // fails is waited out for one take, not longer than the last.
    let models = vec![REFUSED, REFUSED, Some(lost()), REFUSED, Some(lost())];
    let (heard, tried) = heard_through(10, models);
    assert_eq!(
        tried,
        [0, 2, 5, 7, 9],
        "a load that failed after a take was heard was waited out as long as before it"
    );
    let heard: Vec<usize> = (0..heard.len()).filter(|&take| heard[take]).collect();
    assert_eq!(
        heard,
        [5, 9],
        "a take other than those of a model loaded once a load's wait was out was heard"
    );
}

#[test]
fn the_daemon_leaves_out_a_take_that_isnt_heard() {
    // One take not heard mustn't end the call or stop its thread: the
    // daemon goes on with no line and no words, as for a take of silence.
    let failed = || Err("the encoder failed".to_owned());
    assert_eq!(
        heard_or_left_out(failed()),
        ((None, Vec::new()), Some("the encoder failed".to_owned())),
        "a take that wasn't heard wasn't left out, with why"
    );
    let heard = || (Some("Not yet.".to_owned()), vec![word("Not", 40 * SECOND)]);
    assert_eq!(
        heard_or_left_out(Ok(heard())),
        (heard(), None),
        "what was heard of a take wasn't kept, or was taken for a failure"
    );
}

#[test]
fn a_call_is_told_once_whichever_failure_comes_first() {
    // A model failing on every take of theirs would raise a notice a
    // take, so a call's first failure is told and the rest aren't, its
    // model not loading or failing on part of it alike; another call's
    // first still is.
    let mut told = HashSet::new();
    let load = || notices::not_transcribed("Standup", "The speech model didn't load: x");
    let part = || notices::not_all_heard("Standup", "the encoder failed");
    let heading = |notice: Option<Notice>| notice.map(|notice| notice.heading);
    assert_eq!(
        heading(told_once(&mut told, "call", load)),
        Some("Standup Couldn't Be Transcribed".to_owned()),
        "the call's first failure wasn't told"
    );
    assert_eq!(
        heading(told_once(&mut told, "call", part)),
        None,
        "a call told its model didn't load was told again of part not heard"
    );
    assert_eq!(
        heading(told_once(&mut told, "another", part)),
        Some("Part of Standup Wasn't Heard".to_owned()),
        "another call wasn't told, since this one was"
    );
    assert_eq!(
        heading(told_once(&mut told, "another", load)),
        None,
        "a call told part wasn't heard was told again its model didn't load"
    );
}

#[test]
fn a_model_not_loading_once_a_call_has_lines_says_part_wasnt_heard() {
    // A call with lines written was transcribed in part, so its model not
    // loading, as after a lost device, leaves only part of it unheard;
    // a call with no line yet is the one that couldn't be transcribed.
    let why = "The speech model didn't load: the device was lost";
    let none = not_loaded("Standup", why, false);
    assert_eq!(
        none.heading, "Standup Couldn't Be Transcribed",
        "a call with no line yet wasn't said to be not transcribed"
    );
    let some = not_loaded("Standup", why, true);
    assert_eq!(
        some.heading, "Part of Standup Wasn't Heard",
        "a call with lines written was said to be not transcribed at all"
    );
    // The reason already says the speech model didn't load, so it's
    // said once, not after a line that it failed on part of it.
    assert_eq!(
        some.body, why,
        "the notice didn't say once that the model didn't load"
    );
}

#[test]
fn a_transcript_says_what_wasnt_heard() {
    // Once the notice is gone, the file is all that says a call's
    // transcript is missing part of it, so it says so, ahead of the
    // record's note and its lines.
    let mut writing = Writing {
        lines: vec![line(Side::Mine, 10, None)],
        ..Writing::default()
    };
    let said = transcript_of(&writing, "Joel", None, Some("Invited: Ada and Bo."));
    assert_eq!(Unheard::read(said.as_str()), None, "all of it was heard");
    writing.unheard = Some(unheard::and(None, 750 * SECOND));
    writing.unheard = Some(unheard::and(writing.unheard, 80 * SECOND));
    let said = transcript_of(&writing, "Joel", None, Some("Invited: Ada and Bo."));
    let unheard = Unheard {
        stretches: 2,
        first: 80 * SECOND,
    };
    assert_eq!(
        Unheard::read(said.as_str()),
        Some(unheard),
        "the transcript doesn't say what wasn't heard: {said}"
    );
    // The summary carries only what comes before the first line, so the
    // note is said ahead of it.
    let at = |text: &str| said.find(text);
    let (note, invited, first) = (
        at(&unheard.note()),
        at("Invited: Ada and Bo."),
        at("**Joel**, 0:10: Said."),
    );
    assert!(
        note.is_some() && note < invited && invited < first,
        "what wasn't heard isn't said ahead of the note and the lines: {said}"
    );
}

#[test]
fn a_take_not_heard_is_written_down_at_once_and_read_back_after_a_restart() {
    // After a lost device every take may fail, so none is heard again
    // to write the file: each take not heard writes it, and a restart
    // reads its count back from the Transcript section alone, not from
    // a summary that quotes the note.
    let folder = tempfile::tempdir().unwrap();
    let book = Shared::new(Book::default());
    let quoted = Unheard {
        stretches: 9,
        first: SECOND,
    };
    book.lock().put(Record {
        folder: folder.path().to_path_buf(),
        summary: Some(quoted.note()),
        ..record(&[], None)
    });
    let mut writing = Writing {
        lines: vec![line(Side::Mine, 10, None)],
        ..Writing::default()
    };
    let mut told = HashSet::new();
    let part = || notices::not_all_heard("Planning", "the encoder failed");
    let mut lose = |at: usize| {
        let take = at..at + SECOND;
        not_heard(
            &book,
            "call:e1",
            &mut writing,
            "Joel",
            take,
            &mut told,
            part,
        )
    };
    let first = lose(80 * SECOND).map(|notice| notice.heading);
    let read_back = || resumed(&book, "call:e1", "Joel").unheard;
    let unheard = |stretches| {
        Some(Unheard {
            stretches,
            first: 80 * SECOND,
        })
    };
    assert_eq!(
        first.as_deref(),
        Some("Part of Planning Wasn't Heard"),
        "the call's first take not heard wasn't told"
    );
    assert_eq!(
        read_back(),
        unheard(1),
        "a take not heard wasn't written down before the next line was heard"
    );
    assert!(
        lose(90 * SECOND).is_none(),
        "a call was told twice of part not heard"
    );
    assert_eq!(
        read_back(),
        unheard(2),
        "a restart didn't read back how much wasn't heard"
    );
}

#[test]
fn takes_of_both_sides_not_heard_over_one_stretch_count_once() {
    // Both sides are recorded at once, so when the model fails on a take
    // of Joel's and one of theirs said over it, one stretch of the call
    // wasn't heard, not two, however the takes overlap or come late; a
    // take past them is another.
    let folder = tempfile::tempdir().unwrap();
    let book = Shared::new(Book::default());
    book.lock().put(Record {
        folder: folder.path().to_path_buf(),
        ..record(&[], None)
    });
    let mut writing = Writing::default();
    let mut told = HashSet::new();
    let part = || notices::not_all_heard("Planning", "the encoder failed");
    // What's counted not heard of the call once `take` isn't heard too.
    let mut lose = |take: Range<usize>| {
        let _ = not_heard(
            &book,
            "call:e1",
            &mut writing,
            "Joel",
            take,
            &mut told,
            part,
        );
        writing.unheard
    };
    let one = Some(Unheard {
        stretches: 1,
        first: 40 * SECOND,
    });
    assert_eq!(
        lose(40 * SECOND..50 * SECOND),
        one,
        "a take not heard wasn't counted"
    );
    assert_eq!(
        lose(45 * SECOND..55 * SECOND),
        one,
        "a take of each side over one stretch was counted as two stretches"
    );
    assert_eq!(
        lose(51 * SECOND..54 * SECOND),
        one,
        "a take within what a later take stretched the stretch by was counted as another"
    );
    assert_eq!(
        lose(38 * SECOND..50 * SECOND),
        Some(Unheard {
            stretches: 1,
            first: 38 * SECOND,
        }),
        "a take of the other side starting before the stretch didn't move its start back"
    );
    assert_eq!(
        lose(20 * SECOND..30 * SECOND).map(|unheard| unheard.stretches),
        Some(1),
        "a take given late, wholly before the stretch, was counted"
    );
    assert_eq!(
        lose(55 * SECOND..60 * SECOND).map(|unheard| unheard.stretches),
        Some(2),
        "a take past the stretch counted wasn't counted"
    );
}

#[test]
fn a_call_none_of_which_was_heard_has_a_file_saying_so() {
    // A call whose every take failed from its start, or whose model
    // never loaded, had no file, so a restart before a line was heard
    // left it reading whole from the restart on.
    let folder = tempfile::tempdir().unwrap();
    let book = Shared::new(Book::default());
    book.lock().put(Record {
        folder: folder.path().to_path_buf(),
        ..record(&[], None)
    });
    let mut writing = Writing::default();
    let mut told = HashSet::new();
    let load = || notices::not_transcribed("Planning", "The speech model didn't load: x");
    let told_of = not_heard(
        &book,
        "call:e1",
        &mut writing,
        "Joel",
        0..SECOND,
        &mut told,
        load,
    );
    assert!(
        told_of.is_some(),
        "a call none of which was heard wasn't told"
    );
    let unheard = Some(Unheard {
        stretches: 1,
        first: 0,
    });
    assert_eq!(
        resumed(&book, "call:e1", "Joel").unheard,
        unheard,
        "a call with no line heard had no file saying it wasn't heard"
    );
    let file = std::fs::read_to_string(folder.path().join(TRANSCRIPT)).unwrap();
    assert!(
        file.contains("None of the call was heard"),
        "a call none of which was heard was said to be heard in part: {file}"
    );
}

#[test]
fn a_call_taken_up_again_is_told_anew_after_a_restart_or_a_rejoin() {
    // Nothing says the notice raised before is still up: it may have
    // been put away, or gone with the daemon before it was shown. So a
    // second notice is raised, rather than none at all.
    let folder = tempfile::tempdir().unwrap();
    let book = Shared::new(Book::default());
    book.lock().put(Record {
        folder: folder.path().to_path_buf(),
        ..record(&[], None)
    });
    let part = || notices::not_all_heard("Planning", "the encoder failed");
    let lose = |key: &str, at: usize, writing: &mut Writing, told: &mut HashSet<String>| {
        not_heard(&book, key, writing, "Joel", at..at + SECOND, told, part)
    };
    let before = lose("call:e1", 0, &mut Writing::default(), &mut HashSet::new());
    assert!(before.is_some(), "the call's first failure wasn't told");
    let mut told = HashSet::new();
    let mut writing = taken_up(&mut Vec::new(), &book, "call:e1", "Joel");
    assert!(
        writing.unheard.is_some(),
        "a call taken up after a restart lost what its file said wasn't heard"
    );
    assert!(
        lose("call:e1", SECOND, &mut writing, &mut told).is_some(),
        "a call its file said wasn't heard in part wasn't told anew after a restart"
    );
    assert!(
        lose("call:e1", 2 * SECOND, &mut writing, &mut told).is_none(),
        "a call was told twice in one sitting"
    );
    let held = Writing {
        unheard: Some(unheard::and(None, 0)),
        ..Writing::default()
    };
    let mut ended = vec![("call:e1".to_owned(), held)];
    let mut told = HashSet::new();
    let mut writing = taken_up(&mut ended, &book, "call:e1", "Joel");
    assert!(
        writing.unheard.is_some(),
        "a call rejoined after it ended lost what this run held wasn't heard"
    );
    assert!(
        lose("call:e1", 2 * SECOND, &mut writing, &mut told).is_some(),
        "a call rejoined after it ended wasn't told anew"
    );
}

#[test]
fn a_call_put_away_is_told_anew_through_the_same_told_calls() {
    // The calls told of a failure are held as long as the daemon runs,
    // so a call written down whole must leave them, or a failure once
    // it's rejoined goes untold.
    let folder = tempfile::tempdir().unwrap();
    let book = Shared::new(Book::default());
    book.lock().put(Record {
        folder: folder.path().to_path_buf(),
        ..record(&[], None)
    });
    let part = || notices::not_all_heard("Planning", "the encoder failed");
    let lose = |writing: &mut Writing, at: usize, told: &mut HashSet<String>| {
        not_heard(
            &book,
            "call:e1",
            writing,
            "Joel",
            at..at + SECOND,
            told,
            part,
        )
    };
    let mut calls: HashMap<String, Writing> = HashMap::new();
    let (mut ended, mut told, mut unsummed) = (Vec::new(), HashSet::new(), Vec::new());
    let writing = calls.entry("call:e1".to_owned()).or_default();
    assert!(
        lose(writing, 0, &mut told).is_some(),
        "the call's first failure wasn't told"
    );
    let key = "call:e1".to_owned();
    put_away(&mut calls, &mut ended, &mut told, &mut unsummed, key);
    assert_eq!(
        unsummed,
        ["call:e1"],
        "a call put away wasn't given to be summed up"
    );
    let mut writing = taken_up(&mut ended, &book, "call:e1", "Joel");
    assert!(
        writing.unheard.is_some(),
        "a call put away wasn't kept as it was heard"
    );
    assert!(
        lose(&mut writing, SECOND, &mut told).is_some(),
        "a call put away and rejoined wasn't told anew of a failure"
    );
}

#[test]
fn a_call_rejoined_in_this_run_is_told_apart_whole() {
    let mut writing = sitting(Vec::new(), true);
    give_voices(&mut writing, None);
    hear_takes(&mut writing, &[(BO, true), (ADA, true)]);
    give_voices(&mut writing, None);
    assert_eq!(
        voices(&writing),
        [Some(0), Some(1), None, Some(0), Some(1), Some(1), Some(0)],
        "the lines after a rejoin weren't given the voices the call already had"
    );
}

#[test]
fn a_call_taken_up_again_keeps_the_voices_it_had_and_its_new_lines_stay_others() {
    let earlier = vec![
        line(Side::Theirs, 0, Some(0)),
        line(Side::Theirs, 5, Some(1)),
    ];
    let mut writing = sitting(earlier, false);
    give_voices(&mut writing, None);
    let voices: Vec<Option<usize>> = writing.lines.iter().map(|line| line.voice).collect();
    assert_eq!(
        &voices[..2],
        [Some(0), Some(1)],
        "the voices told apart before the rejoin were wiped"
    );
    assert!(
        voices[2..].iter().all(Option::is_none),
        "lines after a restart were numbered anew beside the old voices: {voices:?}"
    );
}

const STARTED: u64 = 1_800_000_000_000;
const HOUR: u64 = 3_600_000;

fn present(name: &str, joined_s: u64) -> Present {
    Present {
        name: name.to_owned(),
        joined: STARTED + joined_s * 1000,
        left: None,
    }
}

/// A Meet call with `people` on it, as its record has them.
fn in_meet(people: &[&str]) -> Record {
    Record {
        started: STARTED,
        ..record(people, Some(Known::Meet))
    }
}

/// Who was in, as a Meet last looked at an hour in says.
fn seen(present: &[Present]) -> Attendance {
    Attendance {
        present: present.to_vec(),
        looked: STARTED + HOUR,
    }
}

/// A line of theirs in `voice`, said from `from` seconds in to `to`.
fn take_of(voice: usize, from: usize, to: usize) -> Line {
    Line {
        start: from * SECOND,
        end: to * SECOND,
        ..line(Side::Theirs, from, Some(voice))
    }
}

fn names(lines: &[Line]) -> Vec<Option<&str>> {
    lines.iter().map(|line| line.name.as_deref()).collect()
}

#[test]
fn a_voice_heard_only_while_one_other_was_in_takes_that_name_and_the_rest_are_guessed() {
    let mut lines = vec![
        line(Side::Theirs, 10, Some(0)),
        line(Side::Mine, 30, None),
        line(Side::Theirs, 60, Some(0)),
        line(Side::Theirs, 600, Some(1)),
        line(Side::Theirs, 620, None),
    ];
    let seen = seen(&[present("Ada", 0), present("Bo", 300)]);
    let guesses = give_names(&mut lines, &in_meet(&["Ada", "Bo"]), &seen, None);
    assert_eq!(
        names(&lines),
        [Some("Ada"), None, Some("Ada"), None, None],
        "Ada's voice wasn't named for her, or Joel's line or Bo's or Others' was named"
    );
    assert_eq!(
        guesses.as_deref(),
        Some("Voice 2 is likely Bo."),
        "the voice heard while both were in wasn't said only likely Bo"
    );
}

#[test]
fn with_nobody_seen_in_the_meet_no_voice_is_named_or_guessed() {
    let mut lines = vec![line(Side::Theirs, 10, Some(0))];
    let guesses = give_names(&mut lines, &in_meet(&["Ada", "Bo"]), &seen(&[]), None);
    assert_eq!(
        guesses, None,
        "a voice was guessed with nobody seen in the Meet"
    );
    assert_eq!(
        names(&lines),
        [None],
        "a voice was named for who the record has, with nobody seen in the Meet"
    );
}

#[test]
fn someone_on_the_call_meet_gave_no_time_for_keeps_a_voice_from_another_name() {
    let mut lines = vec![line(Side::Theirs, 10, Some(0))];
    let seen = seen(&[present("Ada", 0)]);
    let guesses = give_names(&mut lines, &in_meet(&["Ada", "Bo"]), &seen, None);
    assert_eq!(
        names(&lines),
        [None],
        "a voice was named Ada while Bo, with no time in the Meet, may have been in"
    );
    assert_eq!(
        guesses.as_deref(),
        Some("Voice 1 may be Ada or Bo."),
        "Bo, with no time in the Meet, wasn't someone the voice may be"
    );
}

#[test]
fn someone_meet_gave_no_name_for_keeps_every_voice_numbered() {
    let unnamed = crate::presence::UNNAMED;
    let mut lines = vec![take_of(0, 10, 15), take_of(1, 600, 605)];
    let seen = seen(&[present("Ada", 300)]);
    let call = in_meet(&["Ada", unnamed, unnamed]);
    let guesses = give_names(&mut lines, &call, &seen, None);
    assert_eq!(
        names(&lines),
        [None, None],
        "a voice was written under a name while someone Meet hasn't named was on the \
         call, who counts as in throughout and may be several"
    );
    assert_eq!(
        guesses,
        Some(format!(
            "Voice 1 may be {unnamed}. Voice 2 may be Ada or {unnamed}."
        )),
        "the voices left numbered weren't said to be, each, one of those it may be"
    );
}

#[test]
fn what_was_said_after_the_meet_was_last_looked_at_names_no_voice() {
    let mut lines = vec![line(Side::Theirs, 600, Some(0))];
    let seen = Attendance {
        looked: STARTED + 100_000,
        ..seen(&[present("Ada", 0)])
    };
    let guesses = give_names(&mut lines, &in_meet(&["Ada"]), &seen, None);
    assert_eq!(
        (names(&lines), guesses),
        (vec![None], None),
        "a voice heard after the last look was named or guessed, though someone may have joined"
    );
}

#[test]
fn a_take_running_past_someones_leaving_isnt_theirs() {
    let mut lines = vec![take_of(0, 250, 400)];
    let ada = Present {
        left: Some(STARTED + 300_000),
        ..present("Ada", 0)
    };
    let seen = seen(&[ada, present("Bo", 0)]);
    give_names(&mut lines, &in_meet(&["Ada", "Bo"]), &seen, None);
    assert_eq!(
        names(&lines),
        [Some("Bo")],
        "a take that ran on after Ada left wasn't named for Bo, the only one in throughout"
    );
}

#[test]
fn a_call_rejoined_in_this_run_is_named_anew() {
    let mut writing = sitting(Vec::new(), true);
    writing.lines[0].name = Some("Ada".to_owned());
    assert!(
        give_voices(&mut writing, None),
        "a call rejoined in this run wasn't grouped anew"
    );
    assert_eq!(
        writing.lines[0].name, None,
        "a name from before the rejoin outlived the voices it was given by"
    );
}

#[test]
fn a_call_taken_up_again_keeps_the_names_it_had() {
    let named = Line {
        name: Some("Ada".to_owned()),
        ..line(Side::Theirs, 0, None)
    };
    let mut writing = sitting(vec![named], false);
    assert!(
        !give_voices(&mut writing, None),
        "a call taken up again was grouped anew beside the voices it had"
    );
    assert_eq!(
        writing.lines[0].name.as_deref(),
        Some("Ada"),
        "the name given before a restart was lost"
    );
}

fn record(people: &[&str], known: Option<Known>) -> Record {
    Record {
        key: "call:e1".to_owned(),
        title: "Planning".to_owned(),
        started: 0,
        ended: None,
        event: Some("e1".to_owned()),
        person: None,
        account: None,
        people: people.iter().map(|&someone| someone.to_owned()).collect(),
        known,
        folder: PathBuf::new(),
        transcript: None,
        opening: None,
        summary: None,
        transcribing: false,
    }
}

#[test]
fn a_voice_is_named_from_what_a_look_at_the_meet_saw() {
    let folder = tempfile::tempdir().unwrap();
    let mut ada = in_meet(&["Ada", "Bo"]);
    ada.folder = folder.path().join("call:e1");
    let book = Shared::new(Book::default());
    book.lock().put(ada);
    let look = Seen {
        people: vec!["Ada".to_owned(), "Bo".to_owned()],
        known: Some(Known::Meet),
        // Ada's takes are 20 s and 25 s in, and Bo's 30 s and 35 s; Bo
        // joining 58 s in is after the first two by more than DRIFT.
        present: vec![present("Ada", 0), present("Bo", 58)],
    };
    book.lock().saw("call:e1", look, STARTED + HOUR);
    let mut writing = Writing {
        whole: true,
        ..Writing::default()
    };
    hear_takes(
        &mut writing,
        &[(ADA, true), (ADA, true), (BO, true), (BO, true)],
    );
    tell_apart(&book, "call:e1", &mut writing, "Joel", None);
    assert_eq!(
        names(&writing.lines),
        [Some("Ada"), Some("Ada"), None, None],
        "a voice heard while only Ada was in, by the Meet's last look, wasn't named for her"
    );
    assert_eq!(
        writing.guesses.as_deref(),
        Some("Voice 2 is likely Bo."),
        "the voice heard once Bo was in too wasn't said likely Bo"
    );
}

#[test]
fn a_kept_voice_names_no_voice_the_meet_says_cant_be_them() {
    // The first voice spoke only before Cy was in, so may be Ada or Bo;
    // the second after, so may be any of the three.
    let mut lines = vec![
        line(Side::Theirs, 10, Some(0)),
        line(Side::Theirs, 600, Some(1)),
    ];
    let seen = seen(&[present("Ada", 0), present("Bo", 0), present("Cy", 300)]);
    let sounds = [kept::tests::sound(&ADA, 12), kept::tests::sound(&BO, 12)];
    let from = FromKept {
        sounds: &sounds,
        kept: &[kept::tests::kept("Cy", &ADA)],
    };
    let call = in_meet(&["Ada", "Bo", "Cy"]);
    let guesses = give_names(&mut lines, &call, &seen, Some(&from));
    assert_eq!(
        names(&lines),
        [None, None],
        "a voice heard only before Cy was in the Meet was named Cy from a kept voice"
    );
    assert_eq!(
        guesses.as_deref(),
        Some("Voice 1 may be Ada or Bo. Voice 2 may be Ada, Bo or Cy."),
        "what the Meet says of the voices wasn't said once a kept voice named none"
    );
}

/// A book holding one call of the Meet `people` were in from its start,
/// which began `after` days past `STARTED`, so each is a sitting of its
/// own, and was last looked at `looked` seconds into it, its folder
/// beside where `keeps` keeps voices.
fn book_of(people: &[&str], keeps: &Keeps, after: u64, looked: u64) -> Shared {
    let started = STARTED + after * 24 * 60 * 60 * 1000;
    let book = Shared::new(Book::default());
    book.lock().put(Record {
        started,
        folder: keeps.file.with_file_name("call:e1"),
        ..in_meet(people)
    });
    let seen = Seen {
        people: people.iter().map(|&name| name.to_owned()).collect(),
        known: Some(Known::Meet),
        present: people.iter().map(|name| present(name, 0)).collect(),
    };
    book.lock().saw("call:e1", seen, started + looked * 1000);
    book
}

/// What comes of hearing `takes` as the whole of the call in `book`, and
/// telling it apart where voices are kept in `keeps`.
fn told_apart(book: &Shared, takes: &[([f32; 2], bool)], keeps: &Keeps) -> Writing {
    let mut writing = Writing {
        whole: true,
        ..Writing::default()
    };
    hear_takes(&mut writing, takes);
    tell_apart(book, "call:e1", &mut writing, "Joel", Some(keeps));
    writing
}

#[test]
fn two_meets_alone_with_someone_keep_their_voice_and_a_later_call_names_it() {
    let folder = tempfile::tempdir().unwrap();
    let keeps = keeps(folder.path());
    let both: Vec<([f32; 2], bool)> = [(ADA, true), (BO, true)].repeat(10);
    let several = |after| told_apart(&book_of(&["Ada", "Bo"], &keeps, after, 3600), &both, &keeps);
    let twelve = [(ADA, true); 12];
    let alone = |after| told_apart(&book_of(&["Ada"], &keeps, after, 3600), &twelve, &keeps);
    let people = || keeps.read().map(|kept| kept.people());
    let before = several(0);
    assert_eq!(
        (names(&before.lines)[..2].to_vec(), people()),
        (vec![None, None], Some(0)),
        "a voice was named with none kept, or a call of several kept one"
    );
    alone(1);
    let once = several(2);
    assert_eq!(
        (names(&once.lines)[..2].to_vec(), people()),
        (vec![None, None], Some(1)),
        "a Meet with only Ada in it didn't keep her voice, or that one call named it"
    );
    alone(3);
    let after = several(4);
    assert_eq!(
        names(&after.lines)[..2],
        [Some("Ada"), None],
        "Ada's voice wasn't named once two calls kept it, or Bo's, with none kept, was"
    );
    assert_eq!(
        after.guesses.as_deref(),
        Some(
            "Voice 2 may be Ada or Bo. Ada is named by how they sounded on earlier calls, not by \
             who was in a Meet."
        ),
        "the transcript didn't say where Ada's name came from, or still guessed at her voice"
    );
}

#[test]
fn a_call_joel_stopped_the_transcribing_of_keeps_no_voice() {
    let folder = tempfile::tempdir().unwrap();
    let keeps = keeps(folder.path());
    let book = book_of(&["Ada"], &keeps, 0, 3600);
    book.lock().stop("call:e1");
    told_apart(&book, &[(ADA, true); 12], &keeps);
    assert_eq!(
        keeps.read().map(|kept| kept.people()),
        Some(0),
        "a voice was kept of someone on a call whose transcribing Joel stopped"
    );
}

#[test]
fn a_call_stopped_after_a_leg_of_it_kept_a_voice_lets_that_voice_go() {
    let folder = tempfile::tempdir().unwrap();
    let keeps = keeps(folder.path());
    let people = || keeps.read().map(|kept| kept.people());
    let book = book_of(&["Ada"], &keeps, 0, 3600);
    told_apart(&book, &[(ADA, true); 12], &keeps);
    assert_eq!(
        people(),
        Some(1),
        "a Meet with only Ada in it kept no voice"
    );
    // He's asked not to write it down once the call is rejoined.
    book.lock().stop("call:e1");
    told_apart(&book, &[(ADA, true); 12], &keeps);
    assert_eq!(
        people(),
        Some(0),
        "a call stopped on a later leg left the voice an earlier leg of it kept"
    );
}

#[test]
fn what_was_said_after_the_meet_was_last_looked_at_keeps_no_voice() {
    let folder = tempfile::tempdir().unwrap();
    let keeps = keeps(folder.path());
    let people = || keeps.read().map(|kept| kept.people());
    // Ada's one take ends 25 s in, and the Meet was last looked at 87 s
    // in, a minute behind which is 27 s, with only her in it; Bo's
    // twelve come after.
    let late = [&[(ADA, true)][..], &[(BO, true); 12][..]].concat();
    told_apart(&book_of(&["Ada"], &keeps, 0, 87), &late, &keeps);
    assert_eq!(
        people(),
        Some(0),
        "a voice heard after the Meet's last look was kept as whoever was in it by then"
    );
    // Ada's tenth take ends 70 s in, which a look 130 s in is a minute
    // past and one a second sooner isn't; nine are too few to keep.
    let ten = [(ADA, true); 10];
    told_apart(&book_of(&["Ada"], &keeps, 0, 129), &ten, &keeps);
    assert_eq!(
        people(),
        Some(0),
        "what was said in the minute before the last look was kept from"
    );
    told_apart(&book_of(&["Ada"], &keeps, 0, 130), &ten, &keeps);
    assert_eq!(
        people(),
        Some(1),
        "what was said a minute before the last look wasn't kept from"
    );
}

#[test]
fn a_name_read_back_stays_only_while_the_record_names_no_side() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("transcript.md");
    let named = Line {
        name: Some("Ada".to_owned()),
        ..line(Side::Theirs, 0, Some(0))
    };
    let note = "Voice 2 may be Bo.";
    let text = transcript::markdown_naming(&[named], "Joel", None, None, Some(note));
    std::fs::write(&file, text).unwrap();
    let read_back = |people: &[&str]| {
        let mut call = in_meet(people);
        call.folder = folder.path().join("call:e1");
        call.transcript = Some(file.clone());
        let book = Shared::new(Book::default());
        book.lock().put(call);
        let writing = resumed(&book, "call:e1", "Joel");
        writing.lines.first().and_then(|line| line.name.clone())
    };
    assert_eq!(
        read_back(&["Ada", "Bo"]).as_deref(),
        Some("Ada"),
        "a voice named before a restart lost its name"
    );
    assert_eq!(
        read_back(&["Ada"]),
        None,
        "a name read back was kept as a voice's where it is their side's"
    );
}

#[test]
fn voices_are_told_apart_only_where_their_side_is_unnamed_and_no_more_than_were_on() {
    assert_eq!(
        their_side(&record(&["Ada"], Some(Known::Invitation)), "Joel"),
        TheirSide::Named,
        "voices were told apart on a call whose one other person is named"
    );
    assert_eq!(
        their_side(&record(&["Ada", "Bo"], Some(Known::Tuple)), "Joel"),
        TheirSide::Unnamed { people: Some(2) },
        "with two others known, the voices weren't held to two"
    );
    assert_eq!(
        their_side(&record(&[], None), "Joel"),
        TheirSide::Unnamed { people: None },
        "with nobody known, the voices were held to a count"
    );
}

#[test]
fn the_speaker_models_compiled_model_stays_through_a_load_of_parakeet() {
    let cache = tempfile::tempdir().unwrap();
    let settings = Settings {
        model: PathBuf::from("/models/parakeet"),
        device: "NPU".to_owned(),
        cache: Some(cache.path().to_owned()),
        voices: Some(PathBuf::from("/models/titanet.onnx")),
        keeps: None,
    };
    // The speaker model as a piece of a take loads it, but for OpenVINO:
    // what it's loaded from and where it's to keep what it compiles.
    let mut given = None;
    let embedded = embed_with(
        &settings,
        &mut Speakers::default(),
        &[0.0; 16],
        |model, kept| {
            assert!(
                kept.is_some_and(Path::is_dir),
                "the folder it's kept compiled in wasn't made before it loaded: {kept:?}"
            );
            given = Some((model.to_owned(), kept.map(Path::to_owned)));
            Err("no OpenVINO in a test".to_owned())
        },
    );
    assert_eq!(
        embedded,
        Ok(None),
        "a speaker model that won't load failed the piece"
    );
    let (model, kept) = given.expect("the speaker model wasn't loaded for a piece");
    assert_eq!(model, Path::new("/models/titanet.onnx"));
    let kept = kept.expect("with a cache, it was given nowhere to keep what it compiles");
    let compiled = kept.join("8588553731441661755.blob");
    std::fs::write(&compiled, b"compiled").unwrap();
    // What a load of Parakeet does to its cache once it succeeds, at
    // every call's first take.
    let parakeets = Parakeet::kept(&settings.model, &settings.device, cache.path());
    dictation::cache::forget_others(cache.path(), &parakeets);
    assert!(
        compiled.exists(),
        "a load of Parakeet removed the speaker model's compiled model, to be compiled again \
         at every call"
    );
    assert!(
        kept != parakeets && kept.starts_with(&parakeets),
        "it isn't in a folder of its own inside Parakeet's, to go when Parakeet's does"
    );
    assert!(
        !Parakeet::compiled(&settings.model, &settings.device, settings.cache.as_deref()),
        "the folder it's really kept in was taken for Parakeet's compiled, which then isn't \
         compiled ahead of a call"
    );
}

/// Where a load of the speaker model is told to keep what it compiles,
/// with `cache` for all that's compiled.
fn kept_with(cache: Option<PathBuf>) -> Option<PathBuf> {
    let settings = Settings {
        model: PathBuf::from("/models/parakeet"),
        device: "NPU".to_owned(),
        cache,
        voices: Some(PathBuf::from("/models/titanet.onnx")),
        keeps: None,
    };
    let mut given = None;
    let _ = embed_with(
        &settings,
        &mut Speakers::default(),
        &[0.0; 16],
        |_, kept| {
            given = Some(kept.map(Path::to_owned));
            Err("no OpenVINO in a test".to_owned())
        },
    );
    given.expect("the speaker model wasn't loaded for a piece")
}

#[test]
fn a_speaker_model_with_nowhere_to_be_kept_compiled_still_loads() {
    assert_eq!(
        kept_with(None),
        None,
        "with no cache it's compiled as it loads, kept nowhere"
    );
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a file");
    std::fs::write(&file, b"no folder").unwrap();
    assert_eq!(
        kept_with(Some(file.join("cache"))),
        None,
        "a folder that can't be made was given to keep it in, or kept it from loading"
    );
}

#[test]
fn the_journal_says_how_long_the_speaker_model_took_and_whether_one_was_kept() {
    assert_eq!(
        speakers_loaded(Duration::from_millis(4260), Some(false)),
        "the speaker model loaded in 4.3 s, none kept compiled for it before"
    );
    assert_eq!(
        speakers_loaded(Duration::from_millis(180), Some(true)),
        "the speaker model loaded in 0.2 s, a compiled model kept for it already"
    );
    assert_eq!(
        speakers_loaded(Duration::from_secs(4), None),
        "the speaker model loaded in 4.0 s, compiled as it loaded and kept nowhere"
    );
    let dir = tempfile::tempdir().unwrap();
    assert!(
        !holds_a_file(dir.path()),
        "an empty folder was said to hold a compiled model"
    );
    std::fs::write(dir.path().join("8588553731441661755.blob"), b"compiled").unwrap();
    assert!(
        holds_a_file(dir.path()),
        "a folder with a blob was said to hold none"
    );
}

#[test]
fn a_speaker_model_that_wont_load_is_tried_once_until_let_go() {
    let mut speakers = Speakers::default();
    let mut tries = 0;
    for _ in 0..3 {
        let model = speakers.get(|| {
            tries += 1;
            Err("no model".to_owned())
        });
        assert!(model.is_none(), "a model that won't load was given");
    }
    assert_eq!(
        tries, 1,
        "a model that won't load was read again for each take"
    );
    speakers = Speakers::default();
    let _ = speakers.get(|| {
        tries += 1;
        Err("no model".to_owned())
    });
    assert_eq!(tries, 2, "a model let go wasn't tried again");
}
