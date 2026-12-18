//! An act whose machine says how lately the person must have written
//! to whoever asks it (`typed_within_s`): run for a session this
//! node itself saw the person write to within those seconds, and
//! refused every other, before anything runs.
//!
//! An act that opens a page before the person, or posts in their
//! name, runs for any session its node answers. What holds it to the
//! session they are speaking with is the node's own memory of their
//! line: one its own socket took from the launcher or the portal, as it proved,
//! and as their login typed it, or one a session's own pi said typed where the
//! node read that session's commands as fenced from its pi. Nothing
//! another machine's node says of a line counts, and a node that
//! started again holds none.

use super::super::persons_marks::{said, sum_of};
use super::super::runs_beside::{heard, refused};
use super::super::runs_dialled::WORKER;
use super::super::sprout_said::surface::the_portals::{a_shell_asks, portal_asks};
use super::super::sprout_said::surface::{grouped, skiff_proving};
use super::super::steer_asked::answered_telling;
use super::dialled::{ACT, ASKER, act_from};
use super::takes_word::asks_as_a_session_in;
use super::*;

// Kept apart for this file's length: what a run's record keeps of
// the line that let it, and an act held to the person's line where
// its node is told the file that says they went away.
mod kept_at;
mod went_away;

/// The agent fence, as a machine that isn't the asker's maker says
/// its session asks.
const FENCE: By = By::Agent(crate::declared::Kind::Fence);

/// A strictly fenced agent.
const STRICT: By = By::Agent(crate::declared::Kind::Strict);

/// How a refusal for no line of the person's ends: what its asker
/// does now first, and the person last.
const ENDS: &str =
    "Tell their steward what it would do, or ask once they write to 4UHC5Q from there";

/// Skiff under `dir`, a machine a person works on that proves its
/// surfaces and dialled [`WORKER`], where the session at [`ASKER`]
/// stands, a link to it taking each steer; its record of runs and
/// its steers' inboxes kept under `dir`.
pub(super) fn skiff_that_dialled(dir: &Path) -> Shared<Memory> {
    let mut skiff = skiff_proving(dir, By::Person);
    skiff.runs = Arc::new(runs_of(&dir.join("node.sock")));
    skiff.steers = dir.join("steer");
    skiff.store.mark_worker(WORKER, true);
    stands_on(&skiff, "s-asker", ASKER, WORKER);
    drop(skiff.asks.steering_as(WORKER));
    skiff
}

/// Has `skiff` hold the session `id` as listening at `address` on
/// `machine`.
pub(super) fn stands_on(skiff: &Shared<Memory>, id: &str, address: &str, machine: &str) {
    let presence = listening(id, &[address]);
    (skiff.store.put_presence(id, machine, &presence)).expect("its presence is kept");
    skiff.read_sessions();
}

/// Has skiff declare [`ACT`] as words that say skiff ran, for a
/// session the person wrote to at most `seconds` ago, beside what
/// it declares already.
pub(super) fn declares_within(skiff: &Shared<Memory>, seconds: u32) {
    let declares = fs::read(&skiff.declared).expect("skiff declares");
    let mut declares: Value = serde_json::from_slice(&declares).expect("it is JSON");
    declares["acts"] = json!({ACT: {"runs": [stored("printf"), "skiff ran"],
                                    "typed_within_s": seconds}});
    fs::write(&skiff.declared, declares.to_string()).expect("its acts are declared");
}

/// Skiff, its places beside `socket`, where HARBOR's session stands
/// in the agent fence, as its pi shows; then the same node as that
/// session's own pi asks it, and as a command the session runs
/// does.
async fn skiff_its_pi_and_a_command(
    socket: &Path,
) -> (Shared<Memory>, Shared<Memory>, Shared<Memory>) {
    let in_the_fence = json!({"fence": "fence"});
    let mut skiff = easing_skiff_with(socket, &["remote"], &in_the_fence, &harbour_quests()).await;
    pi_runs(socket, P7003, "PI_SANDBOX=fence\0");
    skiff.runs = Arc::new(runs_of(socket));
    fences_below(socket, P7100, P7003);
    let (mut pi, mut command) = (skiff.clone(), skiff.clone());
    (pi.client, pi.client_started) = (Some(P7003), Some(started_at(P7003)));
    (command.client, command.client_started) = (Some(P7100), None);
    (skiff, pi, command)
}

