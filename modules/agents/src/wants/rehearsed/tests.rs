//! Cases of what a rehearsal asks: its record, what the journal says
//! of it and who may answer it. Those of the keep it is kept by are
//! in `tests/keep.rs`, and those of whose an answer is beside an ask
//! of the person's in `tests/whose.rs`.

use serde_json::json;

use super::*;
use crate::joels::JoelCan;

mod keep;
mod whose;
pub(crate) use keep::answered_parked;

/// Noon on 18 December, as a want says its start and in milliseconds.
const AT: &str = "2026-12-18T12:00:00.000Z";
const NOON: i64 = 1_797_595_200_000;

/// How every line of a rehearsal's ends.
const ENDS: &str = "; proved to the daemon's serving; the drawing and the bell by real asks";

/// A question offering one answer, bearing the word where `marked`.
fn question(marked: bool) -> Value {
    let mut wants = json!({"kind": "question", "said": "Which tide?", "since": AT,
        "ask": {"choices": [{"value": "ebb", "label": "Ebb"}]}});
    if marked {
        wants[WORD] = json!(true);
    }
    wants
}

/// The node's row of a running session at `address` that leads with
/// `wants`, its row saying the word where `started`.
fn row(address: &str, wants: &Value, started: bool) -> Value {
    let mut row = json!({"key": format!("session:{address}"), "standing": "running",
        "presence": {"addresses": [address], "wants": wants}});
    if started {
        row[WORD] = json!(true);
    }
    row
}

/// What the making makes of `rows`: what rehearsals ask, and what the
/// person is asked.
fn made_of(rows: &[Value]) -> (Vec<Value>, Vec<Value>) {
    let sessions: Vec<Session> = rows.iter().map(Session).collect();
    let his = super::super::records(&sessions, &JoelCan::default(), (&PutOff::default(), 0));
    (records(&sessions, 0), his)
}

/// SKIFF's ask as a rehearsal's record, as the making makes it.
fn skiffs() -> Value {
    let (made, _) = made_of(&[row("SKIFF", &question(true), true)]);
    made.into_iter().next().expect("a rehearsal's record")
}

/// `record` as it stands once its session is unheard.
fn unheard(mut record: Value) -> Value {
    record["unheard"] = json!(true);
    record["rings"] = json!(false);
    record
}

/// The asks held once rehearsals ask `records` at noon and the person
/// is asked nothing.
fn holding(records: &[Value]) -> Asks {
    let held = Asks::default();
    let _ = held.theirs.hold_rehearsed(records.iter(), &[], NOON);
    held
}

/// A hand, as each proof says of its connection: none of the three.
fn a_hands() -> [Result<(), String>; 3] {
    [asker::REFUSED, asker::NOT_THE_SITES, asker::UNPROVED].map(|none| Err(none.to_owned()))
}

/// A rehearsal's ask is a record of its own kind and key that bears
/// the word, and the person is asked nothing by its session: served
/// as a want, it stood on his list for 58 seconds (2026-12-17). A
/// session whose words disagree is his whole, by a record that bears
/// no word, so what drops a want bearing the word drops none of his.
#[test]
fn what_a_rehearsal_asks_is_a_record_of_its_own_and_none_of_the_persons() {
    let rows = [
        row("SKIFF", &question(true), true),
        row("DORY", &question(false), false),
        row("KELP", &question(false), true),
        row("WRACK", &question(true), false),
    ];
    let (rehearsed, his) = made_of(&rows);
    let said = |records: &[Value]| -> Vec<(String, String, Value)> {
        let said = |one: &Value| {
            let text = |field: &str| one[field].as_str().unwrap_or("").to_owned();
            (text("key"), text("kind"), one[WORD].clone())
        };
        records.iter().map(said).collect()
    };
    assert_eq!(
        said(&rehearsed),
        [(
            "rehearsal-want:agents:SKIFF".to_owned(),
            KIND.to_owned(),
            json!(true)
        )],
        "a rehearsal's ask isn't one record of its kind, keyed by it and bearing the word"
    );
    let wants = |address: &str| {
        (
            format!("want:agents:{address}"),
            "want".to_owned(),
            Value::Null,
        )
    };
    assert_eq!(
        said(&his),
        [wants("DORY"), wants("KELP"), wants("WRACK")],
        "a rehearsal's ask is made a want of his, a disagreement isn't, or a want bears the word"
    );
    assert_eq!(
        (
            &rehearsed[0]["wants"],
            &rehearsed[0]["since"],
            &rehearsed[0]["address"]
        ),
        (&json!("question"), &json!(AT), &json!("SKIFF")),
        "a rehearsal's record isn't made as a want's is"
    );
    assert_eq!(KIND, "rehearsal-want");
    assert_eq!(FILE, "wants-rehearsed.json");
}

