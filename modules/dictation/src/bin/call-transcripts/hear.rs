//! Hears each take as it comes, on a thread of its own, and writes the
//! call's transcript again after each, so it's ready when the call ends.
//!
//! Parakeet is loaded with a call's first take, at the NPU's background
//! priority, and let go once no call has needed it for a while, so it
//! holds no memory between calls. A take's sound is let go once it's
//! heard.
//!
//! A new OpenVINO or driver means compiling Parakeet again, about a
//! minute on the NPU, which a call's first take used to wait for: on 12
//! November a call's transcript started 69 s late. So when the service
//! starts with nothing compiled for this build, which a switch or a boot
//! does and a call never does, it's compiled then and let go.
//!
//! Each take of theirs, once Parakeet has heard it, is also given to the
//! speaker model, loaded and let go with Parakeet and kept compiled
//! beside Parakeet's models, where a load of Parakeet leaves it, for an
//! embedding of how each 3 s piece of it sounds
//! (`dictation::pieces`); once the call is written down whole the pieces
//! are grouped by voice (voices.rs), unless the record already names
//! their side, a line is split where its pieces' voice changes
//! (split.rs), and each voice is named where who was in the Meet as it
//! spoke says so (presence.rs). Only the embeddings and the words, with
//! when each was said, are kept, never the sound, and only in memory: the
//! last few calls' stay once they end, so a call rejoined is told apart
//! whole.
//!
//! A call written down whole is given to be summed up (summarizer.rs)
//! once no call is being heard and Parakeet is let go, so the two models
//! are never held at once. What can't be heard is said in a notice
//! (notices.rs) and in the call's file (unheard.rs).
//!
//! Long because it is the one thread holding each call as it's heard,
//! and each step a take goes through, heard, embedded, written down or
//! told it wasn't, changes that call's state here; its cases are kept
//! apart, in `hear_tests.rs`.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use dictation::echo;
use dictation::mel::RATE;
use dictation::parakeet::{Parakeet, Timings, Word};
use dictation::pieces;
use dictation::transcript::{self, Line, Side, markdown_unechoed};
use dictation::voices::{self, Heard, Voices};

use crate::Settings;
use crate::book::{self, Attendance, Record, Shared, TRANSCRIPT, write_whole};
use crate::filed;
use crate::kept;
use crate::kept::call::{self, FromKept};
use crate::kept::store::Keeps;
use crate::notices::{self, Notice};
use crate::presence::{self, Present, Spoke, Who};
use crate::said;
use crate::split::{self, Piece};
use crate::unheard::{self, Unheard};

/// How long Parakeet is kept once the last call is written, so a call
/// rejoined soon after needn't load it again.
const UNUSED: Duration = Duration::from_mins(2);

/// How many calls that ended are kept as they were heard, embeddings and
/// all, so one rejoined is told apart whole: a call's are a few hundred
/// kilobytes an hour.
const KEPT_ENDED: usize = 4;

/// The most takes a load of Parakeet that failed is waited out for before
/// it's loaded again: a take is at most 14 s of one side, so a device
/// that comes back is heard again within a few minutes of the call.
const LONGEST_LOAD_WAIT: usize = 16;

/// What a side of a call gives to be heard.
pub enum Job {
    /// A take, starting `start` samples into the call.
    Take {
        key: String,
        side: Side,
        start: usize,
        samples: Vec<f32>,
    },
    /// The side's recorder has stopped, and every take it cut was given.
    Done { key: String, side: Side },
    /// Sum the call up again, Joel having asked once it couldn't be.
    SumUp { key: String },
}

/// A call being written, with each piece of a take of theirs that was
/// embedded and which of the lines it's of, if Parakeet heard words in
/// its take: one it heard none in still helps tell the others apart, as
/// it does where the voices check measures them (apart.rs). Each line
/// heard in this run keeps its words, timed from the call's start, so one
/// of theirs can be split where its voice changes, and their echo cut
/// from one of Joel's. It's `whole` when its embeddings cover
/// the whole call, as they do for one heard from its start in this run,
/// and not for one taken up from its file after a restart. Its `guesses`
/// say who the voices left numbered may be, once it's told apart; they
/// aren't in its lines, so a restart loses them. Its first `read` lines
/// were read back from its file, their echoes already left out. Its
/// `told` are the echo cuts from Joel's words already journaled, by the
/// sample the cut starts at, and `left` the lines of his already
/// journaled as left out whole, by the sample each starts at: splitting
/// their takes by voice moves his lines' indices on but never their
/// times, so what's told stays told across a rejoin. What its speech
/// model failed on is `unheard`, which its file says, and `unheard_to`
/// the sample the last stretch of it counted ends at, kept only in
/// memory.
#[derive(Default)]
struct Writing {
    lines: Vec<Line>,
    read: usize,
    done: HashSet<Side>,
    heard: Vec<Heard>,
    grouped: Vec<Option<usize>>,
    pieces: Vec<Piece>,
    words: HashMap<usize, Vec<Word>>,
    takes: usize,
    whole: bool,
    guesses: Option<String>,
    told: HashSet<usize>,
    left: HashSet<usize>,
    unheard: Option<Unheard>,
    unheard_to: Option<usize>,
}

