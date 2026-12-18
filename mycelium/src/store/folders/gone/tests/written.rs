//! How a machine's file is written as one session more is let go: the
//! session is laid at the end of the file that stands, so what is
//! written is the session's own words whatever the file holds; a file
//! cut short, or one that ends in no words, answers each session
//! whole before that and is written whole by the next; and two
//! writers of one file are ordered.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::super::rows::tests::{settled, store};
use super::super::super::{Folders, GONE, GONE_KEPT, now};
use super::super::Said;

/// What a session `session` says of itself, in some seven hundred
/// bytes: ten such fill a file past the length under which one is
/// written whole.
pub(super) fn said_by(session: &str) -> Value {
    let title = "a".repeat(600);
    json!({"session": session, "addresses": [session.to_uppercase()], "title": title})
}

/// Where tern's file lies in `folder`, the claims or the folder they
/// name.
pub(super) fn terns(folder: &Path) -> PathBuf {
    folder.join(format!("tern{GONE}"))
}

/// Lays tern's file in `claims` by hand, as one write of it whole
/// leaves it, and answers what it says: `count` sessions, each let
/// go at `at`.
pub(super) fn laid(claims: &Path, count: usize, at: i64) -> BTreeMap<String, Value> {
    let kept: BTreeMap<String, Value> = (0..count)
        .map(|nth| format!("lane-{nth:04}"))
        .map(|session| {
            let one = json!({"at": at, "presence": said_by(&session)});
            (session, one)
        })
        .collect();
    relaid(claims, &kept);
    kept
}

/// Lays tern's file in `claims` by hand to say `kept`.
pub(super) fn relaid(claims: &Path, kept: &BTreeMap<String, Value>) {
    let bytes = serde_json::to_vec(kept).expect("a file's words");
    fs::write(terns(claims), bytes).expect("tern's file is laid by hand");
}

/// Lets `session` go as one tern ran.
fn let_go(store: &Folders, session: &str) {
    store
        .keep_gone(session, "tern", said_by(session))
        .expect("kept among those gone");
}

/// The sessions the file at `path` says, read as any reader of a
/// JSON object reads it.
pub(super) fn said_in(path: &Path) -> BTreeMap<String, Value> {
    let bytes = fs::read(path).expect("the file is read");
    serde_json::from_slice(&bytes).expect("the file reads whole, as one object")
}

/// The ids of the sessions the file at `path` says, in their order.
fn ids_in(path: &Path) -> Vec<String> {
    said_in(path).into_keys().collect()
}

/// The ids of the sessions `store` answers as gone, in its order.
fn answered(store: &Folders) -> Vec<String> {
    settled();
    let gone = store.let_go();
    gone.into_iter().map(|one| one.presence.session).collect()
}

/// The ids `lane-0000` to the one before `count`, as [`laid`] names
/// its sessions, with `more` after them.
fn lanes(count: usize, more: &[&str]) -> Vec<String> {
    let laid = (0..count).map(|nth| format!("lane-{nth:04}"));
    laid.chain(more.iter().map(|one| (*one).to_owned()))
        .collect()
}

/// How many bytes this thread has asked its kernel to write, to any
/// file, as the kernel counts them.
#[cfg(target_os = "linux")]
fn written_by_this_thread() -> u64 {
    let said = fs::read_to_string("/proc/thread-self/io").expect("what the kernel counted");
    let mut words = said.split_whitespace().skip_while(|word| *word != "wchar:");
    let count = words.nth(1).and_then(|count| count.parse().ok());
    count.expect("a count of the bytes this thread wrote")
}

/// How many bytes one session let go costs a store whose file of
/// tern's holds `kept` sessions, and whose claims `told` was handed
/// first.
#[cfg(target_os = "linux")]
fn cost_beside(kept: usize, told: impl Fn(&Path, &Path)) -> u64 {
    let (dir, store, claims) = store();
    told(dir.path(), &claims);
    laid(&claims, kept, now());
    let_go(&store, "lane-first");
    let before = written_by_this_thread();
    let_go(&store, "lane-new");
    written_by_this_thread() - before
}

