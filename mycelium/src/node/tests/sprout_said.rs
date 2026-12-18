//! What the node's log says of a sprout, each line by the sprout's
//! id: where its start went or why it went nowhere, what its seed
//! left out, and how the proof of its session ended, so one search by
//! the id finds all three. The holder is a stand-in and the log a
//! buffer in memory.

use super::*;

mod alone;
mod at_home;
mod fenced;
mod its_cell;
mod off_home;
mod stays;
pub(super) mod surface;

/// Keeps what `skiff` logs from here on in memory, and answers what
/// reads it whole.
pub(super) fn logged_by(skiff: &mut Shared<Memory>) -> impl Fn() -> String + use<> {
    let kept = Arc::new(Mutex::new(Vec::<u8>::new()));
    let log: Arc<Mutex<Vec<u8>>> = Arc::clone(&kept);
    skiff.log = log;
    move || {
        let kept = kept.lock().expect("the log");
        String::from_utf8(kept.clone()).expect("words")
    }
}

/// What `skiff` answers the sprout `asked`, waited on no longer than
/// a case waits for any answer, so a node that never answers one
/// fails its case in words and hangs none.
async fn answered(skiff: &Shared<Memory>, asked: Sprout) -> Answer {
    tokio::time::timeout(PATIENCE, skiff.sprout(asked))
        .await
        .expect("a sprout is answered within the case's patience")
}

/// A sprout on `skiff`, begun in `dir` by a holder that runs for
/// real, of which no session is ever present: the hold it started
/// as, its holder and its program, kept so that both are ended with
/// the case if the node left them running, and what its asker is
/// answered once the one second it is waited on is spent.
pub(super) async fn never_present(skiff: &Shared<Memory>, dir: &Path) -> (String, LetGo, Answer) {
    never_present_of(skiff, dir, sprout_on_skiff(dir)).await
}

/// As [`never_present`] says of a sprout that names skiff, of the
/// sprout `asked`.
async fn never_present_of(
    skiff: &Shared<Memory>,
    dir: &Path,
    asked: Sprout,
) -> (String, LetGo, Answer) {
    let sprouting = skiff.sprouted_within(asked, Duration::from_secs(1));
    tokio::pin!(sprouting);
    let given = holder_given(dir, &mut sprouting).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.join("held"), &held);
    let_go.0.extend([holder, program]);
    let sprouted = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once its patience is spent");
    (held, let_go, sprouted)
}

// A sprout that started says where, then what its seed left out, then
// that a session of it is present: three lines, each beginning with
// the first, which names the sprout, its machine and its hold.
#[tokio::test]
async fn a_sprout_says_where_it_started_what_it_left_out_and_that_it_is_present() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let sprout = Sprout {
        from: Some("QEST-1".to_owned()),
        ..sprout_on_skiff(dir.path())
    };
    let sprouting = skiff.sprouted_within(sprout, PATIENCE);
    tokio::pin!(sprouting);
    let given = holder_given(dir.path(), &mut sprouting).await;
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), given_after(&given, "--id"));
    let_go.0.extend([holder, program]);
    present_running(&skiff, ("s-tea", "TEA001"), program);
    let started = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once present");
    let Answer::Ok(Response::Started(started)) = started else {
        panic!("the person's sprout starts here: {started:?}");
    };
    let said = logged();
    let lines: Vec<&str> = said.lines().collect();
    let [began, left_out, proved] = lines[..] else {
        panic!("three lines, its start's, its seed's and its proof's: {said}");
    };
    assert!(
        began.starts_with("sprout sprout-")
            && began.ends_with(&format!(" on skiff, held as {}", started.held)),
        "its start's line names the sprout, its machine and its hold alone: {began}"
    );
    assert!(
        left_out.starts_with(&format!(
            "{began}: its seed leaves out the cell it came from"
        )),
        "what its seed left out follows, under the same words: {left_out}"
    );
    assert_eq!(
        proved,
        format!("{began}: a session of it is present"),
        "its proof's line says a session is present, under the same words"
    );
}

