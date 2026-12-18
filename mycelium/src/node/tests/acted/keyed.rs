//! The portal's word that the person's keys went to a cell
//! (`Keyed`): taken at the node's own socket from the one program
//! its machine declares as saying it and from no other process, and
//! kept as a line of the person's to that cell, by which an act
//! held to their line (`typed_within_s`) runs for it.
//!
//! A key the person types in a window joined to a session on
//! another machine is seen by one program alone, the portal that
//! hands it on to that session's terminal, and by no node. So the
//! portal says where their keys went to the node of the machine it
//! runs on, which proves its asker is the installed portal, in a
//! window the person opened and under no session, and lays the time
//! by its own record of the cell and its own clock. The word bears
//! no key, and what it names lays nothing by itself.
//!
//! Each case asks in the line a client writes and reads the line a
//! client reads, so each is refused as an unknown word by a node
//! from before the word. The kernel's folder of processes, the
//! program and what the machine declares are stand-ins under a
//! temporary folder.

use std::os::unix::fs::symlink;

use super::super::persons_marks::{said, words};
use super::super::runs_beside::refused;
use super::super::runs_dialled::WORKER;
use super::dialled::{ASKER, act_from};
use super::typed_within::{
    act_asked_by, declares_within, runs_for, saw_none, skiff_that_dialled, stands_on,
};
use super::*;

mod on_a_mac;
// Kept apart for this file's length: the portal's words read as one
// line by an act whose row counts its runs for a line.
mod one_line;

/// The portal's process, as the stand-in kernel names it.
const PORTAL: i32 = 62;

/// When each process these cases lay began, in clock ticks, as its
/// `stat` tells.
const BEGAN: u64 = 620;

/// The scope of the terminal the person opened the portal in, below
/// their service manager: no unit of the portal's own.
const WINDOW: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/kitty-2830-0.scope";

/// Has the stand-in kernel under `dir` tell of the process `pid`:
/// named `name`, a child of `parent`, begun at [`BEGAN`], in
/// [`WINDOW`], running the program at `runs`.
fn stands_in(dir: &Path, (pid, name, parent): (i32, &str, i32), runs: &Path) {
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("the process's folder is made");
    let status = format!("Name:\t{name}\nPPid:\t{parent}\n");
    fs::write(process.join("status"), status).expect("the process's status is written");
    let stat = format!("{pid} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {BEGAN} 0\n");
    fs::write(process.join("stat"), stat).expect("the process's stat is written");
    fs::write(process.join("cgroup"), format!("0::{WINDOW}\n")).expect("its scope is written");
    symlink(runs, process.join("exe")).expect("the program it runs is named");
}

/// Has `skiff` declare `proves`, beside all it declares already, as
/// what it takes the person's keys as handed on by.
fn declares_its_portal(skiff: &Shared<Memory>, proves: &Value) {
    let standing = fs::read(&skiff.declared).expect("what skiff declares is read");
    let mut standing: Value = serde_json::from_slice(&standing).expect("it declares in JSON");
    if let Some(standing) = standing.as_object_mut() {
        standing.insert("proves_keys".to_owned(), proves.clone());
    }
    fs::write(&skiff.declared, standing.to_string()).expect("its portal is declared");
}

/// `node` as it answers the process `pid` that began at `began`,
/// keeping what `node` keeps.
fn asked_by(node: &Shared<Memory>, pid: i32, began: Option<u64>) -> Shared<Memory> {
    let mut asked = node.clone();
    (asked.client, asked.client_started) = (Some(pid), began);
    asked
}

/// The program installed under `dir` as the portal, and the link the
/// machine's profile keeps to it.
fn installed(dir: &Path) -> (PathBuf, PathBuf) {
    let program = dir.join("portal-in-the-store");
    fs::write(&program, "").expect("the portal's program is laid");
    let link = dir.join("portal-in-the-profile");
    symlink(&program, &link).expect("the profile's link to the portal is laid");
    (program, link)
}

/// Skiff under `dir`, which dialled [`WORKER`], where the session at
/// [`ASKER`] stands, and holds its act to a line of the person's 1800
/// seconds old at most, with the portal installed and declared; and
/// the same node as the portal asks it: [`PORTAL`], in a window the
/// person opened, running the program the declared link leads to.
fn skiff_and_its_portal(dir: &Path) -> (Shared<Memory>, Shared<Memory>) {
    let skiff = skiff_that_dialled(dir);
    declares_within(&skiff, 1800);
    let (program, link) = installed(dir);
    declares_its_portal(&skiff, &json!({"program": link}));
    stands_in(dir, (PORTAL, "portal", 1), &program);
    let portal = asked_by(&skiff, PORTAL, Some(BEGAN));
    (skiff, portal)
}

/// The portal's word that the person's keys went to the cell at
/// `address` on `machine`.
fn keyed(address: &str, machine: &str) -> Value {
    json!({"Keyed": {"address": address, "machine": machine}})
}