/// Of the records served, only a rehearsal's are held as what
/// rehearsals ask, and only his as what he is asked: an answer finds
/// its ask in one or the other, and the journal's line of a want that
/// reached here, which the counts of his day read, is said of none of
/// a rehearsal's. One that leaves says whether a hand's answer is held.
#[test]
fn what_rehearsals_ask_is_held_apart_from_what_the_person_is_asked() {
    let rows = [
        row("SKIFF", &question(true), true),
        row("DORY", &question(false), false),
    ];
    let (rehearsed, his) = made_of(&rows);
    let known = rehearsed[0]["known"]
        .as_str()
        .expect("who it is")
        .to_owned();
    let served: Vec<Value> = rehearsed.into_iter().chain(his).collect();
    let (theirs, own) = (Wants::default(), Wants::default());
    let came = theirs.hold_rehearsed(served.iter(), &[], NOON);
    let reached = own.hold(served.iter(), NOON);
    assert_eq!(
        (came.len(), reached.len()),
        (1, 1),
        "as (lines of a rehearsal's ask that came, lines of a want of his that reached here)"
    );
    assert!(
        came[0].starts_with("agents: a rehearsal's want of SKIFF arrived: ")
            && reached[0].starts_with("agents: a want of DORY (question) reached here"),
        "{came:?} {reached:?}"
    );
    assert_eq!(
        ["SKIFF", "DORY"].map(|at| (theirs.asks_under(at), own.asks_under(at))),
        [(true, false), (false, true)],
        "as (held as a rehearsal's, held as his), of the rehearsal's and of his"
    );
    let left = theirs.hold_rehearsed(std::iter::empty(), &[known], NOON + 1);
    assert!(
        left.len() == 1 && left[0].contains("is served no more, an answer to it held: "),
        "{left:?}"
    );
    assert!(!theirs.asks_under("SKIFF"), "one served no more is held on");
}

/// The journal says what a rehearsal's ask would serve in the daemon's
/// own words, the bell's among them: that it rings, or which of the
/// four reasons it has not to.
#[test]
fn what_a_rehearsals_ask_would_serve_is_said_with_the_daemons_word_on_the_bell() {
    let record = json!({"address": "SKIFF", "wants": "question", "since": AT, "rings": true,
        "answers": {"choices": [{"value": "ebb"}, {"value": "flood"}], "own": true},
        "also": []});
    assert_eq!(
        would_serve(&record),
        "(question) since 2026-12-18T12:00:00.000Z, offering 2 answers and taking the \
         person's words, its session heard, not put off; the bell: rings"
    );
    let offers = |choices: usize, own: bool| {
        let mut record = record.clone();
        record["answers"]["choices"] = json!(vec![json!({"value": "ebb"}); choices]);
        record["answers"]["own"] = json!(own);
        let said = would_serve(&record);
        said.split(", ").nth(1).unwrap_or("").to_owned()
    };
    assert_eq!(
        [
            offers(0, true),
            offers(0, false),
            offers(1, false),
            offers(1, true),
            offers(3, false)
        ],
        [
            "taking the person's words",
            "offering no answer",
            "offering 1 answer",
            "offering 1 answer and taking the person's words",
            "offering 3 answers"
        ]
    );
    let mut blocked = json!({"address": "SKIFF", "wants": "blocked", "since": "a\nb",
        "rings": false, "also": [{}, {}]});
    assert_eq!(
        would_serve(&blocked),
        "(blocked) since a b, offering no answer, its session heard, not put off, 2 more \
         beside it; the bell: no ring, a run that ended blocked ringing for nothing",
        "a start on two lines wasn't said on one, or what stands beside it wasn't counted"
    );
    blocked["wants"] = json!("Not A Kind\nagents: a want of");
    assert!(
        would_serve(&blocked).starts_with("(a want) since"),
        "a kind that is no short plain word was said as its session wrote it"
    );
    let bells = |fields: Value| {
        let mut record = record.clone();
        record["rings"] = json!(false);
        for (field, value) in fields.as_object().into_iter().flatten() {
            record[field] = value.clone();
        }
        bell(&record)
    };
    assert_eq!(
        [
            bell(&record),
            bells(json!({"putOff": true, "unheard": true})),
            bells(json!({"unheard": true})),
            bells(json!({})),
            bells(json!({"wants": "blocked"})),
        ],
        [
            "rings",
            "no ring, being put off",
            "no ring, its session being unheard",
            "no ring, having rung before",
            "no ring, a run that ended blocked ringing for nothing"
        ]
    );
    let mut off = record.clone();
    off["putOff"] = json!(true);
    off["unheard"] = json!(true);
    assert!(
        would_serve(&off).contains(", its session unheard, put off; the bell: "),
        "an ask put off whose session is unheard wasn't said so: {}",
        would_serve(&off)
    );
}