// A sprout whose start is refused says so too, by its id and with the
// refusal's own words, where it said nothing before.
#[tokio::test]
async fn a_sprout_whose_start_is_refused_says_it_began_nowhere_and_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let sprout = Sprout {
        on: Some("tern".to_owned()),
        ..sprout_on_skiff(dir.path())
    };
    let refused = answered(&skiff, sprout).await;
    let Answer::Err(why) = refused else {
        panic!("no link reaches tern: {refused:?}");
    };
    let said = logged();
    assert_eq!(said.lines().count(), 1, "one line: {said}");
    assert!(
        said.starts_with("sprout sprout-") && said.ends_with(&format!(" began nowhere: {why}\n")),
        "the line names the sprout and says why it began nowhere ({why}): {said}"
    );
}

// A sprout that needs the cloud, where no machine of the realm is one
// and none is made for it, was refused in words alone, so a program
// that asked couldn't tell it from any other refusal and begin the
// work where it stands instead. Each way nothing is made bears one
// code: no provider is asked, one asked offers nothing that would do,
// and one asked couldn't say what it offers. The words stay the
// refusal's own, and the log's line says them as before.
#[tokio::test]
async fn a_sprout_no_machine_takes_and_none_is_made_for_bears_one_code() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let offers_none = dir.path().join("offers-none");
    crate::stand_in::program(&offers_none, "#!/bin/sh\nexit 0\n");
    let short = dir.path().join("short");
    let shape = "{\"shape\": \"scratch\", \"facts\": {\"system\": \"linux\"}, \
                 \"costs\": {\"hourly\": \"0.12\", \"currency\": \"USD\"}}";
    crate::stand_in::program(&short, &format!("#!/bin/sh\necho '{shape}'\n"));
    let absent = dir.path().join("absent");
    let cloud = || vec![Need::Cloud];
    // The one offer is of another system than the third row needs.
    let a_mac = || vec![Need::Cloud, Need::System("macos".to_owned())];
    for (providers, needs, clause) in [
        (Vec::new(), cloud(), "; and no provider offers a machine"),
        (
            vec![&offers_none],
            cloud(),
            "; and no provider offers a machine",
        ),
        (vec![&short], a_mac(), "; and no offer would do: "),
        (vec![&absent], cloud(), " couldn't say what it offers: "),
    ] {
        let mut skiff = forking_skiff(dir.path(), &[], By::Person);
        let logged = logged_by(&mut skiff);
        skiff.providers = providers
            .iter()
            .map(|program| program.display().to_string())
            .collect();
        let sprout = Sprout {
            on: None,
            needs,
            ..sprout_on_skiff(dir.path())
        };
        let refused = serde_json::to_value(answered(&skiff, sprout).await).expect("its answer");
        // Read from either shape of a refusal, so a node that says the
        // words with no code fails on the code and not on the words.
        let why = refused["Refused"]["why"]
            .as_str()
            .or_else(|| refused["Err"].as_str())
            .unwrap_or_default();
        assert!(
            why.starts_with("nowhere: skiff ") && why.contains(clause),
            "the refusal keeps its own words, opening on why no machine takes it and saying \
             `{clause}`: {refused}"
        );
        assert_eq!(
            refused["Refused"]["code"],
            json!("no_machine"),
            "and bears the code a program tells it by: {refused}"
        );
        let said = logged();
        assert!(
            said.lines().count() == 1 && said.ends_with(&format!(" began nowhere: {why}\n")),
            "the log's one line says it began nowhere in the same words: {said}"
        );
    }
}

// A sprout no session of which is present in time says so in the log
// under its id, its machine and its hold, with the words its asker is
// answered, which the case holds in their own words too.
#[tokio::test]
async fn a_sprout_never_present_says_so_under_its_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let (held, _started, sprouted) = never_present(&skiff, dir.path()).await;
    let Answer::Err(why) = sprouted else {
        panic!("no session of it was present: {sprouted:?}");
    };
    let said = logged();
    let lines: Vec<&str> = said.lines().collect();
    let [began, proved] = lines[..] else {
        panic!("two lines, its start's and its proof's: {said}");
    };
    assert!(
        began.starts_with("sprout sprout-")
            && began.ends_with(&format!(" on skiff, held as {held}")),
        "its start's line names the sprout, its machine and its hold alone: {began}"
    );
    assert_eq!(
        why,
        format!(
            "it started on skiff as {held}, but no session of it was present within 1 seconds, \
             so it was ended"
        ),
        "its asker is answered where it started and that no session of it was present"
    );
    assert_eq!(
        proved,
        format!("{began}: {why}"),
        "its proof's line is its start's line, then what its asker was answered"
    );
}

