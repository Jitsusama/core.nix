//! The sending end of a bulk stream: the parts a done file of this
//! machine's own names, sent over one stream after another until
//! each lies landed or one is given up.
//!
//! It sends what the landing end asks for and nothing it only
//! believes: a part's line first, then chunks from wherever that end
//! says the part is staged to, so a stream that ended costs the one
//! chunk in flight and the next goes on from there. It holds one
//! chunk of a part in memory. What it keeps of each part
//! ([`Fared`]) is what the landing end answered, so a carry that
//! asks how its parts fared is told what lies there, never what was
//! written to a stream, and is told while they are sent
//! ([`Faring`]). The one file an act handed its asker is sent the
//! same way, from the folder its run left it in
//! ([`Sending::handed`]).

use std::fs;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::MetadataExt as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::io::{AsyncBufRead, AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader};

use super::done::{Named, parts_said};
use super::ground::{Folder, Ground, Unopened};
use super::landing::BULK;
use super::lines::{self, Answered, Chunk, HANDED, Part, Sent, is_name, sum_of};
use super::{CHUNK, CHUNK_TRIES, ahead, unsent};
use crate::carry::through::short_host;

/// How one part fared, as its sender tells whoever asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fared {
    /// The part's file.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// How many of them the landing end last said it holds.
    pub sent: u64,
    /// The sum the landing end hashed from its own disk, once the
    /// part lies whole there.
    pub landed: Option<String>,
    /// The words it was given up in, the landing end's or this
    /// end's own.
    pub refused: Option<String>,
}

/// What one stream came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Over {
    /// Every part lies landed.
    Landed,
    /// A part was given up in words, which [`Fared::refused`] holds:
    /// no stream after this one sends more.
    Refused,
    /// The stream ended with parts still to land: the next goes on
    /// from what is staged.
    Ended {
        /// Whether the landing end said it holds more than it did as
        /// the stream began.
        more: bool,
        /// Why, as the stream's read or write said it.
        why: String,
    },
}

/// How each part of a session fares, read by whoever asks while its
/// sender sends.
#[derive(Debug, Clone, Default)]
pub struct Faring(Arc<Mutex<Vec<Fared>>>);

impl Faring {
    /// What is kept of the parts `named`, in their order, none of
    /// them sent yet.
    pub(super) fn of<'a>(named: impl Iterator<Item = (&'a str, u64)>) -> Self {
        let fared = named
            .map(|(file, bytes)| Fared {
                file: file.to_owned(),
                bytes,
                sent: 0,
                landed: None,
                refused: None,
            })
            .collect();
        Self(Arc::new(Mutex::new(fared)))
    }

    /// Gives the part in hand up in `words`, which are told its
    /// file: the first that neither landed nor was refused.
    pub(super) fn given_up(&self, words: impl FnOnce(&str) -> String) {
        let open = |one: &&mut Fared| one.landed.is_none() && one.refused.is_none();
        let mut fared = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(one) = fared.iter_mut().find(open) {
            one.refused = Some(words(&one.file));
        }
    }

    /// Notes of the part whose file is `file` what `noted` writes of
    /// it, and gives what `noted` gave; none where no part is named
    /// so.
    pub(super) fn note_of<T>(&self, file: &str, noted: impl FnOnce(&mut Fared) -> T) -> Option<T> {
        let mut fared = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        fared.iter_mut().find(|one| one.file == file).map(noted)
    }

    /// How each part fared so far, in the done file's order.
    #[must_use]
    pub fn now(&self) -> Vec<Fared> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Notes of the part at `index` what `noted` writes of it, and
    /// gives what `noted` gave.
    fn note<T>(&self, index: usize, noted: impl FnOnce(&mut Fared) -> T) -> T {
        noted(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner)[index])
    }
}

/// A session's parts being sent from this machine to another.
#[derive(Debug)]
pub struct Sending {
    /// This machine, as its handover and its parts' folder are named.
    here: String,
    /// The machine sent to.
    to: String,
    /// Where this machine keeps the quests' scratch.
    scratch: PathBuf,
    /// The folder the one file an act handed lies in, under the name
    /// it was handed by, where that is what is sent
    /// ([`Self::handed`]) and no session's parts.
    handed: Option<PathBuf>,
    parts: Vec<Part>,
    fared: Faring,
}