/// A piece of a take of theirs as the speaker model heard it: its
/// embedding, the sample of the call it starts at, and how many it holds.
type Embedded = (Vec<f32>, usize, usize);

impl Writing {
    /// Counts a take not heard, spanning the samples of the call in
    /// `take`, as a stretch of its own only when it starts at or past the
    /// end of the last stretch counted: both sides are recorded at once,
    /// so a take of each failing over the same part of the call would
    /// otherwise count it twice. Each side gives a take as it's cut, at
    /// its end, so takes come roughly in the order they end, and one
    /// starting before the last stretch ends only stretches it; a take of
    /// one side given late, wholly before that stretch, isn't counted. The
    /// end is kept only in memory, so after a restart a take overlapping
    /// one counted before it is counted again.
    fn left_unheard(&mut self, take: Range<usize>) {
        let counted = self.unheard_to.is_none_or(|to| take.start >= to);
        self.unheard = Some(match self.unheard {
            Some(unheard) if !counted => Unheard {
                first: unheard.first.min(take.start),
                ..unheard
            },
            unheard => unheard::and(unheard, take.start),
        });
        self.unheard_to = Some(self.unheard_to.map_or(take.end, |to| to.max(take.end)));
    }

    /// What's newly left out of Joel's side as the others' echo, a
    /// journal line each, said once: for words cut from a line, how many,
    /// when and how late; for a line left out whole, how many words and
    /// when. Never the words, since a call's words stay out of the
    /// journal. What's wrongly left out is gone from the file, so this is
    /// all that says where to listen for it.
    fn untold_cuts(&mut self) -> Vec<String> {
        let (cut, cuts) = echo::cut_echoes(&self.lines, &self.words, said::spoken);
        let mut untold: Vec<String> = cuts
            .into_iter()
            .filter(|cut| self.told.insert(cut.at))
            .map(|cut| {
                format!(
                    "call-transcripts: {} of Joel's words at {} cut as their echo, {}",
                    cut.text.split_whitespace().count(),
                    transcript::clock(cut.at),
                    cut.by(),
                )
            })
            .collect();
        let mut left: Vec<usize> = split::echoing(&cut, &self.pieces, self.read)
            .into_iter()
            .filter(|&index| self.left.insert(self.lines[index].start))
            .collect();
        left.sort_unstable();
        untold.extend(left.into_iter().map(|index| {
            format!(
                "call-transcripts: a line of Joel's, {} words at {}, left out whole as \
                 their echo",
                cut[index].text.split_whitespace().count(),
                transcript::clock(cut[index].start),
            )
        }));
        untold
    }

    /// Keeps the embedding of each piece of a take of theirs embedded,
    /// with the sample of the call it starts at and how many it holds,
    /// and which line the take is, if it has one; a piece is worded when
    /// the line's `words` that splitting would give it (`split::runs_of`)
    /// say more than hesitation, as a run must to be split into a line of
    /// its own. The voices check has one worded when the reference has any
    /// speech in it, so a piece holding only the end of a word is worded
    /// there and not here.
    fn heard(&mut self, line: Option<usize>, words: &[Word], embedded: Vec<Embedded>) {
        let starts: Vec<usize> = embedded.iter().map(|&(_, start, _)| start).collect();
        let runs = split::runs_of(&starts, words);
        for (piece, (embedding, start, samples)) in embedded.into_iter().enumerate() {
            let in_it: Vec<&str> = words
                .iter()
                .zip(&runs)
                .filter(|&(_, &run)| run == piece)
                .map(|(word, _)| word.text.as_str())
                .collect();
            self.heard.push(Heard {
                embedding,
                samples,
                worded: line.is_some() && said::spoken(&in_it.join(" ")).is_some(),
            });
            self.pieces.push(Piece {
                take: self.takes,
                start,
                line,
            });
        }
        self.takes += 1;
    }
}

/// The speaker model, loaded with a call's first take of theirs, and
/// whether it wouldn't load, so it isn't read again for every take
/// until it's let go with Parakeet.
#[derive(Default)]
struct Speakers {
    model: Option<Voices>,
    refused: bool,
}

impl Speakers {
    /// The model, loaded with `load` first when it isn't and hasn't
    /// refused, a refusal logged once.
    fn get(&mut self, load: impl FnOnce() -> Result<Voices, String>) -> Option<&mut Voices> {
        if self.model.is_none() && !self.refused {
            match load() {
                Ok(loaded) => self.model = Some(loaded),
                Err(why) => {
                    eprintln!("call-transcripts: the speaker model didn't load: {why}");
                    self.refused = true;
                }
            }
        }
        self.model.as_mut()
    }
}

