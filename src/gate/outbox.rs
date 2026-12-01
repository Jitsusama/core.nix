//! A worker's outbox: the files a worker leaves in a quest it was given,
//! in `handover/outbox/`, which the machine that gave it the quest takes
//! back, each as a new file, where the node's list names the worker.
//! Nothing else a worker writes is taken: a worker may run on a machine
//! others administer, so what it sends lands beside the quest's record,
//! never in it, and never over a file already there.

/// The file in the node's state folder naming, one a line, the workers
/// whose outbox it takes, read again at every ask, so a worker taken off
/// it, or the file emptied or taken away, is refused from the next ask.
pub const FROM: &str = "outbox-from";

/// The most one outbox file may hold: a page, its notes or a picture.
pub const LARGEST: u64 = 4 << 20;

/// The most files a quest's outbox holds here, so a worker can't fill
/// the disk with small ones.
pub const MOST: usize = 64;