/// A line the person typed, as a surface of theirs says it.
fn typed_line() -> Value {
    json!({"text": "open it", "from": "joel", "typed": true})
}

/// Has the person write a typed line to `address` from skiff's
/// launcher, which its node proves, and holds the steer to having
/// been told on [`WORKER`].
async fn person_writes_to(skiff: &Shared<Memory>, address: &str) {
    assert_eq!(
        answered_telling(skiff, address, Some("launcher"), typed_line()).await,
        json!({"Ok": {"Steered": {"machine": WORKER}}}),
        "wanted the person's typed line told to {address} on {WORKER}"
    );
}

/// [`ACT`] asked of skiff by the session at `asker` on `machine`,
/// as that machine's node says it asks in the agent fence.
pub(super) fn act_asked_by(asker: &str, machine: &str) -> Run {
    let mut run = act_from(machine, "skiff");
    run.by = Some(FENCE);
    if let Some(act) = run.act.as_deref_mut() {
        act.asker = Some(asker.to_owned());
    }
    run
}

/// Holds `link` to running [`ACT`] for `asked`.
pub(super) async fn runs_for(link: &Shared<Memory>, asked: Run, of: &str) {
    let (on, said) = (link.run(asked).await).unwrap_or_else(|why| panic!("wanted {of}: {why}"));
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "skiff ran", Ran::Exited(0)),
        "wanted {of}"
    );
}

/// Holds `why` to the refusal of an asker skiff's node saw no line
/// of the person's to since it started, whole but for the second it
/// started at, which it says as a time of day.
pub(super) fn saw_none(why: &str, seconds: u32) {
    let opens = format!(
        "skiff runs {ACT} only within {seconds} s of the person's line to {ASKER}; its node, \
         started "
    );
    let rest = why.strip_prefix(opens.as_str());
    let rest = rest.unwrap_or_else(|| panic!("wanted it to open «{opens}»: {why}"));
    let (at, ends) = rest.split_once(", saw none. ").unwrap_or((rest, ""));
    let digits = at.bytes().filter(u8::is_ascii_digit).count();
    assert!(
        at.len() == 9 && at.ends_with('Z') && digits == 6,
        "wanted when its node started as a time of day: {why}"
    );
    assert_eq!(ends, ENDS, "wanted it to end on what its asker does: {why}");
    assert!(
        why.len() < 240,
        "wanted it under 240 characters: {}",
        why.len()
    );
}

// The person writes to a session on a worker from a surface on the
// machine they sit at, and that session asks an act of that machine
// which opens something before them. The machine's own node took
// the line at its own socket, saw their login say it from the
// surface it proves and handed it to the worker's link: so it holds,
// in its own memory and by its own clock, that the person wrote to
// that session, and runs the act for it. No word of the ask and no
// word of the worker's node says so.
#[tokio::test]
async fn an_act_held_to_the_persons_line_runs_for_a_session_its_node_saw_them_write_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    person_writes_to(&skiff, ASKER).await;
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run for the session the person wrote to",
    )
    .await;
    // The address is held in any case, as an inbox is named.
    runs_for(
        &skiff,
        act_asked_by(&ASKER.to_ascii_lowercase(), WORKER),
        "the act run for that session's address in small letters",
    )
    .await;
}

// A session the person never wrote to is refused, machine first, in
// words that say the seconds, the address and when the node started,
// since its memory is all it holds, and that end on what the session
// does now, never on a command for the person. The log keeps the
// refusal once and the record of runs nothing.
#[tokio::test]
async fn an_act_held_to_the_persons_line_is_refused_a_session_its_node_saw_no_line_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    let before = crate::lines::said().len();
    let why = refused(&skiff, act_from(WORKER, "skiff")).await;
    saw_none(&why, 1800);
    let kept: Vec<String> = (crate::lines::said()[before..].iter())
        .filter(|line| line.starts_with("a run is refused"))
        .cloned()
        .collect();
    assert_eq!(
        kept,
        [format!("a run is refused: {why}")],
        "the log keeps it once, as its asker heard it"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "and the record of runs keeps nothing of it"
    );
}

