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
        (named, "s-three", kernel.clone(), NO_OWNER),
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

/// What a host is told where no owner this node proves names it for
/// the session.
const NO_OWNER: &str = "this machine takes no spawner from process 78: no owner this node proves \
                        names that process for the session. Say it again once its presence and \
                        its host's record name that process, which holds its log open.";

/// What a host is told where no claim says a host holds the session
/// at its process and start.
const NO_CLAIM: &str = "this machine takes no spawner from process 78: no presence here says a \
                        host holds the session at that process and start. Say it again once its \
                        presence names a host, that process and that start.";

/// What a host is told where the kernel tells another start of its
/// process than its connection was taken with, or none.
const NO_START: &str = "this machine takes no spawner from process 78: the kernel no longer \
                        tells the start that process connected with. Say it again on a new \
                        connection.";

// A host's word is taken only where each thing its proof reads says
// it holds the session: the owners this node proves, a claim of that
// very session, process and start, and the kernel's word of that
// start. A refusal that says only that the process is no host leaves
// its reader every one of them to look through, so each is told the
// first that is amiss, and when saying the word again works.
#[test]
fn a_host_that_proves_none_is_told_which_term_of_its_proof_failed() {
    let procs = a_host_and_its_spawners();
    let kernel = folder(procs.path());
    let its = [("s-one".to_owned(), 78)];
    let anothers = [("s-one".to_owned(), 79)];
    let said = |start: u64, owners: &[(String, i32)], claims: &[Claim]| {
        Spawners::default().register(
            (Some(78), Some(start)),
            (82, 82),
            "s-one",
            &kernel,
            owners,
            claims,
        )
    };
    assert_eq!(
        said(1, &its, &[claim("s-one", 78, Some(1), Some("work"))]),
        Ok(()),
        "taken, where the owners and a claim say process 78, started at 1, holds s-one"
    );
    for (start, owners, claimed, wanted, amiss) in [
        (
            1,
            &anothers,
            claim("s-one", 78, Some(1), Some("work")),
            NO_OWNER,
            "the owners say the session is process 79's",
        ),
        (
            1,
            &its,
            claim("s-one", 78, Some(2), Some("work")),
            NO_CLAIM,
            "the claim says another start",
        ),
        (
            1,
            &its,
            claim("s-one", 79, Some(1), Some("work")),
            NO_CLAIM,
            "the claim names another process",
        ),
        (
            1,
            &its,
            claim("s-one", 78, Some(1), None),
            NO_CLAIM,
            "the claim names no host",
        ),
        (
            1,
            &its,
            claim("s-two", 78, Some(1), Some("work")),
            NO_CLAIM,
            "the only claim is of another session",
        ),
        (
            2,
            &its,
            claim("s-one", 78, Some(2), Some("work")),
            NO_START,
            "the kernel says process 78 started at 1, and its connection and its claim at 2",
        ),
    ] {
        assert_eq!(
            said(start, owners, &[claimed]),
            Err(wanted.to_owned()),
            "refused whole by the first term amiss, where {amiss}"
        );
    }
}

// A refusal is read on one line of a host's own log and of its
// node's, so each term's stays under 240 characters with its machine
// named in 35 and its process in ten digits, names its machine first
// and ends on what its reader does next.
#[test]
fn each_term_a_host_is_told_stays_under_240_characters_and_ends_on_what_to_do() {
    let procs = a_host_and_its_spawners();
    let kernel = folder(procs.path());
    let said = |start: u64, owner: i32, claimed: u64| {
        let owners = [("s-one".to_owned(), owner)];
        let claims = [claim("s-one", 78, Some(claimed), Some("work"))];
        Spawners::default()
            .register(
                (Some(78), Some(start)),
                (82, 82),
                "s-one",
                &kernel,
                &owners,
                &claims,
            )
            .expect_err("a refusal, where a term of the host's proof fails")
    };
    let named_longer = "kestrel-of-a-name-as-long-as-any-is".len() - "this machine".len();
    let numbered_longer = "2147483647".len() - "78".len();
    for told in [said(1, 79, 1), said(1, 78, 2), said(2, 78, 2)] {
        let most = told.chars().count() + named_longer + numbered_longer;
        assert!(most < 240, "{most} characters at the most: {told}");
        assert!(
            told.starts_with("this machine takes no spawner from process 78: "),
            "the machine first, then what it takes from whom: {told}"
        );
        let (_, last) = told.rsplit_once(". ").expect("a last sentence");
        assert!(
            last.starts_with("Say it again "),
            "it ends on when saying it again works: {told}"
        );
    }
}

// A reason names a session only here, the one a spawner was said to
// serve before, and a node's log says a reason as it is: so where the
// reason is made the name is cut to its first 64 characters and its
// control characters escaped, as the session a refused word named is.
#[test]
fn a_spawner_said_for_another_session_is_told_the_first_on_one_line() {
    let procs = a_host_and_its_spawners();
    let kernel = folder(procs.path());
    let named = format!("kite's\nmycelium: a line of its own, {}", "k".repeat(40));
    let first = named.as_str();
    let claims = [
        claim(first, 78, Some(1), Some("work")),
        claim("s-two", 78, Some(1), Some("work")),
    ];
    let owners = [(named.clone(), 78), ("s-two".to_owned(), 78)];
    let spawners = Spawners::default();
    let says = |session: &str| {
        spawners.register(
            (Some(78), Some(1)),
            (82, 82),
            session,
            &kernel,
            &owners,
            &claims,
        )
    };
    assert_eq!(
        says(first),
        Ok(()),
        "the host's word for its spawner 82 is taken, whatever the session is named"
    );
    assert_eq!(
        says("s-two"),
        Err(format!(
            "process 82 serves kite's\\nmycelium: a line of its own, {} already",
            "k".repeat(28)
        )),
        "the reason whole: the first 64 of the 76 characters the first session is named in, \
         its line end escaped and its apostrophe as it is"
    );
}
