//! The offer's tests: a call on a microphone never picked for at its
//! spot offers Choose by Ear there once, after the call and while nothing
//! refuses, and never again once it's taken or picked for.

use std::path::PathBuf;

use serde_json::{Value, json};

use super::*;
use crate::denoise::Cleaner;

const MV7: &str = "alsa_input.usb-Shure_Inc_Shure_MV7-00.analog-mono";
const SHURE: &str = "Shure MV7";

/// A folder of picks of its own, emptied, numbered apart from every other
/// whatever it's named, since tests run at once in one process, and two
/// sharing one empty and write each other's.
fn picks(name: &str) -> Chosen {
    static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("offer-{name}-{}-{made}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    Chosen::new(Some(folder.join("cleaner")), Cleaner::DeepFilterNet)
}

/// A spot by its key, with a name of Joel's.
fn spot(key: &str, name: &str) -> Spot {
    Spot {
        key: key.to_owned(),
        name: name.to_owned(),
    }
}

fn desk() -> Spot {
    spot("home=6366013", "the desk")
}

fn roadside() -> Spot {
    spot("home=6366035", "Roadside Inn")
}

/// A refusal that holds, as a meeting near does, or doesn't.
fn refusal(holds: bool) -> Refusal {
    Refusal {
        command: vec![if holds { "true" } else { "false" }.to_owned()],
        why: "a meeting is near".to_owned(),
    }
}

/// The offer file beside the picks.
fn file(chosen: &Chosen) -> PathBuf {
    chosen.beside("offer").expect("picks are kept")
}

/// What the offer standing says, or none while none stands.
fn standing(chosen: &Chosen) -> Option<Value> {
    let said = std::fs::read_to_string(file(chosen)).ok()?;
    Some(serde_json::from_str(&said).expect("the offer is JSON"))
}

/// When the trial says the offer standing was made.
fn since(chosen: &Chosen) -> Option<u64> {
    super::standing(chosen)["since"].as_u64()
}

/// A recording begins and ends: the offer is withdrawn and stands again,
/// its file written anew, later than its first by more than a file's time
/// can miss.
fn recorded(offers: &mut Offers, chosen: &Chosen) {
    std::thread::sleep(Duration::from_millis(50));
    offers.withheld(chosen);
    offers.stand(chosen);
}

/// A moment passes, longer than the clock's millisecond, so an offer made
/// after it is newer than one made before.
fn later() {
    std::thread::sleep(Duration::from_millis(5));
}

/// The MV7 used for a call at `spot`.
fn called(offers: &mut Offers, chosen: &Chosen, spot: &Spot) {
    offers.heard(chosen, MV7, SHURE, spot, Duration::from_mins(20), None);
}

/// The MV7 used for a call at `spot`, its room's floor `floor`.
fn heard_in(offers: &mut Offers, chosen: &Chosen, spot: &Spot, floor: i32) {
    offers.heard(
        chosen,
        MV7,
        SHURE,
        spot,
        Duration::from_mins(20),
        Some(floor),
    );
}

/// Picks kept with the MV7's pick at the desk made in a room of `floor`.
fn picked_at_desk(name: &str, floor: i32) -> Chosen {
    let chosen = picks(name);
    chosen
        .choose(MV7, &desk(), Cleaner::RNNoise)
        .expect("the pick is kept");
    crate::room::kept(&chosen, MV7, &desk().key, floor).expect("its room is kept");
    chosen
}

#[test]
fn a_call_on_a_microphone_never_picked_for_offers_it_after() {
    let chosen = picks("new");
    let mut offers = Offers::new(&chosen, vec![refusal(false)]);
    called(&mut offers, &chosen, &desk());
    assert_eq!(standing(&chosen), None, "nothing stands before a pass");
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen),
        Some(json!({
            "microphone": SHURE, "node": MV7, "spot": "the desk",
            "key": "home=6366013", "new": "microphone",
        })),
    );
}

#[test]
fn a_microphone_picked_elsewhere_is_offered_for_the_new_spot() {
    let chosen = picks("elsewhere");
    chosen
        .choose(MV7, &roadside(), Cleaner::RNNoise)
        .expect("the pick is kept");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen).map(|offer| offer["new"].clone()),
        Some(json!("spot")),
    );
}

#[test]
fn a_microphone_picked_where_it_was_used_is_not_offered() {
    let chosen = picks("picked");
    chosen
        .choose(MV7, &desk(), Cleaner::RNNoise)
        .expect("the pick is kept");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None);
}

