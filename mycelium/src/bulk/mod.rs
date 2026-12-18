//! The bulk road: a byte stream of its own between two machines,
//! beside the link and the share, by which the parts of a carried
//! session's scratch cross at any size. The share frames each 64 KiB
//! as base64 in a line of the link every other message waits behind
//! and holds a landed file whole in memory; a scratch of gigabytes
//! needs neither, so its parts cross here as raw bytes over a stream
//! that carries nothing else.
//!
//! A pinned key asks it as it asks a link (`mycelium bulk --realm
//! REALM`, [`crate::ssh::Asked::Bulk`]), over SSH or through a
//! provider's program. The end that asked sends
//! ([`sending::Sending`], in [`lines::Sent`]), over one stream after
//! another where one ends ([`resumed::sent`]); the end the key
//! reached lands ([`landing::land`]), answering each line
//! ([`lines::Answered`]). A node sends for the carry that asks it at
//! its socket ([`sends::Sends`]), one stream a machine at a time. Or
//! the end that asked fetches ([`fetching::Fetching`],
//! [`resumed::fetched`]): its first line asks the end it reached to
//! send ([`serving`]), and it lands, so parts cross to a machine
//! nothing can dial. No node asks a fetch yet. As the last part of
//! a session lands, the landing end tells its machine's node
//! ([`told::Telling`]), which reads for itself that every part lies
//! whole ([`whole::landed`]) and asks that session's lay.
//! The landing end alone chooses where bytes lie: a line names a
//! quest, a session and a part's file, never a path, and a part is
//! taken only where a done file this machine already holds names it
//! so. One file more crosses the same way: the file an act handed
//! its asker ([`crate::acts::handed`]), which its machine's node
//! sends ([`sends::Sends::hand`]) and the landing end takes only
//! where a session wrote that it awaits it ([`awaited`]). And a
//! session's scratch crosses before any carry of it is ordered, a
//! pass at a time, on the word of its ahead file and the mark that
//! binds it to a machine where a carry's parts cross on its done
//! file's and its mark's ([`ahead`]).
//! `protocol/the-bulk-road.md` says the whole.

pub mod ahead;
pub mod awaited;
pub mod dialled;
pub mod done;
pub mod fetching;
pub mod going;
pub mod ground;
pub mod landing;
pub mod lines;
pub mod refusals;
pub mod resumed;
pub mod sending;
pub mod sends;
mod serving;
pub mod told;
pub mod unlaid;
pub mod unsent;
pub mod whole;

#[cfg(test)]
mod tests;

/// The most bytes a chunk holds, and so the most either end keeps of
/// a part in memory: 4 MiB. A dropped stream costs one of these at
/// the most, and the next goes on from what is staged.
pub const CHUNK: u64 = 4 * 1024 * 1024;

/// The most bytes a line holds, its newline among them.
pub const LINE_MOST: usize = 1024;

/// How full, in hundredths, the disk that holds the scratch may be
/// once every part of a session has landed with one part more beside
/// them, judged before the first: the disk's keeper holds a machine
/// under this, and while its parts are laid a session's scratch
/// stands on the disk once whole and one part over.
pub const WHOLE_PAST: u64 = 63;

/// How full, in hundredths, that disk may be once the part in hand
/// has landed, judged at each part: the line its keeper never lets a
/// machine pass, so a disk that filled since the first part was
/// judged still takes no part past it.
pub const PART_PAST: u64 = 70;

/// How many times a chunk the landing end left out by its sum is
/// sent before its part is given up.
pub const CHUNK_TRIES: u32 = 3;

/// How many streams running may end with no more of a part staged
/// before the part is given up.
pub const ENDED_MOST: u32 = 5;

/// How many bulk streams a machine lands at once, from every machine
/// together; from any one it lands one.
pub const SERVED_MOST: usize = 2;

/// How long a part staged and never finished, or laid and never
/// taken, lies before the next stream that opens takes it away: a
/// day, as a carry that failed before its start leaves them.
pub const LEFT_FOR: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);
