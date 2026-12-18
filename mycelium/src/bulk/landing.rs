//! The landing end of a bulk stream: the process sshd started for a
//! pinned key's `bulk` ask, which lays each part a sender names
//! where this machine keeps it, or refuses it in words.
//!
//! It takes a part only where a done file this machine already holds,
//! in the handover of the machine the key proved, names it with those
//! bytes and that sum: so no machine drops a file here that a carry
//! didn't say first, by the share. A file an act handed its asker is
//! no carry's, and is taken only where a session of the scratch
//! wrote that it awaits it ([`super::awaited`]); a part of a pass
//! ahead is no carry's yet, and is taken only where the ahead file
//! held from that machine names it ([`super::ahead`]). It reads the
//! disk before it takes a byte, stages what comes beside where the
//! part is to lie, a chunk at a time and only once the chunk's sum
//! holds, and hashes the part whole from the disk before it moves it
//! in. Whatever ends the stream, what is staged stays, and the next
//! stream goes on from there. As a part comes to lie whole, and
//! every other its session's done file names lies whole beside it,
//! its ground is told ([`Ground::whole_landed`]): a session at rest
//! has no turn of its own to lay them by.
//!
//! The same landing is the dialling end's where it fetched
//! ([`super::fetching`]): the end it reached says the sender's lines
//! and this one answers them ([`landed`]). And a pinned key's stream
//! that opens by asking a fetch is handed to the end that serves
//! one ([`super::serving`]), which sends and lands nothing.

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::time::SystemTime;

use serde::de::DeserializeOwned;
use sha2::Digest as _;
use tokio::io::{AsyncBufRead, AsyncRead, AsyncReadExt as _, AsyncWrite, BufReader};

use super::done::{Named, parts_said};
use super::ground::{Folder, Ground, Lock, Unopened, locked};
use super::lines::{
    self, AHEAD, Answered, Chunk, Landed, Part, Said, Sent, hex, is_name, names_a_part, sum_of,
};
use super::refusals::{self, hundredths};
use super::{CHUNK, LEFT_FOR, PART_PAST, SERVED_MOST, WHOLE_PAST, ahead, awaited, whole};
use crate::carry::through::short_host;

/// The folder of a quest's scratch its parts lie in, outside the
/// handover, so the share never weighs them.
pub const BULK: &str = "bulk";

/// What a part's file is named while it is staged, after its own
/// name.
pub const PARTIAL: &str = ".partial";

/// How many bytes are staged between two syncs of the staged file to
/// its disk, so a machine that loses power keeps all but this much
/// of what it answered as staged.
const SYNCED_EVERY: u64 = 64 * 1024 * 1024;

/// How much of a part is hashed from the disk at a read.
const HASHED_AT_ONCE: usize = 1024 * 1024;

/// The folder of a node's state the streams landing now are counted
/// in, a lock each.
const SERVING: &str = "bulk-serving";

/// Lands the bulk stream `from` sends, the machine a pinned key
/// proved, reading its lines from `reading` and answering on
/// `writing`, until it ends or is refused.
///
/// # Errors
///
/// When the stream itself can't be read or written. A part refused,
/// and a stream that ends midway, are no error: the one is answered
/// in words and the other leaves what is staged for the next.
pub async fn land(
    ground: &impl Ground,
    from: &str,
    reading: impl AsyncRead + Unpin,
    mut writing: impl AsyncWrite + Unpin,
) -> io::Result<()> {
    let mut reading = BufReader::with_capacity(64 * 1024, reading);
    let from = short_host(from);
    let _served = match served(ground, from) {
        Ok(served) => served,
        Err(why) => return lines::write(&mut writing, &Answered::Refused(why)).await,
    };
    left_taken_away(ground, from);
    // A stream's first line says which end sends.
    let first = match lines::read::<Sent>(&mut reading).await {
        Ok(Some(Sent::Fetch(fetch))) => {
            return super::serving::serve(ground, from, &fetch, reading, writing).await;
        }
        first => first.map(|said| said.map(Said::from)),
    };
    landed::<Sent>(
        ground,
        from,
        Some(first),
        &mut reading,
        &mut writing,
        |_, _| {},
    )
    .await
    .map(|_| ())
}

/// How a stream this end landed came to its end.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Closed {
    /// The end that sent said no more.
    Ended,
    /// This end refused a line, in these words, which it answered.
    Refused(String),
    /// The end that sent, one a fetch reached, gave up in these
    /// words.
    GivenUp(String),
}

