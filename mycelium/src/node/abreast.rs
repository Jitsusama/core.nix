//! The read of many messages of a store by several readers at once.
//!
//! A node reads the messages its store holds that it lacks one small
//! file each ([`Store::message`]), and a disk that holds none of them
//! in memory answers each read in its own time, one after another. On
//! a worker machine's disk 50,000 such reads, of a store other
//! accounts may write in and of files of 1,666 bytes that the
//! machine held no page of, took 12.3 s made one at a time, 1.0 s
//! made 16 at once and 0.4 s made 64 at once; with every page held
//! 16 at once took 0.2 s. So a long read is made by [`READERS`] at
//! once: most of what a wider read gains, at a quarter of its asks
//! of one disk at a time.
//!
//! The readers are threads of the read's own, begun as it begins and
//! ended before it answers, so none outlives it and a read that is
//! never asked makes none. What they read is answered in the order
//! the ids were given, whichever reader answered first, and a message
//! that can't be read is left out as the store leaves it, by the
//! reader that met it. A read of fewer than [`ALONE_UNDER`] messages
//! is made by its asker alone, as every read was.
//!
//! A message is read as the whole of what its file says, and its
//! asker keeps something made of it. Each reader hands what it read
//! to the asker's maker as it reads it and keeps what is made alone,
//! so no more wholes stand at once than there are readers: kept
//! until the last was read, the wholes of a day's messages would
//! stand beside everything made of them. Ten thousand files of 1,168
//! bytes read so stood in under 27 MB at the most, some 23 MB of it
//! the messages made, where with every whole kept until the last
//! they stood in 42 MB (`tests/start_read.rs`).

use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use crate::store::Store;

/// How many readers a long read is made by, its asker among them: 16
/// read 50,000 small files a worker machine's disk held no page of in
/// 1.0 s where one took 12.3 s and 64 took 0.4 s.
pub(super) const READERS: usize = 16;

/// The fewest messages read by several readers: fewer are read by
/// their asker alone, an eighth of a second's reading at the 245 us a
/// read took on that disk with no page held.
pub(super) const ALONE_UNDER: usize = 512;

/// What `make` makes of what `store` holds of each of `ids`, handed
/// the id it was read by with it, in their
/// order: one the store can't read, or that `make` makes nothing of,
/// is left out. Read by [`READERS`] at once where there are
/// [`ALONE_UNDER`] or more, each taking the next id none has taken
/// and handing `make` what it read before it takes another, so
/// `make` is called by any of them, in no order.
#[must_use]
pub fn made<S: Store, T: Send>(
    store: &S,
    ids: &[String],
    make: impl Fn(&str, Value) -> Option<T> + Sync,
) -> Vec<T> {
    let of = |id: &String| store.message(id).and_then(|read| make(id, read));
    if ids.len() < ALONE_UNDER {
        return ids.iter().filter_map(of).collect();
    }
    let next = AtomicUsize::new(0);
    let reads = || {
        let mut read = Vec::new();
        loop {
            let place = next.fetch_add(1, Ordering::Relaxed);
            let Some(id) = ids.get(place) else {
                return read;
            };
            read.extend(of(id).map(|kept| (place, kept)));
        }
    };
    let mut read = std::thread::scope(|scope| {
        let named = || std::thread::Builder::new().name("store-read".to_owned());
        let mut beside = Vec::new();
        for _ in 1..READERS {
            match named().spawn_scoped(scope, reads) {
                Ok(reader) => beside.push(reader),
                Err(error) => {
                    said!(
                        "{} messages of the store are read {} at once, not {READERS}, as this \
                         machine gave no thread for one more: {error}",
                        ids.len(),
                        beside.len() + 1
                    );
                    break;
                }
            }
        }
        let mut read = reads();
        for reader in beside {
            // A reader that panicked ends the read as its asker's own
            // panic at that message would.
            match reader.join() {
                Ok(more) => read.extend(more),
                Err(panicked) => std::panic::resume_unwind(panicked),
            }
        }
        read
    });
    read.sort_unstable_by_key(|(place, _)| *place);
    read.into_iter().map(|(_, kept)| kept).collect()
}
