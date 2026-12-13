//! What the node's log says of a sprout, each line by the sprout's
//! id: where its start went or why it went nowhere, what its seed
//! left out, and how the proof of its session ended, so one search by
//! the id finds all three. The holder is a stand-in and the log a
//! buffer in memory.

use super::*;

/// Keeps what `skiff` logs from here on in memory, and answers what
/// reads it whole.
fn logged_by(skiff: &mut Shared<Memory>) -> impl Fn() -> String + use<> {
    let kept = Arc::new(Mutex::new(Vec::<u8>::new()));
    let log: Arc<Mutex<Vec<u8>>> = Arc::clone(&kept);
    skiff.log = log;
    move || {
        let kept = kept.lock().expect("the log");
        String::from_utf8(kept.clone()).expect("words")
    }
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
    let refused = skiff.sprout(sprout).await;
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

// A sprout no session of which is present in time says so in the log
// under its id, its machine and its hold, with the words its asker is
// answered, which the case holds in their own words too.
#[tokio::test]
async fn a_sprout_never_present_says_so_under_its_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    let sprouting = skiff.sprouted_within(sprout_on_skiff(dir.path()), Duration::from_secs(1));
    tokio::pin!(sprouting);
    let given = holder_given(dir.path(), &mut sprouting).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    let sprouted = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once its patience is spent");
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
    let refused = skiff.sprout(sprout).await;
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
    let refused = skiff.sprout(sprout).await;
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

// Nothing else says how many keys a sprout names, so the line says
// the first eight and counts the rest.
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

// Nothing else says how long a key is, so the line says the first 64
// characters of a longer one and how long it was: characters, so one
// of more bytes than one is never cut within.
#[tokio::test]
async fn a_key_past_64_characters_is_cut_and_said_with_how_long_it_was() {
    let whole = "e".repeat(64);
    let said = tolerating_said(&[&whole, &format!("{whole}f"), &"\u{e9}".repeat(70)]).await;
    assert_eq!(
        said,
        format!(
            "{whole:?}, {whole:?} cut from 65 characters, {:?} cut from 70 characters",
            "\u{e9}".repeat(64)
        ),
        "a key of 64 characters is said whole, and a longer one by its first 64"
    );
}