// A sprout that says a taint it tolerates says so in the log by its
// id, before its start is asked, so the line stands where the start
// is then refused: here no link reaches the machine it names. A key
// is its asker's own word, so each is said in quotes and a line's end
// in one is escaped.
#[tokio::test]
async fn a_sprout_that_says_a_taint_it_tolerates_says_so_before_its_start_is_asked() {
    const TOLERATING: &str = " is asked as work tolerating \"stepping\", \"on\\nbattery\"";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let sprout = Sprout {
        on: Some("tern".to_owned()),
        tolerates: vec!["stepping".to_owned(), "on\nbattery".to_owned()],
        ..sprout_on_skiff(dir.path())
    };
    let refused = answered(&skiff, sprout).await;
    let Answer::Err(why) = refused else {
        panic!("no link reaches tern: {refused:?}");
    };
    let said = logged();
    let lines: Vec<&str> = said.lines().collect();
    let [tolerating, began] = lines[..] else {
        panic!("two lines, what it tolerates and where its start went: {said}");
    };
    assert!(
        tolerating.starts_with("sprout sprout-") && tolerating.ends_with(TOLERATING),
        "the first line names the sprout and each key it said, a line's end escaped: {tolerating}"
    );
    let id = tolerating.trim_end_matches(TOLERATING);
    assert_eq!(
        began,
        format!("{id} began nowhere: {why}"),
        "its start's line follows, under the same id"
    );
}

/// The line of the log that says what a sprout of `keys` tolerates,
/// after its id: the sprout names a machine no link reaches, so its
/// start is refused and the line is the first of two.
async fn tolerating_said(keys: &[&str]) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let sprout = Sprout {
        on: Some("tern".to_owned()),
        tolerates: keys.iter().map(|&key| key.to_owned()).collect(),
        ..sprout_on_skiff(dir.path())
    };
    let refused = answered(&skiff, sprout).await;
    assert!(
        matches!(refused, Answer::Err(_)),
        "no link reaches tern: {refused:?}"
    );
    let said = logged();
    let first = said.lines().next().expect("a line of what it tolerates");
    let (_, keys) = first
        .split_once(" is asked as work tolerating ")
        .unwrap_or_else(|| panic!("the first line says what it tolerates: {said}"));
    keys.to_owned()
}

// A key is its asker's own word, and the line joins keys by a comma
// and ends them at a colon elsewhere. Each is said in quotes, so one
// that holds a comma, a colon or a quote reads as one key.
#[tokio::test]
async fn a_key_that_holds_a_comma_a_colon_or_a_quote_is_said_as_one_key() {
    let said = tolerating_said(&["a, b", "c: d", "e\"f"]).await;
    assert_eq!(
        said, r#""a, b", "c: d", "e\"f""#,
        "each key is in quotes, a quote within one escaped"
    );
}

// A sprout may name more keys than a line says, so the line says the
// first eight and counts the rest.
#[tokio::test]
async fn a_sprout_that_names_more_than_eight_keys_has_the_rest_counted() {
    let eight = tolerating_said(&["a", "b", "c", "d", "e", "f", "g", "h"]).await;
    assert_eq!(
        eight, r#""a", "b", "c", "d", "e", "f", "g", "h""#,
        "eight keys are each said and none counted"
    );
    let eleven = tolerating_said(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"]).await;
    assert_eq!(
        eleven, r#""a", "b", "c", "d", "e", "f", "g", "h" and 3 more"#,
        "of eleven keys the first eight are said and the other three counted"
    );
}

/// What skiff's node answers a sprout that says it tolerates `keys`
/// and is refused, the call its refusal ends on, and what its log
/// says of it.
async fn refused_naming(keys: &[String]) -> (String, String, String) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let sprout = Sprout {
        on: Some("tern".to_owned()),
        tolerates: keys.to_vec(),
        ..sprout_on_skiff(dir.path())
    };
    let Answer::Err(why) = answered(&skiff, sprout).await else {
        panic!("no link reaches tern, so no sprout naming it starts");
    };
    let names = format!(
        "`mycelium --realm {} sprout --tolerate KEY -- WORDS`",
        skiff.realm
    );
    (why, names, logged())
}