/// Lands the lines `from` sends on `reading`, each a `Line`, with
/// `first` where the stream's first line was read already, and
/// answers each on `writing`, until the stream ends or a line is
/// refused. `told` is told of each answer, with the file of the part
/// it is of where it is of one.
///
/// # Errors
///
/// When the stream itself can't be read or written.
pub(super) async fn landed<Line: DeserializeOwned + Into<Said>>(
    ground: &impl Ground,
    from: &str,
    mut first: Option<io::Result<Option<Said>>>,
    reading: &mut (impl AsyncBufRead + Unpin),
    writing: &mut (impl AsyncWrite + Unpin),
    mut told: impl FnMut(Option<&str>, &Answered),
) -> io::Result<Closed> {
    let mut laying: Option<Laying> = None;
    // The hypha and the session of the part last named: a chunk
    // follows its part.
    let mut of = None;
    let mut chunk = Vec::new();
    let no_line = || Answered::Refused(refusals::no_line(ground.here()));
    loop {
        let read = match first.take() {
            Some(first) => first,
            None => lines::read::<Line>(reading)
                .await
                .map(|said| said.map(Into::into)),
        };
        let said = match read {
            Ok(Some(said)) => said,
            Ok(None) => return Ok(Closed::Ended),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                let why = refusals::no_line(ground.here());
                lines::write(writing, &Answered::Refused(why.clone())).await?;
                return Ok(Closed::Refused(why));
            }
            Err(error) => return Err(error),
        };
        let (file, answer) = match (said, laying.take()) {
            (Said::Refused(why), _) => return Ok(Closed::GivenUp(why)),
            (Said::Part(part), _) => {
                let file = part.file.clone();
                of = Some((part.quest.clone(), part.session.clone()));
                let answer = match Laying::of(ground, from, part) {
                    Ok(Begun::Laid(landed)) => Answered::Landed(landed),
                    Ok(Begun::Staged(begun)) => begun.answered(ground, from, &mut laying),
                    Err(why) => Answered::Refused(why),
                };
                (Some(file), answer)
            }
            // A fetch is a stream's first line, and a chunk follows
            // its part.
            (Said::Fetch(_), _) | (Said::Chunk(_), None) => (None, no_line()),
            (Said::Chunk(said), Some(mut begun)) => {
                let file = begun.part.file.clone();
                let answer = if begun.follows(&said) {
                    // One chunk is all of a part this end holds.
                    chunk.resize(usize::try_from(said.bytes).unwrap_or(0), 0);
                    if let Err(error) = reading.read_exact(&mut chunk).await {
                        // The stream ended within a chunk: none of it
                        // is staged, and the next goes on from here.
                        return ended_within(error);
                    }
                    match begun.stage(&said, &chunk) {
                        Ok(()) => begun.answered(ground, from, &mut laying),
                        Err(why) => Answered::Refused(refusals::unwritten(
                            ground.here(),
                            &begun.part.file,
                            &why.to_string(),
                        )),
                    }
                } else {
                    let staged = begun.staged;
                    Answered::Refused(refusals::not_there(ground.here(), &file, staged))
                };
                (Some(file), answer)
            }
        };
        told(file.as_deref(), &answer);
        let written = lines::write(writing, &answer).await;
        // Told whether or not the answer reached the end that sent:
        // the part lies whole either way, and a stream that ended
        // here finds it laid at its next dial and tells again.
        if let (Answered::Landed(_), Some((quest, session))) = (&answer, &of)
            && whole::landed(ground.scratch(), quest, from, session).is_some()
        {
            ground.whole_landed(quest, session, from);
        }
        written?;
        if let Answered::Refused(why) = answer {
            return Ok(Closed::Refused(why));
        }
    }
}

/// A stream that ended within a chunk's bytes ended as one between
/// two lines does; any other failure of its read is the stream's.
fn ended_within(error: io::Error) -> io::Result<Closed> {
    if error.kind() == io::ErrorKind::UnexpectedEof {
        Ok(Closed::Ended)
    } else {
        Err(error)
    }
}

/// This stream counted among those `ground`'s machine lands now, and
/// as the one from `from`, until what is returned is dropped; or the
/// words it is refused in, where as many land as may or one from
/// `from` does. A stream that serves a fetch is counted so too, as
/// is one this machine dialled to fetch over.
pub(super) fn served(ground: &impl Ground, from: &str) -> Result<(Lock, Lock), String> {
    let here = ground.here();
    // A name that is no machine's holds no lock's name and no folder's.
    if !is_name(from) {
        return Err(refusals::no_done_file(here, from, "any part"));
    }
    let folder = ground.state().join(SERVING);
    let failed =
        |error: io::Error| refusals::unwritten(here, "its streams' locks", &error.to_string());
    let pair = locked(&folder, &format!("from.{from}.lock"))
        .map_err(failed)?
        .ok_or_else(|| refusals::one_a_pair(here, from))?;
    for slot in 0..SERVED_MOST {
        if let Some(served) = locked(&folder, &format!("stream.{slot}.lock")).map_err(failed)? {
            return Ok((served, pair));
        }
    }
    Err(refusals::all_taken(here))
}