/// How many bytes a file of one session, `lane-new`, holds.
#[cfg(target_os = "linux")]
fn its_own_bytes() -> u64 {
    let alone = json!({"lane-new": {"at": now(), "presence": said_by("lane-new")}});
    let bytes = serde_json::to_vec(&alone).expect("a file's words");
    u64::try_from(bytes.len()).expect("a length")
}

// The measure this holds: a machine's file was written whole for each
// session let go, so a file of 647 KB written four times in a minute
// cost its node 2.59 MB, and each session let go cost more than the
// last all week. Held to Linux, where the kernel counts what a thread
// writes.
#[cfg(target_os = "linux")]
#[test]
fn a_session_let_go_writes_its_own_bytes_whatever_its_machines_file_holds() {
    let own = its_own_bytes();
    let (ten, thousand) = (cost_beside(10, |_, _| ()), cost_beside(1000, |_, _| ()));
    assert!(
        thousand <= own + 16,
        "a session let go beside a thousand kept wrote {thousand} bytes, where what it says \
         of itself is {own}"
    );
    assert_eq!(
        ten, thousand,
        "what a session let go writes grew with the sessions kept: {ten} bytes beside ten \
         and {thousand} beside a thousand"
    );
}

/// Makes a folder beside the claims that only this account may write
/// in, and has the claims name it as where sessions gone are written
/// too.
pub(super) fn told_beside(dir: &Path, claims: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let told = dir.join("told");
    fs::create_dir(&told).expect("the folder told is made");
    fs::set_permissions(&told, fs::Permissions::from_mode(0o750)).expect("its own to write in");
    std::os::unix::fs::symlink(&told, claims.join(".gone-told")).expect("the claims name it");
    told
}

// The copy a worker's sessions read is the claims' file again, so a
// copy written whole doubled what each session let go cost.
#[cfg(target_os = "linux")]
#[test]
fn a_session_let_go_writes_its_own_bytes_twice_where_the_claims_name_a_folder() {
    let own = its_own_bytes();
    let told = |dir: &Path, claims: &Path| drop(told_beside(dir, claims));
    let thousand = cost_beside(1000, told);
    assert!(
        thousand <= 2 * (own + 16),
        "a session let go beside a thousand kept wrote {thousand} bytes to the claims and \
         the folder they name, where what it says of itself is {own}"
    );
}

// A file renamed into place is a new file each time, which costs its
// whole length; one written at its end is the file that stood.
#[test]
fn a_session_let_go_is_laid_at_the_end_of_the_file_that_stands() {
    let (_dir, store, claims) = store();
    laid(&claims, 10, now());
    let file = terns(&claims);
    let stood = fs::metadata(&file).expect("its stat").ino();
    let held = fs::read(&file).expect("the file is read");
    let_go(&store, "lane-new");
    assert_eq!(
        fs::metadata(&file).expect("its stat").ino(),
        stood,
        "the file was made anew for one session more"
    );
    let holds = fs::read(&file).expect("the file is read");
    assert!(
        holds.starts_with(&held[..held.len() - 1]),
        "what the file held up to its closing brace isn't what it opens with"
    );
    assert!(
        holds[held.len() - 1..].starts_with(b",\n\"lane-new\""),
        "the session laid begins no line of its own, where a reader of a file cut short \
         cuts it"
    );
    assert_eq!(
        ids_in(&file),
        lanes(10, &["lane-new"]),
        "the file reads as one object of the ten and the one let go"
    );
    assert_eq!(
        answered(&store),
        lanes(10, &["lane-new"]),
        "and the store answers each"
    );
}

/// How many sessions `store` holds in memory of the files of
/// sessions gone in `claims`, as it last read them.
fn held_of(store: &Folders, claims: &Path) -> usize {
    let mut held = 0;
    let read_anew = |_: &[u8]| None::<Said>;
    let each = |_: &str, said: &Said| held += said.len();
    store.gone.each((claims, GONE), read_anew, each);
    held
}

