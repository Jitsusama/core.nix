//! Reading a file whole so what stands in its place can't hold the
//! reader: a pipe opened to read waits for a writer. The files a lend
//! turns on are read so, its lend, its cuts, the day's tally and
//! spend-watch's word, since the lend is read at every ask and every
//! `health`; and so is what a machine declares, which its node reads
//! at most asks, and the tables a node reads as it starts, of what
//! speaks and of what is open to sense.
//!
//! A reader takes the file into its own memory, so none longer than
//! [`MOST`] is taken: none of one that says it is longer is read,
//! and of one that holds more than it says no more than a byte past
//! that. A reader that knows its file is far shorter gives a bound
//! of its own and is held to that the same way ([`read_within`]).
//! Nothing here bounds how long an open or a
//! read takes that its kernel doesn't end: a plain file on a mount
//! that never answers holds its reader for as long as that mount
//! does, so a node asks what its machine declares on a thread it
//! can give up on (`crate::declared::kept`).

use std::fs;
use std::io::{self, Read as _};
use std::path::Path;

use rustix::fs::{Mode, OFlags};

/// The most bytes a file read here may hold. The files read here
/// are what a machine's configuration lays, what a lend keeps and
/// what is written for a lend to read, none near this long.
const MOST: u64 = 16 * 1024 * 1024;

/// What the plain file `file` holds, past any links. It is opened never
/// waiting on a pipe's writer, then judged by what was opened, so nothing
/// put in its place between judging and reading is read. Anything but a
/// plain file is refused as [`io::ErrorKind::InvalidData`], as is one
/// that holds more than [`MOST`] bytes: unread where it says so itself,
/// and with no more of it taken than tells it so where it holds more
/// than it says, as the kernel's own files do ([`taken`]). One that
/// isn't there is [`io::ErrorKind::NotFound`].
pub(crate) fn read(file: &Path) -> io::Result<Vec<u8>> {
    let (opened, says) = plain(file)?;
    if says > MOST {
        return Err(past());
    }
    taken(opened)
}

/// What the plain file `file` holds where that is no more than `most`
/// bytes, and none where it holds more: unread where it says so
/// itself, and with no more of it taken than a byte past `most` where
/// it holds more than it says. In all else it is read as [`read`]
/// reads one: the lesser of `most` and [`MOST`] is what is held, so
/// a caller's bound never passes the bound of all.
pub(crate) fn read_within(file: &Path, most: u64) -> io::Result<Option<Vec<u8>>> {
    let most = most.min(MOST);
    let (opened, says) = plain(file)?;
    if says > most {
        return Ok(None);
    }
    taken_within(opened, most)
}

/// The plain file `file`, opened past any links and never waiting on
/// a pipe's writer, and how many bytes it says it holds. It is judged
/// by what was opened. Anything but a plain file is refused.
fn plain(file: &Path) -> io::Result<(fs::File, u64)> {
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let opened = fs::File::from(rustix::fs::open(file, flags, Mode::empty())?);
    let said = opened.metadata()?;
    if !said.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "it isn't a plain file",
        ));
    }
    Ok((opened, said.len()))
}

