//! A running node counts how busy its machine's processors are: a test's
//! node built in the crate is told not to, since its builder's load isn't
//! the machine it stands in for, so only the node the command starts says
//! that it does.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::process::Child;
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to have counted over a
/// stretch: [`mycelium::busy::WINDOW`] at the least.
const PATIENCE: Duration = Duration::from_secs(60);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// How busy the node at `home` says its own machine's processors are,
/// measured as it is asked.
fn busy(home: &std::path::Path) -> serde_json::Value {
    let listed = mycelium(home, &["machines"])
        .output()
        .expect("machines runs");
    let first = listed
        .stdout
        .split(|byte| *byte == b'\n')
        .next()
        .unwrap_or_default();
    let said: serde_json::Value = serde_json::from_slice(first).expect("the machines, as JSON");
    said["Ok"]["Machines"][0]["cpu"]["busy"].clone()
}

// #679's round (look B, C): nothing ran the node the command starts, so
// it could stop counting how busy its machine is and every test still
// passed.
#[test]
fn a_node_the_command_starts_counts_how_busy_its_machine_is() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let _node = Running(
        mycelium(home, &["node", "--machine", "kestrel"])
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    // Its first measure only starts the count, so it is asked again until
    // a stretch has passed since.
    let deadline = Instant::now() + PATIENCE;
    loop {
        let said = busy(home);
        if said.is_number() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the node never said how busy its machine is: {said}"
        );
        std::thread::sleep(Duration::from_millis(250));
    }
}
