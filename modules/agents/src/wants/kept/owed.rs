//! His answers, kept past a start of the daemon: what he answered an
//! unheard session, and whether the node took it, handed to the
//! service manager as a sealed memory file and handed back to the
//! daemon it starts next. The file of the asks kept says only that he
//! answered and when, since a program he runs may write there; held
//! in memory alone, each start of the daemon lost every answer it
//! owed, and the ask stood again saying he had answered before (six
//! starts on 2026-12-16).
//!
//! A memory file has no path, so nothing writes it by name; sealed,
//! it can be written, grown or shrunk by nobody, its seals least of
//! all; and the manager stores a descriptor only from the unit's main
//! process (`NotifyAccess=main`) and hands it back to that unit alone.
//! So what is read back stands where his answer in the daemon's
//! memory stands, no lower: a program that can pass for the daemon's
//! own unit to its manager can say an answer to the node itself. A
//! descriptor handed back that is no memory file bearing every seal
//! says nothing.
//!
//! Each answer is kept with what it answers: its session's address,
//! the want's id, the sum of what it said and the count of its
//! raising, and is given back only to the ask the file keeps that
//! says all four, so an answer to one asking never settles another
//! under the same want. One that matches none is dropped and said.
//! His words of an answer let go (`let_words.rs`) are kept the same
//! way, with what they answered, and laid back on that ask alone.
//!
//! The store is the manager's, so it ends with his login: past a
//! log-out or a reboot an answer still owed is lost as before, and
//! its ask says so.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::{SocketAddr, UnixDatagram};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use super::{Kept, Stood, id, let_words, raised};
use crate::clock;

/// The name the descriptor is stored under with the service manager.
const NAME: &str = "answers";

/// The first descriptor the manager hands a process it starts.
const FIRST: RawFd = 3;

/// The most of a memory file handed back that is read, well past what
/// the answers to every ask kept come to.
const MOST: u64 = 1 << 20;

/// Every seal a memory file takes: none may write it, grow it, shrink
/// it or seal it otherwise.
const SEALS: libc::c_int =
    libc::F_SEAL_SEAL | libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_WRITE;

/// The words a control message's room is laid out in, more than the
/// one descriptor sent takes.
const ROOM_WORDS: usize = 4;

/// What the service manager was last handed, so it is handed the
/// answers again only where they moved. No part of what is kept: two
/// keeps are alike whatever each last stored.
#[derive(Clone, Debug, Default)]
pub(super) struct Store {
    last: Option<String>,
    /// Whether it is a keep's that holds no answer of his
    /// (`Kept::read_apart`), which the manager is never handed: the
    /// manager holds one store by one name, and a second keep that
    /// took back what it held would lose every answer of his owed.
    apart: bool,
}

impl PartialEq for Store {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Store {
    /// The store of a daemon just started, which the manager handed
    /// `said` back to, or nothing.
    pub(super) fn holding(said: Option<&Value>) -> Self {
        Self {
            last: said.map(held),
            apart: false,
        }
    }

    /// The store of a keep that holds no answer of his: nothing is
    /// handed the manager for it, and nothing taken back.
    pub(super) fn apart() -> Self {
        Self {
            last: None,
            apart: true,
        }
    }

    /// Hands the manager the answers `said` holds (`Kept::answers_said`)
    /// where they moved since it was last handed them; nothing where
    /// no manager started the daemon, as run by hand.
    ///
    /// # Errors
    ///
    /// Why the manager wasn't handed them; they are handed again at
    /// the next move.
    pub(super) fn keep(&mut self, said: &Value) -> io::Result<()> {
        let Some(socket) = std::env::var_os("NOTIFY_SOCKET") else {
            return Ok(());
        };
        let stamp = u64::try_from(clock::now_ms()).unwrap_or(0);
        self.keep_at(&socket, said, stamp)
    }

