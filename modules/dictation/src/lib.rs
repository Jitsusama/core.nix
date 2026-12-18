//! What the programs that hear and see build on, beside dictation's own
//! crate (../service): call-transcripts (bin/call-transcripts), which
//! writes down what's said on a call with Parakeet (parakeet.rs), tells
//! the far end's voices apart (voices.rs) and sums it up with a language
//! model (language.rs), its hearing measured by word error rate (wer.rs);
//! screen-text (bin/screen-text), which reads the words in screenshots;
//! meaning (bin/meaning), which finds the launcher's things and pictures
//! by what they mean; and noise-cancelled (bin/noise-cancelled), which
//! offers each microphone again with its noise taken out. screen-text and
//! meaning share its reading of pictures (picture.rs) and its hearing of
//! the folders they're kept in (watch.rs), and they and call-transcripts
//! serve the shell alike (daemon.rs).
//!
//! OpenVINO's calls, the cache of what's compiled, the spectrogram, WAV
//! files and the microphone Joel picked are dictation's crate's, named
//! here as this crate's own so each program reads them as it did when the
//! two were one. Dictation's service is built from that crate alone, so
//! nothing changed here restarts it.

pub mod daemon;
pub mod echo;
pub mod graph;
pub mod language;
pub mod parakeet;
pub mod picture;
pub mod pieces;
pub mod takes;
pub mod transcript;
pub mod voices;
pub mod watch;
pub mod wer;

pub use dictation_service::{cache, genai, mel, microphone, npu, openvino, wav};
