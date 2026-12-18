//! Cases of a links file that comes to name a provider's program by
//! another path, as an update moves it: the line is the way it was
//! dialled as, so its link stands and nothing is dialled for it, and
//! what else a file may change about a line makes a way of its own
//! as before.

use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncReadExt as _;
use tokio::sync::mpsc;

use crate::link::dial::{Dial as _, Program, Way};
use crate::link::discovery::{Discovery as _, Filed, Found, Named, SshFile};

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
        file: vec![dir.join("vias")],
        ssh_file: None,
        every: Duration::from_millis(10),
    }
    .found()
}

/// A temporary folder's links file followed under a paused clock,
/// with the ways it finds. The folder is put there only once the
/// follower has looked for one to watch, so nothing but the clock
/// wakes its reads: a watch wakes one from a thread of its own, and
/// such a wake, caught half made, hides a tick's wake of the same
/// task, so the paused clock runs on past the tick.
async fn followed_paused() -> (tempfile::TempDir, Finds) {
    tokio::time::pause();
    let dir = tempfile::tempdir().expect("a temporary folder");
    std::fs::remove_dir(dir.path()).expect("the folder taken away");
    let found = followed(dir.path(), Vec::new());
    tokio::task::yield_now().await;
    std::fs::create_dir(dir.path()).expect("the folder put back");
    (dir, found)
}

/// The next way `found` has, failing past [`PATIENCE`] rather than
/// waiting on a dial that never comes.
async fn next(found: &mut Finds) -> Found<Way> {
    tokio::time::timeout(PATIENCE, found.recv())
        .await
        .expect("a dial in time")
        .expect("a dial")
}

/// The next way `found` has, as it is described.
async fn next_described(found: &mut Finds) -> String {
    next(found).await.dial.describe()
}

/// Whether what found a way names it still, asked the once with no
/// wait: a link whose way is named no longer ends.
async fn named_still(named: &Named) -> bool {
    tokio::time::timeout(Duration::ZERO, named.unnamed())
        .await
        .is_err()
}

#[tokio::test]
async fn a_line_that_moves_its_programs_path_alone_keeps_its_way_and_is_dialled_no_second_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    // A line taken out ends its link at the second read that doesn't
    // name it. Skiff comes with the move and osprey after it, so the
    // dial of each shows a read of its own has passed since the move.
    // Skiff's line stands ahead of the moved one, so the way moves to
    // the line of its own program and place, not the file's first.
    written(
        dir.path(),
        "moorage-link:skiff\n/opt/second/moorage-link:tern\n",
    );
    let with_the_move = next_described(&mut found).await;
    written(
        dir.path(),
        "moorage-link:skiff\n/opt/second/moorage-link:tern\nmoorage-link:osprey\n",
    );
    let a_read_on = next_described(&mut found).await;

    assert_eq!(
        [with_the_move, a_read_on],
        ["moorage-link skiff", "moorage-link osprey"],
        "only the machines added are dialled"
    );
    assert!(
        named_still(&tern.named).await,
        "the way dialled by the first path is named still, so its link stands"
    );
    assert_eq!(
        tern.dial.describe(),
        "/opt/second/moorage-link tern",
        "the way's next dial runs its program by the path the file names now"
    );
    assert_eq!(
        crate::lines::said_holding("by another path"),
        [format!(
            "the links file {} names /opt/second/moorage-link tern where it named \
             /opt/first/moorage-link tern, a program of the same file name for the same \
             place by another path: its way stands as dialled, and its next dial runs \
             the program by the path named now",
            dir.path().join("vias").display()
        )],
        "the log says the move the once"
    );
}

