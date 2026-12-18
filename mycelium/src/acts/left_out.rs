//! The cases of a row left out for a cause its node says: its seconds
//! apart in no shape, or a key no row holds. What the node's log keeps
//! of it, once for what the row holds and not at each read, and what
//! whoever asks that act is told in place of «declares no act named»;
//! and what an ask for a name the machine doesn't declare is told of
//! the rows left out, since the names it is told are all it can ask.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked, declared};

/// The line the log keeps of the act `name` left out for what its
/// `apart_s` holds, `held` as the line says it.
fn apart_line(name: &str, held: &str) -> String {
    format!(
        "the act {name} isn't read, so it's left out: its \"apart_s\" holds {held}, and \
         the seconds its runs are held apart are a whole number from 1 to 4294967295, or \
         the key is left out"
    )
}

/// The line the log keeps of the act `name` left out for holding
/// `key`, which no row does, the key as the line says it.
fn key_line(name: &str, key: &str) -> String {
    format!(
        "the act {name} isn't read, so it's left out: its row holds the key {key}, and a \
         row holds \"runs\", \"does\", \"apart_s\", \"hyphae\", \"takes\", \"hands\", \
         \"typed_within_s\", \"most_a_line\" and \"beside\" and no other"
    )
}

// A node reads its machine's declaration at each ask, so a line at
// each read fills its log with one row's fault for as long as cells
// ask any act there. The row is said once for what it holds, again
// when that changes, and again where it was read in between.
#[test]
fn a_row_left_out_is_said_on_the_log_once_for_what_it_holds_and_again_when_that_changes() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let holding = |held: serde_json::Value| {
        declaring(
            folder.path(),
            &json!({
                "wake-watcher": {"runs": ["/bin/true"], "apart_s": held},
                "frees": {"runs": ["/bin/true"]},
            }),
        )
    };
    let file = holding(json!(0));
    let mark = crate::lines::said().len();
    for _ in 0..3 {
        asked(&file, "frees", &declarers(), "kestrel").expect("the act beside it is read");
    }
    assert_eq!(
        crate::lines::said()[mark..],
        [apart_line("wake-watcher", "0")],
        "three reads of a declaration whose row is left out say that row once"
    );
    holding(json!(-5));
    for _ in 0..2 {
        asked(&file, "frees", &declarers(), "kestrel").expect("the act beside it is read");
    }
    assert_eq!(
        crate::lines::said()[mark..],
        [
            apart_line("wake-watcher", "0"),
            apart_line("wake-watcher", "-5")
        ],
        "what its key holds changed, so it is said once more, with what it holds now"
    );
    holding(json!(600));
    asked(&file, "wake-watcher", &declarers(), "kestrel").expect("the row mended is read");
    holding(json!(-5));
    asked(&file, "frees", &declarers(), "kestrel").expect("the act beside it is read");
    assert_eq!(
        crate::lines::said()[mark..],
        [
            apart_line("wake-watcher", "0"),
            apart_line("wake-watcher", "-5"),
            apart_line("wake-watcher", "-5")
        ],
        "a row read in between and left out again is said again, though it holds what \
         it held before"
    );
}