// A file written at its end holds a session past its week until it
// is next written whole, so a reader that kept all a file says held
// in memory up to twice what it answers.
#[test]
fn a_session_past_its_week_as_its_file_is_read_costs_its_reader_no_memory() {
    let (_dir, store, claims) = store();
    let mut kept = laid(&claims, 10, now());
    let old = now() - GONE_KEPT - 1;
    for one in kept.values_mut().take(6) {
        one["at"] = old.into();
    }
    relaid(&claims, &kept);
    assert_eq!(
        answered(&store),
        lanes(10, &[]).split_off(6),
        "the four within their week are answered"
    );
    assert_eq!(
        held_of(&store, &claims),
        4,
        "the store holds in memory other than the four sessions within their week"
    );
}

/// Cuts the file at `path` short inside its last session's words, as
/// a writer that died laying them leaves it.
pub(super) fn cut_short(path: &Path) {
    let whole = fs::read(path).expect("the file is read");
    fs::write(path, &whole[..whole.len() - 40]).expect("cut short");
}

// A file cut short said no sessions at all, so one writer that died
// mid-write had every session its machine ran read as never gone.
#[test]
fn a_file_cut_short_answers_each_session_whole_before_the_cut() {
    let (_dir, store, claims) = store();
    laid(&claims, 3, now());
    cut_short(&terns(&claims));
    assert_eq!(
        answered(&store),
        lanes(2, &[]),
        "the two sessions whole before the cut are answered, and the one cut isn't"
    );
}

// And the next session of that machine let go took the file for
// empty, so the week's sessions before it were lost for good.
#[test]
fn a_file_cut_short_is_written_whole_by_its_machines_next_session_let_go() {
    let (_dir, store, claims) = store();
    laid(&claims, 10, now());
    let file = terns(&claims);
    cut_short(&file);
    let_go(&store, "lane-new");
    assert_eq!(
        ids_in(&file),
        lanes(9, &["lane-new"]),
        "the file reads whole again: the nine before the cut and the one let go"
    );
}

/// Lays bytes that are no words over the last forty of the file at
/// `path`, inside its last session's words: as a machine that reset
/// in a write in place leaves a file whose new length was kept and
/// whose last words weren't.
fn ends_in_no_words(path: &Path) {
    let mut whole = fs::read(path).expect("the file is read");
    let from = whole.len() - 40;
    whole[from..].fill(0);
    fs::write(path, whole).expect("a tail of no words");
}

// A file that ends in bytes that are no words fails its reader in
// its words, not at their end: read as no object of sessions, it
// said none of the sessions whole before those bytes.
#[test]
fn a_file_that_ends_in_no_words_answers_each_session_whole_before_them() {
    let (_dir, store, claims) = store();
    laid(&claims, 3, now());
    ends_in_no_words(&terns(&claims));
    assert_eq!(
        answered(&store),
        lanes(2, &[]),
        "the two sessions whole before the bytes that are no words are answered, and the \
         one they lie in isn't"
    );
}

// And the next session of that machine let go wrote the file whole
// from none, so its week of sessions went for good.
#[test]
fn a_file_that_ends_in_no_words_is_written_whole_by_its_machines_next_session_let_go() {
    let (_dir, store, claims) = store();
    laid(&claims, 10, now());
    let file = terns(&claims);
    ends_in_no_words(&file);
    let_go(&store, "lane-new");
    assert_eq!(
        ids_in(&file),
        lanes(9, &["lane-new"]),
        "the file reads whole again: the nine before the bytes that are no words and the \
         one let go"
    );
}

// A file one of whose sessions isn't as a let-go writes it said
// none of them, the sessions whole before that one among them.
#[test]
fn a_session_of_another_shape_costs_its_file_no_session_before_it() {
    let (_dir, store, claims) = store();
    let mut kept = laid(&claims, 3, now());
    let last = kept.get_mut("lane-0002").expect("the last of the three");
    last["at"] = "soon".into();
    relaid(&claims, &kept);
    assert_eq!(
        answered(&store),
        lanes(2, &[]),
        "the two sessions before the one whose time is no number are answered"
    );
}

/// Whether a lock on the file numbered `inode` is waited for, as the
/// kernel lists the locks it holds and those that wait on each.
#[cfg(target_os = "linux")]
fn waited_for(inode: u64) -> bool {
    let locks = fs::read_to_string("/proc/locks").expect("the kernel's locks");
    let its = format!(":{inode}");
    locks
        .lines()
        .filter(|line| line.contains("->"))
        .any(|line| line.split_whitespace().any(|word| word.ends_with(&its)))
}