// What the node holds is the person's own typed line, proved: seen
// of their login, from the surface the machine declares, said as
// typed. Words a surface says without `typed`, a typed line no
// proved surface asked, a line an asker the node can't tell from an
// agent says, and another session's words are each no such line: a
// program of the person's account can say any of them.
#[tokio::test]
async fn a_line_its_node_did_not_prove_the_person_typed_lets_no_act_held_to_one_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    let on_the_worker = json!({"Ok": {"Steered": {"machine": WORKER}}});
    for (surface, words, of) in [
        (
            Some("launcher"),
            json!({"text": "open it", "from": "person"}),
            "the person's words not said as typed",
        ),
        (None, typed_line(), "a typed line that names no surface"),
        (
            Some("launcher"),
            json!({"text": "open it", "from": "KESTRL"}),
            "another session's words",
        ),
    ] {
        assert_eq!(
            answered_telling(&skiff, ASKER, surface, words).await,
            on_the_worker,
            "wanted {of} told all the same"
        );
        let why = refused(&skiff, act_from(WORKER, "skiff")).await;
        saw_none(&why, 1800);
    }
    // An asker the stand-in kernel tells nothing of isn't seen as the
    // person's login: its typed line is refused whole.
    let mut unseen = skiff.clone();
    (unseen.client, unseen.client_started) = (Some(crate::stand_in::pid(7654)), None);
    let answer = answered_telling(&unseen, ASKER, Some("launcher"), typed_line()).await;
    assert!(
        answer.get("Err").is_some(),
        "wanted a typed line refused an asker not seen as the person's login: {answer}"
    );
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
    // A window the person opened runs below their service manager,
    // as anything of their account can: the surface it names is
    // proved of no such asker, so its typed line is told and vouches
    // for nothing.
    grouped(
        &dir,
        "/user.slice/user-1000.slice/user@1000.service/session.slice/kitty.scope",
    );
    assert_eq!(
        answered_telling(&skiff, ASKER, Some("launcher"), typed_line()).await,
        on_the_worker,
        "wanted a typed line from a window told as one that named no surface"
    );
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
}

// The line vouches for the session it was written to, where it runs:
// a session of another address on that worker, and one that says the
// same address from another machine, are each refused, since an
// address alone would let a session on one machine ask as a session
// of the same address on another.
#[tokio::test]
async fn the_persons_line_to_one_session_lets_no_other_session_ask_an_act_held_to_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    stands_on(&skiff, "s-beside", "B3S1D3", WORKER);
    person_writes_to(&skiff, "B3S1D3").await;
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
    runs_for(
        &skiff,
        act_asked_by("B3S1D3", WORKER),
        "the act run for the session written to",
    )
    .await;
    person_writes_to(&skiff, ASKER).await;
    let elsewhere = refused(&skiff, act_asked_by(ASKER, "wren")).await;
    saw_none(&elsewhere, 1800);
}

// A page writes words in the person's name and proves no key they
// pressed. A line it says typed is told as any other, their login
// seen and the page proved to ask it, and is no line they typed:
// the act is refused as for a session they never wrote to.
#[tokio::test]
async fn a_typed_line_a_page_sends_lets_no_act_held_to_the_persons_line_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    assert_eq!(
        answered_telling(&skiff, ASKER, Some("page"), typed_line()).await,
        json!({"Ok": {"Steered": {"machine": WORKER}}}),
        "wanted a page's typed line told to {ASKER} on {WORKER}"
    );
    let why = refused(&skiff, act_from(WORKER, "skiff")).await;
    saw_none(&why, 1800);
}

