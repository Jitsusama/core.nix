//! The cases of `ask`: what mycelium's reply to a start is read as, what
//! the gate's folder keeps, what an ask names, and that origin's main is
//! found with nothing the tree's config names run.

use super::*;

fn refusal(why: &str) -> Result<(), Said> {
    Err(Said::Refused(why.to_owned()))
}

#[test]
fn a_start_the_node_refused_is_a_refusal_though_mycelium_ended_0() {
    let said = "{\"Err\":\"this asks as a fenced agent, so it starts nothing\"}\n";
    assert_eq!(
        judged(true, said, ""),
        refusal("this asks as a fenced agent, so it starts nothing"),
        "a reply of Err must read as the node's refusal, whatever the exit"
    );
}

// mycelium's link says these when the machine gave no answer, which
// asking again may get, so each ends as unavailable, never refused.
#[test]
fn a_start_unanswered_or_whose_link_dropped_failed_rather_than_was_refused() {
    for why in [
        "the-lender didn't answer within 90s",
        "the link to the-lender has just dropped",
        "the link to the-lender dropped before it answered",
        "the link dropped before it answered",
        "its node took the ask and didn't answer within 30 seconds",
    ] {
        let said = format!("{{\"Err\":\"{why}\"}}\n");
        let judged = judged(true, &said, "");
        assert_eq!(
            judged,
            Err(Said::Failed(why.to_owned())),
            "an unanswered start was read as a refusal: {why}"
        );
        let ended = failed_by(judged.unwrap_err(), "it", "Try.");
        assert_eq!(ended.exit, Exit::Unavailable, "{why}");
    }
}

// A node's own no, even one about a machine, stays a refusal.
#[test]
fn a_plain_no_is_still_a_refusal() {
    for why in [
        "no room",
        "tern has no folder src/rows, which the start names",
        "this asks as a fenced agent, so it starts nothing",
    ] {
        let said = format!("{{\"Err\":\"{why}\"}}\n");
        assert_eq!(judged(true, &said, ""), refusal(why), "{why}");
    }
}

#[test]
fn a_start_the_node_took_is_no_failure() {
    let said = "{\"Ok\":{\"Started\":{\"machine\":\"far\"}}}\nshared\n";
    assert_eq!(
        judged(true, said, ""),
        Ok(()),
        "a reply of Ok refuses nothing"
    );
}

#[test]
fn the_first_reply_decides() {
    let said = "{\"Ok\":null}\n{\"Err\":\"later\"}\n";
    assert_eq!(
        judged(true, said, ""),
        Ok(()),
        "an Err after an Ok mustn't undo it"
    );
    let said = "{\"Err\":\"first\"}\n{\"Ok\":null}\n";
    assert_eq!(
        judged(true, said, ""),
        refusal("first"),
        "an Ok after an Err mustn't undo it"
    );
}

#[test]
fn a_reply_printed_across_lines_is_read_whole() {
    let said = "{\n  \"Err\": \"no room\"\n}\n";
    assert_eq!(
        judged(true, said, ""),
        refusal("no room"),
        "a reply spread over lines refuses"
    );
}

#[test]
fn a_refusal_that_isnt_words_or_says_nothing_still_says_something() {
    let said = "{\"Err\":{\"Fenced\":3}}\n";
    assert_eq!(
        judged(true, said, ""),
        refusal("{\"Fenced\":3}"),
        "a refusal that isn't a string is told as its JSON"
    );
    assert_eq!(
        judged(true, "{\"Err\":\" \"}\n", ""),
        refusal("the node refused, saying nothing why"),
        "an empty refusal still says it was one"
    );
}

#[test]
fn mycelium_ending_badly_without_a_reply_failed_and_says_why() {
    assert_eq!(
        judged(false, "shared\n", " can't reach the node\n"),
        Err(Said::Failed("can't reach the node".to_owned())),
        "a failed run with no reply is a failure, told by its errors"
    );
    assert_eq!(
        judged(false, "", ""),
        Err(Said::Failed(
            "mycelium failed, saying nothing why".to_owned()
        )),
        "a failed run that says nothing still says it failed"
    );
    assert_eq!(
        judged(true, "shared\n", ""),
        Ok(()),
        "plain words at exit 0 are no failure"
    );
}

#[test]
fn a_refusal_ends_as_refused_and_a_failure_as_unavailable() {
    let refused = failed_by(Said::Refused("no".to_owned()), "it", "Try.");
    let failure = failed_by(Said::Failed("down".to_owned()), "it", "Try.");
    assert_eq!(
        refused.exit,
        Exit::Refused,
        "a node's no must end as a refusal"
    );
    assert_eq!(
        failure.exit,
        Exit::Unavailable,
        "a run that failed must end as unavailable"
    );
}

