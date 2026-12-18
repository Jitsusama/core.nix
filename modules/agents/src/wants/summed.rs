//! A sum of everything an ask says, served on its record (`sum`), so
//! the shell can tell an ask raised anew that is the one he put off
//! from one that only reads like it.

use serde_json::Value;
use std::borrow::Cow;

/// A sum of all `wants`, an ask as its presence says it, says: its
/// kind, its line and its whole question as its session wrote them,
/// everything it offers (the harness's `ask`: each answer with
/// what follows it, the one recommended, whether his own words are
/// taken, and a look's kind, target, title and carried text, though
/// not its kind of notice: `shown`), and the call a gate is for where
/// it says one (`act`), sixteen
/// hex digits and none of its letters. "" where it can't be written
/// out, which no reader takes for a sum, and where it says nothing
/// (`says_nothing`). Such a want summed by its kind alone, so every
/// one of a kind summed alike, and the shell, which takes an equal
/// sum to show the very ask he put off, had the next one quieted in
/// Agents' row too, whatever it was about (a council, 2026-12-12).
///
/// Not when it was raised: its id, its start and the count of its
/// raising change each time its session says it again, and the sum is
/// what tells such an ask from another. The whole of `ask` but that
/// count is taken as it stands rather than part by part, so a part the
/// harness adds later is summed without a change here, and the worst a
/// part that moves between raisings can do is ring once more.
///
/// It is written out as JSON, whose strings are quoted and escaped, so
/// no ask can be worded to run into the next part, and an object's keys
/// come sorted (`serde_json` keeps them so), so the order a session
/// wrote them in tells nothing apart. The line and the whole question
/// are summed as written, held back or not (`weighed`): a held ask's
/// record says none of its words, and the sum says none either.
///
/// The sum guards against two asks read as one by accident, not
/// against a session that means it: 64 bits can be met by trying, but
/// an ask made to sum as one he put off is only never shown to him,
/// which its session could have had by not asking. Nor is it a lock on
/// what it sums: it is keyed by nothing, so whoever reads a record, or
/// the file the shell keeps sums in, can check a guess at a held-back
/// ask against it, and can work a short value between parts that are
/// known out of it, as with the name an ask is known by (`known`).
pub(super) fn summed(wants: &Value) -> String {
    summed_by(wants, false)
}

/// The sum `wants` had before the daemon summed it otherwise with no
/// word of it changed, where it says either of the two parts that
/// moved a sum; none for every other ask, whose sum never moved. A
/// look that says a kind of notice had the sum with that kind summed
/// with the rest. A gate that says the call it is for (`act`) had the
/// sum with no such part, as the daemon summed it while that went
/// unread. An ask that says both, which no harness raises, had the
/// sum with the kind and without the act.
///
/// It is served beside the sum (`sumWas`), since what was kept of such
/// an ask before its sum moved, his putting off here and in the shell
/// and an answer of his still owed it, is kept under this one: held
/// to the sum alone, each such look stood again once, put off or
/// opened, at the update that changed how it sums, and each such gate
/// he had answered would be asked of him again, where a yes of his is
/// asked for once. Whoever keeps a sum takes an ask as the one kept
/// where either meets it.
pub(super) fn summed_was(wants: &Value) -> Option<String> {
    let moved = wants["ask"]["look"].get("noticeKind").is_some() || act(wants).is_some();
    moved
        .then(|| summed_by(wants, true))
        .filter(|sum| !sum.is_empty())
}

/// The call a gate is for, as its want says it beside its line
/// (`act`): what its harness keeps of the guard, the title and the
/// call whole, sixteen hex, read here as any text that says something
/// and none where it is anything else.
///
/// A gate says a line and the answers it takes, and of the call no
/// more than its line holds. Two calls of one tool that wrote two
/// things in one place so said the same, summed alike, and the second
/// was taken for the first ringing again (two comments on one issue,
/// 2026-12-18). It is said on the want and not in `ask`, since a
/// harness's `ask` is its choices, and a gate whose panel its row
/// can't say whole, which asks in a sentence that is every such
/// gate's, says none. A daemon that reads no act leaves every sum as
/// it was, so a harness may say it before its person's daemon sums it.
fn act(wants: &Value) -> Option<&str> {
    wants["act"].as_str().filter(|act| !act.is_empty())
}