#[test]
fn a_moment_recorded_is_not_a_call() {
    let chosen = picks("moment");
    let mut offers = Offers::new(&chosen, Vec::new());
    offers.heard(&chosen, MV7, SHURE, &desk(), Duration::from_secs(5), None);
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen),
        None,
        "a level meter's moment offers nothing"
    );
}

#[test]
fn an_offer_stands_only_while_no_refusal_holds() {
    let chosen = picks("refused");
    let mut offers = Offers::new(&chosen, vec![refusal(false), refusal(true)]);
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen),
        None,
        "a meeting near keeps it from standing"
    );
    let mut clear = Offers::new(&chosen, vec![refusal(false)]);
    called(&mut clear, &chosen, &desk());
    clear.stand(&chosen);
    assert!(
        standing(&chosen).is_some(),
        "it stands once nothing refuses"
    );
}

#[test]
fn a_call_withdraws_the_offer_until_it_ends() {
    let chosen = picks("withdrawn");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    assert!(standing(&chosen).is_some(), "it stands after the call");
    offers.withheld(&chosen);
    assert!(!file(&chosen).exists(), "withdrawn while a call is on");
    offers.stand(&chosen);
    assert!(standing(&chosen).is_some(), "standing again after it");
}

#[test]
fn an_offer_taken_is_never_made_again() {
    let chosen = picks("taken");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    taken(&chosen).expect("it's taken");
    assert_eq!(standing(&chosen), None, "taken, it's withdrawn");
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None, "and it doesn't stand again");
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None, "nor after the next call there");
    called(&mut offers, &chosen, &roadside());
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen).map(|offer| offer["key"].clone()),
        Some(json!("home=6366035")),
        "a new spot is offered all the same"
    );
}

#[test]
fn a_pick_by_ear_withdraws_the_offer() {
    let chosen = picks("by-ear");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    chosen
        .choose(MV7, &desk(), Cleaner::DeepFilterNetGentle)
        .expect("the pick is kept");
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None);
}

#[test]
fn an_offer_standing_stays_through_a_restart() {
    let chosen = picks("restart");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    let mut restarted = Offers::new(&chosen, Vec::new());
    restarted.withheld(&chosen);
    assert_eq!(standing(&chosen), None, "the service knows it stands");
    restarted.stand(&chosen);
    assert!(standing(&chosen).is_some(), "and stands it again");
}

#[test]
fn the_trial_is_told_the_offer_standing_and_when_it_was_made() {
    let chosen = picks("told");
    assert_eq!(super::standing(&chosen), Value::Null, "none stands yet");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    let told = super::standing(&chosen);
    assert_eq!(told["node"], MV7);
    assert_eq!(told["spot"], "the desk");
    assert!(
        told["since"].as_u64().is_some_and(|since| since > 0),
        "it doesn't say when it was made: {told}"
    );
}

/// The MV7's offer made at the desk and standing, with when it was made.
fn offered_at_desk(name: &str) -> (Chosen, Offers, Option<u64>) {
    let chosen = picks(name);
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    let made = since(&chosen);
    assert!(made.is_some_and(|made| made > 0), "it says no making");
    (chosen, offers, made)
}

#[test]
fn a_recording_or_the_next_call_there_leaves_an_offer_as_old() {
    let (chosen, mut offers, made) = offered_at_desk("made");
    recorded(&mut offers, &chosen);
    assert_eq!(since(&chosen), made, "a recording renewed it");
    called(&mut offers, &chosen, &desk());
    recorded(&mut offers, &chosen);
    assert_eq!(since(&chosen), made, "the next call there renewed it");
    chosen
        .choose(MV7, &roadside(), Cleaner::RNNoise)
        .expect("the pick is kept");
    called(&mut offers, &chosen, &desk());
    recorded(&mut offers, &chosen);
    assert_eq!(
        (
            standing(&chosen).map(|offer| offer["new"].clone()),
            since(&chosen)
        ),
        (Some(json!("spot")), made),
        "picked for elsewhere, only its spot is new, and that renewed it"
    );
}