/// The refusal of what holds more than [`MOST`] bytes.
fn past() -> io::Error {
    let why = format!("it holds more than {MOST} bytes");
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// What `from` holds, where that is no more than [`MOST`] bytes: no
/// more of it is taken than a byte past that, which tells it holds
/// more, however much it would give.
fn taken(from: impl io::Read) -> io::Result<Vec<u8>> {
    taken_within(from, MOST)?.ok_or_else(past)
}

/// What `from` holds, where that is no more than `most` bytes, and
/// none where it holds more: no more of it is taken than a byte past
/// `most`, however much it would give.
fn taken_within(from: impl io::Read, most: u64) -> io::Result<Option<Vec<u8>>> {
    let mut text = Vec::new();
    from.take(most.saturating_add(1)).read_to_end(&mut text)?;
    // A length that fits no count of bytes is past the bound too.
    let within = u64::try_from(text.len()).is_ok_and(|read| read <= most);
    Ok(within.then_some(text))
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::*;

    /// Longer than reading a small file should take, so a test fails
    /// rather than hangs.
    const PATIENCE: Duration = Duration::from_secs(10);

    #[test]
    fn a_plain_file_is_read_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cuts.json");
        fs::write(&file, "[\"agents-one\"]").expect("the cuts are written");
        let text = read(&file).expect("a plain file is read");
        assert_eq!(text, b"[\"agents-one\"]");
    }

    // A file of sixteen mebibytes is read whole: the bound refuses
    // one longer, and takes nothing from one that long.
    #[test]
    fn a_file_of_sixteen_mebibytes_is_read_whole() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cuts.json");
        let laid = fs::File::create(&file).expect("the file is made");
        laid.set_len(16 * 1024 * 1024)
            .expect("it is made as long as the bound");
        let text = read(&file).expect("a file of the bound is read");
        assert_eq!(text.len(), 16 * 1024 * 1024, "every byte of it");
    }

    #[test]
    fn a_file_that_isnt_there_is_not_found() {
        let folder = tempfile::tempdir().expect("a folder");
        let error = read(&folder.path().join("cuts.json")).expect_err("nothing is there");
        assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
    }

    #[test]
    fn a_pipe_in_a_files_place_is_refused_rather_than_waited_on() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cuts.json");
        let made = Command::new("mkfifo")
            .arg(&file)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        // Read apart, so a pipe waited on fails the test rather than
        // hanging it.
        let (said, heard) = mpsc::channel();
        thread::spawn(move || said.send(read(&file).map_err(|error| error.kind())));
        let read = heard
            .recv_timeout(PATIENCE)
            .expect("a pipe is never waited on");
        assert_eq!(read, Err(io::ErrorKind::InvalidData), "a pipe is refused");
    }

    #[test]
    fn a_folder_in_a_files_place_is_refused() {
        let folder = tempfile::tempdir().expect("a folder");
        let error = read(folder.path()).expect_err("a folder isn't read");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }

    // A file is read whole into its reader's own memory, a node's
    // among them, where the file is what its machine declares. Read
    // with no bound, a file was as
    // much as whoever laid it chose. The files read here are what a
    // machine's configuration lays, what a lend keeps and what is
    // written for a lend to read, so sixteen mebibytes is past any.
    #[test]
    fn a_file_past_sixteen_mebibytes_is_refused_in_words_that_say_the_bound() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cuts.json");
        let laid = fs::File::create(&file).expect("the file is made");
        laid.set_len(16 * 1024 * 1024 + 1)
            .expect("it is made a byte past the bound");
        let error = read(&file).expect_err("a file past the bound isn't read");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
        assert_eq!(error.to_string(), "it holds more than 16777216 bytes");
    }

    /// How many bytes this thread has asked its kernel to read, of
    /// any file, as the kernel counts them.
    #[cfg(target_os = "linux")]
    fn read_by_this_thread() -> u64 {
        let counted = fs::read_to_string("/proc/thread-self/io").expect("the kernel's count");
        let mut lines = counted.lines();
        let read = lines.find_map(|line| line.strip_prefix("rchar: "));
        read.and_then(|read| read.parse().ok())
            .expect("a count of the bytes read")
    }

    // A file that says it holds more than the bound is refused by
    // that word alone. Read first and judged after, a long file
    // cost its reader the bound's own length each time it was asked
    // for, and a lend is read at every ask. Held to Linux, where
    // the kernel counts what a thread reads.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_that_says_it_is_past_the_bound_is_refused_unread() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cuts.json");
        let laid = fs::File::create(&file).expect("the file is made");
        laid.set_len(16 * 1024 * 1024 + 1)
            .expect("it is made a byte past the bound");
        let before = read_by_this_thread();
        let error = read(&file).expect_err("a file past the bound isn't read");
        let taken = read_by_this_thread() - before;
        assert_eq!(error.to_string(), "it holds more than 16777216 bytes");
        assert!(
            taken < 64 * 1024,
            "it says how long it is, so none of it is read to tell: {taken} bytes were"
        );
    }

    // A reader that knows its file is short gives a bound of its
    // own, and a file that says it holds more is none, unread: a
    // file of sixteen mebibytes, within the bound every reader is
    // held to, costs a reader bounded at 4096 bytes none of it.
    // Held to Linux, where the kernel counts what a thread reads.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_that_says_it_is_past_a_bound_given_is_none_and_unread() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("system.json");
        let laid = fs::File::create(&file).expect("the file is made");
        laid.set_len(16 * 1024 * 1024)
            .expect("it is made as long as the bound of all");
        let before = read_by_this_thread();
        let held = read_within(&file, 4096).expect("a plain file is opened");
        let taken = read_by_this_thread() - before;
        assert_eq!(
            held.map(|held| held.len()),
            None,
            "a file past the bound given holds none a reader takes"
        );
        assert!(
            taken < 4096,
            "it says how long it is, so not so much as the bound given is read to tell: \
             {taken} bytes were"
        );
    }

    // A file that holds more than it says costs its reader a byte
    // past the bound it gave and no more, read through the reader a
    // caller asks: the kernel's word of a process says it holds
    // nothing and holds hundreds of bytes. Held to Linux, where
    // that file stands and the kernel counts what a thread reads.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_that_holds_more_than_it_says_costs_a_reader_the_bound_it_gave() {
        let file = Path::new("/proc/self/status");
        let whole = read(file).expect("the kernel's word is read").len();
        assert!(whole >= 512, "it holds hundreds of bytes: {whole}");
        let before = read_by_this_thread();
        let held = read_within(file, 16).expect("a plain file is opened");
        let taken = read_by_this_thread() - before;
        assert_eq!(
            held.map(|held| held.len()),
            None,
            "it holds more than the bound given"
        );
        assert!(
            taken < 512,
            "a byte past the bound given is taken and no more: {taken} bytes were"
        );
    }

    // A bound given past the bound every reader is held to is held
    // to that one: a file a byte past sixteen mebibytes is none,
    // whatever bound its reader gives.
    #[test]
    fn a_bound_given_past_the_bound_of_all_is_held_to_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cuts.json");
        let laid = fs::File::create(&file).expect("the file is made");
        laid.set_len(16 * 1024 * 1024 + 1)
            .expect("it is made a byte past the bound of all");
        let held = read_within(&file, u64::MAX).expect("a plain file is opened");
        assert_eq!(
            held.map(|held| held.len()),
            None,
            "a file past the bound of all, under a bound given past it"
        );
    }

    // A file as long as the bound given is read whole, and one a
    // byte longer is none.
    #[test]
    fn a_file_is_read_whole_up_to_a_bound_given_and_is_none_a_byte_past_it() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("system.json");
        fs::write(&file, [b'a'; 4096]).expect("a file of the bound");
        let held = read_within(&file, 4096).expect("a plain file is read");
        assert_eq!(
            held.map(|held| held.len()),
            Some(4096),
            "every byte of a file of the bound"
        );
        fs::write(&file, [b'a'; 4097]).expect("a file a byte past the bound");
        let held = read_within(&file, 4096).expect("a plain file is opened");
        assert_eq!(
            held.map(|held| held.len()),
            None,
            "a file a byte past the bound"
        );
    }

    // What stands in a file's place is refused under a bound given
    // as it is under none: a folder, and nothing at all.
    #[test]
    fn what_is_no_plain_file_is_refused_under_a_bound_given_as_under_none() {
        let folder = tempfile::tempdir().expect("a folder");
        let error = read_within(folder.path(), 4096).expect_err("a folder isn't read");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
        let nothing = folder.path().join("system.json");
        let error = read_within(&nothing, 4096).expect_err("nothing is there");
        assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
    }

    /// A reader, and how many bytes it has given.
    struct Counted<R>(R, u64);

    impl<R: io::Read> io::Read for Counted<R> {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            let given = self.0.read(into)?;
            self.1 += u64::try_from(given).expect("a length is a count");
            Ok(given)
        }
    }

    // What is taken of a file is bounded whatever the file says of
    // its length: the kernel's own files say none, and one may grow
    // as it is read. So a reader that never ends is refused in the
    // bound's words, with a byte past the bound taken of it and no
    // more.
    #[test]
    fn a_reader_that_never_ends_is_refused_a_byte_past_the_bound() {
        let mut endless = Counted(io::repeat(0), 0);
        let error = taken(&mut endless).expect_err("what never ends is past the bound");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
        assert_eq!(error.to_string(), "it holds more than 16777216 bytes");
        assert_eq!(
            endless.1,
            16 * 1024 * 1024 + 1,
            "a byte past the bound is taken, and no more"
        );
    }

    // Under a bound given, a reader that never ends is none, with a
    // byte past that bound taken of it and no more: a file that
    // holds more than it says costs its reader the bound it gave,
    // not the bound of all.
    #[test]
    fn a_reader_that_never_ends_is_none_a_byte_past_a_bound_given() {
        let mut endless = Counted(io::repeat(0), 0);
        let held = taken_within(&mut endless, 4096).expect("what never ends is read to the bound");
        assert_eq!(held.map(|held| held.len()), None, "it is past the bound");
        assert_eq!(
            endless.1, 4097,
            "a byte past the bound given is taken, and no more"
        );
    }
}
