//! A node given `--cordon FILE` reads that file as it weighs its
//! machines, so what the flag names reaches the reader: its journal says
//! why a file naming two machines cordons none.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::process::Child;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// A node that is stopped once the test is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// By hand: with the flag read and the file it names never given to the
// node's demand, this fails.
#[test]
fn a_node_given_a_cordon_file_reads_it_as_it_weighs_its_machines() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let cordon = home.join("cordon.json");
    let at = jiff::Timestamp::now().to_string();
    let said = serde_json::json!({"v": 1, "at": at, "cordoned": ["osprey", "wren"]});
    fs::write(&cordon, said.to_string()).expect("the cordon is written");
    fs::set_permissions(&cordon, fs::Permissions::from_mode(0o644)).expect("its mode is set");
    let journal = home.join("journal");

    let node = Running(
        mycelium(
            home,
            &[
                "node",
                "--machine",
                "kestrel",
                "--cordon",
                cordon.to_str().expect("a path"),
            ],
        )
        .stderr(fs::File::create(&journal).expect("its journal is made"))
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    // Its machines are weighed to answer this, so the file is read by
    // the time it is answered.
    let listed = mycelium(home, &["machines", "-o", "json"])
        .output()
        .expect("mycelium runs");
    drop(node);
    assert!(listed.status.success(), "its machines are listed");
    let journal = fs::read_to_string(&journal).expect("its journal is read");
    assert!(
        journal.contains(&format!(
            "the cordon file {} names more than one machine, where a cordon holds \
             one, so it cordons no machine",
            cordon.display()
        )),
        "the node read the file the flag names, and says why it cordons none: {journal}"
    );
}