impl Sending {
    /// The parts of `session`'s scratch to send to `to`, as the done
    /// file `ground`'s machine holds in its own handover of `quest`
    /// names them.
    ///
    /// # Errors
    ///
    /// The words nothing is sent in, where this machine holds no
    /// such done file or it names a part that is shaped as none.
    pub fn of(ground: &impl Ground, to: &str, quest: &str, session: &str) -> Result<Self, String> {
        let here = short_host(ground.here()).to_owned();
        let unsaid = || unsent::no_parts_said(&here, session);
        Self::named(ground, to, (quest, session), unsaid, |quest| {
            parts_said(quest, &here, session)
        })
    }

    /// The parts of `session`'s pass ahead `pass` to send to `to`,
    /// as the ahead file `ground`'s machine holds in its own
    /// handover of `quest` names them ([`ahead::parts_of`]).
    ///
    /// # Errors
    ///
    /// The words no pass is sent in, where this machine holds no
    /// such ahead file at that pass or it names a part that is
    /// shaped as none.
    pub fn ahead(
        ground: &impl Ground,
        to: &str,
        (quest, session): (&str, &str),
        pass: u64,
    ) -> Result<Self, String> {
        let here = short_host(ground.here()).to_owned();
        let unsaid = || unsent::not_bound(&here, session, to);
        Self::named(ground, to, (quest, session), unsaid, |quest| {
            ahead::parts_of(quest, &here, session, pass)
        })
    }

    /// The parts of `session` to send to `to`, as `said` reads them
    /// named in the scratch of `quest` on `ground`'s machine; or
    /// what `unsaid` says, where it reads none or one that is shaped
    /// as no part.
    fn named(
        ground: &impl Ground,
        to: &str,
        (quest, session): (&str, &str),
        unsaid: impl Fn() -> String,
        said: impl FnOnce(&Folder) -> Option<Vec<Named>>,
    ) -> Result<Self, String> {
        let here = short_host(ground.here()).to_owned();
        if !is_name(quest) || !is_name(session) {
            return Err(unsaid());
        }
        let named = Folder::at(ground.scratch())
            .ok()
            .and_then(|scratch| scratch.within(quest).ok())
            .and_then(|quest| said(&quest))
            .ok_or_else(&unsaid)?;
        let sum = named
            .iter()
            .try_fold(0u64, |sum, one| sum.checked_add(one.bytes))
            .ok_or_else(&unsaid)?;
        let parts: Vec<Part> = named
            .into_iter()
            .map(|one| Part {
                quest: quest.to_owned(),
                session: session.to_owned(),
                file: one.file,
                bytes: one.bytes,
                sha256: one.sha256,
                sum,
            })
            .collect();
        if !parts.iter().all(Part::shaped) {
            return Err(unsaid());
        }
        let fared = Faring::of(parts.iter().map(|part| (part.file.as_str(), part.bytes)));
        Ok(Self {
            here,
            to: to.to_owned(),
            scratch: ground.scratch().to_owned(),
            handed: None,
            parts,
            fared,
        })
    }

    /// The one file an act on `here` handed, to send to `to` for the
    /// scratch of `quest`: the file `name` of `bytes` bytes that
    /// hashes to `sha256`, lying in `folder`, which is no scratch and
    /// named by no done file. It crosses as `<name>.handed`, all the
    /// parts there are; none where a word of it is shaped as none
    /// ([`Part::shaped`]).
    #[must_use]
    pub fn handed(
        (here, to): (&str, &str),
        quest: &str,
        (name, bytes, sha256): (&str, u64, &str),
        folder: PathBuf,
    ) -> Option<Self> {
        let part = Part {
            quest: quest.to_owned(),
            session: name.to_owned(),
            file: format!("{name}{HANDED}"),
            bytes,
            sha256: sha256.to_owned(),
            sum: bytes,
        };
        let fared = Faring::of([(part.file.as_str(), bytes)].into_iter());
        part.shaped().then(|| Self {
            here: short_host(here).to_owned(),
            to: to.to_owned(),
            scratch: PathBuf::new(),
            handed: Some(folder),
            parts: vec![part],
            fared,
        })
    }

    /// The quest and the file of the first part sent, which names a
    /// handed file's send whole.
    #[must_use]
    pub fn first(&self) -> Option<(&str, &str)> {
        let part = self.parts.first()?;
        Some((&part.quest, &part.file))
    }

    /// The machine sent to.
    #[must_use]
    pub fn to(&self) -> &str {
        &self.to
    }

    /// This machine, as its parts' folder is named.
    #[must_use]
    pub fn here(&self) -> &str {
        &self.here
    }

    /// How each part fared so far, in the done file's order.
    #[must_use]
    pub fn fared(&self) -> Vec<Fared> {
        self.fared.now()
    }

