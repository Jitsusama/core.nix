//! Parakeet TDT 0.6B v3, NVIDIA's speech model, through OpenVINO, which
//! call-transcripts hears with: on 200 lines of AMI's meetings it misheard
//! 16.5% of words against Whisper small's 21.0%, and took no longer.
//! Dictation keeps Whisper, whose words file spells Joel's names.
//!
//! Four models make it: the spectrogram, the encoder, the decoder (the
//! prediction network) and the joint network. The encoder, the one that
//! costs, runs on the NPU when there is one, at the priority it's given;
//! the rest run on the CPU on a thread each, since the decoder and the
//! joint run once a token or a frame on so little that a hop to an
//! accelerator, or across every core, costs more than the work.
//!
//! The export reads 15 s at a time. Call-transcripts' takes are cut to fit
//! one (takes.rs), since a word at a window's edge can be lost; a longer
//! sound is still heard, as windows of 15 s, the decoder's state carried
//! from one to the next so a window's first word follows the last one's.
//! Decoding is greedy, as TDT's is: at each frame the joint names a token
//! and how many frames to move on, a blank writes nothing, and a frame
//! writes at most `MOST_PER_FRAME`. Each token's frame says when its word
//! was said, so a take can be split where its voice changes.
//!
//! The model knows 25 languages, and now and then heard English as
//! another ("Look at all this stuff man" once came out as "Legal, ne?"),
//! so it's held to English: no token with a letter outside ASCII, and no
//! special token, is ever chosen.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod vocab;

use crate::cache;
use crate::openvino::{Core, Input, Priority, Request, Result};
use vocab::Vocab;

/// The rate it hears at.
pub const RATE: usize = 16_000;
/// The samples the export reads at once: 15 s.
pub const WINDOW: usize = 15 * RATE;
/// The spectrogram's mel bands, and its frames for a window.
const MELS: i64 = 128;
const MEL_FRAMES: i64 = 1501;
/// The encoder's width, and the decoder's: its output and each layer of
/// its two layers' state.
const ENCODED: usize = 1024;
const PREDICTED: usize = 640;
const LAYERS: usize = 2;
/// How many frames each of the joint's durations moves on, in its order.
const DURATIONS: [usize; 5] = [0, 1, 2, 3, 4];
/// The most tokens one frame writes before the next is read, so a frame
/// that keeps naming a token and no move can't write forever.
const MOST_PER_FRAME: usize = 10;
/// The samples an encoder frame stands for, 80 ms: the spectrogram's
/// 10 ms hop, eight of which the encoder makes one.
const FRAME: usize = 8 * RATE / 100;
/// The encoder's frames for a window when it steps by FRAME: three
/// halvings of the spectrogram's 1501 frames, each rounding up.
const STEPPED: usize = 188;

/// A word heard, the sample of the sound it starts at, by the frame its
/// first piece was written on, and how loud it was there, in dB of full
/// scale, so an echo can be told from its source by which is louder.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub at: usize,
    pub level: f32,
}

/// How long a word's loudness is measured over from its start: a quarter
/// second, as long as a short word, so a word's level is its own.
const LOUDNESS: usize = RATE / 4;

/// How loud `audio` is over `LOUDNESS` from sample `at`, in dB of full
/// scale; silence, or nothing past the end, is near -120 dB rather than
/// minus infinity, so levels stay comparable.
fn level(audio: &[f32], at: usize) -> f32 {
    let span = audio
        .get(at..(at + LOUDNESS).min(audio.len()))
        .unwrap_or_default();
    let energy: f32 = span.iter().map(|s| s * s).sum();
    #[expect(clippy::cast_precision_loss, reason = "a quarter second's samples")]
    let power = energy / span.len().max(1) as f32;
    10.0 * (power + 1e-12).log10()
}

/// Parakeet, loaded and compiled.
pub struct Parakeet {
    mel: Request,
    encoder: Request,
    decoder: Request,
    joint: Request,
    vocab: Vocab,
    _core: Core,
    /// Where the encoder runs.
    pub device: String,
}

