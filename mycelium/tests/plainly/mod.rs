//! A worker its provider's program reaches, asked as a plain command:
//! `mycelium attach --on MACHINE ID --through-here`, which that program
//! runs as the worker's own login, under no pinned key. What kestrel's
//! node says of such a worker, what the worker becomes for the ask, and
//! what it says where it lacks what the join needs.

use super::*;

// A room its provider's program reaches is asked as a plain command,
// which that program runs as the room's own login: under no pinned
// key, so `attach --on` dialled tern by its bare name, with a wait of
// its own and none of what the room's node says, and a session was
// opened through no such room (KP0L6A 5ad54de2).
#[test]
fn a_machine_asked_as_a_plain_command_becomes_the_words_its_node_says_join_over_its_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, asked) = stood(dir.path(), SKIFF);

    let (code, said) = asked_plainly(dir.path(), &socket, "5e55aaaa");

    assert_eq!(code, Some(7), "it became them: {said}");
    assert_eq!(
        ssh_runs(dir.path()),
        [
            "-o EscapeChar=none -o BatchMode=yes -o ConnectTimeout=5 -T -- worker@192.0.2.9 \
             mycelium --realm work attach 5e55aaaa"
        ],
        "its node's own words past the wrap that joins again, as a pinned key's ask is \
         served, and never tern dialled by its bare name"
    );
    let asked = asked.lock().expect("what it was asked");
    assert!(
        !asked.is_empty() && asked.iter().all(|line| line != KEEPS),
        "no record of a maker is looked for, since no key asked: whoever runs a command \
         here is this login already: {asked:?}"
    );
    assert_eq!(refused(dir.path()), [], "and nothing is kept as refused");
}

#[test]
fn a_machine_asked_as_a_plain_command_says_what_it_lacks_and_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (socket, _) = stood(dir.path(), SKIFF);

    let (code, said) = asked_plainly(dir.path(), &socket, "5e550000");
    assert_eq!(code, Some(1), "nothing is opened: {said}");
    assert_eq!(
        said, "mycelium: this machine's node reads no session held as 5e550000 on tern\n",
        "a hold its node reads none of"
    );

    let (code, said) = asked_plainly(dir.path(), &socket, "5e55bbbb");
    assert_eq!(code, Some(1), "nothing is opened: {said}");
    assert_eq!(
        said,
        "mycelium: `mycelium --realm work ssh --acts`, which this machine's node says joins \
         it, is no join over a link as this build reads one, so it isn't run\n",
        "words of this program's that are no wrap round a join"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");

    let (ran, said) = attach(dir.path(), &socket, &["--through-here", "5e55aaaa"]);
    assert_eq!(
        ran.status.code(),
        Some(64),
        "with no machine named it is asked wrongly: {said}"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and nothing is run");
}

#[test]
fn a_cell_is_asked_of_a_machine_a_program_reaches_as_a_plain_command_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let by_a_program = Node {
        sessions: ON_KESTREL_BY_A_PROGRAM,
        ..KESTREL
    };
    let (socket, _) = stood(dir.path(), by_a_program);
    let runs = dir.path().join("link-runs");
    let link = format!("printf '%s\\n' \"$*\" >> '{}'\nexit 7\n", runs.display());
    program(dir.path(), "skiff-link", &link);

    let (ran, said) = attach(dir.path(), &socket, &["--through", "skiff", "FAR001"]);

    assert_eq!(
        ran.status.code(),
        Some(7),
        "it ends as the join through skiff does: {said}"
    );
    assert!(
        said.contains(
            "mycelium: joining FAR001 (Far Harbour) on tern, held as 5e55aaaa, through skiff\n"
        ),
        "the session picked, and the room, are said first: {said}"
    );
    assert_eq!(
        fs::read_to_string(&runs).unwrap_or_default(),
        "run sandbox-1 -- mycelium --realm work attach --on tern 5e55aaaa --through-here\n",
        "skiff is reached once by the program its node reaches it by, and asked for tern's \
         hold by the words its own node says"
    );
    assert_eq!(ssh_runs(dir.path()), [""; 0], "and no SSH is run from here");
}