#[tokio::test]
async fn a_line_whose_programs_path_moves_and_moves_back_keeps_its_way_through_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    // Each write adds a machine, whose dial shows a read has taken it.
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\nmoorage-link:skiff\n",
    );
    let moved = next_described(&mut found).await;
    let between = tern.dial.describe();
    written(
        dir.path(),
        "/opt/first/moorage-link:tern\nmoorage-link:skiff\nmoorage-link:osprey\n",
    );
    let moved_back = next_described(&mut found).await;
    written(
        dir.path(),
        "/opt/first/moorage-link:tern\nmoorage-link:skiff\nmoorage-link:osprey\n\
         moorage-link:wren\n",
    );
    let a_read_on = next_described(&mut found).await;

    assert_eq!(
        [moved, moved_back, a_read_on],
        [
            "moorage-link skiff",
            "moorage-link osprey",
            "moorage-link wren"
        ],
        "only the machines added are dialled"
    );
    assert!(
        named_still(&tern.named).await,
        "the way is named still, so its link stands"
    );
    assert_eq!(
        [between, tern.dial.describe()],
        [
            "/opt/second/moorage-link tern",
            "/opt/first/moorage-link tern"
        ],
        "the way runs its program by the second path between the two, and by the \
         first again after"
    );
}

#[tokio::test]
async fn two_lines_that_differ_in_their_programs_path_alone_are_one_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(
        dir.path(),
        "/opt/first/moorage-link:tern\n/opt/second/moorage-link:tern\nmoorage-link:skiff\n",
    );
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;
    let after_tern = next_described(&mut found).await;

    // Gull shows a second read that found both of tern's lines. Then
    // the first path's line goes; osprey and wren each show a read.
    written(
        dir.path(),
        "/opt/first/moorage-link:tern\n/opt/second/moorage-link:tern\nmoorage-link:skiff\n\
         moorage-link:gull\n",
    );
    let both_again = next_described(&mut found).await;
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\nmoorage-link:skiff\nmoorage-link:osprey\n",
    );
    let first_gone = next_described(&mut found).await;
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\nmoorage-link:skiff\nmoorage-link:osprey\n\
         moorage-link:wren\n",
    );
    let a_read_on = next_described(&mut found).await;

    assert_eq!(
        [after_tern, both_again, first_gone, a_read_on],
        [
            "moorage-link skiff",
            "moorage-link gull",
            "moorage-link osprey",
            "moorage-link wren"
        ],
        "tern is dialled the once"
    );
    assert_eq!(
        crate::lines::said_holding("nothing is dialled for it while"),
        [format!(
            "the links file {} names /opt/second/moorage-link tern, which stands dialled \
             as /opt/first/moorage-link tern, a program of the same file name for the \
             same place by another path: nothing is dialled for it while a line names \
             /opt/first/moorage-link tern",
            dir.path().join("vias").display()
        )],
        "the log says the second line passed over the once"
    );
    assert!(
        named_still(&tern.named).await,
        "the way is named still by the line left, so its link stands"
    );
    assert_eq!(
        tern.dial.describe(),
        "/opt/second/moorage-link tern",
        "the way's next dial runs its program by the path of the line left"
    );
}

#[tokio::test]
async fn a_line_added_by_another_path_ahead_of_the_one_dialled_leaves_its_way_as_it_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    // Skiff and osprey each show a read that found both of tern's
    // lines, the one by another path written ahead of the one dialled.
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\n/opt/first/moorage-link:tern\nmoorage-link:skiff\n",
    );
    let with_the_line = next_described(&mut found).await;
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\n/opt/first/moorage-link:tern\nmoorage-link:skiff\n\
         moorage-link:osprey\n",
    );
    let a_read_on = next_described(&mut found).await;

    assert_eq!(
        [with_the_line, a_read_on],
        ["moorage-link skiff", "moorage-link osprey"],
        "only the machines added are dialled"
    );
    assert_eq!(
        tern.dial.describe(),
        "/opt/first/moorage-link tern",
        "a way whose path a line names still runs its program there"
    );
    assert_eq!(
        crate::lines::said_holding("by another path"),
        [format!(
            "the links file {} names /opt/second/moorage-link tern, which stands dialled \
             as /opt/first/moorage-link tern, a program of the same file name for the \
             same place by another path: nothing is dialled for it while a line names \
             /opt/first/moorage-link tern",
            dir.path().join("vias").display()
        )],
        "the log says the line passed over the once, and no move"
    );
}