// Nothing bounded how many taints a sprout named: each went whole to
// the start it handed on. A sprout names 32 at most, so 32 are asked
// and said as any are, the first eight and a count; 33 are refused in
// words that end on the call, before a line says a key of them, and
// where one of the 33 is too long as well the count alone is said.
#[tokio::test]
async fn a_sprout_naming_32_taints_is_asked_and_one_naming_33_is_refused_and_says_no_key() {
    let keys: Vec<String> = (0..33).map(|n| format!("key-{n}")).collect();
    let most: Vec<&str> = keys[..32].iter().map(String::as_str).collect();
    let said = tolerating_said(&most).await;
    let eight: Vec<String> = most[..8].iter().map(|key| format!("{key:?}")).collect();
    assert_eq!(
        said,
        format!("{} and 24 more", eight.join(", ")),
        "32 keys are asked, the first eight said and the other 24 counted"
    );
    let mut long = keys.clone();
    long[0] = "e".repeat(65);
    for keys in [keys, long] {
        let (why, names, logged) = refused_naming(&keys).await;
        assert_eq!(
            why,
            format!(
                "a sprout names at most 32 taints its work tolerates, and this one names 33: \
                 name only those the machine it is meant for declares, as {names}"
            ),
            "33 keys are refused for their count, in words that end on the call"
        );
        assert_eq!(
            logged,
            format!("a sprout is refused at the node's socket: {why}\n"),
            "the log says one line of a sprout refused so, the socket and why, and no key"
        );
    }
}

// A sprout names a taint in 64 characters at most, so the line says
// every key whole: one of 64 characters of two bytes each is said as
// it was named, counted by characters and never bytes. One of 65 is
// refused in words that end on the call, and no line says it.
#[tokio::test]
async fn a_key_of_64_characters_is_said_whole_and_one_of_65_is_refused_and_said_nowhere() {
    let whole = "e".repeat(64);
    let wide = "\u{e9}".repeat(64);
    let said = tolerating_said(&[&whole, &wide]).await;
    assert_eq!(
        said,
        format!("{whole:?}, {wide:?}"),
        "a key of 64 characters is said whole, whatever bytes it takes"
    );
    let (why, names, logged) = refused_naming(&["stepping".to_owned(), format!("{wide}f")]).await;
    assert_eq!(
        why,
        format!(
            "a taint a sprout tolerates is named in at most 64 characters, and one here takes \
             65: name it as its machine declares it, as {names}"
        ),
        "a key of 65 characters is refused, in words that end on the call"
    );
    assert_eq!(
        logged,
        format!("a sprout is refused at the node's socket: {why}\n"),
        "the log says one line of a sprout refused so, the socket and why, and no key"
    );
}

// Each code a refusal bears has one clause a line of the log says in
// its place, held here word for word: a clause reworded rewords every
// line said by it. The four codes of a crossing, which no sprout is
// refused by, share one.
#[test]
fn each_code_a_refusal_bears_has_its_clause_word_for_word() {
    let crossing = "its code is a crossing's, which no sprout is refused by";
    let clauses = [
        (flow::Code::NoWork, "it says no work"),
        (
            flow::Code::NotACell,
            "the cell it says its work comes from isn't a cell",
        ),
        (
            flow::Code::NeedsFolder,
            "the folder it names is a home folder",
        ),
        (flow::Code::NotHere, "the folder it names isn't one here"),
        (flow::Code::NoSuchPlace, "the place it names is none here"),
        (
            flow::Code::SeveralPlaces,
            "the place it names is several here",
        ),
        (flow::Code::NoFlow, crossing),
        (flow::Code::NotText, crossing),
        (flow::Code::Unheard, crossing),
        (flow::Code::Unreached, crossing),
        (
            flow::Code::NoMachine,
            "no machine takes it and none is made for it",
        ),
    ];
    for (code, clause) in clauses {
        assert_eq!(
            sprout::RefusedAt::coded(code),
            clause,
            "the clause a line says in place of a refusal by {code:?}"
        );
    }
}

