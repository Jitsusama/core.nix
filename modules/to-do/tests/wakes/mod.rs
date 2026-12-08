//! What the tests of what wakes the daemon share: the lines it says in
//! a second counted, each a wake, and a to-do waiting on a file.

use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::common::Running;

/// How many lines the daemon says in the second from now, running on
/// at its end: after its first tick it has nothing to say until
/// something wakes it, so each line is a wake.
pub fn lines_in_a_second(running: &mut Running, told: &mpsc::Receiver<String>) -> usize {
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut said = 0;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(line) = told.recv_timeout(left) else {
            break;
        };
        eprintln!("heard in that second: {line}");
        said += 1;
    }
    assert_eq!(running.child.try_wait().unwrap(), None, "the daemon ended");
    said
}

/// A to-do waiting on `waited`, as `to_dos` takes one.
pub fn waits_on(waited: &Path) -> String {
    format!(
        r#"{{"id":"f","title":"F","doneWhen":{{"signal":"file:{}"}}}}"#,
        waited.display()
    )
}