/// The journal says a rehearsal's ask as it comes, each time what it
/// would serve changes, saying whether its start was kept or moved,
/// and as it leaves, saying whether an answer to it is held; and
/// nothing where only its words moved. No line opens as a line of the
/// person's day does.
#[test]
fn the_journal_says_a_rehearsals_ask_as_it_comes_changes_and_leaves() {
    let heard = "(question) since 2026-12-18T12:00:00.000Z, offering 1 answer, its session \
                 heard, not put off; the bell: rings";
    let silent = "(question) since 2026-12-18T12:00:00.000Z, offering 1 answer, its session \
                  unheard, not put off; the bell: no ring, its session being unheard";
    let mut said = Said::default();
    let record = skiffs();
    let came = moved(&mut said, (&[], std::slice::from_ref(&record)), &[], NOON);
    assert_eq!(
        came,
        [format!(
            "agents: a rehearsal's want of SKIFF arrived: it would serve as {heard}{ENDS}"
        )]
    );
    let mut reworded = record.clone();
    reworded["said"] = json!("Which tide, then?");
    let same = (
        std::slice::from_ref(&record),
        std::slice::from_ref(&reworded),
    );
    assert_eq!(
        moved(&mut said, same, &[], NOON),
        Vec::<String>::new(),
        "a line was said though nothing it would serve changed"
    );
    let gone = unheard(record.clone());
    let went = (std::slice::from_ref(&record), std::slice::from_ref(&gone));
    assert_eq!(
        moved(&mut said, went, &[], NOON),
        [format!(
            "agents: a rehearsal's want of SKIFF changed, its since kept: it would serve as \
             {silent}, where it served as {heard}{ENDS}"
        )]
    );
    let mut anew = record.clone();
    anew["since"] = json!("2026-12-18T12:05:00.000Z");
    let back = (std::slice::from_ref(&gone), std::slice::from_ref(&anew));
    assert_eq!(
        moved(&mut said, back, &[], NOON),
        [format!(
            "agents: a rehearsal's want of SKIFF changed, its since moved from \
             2026-12-18T12:00:00.000Z: it would serve as {}, where it served as {silent}{ENDS}",
            heard.replace("12:00:00", "12:05:00")
        )]
    );
    let known = record["known"].as_str().expect("who it is").to_owned();
    let left = |answered: &[String]| {
        let mut said = Said::default();
        moved(
            &mut said,
            (std::slice::from_ref(&record), &[]),
            answered,
            NOON,
        )
    };
    assert_eq!(
        [left(&[]), left(&["another".to_owned()]), left(&[known])].concat(),
        [
            "no answer to it held",
            "no answer to it held",
            "an answer to it held"
        ]
        .map(|answer| {
            format!(
                "agents: a rehearsal's want of SKIFF is served no more, {answer}: it served \
                 as {heard}{ENDS}"
            )
        })
    );
    let nameless = json!({"address": "", "wants": "question", "since": AT});
    let lines = moved(&mut said, (&[], std::slice::from_ref(&nameless)), &[], NOON);
    assert!(
        lines[0].starts_with("agents: a rehearsal's want of a session of no address arrived: "),
        "{lines:?}"
    );
}