#[test]
fn a_restart_leaves_an_offer_as_old_standing_or_withdrawn() {
    let (chosen, _, made) = offered_at_desk("made-restart");
    let mut restarted = Offers::new(&chosen, Vec::new());
    recorded(&mut restarted, &chosen);
    assert_eq!(since(&chosen), made, "a restart renewed it");
    restarted.withheld(&chosen);
    let mut again = Offers::new(&chosen, Vec::new());
    assert_eq!(since(&chosen), None, "it stood through a call");
    called(&mut again, &chosen, &desk());
    again.stand(&chosen);
    assert_eq!(since(&chosen), made, "a restart in a call renewed it");
}

#[test]
fn an_offer_elsewhere_is_new_and_leaves_the_first_as_old() {
    let (chosen, mut offers, made) = offered_at_desk("made-elsewhere");
    later();
    called(&mut offers, &chosen, &roadside());
    recorded(&mut offers, &chosen);
    let roadside = since(&chosen);
    assert!(roadside > made, "another spot's is as old as the first");
    let other = "alsa_input.usb-Another_Microphone-00.mono";
    offers.heard(&chosen, other, "Another", &desk(), CALL, None);
    recorded(&mut offers, &chosen);
    assert!(
        since(&chosen) > roadside,
        "another microphone's is as old as one before"
    );
    called(&mut offers, &chosen, &desk());
    recorded(&mut offers, &chosen);
    assert_eq!(since(&chosen), made, "calls elsewhere renewed the first");
}

#[test]
fn a_nudge_is_as_old_as_its_picks_first_and_new_for_a_new_pick() {
    let chosen = picked_at_desk("made-nudge", -62);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -48);
    offers.stand(&chosen);
    let made = since(&chosen);
    assert!(made.is_some(), "the nudge says no making");
    heard_in(&mut offers, &chosen, &desk(), -45);
    recorded(&mut offers, &chosen);
    assert_eq!(since(&chosen), made, "the same pick's next nudge is new");
    crate::room::kept(&chosen, MV7, &desk().key, -50).expect("picked again");
    later();
    heard_in(&mut offers, &chosen, &desk(), -30);
    recorded(&mut offers, &chosen);
    assert!(since(&chosen) > made, "a new pick's nudge is as old");
}

#[test]
fn an_offer_the_service_saw_settled_is_new_when_it_is_made_again() {
    let chosen = picked_at_desk("made-settled", -62);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -45);
    offers.stand(&chosen);
    let made = since(&chosen);
    assert!(made.is_some(), "the nudge says no making");
    taken(&chosen).expect("the nudge is taken");
    offers.stand(&chosen);
    crate::room::kept(&chosen, MV7, &desk().key, -62).expect("picked again");
    later();
    heard_in(&mut offers, &chosen, &desk(), -45);
    recorded(&mut offers, &chosen);
    assert!(
        since(&chosen) > made,
        "a nudge from a pick made after one was taken is as old as it"
    );
}

#[test]
fn a_microphone_named_with_a_space_keeps_its_making_and_a_torn_line_none() {
    let chosen = picks("made-spaced");
    let mut offers = Offers::new(&chosen, Vec::new());
    let kept = chosen.beside("offer-made").expect("picks are kept");
    let call = |offers: &mut Offers, node: &str| {
        offers.heard(&chosen, node, "A microphone", &desk(), CALL, None);
    };
    call(&mut offers, "two\nlines");
    offers.stand(&chosen);
    assert!(!kept.exists(), "a name no line holds was kept");
    std::fs::write(&kept, "no making\n").expect("a torn line is written");
    call(&mut offers, "My Microphone");
    recorded(&mut offers, &chosen);
    let made = since(&chosen);
    later();
    call(&mut offers, "My Microphone");
    recorded(&mut offers, &chosen);
    assert_eq!(since(&chosen), made, "its next call renewed it");
    let lines = std::fs::read_to_string(&kept).expect("makings are kept");
    assert_eq!(
        lines.lines().count(),
        1,
        "a line was added or left: {lines}"
    );
}

#[test]
fn an_offer_kept_before_its_making_was_is_as_old_as_its_file() {
    let chosen = picks("unmade");
    let kept = json!({
        "microphone": SHURE, "node": MV7, "spot": "the desk",
        "key": "home=6366013", "new": "spot",
    });
    let folder = file(&chosen);
    let folder = folder.parent().expect("the offer is in a folder");
    std::fs::create_dir_all(folder).expect("the folder is made");
    std::fs::write(file(&chosen), kept.to_string()).expect("the offer is written");
    let before = SystemTime::now() - Duration::from_mins(60);
    std::fs::File::options()
        .write(true)
        .open(file(&chosen))
        .and_then(|offer| offer.set_modified(before))
        .expect("the offer is an hour old");
    let written = since(&chosen);
    assert_eq!(
        written,
        before.duration_since(UNIX_EPOCH).ok().map(millis),
        "a file with no making isn't as old as itself"
    );
    let mut offers = Offers::new(&chosen, Vec::new());
    recorded(&mut offers, &chosen);
    assert_eq!(since(&chosen), written, "a recording renewed it");
}