// «Declares no act named» is false of a name the machine declares: it
// is its row that isn't read. Its asker is told so, with what the row
// holds, what would mend it and whose that is to bring about, since no
// ask mends it; a row left out for a cause the node doesn't say is
// told as it was.
#[test]
fn an_ask_for_an_act_whose_row_is_left_out_is_told_the_cause_and_whose_it_is_to_mend() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({
            "wake-watcher": {"runs": ["/bin/true"], "apart_s": 0},
            "mend-clock": {"runs": ["/bin/true"], "apart": 600},
            "says-so": {"runs": "no list"},
            "frees": {"runs": ["/bin/true"]},
        }),
    );
    assert_eq!(
        asked(&file, "wake-watcher", &declarers(), "kestrel"),
        Err(format!(
            "kestrel declares an act named wake-watcher that its node doesn't read, so it \
             isn't run: its \"apart_s\" holds 0, and the seconds its runs are held apart are \
             a whole number from 1 to 4294967295, or the key is left out. What mends it is \
             kestrel's configuration declaring it so, which is for whoever keeps kestrel \
             to bring about. No ask runs wake-watcher there until then: {TELLS}"
        )),
        "an act whose seconds apart are in no shape is told as declared and unread, with \
         what the key holds, what mends it, whose that is and who is told"
    );
    assert_eq!(
        asked(&file, "mend-clock", &declarers(), "kestrel"),
        Err(format!(
            "kestrel declares an act named mend-clock that its node doesn't read, so it \
             isn't run: its row holds the key \"apart\", and a row holds \"runs\", \
             \"does\", \"apart_s\", \"hyphae\", \"takes\", \"hands\", \"typed_within_s\", \
             \"most_a_line\" and \"beside\" and no other. What mends it is kestrel's \
             configuration declaring it by those keys alone, or a build of mycelium \
             there that reads that one, which is for whoever keeps kestrel to bring \
             about. No ask runs mend-clock there until then: {TELLS}"
        )),
        "an act whose row holds a key no row does is told which, and that a newer node \
         may be what reads it"
    );
    assert_eq!(
        asked(&file, "says-so", &declarers(), "kestrel"),
        Err(
            "kestrel declares no act named says-so; it declares: frees. It declares \
             these too, in rows its node doesn't read, so none of them is run, and an \
             ask for one says what its row holds: mend-clock, wake-watcher. Ask one its \
             node reads by its name, as `mycelium act NAME --on MACHINE`"
                .to_owned()
        ),
        "and a row left out for its `runs`, a cause the node says of no row, is told as \
         a name the machine doesn't declare"
    );
}

// «Declares no acts» is false of a machine whose every row is left
// out for a cause its node says: it declares some, and its node reads
// none. An ask there for a name it doesn't declare is told so, with
// the names, what would mend it and whose that is, since no ask runs
// any; and that an ask for one of them says what its row holds.
#[test]
fn an_ask_for_a_name_not_declared_where_every_row_is_left_out_is_told_the_rows_unread() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({
            "wake-watcher": {"runs": ["/bin/true"], "apart_s": 0},
            "mend-clock": {"runs": ["/bin/true"], "apart": 600},
        }),
    );
    assert_eq!(
        asked(&file, "wake", &declarers(), "kestrel"),
        Err(format!(
            "kestrel declares no act named wake, and its node reads none of the acts it \
             does declare: mend-clock, wake-watcher. What mends it is kestrel's \
             configuration declaring each as its node reads it, which is for whoever \
             keeps kestrel to bring about; an ask for one of those by its name says what \
             its row holds. No ask runs an act there until then: {TELLS}"
        )),
        "a machine whose every row is left out declares acts its node doesn't read, and \
         is never said to declare none"
    );
}

// Where some rows are read and some left out, the names an ask for
// another name is told were only those read: all it can ask, and not
// all the machine declares. Those left out are said after them, the
// first 16 as they sort then how many more, so nobody takes a row
// left out for a name never declared; and the refusal still ends by
// the ask that works, said of the acts its node reads, since an ask
// mends it. Both reads declare into one folder in turn, so the log
// is told the rows of each: nothing here reads the log.
#[test]
fn an_ask_for_a_name_not_declared_is_told_the_rows_left_out_after_the_acts_it_may_ask() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let rows = |count: usize| {
        let mut acts = json!({"frees": {"runs": ["/bin/true"]}});
        for at in 0..count {
            acts[format!("held-{at:02}")] = json!({"runs": ["/bin/true"], "apart_s": 0});
        }
        let file = declaring(folder.path(), &acts);
        asked(&file, "wake", &declarers(), "kestrel").expect_err("it declares no wake")
    };
    assert_eq!(
        rows(2),
        "kestrel declares no act named wake; it declares: frees. It declares these too, \
         in rows its node doesn't read, so none of them is run, and an ask for one says \
         what its row holds: held-00, held-01. Ask one its node reads by its name, as \
         `mycelium act NAME --on MACHINE`",
        "the rows left out are said after the acts read, by their names as they sort, \
         and the refusal ends by the ask that works"
    );
    let seventeen = rows(17);
    assert!(
        seventeen.ends_with(
            "what its row holds: held-00, held-01, held-02, held-03, \
             held-04, held-05, held-06, held-07, held-08, held-09, held-10, held-11, \
             held-12, held-13, held-14, held-15, and 1 more. Ask one its node reads by \
             its name, as `mycelium act NAME --on MACHINE`"
        ),
        "of seventeen rows left out, sixteen are said and the one left is counted: \
         {seventeen}"
    );
}

