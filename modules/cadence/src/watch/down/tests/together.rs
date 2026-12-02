//! Machines told in the same tick, told together: one notice for Joel and
//! one finding for each who hears of them, however many go down or come
//! back.

use super::*;

const MACHINES: [&str; 3] = ["alpha", "beta", "gamma"];

/// What the work realm reads of the three, each `back` read ready and the
/// rest down, beside one that stays ready, so this machine isn't cut off.
fn read(back: &[&str], working: bool) -> Vec<Seen> {
    MACHINES
        .iter()
        .map(|machine| {
            let reading = if back.contains(machine) {
                Reading::Ready
            } else {
                Reading::Down
            };
            one(machine, reading, working)
        })
        .chain([one("steady", Reading::Ready, false)])
        .collect()
}

/// The three working at `NOW` and unreachable from five minutes on, with
/// what's due at fifteen.
fn all_gone() -> (Told, Vec<Tell>) {
    let mut told = Told::default();
    due(&read(&MACHINES, true), &work(), &work(), &mut told, NOW);
    due(&read(&[], false), &work(), &work(), &mut told, NOW + 5 * 60);
    let tells = due(
        &read(&[], false),
        &work(),
        &work(),
        &mut told,
        NOW + 15 * 60,
    );
    (told, tells)
}

#[test]
fn machines_gone_down_at_once_are_one_notice_and_one_finding_for_each() {
    let (mut told, tells) = all_gone();
    assert_eq!(tells.len(), 3, "the three weren't due together: {tells:?}");
    let notices = RefCell::new(Vec::new());
    let findings = RefCell::new(Vec::new());
    let owner = |key: &str| (key == "down:beta").then(|| "OWNER".to_owned());
    let result: Result<(), ()> = tell(
        &tells,
        &mut told,
        "ORCH",
        owner,
        |shown: &Notice| {
            notices.borrow_mut().push(shown.clone());
            Some(42)
        },
        |to, text| {
            findings.borrow_mut().push((to.to_owned(), text));
            Ok(())
        },
    );
    assert_eq!(result, Ok(()), "a send that couldn't fail failed");
    let notices = notices.take();
    let [notice] = notices.as_slice() else {
        panic!("machines gone down at once weren't one notice: {notices:?}");
    };
    assert!(
        notice.title == "3 machines: alpha, beta, gamma"
            && notice.urgency == "critical"
            && MACHINES
                .iter()
                .all(|machine| notice.body.contains(&format!("{machine} for 10 min"))),
        "the notice didn't name each machine gone down: {notice:?}"
    );
    let findings = findings.take();
    let to: Vec<&str> = findings.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["ORCH", "OWNER"],
        "each who hears of them didn't have one finding"
    );
    assert!(
        MACHINES.iter().all(|machine| findings[0]
            .1
            .contains(&format!("{machine} in the work realm")))
            && findings[0].1.ends_with("Joel has one notice of them all."),
        "the orchestrator's finding didn't name each machine: {}",
        findings[0].1
    );
    assert!(
        findings[1]
            .1
            .starts_with("Cadence alarm: this machine's link to beta has read unreachable")
            && !findings[1].1.contains("alpha"),
        "an owner was told of a machine not theirs: {}",
        findings[1].1
    );
    assert!(
        MACHINES
            .iter()
            .all(|machine| told.machines[*machine].told
                && told.machines[*machine].notice == Some(42)),
        "a machine wasn't kept as told by the one notice"
    );
}

#[test]
fn groups_gone_down_apart_are_titled_apart_so_neither_folds_the_other() {
    let gone = |machines: &[&str]| -> Vec<Tell> {
        machines
            .iter()
            .map(|machine| Tell::Down {
                machine: (*machine).to_owned(),
                realm: "work".to_owned(),
                minutes: 10,
                held: None,
            })
            .collect()
    };
    let (first, second) = (gone(&["alpha", "beta"]), gone(&["gamma", "delta"]));
    let titles = [
        gone_notice(&first.iter().collect::<Vec<_>>()).title,
        gone_notice(&second.iter().collect::<Vec<_>>()).title,
    ];
    assert_eq!(
        titles,
        ["2 machines: alpha, beta", "2 machines: gamma, delta"],
        "two groups' notices shared a title, so the daemon would fold the first one's alarm \
         into the second"
    );
}

#[test]
fn machines_back_replace_their_shared_notice_naming_any_still_down() {
    let (mut told, tells) = all_gone();
    let fine = |_: &str, _: String| Ok::<(), ()>(());
    let owner = |key: &str| (key == "down:beta").then(|| "OWNER".to_owned());
    let first = tell(&tells, &mut told, "ORCH", owner, |_| Some(42), fine);
    assert_eq!(first, Ok(()), "a send that couldn't fail failed");
    let back = due(
        &read(&["alpha", "beta"], false),
        &work(),
        &work(),
        &mut told,
        NOW + 25 * 60,
    );
    let mut promised = told.clone();
    assert_eq!(
        tell(&back, &mut promised, "ORCH", |_| None, |_| Some(0), fine),
        Ok(()),
        "a send that couldn't fail failed"
    );
    assert_eq!(
        promised.machines["gamma"].notice,
        Some(42),
        "the promise's stand-in id took the place of the notice still showing gamma"
    );
    let notices = RefCell::new(Vec::new());
    let findings = RefCell::new(Vec::new());
    let notify = |shown: &Notice| {
        notices.borrow_mut().push(shown.clone());
        Some(43)
    };
    let send = |to: &str, text: String| {
        findings.borrow_mut().push(format!("{to}: {text}"));
        Ok::<(), ()>(())
    };
    assert_eq!(
        tell(&back, &mut told, "ORCH", |_| None, notify, send),
        Ok(()),
        "a send that couldn't fail failed"
    );
    let shown = notices.take();
    let [notice] = shown.as_slice() else {
        panic!("machines back at once weren't one notice: {shown:?}");
    };
    assert!(
        notice.replaces == Some(42)
            && notice.urgency == "critical"
            && notice.title == "gamma"
            && notice
                .body
                .contains("alpha after 20 min, beta after 20 min")
            && notice.body.contains("Links from here still down: gamma"),
        "the shared notice wasn't kept critical for the machine still down: {notice:?}"
    );
    assert_eq!(
        told.machines["gamma"].notice,
        Some(43),
        "the machine still down didn't take the id of the notice that replaced its own"
    );
    assert_eq!(
        findings.take(),
        [
            "ORCH: 2 machines read ready again, after time down: alpha after 20 min, beta after \
          20 min.",
            "OWNER: beta reads ready again, after 20 min down."
        ],
        "machines back at once weren't one finding each, an owner hearing only of its own"
    );
    let last = due(
        &read(&MACHINES, false),
        &work(),
        &work(),
        &mut told,
        NOW + 30 * 60,
    );
    assert_eq!(
        tell(&last, &mut told, "ORCH", |_| None, notify, send),
        Ok(()),
        "a send that couldn't fail failed"
    );
    assert_eq!(
        notices
            .take()
            .iter()
            .map(|shown| (shown.replaces, shown.urgency, shown.body.as_str()))
            .collect::<Vec<_>>(),
        [(
            Some(43),
            "normal",
            "Back after 25 min, and its work carries on."
        )],
        "the last machine back didn't replace the notice that still named it"
    );
}
