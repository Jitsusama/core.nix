//! Files read at every look, kept open from one look to the next.
//!
//! A file read by its path is found again by the kernel name by name,
//! opened, asked its size, read and closed: six calls and more for one
//! line of /proc or of a cgroup. On 18 December, beside a queue as the
//! laptop's was that day, the sorter opened 530 files a second, a sixth of
//! its time, and most were the ones it had opened the second before: each
//! window's and host's list of processes, the stat of each process in
//! them, each work scope's cpu.stat. So such a file stays open
//! ([`Kept`]), and a look reads it again from its start, two calls.
//!
//! Only a file the kernel writes anew at each read is kept so, as /proc's
//! and a cgroup's are: one replaced by another at its path would be read
//! as it was. A file that can't be read through what's kept has gone, its
//! process ended or its cgroup removed, and another may stand at its path
//! by now, so it is opened once more before the read comes to nothing.
//!
//! A read ends where the kernel hands back less than it was asked for
//! with room to spare ([`SPARE`]), and isn't followed by one more to be
//! told so. Asked again past its end, the kernel writes a process's stat
//! or a cgroup's cpu.stat whole once more to find it has nothing left to
//! say, so that last read cost as much as the first. It holds for what
//! the kernel writes as one piece, as it does a process's stat, its
//! command line and each of a cgroup's files but its lists, for a list
//! of pids, and for a file on a disk. It doesn't for a table of longer
//! lines, as /proc/locks is, which may end a read short of its room with
//! more to come: such a file isn't read here. A file read once is read
//! the same way ([`text`], [`bytes`]): the standard library asks a file's
//! size first, which /proc and a cgroup answer as nothing, then reads a
//! few bytes to see whether there are any, and reads to the end and once
//! past it, five calls and the file written three times where three
//! calls and once serve.

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fs::File;
use std::hash::Hash;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};

/// How much one read asks for: no more than the smallest page a kernel
/// hands a list over in.
pub const CHUNK: usize = 4096;

/// How much of [`CHUNK`] a read of a list leaves unfilled when the list
/// has ended: a page is filled to within one line of its end, and a line
/// is a pid of ten digits at most.
pub const SPARE: usize = 64;