#[test]
fn an_offer_coming_and_going_is_heard() {
    let chosen = picks("heard");
    let offer = file(&chosen);
    let folder = offer.parent().expect("the picks have a folder");
    std::fs::create_dir_all(folder).expect("the folder is made");
    let (moved, heard) = std::sync::mpsc::channel();
    watched(&offer, move || {
        let _ = moved.send(());
    })
    .expect("the offer is watched");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    let came = heard.recv_timeout(Duration::from_secs(5));
    assert!(came.is_ok(), "the offer coming wasn't heard");
    taken(&chosen).expect("the offer is taken");
    let went = heard.recv_timeout(Duration::from_secs(5));
    assert!(went.is_ok(), "the offer going wasn't heard");
}

#[test]
fn a_raw_pick_settles_the_offer_where_it_was_made() {
    let chosen = picks("raw");
    let mut offers = Offers::new(&chosen, Vec::new());
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    settled(&chosen, MV7, &desk().key).expect("it's kept as offered");
    assert_eq!(standing(&chosen), None, "the offer stood past a raw pick");
    called(&mut offers, &chosen, &desk());
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None, "a raw pick was offered again");
    called(&mut offers, &chosen, &roadside());
    offers.stand(&chosen);
    assert!(
        standing(&chosen).is_some(),
        "a raw pick at the desk settled the Roadside Inn too"
    );
}

#[test]
fn a_call_far_noisier_than_its_picks_room_offers_choose_by_ear_again() {
    let chosen = picked_at_desk("noisier", -62);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -48);
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen),
        Some(json!({
            "microphone": SHURE, "node": MV7, "spot": "the desk",
            "key": "home=6366013", "new": "noise", "by": 14, "from": -62,
        })),
    );
}

#[test]
fn a_call_far_quieter_than_its_picks_room_offers_choose_by_ear_again() {
    let chosen = picked_at_desk("quieter", -50);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -61);
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen).map(|offer| (offer["new"].clone(), offer["by"].clone())),
        Some((json!("noise"), json!(-11))),
    );
}

#[test]
fn a_call_near_its_picks_room_offers_nothing() {
    let chosen = picked_at_desk("near", -62);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -53);
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None, "9 dB louder isn't far");
}

#[test]
fn a_room_is_offered_again_once_a_pick() {
    let chosen = picked_at_desk("once", -62);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -45);
    offers.stand(&chosen);
    taken(&chosen).expect("the offer is taken");
    assert_eq!(standing(&chosen), None, "the offer stood once taken");
    heard_in(&mut offers, &chosen, &desk(), -45);
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None, "the same pick was offered again");
    crate::room::kept(&chosen, MV7, &desk().key, -45).expect("picked again");
    heard_in(&mut offers, &chosen, &desk(), -70);
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen).map(|offer| offer["from"].clone()),
        Some(json!(-45)),
        "a new pick wasn't offered again for a room far from its own"
    );
}

#[test]
fn a_new_pick_withdraws_a_nudge_standing() {
    let chosen = picked_at_desk("nudge-withdrawn", -62);
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -45);
    offers.stand(&chosen);
    assert!(standing(&chosen).is_some(), "the nudge should stand");
    crate::room::kept(&chosen, MV7, &desk().key, -46).expect("picked again");
    offers.stand(&chosen);
    assert_eq!(standing(&chosen), None, "the nudge stood past a new pick");
}

#[test]
fn a_raw_picks_room_is_offered_again_too() {
    let chosen = picks("raw-room");
    settled(&chosen, MV7, &desk().key).expect("the raw pick settles the offer");
    crate::room::kept(&chosen, MV7, &desk().key, -62).expect("its room is kept");
    let mut offers = Offers::new(&chosen, Vec::new());
    heard_in(&mut offers, &chosen, &desk(), -40);
    offers.stand(&chosen);
    assert_eq!(
        standing(&chosen).map(|offer| offer["new"].clone()),
        Some(json!("noise")),
    );
}
