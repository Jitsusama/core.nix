//! Where a card is moved each minute, and why it's said: what's known of
//! each access point it hears, from what was measured lately
//! (measure.rs) or learned at this hour (learn.rs), handed to the card's
//! chooser (choose.rs), with each move logged with what it went by.
//!
//! Long because its cases, over half of it, stay beside the private
//! rules they prove, as every module in wifid keeps them.

use tokio::sync::{mpsc, watch};
use tokio::time::{Duration, Instant};

use crate::acts;
use crate::air::Heard;
use crate::boot;
use crate::choose::{self, Against, Choice, Chooser, Other};
use crate::cost;
use crate::fading::{self, Giving, Way, Why};
use crate::learn::Learned;
use crate::measure::{self, Measured, Measures};
use crate::service::{Ask, Refused};
use crate::state::{Joined, State};

/// How long after the machine's cable fell (`State::cables`) a minute's
/// choice is still made on echoes lost about then: its span reaches back
/// `measure::SPAN`, so a choice made up to twice that after the fall
/// weighs echoes lost within a span of it.
pub const FELL_LATELY: Duration = Duration::from_secs(2 * measure::SPAN.as_secs());

/// How long after the machine's cable fell a call's give-way is held: a
/// span, as a call's window reaches back only `fading::WINDOW`.
const FELL_IN_CALL: Duration = measure::SPAN;

/// What comes back to the measuring loop (measure.rs) of a look or a
/// move a card's chooser asked for. Each move answers once, named by the
/// instant it was `asked` at, on the chooser's boot clock, which its
/// chooser began the give-way or trial at, so an answer to an earlier move
/// to the same point can't be taken for a later one's.
#[derive(Debug, PartialEq)]
pub enum Back {
    /// The card's look ended in time for it to be chosen for again.
    Looked(String),
    /// The card's move to `to` began. Its chooser follows the move as one
    /// that may never get there (`Chooser::answered`).
    Answered {
        card: String,
        to: String,
        asked: boot::Instant,
    },
    /// The card's move to `to` was refused as out of reach
    /// (`Refused::NotNearby`): unheard, or forgotten by wpa_supplicant as
    /// the move was asked, even after a look. Its chooser follows a
    /// give-way or trial as one that may never get there, and takes a
    /// way back as refused, as the card never went back
    /// (`Chooser::out_of_reach`).
    OutOfReach {
        card: String,
        to: String,
        asked: boot::Instant,
    },
    /// The card's move to `to` was refused before it began: another move
    /// was under way, the card was off its network, or wpa_supplicant
    /// failed. Its chooser takes the move as never asked
    /// (`Chooser::refused`), rather than as one that never got there,
    /// which would keep `to` off an hour for wifid's own refusal.
    Refused {
        card: String,
        to: String,
        asked: boot::Instant,
    },
}

/// Where what's known of an access point comes from, said with each move
/// so a move made on what was learned can be told from one made on what
/// was just measured (15 Nov 2026).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Whence {
    /// Measured in the span.
    Lately,
    /// Learned at this hour, heard about as loud.
    Learned,
    /// Learned at this hour and the hour just gone, the worse of the two,
    /// heard about as loud, as the card was on it within the hour
    /// (`Learned::just_left`).
    JustLeft,
    /// Learned while the card brought a download down, heard about as
    /// loud.
    Loaded,
}

/// Whose figures are asked for: the card's own point's or another's, as
/// loaded as the card is.
#[derive(Clone, Copy, Debug)]
struct Asked {
    /// The card's own point, whose last minutes are the card's own.
    own: bool,
    /// The card brings a download down.
    loaded: bool,
}

/// What's known of how an access point carries from here, as loaded as
/// the card is now, so the chooser weighs like with like: what it carried
/// in the span, else what it's learned to carry under load, loaded, or at
/// this hour, not, or for another the card was on within the hour, at this
/// hour and the one before, so a point just left isn't tried as untried.
/// For the card's own point, what's learned at this hour alone, as what
/// it usually carries. Under load, one learned to carry badly idle
/// and never learned under load is known by that, since a radio slow
/// idle is no quicker bringing a download down, and isn't tried blind.
/// The card's own is too, where slow, so a download queued on it weighs
/// another against that floor rather than its minute, lest it leave as at
/// 04:48 on 19 Nov 2026: a floor is the least it carries loaded, so
/// another beating it by the quicker margin beats it loaded too. One
/// quick idle but lossy is no floor, and would hold the download however
/// slow. The chooser leaves a floor out of a trial's bar, where it would
/// send a download back for carrying worse than no download could.
/// Within the hour is judged by how long after boot `booted` is, the boot
/// instant itself taken, as the chooser is given, so no caller can time
/// what's learned by another clock: the boot clock counts the machine's
/// sleep, as `now` doesn't (`learn::booted`).
fn known<'a>(
    lately: &'a Measures,
    learned: &'a Learned,
    (now, booted, hour): (Instant, boot::Instant, u8),
) -> impl Fn(&str, i16, Asked) -> Option<(Measured, Whence)> + 'a {
    let booted = booted.since_boot();
    move |point, signal, Asked { own, loaded }| {
        let lately = lately
            .of(point, now)
            .filter(|measured| !own && choose::loaded(measured) == loaded)
            .map(|measured| (measured, Whence::Lately));
        // The card's own point is weighed by its own span, and by what it
        // usually carries at this hour alone, so only another is known by
        // the hour just gone: by this hour alone, on 27 Nov 2026 a point
        // the card had left 26 minutes before read as untried
        // (`Learned::just_left`).
        let idle = || {
            learned
                .of(point, hour, signal)
                .map(|measured| (measured, Whence::Learned))
                .or_else(|| {
                    let left = learned.just_left(point, hour, signal, booted);
                    left.filter(|_| !own)
                        .map(|measured| (measured, Whence::JustLeft))
                })
        };
        lately.or_else(|| {
            if loaded {
                learned
                    .loaded(point, signal)
                    .map(|measured| (measured, Whence::Loaded))
                    .or_else(|| {
                        idle().filter(|(measured, _)| {
                            if own {
                                choose::slow(measured)
                            } else {
                                choose::badly(measured)
                            }
                        })
                    })
            } else {
                idle()
            }
        })
    }
}

/// What's known of an access point heard this loud, as asked, and whence.
type Known<'a> = dyn Fn(&str, i16, Asked) -> Option<(Measured, Whence)> + 'a;

/// Asks a card's chooser where it should be, from what the access point
/// it's on carried, what it hears of its network and what's known of each,
/// and moves it there as the roam act does. What it hears is read here,
/// less a point that warned it drops the card (`State::around_to_choose`),
/// so no caller can hand the chooser a point that just shed the card.
/// `now` is what's measured is timed by, and `booted` what the chooser
/// and the hours are (boot.rs).
pub fn choose(
    chooser: &mut Chooser,
    (now, booted, hour): (Instant, boot::Instant, u8),
    (on, measured): (&Joined, &Measured),
    (lately, learned): (&Measures, &Learned),
    (asks, air, back): (
        &mpsc::Sender<Ask>,
        &watch::Receiver<State>,
        &mpsc::Sender<Back>,
    ),
    call: bool,
) {
    let known = known(lately, learned, (now, booted, hour));
    let (around, warned) = {
        let air = air.borrow();
        chooser.cable_fell(air.cable_fell_within(booted, FELL_LATELY));
        let warned = air.warned_from(&on.card, now).map(str::to_owned);
        (air.around_to_choose(&on.card, (now, booted)), warned)
    };
    let choosable = (&*around, warned.as_deref());
    let next = chosen(chooser, booted, (on, measured), choosable, &known, call);
    go(next, booted, &on.card, cost::Way::Chosen, (asks, air, back));
}

/// Has a card do what its chooser chose next at `asked`, apart from the
/// measuring loop, which hears back how a look or a move came out. A move
/// is asked as made `way`, so what it costs a call says why (cost.rs).
fn go(
    next: Option<Next>,
    asked: boot::Instant,
    card: &str,
    way: cost::Way,
    (asks, air, back): (
        &mpsc::Sender<Ask>,
        &watch::Receiver<State>,
        &mpsc::Sender<Back>,
    ),
) {
    let (asks, air, back, card) = (asks.clone(), air.clone(), back.clone(), card.to_owned());
    match next {
        Some(Next::Move(to)) => {
            tokio::spawn(roam((asks, air), card, (to, asked, way), back));
        }
        Some(Next::Look) => {
            tokio::spawn(look(asks, air, card, back));
        }
        None => {}
    }
}

/// Has a card on a call give way at once to another access point of its
/// network, where its link is fading (fading.rs), or look for one where
/// it hears none, and says why. What it hears is read here, as `choose`
/// reads it, so no caller can give a call way to a point that warned it
/// drops the card. `now` is what's measured is timed by, and `booted`
/// what the chooser is (boot.rs).
pub fn give_way(
    chooser: &mut Chooser,
    (now, booted): (Instant, boot::Instant),
    on: &Joined,
    lately: &Measures,
    (asks, air, back): (
        &mpsc::Sender<Ask>,
        &watch::Receiver<State>,
        &mpsc::Sender<Back>,
    ),
) {
    let measured = lately.lately(&on.point, now, fading::WINDOW);
    let next = given_hearing(chooser, (now, booted), on, &air.borrow(), measured);
    go(next, booted, &on.card, cost::Way::Fading, (asks, air, back));
}

/// Where a card on a call goes next, as `given` says, from what it hears
/// less a point that warned it drops the card (`State::around_to_choose`):
/// given way back to that point, the call would be dropped there again.
///
/// A card still on a point that warned it, under `fading::BETWEEN` since,
/// gives way to none: the warning's heed is moving it off already, or
/// looking first, and a give-way meanwhile would be refused as the card
/// leaves a drop, yet taken in as made, its point kept off an hour as one
/// never reached. Past that, any such move has had its time.
fn given_hearing(
    chooser: &mut Chooser,
    (now, booted): (Instant, boot::Instant),
    on: &Joined,
    air: &State,
    measured: (usize, Option<i32>),
) -> Option<Next> {
    chooser.cable_fell(air.cable_fell_within(booted, FELL_IN_CALL));
    let heeding = air
        .warned_on(&on.card, now)
        .is_some_and(|at| now.duration_since(at) < fading::BETWEEN);
    if heeding {
        return None;
    }
    let around = air.around_to_choose(&on.card, (now, booted));
    given(chooser, booted, on, &around, measured)
}

/// Where a card on a call goes next from a link fading as `measured` says
/// (echoes lost lately, and its signal), and says why: to another access
/// point it gives way to, or a look where it loses echoes and hears none
/// worth it, once each `fading::LOOKS`. Its last give-way is followed first, so one never
/// reached is kept off and said.
fn given(
    chooser: &mut Chooser,
    now: boot::Instant,
    on: &Joined,
    around: &[Heard],
    measured: (usize, Option<i32>),
) -> Option<Next> {
    chooser.followed(now, &on.point);
    if let Some((unreached, lasts)) = chooser.unreached() {
        println!("<6>{}", kept_off(on, &unreached, lasts));
    }
    if chooser.began_holding() {
        println!("<6>{}", holding(on));
    }
    let gone = measured.0 >= fading::GONE;
    if !chooser.may_give_way(now, gone) {
        return None;
    }
    let kept_off = |point: &str| chooser.call_keeps_off(point, now, gone);
    let way = fading::giving_way((&on.point, on.security), measured, around, kept_off);
    // Losing as the machine's cable fell, the card holds and looks for no
    // other, as the minute's choice does and for its reason
    // (`Chooser::choose`): the loss is likely past every access point. A
    // link lately heard fainter than `fading::FADED` gives way all the
    // same, as a card carried off its cable loses to the distance.
    let faint = fading::heard_lately(&on.point, measured.1, around)
        .is_some_and(|signal| signal < fading::FADED);
    if let Way::To(Giving {
        why: Why::Lossy(lost),
        ..
    })
    | Way::Nowhere(Why::Lossy(lost)) = way
        && chooser.cable_has_fallen()
        && !faint
    {
        if chooser.call_held_as_the_cable_fell(true) {
            let lost = format!("{lost} echoes in {} s", fading::WINDOW.as_secs());
            println!("<6>{}", held_as_the_cable_fell(on, &lost, FELL_IN_CALL));
        }
        return None;
    }
    chooser.call_held_as_the_cable_fell(false);
    // Losing on the point it gave way to for loss, as on the one it left,
    // the card holds and looks for no other: no move escapes the network's
    // own loss, and each takes the call off its link a while.
    if let Way::To(Giving {
        why: Why::Lossy(lost),
        ..
    })
    | Way::Nowhere(Why::Lossy(lost)) = way
        && let Some(from) = chooser.shares_loss(&on.point, now)
    {
        if chooser.loss_shared(true) {
            println!(
                "<6>{} stays on {} during a call though it lost {lost} echoes in {} s, as it \
                 gave way from {from} losing them too, so the loss is likely the network's",
                on.card,
                on.point,
                fading::WINDOW.as_secs()
            );
        }
        return None;
    }
    chooser.loss_shared(false);
    match way {
        Way::Holds => {
            chooser.stranded(false);
            None
        }
        Way::To(giving) => {
            println!("<6>{}", gave_way(on, &giving));
            chooser.gave_way(now, (&on.point, &giving.to), giving.why);
            chooser.stranded(false);
            Some(Next::Move(giving.to))
        }
        // Only a losing link looks: a look takes the card off its channel
        // 5 to 6 s, which a faint link still carrying the call would
        // lose in echoes it otherwise kept, each `fading::LOOKS`.
        Way::Nowhere(why) => {
            if matches!(why, Why::Lossy(_)) && chooser.looks_in_call(now) {
                println!(
                    "<6>{} looks for an access point to give way to, as {}",
                    on.card,
                    fading_as(on, &why)
                );
                chooser.stranded(true);
                return Some(Next::Look);
            }
            if chooser.stranded(true) {
                let kept: Vec<&str> = around
                    .iter()
                    .map(|heard| heard.bssid.as_str())
                    .filter(|point| *point != on.point && chooser.call_keeps_off(point, now, gone))
                    .collect();
                println!("<6>{}", stranded(on, &why, &kept));
            }
            None
        }
    }
}