/// Reads `file` from its start into `text`, saying whether it could:
/// until the kernel says it has ended when `whole`, and otherwise until a
/// read leaves [`SPARE`] unfilled, as a list handed over a page at a time
/// in whole lines does at its end.
pub fn read(file: &File, text: &mut Vec<u8>, whole: bool) -> bool {
    text.clear();
    loop {
        let held = text.len();
        text.resize(held + CHUNK, 0);
        let at = u64::try_from(held).unwrap_or(u64::MAX);
        match file.read_at(&mut text[held..], at) {
            Ok(0) => {
                text.truncate(held);
                return true;
            }
            Ok(read) => {
                text.truncate(held + read);
                if !whole && read + SPARE <= CHUNK {
                    return true;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {
                text.truncate(held);
            }
            // One that can't be read has gone, as its reader takes it.
            Err(_) => return false,
        }
    }
}

/// What the file at `path` holds, opened, read and closed, or none when
/// it can't be read: only for a file the module's opening says a short
/// read ends.
pub fn bytes(path: impl AsRef<Path>) -> Option<Vec<u8>> {
    // One that can't be opened has gone, or was never there.
    let file = File::open(path).ok()?;
    let mut held = Vec::new();
    read(&file, &mut held, false).then_some(held)
}

/// [`bytes`] as text, or none when it isn't text.
pub fn text(path: impl AsRef<Path>) -> Option<String> {
    // What isn't text is taken as nothing read, as a failed read is.
    String::from_utf8(bytes(path)?).ok()
}

/// The files kept open, each under the key its reader knows it by.
#[derive(Debug)]
pub struct Kept<K> {
    open: HashMap<K, File>,
    /// What a file is read into.
    text: Vec<u8>,
}

impl<K> Default for Kept<K> {
    fn default() -> Self {
        Self {
            open: HashMap::new(),
            text: Vec::new(),
        }
    }
}

impl<K: Hash + Eq> Kept<K> {
    /// What the file kept under `key` holds now, read from its start
    /// until a read comes back short, or none when it can't be read or
    /// isn't text. With none kept,
    /// or one that can no longer be read, the file at `path` is opened
    /// and kept in its place.
    pub fn read<Q>(&mut self, key: &Q, path: impl FnOnce() -> PathBuf) -> Option<&str>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ToOwned<Owned = K> + ?Sized,
    {
        // What the kernel writes of a process or a cgroup is text, but for
        // a process's name, which a reader of it takes as nothing read.
        std::str::from_utf8(self.bytes(key, path)?).ok()
    }

    /// [`Kept::read`] of a file that needn't be text, as a process's
    /// command line is whatever it was started with.
    pub fn bytes<Q>(&mut self, key: &Q, path: impl FnOnce() -> PathBuf) -> Option<&[u8]>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ToOwned<Owned = K> + ?Sized,
    {
        let kept = self
            .open
            .get(key)
            .is_some_and(|file| read(file, &mut self.text, false));
        if !kept {
            self.open.remove(key);
            // One that can't be opened has gone, or was never there.
            let file = File::open(path()).ok()?;
            if !read(&file, &mut self.text, false) {
                return None;
            }
            self.open.insert(key.to_owned(), file);
        }
        Some(&self.text)
    }

    /// Closes each file whose key `keeps` doesn't take, as those of
    /// processes and cgroups no longer listed.
    pub fn keep_only(&mut self, keeps: impl Fn(&K) -> bool) {
        self.open.retain(|key, _| keeps(key));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::cell::Cell;
    use std::ffi::c_int;
    use std::fs;
    use std::sync::mpsc;

    unsafe extern "C" {
        fn gettid() -> c_int;
    }

    #[test]
    fn a_file_is_read_whole_and_from_its_start_again_at_the_next_read() {
        let dir = own_dir("kept-again");
        let file = dir.0.join("stat");
        fs::write(&file, "one\n").unwrap();
        let mut kept = Kept::<u32>::default();
        let first = kept.read(&7, || file.clone()).map(str::to_owned);
        fs::write(&file, "another\n").unwrap();
        let again = kept.read(&7, || file.clone()).map(str::to_owned);
        assert_eq!(first.as_deref(), Some("one\n"));
        assert_eq!(again.as_deref(), Some("another\n"));
    }

    #[test]
    fn a_file_longer_than_one_read_is_read_whole() {
        let dir = own_dir("kept-long");
        let file = dir.0.join("stat");
        let text = "0123456789\n".repeat(1000);
        assert!(text.len() > 2 * CHUNK, "the file is over two reads long");
        fs::write(&file, &text).unwrap();
        let mut kept = Kept::<u32>::default();
        assert_eq!(kept.read(&7, || file.clone()), Some(text.as_str()));
    }

    #[test]
    fn a_file_kept_is_not_found_by_its_path_again() {
        let dir = own_dir("kept-once");
        let file = dir.0.join("stat");
        fs::write(&file, "one\n").unwrap();
        let asked = Cell::new(0);
        let path = || {
            asked.set(asked.get() + 1);
            file.clone()
        };
        let mut kept = Kept::<u32>::default();
        kept.read(&7, path);
        kept.read(&7, path);
        assert_eq!(asked.get(), 1);
    }

    #[test]
    fn each_key_keeps_a_file_of_its_own() {
        let dir = own_dir("kept-each");
        fs::write(dir.0.join("7"), "seven\n").unwrap();
        fs::write(dir.0.join("8"), "eight\n").unwrap();
        let mut kept = Kept::<u32>::default();
        let seven = kept.read(&7, || dir.0.join("7")).map(str::to_owned);
        let eight = kept.read(&8, || dir.0.join("8")).map(str::to_owned);
        let again = kept.read(&7, || dir.0.join("8")).map(str::to_owned);
        assert_eq!(seven.as_deref(), Some("seven\n"));
        assert_eq!(eight.as_deref(), Some("eight\n"));
        assert_eq!(again.as_deref(), Some("seven\n"), "its own, kept");
    }

    #[test]
    fn a_file_that_cannot_be_opened_reads_as_none_and_is_tried_again() {
        let dir = own_dir("kept-gone");
        let file = dir.0.join("stat");
        let mut kept = Kept::<u32>::default();
        assert_eq!(kept.read(&7, || file.clone()), None);
        fs::write(&file, "one\n").unwrap();
        assert_eq!(kept.read(&7, || file.clone()), Some("one\n"));
    }

    #[test]
    fn a_file_forgotten_is_found_by_its_path_again() {
        let dir = own_dir("kept-forgotten");
        fs::write(dir.0.join("7"), "seven\n").unwrap();
        fs::write(dir.0.join("8"), "eight\n").unwrap();
        let mut kept = Kept::<u32>::default();
        kept.read(&7, || dir.0.join("7"));
        kept.read(&8, || dir.0.join("8"));
        kept.keep_only(|key| *key == 8);
        let seven = kept.read(&7, || dir.0.join("8")).map(str::to_owned);
        let eight = kept.read(&8, || dir.0.join("7")).map(str::to_owned);
        assert_eq!(
            seven.as_deref(),
            Some("eight\n"),
            "opened where it's now said"
        );
        assert_eq!(eight.as_deref(), Some("eight\n"), "kept as it was opened");
    }

    #[test]
    fn a_file_read_once_is_read_whole_whatever_its_length_or_as_none() {
        let dir = own_dir("kept-read-once");
        let long = "0123456789\n".repeat(1000);
        fs::write(dir.0.join("long"), &long).unwrap();
        fs::write(dir.0.join("words"), b"sleep\x007\x00").unwrap();
        fs::write(dir.0.join("name"), [0xff, b'\n']).unwrap();
        assert_eq!(text(dir.0.join("long")), Some(long));
        assert_eq!(
            bytes(dir.0.join("words")).as_deref(),
            Some(&b"sleep\x007\x00"[..])
        );
        assert_eq!(text(dir.0.join("name")), None, "not text");
        assert_eq!(text(dir.0.join("gone")), None, "never there");
    }

    #[test]
    fn what_the_kernel_says_of_this_process_is_read_whole_in_one_read() {
        let words = bytes("/proc/self/cmdline");
        let stat = text("/proc/self/stat").unwrap_or_default();
        assert_eq!(words, fs::read("/proc/self/cmdline").ok());
        assert!(
            stat.starts_with(&format!("{} (", std::process::id())),
            "its stat opens with its pid: {stat}"
        );
        assert_eq!(stat.lines().count(), 1, "and is one whole line: {stat}");
        assert!(stat.ends_with('\n'), "to its end: {stat}");
    }

    #[test]
    fn a_file_whose_process_ended_is_opened_anew_at_its_path() {
        let (said, hears) = mpsc::channel();
        let (ends, ended) = mpsc::channel::<()>();
        let thread = std::thread::spawn(move || {
            // SAFETY: the call takes nothing and says this thread's id.
            said.send(unsafe { gettid() }).unwrap();
            // Its end is the sender's going, which reads as an error.
            let _ = ended.recv();
        });
        let tid = hears.recv().unwrap();
        let stat = PathBuf::from(format!("/proc/self/task/{tid}/stat"));
        let mut kept = Kept::<u32>::default();
        let alive = kept.read(&7, || stat.clone()).map(str::to_owned);
        drop(ends);
        thread.join().unwrap();
        // A thread is joined a moment before the kernel is done with it,
        // and its stat reads until then.
        for _ in 0..5_000 {
            if !stat.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let other = own_dir("kept-ended");
        fs::write(other.0.join("stat"), "another\n").unwrap();
        let after = kept.read(&7, || other.0.join("stat")).map(str::to_owned);
        assert!(
            alive.is_some_and(|line| line.starts_with(&tid.to_string())),
            "the thread's own stat while it ran"
        );
        assert_eq!(after.as_deref(), Some("another\n"));
    }
}