/// Lets `lane-new` go on a thread of its own while this one holds the
/// turn on tern's file in `claims`, runs `meanwhile` once the let-go
/// waits its turn, or has ended where it takes none, then gives the
/// turn up and waits for the let-go to end. The let-go's end is heard
/// as its thread drops what it would send on, so each look waits on
/// that end and not on a clock of its own; the case is given up after
/// a minute of looks, since a let-go the kernel never lists as waiting
/// would hold it for good.
#[cfg(target_os = "linux")]
fn let_go_as_another_writes(store: &Folders, claims: &Path, meanwhile: impl FnOnce()) {
    use rustix::fs::FlockOperation;
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;
    const LOOK: Duration = Duration::from_millis(10);
    const LOOKS: u32 = 6000;
    let held = fs::File::open(terns(claims)).expect("the file is opened");
    rustix::fs::flock(&held, FlockOperation::LockExclusive).expect("held as its writer holds it");
    let inode = held.metadata().expect("its stat").ino();
    let apart = store.clone();
    let (ending, ends) = mpsc::channel::<()>();
    let letting = std::thread::spawn(move || {
        let_go(&apart, "lane-new");
        drop(ending);
    });
    let seen = (0..LOOKS).any(|_| {
        waited_for(inode) || !matches!(ends.recv_timeout(LOOK), Err(RecvTimeoutError::Timeout))
    });
    assert!(
        seen,
        "the session let go neither ended nor was seen to wait for its file"
    );
    meanwhile();
    drop(held);
    letting.join().expect("the session is let go");
}

// A whole write renames a new file over the one that stood, so a
// writer that waited its turn on the old file, and laid its session
// at that file's end, laid it where nothing reads. Held to Linux,
// where the kernel lists who waits on a lock.
#[cfg(target_os = "linux")]
#[test]
fn a_session_let_go_while_its_file_is_replaced_is_laid_in_the_file_that_took_its_place() {
    let (_dir, store, claims) = store();
    laid(&claims, 10, now());
    let file = terns(&claims);
    let_go_as_another_writes(&store, &claims, || {
        let other = json!({"lane-other": {"at": now(), "presence": said_by("lane-other")}});
        let staged = claims.join(".tern.gone.staged");
        fs::write(&staged, other.to_string()).expect("the other writer's file is staged");
        fs::rename(&staged, &file).expect("and takes the place of the one that stood");
    });
    assert_eq!(
        ids_in(&file),
        ["lane-new", "lane-other"],
        "the file that took the place holds what its writer laid and the session let go"
    );
}

// The copy for a worker's sessions is level with the claims' file
// once written, so it takes the same words at its end.
#[test]
fn a_copy_level_with_the_claims_is_laid_at_its_end_as_the_claims_file_is() {
    let (dir, store, claims) = store();
    let told = told_beside(dir.path(), &claims);
    laid(&claims, 10, now());
    let_go(&store, "lane-first");
    let copy = terns(&told);
    let stood = fs::metadata(&copy).expect("the copy's stat").ino();
    let_go(&store, "lane-new");
    assert_eq!(
        fs::read(&copy).expect("the copy is read"),
        fs::read(terns(&claims)).expect("the claims' is read"),
        "the copy says other than the claims' file"
    );
    assert_eq!(
        fs::metadata(&copy).expect("the copy's stat").ino(),
        stood,
        "the copy was made anew for one session more"
    );
}

// A copy is level as its writer looks, and may be behind by the time
// that writer's turn on the claims' file comes: words laid at the end
// of such a copy would leave it saying other than the claims' file.
// Held to Linux, where the kernel lists who waits on a lock.
#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_falls_behind_as_its_writer_waits_is_laid_whole() {
    let (dir, store, claims) = store();
    let told = told_beside(dir.path(), &claims);
    laid(&claims, 10, now());
    let_go(&store, "lane-first");
    let copy = terns(&told);
    let_go_as_another_writes(&store, &claims, || cut_short(&copy));
    assert_eq!(
        fs::read(&copy).expect("the copy is read"),
        fs::read(terns(&claims)).expect("the claims' is read"),
        "the copy says other than the claims' file"
    );
}