// A line the person types in a portal is typed by them as surely as
// one in the launcher, and the portal says it to the node itself,
// from a terminal the person opened, naming itself as the surface.
// Where the node itself proves its asker the program the machine
// declares as saying where the person's keys go, whose word of
// their keys it takes already (`keyed.rs`), the line is held as
// theirs to that session, told across the link, and the act runs
// for it. The word alone lays nothing: a shell in that terminal
// says the same and its line vouches for no act.
#[tokio::test]
async fn a_typed_line_the_portal_says_lets_an_act_held_to_the_persons_line_run() {
    let told = json!({"Ok": {"Steered": {"machine": WORKER}}});
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    portal_asks(&dir);
    a_shell_asks(&dir);
    declares_within(&skiff, 1800);
    assert_eq!(
        answered_telling(&skiff, ASKER, Some("portal"), typed_line()).await,
        told,
        "wanted a shell's typed line told as one that named no surface"
    );
    saw_none(&refused(&skiff, act_from(WORKER, "skiff")).await, 1800);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    portal_asks(&dir);
    declares_within(&skiff, 1800);
    assert_eq!(
        answered_telling(&skiff, ASKER, Some("portal"), typed_line()).await,
        told,
        "wanted the portal's typed line told to {ASKER} on {WORKER}"
    );
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run for the session the portal said the person typed to",
    )
    .await;
}

// The seconds are counted on this node's clocks from the line it
// saw: inside them the act runs, and once they have passed it is
// refused, saying how long ago the newest line was. The line is
// aged as a sleep of the machine's ages it, so no step here waits
// on a real second and none must happen inside one.
#[tokio::test]
async fn an_act_held_to_the_persons_line_is_refused_once_its_seconds_have_passed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    person_writes_to(&skiff, ASKER).await;
    let inside = "the act run inside its seconds";
    runs_for(&skiff, act_from(WORKER, "skiff"), inside).await;
    skiff.marks.slept(Duration::from_secs(1801));
    let why = refused(&skiff, act_from(WORKER, "skiff")).await;
    let ago = why
        .strip_prefix(
            format!(
                "skiff runs {ACT} only within 1800 s of the person's line to {ASKER}; the \
                 newest its node saw was "
            )
            .as_str(),
        )
        .and_then(|rest| rest.strip_suffix(format!(" s ago. {ENDS}").as_str()))
        .and_then(|ago| ago.parse::<u64>().ok());
    assert!(
        ago.is_some_and(|ago| ago >= 1801),
        "wanted it to say how many seconds ago the newest line was, and end on what its \
         asker does: {why}"
    );
    assert!(why.len() < 240, "under 240 characters: {}", why.len());
}

// The node holds the person's lines in its memory alone: the file
// it keeps of what they said is one any program of their account
// writes. So a node that started again holds none, and refuses
// until the person next writes to that session.
#[tokio::test]
async fn a_node_that_started_again_refuses_an_act_held_to_a_line_it_saw_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    person_writes_to(&skiff, ASKER).await;
    let mut again = skiff.clone();
    again.marks = Arc::default();
    saw_none(&refused(&again, act_from(WORKER, "skiff")).await, 1800);
    runs_for(
        &skiff,
        act_from(WORKER, "skiff"),
        "the act run by the node that saw the line",
    )
    .await;
}

// A strictly fenced session reads what is not the person's, so it
// is never taken as the session they wrote to, whatever line the
// node saw: one a machine this node didn't dial says is strict, and
// one this node judges strict itself. A worker it dialled asks all
// as strict, and stops its own strict holds at its worker socket.
#[tokio::test]
async fn an_act_held_to_the_persons_line_is_refused_a_strictly_fenced_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    stands_on(&skiff, "s-wren", "WR3N01", "wren");
    drop(skiff.asks.steering_as("wren"));
    assert_eq!(
        answered_telling(&skiff, "WR3N01", Some("launcher"), typed_line()).await,
        json!({"Ok": {"Steered": {"machine": "wren"}}}),
        "wanted the person's typed line told to the session on wren"
    );
    let no_strict = format!(
        "skiff runs {ACT} only for a session the person sent a line to, and no strictly \
         fenced session is taken as one, so nothing is run: ask it from a session fenced \
         looser than strict"
    );
    let mut strict = act_asked_by("WR3N01", "wren");
    strict.by = Some(STRICT);
    assert_eq!(refused(&skiff, strict).await, no_strict);
    runs_for(
        &skiff,
        act_asked_by("WR3N01", "wren"),
        "the act run for that session asking in the agent fence",
    )
    .await;
    // A folder of its own, since a socket's path is short and the
    // whole path of the first is most of what one may be.
    let own = tempfile::tempdir().expect("a temporary folder");
    let socket = own.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "ran"], "typed_within_s": 1800}}),
    );
    let store = Memory::default();
    asks_as_a_session_in(&store, &socket, "strict");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    assert_eq!(
        came.map(|came| came.ended),
        Err(no_strict.replace(ACT, "says-so")),
        "a session this node judges strictly fenced is refused"
    );
}

