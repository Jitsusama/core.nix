//! A node told where its sessions' harness keeps its state, by
//! `--harness-state` or its unit's `MYCELIUM_HARNESS_STATE`, says in
//! its journal what it finds of the folder as it starts. What its
//! unit says in its environment it starts itself again without, told
//! so by the flag, so nothing it starts inherits it. A node told the
//! link its sessions' harness stands at, by `--harness-link` or its
//! unit's `MYCELIUM_HARNESS_LINK`, says with its machine the commit
//! the build that link names was built from.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::Child;
use std::time::{Duration, Instant};

use process::{made, mycelium};
use serde_json::Value;

mod process;

/// How long the node has to start.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a node says of a folder it is told and takes.
const TAKEN: &str = "as where its sessions' harness keeps its state";

/// A node stopped once its case is done with it, however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that can't be told to stop is not waited for, which
        // would have its case wait as long as it runs.
        if self.0.kill().is_ok() {
            let _ = self.0.wait();
        }
    }
}

/// Starts a node under `home`, its runtime folder made there, with
/// `flags`, and `said` in its environment as its unit says where its
/// sessions' harness keeps its state, and waits until it serves; its
/// journal is `home`'s `journal`. One that never serves is stopped as
/// the wait fails.
fn started(home: &Path, flags: &[&str], said: Option<&str>) -> Running {
    let said = said.map(|said| ("MYCELIUM_HARNESS_STATE", said));
    started_with(home, flags, said)
}

/// [`started`], with `said` a variable and what its unit says in it.
/// A node gives its look at a link it is told one second of the
/// real clock, and says so where a machine too busy gave the look
/// none: such a start judges nothing of the link, so the node is
/// stopped and started anew, its journal begun again, for as long
/// as a start has.
fn started_with(home: &Path, flags: &[&str], said: Option<(&str, &str)>) -> Running {
    let runtime = home.join("r");
    let mut words = vec!["node", "--machine", "kestrel"];
    words.extend_from_slice(flags);
    let until = Instant::now() + PATIENCE;
    loop {
        let mut private = fs::DirBuilder::new();
        private.mode(0o700).create(&runtime).expect("made");
        let mut node = mycelium(home, &words);
        if let Some((variable, said)) = said {
            node.env(variable, said);
        }
        let journal = fs::File::create(home.join("journal")).expect("its journal is made");
        let node = Running(node.stderr(journal).spawn().expect("the node starts"));
        let socket = runtime.join("mycelium").join("work.sock");
        made(&runtime, &socket, PATIENCE);
        if self::said(home, "gave its look no answer within") == 0 {
            return node;
        }
        drop(node);
        assert!(
            Instant::now() < until,
            "a node's look at the link it is told is answered within its second at some start \
             in {} s",
            PATIENCE.as_secs()
        );
        fs::remove_dir_all(&runtime).expect("its runtime folder taken away");
    }
}

/// Whether `line` is one a node's measure says of a reading of its
/// link that wasn't done within its second, or of that reading's
/// end: what a machine too busy to read in a second has it say,
/// which no case here judges.
fn of_a_late_reading(line: &str) -> bool {
    line.contains(" wasn't read within ") || line.contains(" that wasn't done within ")
}

/// How many lines of the journal of the node under `home` hold
/// `words`, those of a reading that wasn't done in time left out
/// ([`of_a_late_reading`]).
fn said(home: &Path, words: &str) -> usize {
    let journal = fs::read_to_string(home.join("journal")).expect("its journal");
    let lines = journal.lines().filter(|line| !of_a_late_reading(line));
    lines.filter(|line| line.contains(words)).count()
}

/// How many lines of the journal of the node under `home` end in
/// `words`, so a line that says more after them is not counted.
fn ended(home: &Path, words: &str) -> usize {
    let journal = fs::read_to_string(home.join("journal")).expect("its journal");
    journal.lines().filter(|line| line.ends_with(words)).count()
}

