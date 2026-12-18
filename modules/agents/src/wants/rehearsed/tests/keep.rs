//! Cases of the keep of what rehearsals ask: when it is weighed, the
//! disagreements it says, its standing in for the person's keep and
//! what its file gives back.

use serde_json::json;

use super::super::*;
use super::{AT, NOON, question, row, skiffs};
use crate::wants::kept::Heard as Stands;

/// The rehearsals' keep is weighed only where a session, running or
/// parked, asks as a rehearsal or an ask is kept still, so a daemon no
/// rehearsal reaches spends nothing on it; and each disagreement is
/// said once while the daemon runs, however often it is found.
#[test]
fn the_rehearsals_keep_is_weighed_only_while_a_rehearsal_asks() {
    let mut rehearsals = Rehearsals::default();
    let rows = |rows: &[Value]| rows.to_vec();
    let weighed =
        |rehearsals: &mut Rehearsals, rows: &[Value]| rehearsals.weighed(rows.iter().map(Session));
    let his = rows(&[row("DORY", &question(false), false)]);
    assert_eq!(weighed(&mut rehearsals, &his), (false, vec![]));
    assert!(
        !rehearsals.weighs(his.iter().map(Session)),
        "the keep is weighed with no rehearsal asking and none kept"
    );
    let marked = row("SKIFF", &question(true), true);
    assert_eq!(
        weighed(&mut rehearsals, std::slice::from_ref(&marked)),
        (true, vec![])
    );
    assert!(
        rehearsals.weighs(std::iter::once(Session(&marked))),
        "the keep isn't weighed while a rehearsal asks"
    );
    let mut parked = marked.clone();
    parked["standing"] = json!("parked");
    assert!(
        weighed(&mut rehearsals, &[parked]).0,
        "a parked rehearsal isn't weighed"
    );
    let mut closed = marked;
    closed["standing"] = json!("closed");
    assert!(
        !weighed(&mut rehearsals, &[closed]).0,
        "one closed is weighed"
    );

    let faulted = rows(&[
        row("KELP", &question(false), true),
        row("WRACK", &question(true), false),
        row(
            "TERN",
            &json!({"kind": "approval", "rehearsal": true}),
            true,
        ),
    ]);
    let said = |address: &str, why: &str| {
        format!(
            "agents: a disagreement over a rehearsal: what {address} asks is served as any \
             want, since {why}"
        )
    };
    assert_eq!(
        weighed(&mut rehearsals, &faulted),
        (
            false,
            vec![
                said("KELP", "its start says so and a want of its own does not"),
                said("WRACK", "a want of its own says so and its start does not"),
                said(
                    "TERN",
                    "its start and its want say so of what no rehearsal may ask"
                ),
            ]
        )
    );
    assert_eq!(
        weighed(&mut rehearsals, &faulted),
        (false, vec![]),
        "a disagreement was said twice"
    );
    let mut closed = faulted[0].clone();
    closed["presence"]["addresses"] = json!(["GULL"]);
    closed["standing"] = json!("closed");
    assert_eq!(
        weighed(&mut rehearsals, &[closed]),
        (false, vec![]),
        "a closed session's disagreement was said"
    );
}

/// No more than 64 disagreements are said while the daemon runs, then
/// once that no more are: a fleet of sessions named anew can't fill
/// the journal with them.
#[test]
fn disagreements_over_a_rehearsal_are_said_64_times_at_most() {
    let mut rehearsals = Rehearsals::default();
    let lines: Vec<String> = (0..70)
        .filter_map(|at| rehearsals.faulted(&format!("S{at}"), Fault::WantSilent))
        .collect();
    assert_eq!(lines.len(), 65, "64 and the line that says no more");
    assert!(
        lines[63].contains("what S63 asks is served as any want"),
        "{}",
        lines[63]
    );
    assert_eq!(
        lines[64],
        "agents: says no more disagreements over a rehearsal while it runs, 64 said"
    );
    assert_eq!(
        rehearsals.faulted("S0", Fault::RowSilent),
        None,
        "one was said past the most"
    );
}

