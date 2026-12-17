//! What the node's look keeps of a session between looks, each a
//! case of `super`. A look proves which process owns each session
//! by the files that process holds open, and walks the processes
//! below it for the agent fence's bubblewrap; a node at rest made
//! one three times in two seconds of every session standing on its
//! machine, sixteen of them, most of which said nothing between two
//! looks. A session that rests and says nothing new is answered as
//! it was last looked at, and a process proved to hold a session's
//! log is not asked what it holds again.

use super::*;

/// The pi that owns the session these cases look at, by its id and
/// when it started.
pub(super) const PI: (i32, u64) = (58, 500);

/// A node looking at `dir`, where the pi [`PI`] owns the session
/// `aaaaaa` and began in no fence, with its table of open units.
pub(super) fn looking(dir: &Path) -> (Shared<Memory>, Open) {
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    runs_pi(dir, PI, "aaaaaa", "HOME=/home/jsama\0");
    (shared, open)
}

/// Has the session `aaaaaa` say it is in `state` and senses `said`,
/// as its pi writes its presence.
pub(super) fn says(shared: &Shared<Memory>, state: Option<&str>, said: &[&str]) {
    let mut body = presence("AAAAAA", Some(PI), said);
    if let Some(state) = state {
        body["state"] = json!(state);
        body["busy"] = json!(state == "busy");
    }
    shared.store.start_here("aaaaaa", body, true);
}

/// Writes under `dir` that the agent fence's bubblewrap runs below
/// the pi [`PI`], as it does while a fenced command of its session
/// runs.
pub(super) fn fences_a_command(dir: &Path) {
    let below = dir.join("proc").join("71");
    fs::create_dir_all(&below).expect("its folder is made");
    let status = format!("Name:\tbwrap\nPPid:\t{}\n", PI.0);
    fs::write(below.join("status"), status).expect("it is written");
}

/// The strictest fence the node has seen the session `aaaaaa` in.
pub(super) fn seen_in(shared: &Shared<Memory>) -> Kind {
    shared.fences.strictest("aaaaaa").expect("what was seen")
}

// A session at rest runs no command, and one that says nothing new
// has had nothing asked of it: the look before stands, and nothing
// below its process is read again. The first look after any word of
// its presence moved looks below it anew.
#[tokio::test]
async fn a_session_at_rest_that_says_nothing_new_is_not_looked_below_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    says(&shared, Some("listening"), &[&tern]);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(
        seen_in(&shared),
        Kind::None,
        "it rests and said nothing new, so it is answered as it was looked at"
    );

    let (twelve, seven) = (tern.as_str(), format!("{TERN}/7"));
    says(&shared, Some("listening"), &[twelve, &seven]);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        seen_in(&shared),
        Kind::Fence,
        "the first look after its presence moved looks below it again"
    );
}

/// Looks twice at the session `aaaaaa` while its presence says it
/// is in `state`, a fenced command showing below its pi between the
/// two, and tells the strictest fence the node then saw it in: none
/// where the second look answered it as it was looked at.
async fn seen_at_the_look_after(state: &str) -> Kind {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    says(&shared, Some(state), &[&tern]);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    seen_in(&shared)
}

// A pi between runs says it is listening: that is the word of a
// session at rest on every machine, and the one the look keeps most
// of its sessions by.
#[tokio::test]
async fn a_session_that_says_it_listens_rests() {
    assert_eq!(
        seen_at_the_look_after("listening").await,
        Kind::None,
        "it listens and said nothing new, so it is answered as it was looked at"
    );
}

// A pi between runs with something standing for its person says it
// is waiting: it runs nothing while it waits.
#[tokio::test]
async fn a_session_that_says_it_waits_rests() {
    assert_eq!(
        seen_at_the_look_after("waiting").await,
        Kind::None,
        "it waits and said nothing new, so it is answered as it was looked at"
    );
}

// A pi its person paused says so, and one paused in no run runs
// nothing until the pause is lifted, which its presence then says.
#[tokio::test]
async fn a_session_that_says_it_is_paused_rests() {
    assert_eq!(
        seen_at_the_look_after("paused").await,
        Kind::None,
        "it is paused and said nothing new, so it is answered as it was looked at"
    );
}

// A session answered as it was looked at is in the look's answer
// still: left out of it, its cell would be refused what the
// unfenced may sense as one showing no fence.
#[tokio::test]
async fn a_session_answered_as_it_was_looked_at_senses_as_it_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let skiff = format!("{SKIFF}/3");
    says(&shared, Some("listening"), &[&skiff]);
    shared.gather_senses_once(&open).await;
    let held = [format!("wanted:{skiff}")];
    assert_eq!(
        covered(&shared.sensing),
        held,
        "shown unfenced, it senses it"
    );

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        held,
        "answered as it was looked at, it senses what the unfenced may"
    );
}

// Pi holds its session's log open for as long as it owns it, so a
// process once proved to hold it is not asked again what it holds:
// forty names read of each process at each look, to find the one
// the look before found.
#[tokio::test]
async fn a_process_proved_to_hold_a_sessions_log_is_not_asked_what_it_holds_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let skiff = format!("{SKIFF}/3");
    says(&shared, Some("busy"), &[&skiff]);
    shared.gather_senses_once(&open).await;
    let held = [format!("wanted:{skiff}")];
    assert_eq!(
        covered(&shared.sensing),
        held,
        "proved and unfenced, it senses it"
    );

    let process = dir.path().join("proc").join(PI.0.to_string());
    fs::remove_file(process.join("fd").join("3")).expect("the name of its log is taken away");
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        held,
        "the process stands as it was proved, so what it holds is not read again"
    );
}