    /// How each part fares, for whoever asks while this sends.
    #[must_use]
    pub fn faring(&self) -> Faring {
        self.fared.clone()
    }

    /// Gives the part in hand up in `words`: the first that neither
    /// landed nor was refused, where a stream could not so much as
    /// be dialled or ended too often.
    pub fn given_up(&mut self, words: impl FnOnce(&str) -> String) {
        self.fared.given_up(words);
    }

    /// The words this end gave a part up in, where it gave one up:
    /// the landing end's where that end refused it, else its own.
    #[must_use]
    pub fn refused(&self) -> Option<String> {
        let fared = self.fared.now();
        fared.into_iter().find_map(|one| one.refused)
    }

    /// Sends over one stream, `writing` its lines and `reading` the
    /// landing end's answers, each part that hasn't landed, in turn,
    /// until all have, one is given up, or the stream ends. `heard`
    /// is told of each answer as it is read, so whoever dialled the
    /// stream knows from the first that it reached a landing end.
    pub async fn over(
        &mut self,
        reading: impl AsyncRead + Unpin,
        mut writing: impl AsyncWrite + Unpin,
        mut heard: impl FnMut(),
    ) -> Over {
        let mut reading = Heard {
            reading: BufReader::new(reading),
            heard: &mut heard,
        };
        let reading = &mut reading;
        let mut more = false;
        for index in 0..self.parts.len() {
            if self.fared.note(index, |one| one.landed.is_some()) {
                continue;
            }
            match self
                .part_over(index, reading, &mut writing, &mut more)
                .await
            {
                Ok(true) => {}
                Ok(false) => return Over::Refused,
                Err(error) => {
                    return Over::Ended {
                        more,
                        why: error.to_string(),
                    };
                }
            }
        }
        Over::Landed
    }

    /// Sends the part at `index` until it lands, which is true, or
    /// is given up, which is false; `more` is set once the landing
    /// end says it holds more of it than this end knew.
    ///
    /// # Errors
    ///
    /// When the stream ends, or the landing end answers what no
    /// landing end does.
    async fn part_over(
        &mut self,
        index: usize,
        reading: &mut Heard<impl AsyncBufRead + Unpin, impl FnMut()>,
        writing: &mut (impl AsyncWrite + Unpin),
        more: &mut bool,
    ) -> io::Result<bool> {
        let part = self.parts[index].clone();
        let fared = self.fared.clone();
        if let Err(error) = lines::write(writing, &Sent::Part(part.clone())).await {
            return reading.refused_or(error, &fared, index).await;
        }
        let mut file = None;
        // Where the chunk last sent started, and how many times
        // running the landing end left a chunk from there out.
        let (mut sent_at, mut left_out) = (None, 0);
        loop {
            let staged = match reading.answered().await? {
                Answered::Landed(landed) => {
                    if landed.file != part.file || landed.bytes != part.bytes {
                        return Err(unlike("another part landed than the one sent"));
                    }
                    *more |= fared.note(index, |one| {
                        std::mem::replace(&mut one.sent, part.bytes) < part.bytes
                    });
                    said!(
                        "{} of {} landed on {} over a bulk stream: {} bytes, sha256 {}",
                        part.file,
                        part.quest,
                        self.to,
                        part.bytes,
                        landed.sha256
                    );
                    fared.note(index, |one| one.landed = Some(landed.sha256));
                    return Ok(true);
                }
                Answered::Refused(why) => {
                    fared.note(index, |one| one.refused = Some(why));
                    return Ok(false);
                }
                Answered::Staged(staged) if staged < part.bytes => staged,
                Answered::Staged(_) => {
                    return Err(unlike("more is staged than the part holds"));
                }
            };
            *more |= fared.note(index, |one| {
                std::mem::replace(&mut one.sent, staged) < staged
            });
            if sent_at == Some(staged) {
                left_out += 1;
                if left_out >= CHUNK_TRIES {
                    let why = unsent::chunk_refused(&self.to, &part.file);
                    fared.note(index, |one| one.refused = Some(why));
                    return Ok(false);
                }
            } else {
                left_out = 0;
            }
            let opened = match file.take() {
                Some(opened) => Ok(opened),
                None => self.opened(&part),
            };
            let many = CHUNK.min(part.bytes - staged);
            let read = match opened {
                Ok(opened) => chunk_of(opened, staged, many).await,
                Err(why) => Err(why),
            };
            let bytes = match read {
                Ok((opened, bytes)) => {
                    file = Some(opened);
                    bytes
                }
                Err(why) => {
                    let why = why(&self.here, &part.file);
                    fared.note(index, |one| one.refused = Some(why));
                    return Ok(false);
                }
            };
            let chunk = Chunk {
                at: staged,
                bytes: many,
                sha256: sum_of(&bytes),
            };
            let sent = async {
                lines::write(writing, &Sent::Chunk(chunk)).await?;
                writing.write_all(&bytes).await?;
                writing.flush().await
            };
            if let Err(error) = sent.await {
                return reading.refused_or(error, &fared, index).await;
            }
            sent_at = Some(staged);
        }
    }

