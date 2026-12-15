//! A line a link wrote that its node's end reads as none of the
//! lines a link writes: it answers nothing and moves nothing the
//! link said before, and the node's log is told of it by its length
//! and its keys, never by a value and by no key that is no plain
//! name, at the first of a link and at
//! each ten times as many, with how many there were; where it is
//! shaped as the answer to an ask that waits, the line names the
//! ask. And the other side of it: an answer in shape that holds a
//! machine's record reaches whoever asked whole.

use super::*;

/// What the log's line of a line unread says of it first.
const UNREAD: &str = "wrote is none this build reads, so it is let go";

/// An answer to the ask `ask` holding a machine's record this build
/// can't read, with a word beside it that no line of a link says.
fn unread_answer(ask: u64) -> String {
    let reply = json!({"Ok": {"Machine": "no record of a machine"}});
    json!({"ask": ask, "reply": reply, "zed": "a word no key of a line holds"}).to_string()
}

/// Has a take of tern's wait on the link as its ask 0, and answers
/// what ends that wait.
async fn ask_0_waits(asks: &Asks, link: &mut Link) -> tokio::task::AbortHandle {
    let asking = {
        let asks = asks.clone();
        tokio::spawn(async move { asks.take("tern", take_handed().0).await })
    };
    let handed = link.heard().await;
    assert!(handed.contains(r#""ask":0"#), "the take is ask 0: {handed}");
    asking.abort_handle()
}

/// Has the link write each of `lines` as it stands, and answers what
/// the node's log gained of lines unread once a lend that crossed
/// after them shows the node read past each.
async fn told_of(asks: &Asks, link: &mut Link, lines: &[&str]) -> Vec<String> {
    use tokio::io::AsyncWriteExt;
    let before = crate::lines::said().len();
    for wrote in lines {
        let said = format!("{wrote}\n");
        (link.writing.write_all(said.as_bytes()).await).expect("the link says it");
    }
    // Never dropped: a lend let go is said to the link, and the
    // next lend's reading would take that word for its own.
    std::mem::forget(borrowed(asks, link).await);
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|told| told.contains(UNREAD)).collect()
}

// A test lead's row of 10 December 2026: a line shaped as no word
// the link says, though it names those held twice, answers nothing
// and moves nothing of what the link said of them before; a link
// lead's row of that day adds one with a key beside it, and one
// that is no JSON at all.
#[tokio::test]
async fn a_twice_line_out_of_shape_leaves_the_word_as_it_was() {
    use tokio::io::AsyncWriteExt;
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let mut moved = asks.twice_moved();
    let twice = vec!["LANE7".to_owned()];
    link.say(&FromLink::Twice { twice }).await;
    tokio::time::timeout(PATIENCE, moved.changed())
        .await
        .expect("the word moves in time")
        .expect("the word is held");

    for bad in [
        r#"{"twice":"LANE8"}"#,
        r#"{"twice":[8]}"#,
        r#"{"twice":null}"#,
        r#"{"twice":"LANE8","beside":1}"#,
        "twice LANE8",
    ] {
        let said = format!("{bad}\n");
        (link.writing.write_all(said.as_bytes()).await).expect("the link says it");
    }
    // A lend that crosses after them shows the node read past each.
    let _lent = borrowed(&asks, &mut link).await;

    let held = std::collections::BTreeMap::from([("LANE7".to_owned(), vec!["tern".to_owned()])]);
    assert_eq!(asks.twice(), held, "the word stands as it was said");
    assert!(
        !moved.has_changed().expect("the word is held"),
        "and nothing woke on the lines out of shape"
    );
}

// An answer whose record this build can't read fails whole in the
// node's reader of its link's lines, and whoever asked waits its
// time out, so the log is told of it. The line says how long the
// line was and its keys, each with the one key under it where there
// is one, so an answer shows what kind it was; and no value, since a
// line carries what another machine's sessions say.
#[tokio::test]
async fn a_line_out_of_shape_is_told_by_its_length_and_its_keys_and_by_no_value() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let wrote = unread_answer(7);
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let whole = format!(
        "a line the link reaching tern {UNREAD}: {} bytes, keyed `ask`, `reply.Ok.Machine`, \
         `zed`; the first such line of this link, and the next is said when there are ten",
        wrote.len()
    );
    assert_eq!(
        told,
        [whole],
        "its length and its keys, no value, and no ask named where none waits under its number"
    );
}

// The asker of an ask whose answer can't be read hears nothing by
// it, so the line names the ask that waits.
#[tokio::test]
async fn an_answer_out_of_shape_names_the_ask_that_hears_no_answer_by_it() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let asking = ask_0_waits(&asks, &mut link).await;
    let wrote = unread_answer(0);
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let named = "`zed`, and the ask 0 it would answer hears no answer by it; the first such line";
    assert!(
        matches!(&told[..], [one] if one.contains(named)),
        "the ask that waits is named: {told:?}"
    );
    asking.abort();
}

