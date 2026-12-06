//! The pseudo-terminal a join runs on, read so that its hanging up never
//! costs what it said last. The screen's thread reads the join's words
//! and draws them once the screen is free; while the window is using the
//! screen it reads on, and if that next read fails, as it does on Linux
//! once the join has gone, it drops what it had read and not yet drawn.
//! A join that fails says why and ends at once, just as the window opens
//! and draws, so those words were the ones most often lost. Here a
//! hang-up reads as nothing more to read for now: the thread keeps what
//! it holds until the screen is free, and hears of the join's end as it
//! always did, from the join's own exit.

use std::fs::File;
use std::io::{self, Read};
use std::sync::Arc;

use alacritty_terminal::event::{OnResize, WindowSize};
use alacritty_terminal::tty::{ChildEvent, EventedPty, EventedReadWrite, Pty};
use polling::{Event, PollMode, Poller};

/// The error a read gives once the other end of a pseudo-terminal has
/// hung up: EIO, which is 5 on Linux and on a Mac alike.
const HUNG_UP: i32 = 5;

/// The join's end of the pseudo-terminal, read without a hang-up being
/// an error.
pub struct Unhurried(File);

impl Read for Unhurried {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.0.read(buffer) {
            Err(gone) if gone.raw_os_error() == Some(HUNG_UP) => {
                Err(io::ErrorKind::WouldBlock.into())
            }
            read => read,
        }
    }
}

/// A pseudo-terminal whose reads outlast its join.
pub struct Patient {
    pty: Pty,
    reader: Unhurried,
}

impl Patient {
    /// Wraps a pseudo-terminal, reading it through a second handle on
    /// the same open file.
    ///
    /// # Errors
    ///
    /// The handle couldn't be made.
    pub fn new(pty: Pty) -> io::Result<Self> {
        let reader = Unhurried(pty.file().try_clone()?);
        Ok(Self { pty, reader })
    }
}

impl EventedReadWrite for Patient {
    type Reader = Unhurried;
    type Writer = File;

    unsafe fn register(
        &mut self,
        poll: &Arc<Poller>,
        interest: Event,
        mode: PollMode,
    ) -> io::Result<()> {
        // SAFETY: what's registered is the pseudo-terminal's own, which
        // this holds for as long as the loop that registers it holds
        // this, as the caller promises of this.
        unsafe { self.pty.register(poll, interest, mode) }
    }

    fn reregister(
        &mut self,
        poll: &Arc<Poller>,
        interest: Event,
        mode: PollMode,
    ) -> io::Result<()> {
        self.pty.reregister(poll, interest, mode)
    }

    fn deregister(&mut self, poll: &Arc<Poller>) -> io::Result<()> {
        self.pty.deregister(poll)
    }

    fn reader(&mut self) -> &mut Unhurried {
        &mut self.reader
    }

    fn writer(&mut self) -> &mut File {
        self.pty.writer()
    }
}

impl EventedPty for Patient {
    fn next_child_event(&mut self) -> Option<ChildEvent> {
        self.pty.next_child_event()
    }
}

impl OnResize for Patient {
    fn on_resize(&mut self, size: WindowSize) {
        self.pty.on_resize(size);
    }
}