/// The rehearsals' keep stands in the place of the person's for a
/// turn and is put back by the same call, with who asked each; what
/// it keeps is served of an unheard session bearing its kind and the
/// word, is due when the keep says, and is weighed while it stands.
#[test]
fn the_rehearsals_keep_stands_in_for_the_persons_and_goes_back() {
    let mut rehearsals = Rehearsals::default();
    let mut kept = Kept::default();
    let mut askers = HashMap::new();
    let _ = askers.insert("DORY".to_owned(), vec!["session:dory".to_owned()]);
    let record = skiffs();

    rehearsals.stand_in(&mut kept, &mut askers);
    assert!(
        askers.is_empty(),
        "who asked him stood on in the rehearsals' turn"
    );
    let _ = kept.heard(std::slice::from_ref(&record), |_| Stands::Unheard, NOON);
    let _ = kept.heard(&[], |_| Stands::Unheard, NOON + 1);
    let _ = askers.insert("SKIFF".to_owned(), vec!["session:skiff".to_owned()]);
    rehearsals.stand_in(&mut kept, &mut askers);

    assert_eq!(
        kept.records().count(),
        0,
        "a rehearsal's ask stood on in his keep"
    );
    assert_eq!(askers.keys().collect::<Vec<_>>(), ["DORY"]);
    assert_eq!(
        rehearsals.answered(),
        Vec::<String>::new(),
        "an answer is named unanswered"
    );
    assert_eq!(
        rehearsals.wait(NOON + 2),
        None,
        "an ask with no answer is due"
    );
    let served = rehearsals.served(Vec::new());
    assert_eq!(
        served
            .iter()
            .map(|one| (&one["key"], &one["kind"], &one[WORD], &one["unheard"]))
            .collect::<Vec<_>>(),
        [(
            &json!("rehearsal-want:agents:SKIFF"),
            &json!(KIND),
            &json!(true),
            &json!(true)
        )],
        "a rehearsal's ask whose session is unheard isn't served as one"
    );
    let again = rehearsals.served(vec![record.clone()]);
    assert_eq!(
        again.iter().map(|one| &one["unheard"]).collect::<Vec<_>>(),
        [&Value::Null],
        "one said again isn't served as its session makes it"
    );

    rehearsals.stand_in(&mut kept, &mut askers);
    let want = format!("question@{AT}");
    let answer = json!({"want": want, "value": "ebb"});
    assert!(
        kept.answered("SKIFF", &answer, NOON + 2),
        "a hand's answer wasn't kept"
    );
    rehearsals.stand_in(&mut kept, &mut askers);
    assert_eq!(
        rehearsals.served(Vec::new()),
        Vec::<Value>::new(),
        "an ask a hand answered whole is served on"
    );
    assert_eq!(
        rehearsals.answered(),
        [record["known"].as_str().expect("who it is")],
        "the ask a hand answered isn't named"
    );
    assert!(
        rehearsals.weighed(std::iter::empty()).0,
        "a keep that holds an ask isn't weighed"
    );
    assert_eq!(
        rehearsals.to_give(NOON + 2),
        Vec::new(),
        "an unheard session is handed one"
    );

    rehearsals.stand_in(&mut kept, &mut askers);
    let _ = kept.heard(std::slice::from_ref(&record), |_| Stands::Without, NOON + 3);
    rehearsals.stand_in(&mut kept, &mut askers);
    let given: Vec<String> = rehearsals
        .to_give(NOON + 3)
        .into_iter()
        .map(|give| give.address)
        .collect();
    assert_eq!(
        given,
        ["SKIFF"],
        "a hand's answer isn't handed once its session asks again"
    );
    assert_eq!(
        (
            answered_parked().wait(NOON + 2_000),
            Rehearsals::default().wait(NOON)
        ),
        (Some(Duration::ZERO), None),
        "a hand's answer to a parked rehearsal isn't due at once, or an empty keep is due"
    );
}

/// The rehearsals' keep once a hand answered, at two seconds past
/// noon, SKIFF's ask held through a park: an answer due the node at
/// once, as his own is.
pub(crate) fn answered_parked() -> Rehearsals {
    let mut rehearsals = Rehearsals::default();
    let (mut kept, mut askers) = (Kept::default(), HashMap::new());
    rehearsals.stand_in(&mut kept, &mut askers);
    let _ = kept.heard(&[skiffs()], |_| Stands::Without, NOON);
    let _ = kept.heard(&[], |_| Stands::Holding { parked: true }, NOON + 1_000);
    let answer = json!({"want": format!("question@{AT}"), "value": "ebb"});
    assert!(
        kept.answered("SKIFF", &answer, NOON + 2_000),
        "a hand's answer wasn't kept"
    );
    rehearsals.stand_in(&mut kept, &mut askers);
    rehearsals
}

/// What the rehearsals' file keeps is read as a keep apart: each ask
/// stands again, and nothing beside the file is read for it.
#[test]
fn the_rehearsals_file_is_read_as_a_keep_apart() {
    let named = format!("agents-rehearsed-read-{}", std::process::id());
    let folder = std::env::temp_dir().join(named);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the case");
    let path = folder.join(FILE);
    let mut kept = Kept::read_apart(&path).0;
    let _ = kept.heard(&[skiffs()], |_| Stands::Unheard, NOON);
    let _ = kept.heard(&[], |_| Stands::Unheard, NOON + 1);
    kept.write(&path).expect("the file written");

    let read = Rehearsals::read(&path);
    let keys: Vec<Value> = read
        .served(Vec::new())
        .iter()
        .map(|one| one["key"].clone())
        .collect();
    assert_eq!(keys, [json!("rehearsal-want:agents:SKIFF")]);
    let none = Rehearsals::read(&folder.join("none.json"));
    assert_eq!(none.served(Vec::new()), Vec::<Value>::new());
    assert!(!rehearsal::on(), "the weighing outlived the reading");
    let _ = std::fs::remove_dir_all(&folder);
}