// A quest that is no id is refused before who asks is read, in words
// that say the word back. The log says one line of it: the socket,
// and a clause in the refusal's place, so no letter its asker typed
// is kept.
#[tokio::test]
async fn a_sprout_refused_for_its_quest_says_one_line_and_no_letter_of_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let mut asked = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout said");
    asked["quest"] = json!("Typed;By its asker");
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may name its quest");

    let refusal = answered(&skiff, asked).await;

    let Answer::Refused(refused) = refusal else {
        panic!("a quest that is no id is refused by a code: {refusal:?}");
    };
    assert!(
        refused
            .why
            .starts_with("\"Typed;By its asker\" isn't a hypha's id"),
        "its asker is told the word back: {}",
        refused.why
    );
    assert_eq!(
        logged(),
        "a sprout is refused at the node's socket: the hypha it names isn't a hypha's id\n",
        "the log says one line, the socket and a clause, and no letter of the word"
    );
}

// The id a sprout names for its quest to be made under is held as
// the quest it names is: refused before who asks is read, in words
// that open on the node's machine, where it is none and where it is
// said beside a quest that stands. The log says one line of either,
// a clause in the refusal's place.
#[tokio::test]
async fn a_sprout_refused_for_the_id_its_quest_is_made_under_says_one_line_and_no_letter_of_it() {
    let line = "a sprout is refused at the node's socket: the id it names for its hypha to be \
                made under isn't one it may name\n";
    for (more, opens) in [
        (
            json!({"quest_as": "Typed;By its asker"}),
            "skiff makes no hypha under \"Typed;By its asker\", so nothing was started: ",
        ),
        (
            json!({"quest_as": "QEST-20261207-K3STR1", "quest": "QEST-20261116-42P0R4"}),
            "skiff takes `quest` or `quest_as` on a sprout, never both, so nothing was started: ",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut skiff = forking_skiff(dir.path(), &[], By::Person);
        let logged = logged_by(&mut skiff);
        let mut asked = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout said");
        let said = asked.as_object_mut().expect("an object");
        said.extend(more.as_object().expect("an object").clone());
        let asked: Sprout = serde_json::from_value(asked).expect("a sprout may name the id");

        let refusal = answered(&skiff, asked).await;

        let Answer::Refused(refused) = refusal else {
            panic!("it is refused by a code, saying {more}: {refusal:?}");
        };
        assert_eq!(refused.code, flow::Code::NotACell, "saying {more}");
        assert!(
            refused.why.starts_with(opens),
            "its asker is told why, saying {more}: {}",
            refused.why
        );
        assert_eq!(
            logged(),
            line,
            "the log says one line, the socket and a clause, saying {more}"
        );
    }
}

/// What skiff's node, asked by `by`, answers the sprout `asked` makes
/// of its folder, and what its log says of it.
async fn answered_and_said(by: By, asked: impl FnOnce(&Path) -> Sprout) -> (Answer, String) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], by);
    let logged = logged_by(&mut skiff);
    let refusal = answered(&skiff, asked(dir.path())).await;
    (refusal, logged())
}

/// Holds that the person's sprout `asked` makes is refused by `code`
/// once who asks is read, and that the log says one line of it, the
/// socket and `clause`: its code's own words, and so no letter of the
/// folder, the place or the cell its asker named.
async fn says_its_codes_clause(
    asked: impl FnOnce(&Path) -> Sprout,
    code: flow::Code,
    clause: &str,
) {
    let (answered, said) = answered_and_said(By::Person, asked).await;
    let Answer::Refused(refused) = answered else {
        panic!("it is refused by a code: {answered:?}");
    };
    assert_eq!(
        refused.code, code,
        "by the code a launcher knows: {}",
        refused.why
    );
    assert_eq!(
        said,
        format!("a sprout is refused at the node's socket: {clause}\n"),
        "the log says one line of it, the socket and its code's clause, where its asker \
         heard: {}",
        refused.why
    );
}

// A sprout the node's own socket refuses once it has read who asks
// says a line in the log, so whoever keeps the machine tells one
// refused from one never asked. One that says no work says its code's.
#[tokio::test]
async fn a_sprout_that_says_no_work_says_one_line_of_its_refusal() {
    let no_work = |dir: &Path| Sprout {
        words: Vec::new(),
        ..sprout_on_skiff(dir)
    };
    says_its_codes_clause(no_work, flow::Code::NoWork, "it says no work").await;
}