#[tokio::test]
async fn a_moved_line_taken_out_ends_its_link_and_is_dialled_afresh_put_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    written(
        dir.path(),
        "/opt/second/moorage-link:tern\nmoorage-link:skiff\n",
    );
    let with_the_move = next_described(&mut found).await;
    written(dir.path(), "moorage-link:skiff\n");
    tokio::time::timeout(PATIENCE, tern.named.unnamed())
        .await
        .expect("the line taken out ends its link");
    written(
        dir.path(),
        "/opt/third/moorage-link:tern\nmoorage-link:skiff\n",
    );
    let put_back = next(&mut found).await;

    assert_eq!(
        with_the_move, "moorage-link skiff",
        "the move dials nothing for tern"
    );
    assert_eq!(
        [tern.dial.describe(), put_back.dial.describe()],
        [
            "/opt/second/moorage-link tern",
            "/opt/third/moorage-link tern"
        ],
        "the line put back is dialled as a way of its own, and the way that ended \
         is left as it ran"
    );
    assert_eq!(
        crate::lines::said_holding("no longer names"),
        [format!(
            "the links file {} no longer names moorage-link:tern, so its link ends",
            dir.path().join("vias").display()
        )],
        "the log names the line that left by its program's file name and its place"
    );
}

#[tokio::test]
async fn a_way_whose_path_moved_runs_its_program_by_the_path_named_now() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = dir.path().join("asked");
    // A stand-in provider in a folder of its own, which writes down
    // the path it was run by and the words it was run with.
    let stand_in = |folder: &str| {
        let folder = dir.path().join(folder);
        std::fs::create_dir(&folder).expect("a folder");
        let body = format!("printf '%s\\n' \"$0\" \"$@\" > '{}'\n", asked.display());
        super::provider(&folder, &body)
    };
    let (first, second) = (stand_in("first"), stand_in("second"));
    written(dir.path(), &format!("{first}:tern\n"));
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    written(dir.path(), &format!("{second}:tern\nmoorage-link:skiff\n"));
    let with_the_move = next_described(&mut found).await;
    // The stand-in ends once it has written, which ends its output.
    let mut link = tern.dial.dial("work").await.expect("the program starts");
    let mut unsaid = Vec::new();
    tokio::time::timeout(PATIENCE, link.reading.read_to_end(&mut unsaid))
        .await
        .expect("the program ends in time")
        .expect("its output is read to its end");
    let dialled = std::fs::read_to_string(&asked).expect("the provider was run");
    let released = tern.dial.release().await.expect("a program can release");

    assert_eq!(
        with_the_move, "moorage-link skiff",
        "the move dials nothing for tern"
    );
    assert_eq!(
        dialled,
        format!("{second}\nlink\n--realm\nwork\ntern\n"),
        "the way's next dial runs the program at the path the file names now"
    );
    released.expect("the release ends well");
    assert_eq!(
        std::fs::read_to_string(&asked).expect("the provider was asked"),
        format!("{second}\nrelease\ntern\n"),
        "its release runs the program by that path too"
    );
    assert_eq!(
        tern.dial.there(&[]),
        [second.as_str(), "run", "tern", "--"],
        "its words for a terminal there run the program by that path too"
    );
}

#[tokio::test]
async fn a_file_that_moves_the_path_of_its_every_line_dials_none_of_them_and_ends_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(
        dir.path(),
        "/opt/first/moorage-link:tern\n/opt/first/moorage-link:skiff\n\
         /opt/first/moorage-link:osprey\n",
    );
    let mut found = followed(dir.path(), Vec::new());
    let ways = [
        next(&mut found).await,
        next(&mut found).await,
        next(&mut found).await,
    ];
    let run_by = || ways.each_ref().map(|way| way.dial.describe());

    // Wren comes with the move and gull after it, so the dial of each
    // shows a read of its own has passed since the move.
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\n/opt/second/moorage-link:skiff\n\
         /opt/second/moorage-link:osprey\nmoorage-link:wren\n",
    );
    let with_the_move = next_described(&mut found).await;
    let at_the_move = run_by();
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\n/opt/second/moorage-link:skiff\n\
         /opt/second/moorage-link:osprey\nmoorage-link:wren\nmoorage-link:gull\n",
    );
    let a_read_on = next_described(&mut found).await;

    assert_eq!(
        [with_the_move, a_read_on],
        ["moorage-link wren", "moorage-link gull"],
        "only the machines added are dialled"
    );
    let moved = [
        "/opt/second/moorage-link tern",
        "/opt/second/moorage-link skiff",
        "/opt/second/moorage-link osprey",
    ];
    assert_eq!(
        [at_the_move, run_by()],
        [moved.map(str::to_owned), moved.map(str::to_owned)],
        "each way runs its program by the path named now from the read that \
         found the move"
    );
    for way in &ways {
        assert!(
            named_still(&way.named).await,
            "{} is named still, so its link stands",
            way.dial.describe()
        );
    }
    assert_eq!(
        crate::lines::said_holding("its way stands as dialled").len(),
        moved.len(),
        "the log says each way's move the once"
    );
}