// A share that couldn't wait returns before the folder crosses, so a
// start refused for want of it is asked again while it may yet come;
// any other no, or one past the wait, ends the ask. The machine names
// the folder as mycelium sent it: relative to home where it's under
// home, and whole where it isn't.
#[test]
fn a_start_refused_for_want_of_its_folder_is_asked_again_a_while() {
    let home = Some(Path::new("/h"));
    let under = Path::new("/h/gates/abc");
    let outside = Path::new("/srv/gates/abc");
    let lacking = "kestrel has no folder gates/abc, which the start names";
    let relayed = format!("the relay refused: {lacking}");
    let whole = "kestrel has no folder /srv/gates/abc, which the start names";
    for (gate, why) in [
        (under, lacking),
        (under, relayed.as_str()),
        (outside, whole),
    ] {
        let said = refusal(why);
        assert!(
            starts_again(&said, gate, home, Duration::ZERO),
            "a start lacking its folder should be asked again: {why}"
        );
        assert!(
            !starts_again(&said, gate, home, CARRYING),
            "a start lacking its folder past the wait should end the ask: {why}"
        );
    }
    for said in [
        refusal("kestrel has no folder gates/other, which the start names"),
        refusal("kestrel has no folder /h/gates/abc, which the start names"),
        refusal("no room"),
        Err(Said::Failed("kestrel didn't answer within 90s".to_owned())),
        Ok(()),
    ] {
        assert!(
            !starts_again(&said, under, home, Duration::ZERO),
            "only a want of this gate's folder, as sent, starts it again: {said:?}"
        );
    }
}

// An ask asked again keeps the folder an earlier start's answer may
// still be working in, and drops only the result an earlier ask left.
#[test]
fn an_ask_asked_again_keeps_the_gates_folder() {
    let scratch = std::env::temp_dir().join(format!("ask-left-{}", std::process::id()));
    let gate = scratch.join("gate");
    fs::create_dir_all(gate.join("answering")).expect("a folder an answer works in");
    fs::write(gate.join(RESULT), "old").expect("an earlier result");
    let request = Request {
        repo: Repo::of_remote("https://github.com/o/r.git").expect("a GitHub repo"),
        commit: "abc123".to_owned(),
        quest: "QEST-20261115-ABC123".to_owned(),
        session: None,
    };
    let _ = left(&request, &gate, |_| Err("no bundle".to_owned()));
    assert!(
        gate.join("answering").is_dir(),
        "what an earlier answer works in must survive the ask asked again"
    );
    assert!(
        !gate.join(RESULT).exists(),
        "an earlier ask's result must not be read as this one's"
    );
    fs::remove_dir_all(&scratch).expect("the scratch folder removed");
}

fn words(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_owned).collect()
}

#[test]
fn an_ask_ends_with_the_gates_own_codes() {
    assert_eq!(REFUSES.code(), REFUSED);
    assert_eq!(NOT_YET.code(), NOT_NOW);
}

// The start names the gate's folder, so the answering machine starts
// it there rather than in its home, which the node's fence refuses.
#[test]
fn the_answer_starts_in_the_gates_folder() {
    let gate = Path::new(
        "/home/t/.cache/pi/agentic-harness.pi/quest-workspace/QEST-20261115-ABC123\
         /handover/gates/abc123",
    );
    assert_eq!(
        answering("QEST-20261115-ABC123", "kestrel", "abc123", gate),
        [
            "start",
            "--need",
            "machine=kestrel",
            "--folder",
            "/home/t/.cache/pi/agentic-harness.pi/quest-workspace/QEST-20261115-ABC123\
             /handover/gates/abc123",
            "--",
            "nix-offload",
            "answer",
            "QEST-20261115-ABC123",
            "abc123",
        ],
        "the start should name the gate's folder before the command"
    );
}

#[test]
fn an_ask_names_its_quest_and_may_name_the_rest() {
    assert_eq!(
        asked(&words(
            "--quest QEST-20261115-ABC123 --session SK1FF0 --on kestrel --longest 60"
        )),
        Ok(Asked {
            quest: "QEST-20261115-ABC123".to_owned(),
            session: Some("SK1FF0".to_owned()),
            on: Some("kestrel".to_owned()),
            longest: Duration::from_secs(60),
        }),
        "every option should be read"
    );
    assert!(
        asked(&words("--session SK1FF0")).is_err(),
        "an ask without a quest should be refused"
    );
    assert!(
        asked(&words("--quest ../x")).is_err(),
        "a quest that isn't an id should be refused"
    );
    assert!(
        asked(&words("--quest QEST-20261115-ABC123 --session $(x)")).is_err(),
        "a session that isn't an address should be refused"
    );
}