/// What a node answers the word it took: kept, and the seconds its
/// asker leaves before the next for that cell.
fn kept() -> Value {
    json!({"Ok": {"Keyed": {"again_s": 5}}})
}

/// Holds `answer` to the refusal `why`, whole, in one line under 240
/// characters that opens as no unknown word's refusal does, and
/// `skiff` to having kept nothing of the person's for [`ASKER`].
async fn refused_keeping_nothing(skiff: &Shared<Memory>, answer: &Value, why: &str, of: &str) {
    assert_eq!(answer, &json!({"Err": why}), "wanted {of} refused so");
    assert!(
        why.len() < 240 && !why.contains('\n') && !why.starts_with("not a"),
        "wanted one line under 240 characters of {of}, as no unknown word is refused: {why}"
    );
    saw_none(&refused(skiff, act_from(WORKER, "skiff")).await, 1800);
}

// The person types in a window joined to a session on a worker, and
// that session asks an act of the machine they sit at which opens
// something before them. Until the portal says so, that machine's
// node saw no line of theirs to the session and refuses. Once the
// portal over the session's terminal says their keys went to it, the
// node holds that by its own record and clock, and runs the act.
#[tokio::test]
async fn the_portals_word_lets_an_act_held_to_the_persons_line_run_for_the_cell_keyed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
    // The address is taken in any case, as an inbox is named.
    let answer = said(&portal, &keyed(&ASKER.to_ascii_lowercase(), WORKER)).await;
    assert_eq!(
        answer,
        kept(),
        "wanted the portal's word taken, and the seconds to leave before the next said"
    );
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run for the cell the person's keys went to",
    )
    .await;
    // One time is kept an address, so a word sooner than the seconds
    // costs nothing and is taken all the same.
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted a second word inside the seconds taken as the first was"
    );
}

// Any process of the person's account can say the word. The node
// takes it from the program its machine declares alone: a shell in a
// window the person opened, and the launcher's own program, which
// proves this machine's surfaces and no keys, are each refused by
// their number; so are a process that took the portal's number since
// it connected and an asker the kernel names no process for. None
// lays a time.
#[tokio::test]
async fn a_process_of_the_persons_account_that_is_not_the_portal_is_refused_keyed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    let word = keyed(ASKER, WORKER);
    let shell = dir.join("a-shell");
    fs::write(&shell, "").expect("the shell's program is laid");
    stands_in(&dir, (63, "sh", 1), &shell);
    let launcher = skiff.client.expect("the launcher's process asks skiff");
    for (asked, pid, of) in [
        (asked_by(&skiff, 63, Some(BEGAN)), 63, "a shell in a window"),
        (skiff.clone(), launcher, "the launcher's program"),
    ] {
        let answer = said(&asked, &word).await;
        let why = words::naming(words::KEYED_ANOTHER, pid, "skiff");
        refused_keeping_nothing(&skiff, &answer, &why, of).await;
    }
    let since = asked_by(&skiff, PORTAL, Some(BEGAN + 1));
    let answer = said(&since, &word).await;
    refused_keeping_nothing(&skiff, &answer, words::TAKEN, "a number taken since").await;
    let mut unnamed = portal.clone();
    unnamed.client = None;
    let why = words::naming(words::KEYED_UNNAMED, 0, "skiff");
    let answer = said(&unnamed, &word).await;
    refused_keeping_nothing(&skiff, &answer, &why, "an asker no process is named for").await;
}

// The installed portal is a program any session can start, on a
// terminal of its own making that it writes keys to. One started
// below a session's pi is read as an agent's by its forebears, and
// one the node judges an agent's by what claims it is refused too:
// the word is the person's own portal's or nobody's.
#[tokio::test]
async fn the_installed_portal_started_by_a_session_is_refused_keyed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    let why = words::naming(words::KEYED_NOT_THE_PERSONS, 0, "skiff");
    let pi = dir.join("pi-in-the-store");
    fs::write(&pi, "").expect("the pi's program is laid");
    stands_in(&dir, (70, "pi", 1), &pi);
    stands_in(&dir, (71, "portal", 70), &dir.join("portal-in-the-store"));
    let below = asked_by(&skiff, 71, Some(BEGAN));
    let answer = said(&below, &keyed(ASKER, WORKER)).await;
    refused_keeping_nothing(&skiff, &answer, &why, "the portal below a session's pi").await;
    let mut claimed = portal.clone();
    claimed.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let answer = said(&claimed, &keyed(ASKER, WORKER)).await;
    refused_keeping_nothing(&skiff, &answer, &why, "a portal judged an agent's").await;
}

// The word vouches for the cell it names, where it stands: a session
// of another address on that worker is refused the act, and so is
// one that says the same address from another machine.
#[tokio::test]
async fn the_portals_word_for_one_cell_lets_no_act_run_for_another_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    stands_on(&skiff, "s-beside", "B3S1D3", WORKER);
    assert_eq!(
        said(&portal, &keyed("B3S1D3", WORKER)).await,
        kept(),
        "wanted the portal's word for the cell beside taken"
    );
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
    runs_for(
        &skiff,
        act_asked_by("B3S1D3", WORKER),
        "the act run for the cell the keys went to",
    )
    .await;
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted the portal's word for the first cell taken"
    );
    let elsewhere = refused(&skiff, act_asked_by(ASKER, "wren")).await;
    saw_none(&elsewhere, 1800);
}