/// Hears every take given, until nothing more can be; each call written
/// down whole, or given back by a notice's Try Again, goes to `sums`.
pub fn hear(
    settings: &Settings,
    book: &Shared,
    jobs: &Receiver<Job>,
    sums: &Sender<String>,
    me: &str,
) {
    let mut speech: Option<Parakeet> = None;
    let mut loads = Loads::default();
    let mut speakers = Speakers::default();
    let mut calls: HashMap<String, Writing> = HashMap::new();
    let mut ended: Vec<(String, Writing)> = Vec::new();
    let mut unsummed: Vec<String> = Vec::new();
    // The calls already told they couldn't be heard, so it's said once.
    let mut told: HashSet<String> = HashSet::new();
    compile_ahead(settings);
    loop {
        if calls.is_empty() && !unsummed.is_empty() {
            // The next call tries a load at once, whatever this one's did.
            loads = Loads::default();
            speakers = Speakers::default();
            if speech.take().is_some() {
                eprintln!("call-transcripts: Parakeet let go");
            }
            for key in unsummed.drain(..) {
                let _ = sums.send(key);
            }
        }
        let Some(job) = next_job(jobs, calls.is_empty(), &mut speech, &mut speakers) else {
            return;
        };
        match job {
            Job::Take {
                key,
                side,
                start,
                samples,
            } => {
                let writing = calls
                    .entry(key.clone())
                    .or_insert_with(|| taken_up(&mut ended, book, &key, me));
                let take = start..start + samples.len();
                let parakeet = match loads.model(&mut speech, || load_speech(settings)) {
                    Ok(parakeet) => parakeet,
                    Err(why) => {
                        let heard = !writing.lines.is_empty();
                        let notice = || not_loaded(&title_of(book, &key), &why, heard);
                        shown(not_heard(book, &key, writing, me, take, &mut told, notice));
                        continue;
                    }
                };
                let heard = transcribe_take(parakeet, start, &samples);
                let ((text, words), failed) = heard_or_left_out(heard);
                if let Some(why) = &failed {
                    let notice = || notices::not_all_heard(&title_of(book, &key), why);
                    shown(not_heard(book, &key, writing, me, take, &mut told, notice));
                }
                // What's told is as ever: the call's first take not heard,
                // whichever way, is told once, so a model loaded afresh that
                // fails again is counted as not heard and told only if the
                // call wasn't told already.
                loads.after(&mut speech, failed.as_deref());
                // Embedded once Parakeet has heard it, so a call's first
                // line never waits on the speaker model's loading.
                if side == Side::Theirs {
                    let embedded = embed_theirs(settings, &mut speakers, start, &samples);
                    let line = text.is_some().then_some(writing.lines.len());
                    writing.heard(line, &words, embedded);
                }
                let Some(text) = text else {
                    continue;
                };
                writing.words.insert(writing.lines.len(), words);
                writing.lines.push(Line {
                    side,
                    start,
                    end: start + samples.len(),
                    text,
                    voice: None,
                    name: None,
                });
                for cut in writing.untold_cuts() {
                    eprintln!("{cut}");
                }
                write(book, &key, writing, me, true);
            }
            Job::Done { key, side } => {
                let writing = calls
                    .entry(key.clone())
                    .or_insert_with(|| taken_up(&mut ended, book, &key, me));
                writing.done.insert(side);
                if writing.done.len() == 2 {
                    tell_apart(book, &key, writing, me, settings.keeps.as_ref());
                    write(book, &key, writing, me, false);
                    put_away(&mut calls, &mut ended, &mut told, &mut unsummed, key);
                }
            }
            Job::SumUp { key } => {
                if !unsummed.contains(&key) {
                    unsummed.push(key);
                }
            }
        }
    }
}

/// What hears a take: Parakeet, or a script in the cases, so what's
/// kept of a take is pinned without a model.
pub trait Hears {
    /// The words said in a take, each timed from its start.
    fn words(&mut self, samples: &[f32]) -> dictation::openvino::Result<(Vec<Word>, Timings)>;
    /// Where it runs, for the journal.
    fn device(&self) -> &str;
}

impl Hears for Parakeet {
    fn words(&mut self, samples: &[f32]) -> dictation::openvino::Result<(Vec<Word>, Timings)> {
        self.transcribe_words(samples)
    }

    fn device(&self) -> &str {
        &self.device
    }
}

/// What's heard in a take, `start` samples into the call, as the call
/// keeps it: its text tidied, none when it holds no words, or why it
/// isn't heard, which the daemon logs. Its words are kept, spelling its
/// text a space between each, as `transcribe` would, and timed from the
/// call's start, which is where its pieces are, so each of theirs finds
/// the piece it was said in and each of Joel's the words of theirs it
/// may echo. The `transcribe` subcommand and the scorer hear a take
/// through this too (`score::hear_take`), so they read what it writes.
pub fn transcribe_take(
    hears: &mut impl Hears,
    start: usize,
    samples: &[f32],
) -> dictation::openvino::Result<(Option<String>, Vec<Word>)> {
    let (words, took) = hears.words(samples)?;
    eprintln!("call-transcripts: {}", took.describe(hears.device()));
    let spelled: Vec<&str> = words.iter().map(|word| word.text.as_str()).collect();
    let text = said::spoken(spelled.join(" ").trim());
    Ok((text, from_call_start(start, words)))
}

/// What the daemon goes on with from a take's `heard`: what was heard,
/// or, when it wasn't, no text and no words, logged, and why. One take
/// not heard mustn't end the call: it's left out, a take of theirs still
/// helps tell the voices apart, and the next is heard as ever; why goes
/// to the call's notice and its file says what's missing, so a call
/// whose model fails on every take isn't left looking whole.
fn heard_or_left_out(
    heard: dictation::openvino::Result<(Option<String>, Vec<Word>)>,
) -> ((Option<String>, Vec<Word>), Option<String>) {
    match heard {
        Ok(kept) => (kept, None),
        Err(why) => {
            eprintln!("call-transcripts: a take wasn't heard: {why}");
            ((None, Vec::new()), Some(why))
        }
    }
}