/// The folder `name` under `home`, made, as a path's words.
fn folder(home: &Path, name: &str) -> String {
    let folder = home.join(name);
    fs::create_dir(&folder).expect("made");
    folder.to_str().expect("a path of plain words").to_owned()
}

// A worker machine's unit starts whichever build its link names, and
// one from before the flag would refuse it, so the unit says the
// folder in the node's environment. The node starts itself again told
// so by the flag: it serves, which one that kept the variable would
// never do, and says once that it takes the folder.
#[test]
fn a_unit_says_where_its_sessions_harness_keeps_its_state_in_the_nodes_environment() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let harness = folder(home, "harness");
    let node = started(home, &[], Some(&harness));
    let taken = format!("kestrel's node is told {harness} {TAKEN}");
    assert_eq!(said(home, &taken), 1, "the folder its unit said, once");
    drop(node);
}

// A node given the flag, whose unit says the variable too, takes the
// folder its flag names and is told the other by nothing.
#[test]
fn a_flag_names_the_harnesss_folder_over_what_the_unit_says() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (flagged, unit) = (folder(home, "flagged"), folder(home, "said"));
    let flag = format!("--harness-state={flagged}");
    let node = started(home, &[&flag], Some(&unit));
    let taken = format!("kestrel's node is told {flagged} {TAKEN}");
    assert_eq!(said(home, &taken), 1, "the folder its flag names, once");
    assert_eq!(said(home, &unit), 0, "and the one its unit said nowhere");
    drop(node);
}

// A name not whole from the root is passed on as it is said: the node
// started again says so of it, once, and reads its own state home.
#[test]
fn a_unit_that_names_a_folder_not_whole_from_the_root_is_said_once() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let node = started(home, &[], Some("state/harness"));
    let unwhole = "state/harness isn't named whole from the root, as --harness-state";
    assert_eq!(said(home, unwhole), 1, "said once, with its name as given");
    drop(node);
}

// A unit that says the variable as nothing says nothing of a folder:
// the node serves, told of none, and its journal holds no line of one.
#[test]
fn a_unit_that_says_the_harnesss_folder_as_nothing_tells_the_node_of_none() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let node = started(home, &[], Some(""));
    let of_a_folder = "its sessions' harness keeps its state";
    assert_eq!(said(home, of_a_folder), 0, "no line of a folder told");
    drop(node);
}

/// A commit, whole.
const COMMIT: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// Another commit, whole.
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// A link `name` under `home` to a harness laid there in a folder
/// named by `commit`, as a path's words.
fn link_to(home: &Path, name: &str, commit: &str) -> String {
    let (build, link) = (home.join(commit), home.join(name));
    fs::create_dir(&build).expect("a harness laid");
    std::os::unix::fs::symlink(&build, &link).expect("the link pointed");
    link.to_str().expect("a path of plain words").to_owned()
}

/// What the node under `home` says its machine's sessions start
/// under, as `mycelium machine` prints it: null where it says
/// nothing.
fn starts_under(home: &Path) -> Value {
    let said = mycelium(home, &["machine"])
        .output()
        .expect("mycelium runs");
    let said: Value = serde_json::from_slice(&said.stdout).expect("its machine, as JSON");
    let machine = said
        .pointer("/Ok/Machine")
        .unwrap_or_else(|| panic!("the node answers with its machine: {said}"));
    machine.get("starts_under").cloned().unwrap_or(Value::Null)
}