/// A session is given as many lines of its rehearsal an hour as one of
/// its asks of him, then told of once, in a rehearsal's words, and
/// given lines again once the hour has turned: a presence can fill the
/// journal by no ask.
#[test]
fn a_rehearsals_lines_are_bounded_an_hour_as_the_persons_are() {
    let mut said = Said::default();
    let (heard, silent) = (skiffs(), unheard(skiffs()));
    let turn = |said: &mut Said, round: usize, at: i64| {
        let (before, held) = if round.is_multiple_of(2) {
            (&heard, &silent)
        } else {
            (&silent, &heard)
        };
        let on = (std::slice::from_ref(before), std::slice::from_ref(held));
        moved(said, on, &[], at)
    };
    let lines: Vec<String> = (0..40)
        .flat_map(|round| turn(&mut said, round, NOON))
        .collect();
    assert_eq!(
        lines.len(),
        33,
        "32 lines an hour and the one that says no more"
    );
    assert_eq!(
        lines[32],
        format!(
            "agents: of a rehearsal's want, the person read as its hand: says no more this \
             hour of wants of SKIFF reaching here, 32 said{ENDS}"
        )
    );
    assert_eq!(
        turn(&mut said, 0, NOON + SAID_FOR_MS - 1),
        Vec::<String>::new(),
        "a line was given within the hour"
    );
    assert_eq!(
        turn(&mut said, 0, NOON + SAID_FOR_MS).len(),
        1,
        "no line was given once the hour had turned"
    );
    let mut all = Said {
        all: (NOON - SAID_FOR_MS, 600),
        ..Said::default()
    };
    assert_eq!(
        turn(&mut all, 0, NOON).len(),
        1,
        "the hour of every session's lines didn't turn"
    );
}

/// A choice that bids of a post in the person's name is refused a
/// rehearsal, and the node is never asked to keep the bidding: nothing
/// a rehearsal does is done in his name. His own bids go on as ever.
#[test]
fn a_rehearsals_answer_bids_nothing_in_the_persons_name() {
    let bid = Ok(json!({"post": "approve"}));
    assert_eq!(unbid(Some(&bid)), None, "his own bid was refused");
    assert_eq!(
        rehearsal::during(|| unbid(None)),
        None,
        "a rehearsal's answer that bids nothing was refused"
    );
    assert_eq!(
        rehearsal::during(|| unbid(Some(&bid))),
        Some(
            json!({"error": {"code": "refused", "message": "a rehearsal's answer bids \
            nothing of a post in the person's name, so it wasn't sent: answer it with a \
            choice that posts nothing"}})
        )
    );
}

/// Only what all three proofs say is none of his surfaces is a hand:
/// one a proof takes for its surface is that surface, and one a proof
/// couldn't tell is no hand either, said with why.
#[test]
fn a_hand_is_what_every_proof_says_is_no_surface_of_the_persons() {
    assert_eq!(a_hand(a_hands()), Ok(()));
    let but = |at: usize, proved: Result<(), String>| {
        let mut proofs = a_hands();
        proofs[at] = proved;
        a_hand(proofs)
    };
    assert_eq!(
        [but(0, Ok(())), but(1, Ok(())), but(2, Ok(()))],
        ["the launcher", "a page", "a portal"].map(|one| Err(format!("this came from {one}")))
    );
    let untold = "its sender couldn't be shown to be none of the person's surfaces";
    assert_eq!(
        [
            but(0, Err("no peer \"told\"".to_owned())),
            but(1, Err(asker::REFUSED.to_owned())),
            but(2, Err(asker::NOT_THE_SITES.to_owned())),
        ],
        [
            Err(format!("{untold} (no peer 'told')")),
            Err(format!("{untold} ({})", asker::REFUSED)),
            Err(format!("{untold} ({})", asker::NOT_THE_SITES)),
        ],
        "a proof's own no, said by another proof, passed for a hand"
    );
}

/// An answer is the rehearsals' to take only where it is an answer to
/// a session a rehearsal's ask is held under: any other ask, and an
/// answer to any other session, is the person's road's, and no proof
/// is asked of its connection.
#[test]
fn only_an_answer_to_a_rehearsals_ask_is_taken_as_one() {
    let held = holding(&[skiffs()]);
    let (told, heard) = mpsc::channel();
    let unasked = || -> [Result<(), String>; 3] { panic!("a proof was asked of its connection") };
    let on = (None, &told, 0);
    for said in [
        json!({"ask": "steer", "address": "SKIFF", "value": "ebb"}),
        json!({"ask": "answer", "address": "DORY", "value": "ebb"}),
        json!({"ask": "answer", "address": "not an address", "value": "ebb"}),
        json!({"ask": "answer", "value": "ebb"}),
    ] {
        assert!(
            answered(&held, &said, on, unasked).is_none(),
            "taken as an answer to a rehearsal's ask: {said}"
        );
    }
    assert!(
        answered(
            &holding(&[]),
            &json!({"ask": "answer", "address": "SKIFF"}),
            on,
            unasked
        )
        .is_none(),
        "an answer was taken though no rehearsal's ask is held"
    );
    assert!(
        heard.try_iter().next().is_none(),
        "the loop was told of one"
    );
    assert_eq!(
        (
            held.theirs.asks_under("SKIFF"),
            held.theirs.asks_under("DORY")
        ),
        (true, false),
        "as (a rehearsal's ask is held of SKIFF, one is held of DORY)"
    );
}