// A piece said of a run crosses while its ask still waits for its
// answer, which may yet come: a line unread that holds no `reply`
// is no answer lost, so it names no ask, whatever number it holds.
#[tokio::test]
async fn a_line_unread_that_holds_no_reply_names_no_ask_though_its_number_waits() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let asking = ask_0_waits(&asks, &mut link).await;
    let wrote = json!({"ask": 0, "ran": {"Zed": 1}}).to_string();
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let said = "bytes, keyed `ask`, `ran.Zed`; the first such line";
    assert!(
        matches!(&told[..], [one] if one.contains(said)),
        "a piece out of shape is told and names no ask: {told:?}"
    );
    asking.abort();
}

// A link whose other end is of another build may write such a line
// with each answer, so one link says it at the first, at the tenth
// and at each ten times as many, each time with how many there
// were: the log holds the count within tenfold and never a line for
// each.
#[tokio::test]
async fn lines_out_of_shape_are_told_at_the_first_and_the_tenth_with_their_count() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let wrote = unread_answer(7);
    let first = told_of(&asks, &mut link, &[wrote.as_str(); 9]).await;
    assert!(
        matches!(&first[..], [one] if one.contains("the first such line of this link")),
        "nine such lines are said once: {first:?}"
    );
    let tenth = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let counted = "; 10 such lines of this link so far, and the next is said when there are 100";
    assert!(
        matches!(&tenth[..], [one] if one.ends_with(counted)),
        "the tenth is said with the count: {tenth:?}"
    );
    let after = told_of(&asks, &mut link, &[wrote.as_str(); 5]).await;
    assert_eq!(after, [""; 0], "and those after it wait for the hundredth");
    let hundredth = told_of(&asks, &mut link, &[wrote.as_str(); 85]).await;
    let counted = "; 100 such lines of this link so far, and the next is said when there are 1000";
    assert!(
        matches!(&hundredth[..], [one] if one.ends_with(counted)),
        "no tenth between is said, and the hundredth is, with the count: {hundredth:?}"
    );
}

// What is no object has no key to say, so the line says what it is;
// a key's own keys are followed two deep and only where each is
// alone, so the line stays a line whatever was written.
#[tokio::test]
async fn a_line_with_no_key_is_told_as_what_it_is_and_a_lone_key_under_a_key_is_named() {
    for (wrote, shape) in [
        ("twice LANE8", "no JSON this build reads"),
        ("7", "JSON that is no object"),
        ("{}", "an object with no key"),
        (r#"{"a":{"b":{"c":{"d":1}}}}"#, "keyed `a.b.c`"),
        (r#"{"a":{"b":1,"c":2}}"#, "keyed `a`"),
    ] {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let told = told_of(&asks, &mut link, &[wrote]).await;
        let said = format!("{UNREAD}: {} bytes, {shape}; the first", wrote.len());
        assert!(
            matches!(&told[..], [one] if one.contains(&said)),
            "{wrote} is told as {shape}: {told:?}"
        );
    }
}

// A key is another machine's to write, as long as it likes and as
// many as it likes: eight are named, each by its first 32
// characters with its length where it is longer, and the rest are
// counted.
#[tokio::test]
async fn keys_past_eight_are_counted_and_a_long_key_is_cut_with_its_length() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let keys: Vec<String> = (0..12)
        .map(|n| format!("k{n:02}{}", "x".repeat(47)))
        .collect();
    let wrote = Value::Object(keys.iter().map(|key| (key.clone(), json!(1))).collect()).to_string();
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let named: Vec<String> = (keys.iter().take(8))
        .map(|key| format!("`{}` (cut from 50 characters)", &key[..32]))
        .collect();
    let said = format!("bytes, keyed {} and 4 more; the first", named.join(", "));
    assert!(
        matches!(&told[..], [one] if one.contains(&said)),
        "eight keys cut and four counted: {told:?}"
    );
}

// A key is the other machine's to write as a value is, and one
// holding a backtick would end the line's quoting, so the words
// after it would read as the node's own. A key is named only where
// it is letters, figures, `_` and `-`, as each key a build writes
// is; any other is told by its length alone, and no key under it is
// followed.
#[tokio::test]
async fn a_key_that_is_no_plain_name_is_told_by_its_length_alone() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let odd = "ended` and this node said so\nat once";
    let mut keyed = Map::new();
    keyed.insert("ask".to_owned(), json!(7));
    keyed.insert(odd.to_owned(), json!(1));
    keyed.insert("reply".to_owned(), json!({"Ok": {"its `kind`": 2}}));
    let wrote = Value::Object(keyed).to_string();
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let said = format!(
        "bytes, keyed `ask`, a key of {} characters, `reply.Ok`; the first",
        odd.chars().count()
    );
    assert!(
        matches!(&told[..], [one] if one.contains(&said)),
        "a key that is no plain name is counted, never said: {told:?}"
    );
    assert!(
        !told[0].contains("this node said so") && !told[0].contains("kind"),
        "and nothing of it reaches the log: {told:?}"
    );
}

