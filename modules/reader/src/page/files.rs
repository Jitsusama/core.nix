//! The one door a file is opened by where a page names it, or is it.
//! Others write some of the folders a page lies in, and a name there may
//! be a pipe, which gives nothing until its writer does, or lead to a
//! device that never ends. Read by its name alone, a pipe held the thread
//! that read it for good, and with it every file opened after; a device
//! grew what was read until the machine had no more to give (a council,
//! 2026-12-10).

use std::ffi::OsString;
use std::fs::File;
use std::io::{Error, ErrorKind, Read as _};
use std::path::Path;
use std::sync::OnceLock;

use rustix::fs::{Mode, OFlags};

/// What is said of a name that is no regular file.
pub const NO_FILE: &str = "it is no regular file";

/// Opens `path` without waiting: a pipe with no writer opens at once,
/// where an open that waits for one never came back. What it opened is
/// for its caller to judge before it reads. A terminal's device is
/// opened before it is judged too, so it is opened as no terminal of
/// the reader's own: a reader that leads a session with none would
/// otherwise take the one a name led to.
pub fn unwaiting(path: &Path) -> std::io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOCTTY;
    Ok(File::from(rustix::fs::open(path, flags, Mode::empty())?))
}

/// For tests: holds a set before it reads while `READER_SET_AFTER` names
/// a pipe a case holds open, as a set a busy machine has yet to begin
/// is held, and goes on as the case lets the pipe go; a name that leads
/// to nothing holds it for nothing. It is how a case keeps an ask
/// standing until he leaves, however slow its keys, now no file a page
/// names can hold the reloader. This one open waits, by its case's word.
/// It ships, so a reader started with it set says so once, in the
/// journal: nothing else would tell why its sets wait.
pub fn held_for_a_case() {
    static AFTER: OnceLock<Option<OsString>> = OnceLock::new();
    let after = AFTER.get_or_init(|| {
        let named = std::env::var_os("READER_SET_AFTER");
        if let Some(pipe) = &named {
            let pipe = Path::new(pipe).display();
            eprintln!("reader: each set first reads {pipe} (READER_SET_AFTER)");
        }
        named
    });
    if let Some(pipe) = after {
        let _ = std::fs::read(pipe);
    }
}

/// A page's words, whole, where `path` is a regular file. Judged once
/// open, so what is read is what was judged: asked about by its name
/// first, another could take the name between the asking and the
/// opening.
pub fn words(path: &Path) -> std::io::Result<String> {
    let mut file = unwaiting(path)?;
    if !file.metadata()?.is_file() {
        return Err(Error::new(ErrorKind::InvalidInput, NO_FILE));
    }
    let mut words = String::new();
    file.read_to_string(&mut words)?;
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::{NO_FILE, words};
    use crate::test_folder::TestFolder;

    #[test]
    fn a_pages_words_are_read_from_a_regular_file_and_nothing_else() {
        let dir = TestFolder::new("files-words");
        let (page, link, pipe) = (
            dir.join("page.md"),
            dir.join("link.md"),
            dir.join("pipe.md"),
        );
        std::fs::write(&page, "# Words\n").expect("a page");
        std::os::unix::fs::symlink(&page, &link).expect("a link to it");
        for file in [&page, &link] {
            assert_eq!(
                words(file).ok().as_deref(),
                Some("# Words\n"),
                "the words of {}",
                file.display()
            );
        }
        // A pipe nobody writes: opened by its name alone, the read never
        // came back, so a case that fails here hangs rather than says so.
        rustix::fs::mknodat(
            rustix::fs::CWD,
            &pipe,
            rustix::fs::FileType::Fifo,
            rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
            0,
        )
        .expect("a pipe");
        let to_zero = dir.join("zero.md");
        std::os::unix::fs::symlink("/dev/zero", &to_zero).expect("a link to a device");
        for none in [pipe, to_zero, dir.to_path_buf()] {
            assert_eq!(
                words(&none).map_err(|error| error.to_string()),
                Err(NO_FILE.to_string()),
                "what is read of {}, no regular file",
                none.display()
            );
        }
        assert!(
            words(&dir.join("gone.md")).is_err(),
            "a file that isn't there gave words"
        );
    }
}