// The node lays the time by its own record of the cell, never by the
// word: an address it lists no session at, and an address it lists
// on another machine than the word says, are each refused, and
// nothing is kept for the session that does stand there.
#[tokio::test]
async fn keys_said_handed_to_a_cell_the_node_lists_none_of_are_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    for (address, machine) in [("N0C3LL", WORKER), (ASKER, "wren"), (ASKER, "skiff")] {
        let why = words::KEYED_UNLISTED
            .replace("HERE", "skiff")
            .replace("ADDRESS", address)
            .replace("MACHINE", machine);
        let answer = said(&portal, &keyed(address, machine)).await;
        let of = format!("keys said handed to {address} on {machine}");
        refused_keeping_nothing(&skiff, &answer, &why, &of).await;
    }
}

// The time is kept in the node's memory alone, as every line it saw
// is: a node that started again holds none of what the portal said
// before, and refuses until the person's keys next go to the cell.
#[tokio::test]
async fn a_node_that_started_again_holds_nothing_of_what_the_portal_said_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted the portal's word taken"
    );
    let mut again = skiff.clone();
    again.marks = Arc::default();
    saw_none(&refused(&again, act_from(WORKER, "skiff")).await, 1800);
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run by the node that took the word",
    )
    .await;
}

// A machine says which program its node takes the word from, in its
// built configuration alone. One that declares none, or declares it
// in a shape its node doesn't read, takes the word from nobody, the
// installed portal among them; and one whose declared link leads
// nowhere, as in the moment of a switch, takes none until it leads
// to the program again.
#[tokio::test]
async fn a_machine_that_declares_no_portal_takes_keyed_from_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    let (program, link) = installed(&dir);
    stands_in(&dir, (PORTAL, "portal", 1), &program);
    let portal = asked_by(&skiff, PORTAL, Some(BEGAN));
    let undeclared = words::naming(words::KEYED_UNDECLARED, 0, "skiff");
    let answer = said(&portal, &keyed(ASKER, WORKER)).await;
    refused_keeping_nothing(&skiff, &answer, &undeclared, "a machine declaring none").await;
    for misshapen in [json!("portal"), json!({"program": "bin/portal"})] {
        declares_its_portal(&skiff, &misshapen);
        let answer = said(&portal, &keyed(ASKER, WORKER)).await;
        let of = format!("a machine declaring {misshapen}");
        refused_keeping_nothing(&skiff, &answer, &undeclared, &of).await;
    }
    declares_its_portal(&skiff, &json!({"program": link}));
    fs::remove_file(&link).expect("the profile's link is taken away");
    let nowhere = words::naming(words::KEYED_LEADS_NOWHERE, 0, "skiff");
    let answer = said(&portal, &keyed(ASKER, WORKER)).await;
    refused_keeping_nothing(&skiff, &answer, &nowhere, "a link that leads nowhere").await;
    symlink(&program, &link).expect("the profile's link is laid again");
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted the word taken once the link leads to the portal again"
    );
}

// No person sits at a machine made for agents, so no key of theirs
// is handed on there: its node takes the word from nobody, whatever
// it declares and whatever asks.
#[tokio::test]
async fn a_machine_no_person_works_on_takes_keyed_from_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    let mut unworked = portal.clone();
    unworked.processes = Arc::new(Processes::clone(&portal.processes).unattended());
    let why = words::naming(words::KEYED_UNWORKED, 0, "skiff");
    let answer = said(&unworked, &keyed(ASKER, WORKER)).await;
    refused_keeping_nothing(&skiff, &answer, &why, "a machine no person works on").await;
}

// A word of the wrong shape is refused in the page's words, never a
// parser's, so its asker tells a node that knows the word from one
// before it: one that names less than its two words, an address
// that is none, and a machine's name that is none.
#[tokio::test]
async fn a_keyed_of_the_wrong_shape_is_refused_in_the_pages_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    for (word, why) in [
        (json!({"Keyed": {}}), words::KEYED_ALL),
        (json!({"Keyed": ASKER}), words::KEYED_ALL),
        (json!({"Keyed": {"address": ASKER}}), words::KEYED_ALL),
        (json!({"Keyed": {"machine": WORKER}}), words::KEYED_ALL),
        (keyed("not an address", WORKER), words::ADDRESS),
        (keyed("", WORKER), words::ADDRESS),
        (keyed(ASKER, "../skiff"), words::MACHINE),
        (keyed(ASKER, ""), words::MACHINE),
        (
            json!({"Keyed": {"address": ASKER, "machine": 7}}),
            words::MACHINE,
        ),
    ] {
        let answer = said(&portal, &word).await;
        refused_keeping_nothing(&skiff, &answer, why, &word.to_string()).await;
    }
}