/// How the speech model (Parakeet, or a case's stand-in) is loaded and
/// let go over a call. A lost device, as the NPU's, fails every take
/// until its model is let go, so one that heard and then fails is let go
/// to be loaded afresh at the next take. A load that fails, by an error
/// or by failing the first take it's given, is waited out for a number
/// of takes before the next, so a device still lost isn't given every
/// take, nor loaded again on the hear thread for every take while takes
/// back up behind it. The wait is counted in takes rather than time,
/// since takes are what a failed load costs and what waiting loses, and
/// a take waited out costs nothing, so those backed up drain. It doubles
/// with each load in a row that fails, to at most `LONGEST_LOAD_WAIT`,
/// and starts again from one once a take is heard.
#[derive(Default)]
struct Loads {
    /// Whether the model kept has heard a take since it was loaded.
    heard: bool,
    /// How many loads in a row have failed.
    failed: u32,
    /// How many more takes the last load that failed is waited out for.
    waiting: usize,
    /// Why it failed, as a call's notice says it.
    why: String,
}

impl Loads {
    /// The model for a take: the one kept, else one `load` gives, unless
    /// a load that failed is still being waited out; else why there's
    /// none, as a call's notice says it. A model loaded has heard nothing
    /// yet.
    fn model<'a, T>(
        &mut self,
        speech: &'a mut Option<T>,
        load: impl FnOnce() -> Result<T, String>,
    ) -> Result<&'a mut T, String> {
        let model = if let Some(model) = speech.take() {
            model
        } else {
            self.heard = false;
            if self.waiting > 0 {
                self.waiting -= 1;
                eprintln!(
                    "call-transcripts: a take wasn't heard, Parakeet's failed load waited out \
                     for {} more",
                    self.waiting
                );
                return Err(self.why.clone());
            }
            load().map_err(|why| self.failed_to_load(why))?
        };
        Ok(speech.insert(model))
    }

    /// Once a take was heard through the model or `failed`, saying why:
    /// one that heard and then fails is let go to be loaded afresh, and
    /// one that fails the first take it's given is let go and waited out,
    /// as a load that fails is.
    fn after<T>(&mut self, speech: &mut Option<T>, failed: Option<&str>) {
        let Some(why) = failed else {
            self.heard = true;
            self.failed = 0;
            return;
        };
        *speech = None;
        if self.heard {
            eprintln!("call-transcripts: Parakeet let go, to be loaded afresh");
        } else {
            eprintln!("call-transcripts: Parakeet let go, failing the first take it was given");
            self.failed_to_load(format!("The speech model failed once loaded: {why}"));
        }
    }

    /// A load that failed, saying `why`, waited out for longer than the
    /// one before it, up to `LONGEST_LOAD_WAIT` takes; `why` is given
    /// back.
    fn failed_to_load(&mut self, why: String) -> String {
        self.waiting = 2_usize.saturating_pow(self.failed).min(LONGEST_LOAD_WAIT);
        self.failed = self.failed.saturating_add(1);
        self.why.clone_from(&why);
        why
    }
}

/// A take of `key`'s call that wasn't heard, spanning the samples of the
/// call in `take`, its model not loading or failing on it: counted in
/// what the call's file says wasn't heard, the file written at once so a
/// restart before another line is heard reads it back, and `notice` for
/// it, unless the call was told already.
#[must_use]
fn not_heard(
    book: &Shared,
    key: &str,
    writing: &mut Writing,
    me: &str,
    take: Range<usize>,
    told: &mut HashSet<String>,
    notice: impl FnOnce() -> Notice,
) -> Option<Notice> {
    writing.left_unheard(take);
    write(book, key, writing, me, true);
    told_once(told, key, notice)
}

/// The notice for `title`'s call when its speech model didn't load,
/// saying `why`: that part of it wasn't heard once a line of it was
/// (`heard`), since its transcript holds those, and that it couldn't be
/// transcribed while it has none. `why` names the model already, so it's
/// the body alone.
fn not_loaded(title: &str, why: &str, heard: bool) -> Notice {
    if heard {
        Notice {
            body: why.to_owned(),
            ..notices::not_all_heard(title, why)
        }
    } else {
        notices::not_transcribed(title, why)
    }
}

/// A `notice`, shown, if there is one.
fn shown(notice: Option<Notice>) {
    if let Some(notice) = notice {
        notices::show(&notice, |_| {});
    }
}

/// The `notice` for a failure in `key`'s call, the first time one is told;
/// none once it has been, `told` holding the calls told until each ends.
/// Its model not loading and failing on part of it share it, so a call
/// is told once, whichever came first.
#[must_use]
fn told_once(
    told: &mut HashSet<String>,
    key: &str,
    notice: impl FnOnce() -> Notice,
) -> Option<Notice> {
    told.insert(key.to_owned()).then(notice)
}

/// A take's `words`, timed from its start, timed from the call's instead,
/// the take starting `start` samples into it.
fn from_call_start(start: usize, words: Vec<Word>) -> Vec<Word> {
    words
        .into_iter()
        .map(|word| Word {
            at: start + word.at,
            ..word
        })
        .collect()
}