/// How long hearing a take's steps took.
pub struct Timings {
    pub mel: Duration,
    pub encoder: Duration,
    pub decoder: Duration,
    pub tokens: usize,
}

impl Timings {
    /// The timings in a line, with where the encoder ran.
    #[must_use]
    pub fn describe(&self, device: &str) -> String {
        format!(
            "mel {} ms, encoder {} ms on {device}, decoder {} ms for {} tokens",
            self.mel.as_millis(),
            self.encoder.as_millis(),
            self.decoder.as_millis(),
            self.tokens
        )
    }
}

/// The decoder's output and its state, which it's given back each step.
struct Predicted {
    out: Vec<f32>,
    h: Vec<f32>,
    c: Vec<f32>,
}

impl Parakeet {
    /// Parakeet from the export in `dir`, the encoder on `device`, or on
    /// the CPU when that device can't take it, at `priority` on the NPU.
    /// Its compiled models are kept in a folder of `cache` for this model
    /// and build, and every other folder there removed once it loads, so
    /// the program using it needs a cache of its own.
    ///
    /// # Errors
    ///
    /// When a file is missing or neither device takes the encoder.
    pub fn load(
        dir: &Path,
        device: &str,
        cache: Option<&Path>,
        priority: Priority,
    ) -> Result<Self> {
        let kept = cache.map(|cache| Self::kept(dir, device, cache));
        let parakeet = Self::load_in(dir, device, kept.as_deref(), priority)?;
        if let (Some(cache), Some(kept)) = (cache, &kept) {
            cache::forget_others(cache, kept);
        }
        Ok(parakeet)
    }

    /// The folder of `cache` that `load` keeps the models compiled for
    /// `dir` on `device` by this build in, and leaves when it removes
    /// the rest (`cache::forget_others`). What else a program compiles
    /// for the same build it keeps in a folder of its own inside this
    /// one, to stay through a load and go when this folder does.
    pub fn kept(dir: &Path, device: &str, cache: &Path) -> PathBuf {
        cache::kept(cache, &Self::parts(dir, device))
    }

    /// Whether the models for `dir` on `device` are compiled in `cache`
    /// for this build, so a load needn't compile them: the folder `load`
    /// keeps them in holds a file. OpenVINO writes each model there once
    /// it's compiled, so a compile cut short still counts, and the next
    /// load compiles only what's missing. A folder there holds another
    /// model's, and says nothing of these.
    pub fn compiled(dir: &Path, device: &str, cache: Option<&Path>) -> bool {
        cache.is_some_and(|cache| {
            std::fs::read_dir(Self::kept(dir, device, cache))
                .is_ok_and(|held| held.flatten().any(|entry| entry.path().is_file()))
        })
    }

    /// Whether to compile the models for `dir` on `device` ahead of need:
    /// only on an NPU the machine has, which `npu` says, and only while
    /// nothing is compiled for this build. The NPU's compile takes a
    /// minute; without one the encoder compiles for the CPU as it loads,
    /// and compiling it early only held 2.4 GB, which filled a desktop
    /// VM's memory on 12 November.
    pub fn worth_compiling(dir: &Path, device: &str, cache: Option<&Path>, npu: bool) -> bool {
        device != "CPU" && npu && !Self::compiled(dir, device, cache)
    }