#[tokio::test]
async fn a_line_of_another_way_that_reads_as_the_path_a_way_ran_holds_up_no_move() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/moor:tern skiff\n");
    let mut found = followed(dir.path(), Vec::new());
    let first = next(&mut found).await;

    // The second line is another program for another place, though
    // it is described as the first way was: `/opt/moor tern skiff`.
    // Osprey shows a read of its own has passed since.
    written(
        dir.path(),
        "/opt/new/moor:tern skiff\n/opt/moor tern:skiff\n",
    );
    let another = next(&mut found).await;
    written(
        dir.path(),
        "/opt/new/moor:tern skiff\n/opt/moor tern:skiff\nmoorage-link:osprey\n",
    );
    let a_read_on = next_described(&mut found).await;

    assert_eq!(
        another.dial.there(&[]),
        ["/opt/moor tern", "run", "skiff", "--"],
        "the line of another program and place is dialled as a way of its own"
    );
    assert_eq!(a_read_on, "moorage-link osprey", "and nothing else is");
    assert_eq!(
        first.dial.there(&[]),
        ["/opt/new/moor", "run", "tern skiff", "--"],
        "the first way runs its program by the path its own line names now"
    );
    assert!(
        named_still(&first.named).await,
        "the first way is named still, so its link stands"
    );
}

#[tokio::test]
async fn a_last_line_not_yet_whole_that_names_the_path_a_way_runs_holds_the_way_to_it() {
    let (dir, mut found) = followed_paused().await;
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let tern = next(&mut found).await;

    // The line by the path dialled is written last with no newline,
    // so the first read to find it takes it as no line yet. Skiff
    // shows that read, and osprey the one that takes the line.
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\nmoorage-link:skiff\n/opt/first/moorage-link:tern",
    );
    let before_it_is_taken = next_described(&mut found).await;
    // The clock is paused, so the follower's next tick comes only
    // once this case waits: it takes no read between that dial
    // and this line.
    let between = tern.dial.describe();
    written(
        dir.path(),
        "/opt/second/moorage-link:tern\nmoorage-link:skiff\nmoorage-link:osprey\n\
         /opt/first/moorage-link:tern",
    );
    let once_taken = next_described(&mut found).await;

    assert_eq!(
        [before_it_is_taken, once_taken],
        ["moorage-link skiff", "moorage-link osprey"],
        "only the machines added are dialled"
    );
    assert_eq!(
        [between, tern.dial.describe()],
        [
            "/opt/first/moorage-link tern",
            "/opt/first/moorage-link tern"
        ],
        "the way runs the path its last line names, before that line is taken \
         and after"
    );
    assert!(
        named_still(&tern.named).await,
        "the way is named still, so its link stands"
    );
}

