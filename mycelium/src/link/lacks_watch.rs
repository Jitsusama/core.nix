//! The watch of the queue's record that says what a session started
//! on this machine would lack, which has each link of the node say
//! its machine anew the moment what the record says of that moves.
//!
//! The record says what a session started on its machine would
//! lack, a token its account doesn't hold among it, and a machine
//! that lacks anything is placed no session but one that tolerates
//! it. A link said its machine as it began and at each keep, a
//! minute apart, so a machine started from stopped and fed its
//! token as its first link came up was read by every other node as
//! lacking it for up to a minute more, each ask of it refused
//! meanwhile. Nothing polls for it: the node watches the record's
//! folder, reads the record at a change that names it, and where
//! what it says is lacked is another than it read last, wakes its
//! links ([`Asks::lacks_moved`]), each of which says its machine
//! once. The keep stays beneath as the floor: for a machine whose
//! watch can't be made, and for a record nobody kept within two
//! minutes, which no change says.
//!
//! What the record says is summed ([`sum_of`]) once a look, for
//! every link: each is woken with the sum, and one that last said a
//! machine of that sum measures nothing. The record is written
//! again each few seconds with what it held, which wakes nothing.
//! What is first read is said as a move, once the watch is made, so
//! a record that changed as the node started is never left unsaid;
//! a link that opens after weighs it and says nothing more.
//!
//! A record that flaps is read no oftener than once in
//! [`WAKES_APART`], and what it says last is always read: a change
//! heard inside that second waits for its end.
//!
//! The end of a link another machine dialled runs apart from the
//! node, which writes it a line over the connection that carries
//! its asks where the link said it reads one (`carried/moved.rs`):
//! it weighs the sum as an end the node keeps does.
//!
//! Known wrong: a machine that declares itself within another says
//! nothing of what it lacks, so an end of its links measures once for a
//! move of a record its node is told of and says nothing.

use super::here_watch::{self, Unwatched, WAKES_APART};
use super::starts::Asks;
use crate::facts::{Machine, Sources};
use crate::room;

/// The sum of what a machine says a session started there would
/// lack: `lacks`, its names in the order said, and `unsaid`, why it says
/// none. Compared for sameness alone, by the node that reads the
/// record and by each end that said a machine, and never read as a
/// count or a list: a number below two to the fifty-third, which
/// any reader of JSON holds whole.
#[must_use]
pub fn sum_of(lacks: Option<&[String]>, unsaid: Option<&str>) -> u64 {
    // FNV-1a, which is the same in every build: the node that sums
    // a record and the end that sums a machine may be two.
    let mut sum: u64 = 0xcbf2_9ce4_8422_2325;
    let mut fold = |byte: u8| {
        sum ^= u64::from(byte);
        sum = sum.wrapping_mul(0x0100_0000_01b3);
    };
    // Each part opens with whether it is said, and each name ends
    // on a byte no text holds, so no two readings fold the same
    // bytes.
    fold(u8::from(lacks.is_some()));
    for name in lacks.unwrap_or_default() {
        name.bytes().for_each(&mut fold);
        fold(0xff);
    }
    fold(u8::from(unsaid.is_some()));
    unsaid.unwrap_or_default().bytes().for_each(&mut fold);
    sum & ((1 << 53) - 1)
}

/// The sum of what `machine` says a session started there would
/// lack, as an end says it with the machine ([`sum_of`]).
pub(super) fn sum_said(machine: &Machine) -> u64 {
    let room = machine.room.as_ref();
    sum_of(
        room.and_then(|room| room.lacks.as_deref()),
        room.and_then(|room| room.lacks_unsaid.as_deref()),
    )
}

/// What the queue's record that speaks for the machine `sources`
/// name sums to now, read as a measure of the machine reads it: the
/// record its node is told of, or told of none the one it finds,
/// once anything of that name is there.
fn sum_read(sources: &Sources) -> u64 {
    let speaks = sources.told_queue.as_deref().or_else(|| sources.found());
    let Some(record) = speaks else {
        return sum_of(None, None);
    };
    let told = room::told(record, jiff::Timestamp::now().as_second());
    let unsaid = room::lacks_unsaid(record, &told);
    let lacks = told.ok().flatten().and_then(|told| told.lacks);
    sum_of(lacks.as_deref(), unsaid.as_deref())
}

/// Watches the folder of the queue's record that speaks for the
/// machine `sources` name, the one its node is told of or else the one
/// it looks for, for as long as it is polled: it reads the record
/// as the watch is made and at each change that names it, no
/// oftener than once in [`WAKES_APART`], and wakes the links `asks`
/// knows with what it sums to wherever that is another than it read
/// last. Where the folder can't be watched it says so once and
/// ends, and what the record says is said at each keep as before;
/// a node told of no record that looks for none watches nothing.
pub async fn keep(sources: Sources, asks: Asks) {
    let told = sources.told_queue.clone();
    let Some(file) = told.or_else(|| sources.found_queue.clone()) else {
        return;
    };
    // Kept until this ends: dropped, it hears nothing more.
    let (_watcher, mut changes) = match here_watch::changes_of(&file) {
        Ok(watched) => watched,
        Err(Unwatched::NoFolder) => {
            said!(
                "{} names no file in a folder, so it isn't watched: what a session started \
                 here would lack is said at each keep of a link, a minute apart",
                file.display()
            );
            return;
        }
        Err(Unwatched::Folder(folder)) => {
            said!(
                "{} can't be watched, so a change of {} isn't said at once: what a session \
                 started here would lack is said at each keep of a link, a minute apart",
                folder.display(),
                file.display()
            );
            return;
        }
    };
    let sources = std::sync::Arc::new(sources);
    let mut last = None;
    loop {
        // Read away from the node's own work, and only once the
        // change is taken: one that comes after the read waits as
        // another, so nothing the record says is left unread.
        let read = std::sync::Arc::clone(&sources);
        let read = tokio::task::spawn_blocking(move || sum_read(&read)).await;
        let Ok(sum) = read else {
            return;
        };
        if last.replace(sum) != Some(sum) {
            asks.lacks_moved(sum);
        }
        tokio::time::sleep(WAKES_APART).await;
        if changes.recv().await.is_none() {
            return;
        }
    }
}