// A key read past is `apart_s` misspelt as soon as it is anything: its
// act ran held by nothing, which is worse than an act not run. So a
// row holding any key but the three a row may hold is no act, said by
// the first such key as they sort, cut as what an `apart_s` held is,
// and a row holding all three is read.
#[test]
fn a_row_holding_a_key_no_row_holds_is_no_act_and_one_holding_every_key_a_row_may_is_read() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let mut acts = json!({
        "wake-watcher": {"runs": ["/bin/true"], "does": "wakes it", "apart_s": 600},
        "mend-clock": {"runs": ["/bin/true"], "apart_secs": 600, "zeal": 1},
        "ends-it": {"runs": ["/bin/true"], "apart": 600, "apart_s": 0},
        "frees": {"runs": ["/bin/true"]},
    });
    acts["frees"]["k".repeat(80)] = json!(1);
    let file = declaring(folder.path(), &acts);
    let mark = crate::lines::said().len();
    let all = declared(&file, &declarers()).expect("a sealed file is read");
    assert_eq!(
        all.keys().collect::<Vec<_>>(),
        ["wake-watcher"],
        "a row holding `runs`, `does` and `apart_s` is an act, and one holding any other \
         key is none, whatever else it holds"
    );
    let opening = "k".repeat(63);
    assert_eq!(
        crate::lines::said()[mark..],
        [
            key_line("ends-it", "\"apart\""),
            key_line("frees", &format!("\"{opening}...")),
            key_line("mend-clock", "\"apart_secs\""),
        ],
        "each is said once by the first key as they sort that no row holds, before its \
         seconds apart, the key cut at 64 letters"
    );
}

// A row is one word of the file, taken by the crate's one reader of a
// heard word. One that can't be read at all, as a number past any
// counted, is no act's row and has nothing said of it. It cost the
// file every act it declared, and costs the rows beside it nothing.
#[test]
fn a_row_past_reading_is_no_act_and_costs_the_rows_beside_it_nothing() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("declared.json");
    let said = r#"{"acts": {"frees": {"runs": ["/bin/true"]}, "odd": 1e999}}"#;
    std::fs::write(&file, said).expect("the declaration is written");
    let mark = crate::lines::said().len();
    let all = declared(&file, &declarers()).expect("a sealed file is read");
    assert_eq!(
        all.keys().collect::<Vec<_>>(),
        ["frees"],
        "a row that is a number past any counted is left out alone, and the act beside \
         it stands"
    );
    assert_eq!(
        crate::lines::said()[mark..].to_vec(),
        Vec::<String>::new(),
        "a row that is no row at all has no line said of it, as one whose `runs` are \
         no list of words has none"
    );
}

// The library's reader of a value takes a map keyed by a name it keeps
// to itself as the text of a word, and fails where no text is under
// it, which cost the file every act it declared. Taken by the crate's
// own reader such a row is the object it looks like: a row holding a
// key no row holds, said as one, beside an act that stands.
#[test]
fn a_row_keyed_by_the_librarys_own_name_is_left_out_for_its_key_alone() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({
            "frees": {"runs": ["/bin/true"]},
            "odd": {"$serde_json::private::RawValue": 5},
        }),
    );
    let mark = crate::lines::said().len();
    let all = declared(&file, &declarers()).expect("a sealed file is read");
    assert_eq!(
        all.keys().collect::<Vec<_>>(),
        ["frees"],
        "a row keyed by the name the library keeps to itself is left out alone, and \
         the act beside it stands"
    );
    assert_eq!(
        crate::lines::said()[mark..],
        [key_line("odd", "\"$serde_json::private::RawValue\"")],
        "it is said once as a row holding a key no row holds, the key as it was written"
    );
}
