//! The tests of what the switch's reader keeps of the switch's hardware
//! address between rounds, replayed through a real file: read again each
//! round, so removing it learns the switch anew without a restart, and a
//! keep that failed made again before the file is read.

use super::tests::{ANOTHER, MAC, PASSWORD, round, signed_in_by_now, switch_on_loopback};
use super::*;

/// Where a test's switch is said to be, in what's journalled.
const ADDRESS: &str = "10.0.0.2";

/// What the journal says of removing the kept file, before naming it:
/// the warning first, so a line cut short drops the name before it.
const REMOVING_SAID: &str = "removing the file that keeps it anywhere but at home sends its \
                             password to whatever answers there, and removing it at home \
                             learns the switch anew";

fn folder(name: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("net-switch-kept-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder for the test");
    folder
}

fn kept_at(file: &Path) -> Keeping {
    Keeping::read(Some(Record::named(
        file.to_path_buf(),
        "the switch's hardware address",
        "signing in only to it until a restart",
    )))
}

/// A round that read the switch's status.
fn answering() -> Report {
    let (address, _) = switch_on_loopback(true);
    round(&agent(), &address, Some(PASSWORD), 10)
}

/// A round that read no status.
fn signed_out() -> Report {
    Report {
        schema: switch::SCHEMA.into(),
        read_at: 70,
        state: SourceState::SignedOut,
        reason: None,
        status: None,
        answered_at: None,
        since: None,
        silent_for: None,
        hardware: None,
        address: None,
    }
}

#[test]
fn a_kept_file_removed_learns_the_switch_anew_without_a_restart() {
    let folder = folder("removed");
    let file = folder.join(KNOWN);
    fs::write(&file, format!("{MAC}\n")).expect("the kept file");
    let mut keeping = kept_at(&file);
    let start = keeping.told(ADDRESS);
    let path = file.display();
    assert_eq!(
        start,
        Some(format!(
            "the switch is kept as the box answering from {MAC}; {REMOVING_SAID}: {path}"
        )),
        "the start doesn't say which box is kept, the warning, the way out, then where"
    );
    assert_eq!(
        keeping.reread(ADDRESS),
        None,
        "a file unchanged was said again"
    );
    fs::remove_file(&file).expect("the file removed");
    let removed = keeping.reread(ADDRESS);
    assert_eq!(
        removed.as_deref(),
        Some(
            "no hardware address is kept for the switch yet: the first box the neighbour table \
             lists at 10.0.0.2 to serve its status is kept as it, and until one does every box \
             listed there is sent its password"
        ),
        "a file removed wasn't said, or not which boxes are sent the password"
    );
    let journal = keeping.after(&answering(), Some(ANOTHER.to_owned()));
    assert_eq!(
        keeping.known.as_deref(),
        Kept::Is(ANOTHER),
        "the box answering wasn't learned once the file was removed"
    );
    assert!(
        journal.iter().any(|said| said.contains(ANOTHER)),
        "the box learned wasn't said: {journal:?}"
    );
    assert_eq!(
        fs::read_to_string(&file).expect("the file kept again"),
        format!("{ANOTHER}\n"),
        "the box learned wasn't kept"
    );
    assert_eq!(
        keeping.reread(ADDRESS),
        None,
        "the file it kept itself was taken for a change"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_kept_file_changed_or_emptied_is_taken_at_the_next_round() {
    let folder = folder("changed");
    let file = folder.join(KNOWN);
    fs::write(&file, format!("{MAC}\n")).expect("the kept file");
    let mut keeping = kept_at(&file);
    fs::write(&file, format!("{ANOTHER}\n")).expect("the file changed");
    let changed = keeping.reread(ADDRESS);
    assert!(
        changed
            .as_deref()
            .is_some_and(|said| said.contains(&format!("answering from {ANOTHER}"))),
        "a file changed wasn't said: {changed:?}"
    );
    assert_eq!(
        keeping.known.as_deref(),
        Kept::Is(ANOTHER),
        "the box the file names now isn't the one held"
    );
    fs::write(&file, "").expect("the file emptied");
    let emptied = keeping.reread(ADDRESS);
    assert_eq!(
        emptied,
        Some(format!(
            "the switch's kept hardware address is empty, so no box is sent its password; \
             {REMOVING_SAID}: {}",
            file.display()
        )),
        "a file emptied wasn't said, or not the warning before the way out and the file"
    );
    assert_eq!(
        keeping.after(&answering(), Some(MAC.to_owned())),
        Vec::<String>::new(),
        "a status was kept over a file that lost its address"
    );
    assert_eq!(
        fs::read_to_string(&file).expect("the emptied file"),
        "",
        "the emptied file was written"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_keep_that_failed_is_made_again_and_the_file_isnt_read_meanwhile() {
    let folder = folder("failed");
    let file = folder.join(KNOWN);
    let mut keeping = kept_at(&file);
    assert_eq!(
        keeping.known.as_deref(),
        Kept::Unlearned,
        "a file that isn't there was read as something"
    );
    // A folder in the file's place can't be renamed over, as a full disk
    // fails a keep partway; read, it would say the file is lost.
    fs::create_dir_all(file.join("in-the-way")).expect("a folder in the file's place");
    let failed = keeping.after(&answering(), Some(ANOTHER.to_owned()));
    assert!(
        failed.iter().any(|said| said.contains("can't write")),
        "the failed keep wasn't said: {failed:?}"
    );
    assert_eq!(
        keeping.reread(ADDRESS),
        None,
        "the file was read while its keep was still to make"
    );
    assert_eq!(
        keeping.known.as_deref(),
        Kept::Is(ANOTHER),
        "the box learned was lost to a keep that failed"
    );
    fs::remove_dir_all(&file).expect("the folder taken away");
    let again = keeping.after(&signed_out(), None);
    assert!(
        again.iter().any(|said| said.contains("kept again")),
        "the keep made again wasn't said: {again:?}"
    );
    assert_eq!(
        fs::read_to_string(&file).expect("the file kept"),
        format!("{ANOTHER}\n"),
        "the keep wasn't made again"
    );
    assert_eq!(
        keeping.reread(ADDRESS),
        None,
        "the file kept was taken for a change"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn an_unread_neighbour_tables_line_says_why_and_what_follows_and_a_read_one_has_none() {
    // The line is said once, as `run` asks before its first round.
    assert_eq!(
        (
            unread(Ok(String::new())),
            unread(Err(io::ErrorKind::PermissionDenied.into()))
        ),
        (
            None,
            Some(
                "the neighbour table can't be read (permission denied), so no box is sent the \
                 switch's password and no status is read as its, and the report says only that \
                 none is listed"
                    .to_owned()
            )
        ),
        "a table read was said, or one unread was said otherwise"
    );
}

#[test]
fn the_table_is_asked_only_once_a_sign_in_has_connected() {
    // Port 0 is one nothing can listen on, so the kernel refuses it.
    let sent = sign_in("127.0.0.1:0", PASSWORD, || {
        panic!("the table was asked before a connection was made")
    });
    assert!(
        matches!(sent, Sent::Unanswered("it refused the connection")),
        "a sign-in refused its connection was taken otherwise"
    );
    let (address, heard) = switch_on_loopback(false);
    let sent = sign_in(&address, PASSWORD, || Some("not the switch".into()));
    assert!(
        matches!(&sent, Sent::Withheld(why) if why == "not the switch"),
        "a sign-in the table withheld went"
    );
    assert_eq!(
        signed_in_by_now(&address, &heard),
        0,
        "the password went once the table withheld it"
    );
}
