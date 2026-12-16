//! What the tests that run `mycelium` at a terminal share: one run of
//! a command at a terminal of its own, how it ended and all it showed
//! there.

use std::io::Read as _;
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// How `command` ends at a terminal of its own, set `columns` wide
/// where a width is given, and all it says there, given `patience` to
/// end. All it says is read to the terminal's end on a thread of its
/// own that reads before the command runs: one system keeps what a
/// program wrote for a reader that comes once it has gone, and another
/// may not, or may hold the program until it is read.
///
/// # Panics
///
/// Where no terminal is had, the command doesn't run at it, or it runs
/// past `patience`.
pub fn ran(command: Command, columns: Option<u16>, patience: Duration) -> (Option<i32>, String) {
    let asked = format!("{command:?}");
    let (mut terminal, its_end) = pty_process::blocking::open().expect("a terminal");
    if let Some(columns) = columns {
        terminal
            .resize(pty_process::Size::new(50, columns))
            .expect("the terminal takes its width");
    }
    let (tell, shown) = mpsc::channel();
    std::thread::spawn(move || {
        let (mut all, mut some) = (Vec::new(), [0; 4096]);
        while let Ok(read @ 1..) = terminal.read(&mut some) {
            all.extend_from_slice(&some[..read]);
        }
        let _ = tell.send(String::from_utf8_lossy(&all).replace('\r', ""));
    });
    let mut running = pty_process::blocking::Command::from(command)
        .spawn(its_end)
        .expect("the command runs at the terminal");
    let deadline = Instant::now() + patience;
    let code = loop {
        if let Some(ended) = running.try_wait().expect("it is looked at") {
            break ended.code();
        }
        if Instant::now() >= deadline {
            running.kill().expect("it is ended");
            panic!("{asked} ran past {patience:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let said = shown
        .recv_timeout(patience)
        .expect("its terminal ends as it does");
    (code, said)
}
