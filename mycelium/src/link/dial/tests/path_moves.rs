//! Cases of what a links file may change about a line that makes it a
//! way of its own: another program for a place dialled, added or put
//! in a line's stead, a line that reads as another but for where its
//! colon stands, another path for a way named up front, and anything
//! of an SSH line's destination.

use std::path::Path;
use std::time::Duration;

use tokio::sync::mpsc;

use crate::link::dial::{Dial as _, Program, Way};
use crate::link::discovery::{Discovery as _, Filed, Found, SshFile};

/// How long a case waits on a dial before failing.
const PATIENCE: Duration = Duration::from_secs(10);

/// The ways found, as a case reads them.
type Finds = mpsc::UnboundedReceiver<Found<Way>>;

/// Writes `said` aside and moves it in whole as the links file in
/// `dir`, so no read finds half of it, for its owner alone to write
/// whatever the mask of whoever runs this, since none else is read.
fn written(dir: &Path, said: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let aside = dir.join("vias.new");
    std::fs::write(&aside, said).expect("written");
    std::fs::set_permissions(&aside, std::fs::Permissions::from_mode(0o644)).expect("set");
    std::fs::rename(&aside, dir.join("vias")).expect("moved in");
}

/// The ways found by `listed`, named up front, and the links file of
/// programs in `dir`, read every ten milliseconds.
fn followed(dir: &Path, listed: Vec<Way>) -> Finds {
    Filed {
        listed,
        file: Some(dir.join("vias")),
        ssh_file: None,
        every: Duration::from_millis(10),
    }
    .found()
}

/// The next way `found` has, failing past [`PATIENCE`] rather than
/// waiting on a dial that never comes.
async fn next(found: &mut Finds) -> Found<Way> {
    tokio::time::timeout(PATIENCE, found.recv())
        .await
        .expect("a dial in time")
        .expect("a dial")
}

#[tokio::test]
async fn a_line_naming_another_program_for_a_place_dialled_is_a_way_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    written(
        dir.path(),
        "/opt/first/moorage-link:tern\n/opt/first/harbour-link:tern\n",
    );
    let another = next(&mut found).await;

    assert_eq!(
        another.dial.describe(),
        "/opt/first/harbour-link tern",
        "another provider's place of the same word is dialled"
    );
    assert_eq!(
        tern.dial.describe(),
        "/opt/first/moorage-link tern",
        "the way dialled first runs the program it was dialled with"
    );
}

#[tokio::test]
async fn an_ssh_line_that_changes_anything_of_its_destination_is_a_way_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "mycelium@192.0.2.5\n");
    let mut found = Filed {
        listed: Vec::new(),
        file: None,
        ssh_file: Some(SshFile {
            files: vec![dir.path().join("vias")],
            options: Vec::new(),
            command: "mycelium".to_owned(),
        }),
        every: Duration::from_millis(10),
    }
    .found();
    let first = next(&mut found).await;

    written(dir.path(), "tender@192.0.2.5\n");
    let another = next(&mut found).await;
    tokio::time::timeout(PATIENCE, first.named.unnamed())
        .await
        .expect("the line taken out ends its link");

    assert_eq!(
        [first.dial.describe(), another.dial.describe()],
        ["ssh mycelium@192.0.2.5", "ssh tender@192.0.2.5"],
        "each destination is dialled as it is written"
    );
}

#[tokio::test]
async fn a_line_replaced_by_another_programs_for_its_place_ends_its_link_and_dials_the_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    written(dir.path(), "/opt/first/harbour-link:tern\n");
    let another = next(&mut found).await;
    tokio::time::timeout(PATIENCE, tern.named.unnamed())
        .await
        .expect("the line taken out ends its link");

    assert_eq!(
        [tern.dial.describe(), another.dial.describe()],
        [
            "/opt/first/moorage-link tern",
            "/opt/first/harbour-link tern"
        ],
        "the other program is dialled, and the way that ended is left as it ran"
    );
}

#[tokio::test]
async fn lines_that_read_alike_but_for_where_their_colon_stands_are_ways_of_their_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moor:tern skiff\n");
    let mut found = followed(dir.path(), Vec::new());
    let first = next(&mut found).await;

    written(dir.path(), "/opt/second/moor tern:skiff\n");
    let another = next(&mut found).await;
    tokio::time::timeout(PATIENCE, first.named.unnamed())
        .await
        .expect("the line taken out ends its link");

    assert_eq!(
        [first.dial.describe(), another.dial.describe()],
        ["/opt/first/moor tern skiff", "/opt/second/moor tern skiff"],
        "a program and a place that share a word across the colon are each dialled \
         as written"
    );
}

#[tokio::test]
async fn a_line_that_names_a_way_named_up_front_is_the_files_own_way_once_its_path_moves() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:kestrel\n");
    let up_front = Program::parse("/opt/first/moorage-link:kestrel").expect("a via");
    let mut found = followed(dir.path(), vec![Way::Program(up_front)]);
    let listed = next(&mut found).await;

    // Skiff shows a read that found the file naming the way as it
    // was named up front.
    written(
        dir.path(),
        "/opt/first/moorage-link:kestrel\nmoorage-link:skiff\n",
    );
    let named_alike = next(&mut found).await;
    written(
        dir.path(),
        "/opt/second/moorage-link:kestrel\nmoorage-link:skiff\n",
    );
    let filed = next(&mut found).await;

    assert_eq!(
        named_alike.dial.describe(),
        "moorage-link skiff",
        "a line that names the way as it was named up front dials nothing"
    );
    assert_eq!(
        [listed.dial.describe(), filed.dial.describe()],
        [
            "/opt/first/moorage-link kestrel",
            "/opt/second/moorage-link kestrel"
        ],
        "the line by another path is dialled as the file's own way, and the way \
         named up front runs the path the node was started with"
    );
}