    /// What the compiled models' folder is keyed on besides the build.
    fn parts<'a>(dir: &'a Path, device: &'a str) -> [&'a [u8]; 2] {
        [dir.as_os_str().as_encoded_bytes(), device.as_bytes()]
    }

    fn load_in(dir: &Path, device: &str, cache: Option<&Path>, priority: Priority) -> Result<Self> {
        let vocab = std::fs::read_to_string(dir.join("parakeet_v3_vocab.json"))
            .map_err(|e| format!("reading parakeet_v3_vocab.json: {e}"))
            .and_then(|json| Vocab::parse(&json))?;
        let core = Core::new(cache)?;
        let file = |name: &str| dir.join(format!("parakeet_{name}.xml"));
        let part = |name: &str| core.read(&file(name));
        let mel = core.compile(&part("melspectogram")?, "CPU", priority)?;
        // The encoder, a gigabyte, is compiled from its file, so what's
        // cached is found without first hashing all of it.
        let encoder = file("encoder");
        let (encoder, device) = match core.compile_file(&encoder, device, priority) {
            Ok(compiled) => (compiled, device.to_owned()),
            Err(error) if device != "CPU" => {
                eprintln!("parakeet: the encoder runs on the CPU: {error}");
                (
                    core.compile_file(&encoder, "CPU", priority)?,
                    "CPU".to_owned(),
                )
            }
            Err(error) => return Err(error),
        };
        let decoder = core.compile_on_one_thread(&part("decoder")?)?;
        let joint = core.compile_on_one_thread(&part("joint")?)?;
        Ok(Self {
            mel: mel.request()?,
            encoder: encoder.request()?,
            decoder: decoder.request()?,
            joint: joint.request()?,
            vocab,
            _core: core,
            device,
        })
    }

    /// What's said in 16 kHz audio of any length, and how long it took.
    ///
    /// # Errors
    ///
    /// When a run of any of the models fails.
    pub fn transcribe(&mut self, audio: &[f32]) -> Result<(String, Timings)> {
        let (tokens, timings) = self.decode(audio)?;
        let tokens: Vec<usize> = tokens.iter().map(|&(token, _)| token).collect();
        Ok((self.vocab.text(&tokens), timings))
    }

    /// The words said in 16 kHz audio of any length, each with where it
    /// starts, so a take can be split where its voice changes; they spell
    /// what `transcribe` hears, a space between each.
    ///
    /// # Errors
    ///
    /// When a run of any of the models fails.
    pub fn transcribe_words(&mut self, audio: &[f32]) -> Result<(Vec<Word>, Timings)> {
        let (tokens, timings) = self.decode(audio)?;
        Ok((self.vocab.words(&tokens, |at| level(audio, at)), timings))
    }

    /// The tokens written over `audio`, each with the sample it was
    /// written at, and how long it took.
    fn decode(&mut self, audio: &[f32]) -> Result<(Vec<(usize, usize)>, Timings)> {
        let mut timings = Timings {
            mel: Duration::ZERO,
            encoder: Duration::ZERO,
            decoder: Duration::ZERO,
            tokens: 0,
        };
        let mut tokens = Vec::new();
        // The prediction network starts from blank, once a take.
        let started = Instant::now();
        let mut predicted = self.predict(
            self.vocab.blank(),
            &Predicted {
                out: Vec::new(),
                h: vec![0.0; LAYERS * PREDICTED],
                c: vec![0.0; LAYERS * PREDICTED],
            },
        )?;
        timings.decoder += started.elapsed();
        for (number, window) in audio.chunks(WINDOW).enumerate() {
            let started = Instant::now();
            let (mel, mel_frames) = self.spectrogram(window)?;
            let after_mel = Instant::now();
            let frames = self.encode(&mel, mel_frames)?;
            let after_encoder = Instant::now();
            let mut steps = Steps {
                parakeet: self,
                frames: &frames,
                predicted,
            };
            tokens.extend(
                greedy(frames.len(), &mut steps)?
                    .into_iter()
                    .map(|(token, frame)| (token, sample_of(number, frame))),
            );
            predicted = steps.predicted;
            timings.mel += after_mel - started;
            timings.encoder += after_encoder - after_mel;
            timings.decoder += after_encoder.elapsed();
        }
        timings.tokens = tokens.len();
        Ok((tokens, timings))
    }

    /// A window's spectrogram, its frames that hold sound counted.
    fn spectrogram(&mut self, window: &[f32]) -> Result<(Vec<f32>, i64)> {
        let mut signal = vec![0.0; WINDOW];
        signal[..window.len()].copy_from_slice(window);
        let length = i64::try_from(window.len()).map_err(|_| "a window too long")?;
        self.mel.infer(&[
            Input::F32("input_signals", &[1, i64_of(WINDOW)], &signal),
            Input::I64("input_length", &[1], &[length]),
        ])?;
        // The spectrogram's output has no name, so it's read by its place.
        let (_, mel) = self.mel.output_at(0)?;
        let frames = first(&self.mel.integers("seq_len")?)?;
        Ok((mel, frames))
    }

    /// The encoder's frames for a spectrogram, each `ENCODED` wide, as
    /// many as hold sound.
    fn encode(&mut self, mel: &[f32], mel_frames: i64) -> Result<Vec<Vec<f32>>> {
        let length = i32::try_from(mel_frames).map_err(|_| "too many frames")?;
        let (shape, encoded) = self.encoder.run(
            &[
                Input::F32("melspectogram", &[1, MELS, MEL_FRAMES], mel),
                Input::I32("melspectogram_length", &[1], &[length]),
            ],
            "encoder_output",
            None,
        )?;
        let count = first(&self.encoder.integers("encoder_output_length")?)?;
        let [_, width, all] = shape[..] else {
            return Err(format!("the encoder's output is shaped {shape:?}"));
        };
        let (width, all) = (usize_of(width)?, usize_of(all)?);
        if width != ENCODED {
            return Err(format!("the encoder's output is {width} wide"));
        }
        // It's checked here, on every window, rather than only where words
        // are timed, so each check that runs the real model proves it.
        steps_by_frame(all)?;
        // The output is laid out a dimension at a time, every frame's value
        // for each, so each frame is gathered across them.
        Ok((0..usize_of(count)?.min(all))
            .map(|t| (0..width).map(|d| encoded[d * all + t]).collect())
            .collect())
    }

    /// The decoder's output and state once it's read `token` after `was`.
    fn predict(&mut self, token: usize, was: &Predicted) -> Result<Predicted> {
        let state = [i64_of(LAYERS), 1, i64_of(PREDICTED)];
        let (_, out) = self.decoder.run(
            &[
                Input::I64("targets", &[1, 1], &[i64_of(token)]),
                Input::F32("h_in", &state, &was.h),
                Input::F32("c_in", &state, &was.c),
            ],
            "decoder_output",
            None,
        )?;
        let (_, h) = self.decoder.output("h_out", None)?;
        let (_, c) = self.decoder.output("c_out", None)?;
        Ok(Predicted { out, h, c })
    }

    /// The joint's scores for a frame after what the decoder last read.
    fn join(&mut self, frame: &[f32], predicted: &[f32]) -> Result<Vec<f32>> {
        let (_, logits) = self.joint.run(
            &[
                Input::F32("encoder_outputs", &[1, 1, i64_of(ENCODED)], frame),
                Input::F32("decoder_outputs", &[1, 1, i64_of(PREDICTED)], predicted),
            ],
            "logits",
            None,
        )?;
        Ok(logits)
    }
}