/// [`starts_under`], asked until `done` of what the node says, for
/// as long as a start has, and what it said last: a measure waits
/// one second of the real clock for its reading of the link, and
/// says nothing of it where a machine too busy gave it none, which
/// is read anew at a later ask.
fn asked_until(home: &Path, done: impl Fn(&Value) -> bool) -> Value {
    let until = Instant::now() + PATIENCE;
    loop {
        let says = starts_under(home);
        if done(&says) || Instant::now() >= until {
            return says;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// [`starts_under`], asked until the node says something
/// ([`asked_until`]); null where it says nothing to the end.
fn read_under(home: &Path) -> Value {
    asked_until(home, |says| !says.is_null())
}

/// What a node says of a link it is told and takes.
const LINK_TAKEN: &str = "as the link its sessions' harness stands at";

/// What it says after that where nothing stands there.
const NO_LINK: &str = "and no link stands there, so kestrel says nothing of what its sessions \
                       start under until one does; lay the link, or tell the node another by \
                       --harness-link or MYCELIUM_HARNESS_LINK in its unit";

/// What it says after that where what stands there is no link.
const NOT_A_LINK: &str = "and what stands there is no link, so kestrel says nothing of what its \
                          sessions start under while it stands; tell the node the link that \
                          leads to the harness's build, by --harness-link or \
                          MYCELIUM_HARNESS_LINK in its unit";

/// What it says after that where the link there leads by `hop`, its
/// first, to nothing that stands.
fn leads_nowhere(hop: &str) -> String {
    format!(
        "and the link leads by \"{hop}\" to nothing that stands, so kestrel says nothing of \
         what its sessions start under until it does; lay the build where that way ends, \
         point the link at the harness's build, or tell the node another by --harness-link \
         or MYCELIUM_HARNESS_LINK in its unit"
    )
}

/// What it says after that, and after why, where it is let look at
/// the place by nothing.
const SHUT_OUT: &str = "so kestrel says nothing of what its sessions start under until it \
                        can; let the node, as its unit runs it, reach the folders above the \
                        link, or tell the node another by --harness-link or \
                        MYCELIUM_HARNESS_LINK in its unit";

/// What it says after that, and after why, where it can't look at
/// the place for any other reason.
const UNSEEN: &str = "so kestrel says nothing of what its sessions start under until it can; \
                      mend the way to the link, or tell the node another by --harness-link or \
                      MYCELIUM_HARNESS_LINK in its unit";

/// The second the link `link` was pointed, by its own time.
fn pointed(link: &str) -> u64 {
    let pointed = fs::symlink_metadata(link).and_then(|link| link.modified());
    let pointed = pointed.expect("the link's own time");
    let pointed = pointed.duration_since(std::time::UNIX_EPOCH);
    pointed.expect("after 1970").as_secs()
}

// A unit says the link in the node's environment, as it says the
// folder above, and the node started again reads that link: its
// machine says the commit the harness it leads to is named by, since
// the link's own time.
#[test]
fn a_unit_says_the_link_its_sessions_harness_stands_at_and_the_machine_says_its_commit() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let link = link_to(home, "current", COMMIT);
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", &link)));
    let says = read_under(home);
    assert_eq!(
        says["commit"], COMMIT,
        "the commit its harness is named by: {says}"
    );
    assert_eq!(
        says["since"].as_u64(),
        Some(pointed(&link)),
        "since the link's own time: {says}"
    );
    let taken = format!("kestrel's node is told {link} {LINK_TAKEN}");
    assert_eq!(said(home, &taken), 1, "the link its unit said, once");
    assert_eq!(
        ended(home, &taken),
        1,
        "and no more after it: a link stands there"
    );
    drop(node);
}

// A link said with a slash after it names the link still, never the
// folder it leads to, and a part that is one dot names nothing: the
// node says it took the link, named with neither, and its machine
// says the commit the link's target is named by, since the link's
// own time.
#[test]
fn a_link_said_with_a_slash_after_it_is_read_as_the_link_it_names() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let link = link_to(home, "current", COMMIT);
    let slashed = format!("{link}/./");
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", &slashed)));
    let taken = format!("kestrel's node is told {link} {LINK_TAKEN}");
    assert_eq!(said(home, &taken), 1, "the link named with no slash, once");
    assert_eq!(
        said(home, &format!("{link}/")),
        0,
        "and with a slash or a dot after it nowhere"
    );
    let says = read_under(home);
    assert_eq!(
        says["commit"], COMMIT,
        "the commit the link's own target is named by: {says}"
    );
    assert_eq!(
        says["since"].as_u64(),
        Some(pointed(&link)),
        "since the link's own time: {says}"
    );
    drop(node);
}

// A node told a link where none stands as it starts says so once,
// with what its keeper can do, serves, and says nothing of what its
// sessions start under: it reads the link it was told alone. A link
// laid there after is read at a measure after, with no start
// between. A folder in the link's place is no link, which the node
// says of it once, in words of its own, and says nothing of it. A
// link named under a plain file can't be looked at, which it says
// once with the error's own words and a way that fits. No measure
// tells the journal more of any of them. A link that stands and
// whose target lies under a plain file is one that stands: the node
// says it took it and no more, why it isn't read being a measure's
// to say.
#[test]
fn a_node_told_a_link_that_stands_nowhere_says_so_once_and_reads_it_once_laid() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let link = home.join("current");
    let link = link.to_str().expect("a path of plain words");
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", link)));
    let absent = format!("mycelium: kestrel's node is told {link} {LINK_TAKEN}, {NO_LINK}");
    assert_eq!(ended(home, &absent), 1, "said once, whole");
    let says = starts_under(home);
    assert_eq!(says, Value::Null, "no link there, so nothing is said");
    assert_eq!(
        link_to(home, "current", COMMIT),
        link,
        "the link laid there"
    );
    let says = read_under(home);
    assert_eq!(says["commit"], COMMIT, "the link laid is read: {says}");
    assert_eq!(said(home, link), 1, "and nothing more is said of it");
    drop(node);

    let other = tempfile::tempdir().expect("a home");
    let other = other.path();
    let folder = other.join(COMMIT);
    fs::create_dir_all(folder.join("share/agentic-harness")).expect("a folder laid");
    fs::write(folder.join("share/agentic-harness/commit"), COMMIT).expect("its file");
    let folder = folder.to_str().expect("a path of plain words");
    let node = started_with(other, &[], Some(("MYCELIUM_HARNESS_LINK", folder)));
    let no_link = format!("mycelium: kestrel's node is told {folder} {LINK_TAKEN}, {NOT_A_LINK}");
    assert_eq!(ended(other, &no_link), 1, "a folder is no link, said once");
    let says = starts_under(other);
    assert_eq!(says, Value::Null, "a folder says nothing");
    assert_eq!(said(other, folder), 1, "and no measure says more of it");
    drop(node);

    let third = tempfile::tempdir().expect("a home");
    let third = third.path();
    fs::write(third.join("plain"), COMMIT).expect("a plain file");
    let under = third.join("plain/current");
    let under = under.to_str().expect("a path of plain words");
    let node = started_with(third, &[], Some(("MYCELIUM_HARNESS_LINK", under)));
    let unseen = format!(
        "mycelium: kestrel's node is told {under} {LINK_TAKEN}, which it can't look at: Not a \
         directory (os error 20), {UNSEEN}"
    );
    assert_eq!(
        ended(third, &unseen),
        1,
        "a link named under a file, said once"
    );
    let says = starts_under(third);
    assert_eq!(
        says,
        Value::Null,
        "a place that can't be looked at says nothing"
    );
    assert_eq!(said(third, under), 1, "and no measure says more of it");
    drop(node);

    let fourth = tempfile::tempdir().expect("a home");
    let fourth = fourth.path();
    fs::write(fourth.join("plain"), OTHER).expect("a file that is no folder");
    let aimed = fourth.join("current");
    std::os::unix::fs::symlink(fourth.join("plain/build"), &aimed).expect("a link laid");
    let aimed = aimed.to_str().expect("a path of plain words");
    let node = started_with(fourth, &[], Some(("MYCELIUM_HARNESS_LINK", aimed)));
    let why = "can't be read: Not a directory (os error 20)";
    let says = asked_until(fourth, |says| says.is_null() && said(fourth, why) > 0);
    drop(node);
    let stands = format!("mycelium: kestrel's node is told {aimed} {LINK_TAKEN}");
    assert_eq!(
        ended(fourth, &stands),
        1,
        "a link whose target can't be reached stands, and is said as taken"
    );
    assert_eq!(says, Value::Null, "a build not reached says nothing");
    assert_eq!(said(fourth, why), 1, "and a measure says why, once");
}