// The cell a sprout says its work comes from is said back to its
// asker where it is none, so the line says a clause in its place.
#[tokio::test]
async fn a_sprout_from_what_is_no_cell_says_one_line_and_no_letter_of_the_word() {
    let from_none = |dir: &Path| Sprout {
        from: Some("Typed;By its asker".to_owned()),
        ..sprout_on_skiff(dir)
    };
    says_its_codes_clause(
        from_none,
        flow::Code::NotACell,
        "the cell it says its work comes from isn't a cell",
    )
    .await;
}

// A folder that isn't one here is said back by its whole path.
#[tokio::test]
async fn a_sprout_naming_a_folder_that_isnt_here_says_one_line_and_not_the_folder() {
    let gone = |dir: &Path| Sprout {
        folder: Some(dir.join("gone")),
        ..sprout_on_skiff(dir)
    };
    says_its_codes_clause(
        gone,
        flow::Code::NotHere,
        "the folder it names isn't one here",
    )
    .await;
}

// A home folder is refused for a session's work, whoever's it is. The
// folder named is the runner's own home: where the runner has none the
// node refuses for that and by no code, and the case fails saying so.
#[tokio::test]
async fn a_sprout_naming_a_home_folder_says_one_line_of_its_refusal() {
    let home = |dir: &Path| Sprout {
        folder: std::env::home_dir(),
        ..sprout_on_skiff(dir)
    };
    says_its_codes_clause(
        home,
        flow::Code::NeedsFolder,
        "the folder it names is a home folder",
    )
    .await;
}

// A repository spelled by a forge this node doesn't know is refused
// naming the word, which is its asker's.
#[tokio::test]
async fn a_sprout_naming_a_forge_unknown_here_says_one_line_and_not_the_word() {
    let spelled = |dir: &Path| Sprout {
        folder: Some("gull:kestrel/tea".into()),
        ..sprout_on_skiff(dir)
    };
    says_its_codes_clause(
        spelled,
        flow::Code::NoSuchPlace,
        "the place it names is none here",
    )
    .await;
}

// An agent's sprout into a folder is judged on the disk as its asker
// sees it, and refused where that can't be read, in words that say
// nothing typed: the line says them whole.
#[tokio::test]
async fn an_agents_sprout_whose_folders_cant_be_read_says_one_line_in_the_refusals_words() {
    let agent = By::Agent(crate::declared::Kind::Strict);
    let from_a_cell = |dir: &Path| Sprout {
        from: Some("HARBOR".to_owned()),
        ..sprout_on_skiff(dir)
    };
    let (answered, said) = answered_and_said(agent, from_a_cell).await;
    let Answer::Err(why) = answered else {
        panic!("an agent's sprout whose folders can't be read is refused: {answered:?}");
    };
    assert_eq!(
        why,
        "skiff judges an agent's sprout into a folder as its asker sees the disk, and the \
         asker's folders can't be read here; nothing was started: `--in none` begins it \
         with no repository",
        "its asker is told why, and what begins it"
    );
    assert_eq!(
        said,
        format!("a sprout is refused at the node's socket: {why}\n"),
        "the log says one line of it, the socket and the refusal's own words"
    );
}

/// Writes under `procs` what the kernel tells of a process 41, begun
/// 7 ticks after boot, that sees the whole disk and stands in `cwd`,
/// so a sprout it asks is judged on the disk as it sees it.
fn an_asker_in(procs: &Path, cwd: &Path) -> (i32, u64) {
    let process = procs.join("41");
    fs::create_dir_all(&process).expect("the asker's folder is made");
    let stat = format!("41 (pi) S 1 {}7 0 0\n", "0 ".repeat(17));
    fs::write(process.join("stat"), stat).expect("the asker's stat is written");
    std::os::unix::fs::symlink("/", process.join("root")).expect("the asker's root is linked");
    std::os::unix::fs::symlink(cwd, process.join("cwd")).expect("the asker's cwd is linked");
    (41, 7)
}