    /// As `keep`, to the manager listening at `socket`, the file
    /// stamped `stamp`: what it held is taken back first, then the
    /// answers are stored sealed, where there are any. The stamp tells
    /// the newer of two handed back, should the manager ever hold two.
    fn keep_at(&mut self, socket: &OsStr, said: &Value, stamp: u64) -> io::Result<()> {
        let answers = &said["answers"];
        let text = held(said);
        if self.apart || self.last.as_deref() == Some(text.as_str()) {
            return Ok(());
        }
        let to = manager(socket)?;
        let _ = to.send(format!("FDSTOREREMOVE=1\nFDNAME={NAME}").as_bytes())?;
        let ungiven = ungiven_of(said);
        if answers.as_array().is_some_and(|all| !all.is_empty()) || ungiven.is_some() {
            let mut whole = json!({"v": 1, "stamp": stamp, "answers": answers});
            if let Some(ungiven) = ungiven {
                whole["ungiven"] = ungiven.clone();
            }
            let file = sealed(whole.to_string().as_bytes())?;
            sent_with(&to, format!("FDSTORE=1\nFDNAME={NAME}").as_bytes(), &file)?;
        }
        self.last = Some(text);
        Ok(())
    }
}

/// What he answered of answers that reached nobody, as `said` holds
/// it (ungiven.rs's `answers`); none where it holds none, so a store
/// with none is the store it was before there were any.
fn ungiven_of(said: &Value) -> Option<&Value> {
    let ungiven = &said["ungiven"];
    let any = ungiven.as_array().is_some_and(|all| !all.is_empty());
    any.then_some(ungiven)
}

/// All of `said` that the manager is handed, as text, which tells
/// whether it moved since.
fn held(said: &Value) -> String {
    let answers = said["answers"].to_string();
    ungiven_of(said).map_or(answers.clone(), |ungiven| format!("{answers}{ungiven}"))
}

impl Kept {
    /// His answers held, each with what it answers: its session's
    /// address, the want's id, the sum of what it said, the count of
    /// its raising, whether it is a thing beside a first, and whether
    /// the node took it. And his words of each answer let go, with
    /// what they answered and no answer. Beside them, what he
    /// answered of each answer that reached nobody, which is in no
    /// file either (`ungiven`).
    pub(super) fn answers_said(&self) -> Value {
        let answers: Vec<Value> = self
            .asks
            .iter()
            .filter_map(|one| {
                let mut said = json!({
                    "address": one.address,
                    "id": id(&one.record),
                    "sum": one.record["sum"],
                    "raised": raised(&one.record),
                    "beside": one.beside(),
                });
                if let Some(answer) = &one.answer {
                    said["taken"] = json!(one.taken);
                    said["answer"] = answer.clone();
                } else {
                    one.lost_words.as_ref()?.hand(&mut said);
                }
                Some(said)
            })
            .collect();
        json!({"v": 1, "answers": answers, "ungiven": self.ungiven.answers()})
    }
}

/// Gives each ask read from the file (`read`, with whether its answer
/// was lost anew) the answer `said` holds for it, and says in the
/// journal's line how many matched no ask as it was asked, each
/// dropped. An ask given its answer back is as it was before the
/// start: owed its session or taken by the node, and lost by nothing.
/// His words of an answer let go are laid back on the ask that says
/// one was, and why, and are dropped with the rest where none does.
pub(super) fn given_back(read: &mut [(Stood, bool)], said: Option<&Value>) -> Option<String> {
    let answers = said
        .and_then(|said| said["answers"].as_array())
        .map_or(&[][..], Vec::as_slice);
    let mut dropped = 0_usize;
    for kept in answers {
        let words = let_words::Words::handed(kept);
        let its = |(one, _): &&mut (Stood, bool)| {
            one.answer.is_none()
                && (words.is_none() || one.lost_why.is_some() && one.lost_words.is_none())
                && kept["address"] == one.address.as_str()
                && kept["id"] == id(&one.record).as_str()
                && kept["sum"] == one.record["sum"]
                && kept["raised"] == *raised(&one.record)
                && kept["beside"] == one.beside()
        };
        match (read.iter_mut().find(its), kept["answer"].as_object(), words) {
            (Some((one, anew)), Some(answer), None) => {
                one.answer = Some(Value::Object(answer.clone()));
                one.taken = kept["taken"] == true;
                one.lost_at = None;
                one.lost_why = None;
                *anew = false;
            }
            (Some((one, _)), None, words @ Some(_)) => one.lost_words = words,
            _ => dropped += 1,
        }
    }
    (dropped > 0).then(|| {
        format!(
            "agents: {dropped} of the {} answers of his kept past a start of this daemon \
             match no ask kept as it was asked, by its address, want, sum and raising, so \
             each is dropped and given to no session",
            answers.len()
        )
    })
}

/// The answers the manager hands this daemon back at its start, the
/// newest where it hands more than one, with the journal's line for
/// each descriptor handed back under their name that says nothing.
/// Taken once: the descriptors are closed as they are read.
pub(super) fn handed() -> (Option<Value>, Vec<String>) {
    static TAKEN: AtomicBool = AtomicBool::new(false);
    let said = |name: &str| std::env::var(name).unwrap_or_default();
    let fds = named(
        &said("LISTEN_PID"),
        &said("LISTEN_FDS"),
        &said("LISTEN_FDNAMES"),
        std::process::id(),
    );
    if fds.is_empty() || TAKEN.swap(true, Ordering::SeqCst) {
        return (None, Vec::new());
    }
    let mut lines = Vec::new();
    let mut newest: Option<Value> = None;
    for fd in fds {
        // SAFETY: the manager hands this descriptor to this process
        // alone, as LISTEN_PID says, under the name this daemon stores
        // its answers by, and TAKEN lets it be taken here only once.
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        match opened(fd) {
            Ok(said) => {
                let newer = |held: &Value| held["stamp"].as_u64() < said["stamp"].as_u64();
                if newest.as_ref().is_none_or(newer) {
                    newest = Some(said);
                }
            }
            Err(why) => lines.push(format!(
                "agents: a descriptor handed back as his answers kept past a start of this \
                 daemon says nothing: {why}"
            )),
        }
    }
    (newest, lines)
}

/// The descriptors the manager hands the process `own` under the
/// answers' name, by what its environment says (`sd_listen_fds`): the
/// process they are for, how many, and their names in order, the
/// first being `FIRST`. None where they are for another process.
fn named(pid: &str, count: &str, names: &str, own: u32) -> Vec<RawFd> {
    if pid.parse() != Ok(own) {
        return Vec::new();
    }
    let count: usize = count.parse().unwrap_or(0);
    names
        .split(':')
        .take(count)
        .enumerate()
        .filter(|(_, name)| *name == NAME)
        .filter_map(|(at, _)| RawFd::try_from(at).ok())
        .map(|at| FIRST + at)
        .collect()
}

/// A memory file holding `bytes`, sealed against every change.
fn sealed(bytes: &[u8]) -> io::Result<OwnedFd> {
    // SAFETY: the name is a literal ended by its NUL, read only for
    // the call, and the flags are the kernel's own.
    let fd = unsafe {
        libc::memfd_create(
            c"agents-answers".as_ptr(),
            libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: memfd_create gave this descriptor to this call alone.
    let mut file = File::from(unsafe { OwnedFd::from_raw_fd(fd) });
    file.write_all(bytes)?;
    // SAFETY: F_ADD_SEALS takes the seals as a number and no pointer.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_ADD_SEALS, SEALS) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(OwnedFd::from(file))
}

/// What a descriptor handed back holds, read whole from its start,
/// where it is a memory file bearing every seal; why it says nothing
/// otherwise. A descriptor of another kind bears no seals at all.
fn opened(fd: OwnedFd) -> Result<Value, String> {
    // SAFETY: F_GET_SEALS reads the descriptor's seals and no pointer.
    let seals = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_GET_SEALS) };
    if seals < 0 || seals & SEALS != SEALS {
        return Err("it is no memory file sealed against every change".to_owned());
    }
    let mut file = File::from(fd);
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(0))
        .and_then(|_| file.take(MOST).read_to_end(&mut bytes))
        .map_err(|why| format!("it can't be read: {why}"))?;
    serde_json::from_slice(&bytes).map_err(|why| format!("it holds no answers: {why}"))
}