// The line is held for a session by its address, so an ask a link
// carried that names no session, or names one in no address's
// shape, is refused: the node was told nobody it could have seen
// the person write to.
#[tokio::test]
async fn an_act_held_to_the_persons_line_is_refused_an_ask_that_names_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_that_dialled(&dir);
    declares_within(&skiff, 1800);
    person_writes_to(&skiff, ASKER).await;
    for asker in [None, Some("not an address")] {
        let mut asked = act_from(WORKER, "skiff");
        if let Some(act) = asked.act.as_deref_mut() {
            act.asker = asker.map(str::to_owned);
        }
        assert_eq!(
            refused(&skiff, asked).await,
            format!(
                "skiff runs {ACT} only for a session the person sent a line to, and its \
                 node was told no session's address for this ask, so nothing is run: ask \
                 it from a session's own tools"
            ),
            "an ask naming {asker:?} as its session"
        );
    }
}

// The key holds sessions to the person's line, and the person is no
// session: an act they ask at the machine's own socket runs, as the
// command it runs would for them there.
#[tokio::test]
async fn the_person_asks_an_act_held_to_their_line_at_its_own_machine_and_it_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"], "typed_within_s": 60}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    let came = came.expect("the person's act runs");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("ran", Some(Ran::Exited(0))),
        "the person is held to no line of their own"
    );
}

// A session on the machine that declares the act is written to in
// its own window, and its pi says so to the node (`Typed`). The node
// holds that line only where it read the session's commands as
// fenced away from its pi: where a command could have been the pi,
// the word is a program's of the person's account and no proof.
#[tokio::test]
async fn a_line_a_sessions_own_pi_says_typed_lets_the_act_run_only_where_its_commands_are_fenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("work.sock");
    let (skiff, pi, command) = skiff_its_pi_and_a_command(&socket).await;
    declares_within(&skiff, 1800);
    let typed = |words: &str| {
        let at = jiff::Timestamp::now().as_millisecond();
        json!({"Typed": {"session": "s-harbour", "sha": sum_of(words.as_bytes()), "at": at}})
    };
    // No word says who may trace whom here, so its fence proves
    // nothing of its pi: the line is marked, and vouches for no act.
    let taken = said(&pi, &typed("open it")).await;
    assert_eq!(taken, json!({"Ok": "Typed"}), "wanted its pi's line taken");
    let why = refused(&command, act_as_a_run("says-so", "skiff")).await;
    assert!(
        why.starts_with(
            "skiff runs says-so only within 1800 s of the person's line to harbor; its node, \
             started "
        ),
        "a line typed where a command could have been the pi vouches for nothing: {why}"
    );
    let scope = procs_of(&socket).join("sys/kernel/yama/ptrace_scope");
    fs::create_dir_all(scope.parent().expect("its folder")).expect("its folder is made");
    fs::write(scope, "1\n").expect("the scope is written");
    let taken = said(&pi, &typed("open it now")).await;
    assert_eq!(taken, json!({"Ok": "Typed"}), "wanted its pi's line taken");
    let (on, ran) = (command.run(act_as_a_run("says-so", "skiff")).await)
        .expect("the act runs for a session whose own pi said the person typed to it");
    let (out, ended) = heard(ran).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "skiff ran", Ran::Exited(0)),
        "a line typed in a session fenced from its pi vouches for that session"
    );
}