/// Compiles Parakeet and lets it go, when it's for the NPU and nothing is
/// compiled for this build, so no call's first take waits for it. Without
/// an NPU it compiles as a call's first take loads it, which is as quick.
fn compile_ahead(settings: &Settings) {
    if !settings.worth_compiling() {
        eprintln!("call-transcripts: Parakeet needs no compile ahead of a call");
        return;
    }
    match settings.load() {
        Ok(_) => eprintln!("call-transcripts: Parakeet compiled ahead of a call, and let go"),
        Err(why) => eprintln!("call-transcripts: Parakeet didn't compile ahead: {why}"),
    }
}

/// Parakeet, loaded, or why it won't load, as a call's notice says it.
fn load_speech(settings: &Settings) -> Result<Parakeet, String> {
    settings.load().map_err(|why| {
        eprintln!("call-transcripts: Parakeet didn't load: {why}");
        format!("The speech model didn't load: {why}")
    })
}

/// The next job, or none once no more can come. With no call being
/// heard (`idle`) and Parakeet kept, it's let go with the speaker model
/// when no job comes within `UNUSED`, and the wait goes on.
fn next_job(
    jobs: &Receiver<Job>,
    idle: bool,
    speech: &mut Option<Parakeet>,
    speakers: &mut Speakers,
) -> Option<Job> {
    while idle && speech.is_some() {
        match jobs.recv_timeout(UNUSED) {
            Ok(job) => return Some(job),
            Err(RecvTimeoutError::Timeout) => {
                *speech = None;
                *speakers = Speakers::default();
                eprintln!("call-transcripts: Parakeet let go");
            }
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
    jobs.recv().ok()
}

/// A take of theirs embedded in pieces by the speaker model, as
/// `embed_take` says, its failures logged.
fn embed_theirs(
    settings: &Settings,
    speakers: &mut Speakers,
    start: usize,
    samples: &[f32],
) -> Vec<Embedded> {
    let (embedded, failed) = embed_take(start, samples, |piece| embed(settings, speakers, piece));
    if let Some(failed) = failed {
        eprintln!("call-transcripts: {failed}");
    }
    embedded
}

/// Each piece of a take of theirs that starts `start` samples into the
/// call, as `embed` hears it, with the sample of the call it starts at
/// and how many it holds. A piece `embed` fails on is left out, and the
/// failures are told in one line a take, so a model failing on every
/// piece doesn't bury the journal. The line gives the first failure's
/// reason, since it's most often the cause and later ones repeat it.
fn embed_take(
    start: usize,
    samples: &[f32],
    mut embed: impl FnMut(&[f32]) -> Result<Option<Vec<f32>>, String>,
) -> (Vec<Embedded>, Option<String>) {
    let cut = pieces::pieces(samples.len());
    let mut embedded = Vec::new();
    let mut failed = (0, None);
    for &(from, to) in &cut {
        let piece = &samples[from..to];
        match embed(piece) {
            Ok(Some(embedding)) => embedded.push((embedding, start + from, piece.len())),
            Ok(None) => {}
            Err(why) => {
                failed.0 += 1;
                failed.1.get_or_insert(why);
            }
        }
    }
    let of = cut.len();
    let failed = match failed {
        (over, Some(why)) => Some(format!("{over} of {of} pieces' voice not heard: {why}")),
        _ => None,
    };
    (embedded, failed)
}

/// How a piece of a take of theirs sounds, from the speaker model, loaded
/// first if it isn't; none when there's no model or it won't load, which
/// is logged once, or the piece is too short, and why when it fails.
fn embed(
    settings: &Settings,
    speakers: &mut Speakers,
    samples: &[f32],
) -> Result<Option<Vec<f32>>, String> {
    embed_with(settings, speakers, samples, Voices::load)
}

/// `embed`, the speaker model loaded by `load` from its file and the
/// folder it's kept compiled in, which is made first: only a load reads
/// where that is, not each piece. The journal says how long each load
/// took and whether a compiled model was kept for it, so a call whose
/// first take waited for a compile shows.
fn embed_with(
    settings: &Settings,
    speakers: &mut Speakers,
    samples: &[f32],
    load: impl FnOnce(&Path, Option<&Path>) -> Result<Voices, String>,
) -> Result<Option<Vec<f32>>, String> {
    let Some(model) = settings.voices.as_deref() else {
        return Ok(None);
    };
    let loaded = speakers.get(|| {
        let cache = speakers_folder(settings);
        let kept = cache.as_deref().map(holds_a_file);
        let began = Instant::now();
        let voices = load(model, cache.as_deref())?;
        eprintln!(
            "call-transcripts: {}",
            speakers_loaded(began.elapsed(), kept)
        );
        Ok(voices)
    });
    let Some(voices) = loaded else {
        return Ok(None);
    };
    voices.embed(samples)
}

/// The folder the speaker model keeps what it compiles in, made where
/// it isn't there; none with no cache, or where it can't be made, which
/// is said. Kept nowhere the model compiles as it loads, in seconds,
/// and a call's voices are worth more than those.
fn speakers_folder(settings: &Settings) -> Option<PathBuf> {
    let cache = settings.voices_cache()?;
    match std::fs::create_dir_all(&cache) {
        Ok(()) => Some(cache),
        Err(why) => {
            eprintln!(
                "call-transcripts: the speaker model is kept compiled nowhere: making {}: {why}",
                cache.display()
            );
            None
        }
    }
}

/// Whether `folder` holds a file, as one OpenVINO has compiled into does.
fn holds_a_file(folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|held| held.flatten().any(|entry| entry.path().is_file()))
}

/// What the journal says of a load of the speaker model: how long it
/// took, and whether its folder held a compiled model before, `kept`,
/// none where it has no folder.
fn speakers_loaded(took: Duration, kept: Option<bool>) -> String {
    let kept = match kept {
        Some(true) => "a compiled model kept for it already",
        Some(false) => "none kept compiled for it before",
        None => "compiled as it loaded and kept nowhere",
    };
    format!(
        "the speaker model loaded in {:.1} s, {kept}",
        took.as_secs_f64()
    )
}

/// Gives each of their lines the voice its take was grouped into, unless
/// the record names their side for certain, as when one other person was
/// on the call; no more voices than the people known to be on it. Once
/// they're grouped anew, each voice is named where who was in the Meet
/// says so, and then, where this machine `keeps` voices, where a voice
/// kept from an earlier call does. A call whose side is named keeps its
/// voice there instead, for the calls after it (kept/call.rs), unless
/// Joel stopped its transcribing, which lets go what a leg of it that
/// ended before he did kept.
fn tell_apart(book: &Shared, key: &str, writing: &mut Writing, me: &str, keeps: Option<&Keeps>) {
    let (record, seen, stopped) = {
        let book = book.lock();
        let Some(record) = book.record(key).cloned() else {
            return;
        };
        (record, book.attendance(key), book.stopped(key))
    };
    if let Some(keeps) = keeps.filter(|_| stopped) {
        call::let_go(keeps, &record);
    }
    let TheirSide::Unnamed { people } = their_side(&record, me) else {
        if let Some(keeps) = keeps.filter(|_| !stopped) {
            call::keep(keeps, &record, me, by_last_look(writing, &record, &seen));
        }
        return;
    };
    if !give_voices(writing, people) {
        return;
    }
    // None where they couldn't be read, as where none are kept.
    let kept = keeps.and_then(Keeps::read).map(|kept| kept.naming());
    let sounds = kept::of_voices(&writing.heard, &writing.grouped);
    let from = kept.as_deref().map(|kept| FromKept {
        sounds: &sounds,
        kept,
    });
    writing.guesses = give_names(&mut writing.lines, &record, &seen, from.as_ref());
    // Counts alone, never names, so the log holds nothing of the call.
    let voices = |named: bool| {
        let theirs = writing.lines.iter().filter(|line| line.voice.is_some());
        let chosen = theirs.filter(|line| line.name.is_some() || !named);
        chosen
            .filter_map(|line| line.voice)
            .collect::<HashSet<_>>()
            .len()
    };
    eprintln!(
        "call-transcripts: {} of {} voices named, with {} seen in the Meet and {} voices \
         kept, {key}",
        voices(true),
        voices(false),
        seen.present.len(),
        kept.as_ref().map_or(0, Vec::len),
    );
}

/// How much older than a look what it saw of a Meet may be, in
/// milliseconds: the google daemon asks Meet every half minute, and
/// Meet's clock and this one's may be `DRIFT` apart.
const BEHIND: u64 = 30_000 + crate::presence::DRIFT;

/// The pieces of theirs heard by the time the call's Meet was last
/// looked at, less `BEHIND`, for keeping a voice from: someone may have
/// joined since, as `by_presence` leaves out what was said after it for
/// the same cause. None for a Meet never looked at. A look is when the
/// google daemon was asked, not when Meet answered it: while Meet can't
/// be reached the daemon says again what it last heard, for minutes,
/// and someone who joined meanwhile is kept from as the one before.
fn by_last_look<'a>(writing: &'a Writing, record: &Record, seen: &Attendance) -> &'a [Heard] {
    let cut = seen.looked.saturating_sub(BEHIND);
    let ended = |piece: &Piece, heard: &Heard| {
        let since = (piece.start + heard.samples) * 1000 / RATE;
        let since = u64::try_from(since).unwrap_or(u64::MAX);
        record.started.saturating_add(since)
    };
    let pieces = writing.pieces.iter().zip(&writing.heard);
    let by = pieces.take_while(|(piece, heard)| ended(piece, heard) <= cut);
    &writing.heard[..by.count()]
}