/// A socket that speaks to the service manager listening at `socket`,
/// a path, or a name of no path where it begins with an at sign.
fn manager(socket: &OsStr) -> io::Result<UnixDatagram> {
    let to = UnixDatagram::unbound()?;
    match socket.as_bytes().strip_prefix(b"@") {
        Some(name) => to.connect_addr(&SocketAddr::from_abstract_name(name)?)?,
        None => to.connect(Path::new(socket))?,
    }
    Ok(to)
}

/// Sends `text` over `to` with the descriptor `file` beside it, which
/// the one receiving takes as a descriptor of its own.
fn sent_with(to: &UnixDatagram, text: &[u8], file: &OwnedFd) -> io::Result<()> {
    let mut said = libc::iovec {
        iov_base: text.as_ptr().cast_mut().cast(),
        iov_len: text.len(),
    };
    let mut room = [0_u64; ROOM_WORDS];
    let width = u32::try_from(size_of::<RawFd>()).map_err(io::Error::other)?;
    // SAFETY: CMSG_SPACE and CMSG_LEN only reckon a length.
    let (space, length) = unsafe { (libc::CMSG_SPACE(width), libc::CMSG_LEN(width)) };
    let space = usize::try_from(space).map_err(io::Error::other)?;
    if space > size_of_val(&room) {
        return Err(io::Error::other(
            "a descriptor takes more room than is laid",
        ));
    }
    // SAFETY: a message header of all zeroes is one that names nothing.
    let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
    message.msg_iov = &raw mut said;
    message.msg_iovlen = 1;
    message.msg_control = room.as_mut_ptr().cast();
    message.msg_controllen = space;
    // SAFETY: the header's control is `room`, laid out in words and
    // found above to hold one descriptor's message, so its first
    // header and that header's data lie within it.
    unsafe {
        let header = libc::CMSG_FIRSTHDR(&raw const message);
        (*header).cmsg_level = libc::SOL_SOCKET;
        (*header).cmsg_type = libc::SCM_RIGHTS;
        (*header).cmsg_len = usize::try_from(length).map_err(io::Error::other)?;
        libc::CMSG_DATA(header)
            .cast::<RawFd>()
            .write_unaligned(file.as_raw_fd());
    }
    // SAFETY: the message points at `said` and `room`, which both
    // outlive the call, and `to` is an open socket.
    let sent = unsafe { libc::sendmsg(to.as_raw_fd(), &raw const message, libc::MSG_NOSIGNAL) };
    if sent < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
