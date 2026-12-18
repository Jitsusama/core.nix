//! The portal's word taken on a Mac, whose kernel keeps no folder
//! of processes: from the process its kernel tells as running the
//! program the machine declares, by either name a store keeps of
//! that file, and from no other. What a Mac's kernel tells of a
//! process is a stand-in, a file by the process's number in the
//! folder `kernel` under the root its tools are found under, and
//! the `ps` that lists its processes is a stand-in under that root
//! too.

use super::*;

/// The terminal the person opened, which launchd started: the
/// portal and every other process these cases lay run below it.
const TERMINAL: i32 = 60;

/// The number the stand-in kernel gave the portal's process alone.
const PORTALS: u64 = 6200;

/// Skiff under `dir` as [`skiff_and_its_portal`] has it, the portal
/// installed and declared, but reading its processes as a Mac does:
/// by a `ps` that lists the terminal and `below` it, each a number
/// and a name, under the root answered beside it. That root's
/// kernel tells nothing of any process until [`kernel_tells`].
fn skiff_on_a_mac(dir: &Path, below: &[(i32, &str)]) -> (Shared<Memory>, PathBuf) {
    let mut skiff = skiff_that_dialled(dir);
    declares_within(&skiff, 1800);
    let (_, link) = installed(dir);
    declares_its_portal(&skiff, &json!({"program": link}));
    let root = dir.join("mac");
    fs::create_dir_all(root.join("bin")).expect("the folder of the stand-in's tools is made");
    let listed: Vec<String> = (below.iter())
        .map(|(pid, name)| format!("echo '{pid} {TERMINAL} /bin/{name}'\n"))
        .collect();
    crate::stand_in::program(
        &root.join("bin/ps"),
        &format!(
            "#!/bin/sh\n[ \"$*\" = '-axo pid=,ppid=,comm=' ] || exit 0\n\
             echo '{TERMINAL} 1 /bin/terminal'\n{}",
            listed.concat()
        ),
    );
    skiff.processes = Arc::new(Processes::Listed(root.clone()));
    (skiff, root)
}

/// Has the stand-in kernel under `root` tell `told` of the process
/// `pid`, a line a fact.
fn kernel_tells(root: &Path, pid: i32, told: &str) {
    let kernel = root.join("kernel");
    fs::create_dir_all(&kernel).expect("the stand-in kernel's folder is made");
    fs::write(kernel.join(pid.to_string()), told).expect("the process is told of");
}

/// What the stand-in kernel tells of a process it gave the number
/// `unique` alone, which runs `program` under `dir`.
fn told(dir: &Path, unique: u64, program: &str) -> String {
    let program = dir.join(program);
    format!(
        "unique {unique}\nversion 62\nfirst 60\nprogram {}\n",
        program.display()
    )
}

/// `skiff` as the process `pid` asks it, having read of that
/// process, as it took the connection up, what its kernel tells of
/// it now.
fn asked_on_a_mac(skiff: &Shared<Memory>, pid: i32) -> Shared<Memory> {
    asked_by(skiff, pid, start_taken(pid, &skiff.processes, "client"))
}

/// Lays `name` under `dir` as a second name of the installed
/// portal's file, as a store does of files alike.
fn portal_named_again(dir: &Path, name: &str) {
    let name = dir.join(name);
    fs::create_dir_all(name.parent().expect("a name lies in a folder"))
        .and_then(|()| fs::hard_link(dir.join("portal-in-the-store"), name))
        .expect("the second name is laid");
}

// A Mac keeps no folder of processes, so its node reads the program
// of the process that asks from what its kernel tells of that
// process. The portal in a terminal the person opened, running the
// program the declared link leads to, has its word taken there as on
// Linux, and the act held to the person's line runs for the cell.
#[tokio::test]
async fn a_macs_node_takes_the_portals_word_from_the_program_it_declares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, root) = skiff_on_a_mac(&dir, &[(PORTAL, "portal")]);
    kernel_tells(&root, PORTAL, &told(&dir, PORTALS, "portal-in-the-store"));
    let portal = asked_on_a_mac(&skiff, PORTAL);
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted the portal's word taken on a Mac"
    );
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run for the cell the person's keys went to",
    )
    .await;
}