/// Who the Meet says each voice is, and which of them it heard say words
/// while it was looked at.
struct InMeet {
    who: Vec<Who>,
    heard: Vec<bool>,
}

/// Gives each line of theirs whose voice is someone for certain that
/// person's name: by who the `record` has on the call and when Meet was
/// `seen` to have each in, and then, for a voice that leaves numbered,
/// `from` the voices kept, where there are any. What can be said of the
/// voices left numbered, and which names came from a kept voice, is
/// given back, for the transcript's note.
fn give_names(
    lines: &mut [Line],
    record: &Record,
    seen: &Attendance,
    from: Option<&FromKept>,
) -> Option<String> {
    let voices = lines.iter().filter_map(|line| line.voice).max()? + 1;
    let in_meet = by_presence(lines, record, seen, voices);
    let named = from.map_or_else(Vec::new, |from| {
        let who = in_meet.as_ref().map(|in_meet| in_meet.who.as_slice());
        call::name(lines, record, seen, who, from)
    });
    // A voice a kept voice named has its lines under that name, so what
    // the Meet could only guess of it needs no saying.
    let guesses = in_meet.and_then(|InMeet { who, mut heard }| {
        for &(voice, _) in &named {
            heard[voice] = false;
        }
        presence::guesses(&who, &heard)
    });
    match (guesses, call::said_of(&named)) {
        (Some(guesses), Some(kept)) => Some(format!("{guesses} {kept}")),
        (guesses, kept) => guesses.or(kept),
    }
}