// JSON nested deeper than this build's reader follows is read as
// none, so it is said as none this build reads and no number in it
// is read: an answer so deep names no ask, though it holds a `reply`
// and its ask waits.
#[tokio::test]
async fn an_answer_nested_past_the_reader_is_told_as_no_json_and_names_no_ask() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let asking = ask_0_waits(&asks, &mut link).await;
    let wrote = format!(
        r#"{{"ask":0,"reply":{}{}}}"#,
        "[".repeat(200),
        "]".repeat(200)
    );
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    let said = format!(
        "{UNREAD}: {} bytes, no JSON this build reads; the first such line",
        wrote.len()
    );
    assert!(
        matches!(&told[..], [one] if one.contains(&said)),
        "two hundred deep is no JSON this build reads, and no ask is named: {told:?}"
    );
    asking.abort();
}

// Each mark of a key is held to the plain ones by itself: a backtick
// and its look-alike past ASCII would end the quoting, a dot would
// read as a key under a key, and a space, a comma and a semicolon as
// the line's own; a line end and an escape are no letters either; a
// letter past ASCII is one character however many bytes it is, and
// a key of no mark is no name.
#[tokio::test]
async fn a_key_is_named_only_where_each_of_its_marks_is_plain() {
    for (key, told_as) in [
        ("a`b", "a key of 3 characters"),
        ("a\u{2cb}b", "a key of 3 characters"),
        ("a.b", "a key of 3 characters"),
        ("a b", "a key of 3 characters"),
        ("a,b", "a key of 3 characters"),
        ("a;b", "a key of 3 characters"),
        ("a\nb", "a key of 3 characters"),
        ("a\u{1b}b", "a key of 3 characters"),
        ("\u{e9}", "a key of 1 character"),
        ("", "a key of 0 characters"),
        ("a_b-9", "`a_b-9`"),
    ] {
        let asks = Asks::default();
        let mut link = Link::carried_by(&asks).await;
        let wrote = json!({key: 1}).to_string();
        let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
        let said = format!("bytes, keyed {told_as}; the first");
        assert!(
            matches!(&told[..], [one] if one.contains(&said)),
            "{key:?} is told as {told_as}: {told:?}"
        );
    }
}

// An answer in shape goes through the same reader, so a record that
// says what its system was built from and when it booted reaches
// whoever asked with both words as the machine said them, and the
// log is told of no line unread. The case reads it by the reader
// the node itself runs.
#[tokio::test]
async fn an_answer_holding_a_machine_that_says_its_build_and_its_boot_is_read_whole() {
    let asks = Asks::default();
    let mut link = Link::carried_by(&asks).await;
    let asking = {
        let asks = asks.clone();
        tokio::spawn(async move { asks.take("tern", take_handed().0).await })
    };
    let _handed = link.heard().await;
    let measured = crate::facts::measure("tern", &crate::facts::Sources::nowhere());
    let mut record = serde_json::to_value(measured).expect("a record");
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let built_from = json!({"commit": commit, "since": 1_797_180_485_u64});
    let booted = json!({"at": "2026-12-14T09:00:00Z", "received": 7, "sent": 9});
    record["built_from"] = built_from.clone();
    record["booted"] = booted.clone();
    let wrote = json!({"ask": 0, "reply": {"Ok": {"Machine": record}}}).to_string();
    let read = serde_json::from_str(&wrote);
    assert!(
        matches!(
            read,
            Ok(FromLink::Answered(Answered {
                ask: 0,
                reply: Ok(Response::Machine(_))
            }))
        ),
        "the line is an answer as the node's reader reads one"
    );
    let told = told_of(&asks, &mut link, &[wrote.as_str()]).await;
    assert_eq!(told, [""; 0], "an answer in shape is no line unread");
    let answered = tokio::time::timeout(PATIENCE, asking).await;
    let Ok(Ok(Ok(Ok(Response::Machine(machine))))) = answered else {
        panic!("whoever asked heard no machine");
    };
    let said = serde_json::to_value(machine).expect("a record");
    assert_eq!(
        (&said["built_from"], &said["booted"]),
        (&built_from, &booted),
        "its build and its boot as the machine said them"
    );
}