#[tokio::test]
async fn a_line_passed_over_before_a_move_is_said_passed_over_anew_after_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let mut found = followed(dir.path(), Vec::new());
    let tern = next(&mut found).await;

    // The second path's line is passed over for the first, the way
    // moves to a third, and the second's line is laid beside that.
    // Each write adds a machine, whose dial shows a read has taken it.
    written(
        dir.path(),
        "/opt/first/moorage-link:tern\n/opt/second/moorage-link:tern\nmoorage-link:skiff\n",
    );
    let beside_the_first = next_described(&mut found).await;
    written(
        dir.path(),
        "/opt/third/moorage-link:tern\nmoorage-link:skiff\nmoorage-link:osprey\n",
    );
    let moved = next_described(&mut found).await;
    written(
        dir.path(),
        "/opt/third/moorage-link:tern\n/opt/second/moorage-link:tern\nmoorage-link:skiff\n\
         moorage-link:osprey\nmoorage-link:wren\n",
    );
    let beside_the_third = next_described(&mut found).await;

    assert_eq!(
        [beside_the_first, moved, beside_the_third],
        [
            "moorage-link skiff",
            "moorage-link osprey",
            "moorage-link wren"
        ],
        "only the machines added are dialled"
    );
    assert_eq!(
        tern.dial.describe(),
        "/opt/third/moorage-link tern",
        "the way runs the path it moved to"
    );
    let passed_over = |runs: &str| {
        format!(
            "the links file {} names /opt/second/moorage-link tern, which stands dialled \
             as {runs}, a program of the same file name for the same place by another \
             path: nothing is dialled for it while a line names {runs}",
            dir.path().join("vias").display()
        )
    };
    assert_eq!(
        crate::lines::said_holding("nothing is dialled for it while"),
        [
            passed_over("/opt/first/moorage-link tern"),
            passed_over("/opt/third/moorage-link tern")
        ],
        "the log says the line passed over for the path the way ran then, and \
         again for the path it moved to"
    );
}

#[tokio::test]
async fn a_last_line_not_yet_whole_moves_no_way_to_its_path_until_it_is_taken() {
    let (dir, mut found) = followed_paused().await;
    written(dir.path(), "/opt/first/moorage-link:tern\n");
    let tern = next(&mut found).await;

    // The line by another path is written last with no newline, so
    // the first read to find it takes it as no line yet: it may be a
    // longer line caught part-way. Skiff shows that read, and osprey
    // the one that takes the line, found the same a second time.
    written(
        dir.path(),
        "moorage-link:skiff\n/opt/second/moorage-link:tern",
    );
    let before_it_is_taken = next_described(&mut found).await;
    // The clock is paused, so the follower's next tick comes only
    // once this case waits: it takes no read between that dial
    // and this line.
    let between = tern.dial.describe();
    written(
        dir.path(),
        "moorage-link:skiff\nmoorage-link:osprey\n/opt/second/moorage-link:tern",
    );
    let once_taken = next_described(&mut found).await;

    assert_eq!(
        [before_it_is_taken, once_taken],
        ["moorage-link skiff", "moorage-link osprey"],
        "only the machines added are dialled"
    );
    assert_eq!(
        [between, tern.dial.describe()],
        [
            "/opt/first/moorage-link tern",
            "/opt/second/moorage-link tern"
        ],
        "the way runs the path it was dialled by until the line is taken, and \
         the path the line names from then"
    );
    assert!(
        named_still(&tern.named).await,
        "the way is named still, so its link stands"
    );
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
async fn a_way_named_up_front_keeps_its_path_whatever_path_the_file_names_its_program_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "/opt/second/moorage-link:kestrel\n");
    let up_front = Program::parse("/opt/first/moorage-link:kestrel").expect("a via");
    let mut found = followed(dir.path(), vec![Way::Program(up_front)]);

    let listed = next(&mut found).await;
    let filed = next(&mut found).await;
    written(
        dir.path(),
        "/opt/third/moorage-link:kestrel\nmoorage-link:skiff\n",
    );
    let with_the_move = next_described(&mut found).await;

    assert_eq!(
        [listed.dial.describe(), filed.dial.describe()],
        [
            "/opt/first/moorage-link kestrel",
            "/opt/third/moorage-link kestrel"
        ],
        "the way named up front runs the path the node was started with, and the \
         file's own way the path the file names now"
    );
    assert_eq!(
        with_the_move, "moorage-link skiff",
        "only the machine added is dialled"
    );
}

#[tokio::test]
async fn an_ssh_line_that_changes_anything_of_its_destination_is_a_way_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "mycelium@192.0.2.5\n");
    let mut found = Filed {
        listed: Vec::new(),
        file: Vec::new(),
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