    /// `part`'s file on this machine, opened to be read through no
    /// link, where it holds the bytes its done file says, or the
    /// act that handed it said.
    fn opened(&self, part: &Part) -> Result<fs::File, Unsent> {
        let file = match &self.handed {
            Some(folder) => Folder::at(folder)
                .map_err(Unopened::from)
                .and_then(|folder| folder.file(&part.session)),
            None => Folder::at(&self.scratch)
                .map_err(Unopened::from)
                .and_then(|scratch| scratch.within(&part.quest))
                .and_then(|quest| quest.within(BULK))
                .and_then(|bulk| bulk.within(&self.here))
                .and_then(|parts| parts.file(&part.file)),
        };
        let file = match file {
            Ok(file) => file,
            Err(Unopened::Failed(error)) => return Err(unread(error.to_string())),
            Err(Unopened::Link) => return Err(unread("a piece of its path is a link".to_owned())),
            Err(Unopened::Missing) => return Err(unread("it isn't there".to_owned())),
            Err(Unopened::Other) => return Err(unread("it is no plain file".to_owned())),
        };
        let says = part.bytes;
        match file.metadata() {
            // A session may lay a part's name on a file of its
            // machine's that is no part: one that bears another name
            // as well is sent to no machine.
            Ok(held) if held.nlink() != 1 => {
                Err(unread("it bears another name as well".to_owned()))
            }
            Ok(held) if held.len() == says => Ok(file),
            Ok(held) => {
                let holds = held.len();
                Err(Box::new(move |here: &str, file: &str| {
                    unsent::another_length(here, file, holds, says)
                }))
            }
            Err(error) => Err(unread(error.to_string())),
        }
    }
}

/// Why a part isn't sent, as words once its machine and its file
/// are said.
type Unsent = Box<dyn FnOnce(&str, &str) -> String + Send>;

/// That a part's file couldn't be read, for `why`.
fn unread(why: String) -> Unsent {
    Box::new(move |here: &str, file: &str| unsent::unread(here, file, &why))
}

/// The `many` bytes of `file` from `at`, read off the node's own
/// threads, with the file to read the next from.
async fn chunk_of(mut file: fs::File, at: u64, many: u64) -> Result<(fs::File, Vec<u8>), Unsent> {
    let read = tokio::task::spawn_blocking(move || {
        let mut bytes = vec![0; usize::try_from(many).unwrap_or(0)];
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(&mut bytes)?;
        Ok::<_, io::Error>((file, bytes))
    });
    match read.await {
        Ok(Ok(read)) => Ok(read),
        Ok(Err(error)) => Err(unread(error.to_string())),
        Err(error) => Err(unread(error.to_string())),
    }
}

/// What the landing end answers, and who is told of each answer.
struct Heard<R, F> {
    reading: R,
    heard: F,
}

impl<R: AsyncBufRead + Unpin, F: FnMut()> Heard<R, F> {
    /// The landing end's next answer.
    ///
    /// # Errors
    ///
    /// When the stream ended before one, or what came is no answer.
    async fn answered(&mut self) -> io::Result<Answered> {
        let answered = lines::read(&mut self.reading).await?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the stream ended before its answer",
            )
        })?;
        (self.heard)();
        Ok(answered)
    }

    /// What a line that couldn't be written, for `error`, comes to.
    /// A landing end that refuses says so and ends its stream, be it
    /// before it read what this end was writing: its words are then
    /// still to be read, and the part at `index` is given up in
    /// them, which is false. Where it left none the stream ended.
    ///
    /// # Errors
    ///
    /// `error`, where the landing end left no refusal.
    async fn refused_or(
        &mut self,
        error: io::Error,
        fared: &Faring,
        index: usize,
    ) -> io::Result<bool> {
        match self.answered().await {
            Ok(Answered::Refused(why)) => {
                fared.note(index, |one| one.refused = Some(why));
                Ok(false)
            }
            _ => Err(error),
        }
    }
}

/// An answer no landing end gives, in `words`.
fn unlike(words: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, words)
}