/// An answer to a rehearsal's ask from the launcher, a page or a
/// portal is refused, and from a sender no proof could tell: the
/// keys he presses answer what he is asked, and a rehearsal's ask is
/// none of it. Nothing is kept or steered, and the journal says it.
#[test]
fn an_answer_to_a_rehearsals_ask_from_a_surface_of_the_persons_is_refused() {
    let held = holding(&[unheard(skiffs())]);
    let said = json!({"ask": "answer", "address": "skiff", "value": "ebb"});
    let surfaces = ["the launcher", "a page", "a portal"];
    for (at, surface) in surfaces.into_iter().enumerate() {
        let (told, heard) = mpsc::channel();
        let by = || {
            let mut proofs = a_hands();
            proofs[at] = Ok(());
            proofs
        };
        let answer = answered(&held, &said, (None, &told, 0), by);
        let why = format!("this came from {surface}");
        assert_eq!(
            answer,
            Some((
                json!({"error": {"code": "refused", "message": format!(
                    "a rehearsal's want is answered by a hand alone, and {why}, so it \
                     wasn't sent: answer it from a program that is no launcher, page or \
                     portal of the person's")}}),
                vec![format!(
                    "agents: a rehearsal's want of SKIFF was answered and refused: {why}{ENDS}"
                )]
            ))
        );
        assert!(
            heard.try_iter().next().is_none(),
            "the loop was told of an answer from {surface}"
        );
    }
}

/// A hand's answer to a rehearsal's ask whose session is unheard is
/// kept as the person's own is, and the loop is told to keep it as a
/// rehearsal's, so the keep of his asks never takes it; the journal
/// says a hand answered, no key of his, and from when it is kept.
#[test]
fn a_hands_answer_to_an_unheard_rehearsal_is_kept_as_a_rehearsals() {
    let held = holding(&[unheard(skiffs())]);
    let said = json!({"ask": "answer", "address": "SKIFF", "value": "ebb"});
    let (told, heard) = mpsc::channel();
    let now = u128::try_from(NOON).expect("a time");
    let answer = answered(&held, &said, (None, &told, now), a_hands);
    assert_eq!(
        answer,
        Some((
            json!({"kept": "SKIFF"}),
            vec![format!(
                "agents: a rehearsal's want of SKIFF was answered by a hand, no key of the \
                 person's: its answer is kept for its session from \
                 2026-12-18T12:00:00.000Z{ENDS}"
            )]
        ))
    );
    let told: Vec<Heard> = heard.try_iter().collect();
    let kept = told.iter().find_map(|one| match one {
        Heard::Rehearsed(inner) => match &**inner {
            Heard::KeptAnswer(address, answer, at) => Some((address.clone(), answer.clone(), *at)),
            _ => None,
        },
        _ => None,
    });
    let want = format!("question@{AT}");
    assert_eq!(
        kept,
        Some((
            "SKIFF".to_owned(),
            json!({"want": want, "value": "ebb"}),
            NOON
        )),
        "the loop wasn't told to keep it as a rehearsal's: {} told",
        told.len()
    );
    assert!(
        !told.iter().any(|one| matches!(one, Heard::KeptAnswer(..))),
        "the loop was told to keep it as the person's"
    );
    assert!(!rehearsal::on(), "the weighing outlived the answer");
}

/// A hand's answer that its ask refuses, here one that picks a choice
/// its ask doesn't offer on a machine that runs no node, is answered
/// as the person's is, and the journal says what it was refused for.
#[test]
fn a_hands_answer_that_is_refused_says_why_in_the_journal() {
    let held = holding(&[skiffs()]);
    let said = json!({"ask": "answer", "address": "SKIFF", "value": "ebb"});
    let (told, _heard) = mpsc::channel();
    let (answer, lines) = answered(&held, &said, (None, &told, 0), a_hands).expect("an answer");
    assert_eq!(answer["error"]["code"], "unsteered", "{answer}");
    assert_eq!(
        lines,
        [format!(
            "agents: a rehearsal's want of SKIFF was answered by a hand, no key of the \
             person's: it was refused: this machine runs no node to steer it through{ENDS}"
        )]
    );
}
