//! Cases of whose an answer is where an ask of the person's stands
//! under the address a rehearsal's is held under: sessions of one
//! hypha share an address, and no answer of his is refused or taken
//! for a rehearsal standing beside it.

use super::*;

/// An hour before noon, as a want of his says its start.
const EARLIER: &str = "2026-12-18T11:00:00.000Z";

/// What he is asked at SKIFF's address by a session that is no
/// rehearsal, as the making makes it of a question begun at `since`.
fn his_since(since: &str) -> Value {
    let mut wants = question(false);
    wants["since"] = json!(since);
    let (_, his) = made_of(&[row("SKIFF", &wants, false)]);
    his.into_iter().next().expect("a want of his")
}

/// The asks held once rehearsals ask `theirs` and he is asked `his`.
fn standing(theirs: &[Value], his: &[Value]) -> Asks {
    let asks = Asks::default();
    let _ = asks.theirs.hold_rehearsed(theirs.iter(), &[], NOON);
    let _ = asks.his.hold(his.iter(), NOON);
    asks
}

/// An answer to SKIFF that names `want`, none where it is None.
fn naming(want: Option<&str>) -> Value {
    let mut said = json!({"ask": "answer", "address": "SKIFF", "value": "ebb"});
    if let Some(want) = want {
        said["want"] = json!(want);
    }
    said
}

/// No proof is asked of an answer that is his to take.
fn unasked() -> [Result<(), String>; 3] {
    panic!("a proof was asked of its connection")
}

/// Whether `asks` take the answer `said` from a hand as a rehearsal's.
fn taken(asks: &Asks, said: &Value) -> bool {
    let (told, _heard) = mpsc::channel();
    answered(asks, said, (None, &told, 0), a_hands).is_some()
}

/// With an ask of his and a rehearsal's under one address, an answer
/// goes by the want it names: his own id, an id neither bears, and no
/// id at all are each his road's, with no proof asked of the
/// connection, and only the rehearsal's id is the rehearsal's. Told
/// apart by the address alone, each of the three was held to a hand
/// and his press refused.
#[test]
fn beside_an_ask_of_his_an_answer_goes_by_the_want_it_names() {
    let asks = standing(&[unheard(skiffs())], &[his_since(EARLIER)]);
    let (told, heard) = mpsc::channel();
    let his = format!("question@{EARLIER}");
    for want in [Some(his.as_str()), Some("approval@never"), Some(""), None] {
        assert_eq!(
            answered(&asks, &naming(want), (None, &told, 0), unasked),
            None,
            "an answer naming {want:?} was taken as a rehearsal's"
        );
    }
    assert!(
        heard.try_iter().next().is_none(),
        "the loop was told of an answer that is his"
    );
    let theirs = format!("question@{AT}");
    let now = u128::try_from(NOON).expect("a time");
    let answer = answered(&asks, &naming(Some(&theirs)), (None, &told, now), a_hands);
    assert_eq!(
        answer.map(|(answer, _)| answer),
        Some(json!({"kept": "SKIFF"})),
        "a hand's answer naming the rehearsal's want wasn't kept as its own"
    );
    let told: Vec<Heard> = heard.try_iter().collect();
    let kept = |one: &Heard| matches!(one, Heard::KeptAnswer(..));
    let rehearsed = |one: &Heard| matches!(one, Heard::Rehearsed(inner) if kept(inner));
    assert_eq!(
        (told.iter().any(rehearsed), told.iter().any(kept)),
        (true, false),
        "as (the loop was told to keep it as a rehearsal's, as the person's)"
    );
}

/// A want's id is its kind and when it began, so an ask of his under
/// the address may bear the very id the rehearsal's does: an answer
/// naming it is his, a hand's too, so no answer of his can fall to a
/// rehearsal by an id.
#[test]
fn an_id_an_ask_of_his_bears_too_is_his() {
    let asks = standing(&[skiffs()], &[his_since(AT)]);
    let (told, heard) = mpsc::channel();
    let both = format!("question@{AT}");
    assert_eq!(
        answered(&asks, &naming(Some(&both)), (None, &told, 0), unasked),
        None,
        "an answer naming an id his ask bears was taken as a rehearsal's"
    );
    assert!(
        heard.try_iter().next().is_none(),
        "the loop was told of an answer that is his"
    );
}

/// Where no ask of his stands under the address, an answer that names
/// the rehearsal's want, or none, is the rehearsal's, and one that
/// names any other want is still his road's to refuse as it does.
#[test]
fn with_no_ask_of_his_beside_it_only_another_wants_id_is_his() {
    let asks = standing(&[skiffs()], &[]);
    let theirs = format!("question@{AT}");
    assert_eq!(
        [
            Some(theirs.as_str()),
            None,
            Some(""),
            Some("approval@never")
        ]
        .map(|want| taken(&asks, &naming(want))),
        [true, true, true, false],
        "as whether a hand's answer is taken as a rehearsal's, naming: its want, none, \
         an empty id, another want's id"
    );
}

/// An ask of his under another address changes nothing of an answer
/// to the rehearsal's: only one under the same address is beside it.
#[test]
fn an_ask_of_his_under_another_address_is_not_beside_a_rehearsals() {
    let mut elsewhere = his_since(EARLIER);
    elsewhere["address"] = json!("DORY");
    let asks = standing(&[skiffs()], &[elsewhere]);
    assert!(
        taken(&asks, &naming(None)),
        "an ask of his under DORY kept a hand's answer from SKIFF's rehearsal"
    );
}