/// What greedy decoding asks of the model, so it can be tested without one.
trait Model {
    /// The vocabulary's tokens are those below this; this one is blank.
    fn blank(&self) -> usize;
    /// Whether `token` may be written.
    fn allowed(&self, token: usize) -> bool;
    /// The joint's scores for `frame`: a token's each, then each duration's.
    fn join(&mut self, frame: usize) -> Result<Vec<f32>>;
    /// Gives the decoder `token`, written.
    fn predict(&mut self, token: usize) -> Result<()>;
}

/// A window's frames, decoded with the decoder's state carried in.
struct Steps<'a> {
    parakeet: &'a mut Parakeet,
    frames: &'a [Vec<f32>],
    predicted: Predicted,
}

impl Model for Steps<'_> {
    fn blank(&self) -> usize {
        self.parakeet.vocab.blank()
    }

    fn allowed(&self, token: usize) -> bool {
        self.parakeet.vocab.allowed(token)
    }

    fn join(&mut self, frame: usize) -> Result<Vec<f32>> {
        self.parakeet.join(&self.frames[frame], &self.predicted.out)
    }

    fn predict(&mut self, token: usize) -> Result<()> {
        self.predicted = self.parakeet.predict(token, &self.predicted)?;
        Ok(())
    }
}

/// The tokens written over `frames` frames, greedily, each with the frame
/// it was written on: at each frame the likeliest token allowed, or
/// blank, and the likeliest move on. A token that names no move stays on
/// the frame for another, up to `MOST_PER_FRAME`; a blank that names none
/// moves on one.
fn greedy(frames: usize, model: &mut impl Model) -> Result<Vec<(usize, usize)>> {
    let blank = model.blank();
    let mut tokens = Vec::new();
    let (mut t, mut written) = (0, 0);
    while t < frames {
        let scores = model.join(t)?;
        if scores.len() != blank + 1 + DURATIONS.len() {
            return Err(format!("the joint gave {} scores", scores.len()));
        }
        let token = likeliest(&scores[..=blank], |id| id == blank || model.allowed(id));
        let mut step = DURATIONS[likeliest(&scores[blank + 1..], |_| true)];
        if token != blank {
            tokens.push((token, t));
            model.predict(token)?;
            written += 1;
        }
        if step == 0 && (token == blank || written >= MOST_PER_FRAME) {
            step = 1;
        }
        if step > 0 {
            t += step;
            written = 0;
        }
    }
    Ok(tokens)
}