/// Names each voice the Meet is sure of, and gives back what it says of
/// them all; none for a call whose Meet was never seen, a Tuple call or
/// a Meet in a browser's tab, which says nothing of who was in when.
fn by_presence(
    lines: &mut [Line],
    record: &Record,
    seen: &Attendance,
    voices: usize,
) -> Option<InMeet> {
    if seen.present.is_empty() {
        return None;
    }
    // Someone on the call Meet gave no time for counts as in throughout,
    // so a voice of theirs is never put under another's name.
    let mut present = seen.present.clone();
    for name in &record.people {
        if !present.iter().any(|person| &person.name == name) {
            let name = name.clone();
            present.push(Present {
                name,
                joined: 0,
                left: None,
            });
        }
    }
    let at = |sample: usize| {
        let since = u64::try_from(sample * 1000 / RATE).unwrap_or(u64::MAX);
        record.started.saturating_add(since)
    };
    // What was said after the Meet was last looked at is left out, since
    // someone may have joined since.
    let spoke: Vec<Spoke> = lines
        .iter()
        .filter(|line| line.side == Side::Theirs)
        .filter_map(|line| {
            Some(Spoke {
                voice: line.voice?,
                from: at(line.start),
                to: at(line.end),
            })
        })
        .filter(|take| take.to <= seen.looked)
        .collect();
    let who = presence::who(&present, &spoke, voices);
    for line in lines.iter_mut() {
        if let Some(Who::Is(name)) = line.voice.map(|voice| &who[voice]) {
            line.name = Some(name.clone());
        }
    }
    let heard: Vec<bool> = (0..voices)
        .map(|voice| spoke.iter().any(|take| take.voice == voice))
        .collect();
    Some(InMeet { who, heard })
}

/// What a call's record says of their side, for telling its voices apart.
#[derive(Debug, PartialEq)]
enum TheirSide {
    /// Named for certain, as when one other person was on the call, so
    /// its voices aren't told apart.
    Named,
    /// Not named, so its voices are told apart: at most as many as the
    /// others on the call, where the record knows how many.
    Unnamed { people: Option<usize> },
}

/// What `record` says of their side, Joel, `me`, never among the others.
fn their_side(record: &Record, me: &str) -> TheirSide {
    if record.them(me).is_some() {
        TheirSide::Named
    } else {
        TheirSide::Unnamed {
            people: record.known.map(|_| record.people.len()),
        }
    }
}

/// A call written down whole, put away: kept as it was heard, so one
/// rejoined is told apart whole; no longer among those `told`, so a
/// failure once it's taken up again is told anew; and given to be
/// summed up.
fn put_away(
    calls: &mut HashMap<String, Writing>,
    ended: &mut Vec<(String, Writing)>,
    told: &mut HashSet<String>,
    unsummed: &mut Vec<String>,
    key: String,
) {
    if let Some(writing) = calls.remove(&key) {
        keep(ended, &key, writing);
    }
    told.remove(&key);
    unsummed.push(key);
}

/// Keeps a call that ended as it was heard, embeddings and all, so one
/// rejoined is told apart whole; only the last `KEPT_ENDED` are kept.
fn keep(ended: &mut Vec<(String, Writing)>, key: &str, mut writing: Writing) {
    writing.done.clear();
    ended.push((key.to_owned(), writing));
    if ended.len() > KEPT_ENDED {
        ended.remove(0);
    }
}

/// Gives each line of theirs the voice its pieces were grouped into, at
/// most `people` of them, a piece grouped into none taking the nearest
/// voice of its take's pieces, and splits a line where its pieces' voice
/// changes (split.rs). A call heard whole in this run, rejoins and all, is
/// grouped whole again. Embeddings are kept only in memory, so a call
/// taken up again after a restart has none for what it said before: when
/// that part was told apart its voices stay, and this part's lines stay
/// under Others, since which of those voices each is can't be said, and
/// numbering them anew would call one person two; a voice named then
/// keeps its name. Whether they were grouped anew is given back.
fn give_voices(writing: &mut Writing, people: Option<usize>) -> bool {
    writing.guesses = None;
    if writing.whole {
        for line in &mut writing.lines {
            line.voice = None;
            line.name = None;
        }
    } else if writing
        .lines
        .iter()
        .any(|line| line.voice.is_some() || line.name.is_some())
    {
        return false;
    }
    if writing.heard.len() > voices::MOST_TAKES {
        // Past the cap the shortest pieces go ungrouped and take their
        // take's nearest voice; a take with none left stays under Others,
        // so a transcript whose end does says why here.
        let over = writing.heard.len() - voices::MOST_TAKES;
        let of = writing.heard.len();
        eprintln!("call-transcripts: {over} of {of} pieces left out of telling voices apart");
    }
    writing.grouped = voices::group(&writing.heard, people);
    let takes: Vec<usize> = writing.pieces.iter().map(|piece| piece.take).collect();
    let voiced = pieces::within_takes(&takes, &writing.grouped);
    let mut call = split::Call {
        lines: &mut writing.lines,
        pieces: &mut writing.pieces,
        words: &mut writing.words,
    };
    let split::Splits {
        of,
        split: cut,
        into,
    } = split::by_voice(&mut call, &voiced);
    if of > 0 {
        eprintln!("call-transcripts: {cut} of {of} takes of theirs split by voice, into {into}");
    }
    true
}