/// What a sprout by `by`, asked from a checkout under `home` by a
/// process that sees the whole disk, is judged as on osprey, where
/// what osprey declares is `known` and a cloud machine is in its
/// reach.
fn judged_on_osprey(
    by: By,
    home: &Path,
    known: &Result<Option<crate::declared::Declared>, crate::declared::NotKnown>,
) -> Result<(sprout::Sprouted, Option<String>), Answer> {
    let (rows, procs) = (home.join("src/rows"), home.join("proc"));
    fs::create_dir_all(rows.join(".git")).expect("a checkout");
    let connected = Some(an_asker_in(&procs, &rows));
    let (asked, processes) = (sprout_here(Some(&rows)), Processes::Folder(procs));
    let known = (known, &Guarded::of(&[]), true);
    sprouted::sprouted_known(&asked, by, connected, &processes, home, "osprey", known)
}

/// A folder to stand as home, by its real path, kept while it is held.
fn a_home() -> (tempfile::TempDir, PathBuf) {
    let place = tempfile::tempdir().expect("a place");
    let home = place.path().canonicalize().expect("real");
    (place, home)
}

/// What the node's log says of `judged` once its start has answered
/// that it is held on osprey as `held`: what its seed leaves out and
/// whatever else its judging owes the log, a line each.
fn said_once_started(judged: &sprout::Sprouted, held: &str) -> String {
    let started = Started::held_on("osprey".to_owned(), held.to_owned(), Vec::new());
    let mut log = Vec::new();
    judged
        .left_out
        .tell(&Ok(Response::Started(Box::new(started))), &mut log)
        .expect("a log in memory is written");
    String::from_utf8(log).expect("words")
}

// A rule a machine declares begins an agent's work where the rule
// says, and a reading of that machine's file given up on was read
// as a file that declares nothing, so the work began unmoved and
// nothing said so. While what the machine declares isn't known an
// agent's sprout that would begin is refused, in words that name
// the machine and say where the silent file is named.
#[test]
fn an_agents_sprout_is_refused_while_what_its_machine_declares_isnt_known() {
    let (_place, home) = a_home();
    let agent = By::Agent(crate::declared::Kind::Fence);
    let refused = judged_on_osprey(agent, &home, &Err(crate::declared::NotKnown));
    assert_eq!(
        refused,
        Err(Answer::Err(
            "what osprey declares isn't known, the reading of its file having given no \
             answer, so a rule it declares for where a sprout's work begins can't be applied. \
             Sprout again in a moment; if it goes on, osprey's node's log names the file that \
             gave none."
                .to_owned()
        )),
        "an agent's sprout is refused, naming the machine and where its silent file is named"
    );
}

// The person named the place, so his sprout begins where he asked
// while what the machine declares isn't known, and the node's log
// says by the sprout's id that no rule the machine declares moved it.
#[test]
fn the_persons_sprout_begins_where_he_asked_and_is_said_unruled_while_it_isnt_known() {
    let (_place, home) = a_home();
    let (judged, moved) = judged_on_osprey(By::Person, &home, &Err(crate::declared::NotKnown))
        .expect("the person's sprout begins while what the machine declares isn't known");
    assert_eq!(
        (judged.start.folder.clone(), moved),
        (Some(PathBuf::from("src/rows")), None),
        "it begins in the folder he asked from, moved by no rule"
    );
    let said = said_once_started(&judged, "held-1");
    let unruled = " on osprey, held as held-1: what osprey declares wasn't known as this was \
                   judged, the reading of its file having given no answer, so no rule it \
                   declares moved this work";
    assert!(
        said.lines()
            .any(|line| line.starts_with("sprout sprout-") && line.ends_with(unruled)),
        "a line by the sprout's id says no rule the machine declares moved its work: {said}"
    );
}

// Where what the machine declares is known, a machine that declares
// nothing among them, a sprout is judged as it always was and no
// line says a rule went unapplied.
#[test]
fn a_sprout_judged_where_what_its_machine_declares_is_known_says_nothing_of_it() {
    let (_place, home) = a_home();
    let (judged, moved) = judged_on_osprey(By::Person, &home, &Ok(None))
        .expect("the person's sprout begins on a machine that declares nothing");
    assert_eq!(
        (judged.start.folder.clone(), moved),
        (Some(PathBuf::from("src/rows")), None),
        "it begins in the folder he asked from"
    );
    let said = said_once_started(&judged, "held-1");
    assert!(
        !said.contains("declares"),
        "no line speaks of what the machine declares where that is known: {said}"
    );
}
