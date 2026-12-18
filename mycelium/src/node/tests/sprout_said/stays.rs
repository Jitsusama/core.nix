//! A sprout that says why its session stays, at the node's own
//! socket: begun where its start lands on a machine a person works
//! at, its seed handed the why; and refused, in one sentence said
//! to its asker and in one line of the log, where its start lands
//! on a machine made to work, on one this node can't read as a
//! person's, or on none it names. One asked again under a name the
//! node holds a start by is answered that start.
//!
//! A machine a person works at sends the sessions nobody attends to
//! away, and keeps one that says why it stays; a machine made to
//! work is emptied whole, whatever a session on it says. So a why
//! said where nothing keeps it would promise what no machine does,
//! and the node starts nothing there. Each ask is read from JSON,
//! as the socket reads one.

use super::*;

/// The why each sprout here says.
const WHY: &str = "it drives the browser on this desk";

/// A machine name as long as the longest a provider gives one.
const LONGEST: &str = "v2s-kestrel-provider-a1b2c3-012345";

/// A person's sprout that says [`WHY`] and whatever `more` says
/// over a sprout of new work with no repository, read off its line
/// as the socket reads one.
fn saying_why(more: &Value) -> Sprout {
    let mut line = json!({"words": ["make", "tea"], "folder": "none", "stays": WHY});
    for (key, said) in more.as_object().expect("keys to say").clone() {
        line[key] = said;
    }
    serde_json::from_value(line).expect("a sprout may say why its session stays")
}

/// A folder in `dir` for a sprout that starts to work in, as its
/// line names one: a sprout with no repository begins in a folder
/// under the node's home, which a test's machine may not have.
fn harbour(dir: &Path) -> Value {
    let folder = dir.join("harbour");
    fs::create_dir_all(&folder).expect("a folder to work in");
    json!(folder)
}

/// What skiff, on the machine `here`, says of a sprout that says
/// why its session stays where `none` is so of where it lands,
/// whole.
fn refusal(here: &str, none: &str) -> String {
    format!(
        "{here} starts a session that says why it stays only on a machine a person works at, \
         and {none}, so nothing was started: name one with --on, or leave `stays` out"
    )
}

/// Has `skiff` read itself as a machine made to work: its shares
/// keep kestrel as the machine that made it, and it declares that
/// it costs money, as a worker's image does.
fn made_to_work(skiff: &mut Shared<Memory>, dir: &Path) {
    runs_commands(skiff, dir);
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("its shares' state");
    fs::write(state.join("made-by"), "kestrel").expect("which machine made it");
    skiff.shares = Some(Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state,
    }));
    let mut said = crate::declared::read(&skiff.declared).expect("it declares");
    said.costs_money = true;
    let said = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&skiff.declared, said).expect("this machine's declaration is written");
}

/// Why `skiff` refuses `asked`, and what its log says of it.
async fn refused_and_said(mut skiff: Shared<Memory>, asked: Sprout) -> (String, String) {
    let logged = logged_by(&mut skiff);
    let answered = answered(&skiff, asked).await;
    let Answer::Err(why) = answered else {
        panic!("it is refused: {answered:?}");
    };
    (why, logged())
}

/// The seed in the command the holder was `given`, read as JSON.
fn seed_in(given: &[String]) -> Value {
    let seed = given
        .iter()
        .find_map(|word| word.strip_prefix("QUEST_WORKFLOW_SPROUT="))
        .unwrap_or_else(|| panic!("a seed in {given:?}"));
    serde_json::from_str(seed).expect("a seed is JSON")
}

// Skiff is a machine nothing made, so one a person works at: a
// sprout that names it and says why its session stays starts there,
// and the seed its command hands the session says the why, so the
// session knows it before it has a hypha to keep it in.
#[tokio::test]
async fn a_sprout_that_says_why_starts_on_a_machine_nothing_made_its_seed_saying_the_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let asked = saying_why(&json!({"on": "skiff", "folder": harbour(dir.path())}));
    let sprouting = skiff.sprouted_within(asked, PATIENCE);
    tokio::pin!(sprouting);
    let given = holder_given(dir.path(), &mut sprouting).await;
    let (holder, program) = holds_for_real(&dir.path().join("held"), given_after(&given, "--id"));
    let _let_go = LetGo(vec![holder, program]);
    present_running(&skiff, ("s-tea", "TEA001"), program);
    let started = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once present");

    assert!(
        matches!(started, Answer::Ok(Response::Started(_))),
        "it starts on a machine a person works at: {started:?}"
    );
    assert_eq!(
        seed_in(&given)["stays"],
        json!(WHY),
        "and its seed says why its session stays: {given:?}"
    );
}