/// Takes away each part from `from`, staged or laid, under any quest's
/// scratch on `ground`'s machine, that was last written to more than
/// [`LEFT_FOR`] ago: what a carry that failed before its start left,
/// which no arrival will take. Only a file named as a part is
/// ([`names_a_part`]) goes: a scratch is its sessions' to write, and
/// whatever else one laid there is its own. A folder or a file that
/// can't be read is left for the next stream.
pub(super) fn left_taken_away(ground: &impl Ground, from: &str) {
    let Ok(scratch) = Folder::at(ground.scratch()) else {
        return;
    };
    let now = SystemTime::now();
    for quest in scratch.names().unwrap_or_default() {
        let parts = scratch
            .within(&quest)
            .and_then(|quest| quest.within(BULK))
            .and_then(|bulk| bulk.within(from));
        let Ok(parts) = parts else {
            continue;
        };
        for name in parts.names().unwrap_or_default() {
            let stale = names_a_part(&name)
                && parts
                    .written(&name)
                    .and_then(|written| now.duration_since(written).ok())
                    .is_some_and(|age| age > LEFT_FOR);
            if stale && parts.remove(&name).is_ok() {
                said!(
                    "took away {name} of {quest}, which {from} sent over a bulk stream and \
                     nothing wrote to or took for a day"
                );
            }
        }
    }
}

/// A part as a stream began it here.
enum Begun {
    /// It lies whole already, its sum held.
    Laid(Landed),
    /// It is staged, wholly or in part or not at all.
    Staged(Laying),
}

/// A part being laid: what its done file names, the folder it is to
/// lie in, and how much of it is staged there.
struct Laying {
    part: Part,
    folder: Folder,
    /// The staged file, opened to be added to at its end.
    file: fs::File,
    staged: u64,
    /// How many bytes were staged since the file was last synced.
    unsynced: u64,
}

impl Laying {
    /// Begins laying `part`, which `from` sent, on `ground`'s machine,
    /// or says in a refusal's words why it isn't: no done file held
    /// names it so, no ahead file where it is a pass ahead's, or no
    /// session awaits it where an act handed it ([`told`]), its bulk
    /// folder is no real folder owned as expected, or the disk would
    /// be too full.
    fn of(ground: &impl Ground, from: &str, part: Part) -> Result<Begun, String> {
        let here = ground.here();
        let unnamed = || unnamed(here, from, &part);
        if !part.shaped() {
            return Err(unnamed());
        }
        let scratch = Folder::at(ground.scratch()).map_err(|_| unnamed())?;
        let quest = scratch.within(&part.quest).map_err(|_| unnamed())?;
        let largest = told(here, &quest, from, &part)?;
        let folder = bulk_folder(ground, &quest, from, &part.quest)?;
        let unwritten =
            |error: io::Error| refusals::unwritten(here, &part.file, &error.to_string());
        if let Some(landed) = laid(&folder, &part).map_err(unwritten)? {
            return Ok(Begun::Laid(landed));
        }
        let partial = format!("{}{PARTIAL}", part.file);
        let held = held_of(&folder, &part).map_err(unwritten)?;
        let unopened = |unopened: Unopened| match unopened {
            Unopened::Link => refusals::a_link(here, &part.quest),
            Unopened::Failed(error) => unwritten(error),
            Unopened::Missing | Unopened::Other => unwritten(io::Error::other(
                "what is staged of it is no plain file of one name",
            )),
        };
        let mut staged = match folder.file(&partial) {
            Ok(file) => file.metadata().map_err(unwritten)?.len(),
            Err(Unopened::Missing) => 0,
            Err(other) => return Err(unopened(other)),
        };
        if staged > part.bytes {
            // More than the part holds is none of it.
            folder.remove(&partial).map_err(unwritten)?;
            staged = 0;
        }
        // The disk is read before a byte is taken, and before the
        // staged file is so much as made.
        let disk = ground.disk().map_err(unwritten)?;
        let (used, size) = (u128::from(disk.used), disk.size);
        let whole = used + u128::from(part.sum) + u128::from(largest);
        if !held && whole > hundredths(size, WHOLE_PAST) {
            let parts = (part.sum, largest);
            return Err(refusals::disk_first(here, (disk.used, size), parts));
        }
        let left = part.bytes - staged;
        if used + u128::from(left) > hundredths(size, PART_PAST) {
            return Err(refusals::disk_each(
                here,
                &part.file,
                (disk.used, size),
                left,
            ));
        }
        let file = folder.staged(&partial).map_err(unopened)?;
        if file.metadata().map_err(unwritten)?.len() != staged {
            let changed = io::Error::other("what is staged of it changed as it was opened");
            return Err(unwritten(changed));
        }
        Ok(Begun::Staged(Self {
            part,
            folder,
            file,
            staged,
            unsynced: 0,
        }))
    }

