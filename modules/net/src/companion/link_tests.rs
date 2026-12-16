//! Companion Link's frames, and pairing through them against the same
//! stand-in accessory `HomeKit`'s pairing cases use, behind an Apple TV's
//! framing.

use std::collections::VecDeque;
use std::io::Cursor;

use ring::rand::SystemRandom;

use super::*;
use crate::homekit::pairing::tests::{Accessory, controller};
use crate::homekit::pairing::{self, Missed};

const SOON: Duration = Duration::from_secs(5);

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex"))
        .collect()
}

/// A stand-in Apple TV: each frame written to it is read whole, its kind
/// kept, and its pairing step handed to `behind`, whose answer comes back
/// as a frame of `answers` kind, or of the next kind the step should get.
struct AppleTv<E> {
    behind: E,
    written: Vec<u8>,
    sent: Vec<(u8, Opack)>,
    answers: Option<u8>,
    reading: VecDeque<u8>,
}

impl<E: Exchange> AppleTv<E> {
    fn new(behind: E) -> Self {
        AppleTv {
            behind,
            written: Vec::new(),
            sent: Vec::new(),
            answers: None,
            reading: VecDeque::new(),
        }
    }
}

impl<E: Exchange> Write for AppleTv<E> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(bytes);
        let (kind, payload) = receive(&mut Cursor::new(self.written.split_off(0)), SOON)?;
        let said = Opack::read(&payload).expect("net writes OPACK");
        let step = said
            .get("_pd")
            .and_then(Opack::data)
            .expect("a pairing step")
            .to_vec();
        let path = if kind <= frame::SETUP_NEXT {
            "/pair-setup"
        } else {
            "/pair-verify"
        };
        let answer = self.behind.post(path, &step)?;
        let next = if kind <= frame::SETUP_NEXT {
            frame::SETUP_NEXT
        } else {
            frame::VERIFY_NEXT
        };
        let answered = Opack::map([("_pd", Opack::Data(answer))]).bytes();
        send(&mut self.reading, self.answers.unwrap_or(next), &answered)?;
        self.sent.push((kind, said));
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<E> Read for AppleTv<E> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.reading.read(buffer)
    }
}

#[test]
fn a_frame_says_its_kind_then_its_length_in_three_bytes() {
    assert_eq!(header(0x08, 0x01_0203), Some([0x08, 1, 2, 3]), "big-endian");
    assert_eq!(
        header(0x08, LONGEST + 1),
        None,
        "past three bytes is refused"
    );
}

#[test]
fn a_frame_reads_back_and_one_too_long_or_cut_short_is_refused() {
    let mut written = Vec::new();
    send(&mut written, frame::SETUP_NEXT, b"abc").expect("sent");
    assert_eq!(
        receive(&mut Cursor::new(&written), SOON).ok(),
        Some((frame::SETUP_NEXT, b"abc".to_vec())),
        "it reads back"
    );
    let cases = [
        (
            vec![0x08, 0x10, 0, 1],
            io::ErrorKind::InvalidData,
            "a frame past a megabyte",
        ),
        (
            vec![0x08, 0, 0, 3, b'a'],
            io::ErrorKind::UnexpectedEof,
            "a frame cut short",
        ),
    ];
    for (bytes, kind, why) in cases {
        let error = receive(&mut Cursor::new(bytes), SOON).expect_err(why);
        assert_eq!(error.kind(), kind, "{why}");
    }
}

#[test]
fn an_apple_tv_pairs_by_the_code_its_screen_shows_through_its_frames() {
    let mut apple_tv = AppleTv::new(Accessory::new("4821"));
    let controller = controller();
    let random = SystemRandom::new();
    let begun = pairing::begin(&mut Plain(&mut apple_tv, SOON)).expect("begun");
    let paired = pairing::finish(
        &mut Plain(&mut apple_tv, SOON),
        &begun,
        "4821",
        &controller,
        &random,
    )
    .expect("paired");
    assert_eq!(
        paired.id, apple_tv.behind.id,
        "net keeps the Apple TV's name"
    );
    let kinds: Vec<u8> = apple_tv.sent.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        kinds,
        [frame::SETUP_START, frame::SETUP_NEXT, frame::SETUP_NEXT],
        "the first step starts pair-setup, and the two after go on with it"
    );
    assert!(
        apple_tv
            .sent
            .iter()
            .all(|(_, said)| said.get("_pwTy") == Some(&Opack::Int(1))),
        "each step says it proves a code shown on screen"
    );
}

#[test]
fn the_first_step_is_written_as_pyatv_writes_it_but_for_its_items_order() {
    let mut apple_tv = AppleTv::new(Accessory::new("4821"));
    pairing::begin(&mut Plain(&mut apple_tv, SOON)).expect("begun");
    let (_, said) = &apple_tv.sent[0];
    assert_eq!(
        said.bytes(),
        hex("e2435f706476060101000100455f7077547909"),
        "pyatv's M1 with HAP's state before its method"
    );
}

#[test]
fn an_answer_of_another_kind_is_refused_as_unlike_companion_link() {
    let mut apple_tv = AppleTv::new(Accessory::new("4821"));
    apple_tv.answers = Some(frame::VERIFY_NEXT);
    let missed = pairing::begin(&mut Plain(&mut apple_tv, SOON)).expect_err("refused");
    assert!(
        matches!(&missed, Missed::Unreached(error) if error.kind() == io::ErrorKind::InvalidData),
        "a verify frame answering setup isn't its answer: {missed:?}"
    );
}

#[test]
fn only_pairings_two_steps_go_by_frame() {
    let mut apple_tv = AppleTv::new(Accessory::new("4821"));
    let error = Plain(&mut apple_tv, SOON)
        .post("/pairings", &[])
        .expect_err("refused");
    assert_eq!(
        error.kind(),
        io::ErrorKind::Unsupported,
        "no frame removes a pairing"
    );
}
