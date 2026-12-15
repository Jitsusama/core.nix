//! Why a pi host's word for its spawner isn't taken, each reason
//! whole: a host reads the refusal and the node's log says it once,
//! so each is held to its last word here, where the cases beside
//! hold a few words of each.

use super::*;

/// What this node refuses host 78's word for its spawner 82 with,
/// the host named as `host` names it, speaking for `session` on
/// `processes`, where s-one alone is a session that host proves.
fn refused(host: (Option<i32>, Option<u64>), session: &str, processes: &Processes) -> String {
    let claims = [claim("s-one", 78, Some(1), Some("work"))];
    let owners = [("s-one".to_owned(), 78)];
    Spawners::default()
        .register(host, (82, 82), session, processes, &owners, &claims)
        .expect_err("a refusal, where the host's word can't be taken")
}

// Each reason ends by what is not told or taken, so a host that reads
// one alone knows what its node did with its word.
#[test]
fn a_host_is_told_whole_why_its_word_for_a_spawner_is_not_taken() {
    let procs = a_host_and_its_spawners();
    let kernel = folder(procs.path());
    let named = (Some(78), Some(1));
    for (host, session, processes, wanted) in [
        (
            named,
            "s-one",
            kernel.clone().unattended(),
            "this machine runs unattended, where every run is told its agent, so no spawner \
             is told",
        ),
        (
            named,
            "s-one",
            Processes::Listed("/".into()),
            "this machine can't say when a process started, so no spawner is told",
        ),
        (
            (None, None),
            "s-one",
            kernel.clone(),
            "nothing names the process that says it, so no spawner is told",
        ),
        (
            (Some(78), None),
            "s-one",
            kernel.clone(),
            "process 78's start couldn't be read, so its spawner isn't told",
        ),
        (
            named,
            "s-three",
            kernel.clone(),
            "process 78 is no pi host proving the session, so it can't say its spawner",
        ),
    ] {
        assert_eq!(
            refused(host, session, &processes),
            wanted,
            "the reason whole, of {host:?} speaking for {session}"
        );
    }
}

// A host another process could speak through is refused in the words
// of what lets it, and each ends the same way.
#[test]
fn a_host_another_could_speak_through_is_told_whole_what_lets_it() {
    let procs = a_host_and_its_spawners();
    let kernel = folder(procs.path());
    let named = (Some(78), Some(1));
    runs_node(procs.path(), 78, &["--max-old-space-size=8192"], None);
    assert_eq!(
        refused(named, "s-one", &kernel),
        "process 78 runs node without --disable-sigusr1 as its first option, so any process \
         of its user may open its inspector, so its word can't be told from a command's",
        "the reason whole, of a host whose inspector a signal opens"
    );
    runs_node(procs.path(), 78, &HOST_NODE, None);
    traced_by_forebears(procs.path(), "0");
    assert_eq!(
        refused(named, "s-one", &kernel),
        "any process here may trace another of its user, so a host's word can't be told \
         from a command's",
        "the reason whole, where any process may trace another"
    );
    fs::remove_file(procs.path().join(PTRACE_SCOPE)).expect("the kernel's word on it goes");
    assert_eq!(
        refused(named, "s-one", &kernel),
        "this machine doesn't say who may trace a process, so a host's word can't be told \
         from a command's",
        "the reason whole, where the kernel says nothing of who may trace"
    );
}