// A machine made to work is emptied whole, so nothing there keeps a
// session that says why it stays: a sprout that lands on it is
// refused, naming it, and the log says the one line of it.
#[tokio::test]
async fn a_sprout_that_says_why_and_lands_on_a_machine_made_to_work_is_refused_naming_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    made_to_work(&mut skiff, dir.path());
    let asked = saying_why(&json!({"on": "skiff"}));
    let (why, said) = refused_and_said(skiff, asked).await;

    let none = refusal("skiff", "reads skiff as none");
    assert_eq!(why, none, "it is told skiff is no such machine");
    assert_eq!(
        said,
        format!("a sprout is refused at the node's socket: {none}\n"),
        "the log says one line of it, the socket and those words"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder is started"
    );
}

// Another machine is one a person works at only by what this node
// itself holds of it: a link spoke of it since the node began, and
// it declares nothing a worker is held by. Osprey's record alone
// says so of it, and a record can be older than the machine, so a
// sprout naming it is refused until a link has spoken of it, and
// then passes this judge, to be answered by whatever reaches
// osprey or doesn't.
#[tokio::test]
async fn a_sprout_that_says_why_lands_on_another_machine_only_once_a_link_spoke_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    (skiff.store.put_machine(&fenced("osprey", &[]))).expect("osprey's record is kept");
    let asked = || saying_why(&json!({"on": "osprey"}));

    let unheard = answered(&skiff, asked()).await;
    let now = jiff::Timestamp::now().as_millisecond();
    skiff.store.mark_linked("osprey", now).expect("standing");
    let heard = answered(&skiff, asked()).await;

    let Answer::Err(unheard) = unheard else {
        panic!("unheard this run, osprey is refused: {unheard:?}");
    };
    assert_eq!(
        unheard,
        refusal("skiff", "reads osprey as none"),
        "a machine no link spoke of is read as none a person works at"
    );
    let heard = format!("{heard:?}");
    assert!(
        !heard.contains("says why it stays"),
        "heard this run as no worker, it is one, and what answers is its start: {heard}"
    );
}

// A sprout left to placement names no machine for its session to
// stay on, so its why would hold it wherever it happened to land:
// it is refused, told that it names none.
#[tokio::test]
async fn a_sprout_that_says_why_and_names_no_machine_is_refused_saying_it_names_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let (why, said) = refused_and_said(skiff, saying_why(&json!({}))).await;

    let none = refusal("skiff", "this sprout names no machine");
    assert_eq!(why, none, "it is told it names no machine");
    assert_eq!(
        said,
        format!("a sprout is refused at the node's socket: {none}\n"),
        "the log says one line of it"
    );
}

// A machine's name runs to 34 characters where a provider gives it
// one, and a refusal is read in a line: the sentence stays under
// 240 characters with a name that long on each side of it.
#[tokio::test]
async fn a_refusal_of_a_why_is_under_240_characters_at_the_longest_machine_names() {
    assert_eq!(LONGEST.len(), 34, "as long as a provider's name");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    LONGEST.clone_into(&mut skiff.machine);
    let there = LONGEST.replace("kestrel", "ospreys");
    let asked = saying_why(&json!({"on": there}));
    let (why, _said) = refused_and_said(skiff, asked).await;

    assert_eq!(
        why,
        refusal(LONGEST, &format!("reads {there} as none")),
        "it names both machines whole"
    );
    let long = why.chars().count();
    assert!(long < 240, "in {long} characters: {why}");
}

// An asker that hears no answer asks again under the name it gave
// the first, and is answered the session that began. That start
// was judged as it began, and what the node reads of a machine
// since takes no session back: the ask again is answered, where
// the same sprout under no name is refused.
#[tokio::test]
async fn a_sprout_that_says_why_asked_again_under_its_name_is_answered_the_start_it_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let folder = harbour(dir.path());
    let named = || saying_why(&json!({"on": "skiff", "once": "01J-tea", "folder": folder}));
    let held = {
        let first = skiff.sprouted_within(named(), PATIENCE);
        tokio::pin!(first);
        let given = holder_given(dir.path(), &mut first).await;
        let held = given_after(&given, "--id").to_owned();
        let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
        present_running(&skiff, ("s-tea", "TEA001"), program);
        let first = tokio::time::timeout(PATIENCE, first).await;
        assert!(
            matches!(first, Ok(Answer::Ok(Response::Started(_)))),
            "the first starts: {first:?}"
        );
        (held, LetGo(vec![holder, program]))
    };
    made_to_work(&mut skiff, dir.path());

    let again = answered(&skiff, named()).await;
    let unnamed = saying_why(&json!({"on": "skiff", "folder": folder}));
    let unnamed = answered(&skiff, unnamed).await;

    let Answer::Ok(Response::Started(again)) = again else {
        panic!("asked again under its name, it is answered its start: {again:?}");
    };
    assert_eq!(again.held, held.0, "the session that began");
    assert!(
        matches!(&unnamed, Answer::Err(why) if *why == refusal("skiff", "reads skiff as none")),
        "and the same sprout under no name is refused: {unnamed:?}"
    );
}