/// That a card on a call holds its give-ways a settle, as a second within
/// the hour never got there, which otherwise reads as a call left losing
/// with nothing said of why.
fn holding(on: &Joined) -> String {
    format!(
        "{} gives way during a call only once its link is gone for {} minutes, as a second \
         give-way within an hour never got there",
        on.card,
        choose::SETTLE.as_secs() / 60
    )
}

/// That a card on a call is fading with nowhere to give way to, naming
/// what it hears but keeps off, so a keep-off that strands a call is
/// seen in the journal.
fn stranded(on: &Joined, why: &Why, kept: &[&str]) -> String {
    let keeping = if kept.is_empty() {
        String::new()
    } else {
        format!(", keeping off {}", kept.join(", "))
    };
    format!(
        "{} is fading during a call, as {}, and hears nowhere to give way to{keeping}",
        on.card,
        fading_as(on, why)
    )
}

/// Why a card on a call gives way to another access point.
fn gave_way(on: &Joined, giving: &Giving) -> String {
    format!(
        "{} gives way to {}, heard at {} dBm, during a call, as {}",
        on.card,
        giving.to,
        giving.heard,
        fading_as(on, &giving.why)
    )
}

/// How a card's link is fading, said after "as".
fn fading_as(on: &Joined, why: &Why) -> String {
    match why {
        Why::Lossy(lost) => format!(
            "{} lost {lost} echoes in {} s",
            on.point,
            fading::WINDOW.as_secs()
        ),
        Why::Faint(signal) => format!("{} has faded to {signal} dBm", on.point),
    }
}

/// The access points of its network a card's choice weighs besides its
/// own, each with how loud it's heard, as the journal says each minute: a
/// point wpa_supplicant has forgotten is in none, so a test reads what
/// wifid chose among from wifid's own word rather than the kernel's scans.
fn weighed(others: &[Other], own: &str) -> String {
    let heard: Vec<String> = others
        .iter()
        .filter(|other| other.point != own)
        .map(|other| format!("{} at {} dBm", other.point, other.signal))
        .collect();
    if heard.is_empty() {
        "no other access point".to_owned()
    } else {
        heard.join(", ")
    }
}

/// What a card does next, where it doesn't stay as it is.
#[derive(Debug, PartialEq)]
enum Next {
    /// Moves to this access point.
    Move(String),
    /// Looks for another of its network.
    Look,
}

/// Asks a card's chooser where it should be, from what it's on carried and
/// what it hears of its network, and says why where it moves.
fn chosen(
    chooser: &mut Chooser,
    now: boot::Instant,
    (on, measured): (&Joined, &Measured),
    (around, warned): (&[Heard], Option<&str>),
    known: &Known<'_>,
    call: bool,
) -> Option<Next> {
    let here = around.iter().find(|heard| heard.bssid == on.point)?;
    let loaded = choose::loaded(measured);
    // The card's own point goes along too, since how busy it says its
    // channel is tells the chooser whether there's more room elsewhere.
    let (others, whence): (Vec<Other>, Vec<Option<Whence>>) = around
        .iter()
        .map(|heard| {
            let own = heard.bssid == on.point;
            let known = known(&heard.bssid, heard.signal, Asked { own, loaded });
            let whence = known.as_ref().map(|(_, whence)| *whence);
            let other = Other {
                point: heard.bssid.clone(),
                signal: heard.signal,
                busy: heard.radio.load.map(|load| load.busy),
                frequency: heard.frequency,
                measured: known.map(|(measured, _)| measured),
            };
            (other, whence)
        })
        .unzip();
    let card = (&*on.point, measured, here.signal, here.frequency);
    let busy = here.radio.load.map(|load| load.busy);
    let from = (measured, here.frequency, busy);
    chooser.followed(now, &on.point);
    println!("<7>{} weighs {}", on.card, weighed(&others, &on.point));
    let choice = chooser.choose(now, card, &others, call);
    for aside in asides(chooser, on, measured, here.signal) {
        println!("<6>{aside}");
    }
    match choice {
        Choice::Stay => None,
        Choice::Try(to) => {
            let at = others.iter().position(|other| other.point == to)?;
            let why = tried(on, from, &others[at], whence[at]);
            println!("<6>{why}");
            Some(Next::Move(to))
        }
        // A trial's way back is to the point it began on, which the
        // chooser keeps itself and may since have warned it drops the
        // card, so it isn't taken to that one. One merely unheard is gone
        // back to all the same, as the roam looks for it: by a trial's end
        // wpa_supplicant has often forgotten the point left. Why it would
        // have gone is taken all the same, so it isn't said of a later way
        // back.
        Choice::Back(to) if warned.is_some_and(|point| point.eq_ignore_ascii_case(&to)) => {
            chooser.went_back();
            println!(
                "<6>{} stays on {} rather than go back to {to}, which warned it drops the card",
                on.card, on.point
            );
            None
        }
        Choice::Back(to) => {
            println!("<6>{}", said_back(chooser, now, (on, measured), &to));
            Some(Next::Move(to))
        }
        Choice::Look => {
            // A card held on its wider band looks while it hears narrower
            // radios, which it may not take. One hearing none says so only
            // once the look ends (`asides`), as what it's read before is
            // wpa_supplicant's last list, which may be old or empty.
            let hears = if others.iter().any(|other| other.point != on.point) {
                "it hears none of its network it may take off its wider band"
            } else {
                "its last list holds no other of its network"
            };
            println!(
                "<6>{} looks for another access point, as {} carried {} at p95 with {:.1}% \
                 lost, and {hears}",
                on.card,
                on.point,
                measure::ms(measured.p95),
                measured.lost
            );
            Some(Next::Look)
        }
        Choice::LookWider => {
            println!(
                "<6>{} looks for an access point on 5 GHz, as {} carried {} at p95 on {} MHz, \
                 and it hears none of its network there within reach",
                on.card,
                on.point,
                measure::ms(measured.p95),
                here.frequency
            );
            Some(Next::Look)
        }
        Choice::LookQuieter => {
            println!(
                "<6>{} looks for a quieter channel, as {} says its own is {}% busy, and it \
                 hears none of its network quieter within reach",
                on.card,
                on.point,
                busy.unwrap_or_default()
            );
            Some(Next::Look)
        }
    }
}

/// Has every card look, and hands this one back to be chosen for as soon
/// as the look ends: on 16 Nov 2026 a card on a point carrying 77 to 106
/// ms at p95 heard another within 12 s of looking, and waited out the
/// rest of the minute there. wpa_supplicant forgets an access point it
/// hasn't heard for 3 minutes, and nothing else looks while a card is on
/// its network, so on 15 Nov 2026 a card on one carrying 44 to 52 ms at
/// p95 heard no other, though one 15 minutes before had carried 15.
async fn look(
    asks: mpsc::Sender<Ask>,
    air: watch::Receiver<State>,
    card: String,
    back: mpsc::Sender<Back>,
) {
    match acts::look(&asks, air).await {
        // Wifid stopping is the only way the channel closes, so a card
        // not handed back then has nothing to be chosen for.
        Ok(true) => {
            let _ = back.send(Back::Looked(card)).await;
        }
        Ok(false) => println!("<6>{card}'s look didn't end in time to choose again at once"),
        Err(refused) => {
            eprintln!("<4>{card} couldn't look for another access point: {refused:?}");
        }
    }
}

/// Moves a card to the access point chosen at `asked` as the roam act
/// does, looking for it first where it's gone unheard, and hands back how
/// the move came out, as `Back` says. It's asked as made `way`.
async fn roam(
    (asks, air): (mpsc::Sender<Ask>, watch::Receiver<State>),
    card: String,
    (to, asked, way): (String, boot::Instant, cost::Way),
    back: mpsc::Sender<Back>,
) {
    let answer = match acts::roam(&asks, air, &to, way).await {
        Ok(()) => Back::Answered { card, to, asked },
        Err(refused) => {
            eprintln!("<4>{card} couldn't move to {to}: {refused:?}");
            if refused == Refused::NotNearby {
                Back::OutOfReach { card, to, asked }
            } else {
                Back::Refused { card, to, asked }
            }
        }
    };
    // As with a look, the channel closes only as wifid stops.
    let _ = back.send(answer).await;
}

/// What the journal says beside the choice itself, each said once: an
/// access point kept off as a move never reached it, a narrower one a
/// wider band holding well keeps off, a failing link held as the card was
/// just sent back there, a losing link held as the machine's cable lost
/// its reach within the span, a keep-off giving way to a failing link, one
/// a trial standing as the usual ended early, one lifted as the point
/// gone back to lost alike to the trial, and no other of the network heard
/// once a look ended.
fn asides(chooser: &mut Chooser, on: &Joined, measured: &Measured, signal: i16) -> Vec<String> {
    let mut said = Vec::new();
    if let Some((unreached, lasts)) = chooser.unreached() {
        said.push(kept_off(on, &unreached, lasts));
    }
    if let Some(narrower) = chooser.began_keeping_wide() {
        said.push(kept_wide(on, measured, signal, &narrower));
    }
    if let Some(point) = chooser.held() {
        said.push(format!(
            "{} stays on {point} though it loses {:.1}%, as it was sent back there under {} s \
             ago and echoes lost on the way may be among them",
            on.card,
            measured.lost,
            measure::SPAN.as_secs()
        ));
    }
    if chooser.held_as_the_cable_fell().is_some() {
        let lost = format!("{:.1}% of its echoes", measured.lost);
        said.push(held_as_the_cable_fell(on, &lost, FELL_LATELY));
    }
    if let Some(point) = chooser.yielded() {
        said.push(format!(
            "{} may try {point} though it kept it off, as its link on {} has failed a whole \
             span",
            on.card, on.point
        ));
    }
    if let Some((point, from)) = chooser.freed() {
        said.push(format!(
            "{} no longer keeps off {point}, as it carried as {from} usually does",
            on.card
        ));
    }
    if let Some(point) = chooser.unheard() {
        said.push(format!(
            "{} hears no other of its network after looking, so stays on {point}, which \
             carried {} at p95 with {:.1}% lost",
            on.card,
            measure::ms(measured.p95),
            measured.lost
        ));
    }
    if let Some(lifted) = chooser.lifted() {
        said.push(format!(
            "{} no longer keeps off {}, as {} lost {:.1}% over its first span back against \
             the {:.1}% lost on trial, so the loss was behind both",
            on.card, lifted.point, lifted.from, lifted.back, lifted.tried
        ));
    }
    said
}

/// That a card stays on a link that lost this much, as the machine's
/// cable fell `within` this long ago (`State::cables`), so a card left
/// on a point losing a third of its echoes is seen in the journal with
/// why.
fn held_as_the_cable_fell(on: &Joined, lost: &str, within: Duration) -> String {
    format!(
        "{} stays on {} though it lost {lost}, as the machine's cable stopped reaching within \
         the last {} s, so the loss is likely the network's, which no move escapes",
        on.card,
        on.point,
        within.as_secs()
    )
}

/// Why a card keeps off an access point it was moved to: it's somewhere
/// else since, whether the move failed or something moved it on, and the
/// chooser can't tell which. A keep-off longer than the hour a miss holds
/// was there before it, and runs on, but holds against a failing link for
/// that hour alone (`choose::keep_off_unreached`), which the line says.
fn kept_off(on: &Joined, unreached: &str, lasts: Duration) -> String {
    let firmly = firm_for(lasts, &on.point);
    format!(
        "{} keeps off {unreached} for {}, as it's on {} rather than there since it was \
         moved{firmly}",
        on.card,
        how_long(lasts),
        on.point
    )
}