// `ask` fetched origin's main in the tree's own repository, where a
// fetch reaches the remote by what the tree's config names: an address
// rewritten to a program's ran that program as the person, outside the
// fence of the session that wrote it.
#[test]
fn origins_main_is_fetched_and_bundled_with_nothing_of_the_trees_repository_run() {
    use crate::testing::{fired_in_its_own, git_does, git_in, planted, ran};
    let folder = tempfile::tempdir().expect("a folder");
    let here = folder.path();
    let wrote = |tree: &Path, file: &str| {
        fs::write(tree.join(file), file).expect("a file written");
        git_in(tree, &["add", file]);
        git_in(tree, &["commit", "-q", "-m", file]);
        git_in(tree, &["rev-parse", "HEAD"])
    };
    git_in(here, &["init", "-q", "--bare", "-b", "main", "origin.git"]);
    let (seed, top) = (here.join("seed"), here.join("tree"));
    git_in(here, &["clone", "-q", "origin.git", "seed"]);
    wrote(&seed, "first");
    git_in(&seed, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git_in(here, &["clone", "-q", "origin.git", "tree"]);
    let head = wrote(&top, "mine");
    let theirs = wrote(&seed, "second");
    git_in(&seed, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    let had = git_in(&top, &["rev-parse", "refs/remotes/origin/main"]);
    let url = git_in(&top, &["remote", "get-url", "origin"]);
    let rewritten = format!("url.ext::{} .insteadOf", planted(here, "transport"));
    git_in(&top, &["config", &rewritten, &url]);
    git_in(&top, &["config", "protocol.ext.allow", "always"]);

    let (history, base) =
        since_main(&top, &url, &here.join("scratch")).expect("origin's main wasn't found");
    assert_eq!(base, theirs, "origin's main wasn't fetched");
    assert_eq!(
        history.past(&base, &head),
        Ok(1),
        "the tree's one commit past origin's main wasn't counted"
    );
    let bundle = here.join("bundle");
    history
        .bundled(&base, &head, &bundle)
        .expect("the commit past origin's main wasn't bundled");
    assert_eq!(
        git_in(&top, &["bundle", "list-heads", &bundle.to_string_lossy()]),
        format!("{head} HEAD"),
        "the bundle's one head isn't the tree's commit, named HEAD"
    );
    let ran = ran(here);
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    assert_eq!(
        git_in(&top, &["rev-parse", "refs/remotes/origin/main"]),
        had,
        "the fetch moved the tree's own record of origin's main"
    );
    assert!(
        !git_does(&top, &["fetch", "--quiet", "origin", "main"]),
        "git in the tree's own repository fetched past the program planted"
    );
    fired_in_its_own(here, &["transport"]);
}

// Where origin's main can't be fetched, the one the tree has is read,
// and a tree whose config names a promisor remote has git fetch an
// object it lacks from it, by the program that config names for the far
// side: a reference a session wrote to a commit the tree lacks ran it.
#[test]
fn a_tree_that_lacks_its_origins_main_starts_no_promisor_remote_for_it() {
    use crate::testing::{fired_in_its_own, git_does, git_in, promisor, ran};
    let folder = tempfile::tempdir().expect("a folder");
    let here = folder.path();
    let top = here.join("tree");
    git_in(here, &["init", "-q", "-b", "main", "tree"]);
    git_in(&top, &["commit", "-q", "--allow-empty", "-m", "mine"]);
    let url = promisor(here, &top);
    let theirs = top.join(".git/refs/remotes/origin");
    fs::create_dir_all(&theirs).expect("a folder for origin's references");
    fs::write(theirs.join("main"), format!("{}\n", "1".repeat(40))).expect("a reference");

    let why = since_main(&top, &url, &here.join("scratch")).err();
    assert_eq!(
        why.as_deref(),
        Some("it wasn't fetched, and the tree has none"),
        "an origin's main the tree lacks was found"
    );
    let ran = ran(here);
    assert!(ran.is_empty(), "the repository's {ran:?} ran");
    let has = ["rev-parse", "--verify", "refs/remotes/origin/main^{commit}"];
    assert!(
        !git_does(&top, &has),
        "git in the tree's own repository found a commit it lacks"
    );
    fired_in_its_own(here, &["promisor"]);
}
