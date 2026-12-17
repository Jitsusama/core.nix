//! A regrow while it is under way: its session told as its new hold
//! begins, before it is present, and a second ask for it refused
//! while the first still waits.

use super::*;

/// Asks skiff's node to regrow `s-gone`, which a boot left as the
/// hold `a1`, and waits until its holder is given the new hold,
/// which is held for real from then with no session present in it:
/// the ask, still to be answered, and what lets that hold go.
async fn begun<'a>(
    skiff: &'a Shared<Memory>,
    dir: &Path,
) -> (std::pin::Pin<Box<dyn Future<Output = Value> + 'a>>, LetGo) {
    let ran = json!({"ran": "none"});
    left_by_a_boot(skiff, dir, "a1", ("s-gone", "GONE01"), &ran);
    let mut asking: std::pin::Pin<Box<dyn Future<Output = Value> + 'a>> =
        Box::pin(answers(skiff, json!({"Regrow": {"session": "s-gone"}})));
    let given = dir.join("given");
    let words = tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                answered = &mut asking => panic!("it begins a hold first: {answered}"),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            // Written whole beside it and renamed, so read whole.
            if let Ok(said) = fs::read_to_string(&given) {
                break said.lines().map(str::to_owned).collect::<Vec<_>>();
            }
        }
    })
    .await
    .expect("a regrow starts its session");
    fs::remove_file(&given).expect("what it was given is read once");
    let held = given_after(&words, "--id");
    let let_go = holds_resuming(&dir.join("held"), held, "s-gone");
    (asking, let_go)
}

// A pi that starts in the new hold reads its inboxes as it starts,
// and says what a regrow cost it only where the machine's word of
// the regrow is there by then. So the session is told as its hold
// begins, by the address its line kept, in a steer that says what
// it tells of.
#[tokio::test]
async fn a_session_regrown_is_told_so_as_its_hold_begins_and_before_it_is_present() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let (mut asking, _let_go) = begun(&skiff, dir.path()).await;

    let told = tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                answered = &mut asking => panic!("nothing presents yet: {answered}"),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            if let [told] = steered(dir.path(), "GONE01").as_slice() {
                break told.clone();
            }
        }
    })
    .await
    .expect("it is told as its hold begins, with no session present yet");
    assert_eq!(
        (&told["act"], &told["from"]),
        (&json!("regrown"), &json!("machine")),
        "a steer from the machine that says what it tells of: {told}"
    );

    present(&skiff, "s-gone", "GONE01");
    let answered = tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("a regrow answers once its session is present");
    assert!(answered["Ok"]["Regrew"].is_object(), "{answered}");
    assert_eq!(
        steered(dir.path(), "GONE01").len(),
        1,
        "and told once, presenting by the address its line kept"
    );
}

// A regrow waits minutes for its session to present, and the hold it
// began runs a program in which nothing presents all that while. A
// second ask would begin the session twice, or end the hold the
// first just began, so it is refused while the first is under way.
#[tokio::test]
async fn a_second_regrow_of_a_session_is_refused_while_the_first_is_under_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_by(dir.path(), By::Person);
    let (mut asking, _let_go) = begun(&skiff, dir.path()).await;

    let second = Box::pin(answers(&skiff, json!({"Regrow": {"session": "GONE01"}})));
    let second = tokio::time::timeout(PATIENCE, async {
        tokio::select! {
            answered = &mut asking => panic!("the first still waits: {answered}"),
            answered = second => answered,
        }
    })
    .await
    .expect("a second ask is answered while the first is under way");
    assert_eq!(
        second["Err"].as_str(),
        Some(
            "s-gone is being regrown now, at an ask made before this one, so this one ends \
             and begins nothing. `mycelium sessions` says once it is present"
        ),
        "the second is refused: {second}"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and begins no hold of its own"
    );

    present(&skiff, "s-gone", "GONE01");
    let answered = tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the first answers once its session is present");
    assert!(answered["Ok"]["Regrew"].is_object(), "{answered}");
}