/// What a keep-off longer than the hour it holds against a failing link
/// says of that hour (`choose::SPURNED`), the same wherever it's said, so
/// one search finds when a failing link `on` may next leave for the point.
/// It's judged to the minute the journal says lengths in, so one with 60
/// minutes and some seconds left says nothing it would read twice.
fn firm_for(lasts: Duration, on: &str) -> String {
    let minutes = |lasts: Duration| lasts.as_secs() / 60;
    if minutes(lasts) <= minutes(choose::SPURNED) {
        return String::new();
    }
    format!(
        ", or for {} should {on} fail a whole span",
        how_long(choose::SPURNED)
    )
}

/// A keep-off's length as the journal says it: in minutes under two
/// hours, and in hours from there, with the minutes past them, as one set
/// at a back is a whole number of hours and what's left of it when a
/// move misses its point is not.
pub fn how_long(lasts: Duration) -> String {
    let minutes = lasts.as_secs() / 60;
    if minutes < 120 {
        return format!("{minutes} minutes");
    }
    let (hours, past) = (minutes / 60, minutes % 60);
    match past {
        0 => format!("{hours} hours"),
        1 => format!("{hours} hours and 1 minute"),
        _ => format!("{hours} hours and {past} minutes"),
    }
}

/// Why a card keeps to its wider band where it would once have tried a
/// narrower one, heard as the hold heard it, and its middle echo, which
/// past `STEADY` at rest would have let it go.
fn kept_wide(on: &Joined, measured: &Measured, signal: i16, narrower: &str) -> String {
    format!(
        "{} keeps to {} on its wider band rather than try {narrower}, as it loses {:.1}% \
         heard at {} dBm, its middle {}",
        on.card,
        on.point,
        measured.lost,
        choose::heard(measured, signal),
        measure::ms(measured.p50)
    )
}

/// What the journal says of a card the chooser has just sent back from the
/// point it tried: why, and whether it now keeps that point off.
fn said_back(
    chooser: &mut Chooser,
    now: boot::Instant,
    (on, measured): (&Joined, &Measured),
    to: &str,
) -> String {
    let why = chooser.went_back();
    let kept = chooser.kept_for(&on.point, now);
    went_back(on, measured, to, (why.as_ref(), kept))
}

/// Why a card goes back from a trial: what the point tried carried, and
/// what it was judged against, so a trial judged on what the point left
/// usually carries can be read from the journal, and whether the card
/// keeps off the point tried.
fn went_back(
    on: &Joined,
    measured: &Measured,
    to: &str,
    (why, kept): (Option<&Against>, Option<Duration>),
) -> String {
    let carried = format!(
        "{} carried {} at p95 with {:.1}% lost",
        on.point,
        measure::ms(measured.p95),
        measured.lost
    );
    let spurned = kept.map_or_else(String::new, |lasts| {
        format!("; it keeps off {} for {}", on.point, how_long(lasts))
    });
    // A keep-off for carrying worse holds against a failing link for its
    // first hour alone (choose.rs), which a longer one says.
    let firmly = format!(
        "{spurned}{}",
        kept.map_or_else(String::new, |lasts| firm_for(lasts, to))
    );
    let because = match why {
        Some(Against::Worse(than)) => format!(
            "{carried}, worse than the {} with {:.1}% lost {to} carried before{firmly}",
            measure::ms(than.p95),
            than.lost
        ),
        Some(Against::Usually(than)) => {
            // The usual is as loaded as the minute: under load what the
            // point carried loaded at any hour, else idle at this hour.
            let when = if choose::loaded(measured) {
                "under load"
            } else {
                "at this hour"
            };
            // A failing link leaves for the point tried once a whole span
            // on whatever point the card is on says so (choose.rs).
            let after = if kept.is_some() {
                format!(
                    "{spurned} unless the card's link fails a whole span, having gone \
                     back from it once already"
                )
            } else {
                format!(
                    "; it may try {} again once settled, or sooner should {to} fail a whole span",
                    on.point
                )
            };
            format!(
                "{carried}, worse than the {} {to} usually carries {when} at p95, with the \
                 {:.1}% lost it carried before{after}",
                measure::ms(than.p95),
                than.lost
            )
        }
        Some(Against::Slowed(before)) => format!(
            "{} moved {} Mbit/s under load, where {to} moved {before}{firmly}",
            on.point,
            measured.moving.unwrap_or(0)
        ),
        Some(Against::Badly) => format!("{carried}, badly for a wider band's room{firmly}"),
        Some(Against::CutOff) => format!("{carried}, cut off there too{firmly}"),
        None => carried,
    };
    format!("{} goes back to {to}, as {because}", on.card)
}