// A node told a link that stands and leads to nothing that stands
// says so once as it starts, in words of its own and with what its
// keeper can do, serves, and says nothing of what its sessions
// start under; no measure tells the journal more of it. A build
// laid where the link leads is read at a measure after, with no
// start between. The line says where the link leads, so its keeper
// sees what to lay there or what was mistyped.
#[test]
fn a_node_told_a_link_that_leads_to_nothing_says_so_once_and_reads_its_build_once_laid() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (link, build) = (home.join("current"), home.join(COMMIT));
    std::os::unix::fs::symlink(&build, &link).expect("a link to nothing laid");
    let link = link.to_str().expect("a path of plain words");
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", link)));
    let nowhere = leads_nowhere(build.to_str().expect("a path of plain words"));
    let nowhere = format!("mycelium: kestrel's node is told {link} {LINK_TAKEN}, {nowhere}");
    assert_eq!(ended(home, &nowhere), 1, "said once, whole");
    let says = starts_under(home);
    assert_eq!(
        says,
        Value::Null,
        "a link that leads to nothing says nothing"
    );
    assert_eq!(said(home, link), 1, "and no measure says more of it");
    fs::create_dir(&build).expect("the build laid where the link leads");
    let says = read_under(home);
    assert_eq!(
        says["commit"], COMMIT,
        "the build laid there is read: {says}"
    );
    assert_eq!(said(home, link), 1, "and nothing more is said of the link");
    drop(node);
}

