//! What dictation (main.rs) hears with: Whisper (speech.rs), which writes
//! down what Joel says, and the small language model that tidies a take
//! where that's asked for (tidy.rs). Under them are OpenVINO's calls
//! (openvino.rs, genai.rs), the cache of what's compiled (cache.rs), the
//! spectrogram (mel.rs), WAV files (wav.rs) and the microphone Joel picked
//! (microphone.rs), which the crate above builds on too: call-transcripts,
//! screen-text, meaning and noise-cancelled (../../src/lib.rs).
//!
//! Nothing here names that crate, so a change to its own files leaves
//! dictation's service as built, and a switch leaves it running. A change
//! here restarts the service, whichever crate it was made for, so what
//! only the crate above runs belongs there. What it alone runs and is
//! still here reaches OpenVINO's own calls, which this crate keeps to
//! itself: a request started and waited on (`openvino_started.rs`), and
//! in openvino.rs a compile on one thread, a model's inputs fixed, and an
//! output read by its place or as whole numbers.

pub mod cache;
pub mod genai;
pub mod mel;
pub mod microphone;
pub mod openvino;
pub mod speech;
pub mod tidy;
pub mod vocab;
pub mod wav;
pub mod whisper;
pub mod words;

/// Whether the machine has an NPU, which shows as an accel device. Only
/// its compile is slow enough to do ahead of need; without one a model
/// compiles for the CPU as quickly as it loads, so loading it early would
/// only take memory for nothing.
#[must_use]
pub fn npu() -> bool {
    std::fs::read_dir("/dev/accel").is_ok_and(|mut entries| entries.next().is_some())
}