/// The place of the highest of `scores` that `allowed` lets through.
fn likeliest(scores: &[f32], allowed: impl Fn(usize) -> bool) -> usize {
    scores
        .iter()
        .enumerate()
        .filter(|&(id, _)| allowed(id))
        .fold((0, f32::NEG_INFINITY), |best, (id, &score)| {
            if score > best.1 { (id, score) } else { best }
        })
        .0
}

/// Whether an encoder that gives `all` frames a window steps by FRAME.
/// Word times rest on it, so one that steps otherwise is refused rather
/// than misplacing every word.
fn steps_by_frame(all: usize) -> Result<()> {
    if all == STEPPED {
        Ok(())
    } else {
        Err(format!(
            "the encoder gave {all} frames a window, not {STEPPED}, so it doesn't step by 80 ms"
        ))
    }
}

/// The sample of a take that window `number`'s encoder frame `frame`
/// starts at.
fn sample_of(number: usize, frame: usize) -> usize {
    number * WINDOW + frame * FRAME
}

fn first(values: &[i64]) -> Result<i64> {
    values
        .first()
        .copied()
        .ok_or_else(|| "a length with no value".to_owned())
}

fn i64_of(n: usize) -> i64 {
    i64::try_from(n).expect("a size Parakeet uses fits in 64 bits")
}

fn usize_of(n: i64) -> Result<usize> {
    usize::try_from(n).map_err(|_| format!("a negative size, {n}"))
}

#[cfg(test)]
mod tests {
    use super::vocab::tests::vocab;
    use super::*;