// A store keeps files alike as one file, under a second name in its
// folder of links, and a Mac's kernel names a file by whichever name
// it last found it by. A portal the kernel names by the store's link
// to the declared program runs that program, and its word is taken.
#[tokio::test]
async fn a_macs_node_takes_the_word_of_the_portal_named_by_its_stores_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, root) = skiff_on_a_mac(&dir, &[(PORTAL, "portal")]);
    portal_named_again(&dir, ".links/0f3a");
    kernel_tells(&root, PORTAL, &told(&dir, PORTALS, ".links/0f3a"));
    assert_eq!(
        said(&asked_on_a_mac(&skiff, PORTAL), &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted the declared program proved by the store's other name of it"
    );
}

// Whoever may write a folder can lay there a second name of any file
// it may read, the declared program too, so a second name is taken
// only in the store's folder of links: one laid elsewhere is another
// program, though it is the same file. And a name in that folder
// proves nothing by lying there: a file alike that is a file of its
// own is another program too.
#[tokio::test]
async fn a_second_name_that_is_not_the_stores_link_to_the_portal_is_refused_keyed_on_a_mac() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, root) = skiff_on_a_mac(&dir, &[(PORTAL, "portal")]);
    portal_named_again(&dir, "elsewhere/portal");
    fs::create_dir_all(dir.join(".links")).expect("the store's folder of links is made");
    fs::write(dir.join(".links/0f3a"), "").expect("a file alike is laid as a file of its own");
    let why = words::naming(words::KEYED_ANOTHER, PORTAL, "skiff");
    for (program, of) in [
        ("elsewhere/portal", "a second name laid elsewhere"),
        (".links/0f3a", "another file among the store's links"),
    ] {
        kernel_tells(&root, PORTAL, &told(&dir, PORTALS, program));
        let answer = said(&asked_on_a_mac(&skiff, PORTAL), &keyed(ASKER, WORKER)).await;
        refused_keeping_nothing(&skiff, &answer, &why, of).await;
    }
}

// Any process of the person's account can say the word on a Mac
// too. A shell in the terminal, a process whose program the kernel
// doesn't tell and one it tells nothing of, as one that has ended,
// are each refused by their number; and so is the declared program
// in a process that took the portal's number since it connected, or
// that had gone as the connection was taken up. None lays a time.
#[tokio::test]
async fn a_process_that_is_not_the_portal_is_refused_keyed_on_a_mac() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let below = [(PORTAL, "portal"), (63, "sh"), (64, "unread"), (65, "gone")];
    let (skiff, root) = skiff_on_a_mac(&dir, &below);
    kernel_tells(&root, PORTAL, &told(&dir, PORTALS, "portal-in-the-store"));
    kernel_tells(&root, 63, &told(&dir, 6300, "a-shell"));
    kernel_tells(&root, 64, "unique 6400\nversion 64\nfirst 60\n");
    let word = keyed(ASKER, WORKER);
    for (pid, of) in [
        (63, "a shell in the terminal"),
        (64, "a process whose program the kernel doesn't tell"),
        (65, "a process the kernel tells nothing of"),
    ] {
        let answer = said(&asked_on_a_mac(&skiff, pid), &word).await;
        let why = words::naming(words::KEYED_ANOTHER, pid, "skiff");
        refused_keeping_nothing(&skiff, &answer, &why, of).await;
    }
    for (began, of) in [
        (Some(PORTALS - 1), "a number taken since"),
        (None, "a process that had gone as it connected"),
    ] {
        let answer = said(&asked_by(&skiff, PORTAL, began), &word).await;
        refused_keeping_nothing(&skiff, &answer, words::TAKEN, of).await;
    }
}

// A Mac's kernel is read by a call no header of its own promises,
// so an update can leave it telling nothing of any process, the
// node's own among them. Its node then proves no program of an
// asker and takes the word from nobody, the installed portal too,
// saying that its kernel names none.
#[tokio::test]
async fn a_mac_whose_kernel_tells_nothing_of_a_process_takes_keyed_from_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, _) = skiff_on_a_mac(&dir, &[(PORTAL, "portal")]);
    let answer = said(&asked_on_a_mac(&skiff, PORTAL), &keyed(ASKER, WORKER)).await;
    let why = words::naming(words::KEYED_NO_PROGRAMS, 0, "skiff");
    refused_keeping_nothing(&skiff, &answer, &why, "a Mac whose kernel tells nothing").await;
}