/// The sum of `wants`: as it is, a look's kind of notice left out
/// (`shown`) and the call a gate is for summed after the rest; or,
/// where `as_it_was`, as it was before either moved it, the kind
/// summed with the rest and the act left out.
fn summed_by(wants: &Value, as_it_was: bool) -> String {
    if says_nothing(wants) {
        return String::new();
    }
    // A question that lists no choice and takes his own words sums as
    // it did before its session said so (wants/own_words.rs): the two
    // parts that say it are left out, and with them an ask that says
    // nothing else, so no standing question rings anew or loses its
    // putting off at the update that has its session say them.
    let own_words = super::own_words::takes(&wants["ask"]);
    let unsummed =
        |part: &str| part == "raised" || (own_words && matches!(part, "choices" | "allowOther"));
    let offered = wants["ask"]
        .as_object()
        .map(|ask| {
            ask.iter()
                .filter(|(part, _)| !unsummed(part))
                .map(|(part, said)| match part.as_str() {
                    "look" if !as_it_was => (part, shown(said)),
                    _ => (part, Cow::Borrowed(said)),
                })
                .collect::<Vec<_>>()
        })
        .filter(|parts| !own_words || !parts.is_empty());
    let said = (&wants["kind"], &wants["said"], &wants["asked"], offered);
    // The act is a part more, written after the four every ask has, so
    // an ask that says none is written, and sums, to the letter it was.
    let written = match act(wants).filter(|_| !as_it_was) {
        Some(act) => serde_json::to_string(&(said.0, said.1, said.2, &said.3, act)),
        None => serde_json::to_string(&said),
    };
    written.map_or_else(
        |_| String::new(),
        |written| format!("{:016x}", super::sum(&written)),
    )
}

/// A look as it is summed: all it says but its kind of notice
/// (`noticeKind`), which says where his list files the look and not
/// what it shows. The harness holds a look laid again under another
/// kind to be the one he already has (its lib/mesh/presence-looks.ts,
/// read at c047eed9, 2026-12-16), so summed with the rest a look he
/// put off lost its putting off, and showed once more, when its
/// session first said a kind. One that says none is summed as it
/// stands, to the letter it was.
fn shown(look: &Value) -> Cow<'_, Value> {
    match look.as_object() {
        Some(parts) if parts.contains_key("noticeKind") => {
            let mut parts = parts.clone();
            let _ = parts.remove("noticeKind");
            Cow::Owned(Value::Object(parts))
        }
        _ => Cow::Borrowed(look),
    }
}

/// Whether `wants` says nothing, as this daemon serves it: no word in
/// its line or its whole question, no answer to give (`answers`), and
/// no look. Read as empty to the letter, a want of blanks, one whose
/// line is no text, and one whose `ask` held a part but no answer to
/// give were each served with no word and no answer, and summed by
/// their kind and those empty parts, alike (a council, 2026-12-12).
/// A line held back is words, and is summed.
///
/// A word is what the kit draws of one (`spaced`), which the row and
/// the drawer say a want through: letters of no width are drawn as
/// nothing, braille's blank and the Hangul fillers as blanks though
/// they take cells and are no space to Unicode, and a control is
/// dropped. Weighed by width and Unicode's spaces alone, a want of
/// those summed while its row said nothing (a fourth council, that
/// day). And a look is one that says a title, which every reader of
/// a look needs before it draws a thing. Either read by its shape
/// alone summed by its kind and that empty part, alike (a third
/// council, that day).
///
/// A title that is a number or a truth is one, as the shell's readers
/// write it out (`String(title)`). A list or an object there is none
/// here though they would write that out too, and no harness writes
/// a title that is not text (its `lookFrom`, read at 659a251e). A
/// title of letters of no width is none here and a look with nothing
/// to read there. A want that says no sum is held by its name or its
/// kind alone, so where the two part, Agents' row says the ask.
fn says_nothing(wants: &Value) -> bool {
    let blank = |text: &str| terminal_kit::layout::spaced(text).is_empty();
    let wordless = |part: &Value| blank(part.as_str().unwrap_or(""));
    let look = match &wants["ask"]["look"]["title"] {
        Value::String(title) => !blank(title),
        Value::Number(_) | Value::Bool(_) => true,
        _ => false,
    };
    wordless(&wants["said"])
        && wordless(&wants["asked"])
        && super::answers(wants)["choices"]
            .as_array()
            .is_none_or(Vec::is_empty)
        && !look
}