// Where a link leads is said in the link's own words, by its first
// hop: one laid to a name beside it is said by that name, and by no
// path the node or a measure made of it, and one that leads to
// nothing through a second link is said by that link's name, never
// as a place where nothing stands.
#[test]
fn a_link_that_leads_to_nothing_is_said_with_where_it_leads_as_the_link_says_it() {
    let home = tempfile::tempdir().expect("a home");
    let link = home.path().join("current");
    let beside = format!("versions/{OTHER}");
    std::os::unix::fs::symlink(&beside, &link).expect("a link to a name beside it");
    let link = link.to_str().expect("a path of plain words");
    let node = started_with(home.path(), &[], Some(("MYCELIUM_HARNESS_LINK", link)));
    let says = starts_under(home.path());
    drop(node);
    assert_eq!(says, Value::Null, "a link to nothing says nothing");
    let nowhere = leads_nowhere(&beside);
    let nowhere = format!("mycelium: kestrel's node is told {link} {LINK_TAKEN}, {nowhere}");
    assert_eq!(
        ended(home.path(), &nowhere),
        1,
        "said once, whole, in the link's own words"
    );
    let made = home.path().join(&beside);
    let made = made.to_str().expect("a path of plain words");
    assert_eq!(
        said(home.path(), made),
        0,
        "and by no path made of them, at the start or at a measure"
    );

    let other = tempfile::tempdir().expect("a home");
    let chained = other.path().join("current");
    std::os::unix::fs::symlink("second", &chained).expect("a link to a second link");
    std::os::unix::fs::symlink(&beside, other.path().join("second")).expect("the second link");
    let chained = chained.to_str().expect("a path of plain words");
    let node = started_with(other.path(), &[], Some(("MYCELIUM_HARNESS_LINK", chained)));
    drop(node);
    let through = leads_nowhere("second");
    let through = format!("mycelium: kestrel's node is told {chained} {LINK_TAKEN}, {through}");
    assert_eq!(
        ended(other.path(), &through),
        1,
        "a way that ends at nothing past a second link is said by its first hop"
    );
}

