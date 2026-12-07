use std::time::Duration;

use super::*;

/// The link and the IFB every case moves.
const DEVS: (&str, &str) = ("enp1", "shaper3");

/// What tc says refusing a command for want of a right, which is a failure.
const REFUSED: &str = "RTNETLINK answers: Operation not permitted";

/// A stand-in for tc that refuses each command holding `refused`, saying
/// `said`, and counts in `ran` each command it's given.
fn tc<'a>(
    refused: &'a str,
    said: &'a str,
    ran: &'a mut usize,
) -> impl FnMut(&[String]) -> Result<String, String> + 'a {
    move |words: &[String]| {
        *ran += 1;
        let line = words.join(" ");
        if !refused.is_empty() && line.contains(refused) {
            Err(format!("{line}: {said}"))
        } else {
            Ok(String::new())
        }
    }
}

#[test]
fn a_move_stops_at_the_first_command_refused() {
    let mut ran = 0;
    let (reached, said) = steer_to(
        &mut tc("police", REFUSED, &mut ran),
        DEVS,
        Way::installed(false),
        Way::of(true, true),
    );
    let passing = Way {
        turned: false,
        passing: true,
        capped: false,
    };
    assert_eq!(
        (reached, said.is_some_and(|e| e.contains(REFUSED))),
        (passing, true),
        "a move went past a step that failed, or kept quiet of it"
    );
    assert_eq!(ran, 2, "a move ran on after a command failed");
}

#[test]
fn a_refused_turn_leaves_no_ingress_behind() {
    let mut said: Vec<String> = Vec::new();
    let mut run = |words: &[String]| {
        let line = words.join(" ");
        said.push(line.clone());
        if line.contains("mirred") {
            Err(format!("{line}: {REFUSED}"))
        } else {
            Ok(String::new())
        }
    };
    let (reached, _) = steer(&mut run, DEVS, Way::installed(false), Way::of(false, false));
    assert!(!reached.turned, "a refused turn was taken as made");
    assert_eq!(
        said.last().map(String::as_str),
        Some("tc qdisc del dev enp1 ingress"),
        "a refused turn's ingress qdisc was left for a restart to read"
    );
}

#[test]
fn a_refused_cap_keeps_a_turn_that_stood() {
    let mut said: Vec<String> = Vec::new();
    let mut run = |words: &[String]| {
        let line = words.join(" ");
        said.push(line.clone());
        if line.contains("police") {
            Err(format!("{line}: {REFUSED}"))
        } else {
            Ok(String::new())
        }
    };
    let (reached, failed) = steer(&mut run, DEVS, Way::installed(true), Way::of(false, true));
    assert_eq!(
        reached,
        Way::installed(true),
        "a refused cap moved a limited link"
    );
    assert!(failed.is_some(), "a refused cap was said as taken");
    assert!(
        !said
            .iter()
            .any(|line| line.contains("qdisc del dev enp1 ingress")),
        "a refused cap took away the turn a limit stands on: {said:?}"
    );
}

#[test]
fn a_vpn_is_turned_as_its_own_way_says() {
    let (turned, unturned) = (Way::of(false, false), Way::installed(false));
    assert!(
        turned_now(true, None),
        "a VPN met first wasn't turned as its queues say"
    );
    assert!(
        turned_now(true, Some(turned)),
        "a VPN kept turned read unturned"
    );
    assert!(
        !turned_now(true, Some(unturned)),
        "an ingress qdisc a refused turn left read as a turn"
    );
    assert!(
        !turned_now(false, Some(turned)),
        "a turn gone read as standing"
    );
}

#[test]
fn a_way_goes_straight_while_it_passes_or_is_unturned() {
    assert!(
        Way::of(true, true).straight(),
        "passing the CAKE by wasn't straight"
    );
    assert!(
        Way::of(true, false).straight(),
        "straight in wasn't straight"
    );
    assert!(
        !Way::of(false, true).straight(),
        "a limited download read straight"
    );
    assert!(
        Way::of(true, true).uncapped().straight(),
        "a refused cap's fallback left the download limited"
    );
}

#[test]
fn a_cap_refused_leaves_the_download_as_without_it() {
    for now in [Way::of(true, true), Way::of(false, true)] {
        let mut ran = 0;
        let (reached, said) = steer(
            &mut tc("police", REFUSED, &mut ran),
            DEVS,
            Way::installed(false),
            now,
        );
        assert_eq!(
            (reached, said.is_some()),
            (now.uncapped(), true),
            "a refused cap left {now:?} where it stopped"
        );
    }
}

#[test]
fn what_is_gone_already_is_no_failure() {
    let turned = Way::of(true, true);
    let off = Way::installed(false);
    for gone in [
        "Cannot find device \"enp1\"",
        "Error: Filter with specified priority/protocol not found.",
        "RTNETLINK answers: No such file or directory",
    ] {
        let mut ran = 0;
        let moved = steer_to(&mut tc(" del ", gone, &mut ran), DEVS, turned, off);
        assert_eq!(moved, (off, None), "taking away what {gone:?} stopped");
    }
    let mut ran = 0;
    let (reached, said) = steer_to(&mut tc(" del ", REFUSED, &mut ran), DEVS, turned, off);
    assert_eq!(
        (reached, said.is_some()),
        (turned, true),
        "a refused taking away was taken for gone"
    );
    let mut ran = 0;
    let (reached, _) = steer_to(
        &mut tc("police", "Error: action not found", &mut ran),
        DEVS,
        off,
        turned,
    );
    assert!(
        !reached.capped,
        "a cap that couldn't be put on was taken as on"
    );
}

#[test]
fn a_refused_move_waits_a_second_and_says_itself_once() {
    let at = Instant::now();
    let (off, capped) = (Way::installed(false), Way::of(true, true));
    let mut retry = Retry::default();
    let mut ran = 0;
    let (reached, said) = retry.steer(
        &mut tc("police", REFUSED, &mut ran),
        DEVS,
        (off, capped),
        at,
    );
    assert_eq!(
        (reached, said.is_some()),
        (capped.uncapped(), true),
        "the first failure wasn't said"
    );
    ran = 0;
    let kept = retry.steer(
        &mut tc("police", REFUSED, &mut ran),
        DEVS,
        (reached, capped),
        at + Duration::from_millis(200),
    );
    assert_eq!(
        kept,
        (reached, None),
        "a move was tried again within a second"
    );
    assert_eq!(ran, 0, "a move waiting its second ran a command");
    let (_, said) = retry.steer(
        &mut tc("police", REFUSED, &mut ran),
        DEVS,
        (reached, capped),
        at + AGAIN,
    );
    assert!(said.is_none(), "a failure in a row was said again");
    assert!(ran > 0, "a move wasn't tried again after its second");
    let took = retry.steer(
        &mut tc("", "", &mut ran),
        DEVS,
        (off, capped),
        at + AGAIN * 2,
    );
    assert_eq!(took, (capped, None), "a move that could take didn't");
    let (_, said) = retry.steer(
        &mut tc("police", REFUSED, &mut ran),
        DEVS,
        (off, capped),
        at + AGAIN * 2 + Duration::from_millis(200),
    );
    assert!(
        said.is_some(),
        "a failure after a move that took kept quiet"
    );
}
