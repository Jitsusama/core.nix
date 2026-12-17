//! A join led on from a hold its session left to the one it stands in.

use super::*;

// A row says the hold its session stands in now, so one lead
// reaches it. A node that leads on at every try, as one whose
// rows say what no hold bears out, is followed three times
// running and no further: the window then ends as where no row
// leads, with the code of its last try.
#[tokio::test(start_paused = true)]
async fn a_join_led_on_at_every_try_is_led_three_times_running_and_no_further() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted: true,
        leads: Some(lead_said()),
        ..Scripted::ending(&[(1, 0), (1, 0), (1, 0), (7, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 7, "the code of its fourth try");
    assert_eq!(
        joining.told,
        ["(reset)", LED, "(reset)", LED, "(reset)", LED],
        "each lead said, and nothing of the fourth try"
    );
    assert_eq!(joining.led, 3, "the node is asked no fourth time");
}

// The three count only tries that joined nothing: a try that
// held, as a window open through a second boot, is led on again
// as the first was.
#[tokio::test(start_paused = true)]
async fn a_join_led_on_three_times_is_led_on_again_after_a_try_that_held() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted: true,
        leads: Some(lead_said()),
        ..Scripted::ending(&[(1, 0), (1, 0), (1, 0), (1, 45), (0, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 0, "as the join it was led to did");
    assert_eq!(joining.led, 4, "led on once more after the try that held");
    assert_eq!(joining.gaps(), [0, 0, 0, 45], "each joined at once");
}

// A key is heard until the terminal is read for one no more:
// Ctrl+C typed as the node says where it leads closes the
// window, as Ctrl+C typed while it finds out whether the
// session runs does, and no hold is joined.
#[tokio::test(start_paused = true)]
async fn ctrl_c_heard_as_a_join_is_led_on_closes_its_window_and_joins_nothing() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted: true,
        leads: Some(lead_said()),
        presses_as_led: Some(Key::CtrlC),
        ..Scripted::ending(&[(1, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as Ctrl+C closes a window"
    );
    assert!(
        joining.told.is_empty(),
        "no lead is said: {:?}",
        joining.told
    );
    assert_eq!(joining.tried.len(), 1, "and no hold is joined");
}

// Where a node's rows lead a join had no case of its own (our
// council 000019 of 11 December 2026; 3FF1KI the same day): the
// terminal cases each take seconds and show one row that leads
// and three that don't. Each row here is read as a join reads
// its node's answer.
#[test]
fn a_nodes_rows_lead_a_join_only_by_one_row_alone_on_its_machine() {
    let none = serde_json::json!({});
    let led = |name: &str| Some(("7bf12940".to_owned(), name.to_owned()));

    assert_eq!(led_by(&[back_in_another_hold(&none)]), led("Harbour work"));
    assert_eq!(
        led_by(&[back_in_another_hold(&serde_json::json!({"title": null}))]),
        led("7bf12940"),
        "a session with no title is named by the hold it stands in"
    );
    assert_eq!(
        led_by(&[back_in_another_hold(&serde_json::json!({"title": "  "}))]),
        led("7bf12940"),
        "as is one whose title is blank"
    );
    let elsewhere = back_in_another_hold(&serde_json::json!({"machine": "kestrel"}));
    assert_eq!(
        led_by(&[back_in_another_hold(&none), elsewhere.clone()]),
        led("Harbour work"),
        "a row of another machine that says the hold counts for nothing"
    );
    let nowhere = [
        ("no row", vec![]),
        ("a row of another machine alone", vec![elsewhere]),
        (
            "a row that stands in the hold named",
            vec![
                back_in_another_hold(&none),
                back_in_another_hold(&serde_json::json!({
                    "id": "0e51", "held": "0e500e50", "held_before": [],
                })),
            ],
        ),
        (
            "a row that says it stood in the hold it stands in",
            vec![back_in_another_hold(
                &serde_json::json!({"held": "0e500e50"}),
            )],
        ),
        (
            "two rows that say the hold",
            vec![
                back_in_another_hold(&none),
                back_in_another_hold(&serde_json::json!({"id": "0e51", "held": "7bf12941"})),
            ],
        ),
        (
            "a row that never stood in the hold",
            vec![back_in_another_hold(
                &serde_json::json!({"held_before": ["0e500e51"]}),
            )],
        ),
        (
            "a row that stands in no hold",
            vec![back_in_another_hold(&serde_json::json!({"held": null}))],
        ),
        (
            "a row in a hold whose id no holder could have",
            vec![back_in_another_hold(
                &serde_json::json!({"held": "../7bf12940"}),
            )],
        ),
        (
            "a row that says no words",
            vec![back_in_another_hold(&serde_json::json!({"attach": null}))],
        ),
        (
            "a row whose words join another hold",
            vec![back_in_another_hold(
                &serde_json::json!({"held": "7bf12941"}),
            )],
        ),
    ];
    for (name, rows) in nowhere {
        assert_eq!(led_by(&rows), None, "{name} leads nowhere");
    }
}

// A lead is words run here, and nothing failed with the account
// taken out of it (KP0L6A and our council 000019 of 11 December
// 2026). No test can answer as another account, so this one has
// the join hold itself to be another, as the case of a try's
// words does.
#[test]
fn a_join_is_led_only_by_what_answers_as_its_own_account() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = node_listing(dir.path(), &[back_in_another_hold(&serde_json::json!({}))]);
    let this = rustix::process::geteuid().as_raw();
    let joining_as = |account: u32| Over {
        words: Vec::new(),
        node: node.clone(),
        on: "skiff".to_owned(),
        target: Target::Held("0e500e50".to_owned()),
        closes: Vec::new(),
        windows: None,
        watches_again: Waits::default().most,
        returns_within: Waits::default().most,
        reached: None,
        takes: Takes::AtEachTry,
        told: None,
        unstarted: None,
        account,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");

    let mut own = joining_as(this);
    let led = runtime.block_on(own.led());
    assert_eq!(
        led.map(|led| (led.was, led.now, led.name)),
        Some((
            "0e500e50".to_owned(),
            "7bf12940".to_owned(),
            "Harbour work".to_owned()
        )),
        "a node of its own account leads it"
    );
    assert_eq!(own.target, Target::Held("7bf12940".to_owned()));
    assert!(own.reached.is_some(), "and its words are taken");

    let mut another = joining_as(this.wrapping_add(1));
    assert_eq!(
        runtime.block_on(another.led()),
        None,
        "what answers as another account leads nowhere"
    );
    assert_eq!(another.target, Target::Held("0e500e50".to_owned()));
    assert_eq!(another.reached, None, "and no words are taken of it");

    let mut kept = Over {
        takes: Takes::WhereItMoved,
        ..joining_as(this)
    };
    assert_eq!(
        runtime.block_on(kept.led()),
        None,
        "a join that keeps the words it was given is led nowhere"
    );
    assert_eq!(kept.target, Target::Held("0e500e50".to_owned()));
}

// A hold's own program joins for whoever joins that hold: it
// follows its session by its own watch and is led nowhere.
#[tokio::test]
async fn a_holds_own_join_is_led_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    node_listing(dir.path(), &[back_in_another_hold(&serde_json::json!({}))]);
    let (mut over, _tell) = join_of_a_hold(dir.path());
    over.target = Target::Held("0e500e50".to_owned());

    assert_eq!(over.led().await, None);
    assert_eq!(over.target, Target::Held("0e500e50".to_owned()));
}