/// A folder shut to every account, opened to its own again once its
/// case is done with it, however that ends, so the folder it stands
/// in can be taken away.
struct Shut(std::path::PathBuf);

impl Shut {
    /// Shuts `folder`.
    fn at(folder: &Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o000)).expect("the folder shut");
        Self(folder.to_owned())
    }
}

impl Drop for Shut {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        // One that can't be opened is left: its case has said what
        // it found already.
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

// A node told a link under a folder its account can't search can't
// look at the place: it says so once as it starts, with the error's
// own words and what its keeper can do, never that no link stands
// there, serves, and says nothing of what its sessions start under.
// An account that looks past a shut folder is held to none of it,
// and says so aloud.
#[test]
fn a_node_told_a_link_it_cant_look_at_says_so_with_the_errors_own_words() {
    use std::io::Write;
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let shut = home.join("shut");
    fs::create_dir(&shut).expect("a folder laid");
    let link = link_to(&shut, "current", COMMIT);
    let shut = Shut::at(&shut);
    if fs::symlink_metadata(&link).is_ok() {
        let aloud = "a_node_told_a_link_it_cant_look_at_says_so_with_the_errors_own_words \
                     judged nothing: this account looks past a folder shut to it\n";
        let said = std::io::stderr().write_all(aloud.as_bytes());
        said.expect("said aloud");
        return;
    }
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", &link)));
    let says = starts_under(home);
    drop(node);
    drop(shut);
    let unseen = format!(
        "mycelium: kestrel's node is told {link} {LINK_TAKEN}, which it can't look at: \
         Permission denied (os error 13), {SHUT_OUT}"
    );
    assert_eq!(ended(home, &unseen), 1, "said once, whole");
    assert_eq!(said(home, &link), 1, "and no measure says more of it");
    assert_eq!(says, Value::Null, "a place not looked at says nothing");
}

// A node given the flag, whose unit says the variable too, reads the
// link its flag names and the other nowhere.
#[test]
fn a_flag_names_the_harnesss_link_over_what_the_unit_says() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (flagged, unit) = (
        link_to(home, "flagged", COMMIT),
        link_to(home, "said", OTHER),
    );
    let flag = format!("--harness-link={flagged}");
    let node = started_with(home, &[&flag], Some(("MYCELIUM_HARNESS_LINK", &unit)));
    let says = read_under(home);
    assert_eq!(
        says["commit"], COMMIT,
        "the commit of the harness its flag's link leads to: {says}"
    );
    drop(node);
}

// A link not named whole from the root is passed on as it is said:
// the node started again says so of it, once, serves, and reads no
// link by that name, though the name leads to one from where the
// node runs.
#[test]
fn a_unit_that_names_a_link_not_whole_from_the_root_is_said_once_and_no_link_is_read_by_it() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let link = link_to(home, "current", COMMIT);
    let here = std::env::current_dir().expect("where the tests run");
    let up = "../".repeat(here.components().count() - 1);
    let unwhole = format!("{up}{}", link.trim_start_matches('/'));
    assert!(
        fs::symlink_metadata(&unwhole).is_ok_and(|link| link.is_symlink()),
        "{unwhole} leads to the link from where the node runs"
    );
    let node = started_with(home, &[], Some(("MYCELIUM_HARNESS_LINK", &unwhole)));
    let passed = format!(
        "passes over the harness link it was told, {unwhole}: it isn't named whole from the \
         root, as `--harness-link`"
    );
    assert_eq!(said(home, &passed), 1, "said once, with its name as given");
    let says = starts_under(home);
    assert_ne!(
        says["commit"], COMMIT,
        "a link not named whole from the root is read by nothing: {says}"
    );
    drop(node);
}