/// Why a card tries another access point: what the one it's on carried,
/// what was known of the other, and from where, and whether it's to a
/// wider or narrower band or a quieter channel.
fn tried(
    on: &Joined,
    (measured, frequency, busy): (&Measured, u32, Option<u8>),
    to: &Other,
    whence: Option<Whence>,
) -> String {
    let known = match (&to.measured, whence) {
        (Some(known), Some(Whence::Learned)) => {
            format!(
                "carried {} at p95 at this hour before",
                measure::ms(known.p95)
            )
        }
        (Some(known), Some(Whence::JustLeft)) => {
            format!(
                "carried {} at p95 at worst, over this hour and the one before",
                measure::ms(known.p95)
            )
        }
        (Some(known), Some(Whence::Loaded)) => {
            format!(
                "carried {} at p95 under load before",
                measure::ms(known.p95)
            )
        }
        (Some(known), _) => format!(
            "carried {} at p95 in the last two minutes",
            measure::ms(known.p95)
        ),
        (None, _) => format!("is untried, heard at {} dBm", to.signal),
    };
    let room = match (busy, to.busy) {
        // Carried to another room, the card goes by loudness first, which
        // is what the line must say, as what was known of the faint point
        // it passed over was quicker.
        _ if measured
            .signal
            .is_some_and(|own| choose::strayed_to((own, frequency), to)) =>
        {
            format!(
                ", where {} is heard at {} dBm",
                on.point,
                measured.signal.unwrap_or_default()
            )
        }
        _ if choose::wider(to.frequency, frequency) => ", on a wider band".to_owned(),
        _ if choose::wider(frequency, to.frequency)
            && choose::resting(measured)
            && !choose::badly(measured) =>
        {
            // The slow air that let it leave: a middle past `STEADY` or a
            // channel past `BUSIEST`.
            let channel =
                busy.map_or_else(String::new, |busy| format!(", its channel {busy}% busy"));
            format!(
                ", on a narrower band, as the card moves little, its middle {}{channel}",
                measure::ms(measured.p50)
            )
        }
        _ if choose::wider(frequency, to.frequency) && choose::loaded(measured) => {
            ", on a narrower band, during a download".to_owned()
        }
        (Some(busy), Some(theirs))
            if busy > choose::BUSIEST
                && choose::quieter(theirs, busy)
                && to.measured.is_none()
                && !choose::badly(measured) =>
        {
            format!(", on a channel {theirs}% busy rather than {busy}%")
        }
        _ => String::new(),
    };
    format!(
        "{} tries {}, as {} carried {} at p95 with {:.1}% lost, and {} {known}{room}",
        on.card,
        to.point,
        on.point,
        measure::ms(measured.p95),
        measured.lost,
        to.point
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use super::*;
    use crate::arrive::Arrivals;
    use crate::learn::{self, Here};
    use crate::measure::tests::joined;
    use crate::measure::{Counts, Echo};
    use crate::radio::{Load, Radio};
    use crate::state::Security;
    use crate::transition::Heed;

    const DESK: &str = "02:00:00:00:a4:00";
    const HALL: &str = "02:00:00:00:a6:00";
    const NEAR: &str = "02:00:00:00:a5:00";

    fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    /// The boot instant this long after boot, as what's learned is timed.
    fn after_boot(since: Duration) -> boot::Instant {
        let read = boot::Instant::now();
        read - read.since_boot() + since
    }

    fn heard(bssid: &str, signal: i16) -> Heard {
        Heard {
            name: "Lantern".into(),
            security: Security::Personal,
            signal,
            bssid: bssid.into(),
            frequency: 2437,
            age: 3,
            radio: Radio::default(),
        }
    }

    #[test]
    fn each_minute_says_the_points_the_choice_weighs_besides_its_own() {
        let other = |point: &str, signal| Other {
            point: point.into(),
            signal,
            busy: None,
            frequency: 2437,
            measured: None,
        };
        let around = [other(DESK, -60), other(HALL, -72), other(NEAR, -55)];
        assert_eq!(
            weighed(&around, DESK),
            format!("{HALL} at -72 dBm, {NEAR} at -55 dBm")
        );
        assert_eq!(weighed(&around[..1], DESK), "no other access point");
    }

    fn carried(p95: u64) -> Measured {
        Measured {
            echoes: 120,
            p50: None,
            p95: Some(ms(p95)),
            lost: 0.0,
            retried: Some(0.0),
            failed: Some(0.0),
            signal: None,
            moving: Some(200),
            room: None,
        }
    }

    /// What a card carried bringing little down.
    fn idle(p95: u64) -> Measured {
        Measured {
            moving: Some(10),
            ..carried(p95)
        }
    }

    /// What the hall carried for ten minutes at eight in the evening,
    /// idle.
    fn the_hall_at_eight(dir: &Path, p95: u64) -> Learned {
        let mut learned = Learned::kept_in(&dir.join("carried"));
        hall_carried(&mut learned, 20, &idle(p95));
        learned
    }

    /// Figures asked for another point, idle or under load, and for the
    /// card's own.
    const IDLE: Asked = Asked {
        own: false,
        loaded: false,
    };
    const LOADED: Asked = Asked {
        own: false,
        loaded: true,
    };
    const OWN: Asked = Asked {
        own: true,
        loaded: false,
    };

    /// What the hall carried for ten minutes at this hour.
    fn hall_carried(learned: &mut Learned, hour: u8, measured: &Measured) {
        point_carried(learned, HALL, hour, measured);
    }

    /// What an access point carried for ten minutes at this hour.
    fn point_carried(learned: &mut Learned, point: &str, hour: u8, measured: &Measured) {
        let here = Here {
            network: "Lantern",
            point,
            hour,
            signal: -50,
            trusted: true,
            booted: Duration::ZERO,
        };
        for _ in 0..10 {
            learned.carried(&here, measured).unwrap();
        }
    }

    /// Has a card look, the main loop answering that it's looking and
    /// ending the look or not, and says which card was handed back to be
    /// chosen for again before the look's end, and which after, if any.
    async fn looked_with(ending: bool) -> (Option<Back>, Option<Back>) {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, mut ended) = mpsc::channel(1);
        let (state, air) = watch::channel(State::default());
        let looking = tokio::spawn(look(asks, air, "wlan0".into(), back));
        let Some(Ask::Scan { done }) = taken.recv().await else {
            panic!("asked for something other than a look");
        };
        done.send(Ok(())).expect("answered");
        tokio::task::yield_now().await;
        let before = ended.try_recv().ok();
        if ending {
            state.send_modify(State::look_ended);
        }
        looking.await.expect("looked");
        (before, ended.try_recv().ok())
    }

    #[tokio::test(start_paused = true)]
    async fn a_card_is_chosen_for_again_once_its_look_ends() {
        let (before, after) = looked_with(true).await;

        assert_eq!(before, None, "not as the look began");
        assert_eq!(after, Some(Back::Looked("wlan0".into())), "once it ended");
    }

    /// Has a card move to the hall as asked at `asked`, the main loop
    /// refusing to ready it so, and says what came back of the move.
    async fn refused_with(refused: Refused, asked: boot::Instant) -> Option<Back> {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, mut came) = mpsc::channel(1);
        let (_state, air) = watch::channel(State::default());
        let to = (HALL.into(), asked, cost::Way::Chosen);
        let moving = tokio::spawn(roam((asks, air), "wlan0".into(), to, back));
        let Some(Ask::Ready { done, .. }) = taken.recv().await else {
            panic!("asked for something other than readying the move");
        };
        done.send(Err(refused)).expect("answered");
        moving.await.expect("moved");
        came.try_recv().ok()
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_refused_before_it_began_is_handed_back() {
        let busy = Refused::Failed {
            reason: "wlan0 is on its way back".into(),
        };
        let asked = boot::Instant::now();

        assert_eq!(
            refused_with(busy, asked).await,
            Some(Back::Refused {
                card: "wlan0".into(),
                to: HALL.into(),
                asked
            }),
            "a move wifid refused wasn't handed back to its chooser as the one asked"
        );
        assert!(
            matches!(
                refused_with(Refused::NotJoined, asked).await,
                Some(Back::Refused { .. })
            ),
            "a move refused with the card off its network wasn't handed back"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_that_began_is_answered_as_the_one_asked() {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, mut came) = mpsc::channel(1);
        let (_state, air) = watch::channel(State::default());
        let asked = boot::Instant::now();
        let to = (HALL.into(), asked, cost::Way::Fading);
        let moving = tokio::spawn(roam((asks, air), "wlan0".into(), to, back));
        let Some(Ask::Ready { done, .. }) = taken.recv().await else {
            panic!("asked for something other than readying the move");
        };
        done.send(Ok(())).expect("answered");
        // No look ends, so the move is asked once `READYING` passes.
        let Some(Ask::Roam { done, way, .. }) = taken.recv().await else {
            panic!("the point wasn't moved to once readied");
        };
        done.send(Ok(())).expect("answered");
        moving.await.expect("moved");
        assert_eq!(way, cost::Way::Fading, "the move was asked as another way");

        assert_eq!(
            came.try_recv().ok(),
            Some(Back::Answered {
                card: "wlan0".into(),
                to: HALL.into(),
                asked
            }),
            "a move that began wasn't answered, so its give-way would never be followed"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_to_a_point_unheard_after_a_look_is_handed_back_as_out_of_reach() {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, mut came) = mpsc::channel(1);
        let (state, air) = watch::channel(State::default());
        let asked = boot::Instant::now();
        let to = (HALL.into(), asked, cost::Way::Chosen);
        let moving = tokio::spawn(roam((asks, air), "wlan0".into(), to, back));
        let Some(Ask::Ready { done, .. }) = taken.recv().await else {
            panic!("asked for something other than readying the move");
        };
        done.send(Err(Refused::NotNearby)).expect("answered");
        // The main loop starts the look and answers at once, and the move
        // is asked once it ends, refused as nothing hears the hall still.
        let Some(Ask::Scan { done }) = taken.recv().await else {
            panic!("an unheard point wasn't looked for");
        };
        done.send(Ok(())).expect("answered");
        tokio::task::yield_now().await;
        state.send_modify(State::look_ended);
        let Some(Ask::Roam { done, .. }) = taken.recv().await else {
            panic!("the point wasn't moved to once the look ended");
        };
        done.send(Err(Refused::NotNearby)).expect("answered");
        moving.await.expect("moved");

        assert_eq!(
            came.try_recv().ok(),
            Some(Back::OutOfReach {
                card: "wlan0".into(),
                to: HALL.into(),
                asked
            }),
            "a point out of reach wasn't handed back as one, for its chooser to follow a give-way \
             or forget a way back"
        );
    }

    /// How wpa_supplicant fails a move or a look it was asked for.
    fn failed() -> Refused {
        Refused::Failed {
            reason: "wpa_supplicant didn't answer".into(),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_refused_once_readied_is_handed_back() {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, mut came) = mpsc::channel(1);
        let (_state, air) = watch::channel(State::default());
        let asked = boot::Instant::now();
        let to = (HALL.into(), asked, cost::Way::Chosen);
        let moving = tokio::spawn(roam((asks, air), "wlan0".into(), to, back));
        let Some(Ask::Ready { done, .. }) = taken.recv().await else {
            panic!("asked for something other than readying the move");
        };
        done.send(Ok(())).expect("answered");
        // No look ends here, so the move waits out its readying before it's
        // asked, which paused time passes at once, as nothing else is due.
        let Some(Ask::Roam { done, .. }) = taken.recv().await else {
            panic!("the readied move wasn't asked once its readying passed");
        };
        done.send(Err(failed())).expect("answered");
        moving.await.expect("moved");

        assert_eq!(
            came.try_recv().ok(),
            Some(Back::Refused {
                card: "wlan0".into(),
                to: HALL.into(),
                asked
            }),
            "a move refused once readied wasn't handed back to its chooser"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_move_whose_look_for_a_point_unheard_is_refused_is_handed_back() {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, mut came) = mpsc::channel(1);
        let (_state, air) = watch::channel(State::default());
        let asked = boot::Instant::now();
        let to = (HALL.into(), asked, cost::Way::Chosen);
        let moving = tokio::spawn(roam((asks, air), "wlan0".into(), to, back));
        let Some(Ask::Ready { done, .. }) = taken.recv().await else {
            panic!("asked for something other than readying the move");
        };
        done.send(Err(Refused::NotNearby)).expect("answered");
        let Some(Ask::Scan { done }) = taken.recv().await else {
            panic!("an unheard point wasn't looked for");
        };
        done.send(Err(failed())).expect("answered");
        moving.await.expect("moved");

        assert_eq!(
            came.try_recv().ok(),
            Some(Back::Refused {
                card: "wlan0".into(),
                to: HALL.into(),
                asked
            }),
            "a move whose look was refused wasn't handed back to its chooser"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_card_whose_look_never_ends_waits_for_its_next_minute() {
        let (_, again) = looked_with(false).await;

        assert_eq!(again, None, "its look never ended");
    }

    #[test]
    fn an_access_point_not_measured_lately_is_known_by_what_it_carried_at_this_hour() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 15);
        let lately = Measures::default();

        let at_eight = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(Duration::ZERO), 20),
        );
        // An hour past the card's last minute on the hall, the hour just
        // gone no longer stands for it (`Learned::just_left`).
        let at_nine = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(learn::LEFT_WITHIN), 21),
        );

        let (hall, whence) = at_eight(HALL, -50, IDLE).expect("the hall was learned at eight");
        assert_eq!(hall.p95, Some(ms(15)), "what it carried then is known");
        assert_eq!(whence, Whence::Learned, "and known as learned");
        assert_eq!(
            at_nine(HALL, -50, IDLE),
            None,
            "nothing was learned at nine"
        );
    }

    #[test]
    fn under_load_an_access_point_is_known_by_what_it_carried_under_load() {
        let dir = tempfile::tempdir().unwrap();
        let mut learned = the_hall_at_eight(dir.path(), 15);
        hall_carried(&mut learned, 3, &carried(80));
        let lately = Measures::default();

        let known = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(Duration::ZERO), 20),
        );

        let (hall, whence) = known(HALL, -50, LOADED).expect("the hall was learned under load");
        assert_eq!(
            hall.p95,
            Some(ms(80)),
            "what it carried under load, at any hour"
        );
        assert_eq!(whence, Whence::Loaded, "and known as learned under load");
        let (hall, _) = known(HALL, -50, IDLE).expect("the hall was learned idle");
        assert_eq!(hall.p95, Some(ms(15)), "idle, what it carried idle");
        let own = Asked {
            own: true,
            ..LOADED
        };
        let (hall, whence) = known(HALL, -50, own).expect("the card's own was learned");
        assert_eq!(hall.p95, Some(ms(80)), "the card's own under load too");
        assert_eq!(whence, Whence::Loaded);
    }

    #[test]
    fn under_load_an_access_point_learned_to_carry_badly_idle_is_known_by_it() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 119);
        let lately = Measures::default();

        let known = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(Duration::ZERO), 20),
        );

        let (hall, whence) = known(HALL, -50, LOADED).expect("119 ms idle is slow loaded");
        assert_eq!(hall.p95, Some(ms(119)), "so it isn't tried as untried");
        assert_eq!(whence, Whence::Learned);
        let own = Asked {
            own: true,
            ..LOADED
        };
        let (own, _) = known(HALL, -50, own).expect("the card's own is known by it too");
        assert_eq!(
            own.p95,
            Some(ms(119)),
            "so a download queued on it weighs another by its floor, not the minute"
        );
    }

    #[test]
    fn under_load_a_point_quick_idle_but_lossy_is_kept_off_yet_no_floor_of_its_own() {
        let dir = tempfile::tempdir().unwrap();
        let mut learned = Learned::kept_in(&dir.path().join("carried"));
        let lossy = Measured {
            lost: 3.0,
            ..idle(15)
        };
        hall_carried(&mut learned, 20, &lossy);
        let lately = Measures::default();

        let known = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(Duration::ZERO), 20),
        );

        let (hall, _) = known(HALL, -50, LOADED).expect("a lossy point isn't tried blind");
        assert_eq!(hall.p95, Some(ms(15)), "so it's known by what it lost");
        let own = Asked {
            own: true,
            ..LOADED
        };
        assert_eq!(
            known(HALL, -50, own),
            None,
            "but 15 ms is no floor on a download, which it would hold however slow"
        );
    }

    #[test]
    fn under_load_the_cards_own_idle_figure_is_a_floor_only_past_slow() {
        let floor = |p95| {
            let dir = tempfile::tempdir().unwrap();
            let learned = the_hall_at_eight(dir.path(), p95);
            let lately = Measures::default();
            let known = known(
                &lately,
                &learned,
                (Instant::now(), after_boot(Duration::ZERO), 20),
            );
            let own = Asked {
                own: true,
                ..LOADED
            };
            known(HALL, -50, own).and_then(|(measured, _)| measured.p95)
        };

        assert_eq!(floor(40), None, "40 ms idle is no floor");
        assert_eq!(floor(41), Some(ms(41)), "41 is");
    }

    #[test]
    fn under_load_nothing_learned_idle_is_gone_by() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 15);
        let lately = Measures::default();

        let known = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(Duration::ZERO), 20),
        );

        assert_eq!(
            known(HALL, -50, LOADED),
            None,
            "15 ms idle says nothing of a download"
        );
    }

    #[test]
    fn what_an_access_point_carried_lately_under_another_load_is_not_gone_by() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 15);
        let mut lately = Measures::default();
        let start = Instant::now();
        for second in 0..100 {
            let at = start + Duration::from_secs(second);
            lately.echoed(HALL, at, Echo::Answered(ms(40)));
            let counts = Counts {
                sent: 0,
                retries: 0,
                failed: 0,
                signal: Some(-50),
                average: None,
                moved: Some(second * 12_500_000),
                link: None,
            };
            lately.counted(HALL, at, counts);
        }

        let known = known(
            &lately,
            &learned,
            (
                start + Duration::from_secs(99),
                after_boot(Duration::ZERO),
                20,
            ),
        );

        let (hall, whence) = known(HALL, -50, IDLE).expect("the hall was learned idle");
        assert_eq!(hall.p95, Some(ms(15)), "40 ms moving 100 Mbit/s isn't idle");
        assert_eq!(whence, Whence::Learned);
        let (hall, whence) = known(HALL, -50, LOADED).expect("the hall was measured lately");
        assert_eq!(
            hall.p95,
            Some(ms(40)),
            "under load it's what it carried lately"
        );
        assert_eq!(whence, Whence::Lately);
    }

    #[test]
    fn the_card_s_own_access_point_is_known_by_what_it_usually_carries() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 15);
        let mut lately = Measures::default();
        let start = Instant::now();
        for second in 0..100 {
            let at = start + Duration::from_secs(second);
            lately.echoed(HALL, at, Echo::Answered(ms(40)));
        }

        let known = known(
            &lately,
            &learned,
            (
                start + Duration::from_secs(99),
                after_boot(Duration::ZERO),
                20,
            ),
        );

        let (hall, whence) = known(HALL, -50, OWN).expect("the hall was learned");
        assert_eq!(
            hall.p95,
            Some(ms(15)),
            "its last two minutes are the card's own"
        );
        assert_eq!(whence, Whence::Learned);
    }

    #[test]
    fn what_an_access_point_carried_lately_outweighs_what_it_learned() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 15);
        let mut lately = Measures::default();
        let start = Instant::now();
        for second in 0..100 {
            let at = start + Duration::from_secs(second);
            lately.echoed(HALL, at, Echo::Answered(ms(40)));
        }

        let known = known(
            &lately,
            &learned,
            (
                start + Duration::from_secs(99),
                after_boot(Duration::ZERO),
                20,
            ),
        );

        let (hall, whence) = known(HALL, -50, IDLE).expect("the hall was measured lately");
        assert_eq!(hall.p95, Some(ms(40)), "what it carried lately is known");
        assert_eq!(whence, Whence::Lately, "and known as measured lately");
    }

    /// The access point a card left at 10:03 on 27 Nov 2026 for carrying
    /// badly, on 2.4 GHz, and the one it tried on 5 GHz.
    const LEFT_AT_TEN: &str = "02:00:00:00:27:00";
    const TRIED_AT_TEN: &str = "02:00:00:00:28:00";

    /// How long after boot the card's minute on the point it left at 10:03
    /// on 27 Nov 2026 began, standing for 09:00.
    const NINE: Duration = Duration::from_hours(5);

    /// What an access point carried over a minute ending at `booted` on
    /// the boot clock, heard this loud, at this hour.
    fn minute_on(
        learned: &mut Learned,
        (point, signal): (&str, i16),
        (hour, booted): (u8, Duration),
        measured: &Measured,
    ) {
        let here = Here {
            network: "Lantern",
            point,
            hour,
            signal,
            trusted: true,
            booted,
        };
        learned.carried(&here, measured).unwrap();
    }

    /// What the card learned of the point it left at 10:03 on 27 Nov 2026:
    /// all of hour 9 at about 35 ms at p95, then two minutes of hour 10 at
    /// 250 and one at 519 under load, timed on the boot clock from `NINE`.
    fn left_at_ten(learned: &mut Learned) {
        let past_nine = |minutes: u64| NINE + Duration::from_mins(minutes);
        for minute in 1..=60 {
            minute_on(
                learned,
                (LEFT_AT_TEN, -44),
                (9, past_nine(minute)),
                &idle(35),
            );
        }
        for minute in 61..=62 {
            minute_on(
                learned,
                (LEFT_AT_TEN, -44),
                (10, past_nine(minute)),
                &idle(250),
            );
        }
        minute_on(
            learned,
            (LEFT_AT_TEN, -44),
            (10, past_nine(63)),
            &carried(519),
        );
    }

    #[test]
    fn another_point_left_within_the_hour_is_known_by_the_hour_just_gone_too() {
        let dir = tempfile::tempdir().unwrap();
        let mut learned = Learned::kept_in(&dir.path().join("carried"));
        left_at_ten(&mut learned);
        let lately = Measures::default();
        let half_past_ten = NINE + Duration::from_secs(89 * 60 + 44);

        let known_then = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(half_past_ten), 10),
        );

        let (left, whence) = known_then(LEFT_AT_TEN, -44, IDLE).expect("left 26 minutes before");
        assert_eq!(
            left.p95.map(|p95| p95.as_millis()),
            Some(250),
            "the worse of hour 9's sixty minutes of 35 ms and hour 10's two of 250"
        );
        assert_eq!(
            whence,
            Whence::JustLeft,
            "and known as learned over both hours"
        );
        assert_eq!(
            known_then(LEFT_AT_TEN, -44, OWN),
            None,
            "the card's own point goes by this hour alone"
        );
        assert_eq!(
            known_then(LEFT_AT_TEN, -70, IDLE),
            None,
            "nor is it known so from a room or two away"
        );
        let at_another_hour = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(half_past_ten), 7),
        );
        assert_eq!(
            at_another_hour(LEFT_AT_TEN, -44, IDLE),
            None,
            "nor at an hour other than the one after, as only the hour just gone stands in"
        );
        let an_hour_on = NINE + Duration::from_hours(1) + learn::LEFT_WITHIN;
        let known_later = known(
            &lately,
            &learned,
            (Instant::now(), after_boot(an_hour_on), 10),
        );
        assert_eq!(
            known_later(LEFT_AT_TEN, -44, IDLE),
            None,
            "an hour past its last minute of hour 9, hour 10's two minutes are too few"
        );
    }

    #[test]
    fn a_point_left_for_carrying_badly_is_not_tried_as_untried_in_the_next_half_hour() {
        // On 27 Nov 2026 a card left 02:00:00:00:27:00 at 10:03:46 for
        // 02:00:00:00:28:00, known at 118.6 ms under load, and at 10:29:44
        // on that one's 42.9 ms went back to the first as untried, heard
        // at -44 dBm, though it had been on it for all of hour 9.
        let dir = tempfile::tempdir().unwrap();
        let mut learned = Learned::kept_in(&dir.path().join("carried"));
        left_at_ten(&mut learned);
        for _ in 0..10 {
            minute_on(&mut learned, (TRIED_AT_TEN, -50), (3, NINE), &carried(119));
        }
        // What was measured lately goes by tokio's instants, and the chooser
        // and what's learned by the one boot instant, as `choose` hands both,
        // so each time past nine is had on both clocks.
        let (nine, booted_at_nine) = (Instant::now(), after_boot(NINE));
        let past_nine = |minutes: u64, seconds: u64| Duration::from_secs(minutes * 60 + seconds);
        let lately = Measures::default();
        let wider = Heard {
            frequency: 5180,
            ..heard(TRIED_AT_TEN, -50)
        };
        let around = [heard(LEFT_AT_TEN, -44), wider];
        let mut chooser = crate::choose::tests::after_a_bad_minute(LEFT_AT_TEN);
        let mut choose = |since_nine: Duration, on: &str, measured: &Measured| {
            let (now, booted) = (nine + since_nine, booted_at_nine + since_nine);
            let known = known(&lately, &learned, (now, booted, 10));
            let on = joined(on);
            chosen(
                &mut chooser,
                booted,
                (&on, measured),
                (&around, None),
                &known,
                false,
            )
        };

        let moved = choose(past_nine(63, 46), LEFT_AT_TEN, &carried(519));
        assert_eq!(
            moved,
            Some(Next::Move(TRIED_AT_TEN.into())),
            "519 ms under load two minutes running leaves for 119 known under load"
        );
        for minute in 64..=87 {
            let stayed = choose(past_nine(minute, 46), TRIED_AT_TEN, &idle(20));
            assert_eq!(
                stayed, None,
                "20 ms at {minute} minutes past nine moves nothing"
            );
        }
        // Resting on a slow middle, the wider band may yield to a narrower
        // one, as it did then.
        let slow = Measured {
            p50: Some(ms(15)),
            p95: Some(Duration::from_micros(42_900)),
            ..idle(43)
        };
        let first = choose(past_nine(88, 44), TRIED_AT_TEN, &slow);
        let second = choose(past_nine(89, 44), TRIED_AT_TEN, &slow);

        assert_eq!(first, None, "one slow minute moves nothing");
        assert_eq!(
            second, None,
            "the point left 26 minutes before carried 35 ms all of hour 9 and 250 since, \
             so 42.9 ms is no reason to try it as untried"
        );
        // Weighed by their minutes, hour 9's sixty drown hour 10's two, and
        // the point left for 250 ms reads as 41 ms, quicker than 60 by the
        // margin, so the card would go back to it as known better. The
        // middle stays slow, so the wider band may yield as it did then.
        let slower = Measured {
            p95: Some(ms(60)),
            ..slow
        };
        let third = choose(past_nine(90, 44), TRIED_AT_TEN, &slower);
        let fourth = choose(past_nine(91, 44), TRIED_AT_TEN, &slower);
        let back = Some(Next::Move(LEFT_AT_TEN.into()));
        assert!(
            third != back && fourth != back,
            "60 ms sent the card back within the half hour to the point it left for 250, \
             as {third:?} then {fourth:?}"
        );
    }

    fn other(point: &str, measured: Option<Measured>) -> Other {
        Other {
            point: point.into(),
            signal: -50,
            busy: None,
            frequency: 2437,
            measured,
        }
    }

    #[test]
    fn a_move_says_what_it_went_by_and_whence() {
        let on = joined(DESK);
        let why = "wlan2 tries 02:00:00:00:a6:00, as 02:00:00:00:a4:00 carried 30.0 ms at p95 \
                   with 0.0% lost, and 02:00:00:00:a6:00";
        let quick = Some(carried(10));

        assert_eq!(
            tried(
                &on,
                (&carried(30), 2437, None),
                &other(HALL, quick.clone()),
                Some(Whence::Learned)
            ),
            format!("{why} carried 10.0 ms at p95 at this hour before"),
            "a move made on what was learned says so"
        );
        assert_eq!(
            tried(
                &on,
                (&carried(30), 2437, None),
                &other(HALL, quick.clone()),
                Some(Whence::JustLeft)
            ),
            format!("{why} carried 10.0 ms at p95 at worst, over this hour and the one before"),
            "a move made on what was learned of a point just left says over which hours"
        );
        assert_eq!(
            tried(
                &on,
                (&carried(30), 2437, None),
                &other(HALL, quick.clone()),
                Some(Whence::Loaded)
            ),
            format!("{why} carried 10.0 ms at p95 under load before"),
            "a move made on what was learned under load says so"
        );
        assert_eq!(
            tried(
                &on,
                (&carried(30), 2437, None),
                &other(HALL, quick),
                Some(Whence::Lately)
            ),
            format!("{why} carried 10.0 ms at p95 in the last two minutes"),
            "a move made on what was just measured says so"
        );
        assert_eq!(
            tried(&on, (&carried(30), 2437, None), &other(HALL, None), None),
            format!("{why} is untried, heard at -50 dBm"),
            "a move made on signal alone says so"
        );
    }

    #[test]
    fn a_move_to_another_room_says_how_faint_the_point_left_is() {
        let on = joined(DESK);
        let faint = Measured {
            signal: Some(-78),
            ..carried(117)
        };
        let loud = Other {
            signal: -34,
            frequency: 5745,
            ..other(HALL, None)
        };

        let why = tried(&on, (&faint, 5260, None), &loud, None);

        assert!(
            why.ends_with(
                "is untried, heard at -34 dBm, where 02:00:00:00:a4:00 is heard at -78 dBm"
            ),
            "a move for loudness says so: {why}"
        );
    }

    #[test]
    fn a_move_to_a_wider_band_says_so() {
        let on = joined(DESK);
        let wide = Other {
            frequency: 5260,
            ..other(HALL, None)
        };

        let why = tried(&on, (&carried(9), 2437, None), &wide, None);

        assert!(
            why.ends_with("is untried, heard at -50 dBm, on a wider band"),
            "a move from 2.4 GHz to 5 GHz says it's for the band: {why}"
        );
    }

    #[test]
    fn a_move_to_a_narrower_band_says_so() {
        let on = joined(DESK);
        let narrow = other(HALL, Some(carried(9)));
        let resting = Measured {
            p50: Some(ms(15)),
            moving: Some(24),
            ..carried(30)
        };
        let bad = Measured {
            moving: Some(24),
            ..carried(52)
        };

        let downloading = Measured {
            moving: Some(52),
            ..carried(136)
        };

        let why = tried(&on, (&resting, 5260, None), &narrow, None);
        let busy = tried(&on, (&resting, 5260, Some(54)), &narrow, None);
        let failing = tried(&on, (&bad, 5260, None), &narrow, None);
        let loaded = tried(
            &on,
            (&downloading, 5260, None),
            &narrow,
            Some(Whence::Loaded),
        );

        let alone = "two minutes, on a narrower band, as the card moves little, its middle 15.0 ms";
        assert!(why.ends_with(alone), "says why it left: {why}");
        assert!(
            busy.ends_with("its middle 15.0 ms, its channel 54% busy"),
            "says how busy its channel was: {busy}"
        );
        assert!(!failing.contains("band"), "it moves as bad: {failing}");
        let queued = "under load before, on a narrower band, during a download";
        assert!(
            loaded.ends_with(queued),
            "says it left mid-download: {loaded}"
        );
    }

    /// Two echoes lost in the window, with no signal of the kernel's.
    const LOSING: (usize, Option<i32>) = (2, None);

    #[test]
    fn a_losing_call_gives_way_once_and_not_again_while_it_moves() {
        let (mut chooser, start) = (Chooser::default(), boot::Instant::now());
        let around = [heard(DESK, -50), heard(HALL, -50)];
        let on = joined(DESK);

        let first = given(&mut chooser, start, &on, &around, LOSING);
        let soon = start + Duration::from_secs(5);
        let again = given(&mut chooser, soon, &on, &around, LOSING);

        assert_eq!(
            first,
            Some(Next::Move(HALL.into())),
            "it gives way to the hall"
        );
        assert_eq!(again, None, "not again while the move may be under way");
    }

    #[test]
    fn a_losing_call_never_gives_way_to_the_point_that_warned_it_drops_the_card() {
        let (start, booted) = (Instant::now(), boot::Instant::now());
        let mut air = on_the_hall_by_the_desk(booted);
        let on = joined(HALL);
        let now = (start, booted);

        let unwarned = given_hearing(&mut Chooser::default(), now, &on, &air, LOSING);
        air.warned_off(
            "wlan2",
            DESK,
            (Some(start), start + Duration::from_secs(600)),
        );
        let warned = given_hearing(&mut Chooser::default(), now, &on, &air, LOSING);

        assert_eq!(
            unwarned,
            Some(Next::Move(DESK.into())),
            "unwarned, the louder desk wasn't given way to"
        );
        assert_eq!(
            warned,
            Some(Next::Look),
            "a call gave way to the desk, which warned it drops the card"
        );
    }

    /// What a card on the hall hears, the desk louder, as heard at
    /// `booted`.
    fn on_the_hall_by_the_desk(booted: boot::Instant) -> State {
        let mut air = State::default();
        air.heard("/Interfaces/0/BSSs/1", Some(heard(DESK, -40)), booted);
        air.heard("/Interfaces/0/BSSs/2", Some(heard(HALL, -60)), booted);
        air.at("wlan2", Some("/Interfaces/0/BSSs/2".into()));
        air
    }

    /// The air as given, the machine's cable having fallen at `fell`.
    fn as_the_cable_fell(mut air: State, fell: boot::Instant) -> State {
        let eth0 = |reaches| BTreeMap::from([("eth0".to_owned(), reaches)]);
        air.cables(&eth0(true), fell);
        air.cables(&eth0(false), fell);
        air
    }

    #[test]
    fn a_losing_call_gives_way_nowhere_for_a_span_after_the_cable_fell() {
        let (start, booted) = (Instant::now(), boot::Instant::now());
        let (on, now) = (joined(HALL), (start, booted));
        let reaches = on_the_hall_by_the_desk(booted);
        let fell = as_the_cable_fell(reaches.clone(), booted);
        let mut chooser = Chooser::default();

        let reaching = given_hearing(&mut Chooser::default(), now, &on, &reaches, LOSING);
        let fallen = given_hearing(&mut chooser, now, &on, &fell, LOSING);
        let at_its_end = (start + FELL_IN_CALL, booted + FELL_IN_CALL);
        let again = given_hearing(&mut chooser, at_its_end, &on, &fell, LOSING);
        let said_again = chooser.call_held_as_the_cable_fell(true);
        let kept_off = chooser.call_keeps_off(DESK, booted, false);
        let past = FELL_IN_CALL + Duration::from_secs(1);
        let heard_past = as_the_cable_fell(on_the_hall_by_the_desk(booted + past), booted);
        let later = (start + past, booted + past);
        let after = given_hearing(&mut chooser, later, &on, &heard_past, LOSING);

        assert_eq!(
            reaching,
            Some(Next::Move(DESK.into())),
            "with no cable fallen, the louder desk wasn't given way to"
        );
        assert_eq!(
            (fallen, again),
            (None, None),
            "a call gave way for echoes lost as the cable fell"
        );
        assert!(!said_again, "each second of the hold would say it again");
        assert!(!kept_off, "the desk was kept off by a give-way never made");
        assert_eq!(
            after,
            Some(Next::Move(DESK.into())),
            "a call was still held more than a span after the fall"
        );
    }

    #[test]
    fn a_faint_call_gives_way_as_ever_though_the_cable_fell() {
        let (start, booted) = (Instant::now(), boot::Instant::now());
        let air = as_the_cable_fell(on_the_hall_by_the_desk(booted), booted);
        // The kernel's own reading: the card carried off its cable.
        let by_the_kernel = (2, Some(-80));
        let mut told = Chooser::default();
        told.cable_fell(true);
        // A look's reading, the kernel saying none.
        let by_a_look = [heard(DESK, -80), heard(HALL, -50)];

        let faded = given_hearing(
            &mut Chooser::default(),
            (start, booted),
            &joined(HALL),
            &air,
            by_the_kernel,
        );
        let looked = given(&mut told, booted, &joined(DESK), &by_a_look, LOSING);

        assert_eq!(
            faded,
            Some(Next::Move(DESK.into())),
            "a call faded to -80 dBm was held on its link as the cable fell"
        );
        assert_eq!(
            looked,
            Some(Next::Move(HALL.into())),
            "a call a look just heard at -80 dBm was held as the cable fell"
        );
    }

    #[test]
    fn a_losing_call_hearing_no_other_looks_for_none_as_the_cable_fell() {
        let (booted, alone) = (boot::Instant::now(), [heard(DESK, -50)]);
        let (on, mut told) = (joined(DESK), Chooser::default());
        told.cable_fell(true);

        let untold = given(&mut Chooser::default(), booted, &on, &alone, LOSING);
        let held = given(&mut told, booted, &on, &alone, LOSING);
        given(&mut told, booted, &on, &alone, (0, Some(-50)));
        let anew = told.call_held_as_the_cable_fell(true);

        assert_eq!(
            untold,
            Some(Next::Look),
            "with no cable fallen, a losing call hearing no other didn't look"
        );
        assert_eq!(
            held, None,
            "a call looked, off its channel, for echoes lost as the cable fell"
        );
        assert!(anew, "a hold begun again once the link held went unsaid");
    }

    /// Whether the minute's choice asks a card on the hall to move, having
    /// lost its echoes as at 12:50 on 9 Dec 2026, the air as given.
    async fn moved_for_loss(air: State, booted: boot::Instant) -> bool {
        let (asks, mut taken) = mpsc::channel(1);
        let (back, _came) = mpsc::channel(1);
        let (_state, air) = watch::channel(air);
        let losing = Measured {
            lost: 37.0,
            ..idle(19)
        };
        choose(
            &mut Chooser::default(),
            (Instant::now(), booted, 12),
            (&joined(HALL), &losing),
            (&Measures::default(), &Learned::kept_in(Path::new("unkept"))),
            (&asks, &air, &back),
            false,
        );
        let asked = tokio::time::timeout(Duration::from_secs(1), taken.recv()).await;
        asked.is_ok_and(|ask| ask.is_some())
    }

    #[tokio::test(start_paused = true)]
    async fn the_minute_s_choice_moves_no_card_for_two_spans_after_the_cable_fell() {
        let now = boot::Instant::now();
        let fell = |ago: Duration| as_the_cable_fell(on_the_hall_by_the_desk(now), now - ago);

        let reaching = moved_for_loss(on_the_hall_by_the_desk(now), now).await;
        let lately = moved_for_loss(fell(FELL_LATELY), now).await;
        let before = moved_for_loss(fell(FELL_LATELY + Duration::from_secs(1)), now).await;

        assert!(reaching, "with no cable fallen, 37% lost moved no card");
        assert!(
            !lately,
            "a card was moved for echoes lost within two spans of the cable's fall"
        );
        assert!(before, "a fall over two spans before still held the card");
    }

    #[test]
    fn a_losing_call_waits_on_the_warned_move_off_its_point_before_it_gives_way() {
        let (start, booted) = (Instant::now(), boot::Instant::now());
        let mut air = on_the_hall_by_the_desk(booted);
        let on = joined(HALL);
        air.warned_off(
            "wlan2",
            HALL,
            (Some(start), start + Duration::from_secs(600)),
        );

        // The kernel's own reading, as a look's is stale by the end.
        let losing = (2, Some(-60));

        let mut chooser = Chooser::default();
        let moving = given_hearing(&mut chooser, (start, booted), &on, &air, losing);
        let late = (start + fading::BETWEEN, booted + fading::BETWEEN);
        let second = Duration::from_secs(1);
        let still = given_hearing(
            &mut chooser,
            (late.0 - second, late.1 - second),
            &on,
            &air,
            losing,
        );
        let stuck = given_hearing(&mut chooser, late, &on, &air, losing);

        assert_eq!(
            moving, None,
            "a call gave way as its warned point's move was under way"
        );
        assert_eq!(
            still, None,
            "a call gave way before its warned point's move had its time"
        );
        assert!(
            !chooser.call_keeps_off(DESK, late.1, false),
            "the desk was kept off by a give-way never made"
        );
        assert_eq!(
            stuck,
            Some(Next::Move(DESK.into())),
            "a call still on its warned point once a move had its time didn't give way"
        );
    }

    #[test]
    fn a_losing_call_let_go_from_its_warned_point_gives_way_at_once() {
        let (start, booted) = (Instant::now(), boot::Instant::now());
        let mut air = on_the_hall_by_the_desk(booted);
        // Looked first for the points named, then let go as its look found
        // none: no heed of wifid's is under way to wait on.
        let until = start + Duration::from_secs(600);
        air.warned_off("wlan2", HALL, (Some(start), until));
        air.warned_off("wlan2", HALL, (None, until));

        let now = (start, booted);
        let given = given_hearing(&mut Chooser::default(), now, &joined(HALL), &air, LOSING);

        assert_eq!(
            given,
            Some(Next::Move(DESK.into())),
            "a call let go from its warned point waited on a move nothing made"
        );
    }

    /// #7139's regression replayed as far as wifid runs it without
    /// wpa_supplicant: a warned move heeded as `Wifid::asked` heeds it, its
    /// refusal taken in as it takes one in, and the call's give-way asked
    /// as each second's does. What `Wifid::asked` and `roam_card` do over
    /// D-Bus between them, and whether `roam_card` leaves a move followed
    /// as each refusal says, stays unchecked: main.rs has no way to run
    /// them without a bus and a wpa_supplicant to answer.
    #[test]
    fn a_losing_call_gives_way_at_once_once_its_warned_move_is_refused() {
        let (desk, hall) = ("02:00:00:00:01:00", "02:00:00:00:02:00");
        let (start, booted) = (Instant::now(), boot::Instant::now());
        let warned = || {
            let mut air = State::default();
            air.heard("/Interfaces/0/BSSs/1", Some(heard(desk, -40)), booted);
            air.heard("/Interfaces/0/BSSs/2", Some(heard(hall, -60)), booted);
            air.at("wlan2", Some("/Interfaces/0/BSSs/2".into()));
            air
        };
        let heeded = (start, start + Duration::from_secs(600));
        let refused = |arrivals: &Arrivals| {
            let mut air = warned();
            Heed::Move(desk.into()).keep_warned(&mut air, ("wlan2", hall), false, heeded);
            Heed::move_refused(&mut air, arrivals, ("wlan2", hall));
            let second = Duration::from_secs(1);
            let soon = (start + second, booted + second);
            given_hearing(&mut Chooser::default(), soon, &joined(hall), &air, LOSING)
        };
        let mut resumed = Arrivals::default();
        resumed.asked("wlan2", Some(hall), desk, start);
        let mut toward = Arrivals::default();
        toward.asked("wlan2", Some(desk), hall, start);
        let mut back = Arrivals::default();
        back.back("wlan2", hall, start);

        assert_eq!(
            refused(&Arrivals::default()),
            Some(Next::Move(desk.into())),
            "a call waited out fading::BETWEEN on a warned move that was refused"
        );
        assert_eq!(
            refused(&resumed),
            None,
            "a call raced a move still under way after the warned one was refused"
        );
        assert_eq!(
            refused(&toward),
            Some(Next::Move(desk.into())),
            "a call waited on a move resumed onto the point that warned"
        );
        assert_eq!(
            refused(&back),
            Some(Next::Move(desk.into())),
            "a call waited on a way back onto the point that warned"
        );
    }

    #[test]
    fn a_losing_call_hearing_nowhere_looks_once_a_while() {
        let (mut chooser, start) = (Chooser::default(), boot::Instant::now());
        let around = [heard(DESK, -50)];
        let on = joined(DESK);

        let first = given(&mut chooser, start, &on, &around, LOSING);
        let soon = start + Duration::from_secs(60);
        let again = given(&mut chooser, soon, &on, &around, LOSING);
        let later = start + fading::LOOKS;
        let after = given(&mut chooser, later, &on, &around, LOSING);

        assert_eq!(first, Some(Next::Look), "it looks for somewhere");
        assert_eq!(again, None, "not within two minutes of its last look");
        assert_eq!(after, Some(Next::Look), "and again once they're past");
    }

    #[test]
    fn a_faint_call_hearing_nowhere_holds_rather_than_look() {
        let (start, around, on) = (boot::Instant::now(), [heard(DESK, -50)], joined(DESK));
        let given_as = |measured| given(&mut Chooser::default(), start, &on, &around, measured);

        let faint = given_as((0, Some(-75)));
        let lossy = given_as((2, Some(-75)));

        assert_eq!(
            faint, None,
            "a faint call hearing nowhere looked, off a link still carrying it for 5 to 6 s"
        );
        assert_eq!(
            lossy,
            Some(Next::Look),
            "a losing call hearing nowhere didn't look"
        );
    }

    #[test]
    fn a_call_gives_way_to_a_point_spurned_past_its_firm_only_once_its_link_is_gone() {
        // Gone back from the hall to the desk twice on the desk's usual,
        // so the hall is kept off an hour, yielding to a failing link at
        // once.
        let start = boot::Instant::now();
        let spurned = || choose::tests::back_twice_on_the_usual(start);
        let around = [heard(DESK, -50), heard(HALL, -50)];
        let on = joined(DESK);
        let (mut gone, again) = spurned();
        let (mut losing, _) = spurned();

        // Five echoes lost of ten is `fading::GONE`, and two is only
        // `fading::DROPPED`, each past the back's own `fading::BETWEEN`.
        let past = again + fading::BETWEEN;
        let to_gone = given(&mut gone, past, &on, &around, (5, Some(-50)));
        let to_losing = given(&mut losing, past, &on, &around, (2, Some(-50)));

        assert_eq!(
            to_gone,
            Some(Next::Move(HALL.into())),
            "a call whose link was gone kept off a point spurned past its firm"
        );
        assert_eq!(
            to_losing,
            Some(Next::Look),
            "a call losing two echoes took a point spurned, as though its link were gone"
        );
    }

    #[test]
    fn a_give_way_never_reached_is_kept_off_and_the_card_looks() {
        let (mut chooser, start) = (Chooser::default(), boot::Instant::now());
        let around = [heard(DESK, -50), heard(HALL, -50)];
        let on = joined(DESK);
        given(&mut chooser, start, &on, &around, LOSING);
        chooser.answered(start, HALL, start);

        let later = start + fading::BETWEEN;
        let next = given(&mut chooser, later, &on, &around, LOSING);

        assert!(
            chooser.keeps_off(HALL, later),
            "still on the desk, the hall was never reached"
        );
        assert_eq!(next, Some(Next::Look), "with nowhere else, it looks");
    }

    #[test]
    fn a_call_losing_where_it_gave_way_for_loss_holds_rather_than_move_or_look() {
        const ROOM: &str = "02:00:00:00:a7:00";
        let (mut chooser, start) = (Chooser::default(), boot::Instant::now());
        let around = [heard(DESK, -50), heard(HALL, -48), heard(ROOM, -50)];
        given(&mut chooser, start, &joined(DESK), &around, LOSING);

        let later = start + fading::BETWEEN;
        let next = given(&mut chooser, later, &joined(HALL), &around, LOSING);
        let alone = [heard(HALL, -50)];
        let nowhere = given(&mut chooser, later, &joined(HALL), &alone, LOSING);

        assert_eq!(
            next, None,
            "the room would lose as the desk and the hall do"
        );
        assert_eq!(nowhere, None, "nor does it look for another");
    }

    #[test]
    fn a_fading_call_goes_back_to_no_point_it_lately_left() {
        const ROOM: &str = "02:00:00:00:a7:00";
        let (mut chooser, start) = (Chooser::default(), boot::Instant::now());
        let around = [heard(DESK, -50), heard(HALL, -55), heard(ROOM, -60)];
        let faded = (0, Some(-75));

        let first = given(&mut chooser, start, &joined(DESK), &around, faded);
        let next = start + fading::BETWEEN;
        let second = given(&mut chooser, next, &joined(HALL), &around, faded);
        let then = next + fading::BETWEEN;
        let third = given(&mut chooser, then, &joined(ROOM), &around, faded);

        assert_eq!(first, Some(Next::Move(HALL.into())), "the hall");
        assert_eq!(
            second,
            Some(Next::Move(ROOM.into())),
            "the room, not the desk"
        );
        assert_eq!(
            third, None,
            "it went back, or looked, though a faint call holds rather than leave its channel"
        );
    }

    #[test]
    fn a_give_way_says_where_to_and_why() {
        let giving = Giving {
            to: HALL.into(),
            heard: -50,
            why: Why::Lossy(2),
        };

        let why = gave_way(&joined(DESK), &giving);

        assert_eq!(
            why,
            format!(
                "wlan2 gives way to {HALL}, heard at -50 dBm, during a call, as {DESK} lost 2 \
                 echoes in 10 s"
            ),
            "a give-way says where, how loud, and what faded"
        );
    }

    #[test]
    fn a_call_held_after_two_misses_says_for_how_long_and_what_still_moves_it() {
        assert_eq!(
            holding(&joined(DESK)),
            "wlan2 gives way during a call only once its link is gone for 10 minutes, as a \
             second give-way within an hour never got there",
            "a held call doesn't say how long it's held, or that a gone link still moves"
        );
    }

    #[test]
    fn a_call_with_nowhere_to_give_way_to_says_what_faded_and_what_it_keeps_off() {
        let (desk, hall, stairs) = (
            "02:00:00:00:01:00",
            "02:00:00:00:02:00",
            "02:00:00:00:03:00",
        );

        let keeping = stranded(&joined(desk), &Why::Lossy(2), &[hall, stairs]);
        let faint = stranded(&joined(desk), &Why::Faint(-75), &[]);

        assert_eq!(
            keeping,
            format!(
                "wlan2 is fading during a call, as {desk} lost 2 echoes in 10 s, and hears \
                 nowhere to give way to, keeping off {hall}, {stairs}"
            ),
            "a stranded call doesn't say what faded, or each point it keeps off"
        );
        assert_eq!(
            faint,
            format!(
                "wlan2 is fading during a call, as {desk} has faded to -75 dBm, and hears \
                 nowhere to give way to"
            ),
            "a stranded call keeping nothing off says it keeps some off, or not how it faded"
        );
    }

    #[test]
    fn a_card_keeping_to_its_wider_band_says_what_it_kept_off_and_why() {
        let quick_middle = Measured {
            p50: Some(ms(5)),
            ..carried(34)
        };
        let why = kept_wide(&joined(DESK), &quick_middle, -38, HALL);

        assert!(
            why.ends_with(&format!(
                "keeps to {DESK} on its wider band rather than try {HALL}, as it loses 0.0% \
                 heard at -38 dBm, its middle 5.0 ms"
            )),
            "a wider band kept to says what and why: {why}"
        );
        let fainter = Measured {
            signal: Some(-61),
            ..carried(34)
        };
        let why = kept_wide(&joined(DESK), &fainter, -38, HALL);
        assert!(
            why.contains("heard at -61 dBm,"),
            "it says the station's own signal where fainter than the scan's: {why}"
        );
    }

    #[test]
    fn a_card_going_back_says_what_judged_its_trial_and_how_long_it_keeps_off() {
        let on = joined(HALL);
        let before = Measured {
            lost: 1.5,
            ..carried(76)
        };
        let hour = Some(choose::SPURNED);
        let line = |why: &Against| went_back(&on, &idle(50), DESK, (Some(why), hour));
        let usual = Measured {
            p95: Some(ms(14)),
            ..before.clone()
        };

        let worse = line(&Against::Worse(before));
        let usually_again = line(&Against::Usually(usual.clone()));
        let loaded_usually = went_back(
            &on,
            &carried(50),
            DESK,
            (Some(&Against::Usually(usual.clone())), None),
        );
        let usually = went_back(&on, &idle(50), DESK, (Some(&Against::Usually(usual)), None));
        let cut = Measured {
            moving: Some(30),
            ..carried(50)
        };
        let slowed = went_back(&on, &cut, DESK, (Some(&Against::Slowed(52)), hour));
        let badly = line(&Against::Badly);
        let cut_off = line(&Against::CutOff);

        let carried =
            format!("goes back to {DESK}, as {HALL} carried 50.0 ms at p95 with 0.0% lost");
        let kept = format!("; it keeps off {HALL} for 60 minutes");
        assert!(
            worse.ends_with(&format!(
                "{carried}, worse than the 76.0 ms with 1.5% lost {DESK} carried before{kept}"
            )),
            "a worse trial says what it left carried, and its hour off: {worse}"
        );
        let usual_line = |when: &str| {
            format!(
                "{carried}, worse than the 14.0 ms {DESK} usually carries {when} at p95, with \
                 the 1.5% lost it carried before"
            )
        };
        assert!(
            usually.ends_with(&format!(
                "{}; it may try {HALL} again once settled, or sooner should {DESK} fail a whole \
                 span",
                usual_line("at this hour")
            )),
            "a trial judged on the usual says so, and that it isn't kept off: {usually}"
        );
        assert!(
            loaded_usually.contains(&usual_line("under load")),
            "a download's usual says it was learned under load: {loaded_usually}"
        );
        assert!(
            usually_again.ends_with(&format!(
                "{}{kept} unless the card's link fails a whole span, having gone back from it \
                 once already",
                usual_line("at this hour")
            )),
            "a second back on the usual says it keeps off the point: {usually_again}"
        );
        assert!(
            slowed.ends_with(&format!(
                "goes back to {DESK}, as {HALL} moved 30 Mbit/s under load, where {DESK} \
                 moved 52{kept}"
            )),
            "a download cut says what each moved: {slowed}"
        );
        assert!(
            badly.ends_with(&format!("{carried}, badly for a wider band's room{kept}")),
            "a trial for a wider band's room says it carried badly there: {badly}"
        );
        assert!(
            cut_off.ends_with(&format!("{carried}, cut off there too{kept}")),
            "a trial made cut off says it was cut off there too: {cut_off}"
        );
    }

    #[test]
    fn a_card_going_back_from_a_point_found_worse_again_says_its_longer_keep_off() {
        let (mut chooser, again) = choose::tests::found_worse_twice(boot::Instant::now());

        let line = said_back(&mut chooser, again, (&joined(DESK), &idle(775)), NEAR);

        assert!(
            line.ends_with(&format!(
                "; it keeps off {DESK} for 2 hours, or for 60 minutes should {NEAR} fail a \
                 whole span"
            )),
            "a second keep-off running isn't said as the chooser keeps it: {line}"
        );
    }

    #[test]
    fn a_keep_off_is_said_in_minutes_under_two_hours_and_hours_from_there() {
        let said = [3600, 5400, 7199, 7200, 7260, 25_080, 43_200]
            .map(|secs| how_long(Duration::from_secs(secs)));

        assert_eq!(
            said,
            [
                "60 minutes",
                "90 minutes",
                "119 minutes",
                "2 hours",
                "2 hours and 1 minute",
                "6 hours and 58 minutes",
                "12 hours"
            ],
            "a keep-off's length is misread"
        );
    }

    #[test]
    fn a_card_sent_back_says_why_and_keeps_off_the_point_it_tried() {
        let (mut chooser, again) = choose::tests::back_twice_on_the_usual(boot::Instant::now());
        let line = said_back(&mut chooser, again, (&joined(HALL), &idle(50)), DESK);

        assert!(
            line.contains("usually carries at this hour")
                && line.contains(&format!("; it keeps off {HALL} for 60 minutes unless")),
            "a second back on the usual says so, and keeps the hall it tried off: {line}"
        );
        assert!(chooser.went_back().is_none(), "why is said once");
    }

    /// An access point on 5 GHz's ch52, of which nothing is known.
    fn on_ch52(point: &str) -> Other {
        Other {
            frequency: 5260,
            ..other(point, None)
        }
    }

    #[test]
    fn a_losing_link_held_as_the_cable_fell_is_said_once() {
        let mut chooser = Chooser::default();
        chooser.cable_fell(true);
        let losing = Measured {
            lost: 37.0,
            ..idle(19)
        };
        let around = [on_ch52(DESK), on_ch52(HALL)];
        let on = joined(DESK);
        let at = (DESK, &losing, -50, 5260);

        let held = chooser.choose(boot::Instant::now(), at, &around, false);
        let said = asides(&mut chooser, &on, &losing, -50);
        let again = asides(&mut chooser, &on, &losing, -50);

        assert_eq!(
            held,
            Choice::Stay,
            "a desk losing as the cable fell was left"
        );
        assert_eq!(
            said,
            [format!(
                "wlan2 stays on {DESK} though it lost 37.0% of its echoes, as the machine's \
                 cable stopped reaching within the last 240 s, so the loss is likely the \
                 network's, which no move escapes"
            )],
            "the hold wasn't said with why, and alone"
        );
        assert_eq!(again, Vec::<String>::new(), "the hold was said twice");
    }

    #[test]
    fn a_failing_link_held_after_a_back_and_a_keep_off_giving_way_are_each_said_once() {
        let (mut chooser, again) = choose::tests::back_twice_on_the_usual(boot::Instant::now());
        chooser.went_back();
        let failing = Measured {
            lost: 15.0,
            ..idle(400)
        };
        let around = [
            Other {
                frequency: 5260,
                ..other(DESK, None)
            },
            Other {
                frequency: 5260,
                ..other(HALL, None)
            },
        ];
        let on = joined(DESK);
        let at = (DESK, &failing, -50, 5260);

        let held = chooser.choose(again + Duration::from_secs(60), at, &around, false);
        let held_said = asides(&mut chooser, &on, &failing, -50);
        let held_again = asides(&mut chooser, &on, &failing, -50);
        let yielded = chooser.choose(again + measure::SPAN, at, &around, false);
        let yielded_said = asides(&mut chooser, &on, &failing, -50);
        let yielded_again = asides(&mut chooser, &on, &failing, -50);

        assert_eq!(
            held,
            Choice::Stay,
            "a desk failing just after the back holds"
        );
        assert_eq!(
            held_said,
            [format!(
                "wlan2 stays on {DESK} though it loses 15.0%, as it was sent back there under \
                 120 s ago and echoes lost on the way may be among them"
            )],
            "and says only why"
        );
        assert_eq!(held_again, Vec::<String>::new(), "once");
        assert_eq!(
            yielded,
            Choice::Try(HALL.into()),
            "a whole span on, it tries the hall"
        );
        assert_eq!(
            yielded_said,
            [format!(
                "wlan2 may try {HALL} though it kept it off, as its link on {DESK} has failed \
                 a whole span"
            )],
            "and says only that the keep-off gave way"
        );
        assert_eq!(yielded_again, Vec::<String>::new(), "once");
    }

    #[test]
    fn a_keep_off_a_trial_ends_is_said_once_naming_the_point_freed_and_the_one_left() {
        let mut chooser = choose::tests::hall_freed(boot::Instant::now());
        let quick = idle(20);
        let on = joined(HALL);

        let said = asides(&mut chooser, &on, &quick, -45);
        let again = asides(&mut chooser, &on, &quick, -45);

        assert_eq!(
            said,
            [format!(
                "wlan2 no longer keeps off {HALL}, as it carried as {DESK} usually does"
            )],
            "a trial standing as the desk usually carries frees the hall, and says only that"
        );
        assert_eq!(again, Vec::<String>::new(), "once");
    }

    #[test]
    fn a_card_hearing_no_other_once_its_look_ends_says_so_once() {
        let start = boot::Instant::now();
        let after = Duration::from_secs(6);
        let (mut chooser, _) = choose::tests::looked_hearing_none(after, start);
        let badly = Measured {
            lost: 0.5,
            ..carried(119)
        };
        let on = joined(DESK);
        let before = asides(&mut chooser, &on, &badly, -50);
        chooser.choose(start + after, (DESK, &badly, -50, 5260), &[], false);

        let said = asides(&mut chooser, &on, &badly, -50);
        let again = asides(&mut chooser, &on, &badly, -50);

        assert_eq!(
            before,
            Vec::<String>::new(),
            "none heard was said before the look ended"
        );
        assert_eq!(
            said,
            [format!(
                "wlan2 hears no other of its network after looking, so stays on {DESK}, which \
                 carried 119.0 ms at p95 with 0.5% lost"
            )],
            "a look come back empty wasn't said as that alone"
        );
        assert_eq!(
            again,
            Vec::<String>::new(),
            "a look come back empty was said twice"
        );
    }

    #[test]
    fn a_keep_off_lifted_as_the_point_gone_back_to_lost_alike_is_said_once() {
        let shared = Measured {
            lost: 18.0,
            ..carried(400)
        };
        let (mut chooser, _) = choose::tests::tried_the_hall_losing(&shared, boot::Instant::now());
        let on = joined(DESK);

        let said = asides(&mut chooser, &on, &shared, -50);
        let again = asides(&mut chooser, &on, &shared, -50);

        assert_eq!(
            said,
            [format!(
                "wlan2 no longer keeps off {HALL}, as {DESK} lost 18.0% over its first span \
                 back against the 25.0% lost on trial, so the loss was behind both"
            )],
            "a keep-off lifted for a spell both points shared wasn't said as that alone"
        );
        assert_eq!(
            again,
            Vec::<String>::new(),
            "the lifted keep-off was said twice"
        );
    }

    #[test]
    fn a_card_keeping_off_a_point_it_was_moved_to_says_where_it_is() {
        let why = kept_off(&joined(HALL), DESK, choose::SPURNED);
        // What's left of an eight-hour keep-off when a move made a span
        // after its first hour misses, as the chooser gives it, from the
        // desk's 2.4 GHz radio its card was on.
        let (mut chooser, _, _) =
            choose::tests::missed_ch52_through_its_keep_off(boot::Instant::now());
        let (missed, left) = chooser.unreached().expect("the chooser said no miss");
        let longer = kept_off(&joined(NEAR), &missed, left);
        // A few seconds past the hour reads as the hour itself, so says it
        // once.
        let hour_and_a_bit = choose::SPURNED + Duration::from_secs(30);
        let barely = kept_off(&joined(HALL), DESK, hour_and_a_bit);
        // A minute past the hour is past it, though not yet two hours.
        let past = kept_off(
            &joined(HALL),
            DESK,
            choose::SPURNED + Duration::from_secs(60),
        );

        assert!(
            why.ends_with(&format!(
                "keeps off {DESK} for 60 minutes, as it's on {HALL} rather \
                 than there since it was moved"
            )),
            "a point kept off says how long and where the card is: {why}"
        );
        assert!(
            longer.ends_with(&format!(
                "keeps off {DESK} for 6 hours and 58 minutes, as it's on {NEAR} rather than \
                 there since it was moved, or for 60 minutes should {NEAR} fail a whole span"
            )),
            "a miss through a longer keep-off didn't say what runs on, and what may \
             leave for it after an hour: {longer}"
        );
        assert!(
            barely.ends_with(&format!(
                "keeps off {DESK} for 60 minutes, as it's on {HALL} rather than there \
                 since it was moved"
            )),
            "a keep-off of 60 minutes and some seconds said the hour twice: {barely}"
        );
        assert!(
            past.ends_with(&format!(
                "keeps off {DESK} for 61 minutes, as it's on {HALL} rather than there \
                 since it was moved, or for 60 minutes should {HALL} fail a whole span"
            )),
            "a keep-off of 61 minutes didn't say what may leave for it after an hour: {past}"
        );
    }

    #[test]
    fn a_move_to_a_quieter_channel_says_so() {
        let on = joined(HALL);
        let quieter = Other {
            busy: Some(20),
            frequency: 5260,
            ..other(DESK, None)
        };

        let why = tried(&on, (&carried(38), 5745, Some(56)), &quieter, None);

        assert!(
            why.ends_with("heard at -50 dBm, on a channel 20% busy rather than 56%"),
            "a move off a busy channel says it's for room: {why}"
        );
    }

    #[test]
    fn a_move_off_a_busy_channel_for_another_reason_says_nothing_of_room() {
        let on = joined(HALL);
        let quieter = Other {
            busy: Some(20),
            frequency: 5260,
            ..other(DESK, None)
        };
        let known = Other {
            measured: Some(carried(10)),
            ..quieter.clone()
        };

        let badly = tried(&on, (&carried(52), 5745, Some(56)), &quieter, None);
        let quicker = tried(&on, (&carried(38), 5745, Some(56)), &known, None);
        let little = tried(&on, (&carried(38), 5745, Some(34)), &quieter, None);

        assert!(!badly.contains("busy"), "it moves as bad: {badly}");
        assert!(!quicker.contains("busy"), "it moves for speed: {quicker}");
        assert!(!little.contains("busy"), "34% isn't past the bar: {little}");
    }

    #[test]
    fn a_card_on_2_4_ghz_moves_to_5_ghz_heard_well_enough() {
        let dir = tempfile::tempdir().unwrap();
        let learned = Learned::kept_in(&dir.path().join("carried"));
        let (lately, now) = (Measures::default(), Instant::now());
        let wide = Heard {
            frequency: 5260,
            ..heard(HALL, -45)
        };
        let around = [heard(DESK, -34), wide];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let to = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(DESK), &carried(9)),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(
            to,
            Some(Next::Move(HALL.into())),
            "the hall's 5 GHz is heard well"
        );
    }

    #[test]
    fn a_card_moves_to_an_access_point_learned_far_quicker_at_this_hour() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 10);
        let (lately, now) = (Measures::default(), Instant::now());
        let around = [heard(DESK, -50), heard(HALL, -50)];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let to = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(DESK), &idle(30)),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(
            to,
            Some(Next::Move(HALL.into())),
            "10 ms learned beats 30 ms now"
        );
    }

    #[test]
    fn a_card_bringing_a_download_down_goes_by_nothing_learned_idle() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 10);
        let (lately, now) = (Measures::default(), Instant::now());
        let around = [heard(DESK, -50), heard(HALL, -50)];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));
        let downloading = Measured {
            moving: Some(50),
            ..carried(30)
        };

        let to = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(DESK), &downloading),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(
            to, None,
            "10 ms idle says nothing of 30 ms moving 50 Mbit/s"
        );
    }

    #[test]
    fn a_card_weighs_5_ghz_against_what_its_own_point_usually_carries() {
        let dir = tempfile::tempdir().unwrap();
        let mut learned = Learned::kept_in(&dir.path().join("carried"));
        point_carried(&mut learned, DESK, 20, &idle(11));
        hall_carried(&mut learned, 20, &idle(20));
        let mut lately = Measures::default();
        let start = Instant::now();
        for second in 0..100 {
            let at = start + Duration::from_secs(second);
            lately.echoed(DESK, at, Echo::Answered(ms(26)));
        }
        let now = start + Duration::from_secs(99);
        let wide = Heard {
            frequency: 5260,
            ..heard(HALL, -50)
        };
        let around = [heard(DESK, -50), wide];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let to = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(DESK), &idle(26)),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(to, None, "the desk usually carries 11 ms, and 5 GHz 20");
    }

    #[test]
    fn a_card_carrying_badly_and_hearing_no_other_looks() {
        let dir = tempfile::tempdir().unwrap();
        let learned = Learned::kept_in(&dir.path().join("carried"));
        let (lately, now) = (Measures::default(), Instant::now());
        let around = [heard(DESK, -50)];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let next = chosen(
            &mut choose::tests::after_a_bad_minute(DESK),
            boot::Instant::now(),
            (&joined(DESK), &carried(52)),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(next, Some(Next::Look), "52 ms with nothing else heard");
    }

    #[test]
    fn a_card_carrying_well_stays_where_nothing_is_known_to_carry_better() {
        let dir = tempfile::tempdir().unwrap();
        let learned = Learned::kept_in(&dir.path().join("carried"));
        let (lately, now) = (Measures::default(), Instant::now());
        let on_5_ghz = |bssid| Heard {
            frequency: 5260,
            ..heard(bssid, -50)
        };
        let around = [on_5_ghz(DESK), on_5_ghz(HALL)];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let to = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(DESK), &carried(30)),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(to, None, "30 ms is carrying well, and the hall is unknown");
    }

    #[test]
    fn a_trial_goes_back_to_a_point_unheard_but_not_one_that_warned() {
        let dir = tempfile::tempdir().unwrap();
        let learned = the_hall_at_eight(dir.path(), 10);
        let (lately, start) = (Measures::default(), Instant::now());
        let booted = boot::Instant::now();
        let known = known(&lately, &learned, (start, after_boot(Duration::ZERO), 20));
        // A trial of the hall, learned far quicker, carrying far worse
        // than the desk it left once there, which the card no longer
        // hears, as wpa_supplicant forgets a point unheard a while, or
        // which warned it drops the card (`State::warned_from`).
        let judged = |warned: Option<&str>| {
            let mut chooser = Chooser::default();
            let tried = chosen(
                &mut chooser,
                booted,
                (&joined(DESK), &idle(30)),
                (&[heard(DESK, -50), heard(HALL, -50)], None),
                &known,
                false,
            );
            assert_eq!(tried, Some(Next::Move(HALL.into())), "the hall is tried");
            let at = booted + choose::TRIAL;
            let next = chosen(
                &mut chooser,
                at,
                (&joined(HALL), &idle(200)),
                (&[heard(HALL, -50)], warned),
                &known,
                false,
            );
            let why = chooser.went_back();
            (next, why, chooser)
        };

        let (back, _, _) = judged(None);
        let (kept, why, mut stayed) = judged(Some(&DESK.to_uppercase()));
        // The chooser takes the way back refused as a move made, so past
        // the trial's own settle, carrying as badly, the card stays a
        // settle from the refusal on the point it's on rather than move
        // again so soon after the warning.
        let past_the_trial_s_settle = booted + choose::SETTLE + Duration::from_secs(60);
        let refused = booted + choose::TRIAL;
        assert!(
            past_the_trial_s_settle < refused + choose::SETTLE,
            "the case's time was past the refusal's settle"
        );
        let a_minute_on = chosen(
            &mut stayed,
            past_the_trial_s_settle,
            (&joined(HALL), &idle(200)),
            (&[heard(HALL, -50)], Some(DESK)),
            &known,
            false,
        );

        assert_eq!(
            back,
            Some(Next::Move(DESK.into())),
            "a trial carrying 200 ms against the 30 it left didn't go back to it unheard"
        );
        assert_eq!(
            kept, None,
            "a trial went back to a point that warned it drops the card"
        );
        assert!(
            why.is_none(),
            "why a way back not taken was left to be said of a later one"
        );
        assert_eq!(
            a_minute_on, None,
            "a card that stayed rather than go back to a warner moved or looked again within the \
             settle its refusal began"
        );
    }

    #[test]
    fn a_card_hears_how_busy_its_own_channel_is() {
        let dir = tempfile::tempdir().unwrap();
        let learned = Learned::kept_in(&dir.path().join("carried"));
        let (lately, now) = (Measures::default(), Instant::now());
        let on_5_ghz = |bssid, frequency, busy| Heard {
            frequency,
            radio: Radio {
                load: Some(Load { stations: 4, busy }),
                ..Radio::default()
            },
            ..heard(bssid, -42)
        };
        let around = [on_5_ghz(HALL, 5745, 56), on_5_ghz(DESK, 5260, 20)];
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let to = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(HALL), &carried(38)),
            (&around, None),
            &known,
            false,
        );

        assert_eq!(to, Some(Next::Move(DESK.into())), "the hall said 56% busy");
    }

    #[test]
    fn a_card_on_a_busy_channel_hearing_nothing_quieter_looks() {
        let dir = tempfile::tempdir().unwrap();
        let learned = Learned::kept_in(&dir.path().join("carried"));
        let (lately, now) = (Measures::default(), Instant::now());
        let crowded = Heard {
            frequency: 5745,
            radio: Radio {
                load: Some(Load {
                    stations: 9,
                    busy: 56,
                }),
                ..Radio::default()
            },
            ..heard(HALL, -41)
        };
        let known = known(&lately, &learned, (now, after_boot(Duration::ZERO), 20));

        let next = chosen(
            &mut Chooser::default(),
            boot::Instant::now(),
            (&joined(HALL), &carried(38)),
            (&[crowded], None),
            &known,
            false,
        );

        assert_eq!(next, Some(Next::Look), "56% busy with nothing else heard");
    }
}