/// Whether `said` is a sum as one is written here: sixteen hex digits
/// in small letters. Anything else is none, as in a file anyone may
/// write.
pub(super) fn is_sum(said: &str) -> bool {
    said.len() == 16
        && said
            .bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::super::kept::{Heard, Kept};
    use super::super::{PutOff, Session, asks};
    use serde_json::{Value, json};

    /// The sum `want` is served with, as a session's record and each
    /// thing beside it are made (`asks`).
    fn sum_of(want: &Value) -> String {
        let record = asks("SKIFF", want, (&PutOff::default(), 0));
        record["sum"].as_str().unwrap_or("none served").to_owned()
    }

    /// A look of a file, raised as a yes asked, as a session on a
    /// machine no launcher reads raises one: a file longer than a look
    /// carries, so cut, with the sum of the copy kept of it whole.
    fn look() -> Value {
        json!({"id": "approval@2026-12-12T09:00:00.000Z", "kind": "approval",
            "said": "Read the report", "asked": "Read the report\n\nIt is short.",
            "since": "2026-12-12T09:00:00.000Z",
            "ask": {"choices": [
                    {"value": "seen", "label": "Seen", "description": "takes it down"},
                    {"value": "later", "label": "Later"}],
                "recommended": "seen", "allowOther": false, "raised": 3,
                "look": {"kind": "file", "target": "/work/report.md",
                    "title": "The report", "text": "One line.", "cut": true,
                    "copy": {"quest": "QEST-20261212-REPORT",
                        "path": "attachments/looks/0a1b2c3d-report.md",
                        "sha256": "0a1b2c3d"}}}})
    }

    /// `want` with the value at `path` in it made `with`.
    fn but(want: &Value, path: &str, with: Value) -> Value {
        let mut other = want.clone();
        if let Some(place) = other.pointer_mut(path) {
            *place = with;
        }
        other
    }

    /// `want` with a part more, `named`, in the object at `path`.
    fn and(want: &Value, path: &str, named: &str) -> Value {
        let mut other = want.clone();
        if let Some(parts) = other.pointer_mut(path).and_then(Value::as_object_mut) {
            parts.insert(named.to_owned(), json!("more"));
        }
        other
    }

    /// The shell held an ask raised anew to be the one he put off by a
    /// mark of its own making: the line, the whole question and each
    /// answer's value and label. So a look whose file was revised and
    /// raised again, and a call whose answers were described to do
    /// another thing, were each "the same in whole", and went quiet on
    /// the bell, in For You and in its Agents row (a council,
    /// 2026-12-12). The daemon holds all an ask says, so it serves a sum
    /// of all of it, and whatever part says another thing sums as
    /// another ask: a part nothing here names too, as the harness may
    /// add one, and the sum of a look's copy, by which a long file
    /// revised past what its look carries, or a picture, is another
    /// look though every carried word is the same. The sum is pinned,
    /// since the shell keeps sums on file past a daemon's switch: were
    /// an ask written out another way, every ask he put off would ring
    /// once more with each case here passing (a council, 2026-12-12).
    /// Pinned for each way an ask is written out: one that offers all
    /// a look does, one with no `ask` and no whole question, and one
    /// whose `ask` only counts its raising. The look alone was pinned,
    /// so the two ways most asks are written could move unseen (a
    /// later council, the same day). Those two are apart by the
    /// letter written and are two wants: a harness says a question
    /// with no `ask` at every saying, and an ask always with its
    /// answers (its internal/session/wants.ts writes `ask` only as it
    /// writes the choices, read at 659a251e, 2026-12-12), so no one
    /// question is said both ways and none he put off moves between
    /// the two sums (a third council, that day). The second is so a
    /// shape no harness writes, pinned for the way it is written out.
    #[test]
    fn an_ask_is_summed_by_all_it_says_and_not_by_when_it_was_raised() {
        let first = look();
        let sum = sum_of(&first);
        assert!(
            sum.len() == 16 && sum.bytes().all(|one| one.is_ascii_hexdigit()),
            "an ask's sum is sixteen hex digits and none of its letters, not {sum}"
        );
        assert_eq!(
            sum, "b93304f1ac165254",
            "an ask sums the same at every making, on every machine"
        );
        assert_eq!(
            [
                json!({"kind": "question", "said": "Which tide?"}),
                json!({"kind": "question", "said": "Which tide?", "ask": {"raised": 2}}),
            ]
            .map(|want| sum_of(&want)),
            ["e6991da31cbcc8df", "4bc9f0d7536838d4"],
            "the sums of a question that offers no answer, said with no ask, and of \
             another want, one no harness writes, whose ask only counts its raising"
        );
        let anew = [
            but(&first, "/ask/raised", json!(4)),
            but(&first, "/since", json!("2026-12-12T09:30:00.000Z")),
            but(&first, "/id", json!("approval@2026-12-12T09:30:00.000Z")),
        ];
        assert_eq!(
            anew.iter().map(sum_of).collect::<Vec<_>>(),
            vec![sum.clone(); anew.len()],
            "the same ask raised anew, under a later count, start and id, sums as it did"
        );
        let others = [
            ("/kind", json!("question")),
            ("/said", json!("Read the report.")),
            ("/asked", json!("Read the report\n\nIt is long.")),
            ("/ask/choices/0/value", json!("read")),
            ("/ask/choices/0/label", json!("Read")),
            ("/ask/choices/0/description", json!("keeps it up")),
            (
                "/ask/choices/1",
                json!({"value": "later", "label": "Later", "description": "x"}),
            ),
            (
                "/ask/choices",
                json!([first["ask"]["choices"][1], first["ask"]["choices"][0]]),
            ),
            ("/ask/recommended", json!("later")),
            ("/ask/allowOther", json!(true)),
            ("/ask/look/kind", json!("diff")),
            ("/ask/look/target", json!("/work/report-2.md")),
            ("/ask/look/title", json!("The report, again")),
            ("/ask/look/text", json!("Another line.")),
            ("/ask/look/cut", json!(false)),
            ("/ask/look/copy/sha256", json!("4e5f6a7b")),
            ("/ask/look", Value::Null),
            ("/ask", Value::Null),
        ];
        let alike: Vec<&str> = others
            .iter()
            .filter(|(path, with)| sum_of(&but(&first, path, with.clone())) == sum)
            .map(|(path, _)| *path)
            .collect();
        assert!(
            alike.is_empty(),
            "an ask that says another thing at {alike:?} summed as the one before it"
        );
        assert_eq!(
            ["/ask", "/ask/look", "/ask/choices/1"]
                .map(|at| sum_of(&and(&first, at, "anew")) == sum),
            [false; 3],
            "whether an ask with a part more, one nothing here names, sums as the one before it"
        );
    }

    /// A look's kind of notice says where his list files it, not what
    /// it shows: the harness holds one laid again under another kind
    /// to be the look he already has (its lib/mesh/presence-looks.ts,
    /// read at c047eed9, 2026-12-16). Summed with the rest, a look he
    /// put off showed once more when its session laid it again saying
    /// a kind, at each lay and update that first carried one. So the
    /// kind is no part of the sum, and a look that says none sums as it
    /// did; a part of that name anywhere but on the look is summed as
    /// any part nothing here names.
    #[test]
    fn a_look_s_kind_of_notice_is_no_part_of_its_sum() {
        let laid = |kind: Option<&str>, title: &str| {
            let mut want = json!({"kind": "approval", "said": "Read the report",
                "since": "2026-12-16T09:00:00.000Z",
                "ask": {"raised": 3, "look": {"kind": "page",
                    "target": "https://example.test/report", "title": title}}});
            if let Some(kind) = kind {
                want["ask"]["look"]["noticeKind"] = json!(kind);
            }
            want
        };
        let plain = sum_of(&laid(None, "The report"));
        assert_eq!(
            ["important", "interest", "none"]
                .map(|kind| sum_of(&laid(Some(kind), "The report")) == plain),
            [true; 3],
            "whether a look that says a kind of notice, important, interest and none in \
             turn, sums as the same look saying none"
        );
        assert_ne!(
            sum_of(&laid(Some("important"), "The report, again")),
            plain,
            "a look that says another title beside a kind of notice summed as the one before it"
        );
        assert_ne!(
            sum_of(&and(&laid(None, "The report"), "/ask", "noticeKind")),
            plain,
            "an ask with a part named as a look's kind of notice, but not on its look, \
             summed as the one before it"
        );
    }

    /// A look to read, as a session lays one that asks nothing back:
    /// that it was seen is the one answer it offers, and it says its
    /// kind of notice where `kind` names one.
    fn read(kind: Option<&str>, title: &str) -> Value {
        let mut want = json!({"id": "approval@2026-12-16T09:00:00.000Z", "kind": "approval",
            "said": "Read the report", "since": "2026-12-16T09:00:00.000Z",
            "ask": {"choices": [{"value": "seen", "label": "Seen"}],
                "allowOther": false, "raised": 3, "look": {"kind": "page",
                "target": "https://example.test/report", "title": title}}});
        if let Some(kind) = kind {
            want["ask"]["look"]["noticeKind"] = json!(kind);
        }
        want
    }

    /// The sum `read` had, laid as of interest under the title The
    /// report, while a look's kind of notice was summed with the rest:
    /// what the daemon at d9e7fbfd served of it, and so what a file
    /// written before the kind left the sum keeps.
    const AS_IT_WAS: &str = "bde255e98d0c0325";

    /// A look that says a kind of notice is served the sum it had
    /// while the kind was summed (`sumWas`) beside the one it has now,
    /// so what was kept of it before is still held to be it. No other
    /// ask is served one, and a look that says otherwise is apart
    /// under both.
    #[test]
    fn a_look_that_says_a_kind_is_served_the_sum_it_had_too() {
        let served = |want: &Value| asks("SKIFF", want, (&PutOff::default(), 0));
        let kind = served(&read(Some("interest"), "The report"));
        assert_eq!(
            kind["sumWas"],
            json!(AS_IT_WAS),
            "a look that says a kind of notice isn't served the sum it had while the kind \
             was summed"
        );
        assert_eq!(
            kind["sum"],
            served(&read(None, "The report"))["sum"],
            "a look that says a kind of notice sums otherwise than the same look saying none"
        );
        let question = json!({"id": "question@2026-12-16T09:00:00.000Z", "kind": "question",
            "said": "Which tide?", "since": "2026-12-16T09:00:00.000Z"});
        let unkind = [read(None, "The report"), look(), question];
        assert_eq!(
            unkind.map(|want| served(&want)["sumWas"].clone()),
            [Value::Null, Value::Null, Value::Null],
            "whether an ask that says no kind of notice, a look to read, a look with \
             answers and a question in turn, is served no sum it had"
        );
        let other = served(&read(Some("interest"), "The report, again"));
        assert!(
            other["sum"] != kind["sum"]
                && other["sumWas"] != kind["sumWas"]
                && other["sumWas"] != kind["sum"]
                && other["sum"] != kind["sumWas"],
            "a look that says another title summed as the one before it, now or as it was"
        );
    }

    /// A look he put off before the kind left the sum is kept under
    /// the sum it had (`AS_IT_WAS`). Laid again it is still the one he
    /// put off, to its record and to its session's standing, and rings
    /// for nothing; one that says otherwise under its name is another
    /// ask, as ever.
    #[test]
    fn a_look_put_off_under_the_sum_it_had_is_still_put_off() {
        let want = read(Some("interest"), "The report");
        let known = asks("SKIFF", &want, (&PutOff::default(), 0))["known"]
            .as_str()
            .unwrap_or("none served")
            .to_owned();
        let mut put_off = PutOff::default();
        let _ = put_off.put(&known, AS_IT_WAS, 1_000);
        let held = |want: &Value| {
            let record = asks("SKIFF", want, (&put_off, 2_000));
            let session = json!({"standing": "running",
                "presence": {"addresses": ["SKIFF"], "wants": want}});
            (
                record["putOff"] == true,
                record["rings"] == true,
                put_off.holds_for(Session(&session), 2_000),
            )
        };
        assert_eq!(
            held(&want),
            (true, false, true),
            "whether a look put off under the sum it had with its kind is served put off, \
             rings, and holds its session put off"
        );
        assert_eq!(
            held(&read(Some("interest"), "The report, again")),
            (false, false, false),
            "whether a look that says another title, under the name of one he put off, is \
             served put off, rings, and holds its session put off"
        );
    }

    /// A gate raised for a guarded call, as a harness raises one, with
    /// the call it is for said (`act`) where `act` names one: where it
    /// `offers`, one that names its own two answers and says no whole
    /// question, as the two of 18 December did; and otherwise one
    /// whose row can't say its panel whole, which asks in every such
    /// gate's sentence and offers nothing.
    fn gate(act: Option<&str>, offers: bool) -> Value {
        let mut want = json!({"id": "approval@2026-12-18T19:44:00.000Z", "kind": "approval",
            "said": "A call waits: comment_post (\"issue\": \"TIDE-42\")",
            "since": "2026-12-18T19:44:00.000Z"});
        if offers {
            want["ask"] = json!({"choices": [{"value": "approve", "label": "Yes, run it"},
                {"value": "reject", "label": "No, don't run it"}], "raised": 3});
        } else {
            want["asked"] = json!(ANSWERED_AT_WINDOW);
        }
        if let Some(act) = act {
            want["act"] = json!(act);
        }
        want
    }

    /// What a gate whose panel its row can't say whole asks in words,
    /// the same of every such gate (the harness's `gateRow`, read at
    /// ca22c232, 2026-12-18).
    const ANSWERED_AT_WINDOW: &str = "This approval shows more than its row here can say \
        whole and as written, so it offers no choice here: answer it in its session's window.";

    /// When `gate` says it began, in milliseconds.
    const BEGAN: i64 = 1_797_623_040_000;

    /// The sums `gate` had while the daemon read no act of a want,
    /// offering nothing and offering its two answers: what the daemon
    /// at ca22c232 served of each, and so what a file written before
    /// the act was summed keeps.
    const BEFORE_ITS_ACT: [&str; 2] = ["285f73cf380366c8", "deb276a49df42c53"];

    /// Two calls of one tool that wrote two things in one place said
    /// one line and offered the same two answers, summed alike, and the
    /// second read as the first ringing again (two comments on one issue,
    /// 2026-12-18). A gate says the call it is for (`act`), summed
    /// after the rest, so two calls sum apart and the same call made
    /// again sums as it did. Such a gate is served the sum it had
    /// while that went unread (`sumWas`), so what was kept of it then
    /// is still held to be it. A gate that says none, or says for one
    /// what is no text, sums to the letter it did and is served no
    /// such sum; and a look that says a kind of notice and an act,
    /// which no harness raises, the sum it had before either moved it.
    #[test]
    fn a_gate_that_says_its_act_is_served_the_sum_it_had_too() {
        let served = |want: &Value| asks("SKIFF", want, (&PutOff::default(), 0));
        for (offers, before) in [false, true].into_iter().zip(BEFORE_ITS_ACT) {
            let (unsaid, one, other) = (
                served(&gate(None, offers)),
                served(&gate(Some("0a1b2c3d4e5f6a7b"), offers)),
                served(&gate(Some("7b6a5f4e3d2c1b0a"), offers)),
            );
            assert_eq!(
                (&unsaid["sum"], &unsaid["sumWas"]),
                (&json!(before), &Value::Null),
                "a gate that says no act, as (its sum, the sum it is served as having \
                 had), where whether it offers going ahead is {offers}"
            );
            let unread = [
                json!(""),
                json!(7),
                Value::Null,
                json!(["0a1b2c3d4e5f6a7b"]),
            ]
            .map(|act| served(&but(&gate(Some("x"), offers), "/act", act)));
            assert_eq!(
                unread
                    .iter()
                    .map(|one| (&one["sum"], &one["sumWas"]))
                    .collect::<Vec<_>>(),
                vec![(&json!(before), &Value::Null); 4],
                "a gate whose act is no text that says something, as (its sum, the sum \
                 it is served as having had), where whether it offers is {offers}"
            );
            assert_eq!(
                [&one["sumWas"], &other["sumWas"]],
                [&json!(before); 2],
                "the sum each of two gates that say an act is served as having had, \
                 where whether each offers going ahead is {offers}"
            );
            assert_eq!(
                (
                    one["sum"] == other["sum"],
                    one["sum"] == unsaid["sum"],
                    one["sum"] == served(&gate(Some("0a1b2c3d4e5f6a7b"), offers))["sum"],
                ),
                (false, false, true),
                "whether a gate that says an act sums as one for another call, as the \
                 same gate saying none, and as the same call asked again, where whether \
                 it offers going ahead is {offers}"
            );
        }
        let mut both = read(Some("interest"), "The report");
        both["act"] = json!("0a1b2c3d4e5f6a7b");
        assert_eq!(
            served(&both)["sumWas"],
            json!(AS_IT_WAS),
            "the sum a look that says a kind of notice and an act is served as having had"
        );
    }

    /// Whether `want`, said by SKIFF a second after he put off the ask
    /// `known` that summed as `under`, is (served put off, holding its
    /// session put off).
    fn put_off(known: &str, under: &str, want: &Value) -> (bool, bool) {
        let mut put_off = PutOff::default();
        let _ = put_off.put(known, under, 1_000);
        let record = asks("SKIFF", want, (&put_off, 2_000));
        let session = json!({"standing": "running",
            "presence": {"addresses": ["SKIFF"], "wants": want}});
        (
            record["putOff"] == true,
            put_off.holds_for(Session(&session), 2_000),
        )
    }

    /// His yes to the gate `first`, kept while its session was unheard,
    /// once that session says `anew` in its place, as (whether it was
    /// kept, the lines said of its loss, the answers to give).
    fn yes_kept(first: &Value, anew: &Value) -> (bool, usize, usize) {
        let record = |want: &Value| {
            let mut record = asks("SKIFF", want, (&PutOff::default(), 0));
            record["address"] = json!("SKIFF");
            record
        };
        let mut kept = Kept::default();
        let _ = kept.heard(&[record(first)], |_| Heard::Unheard, BEGAN);
        let _ = kept.heard(&[], |_| Heard::Unheard, BEGAN + 1);
        let yes = json!({"want": first["id"], "value": "approve"});
        let answered = kept.answered("SKIFF", &yes, BEGAN + 2);
        let lines = kept.heard(&[record(anew)], |_| Heard::Unheard, BEGAN + 3);
        (answered, lines.len(), kept.to_give(BEGAN + 3).len())
    }

    /// The name and the sum SKIFF's `want` is served under.
    fn named(want: &Value) -> (String, String) {
        let record = asks("SKIFF", want, (&PutOff::default(), 0));
        let said = |part: &str| record[part].as_str().unwrap_or("none served").to_owned();
        (said("known"), said("sum"))
    }

    /// A gate he put off or answered before the daemon summed the call
    /// it is for is kept under the sum it had (`BEFORE_ITS_ACT`). Said
    /// with its act it is still that gate: one that offers nothing,
    /// put off to its record and to its session's standing; and one
    /// that offers going ahead, given his yes kept while its session
    /// was unheard, with no line of a loss, where a yes of his is
    /// asked for once (his word, 2026-12-18). A gate worded otherwise
    /// is neither.
    #[test]
    fn a_gate_kept_before_its_act_was_summed_is_still_that_gate() {
        let acted = gate(Some("0a1b2c3d4e5f6a7b"), false);
        let (known, _) = named(&acted);
        let held = |want: &Value| put_off(&known, BEFORE_ITS_ACT[0], want);
        let mut worded = acted.clone();
        worded["said"] = json!("A call waits: comment_post (\"issue\": \"TIDE-43\")");
        assert_eq!(
            [held(&acted), held(&worded)],
            [(true, true), (false, false)],
            "whether a gate put off before its act was summed, then one worded otherwise \
             under its name, is (served put off, holding its session put off)"
        );

        let acted = gate(Some("0a1b2c3d4e5f6a7b"), true);
        let mut worded = acted.clone();
        worded["said"] = json!("A call waits: comment_post (\"issue\": \"TIDE-43\")");
        let given = |anew: &Value| yes_kept(&gate(None, true), anew);
        assert_eq!(
            [given(&acted), given(&worded)],
            [(true, 0, 1), (true, 1, 0)],
            "his yes to a gate, kept while its session was unheard, as (whether it was \
             kept, the lines said of its loss, the answers to give) once the gate is said \
             again with its act, then once a gate worded otherwise is said in its place"
        );
    }

    /// Every gate that says an act is served the sum every gate that
    /// reads alike had, so were what is kept of a gate kept under that
    /// one too, the next gate that reads alike would be taken for it
    /// and the act would tell nothing apart past the first. What is
    /// kept of a gate that says its act is kept under the sum with the
    /// act alone: a gate for another call that reads alike to the
    /// letter is not the one he put off, and is not given the yes kept
    /// for the first, whose loss is said; the same call said again is
    /// both.
    #[test]
    fn a_gate_kept_under_its_act_is_no_gate_for_another_call_that_reads_alike() {
        let [one, other] =
            ["0a1b2c3d4e5f6a7b", "7b6a5f4e3d2c1b0a"].map(|act| gate(Some(act), false));
        let (known, sum) = named(&one);
        assert_eq!(
            (
                named(&other).0 == known,
                put_off(&known, &sum, &one),
                put_off(&known, &sum, &other)
            ),
            (true, (true, true), (false, false)),
            "whether two gates that read alike for two calls are served under one name, \
             then whether the one he put off under its sum, and the other, is (served \
             put off, holding its session put off)"
        );
        let [one, other] =
            ["0a1b2c3d4e5f6a7b", "7b6a5f4e3d2c1b0a"].map(|act| gate(Some(act), true));
        assert_eq!(
            [yes_kept(&one, &one), yes_kept(&one, &other)],
            [(true, 0, 1), (true, 1, 0)],
            "his yes to a gate that says its act, kept while its session was unheard, as \
             (whether it was kept, the lines said of its loss, the answers to give) once \
             the same call is said again, then once another that reads alike is said in \
             its place"
        );
    }

    /// An object's keys are written out sorted, so two asks that say
    /// the same in another order sum alike. That rests on how
    /// `serde_json` is built here: were it built to keep the order a
    /// session wrote, an ask said again with its parts in another
    /// order would ring as new, and nothing said so (a council,
    /// 2026-12-12). Read from text, as a presence is.
    #[test]
    fn the_order_an_ask_s_parts_were_written_in_tells_nothing_apart() {
        let read = |text: &str| serde_json::from_str::<Value>(text).unwrap_or(Value::Null);
        let one = read(
            r#"{"kind": "approval", "said": "Allow it?", "ask": {"recommended": "yes",
                "choices": [{"value": "yes", "label": "Yes"}], "allowOther": false}}"#,
        );
        let other = read(
            r#"{"ask": {"allowOther": false, "choices": [{"label": "Yes", "value": "yes"}],
                "recommended": "yes"}, "said": "Allow it?", "kind": "approval"}"#,
        );
        assert_eq!(
            (sum_of(&one).len(), sum_of(&one) == sum_of(&other)),
            (16, true),
            "whether an ask sums, and sums as the same ask written in another order"
        );
    }

    /// A want that says no word and offers nothing summed by its kind
    /// alone, so every such want of a kind summed alike, and the shell,
    /// which holds an equal sum to show the very ask he put off, had
    /// the daemon quiet the next one too, whatever it was about (a
    /// council, 2026-12-12). It says no sum, and the shell goes by its
    /// name alone, as it did before there were sums.
    ///
    /// Nothing is what this daemon serves as nothing. Read as empty
    /// to the letter, a want of blanks, one whose line is no text, and
    /// one whose `ask` held a part but no answer to give were each
    /// served with no word and no answer, and still summed by their
    /// kind and those empty parts, alike (a later council, the same
    /// day). So were one whose words are letters of no width and one
    /// whose look says no title, each drawn with nothing on every
    /// surface; and no case held that an answer is one the daemon
    /// serves, which it does of a want that says when it began, nor
    /// that a line held back is words though it is served as none (a
    /// third council, that day).
    ///
    /// Nothing is also what the kit draws as nothing, which is more
    /// than letters of no width: braille's blank and the Hangul
    /// fillers take a cell and are no space to Unicode, and a bell or
    /// an escape is dropped before a word is drawn. The row and the
    /// drawer said such a want as nothing while it summed. And the
    /// look's rule was held by a title of one space alone, which the
    /// rule before it read as blank too, with no case for the look
    /// that says no title at all, nor for one titled by a number,
    /// which the shell's readers draw (a fourth council, that day).
    #[test]
    fn a_want_that_says_nothing_says_no_sum() {
        let since = "2026-12-12T09:00:00.000Z";
        let wordless = [
            json!({"kind": "approval", "since": since}),
            json!({"kind": "question", "said": "", "asked": "", "ask": {"raised": 2}}),
            json!({"kind": "question", "said": null, "ask": {}}),
            json!({"kind": "question", "said": "  ", "asked": "\n"}),
            json!({"kind": "question", "said": 7}),
            json!({"kind": "question", "since": since, "ask": {"choices": []}}),
            json!({"kind": "question",
                "ask": {"allowOther": true, "recommended": "", "look": {}}}),
            json!({"kind": "approval", "since": since,
                "ask": {"choices": [{"label": "Yes"}], "look": null}}),
            json!({"kind": "question", "said": "\u{200b} \u{feff}", "asked": "\u{2060}"}),
            json!({"kind": "approval", "since": since,
                "ask": {"look": {"kind": "file", "target": "/work/report.md",
                    "title": " ", "cut": true}}}),
            json!({"kind": "approval", "ask": {"choices": [{"value": "yes"}]}}),
            json!({"kind": "question", "said": "\u{2800}", "asked": "\u{115f} \u{3164}"}),
            json!({"kind": "question", "said": "\u{7}\u{1b}"}),
            json!({"kind": "approval", "since": since,
                "ask": {"look": {"kind": "file", "target": "/work/report.md",
                    "text": "One line."}}}),
            json!({"kind": "approval", "ask": {"look": {"kind": "file", "title": "\u{200b}"}}}),
            json!({"kind": "approval", "ask": {"look": {"kind": "file", "title": ["x"]}}}),
        ];
        let worded = [
            json!({"kind": "question", "said": "Which tide?"}),
            json!({"kind": "question", "asked": "Which tide?"}),
            json!({"kind": "approval", "since": since,
                "ask": {"choices": [{"value": "yes"}]}}),
            json!({"kind": "approval", "ask": {"look": {"kind": "file",
                "target": "/work/report.md", "title": "The report"}}}),
            json!({"kind": "question", "said": "{\"target\": 1}"}),
            json!({"kind": "approval", "ask": {"look": {"kind": "file", "title": 7}}}),
            json!({"kind": "approval", "ask": {"look": {"kind": "file", "title": true}}}),
        ];
        assert_eq!(
            (
                wordless.iter().map(sum_of).collect::<Vec<_>>(),
                worded
                    .iter()
                    .map(|want| sum_of(want).len())
                    .collect::<Vec<_>>()
            ),
            (vec![String::new(); 16], vec![16; 7]),
            "the sums of sixteen wants that say nothing, then how long those of seven that \
             say a line, a whole question, an answer to give, a look, a line held back or \
             a look titled by a number or by a truth"
        );
        assert_eq!(
            [
                "00000000000000a1",
                "sixteen letters!",
                "a1",
                "00000000000000A1",
                "00000000000000a1b",
                "",
                "000000000000000g",
                "000000000000000/",
                "000000000000000:",
                "000000000000000`"
            ]
            .map(super::is_sum),
            [
                true, false, false, false, false, false, false, false, false, false
            ],
            "whether each is a sum as one is written: sixteen hex digits in small \
             letters; sixteen letters that aren't; hex digits too few; one in a capital; \
             one digit too many; nothing; and sixteen that are hex but for one, the \
             letter past f, the mark before 0, the one past 9 and the one before a"
        );
        let payload = |target: u8| {
            let said = format!("{{\"target\": {target}}}");
            sum_of(&json!({"kind": "question", "said": said}))
        };
        assert_ne!(
            payload(1),
            payload(2),
            "two questions whose lines are held back and say other things sum apart"
        );
    }

    /// An ask the daemon holds back, a payload or one past the most it
    /// reads, is served with none of its words, and the shell could
    /// weigh nothing of it, so it held such an ask raised anew to be no
    /// ask it was shown. The sum is of what the session wrote, held
    /// back or not, and says none of it.
    #[test]
    fn an_ask_held_back_is_summed_by_what_its_session_wrote() {
        let held = |asked: &str| {
            json!({"kind": "approval", "said": "Allow it?", "asked": asked,
                "since": "2026-12-12T09:00:00.000Z",
                "ask": {"choices": [{"value": "yes", "label": "Yes"}]}})
        };
        // A payload most often comes as the line alone: the harness's
        // reader drops a whole question that says no more than its
        // line. Summed by the line as served, "" where held back, two
        // such asks summed alike (a council, 2026-12-12).
        let lined = |said: &str| {
            json!({"kind": "approval", "said": said, "since": "2026-12-12T09:00:00.000Z",
                "ask": {"choices": [{"value": "yes", "label": "Yes"}]}})
        };
        let line = asks("SKIFF", &lined("{\"target\": 1}"), (&PutOff::default(), 0));
        assert_eq!(
            (
                line["said"].as_str(),
                sum_of(&lined("{\"target\": 1}")) == sum_of(&lined("{\"target\": 2}"))
            ),
            (Some(""), false),
            "a payload for a line is held back, and whether two such sum alike"
        );
        let (one, other) = (held("{\"target\": 1}"), held("{\"target\": 2}"));
        let record = asks("SKIFF", &one, (&PutOff::default(), 0));
        assert_eq!(
            (record["withheld"].as_bool(), record["whole"].as_str()),
            (Some(true), Some("")),
            "a payload is held back, as the cases over it need"
        );
        assert_eq!(
            (
                sum_of(&one) == sum_of(&held("{\"target\": 1}")),
                sum_of(&one) == sum_of(&other)
            ),
            (true, false),
            "whether two asks held back sum alike: the same payload, then another"
        );
        assert!(
            !record.to_string().contains("target"),
            "a held-back ask's record says none of its letters: {record}"
        );
    }
}