    #[test]
    fn parakeet_is_compiled_once_its_own_folder_holds_models() {
        let cache = std::env::temp_dir().join(format!("parakeet-compiled-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        let dir = Path::new("/models/parakeet");
        assert!(
            !Parakeet::compiled(dir, "NPU", Some(&cache)),
            "an empty cache was taken for compiled"
        );
        let other = cache::kept(&cache, &[dir.as_os_str().as_encoded_bytes(), b"GPU"]);
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("encoder.blob"), b"compiled").unwrap();
        assert!(
            !Parakeet::compiled(dir, "NPU", Some(&cache)),
            "models compiled for another device were taken for this one's"
        );
        let kept = Parakeet::kept(dir, "NPU", &cache);
        std::fs::create_dir_all(kept.join("speakers")).unwrap();
        std::fs::write(kept.join("speakers").join("titanet.blob"), b"compiled").unwrap();
        assert!(
            !Parakeet::compiled(dir, "NPU", Some(&cache)),
            "another model's, kept in a folder inside its own, were taken for Parakeet's"
        );
        std::fs::write(kept.join("encoder.blob"), b"compiled").unwrap();
        assert!(
            Parakeet::compiled(dir, "NPU", Some(&cache)),
            "its own folder's models weren't found"
        );
        assert!(
            !Parakeet::compiled(dir, "NPU", None),
            "with no cache nothing is kept, so nothing is compiled ahead"
        );
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn parakeet_compiles_ahead_only_on_an_npu_the_machine_has() {
        let cache = std::env::temp_dir().join(format!("parakeet-ahead-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);
        let dir = Path::new("/models/parakeet");
        assert!(
            Parakeet::worth_compiling(dir, "NPU", Some(&cache), true),
            "an NPU with nothing compiled wasn't compiled for ahead"
        );
        assert!(
            !Parakeet::worth_compiling(dir, "NPU", Some(&cache), false),
            "with no NPU, Parakeet would be compiled ahead on the CPU"
        );
        assert!(
            !Parakeet::worth_compiling(dir, "CPU", Some(&cache), true),
            "set to the CPU, Parakeet would be compiled ahead"
        );
        let kept = cache::kept(&cache, &[dir.as_os_str().as_encoded_bytes(), b"NPU"]);
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(kept.join("encoder.blob"), b"compiled").unwrap();
        assert!(
            !Parakeet::worth_compiling(dir, "NPU", Some(&cache), true),
            "compiled already, it would be compiled again"
        );
        let _ = std::fs::remove_dir_all(&cache);
    }

    /// A model whose joint gives each frame's scores from a script, a
    /// token and a move a call, and that notes what the decoder was given.
    struct Scripted {
        vocab: Vocab,
        // For each call to join: the frame it's expected at, the token
        // scored highest, and the duration's place scored highest.
        script: Vec<(usize, usize, usize)>,
        // A token scored second, to show a refused one's place is taken.
        runner_up: usize,
        joined: usize,
        predicted: Vec<usize>,
    }

    impl Scripted {
        fn new(script: &[(usize, usize, usize)]) -> Self {
            Self {
                vocab: vocab(),
                script: script.to_vec(),
                runner_up: 3,
                joined: 0,
                predicted: Vec::new(),
            }
        }
    }

    impl Model for Scripted {
        fn blank(&self) -> usize {
            self.vocab.blank()
        }

        fn allowed(&self, token: usize) -> bool {
            self.vocab.allowed(token)
        }

        fn join(&mut self, frame: usize) -> Result<Vec<f32>> {
            let (at, token, step) = self.script[self.joined];
            assert_eq!(frame, at, "call {} read the wrong frame", self.joined);
            self.joined += 1;
            let mut scores = vec![0.0; self.blank() + 1 + DURATIONS.len()];
            scores[self.runner_up] = 1.0;
            scores[token] = 2.0;
            scores[self.blank() + 1 + step] = 1.0;
            Ok(scores)
        }

        fn predict(&mut self, token: usize) -> Result<()> {
            self.predicted.push(token);
            Ok(())
        }
    }

    #[test]
    fn a_token_and_its_move_are_followed() {
        // Frame 0 writes "hello" and moves two on; frame 2 writes "wor"
        // and stays; then "ld" and moves on one, to the last frame's blank.
        let mut model = Scripted::new(&[(0, 2, 2), (2, 3, 0), (2, 4, 1), (3, 8, 1)]);
        let tokens = greedy(4, &mut model).unwrap();
        assert_eq!(
            tokens,
            [(2, 0), (3, 2), (4, 2)],
            "the tokens, or the frames they were written on, were wrong"
        );
        assert_eq!(model.predicted, [2, 3, 4]);
    }

    #[test]
    fn a_words_level_is_the_sounds_over_the_quarter_second_from_it() {
        // A tenth of full scale is -20 dB; the quiet stretch before the
        // word, and the silence a quarter second after it starts, aren't it.
        let mut audio = vec![0.001; RATE];
        audio[RATE / 4..RATE / 2].fill(0.1);
        audio[RATE / 2..].fill(0.0);
        let near = |at: usize, db: f32| (level(&audio, at) - db).abs() < 0.01;
        assert!(
            near(RATE / 4, -20.0),
            "a word at -20 dB measured {}",
            level(&audio, RATE / 4)
        );
        assert!(
            near(0, -60.0),
            "a quiet stretch measured {}",
            level(&audio, 0)
        );
        assert!(
            level(&audio, RATE / 2) < -100.0 && level(&audio, 2 * RATE) < -100.0,
            "silence, or past the sound's end, wasn't as quiet as can be"
        );
    }

    #[test]
    fn a_frame_is_timed_from_the_takes_start_through_its_window() {
        assert_eq!(sample_of(0, 3), 3 * 1280, "a frame isn't 80 ms");
        assert_eq!(
            sample_of(2, 1),
            2 * 15 * RATE + 1280,
            "a later window's frame isn't timed from the take's start"
        );
    }

    #[test]
    fn an_encoder_stepping_otherwise_than_by_a_frame_is_refused() {
        let halved = (0..3).fold(usize::try_from(MEL_FRAMES).unwrap(), |n, _| n.div_ceil(2));
        assert_eq!(
            STEPPED, halved,
            "STEPPED isn't the spectrogram's frames halved thrice"
        );
        assert_eq!(
            steps_by_frame(STEPPED),
            Ok(()),
            "the shipped encoder's step was refused"
        );
        for all in [94, 187, 189, 376] {
            assert!(
                steps_by_frame(all).is_err(),
                "an encoder giving {all} frames a window wasn't refused"
            );
        }
    }

    #[test]
    fn a_blank_naming_no_move_moves_on_one() {
        let mut model = Scripted::new(&[(0, 8, 0), (1, 8, 0), (2, 8, 0)]);
        assert_eq!(
            greedy(3, &mut model).unwrap(),
            [] as [(usize, usize); 0],
            "a blank wrote a token"
        );
        assert_eq!(model.predicted, [] as [usize; 0]);
    }

    #[test]
    fn a_frame_writes_at_most_its_share() {
        let mut script = vec![(0, 2, 0); MOST_PER_FRAME];
        script.push((1, 8, 1));
        let mut model = Scripted::new(&script);
        assert_eq!(
            greedy(2, &mut model).unwrap(),
            [(2, 0); MOST_PER_FRAME],
            "a frame wrote more than its share, or on another frame"
        );
    }

    #[test]
    fn a_token_outside_english_gives_way_to_the_next() {
        // "é" and "<|nospeech|>" score highest, so the runner up is written.
        let mut model = Scripted::new(&[(0, 5, 1), (1, 1, 1)]);
        assert_eq!(
            greedy(2, &mut model).unwrap(),
            [(3, 0), (3, 1)],
            "a token outside English was written, or not on its frame"
        );
    }

    #[test]
    fn a_joint_of_the_wrong_size_is_refused() {
        struct Short;
        impl Model for Short {
            fn blank(&self) -> usize {
                8
            }
            fn allowed(&self, _: usize) -> bool {
                true
            }
            fn join(&mut self, _: usize) -> Result<Vec<f32>> {
                Ok(vec![0.0; 9])
            }
            fn predict(&mut self, _: usize) -> Result<()> {
                Ok(())
            }
        }
        assert!(
            greedy(1, &mut Short).is_err(),
            "a joint with no scores for its durations was read"
        );
    }
}