/// A call's title, as its record has it.
fn title_of(book: &Shared, key: &str) -> String {
    book.lock()
        .record(key)
        .map(|record| record.title.clone())
        .unwrap_or_default()
}

/// A call taken up again: as this run held it when it ended, embeddings
/// and all, so a rejoin is told apart whole; else as its file has it.
/// Either is told anew of a failure, even one its file says was told: a
/// notice raised before may have been put away, or gone with the daemon
/// before it showed, and a second quiet one costs less than none.
fn taken_up(ended: &mut Vec<(String, Writing)>, book: &Shared, key: &str, me: &str) -> Writing {
    match ended.iter().position(|(kept, _)| kept == key) {
        Some(at) => ended.remove(at).1,
        None => resumed(book, key, me),
    }
}

/// What a call already says, taken up again: what the transcript of a
/// call recorded before the daemon restarted holds, or nothing for a call
/// just begun, which is then heard whole. A line is Joel's only when it's
/// under his name, `me`. Only its Transcript section is read, so the
/// summary's quotes are never lines said twice. A line under a name keeps
/// it only while the record doesn't name their side, since otherwise
/// that name is their side's, not a voice's.
fn resumed(book: &Shared, key: &str, me: &str) -> Writing {
    let Some(record) = book.lock().record(key).cloned() else {
        return Writing {
            whole: true,
            ..Writing::default()
        };
    };
    let file = record
        .transcript
        .as_ref()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .unwrap_or_default();
    let said = filed::transcript(&file);
    let mut lines: Vec<Line> = transcript::read(said, me);
    if their_side(&record, me) == TheirSide::Named {
        for line in &mut lines {
            line.name = None;
        }
    }
    Writing {
        whole: lines.is_empty(),
        read: lines.len(),
        lines,
        unheard: Unheard::read(said),
        ..Writing::default()
    }
}

/// Writes a call's file whole, its transcript under its summary, their
/// side under their name where the record knows it for certain, and
/// says in its record where it is, how it opens and whether it's still
/// being written. The summary is the record's, so writing the
/// transcript again keeps it; a call that's still on has none, since
/// a rejoin lets the last one go. A call with nothing to say yet, no
/// line heard and no take failed, has no file; one whose every take
/// failed has one saying so, which a restart reads back.
fn write(book: &Shared, key: &str, writing: &Writing, me: &str, transcribing: bool) {
    let mut book = book.lock();
    let Some(record) = book.record(key).cloned() else {
        return;
    };
    let file = record.folder.join(TRANSCRIPT);
    let mut opening = record.opening.clone();
    if !writing.lines.is_empty() || writing.unheard.is_some() {
        let them = record.them(me);
        let note = record.note(me);
        let said = transcript_of(writing, me, them.as_deref(), note.as_deref());
        let written = filed::whole(&record.title, record.summary.as_deref(), &said);
        if let Err(why) = write_whole(&file, &written) {
            eprintln!("call-transcripts: writing {}: {why}", file.display());
            return;
        }
        opening = book::opening(&said);
    }
    let transcript = file.exists().then_some(file);
    if record.transcript != transcript
        || record.transcribing != transcribing
        || record.opening != opening
    {
        book.put(Record {
            transcript,
            opening,
            transcribing,
            ..record
        });
    }
}

/// The transcript `writing` holds, under their side's name `them` where
/// it's known and the voices' `note`, after a note of what wasn't heard
/// where some wasn't. Joel's echoes are left out against
/// each take of theirs whole, never its parts, so a take split by voice
/// neither brings back an echo of it nor takes away his answer to it.
/// Lines read back from the file were told when first written, and are
/// kept, since a split take's parts read back can't be joined again.
fn transcript_of(writing: &Writing, me: &str, them: Option<&str>, note: Option<&str>) -> String {
    let (cut, _) = echo::cut_echoes(&writing.lines, &writing.words, said::spoken);
    let heard = split::unechoed(&cut, &writing.pieces, writing.read);
    let guesses = writing.guesses.as_deref();
    let unheard = writing.unheard.map(|unheard| {
        if writing.lines.is_empty() {
            unheard.note_with_none_heard()
        } else {
            unheard.note()
        }
    });
    let notes: Vec<&str> = [unheard.as_deref(), note].into_iter().flatten().collect();
    let notes = (!notes.is_empty()).then(|| notes.join("\n\n"));
    markdown_unechoed(&heard, me, them, notes.as_deref(), guesses)
}

#[cfg(test)]
#[path = "hear_tests.rs"]
mod tests;