    /// Whether `chunk` is the next of this part: it starts where the
    /// part is staged to, holds something and no more than a chunk
    /// may, and ends within the part.
    fn follows(&self, chunk: &Chunk) -> bool {
        chunk.at == self.staged
            && (1..=CHUNK).contains(&chunk.bytes)
            && chunk.bytes <= self.part.bytes - self.staged
    }

    /// Stages `bytes`, the chunk `said` names, where their sum holds;
    /// a chunk whose sum doesn't is left out, the part staged as far
    /// as it was.
    fn stage(&mut self, said: &Chunk, bytes: &[u8]) -> io::Result<()> {
        if sum_of(bytes) != said.sha256 {
            return Ok(());
        }
        self.file.write_all(bytes)?;
        self.staged += said.bytes;
        self.unsynced += said.bytes;
        if self.unsynced >= SYNCED_EVERY {
            self.file.sync_data()?;
            self.unsynced = 0;
        }
        Ok(())
    }

    /// What this part answers now: how far it is staged, kept in
    /// `laying` to be gone on with, or, once it is staged whole, that
    /// it landed or why it didn't.
    fn answered(self, ground: &impl Ground, from: &str, laying: &mut Option<Self>) -> Answered {
        if self.staged < self.part.bytes {
            let staged = self.staged;
            *laying = Some(self);
            return Answered::Staged(staged);
        }
        let here = ground.here();
        let Self {
            part, folder, file, ..
        } = self;
        let partial = format!("{}{PARTIAL}", part.file);
        let moved = file
            .sync_all()
            .and_then(|()| summed(&folder, &partial))
            .and_then(|sum| {
                if sum != part.sha256 {
                    folder.remove(&partial)?;
                    return Ok(None);
                }
                folder.rename(&partial, &part.file)?;
                Ok(Some(sum))
            });
        match moved {
            Ok(Some(sha256)) => {
                said!(
                    "{} of {} landed from {from} over a bulk stream: {} bytes, sha256 {sha256}",
                    part.file,
                    part.quest,
                    part.bytes
                );
                Answered::Landed(Landed {
                    file: part.file,
                    bytes: part.bytes,
                    sha256,
                })
            }
            Ok(None) => Answered::Refused(refusals::another_sum(here, &part.file)),
            Err(error) => {
                Answered::Refused(refusals::unwritten(here, &part.file, &error.to_string()))
            }
        }
    }
}

/// The bytes of the largest part this machine, `here`, was told to
/// expect with `part`, which `from` sent into the scratch `quest`: as
/// a done file names a session's parts ([`named_by_a_done_file`]),
/// or, for a file an act handed, its own bytes where a session of
/// the scratch wrote that it awaits it and takes that many
/// ([`awaited::most`]); else the words it is refused in. A part of
/// a pass ahead is told by its session's ahead file, where that
/// stands at the part's pass ([`ahead::parts_of`]), and by no done
/// file.
fn told(here: &str, quest: &Folder, from: &str, part: &Part) -> Result<u64, String> {
    if !part.handed() {
        let said = match part.ahead() {
            Some(pass) => ahead::parts_of(quest, from, &part.session, pass),
            None => parts_said(quest, from, &part.session),
        };
        return said
            .and_then(|said| among(&said, part))
            .ok_or_else(|| unnamed(here, from, part));
    }
    match awaited::most(quest, from, &part.session) {
        None => Err(refusals::not_awaited(here, from, &part.file)),
        Some(most) if part.bytes > most => {
            Err(refusals::past_awaited(here, &part.file, part.bytes, most))
        }
        Some(_) => Ok(part.bytes),
    }
}

/// What `here` says of `part`, which `from` sent, where no file it
/// holds from there names it so: the done file of its session, or
/// the ahead file where it is a pass ahead's.
fn unnamed(here: &str, from: &str, part: &Part) -> String {
    if part.ahead().is_some() {
        refusals::no_ahead_file(here, from, &part.file)
    } else {
        refusals::no_done_file(here, from, &part.file)
    }
}

/// The bytes of the largest of the parts `said`, those the done file
/// of `part`'s session names or, of a pass ahead, its ahead file,
/// as held here from the machine that sent it: where they name
/// `part`'s file with its bytes and its sum among parts whose bytes
/// add to the sum `part` says; none where any of that fails.
fn among(said: &[Named], part: &Part) -> Option<u64> {
    let (mut sum, mut largest, mut named) = (0u64, 0u64, false);
    for one in said {
        sum = sum.checked_add(one.bytes)?;
        largest = largest.max(one.bytes);
        named |= one.file == part.file && one.bytes == part.bytes && one.sha256 == part.sha256;
    }
    (named && sum == part.sum).then_some(largest)
}

/// The folder parts from `from` lie in under the scratch `quest`,
/// `bulk/<from>`, each piece made where it isn't there and opened
/// through no link; or the words a part of the quest `id` is refused
/// in, where a piece is a link or no folder owned as expected.
fn bulk_folder(
    ground: &impl Ground,
    quest: &Folder,
    from: &str,
    id: &str,
) -> Result<Folder, String> {
    let here = ground.here();
    let refused = |unopened: Unopened| match unopened {
        Unopened::Link => refusals::a_link(here, id),
        Unopened::Missing | Unopened::Other | Unopened::Failed(_) => refusals::not_owned(here, id),
    };
    let expected = quest.owned().map_err(|error| refused(error.into()))?;
    // Judged before anything is made in it, by what was opened.
    let as_expected = |folder: &Folder| match folder.owned() {
        Ok(found) if found.as_expected(ground.account(), &expected) => Ok(()),
        _ => Err(refusals::not_owned(here, id)),
    };
    let bulk = quest.made_within(BULK).map_err(refused)?;
    as_expected(&bulk)?;
    let folder = bulk.made_within(from).map_err(refused)?;
    as_expected(&folder)?;
    Ok(folder)
}

/// `part` as it lies whole in `folder` already, where a file of its
/// name holds its bytes and hashes to its sum; one that doesn't is
/// taken away, as no part its done file names.
fn laid(folder: &Folder, part: &Part) -> io::Result<Option<Landed>> {
    match folder.file(&part.file) {
        Ok(file) if file.metadata()?.len() == part.bytes => {
            if summed(folder, &part.file)? == part.sha256 {
                return Ok(Some(Landed {
                    file: part.file.clone(),
                    bytes: part.bytes,
                    sha256: part.sha256.clone(),
                }));
            }
        }
        Err(Unopened::Missing) => return Ok(None),
        Err(Unopened::Failed(error)) => return Err(error),
        Ok(_) | Err(Unopened::Link | Unopened::Other) => {}
    }
    folder.remove(&part.file)?;
    Ok(None)
}

/// Whether `folder` holds anything yet, staged or laid, of the
/// parts `part` is one of: its session's, or of a pass ahead that
/// pass's alone, since each pass is bytes the disk holds beside the
/// pass before. A session whose first part came before is judged by
/// each part's line of the disk alone.
fn held_of(folder: &Folder, part: &Part) -> io::Result<bool> {
    let session = &part.session;
    let parts = match part.ahead() {
        Some(pass) => format!("{session}{AHEAD}{pass}."),
        None => format!("{session}.scratch."),
    };
    let names = folder.names()?;
    Ok(names.iter().any(|name| {
        name.starts_with(&parts)
            && folder
                .file(name)
                .is_ok_and(|file| file.metadata().is_ok_and(|held| held.len() > 0))
    }))
}

/// The SHA-256 of the plain file `name` in `folder`, read from its
/// disk a piece at a time.
fn summed(folder: &Folder, name: &str) -> io::Result<String> {
    let mut file = folder.file(name).map_err(|unopened| match unopened {
        Unopened::Failed(error) => error,
        Unopened::Link | Unopened::Missing | Unopened::Other => {
            io::Error::new(io::ErrorKind::InvalidData, "it is no plain file")
        }
    })?;
    let mut sum = sha2::Sha256::new();
    let mut piece = vec![0; HASHED_AT_ONCE];
    loop {
        let read = file.read(&mut piece)?;
        if read == 0 {
            return Ok(hex(&sum.finalize()));
        }
        sum.update(&piece[..read]);
    }
}
