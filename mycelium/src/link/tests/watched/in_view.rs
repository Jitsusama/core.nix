//! A held session no terminal is joined to, as its machine's end
//! tells it to an end that is no worker and says which sessions its
//! viewers show: one that end names is shown there, so it goes as a
//! joined one does, and one it leaves unnamed is shown nowhere, so
//! what it says for a viewer to draw waits out ten minutes, as to a
//! worker. An end that never said what it shows, or said more names
//! than a frame takes, keeps the minute.
//!
//! Kestrel is the machine that tells here, holding `0e50` with no
//! terminal joined. Skiff is a machine a person works at, and its
//! end is spelt by hand, the frame as it crosses. Each case reads
//! what kestrel said up to a session it starts last, whose name
//! sorts after `0e50`: a presence due by then went ahead of it.

use super::unjoined::{holding, saying, tells};
use super::*;
use crate::link::presence::told::watched::WATCHED_MOST;

/// Skiff, a machine a person works at that made nobody here.
const SKIFF: Far = Far {
    machine: "skiff",
    ..DESK
};

/// Kestrel telling skiff, and what keeps the link standing.
struct Telling {
    /// Kestrel's store, which holds `0e50`.
    kestrel: Memory,
    /// What kestrel's end says.
    lines: tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
    /// Where skiff's end speaks.
    writing: WriteHalf<DuplexStream>,
    /// Kestrel's end, the node it asks, and its folder.
    _kept: (
        tokio::task::JoinHandle<io::Result<()>>,
        watch::Sender<Naming>,
        tempfile::TempDir,
    ),
}

/// Kestrel linked with skiff, holding `0e50` with no terminal
/// joined. Kestrel tells each session again on no pace once it
/// knows how the other end reads, which here is at the link's
/// first keep, and a step held back would go with that. So this
/// ends past that keep: once kestrel has told skiff of `0e50` at
/// the step `thinks`, and a pace after that.
async fn kestrel_telling_skiff() -> Telling {
    let held = holding(saying("reads", None), Some(0));
    let (near, far) = tokio::io::duplex(1 << 16);
    let end = tells(&held.kestrel, held.starting, far);
    let (reading, mut writing) = tokio::io::split(near);
    let mut lines = BufReader::new(reading).lines();
    says(&mut writing, &SKIFF.opening(&[], "lane-1")).await;
    until(&held.kestrel, |store| standing(store, "lane-1")).await;
    // Kestrel first says `0e50` once its node has answered who
    // started it, and a session started ahead of that answer would
    // go before it, so `0e50` is read for and the mark started after.
    let mut first = heard_until(
        &mut lines,
        |frame| matches!(frame, Frame::Presence { session, .. } if session == "0e50"),
    )
    .await;
    first.extend(told_now(&held.kestrel, &mut lines, "zulu-0").await);
    assert_eq!(
        steps(&first),
        ["reads"],
        "the steps kestrel told skiff of 0e50 as their link opened"
    );
    time_passes(KEEP_EVERY + paced::PACE).await;
    (held.kestrel).start_here("0e50", saying("thinks", None), true);
    let next = told_now(&held.kestrel, &mut lines, "zulu-0b").await;
    assert_eq!(
        steps(&next),
        ["thinks"],
        "the steps kestrel told skiff of 0e50 past the link's first keep"
    );
    time_passes(paced::PACE).await;
    Telling {
        kestrel: held.kestrel,
        lines,
        writing,
        _kept: (end, held.kept.0, held.kept.1),
    }
}

/// The step each presence of `0e50` among `heard` says.
fn steps(heard: &[Frame]) -> Vec<Value> {
    let said = bodies(heard, "0e50");
    said.iter().map(|body| body["step"].clone()).collect()
}

impl Telling {
    /// Skiff says its viewers show `sessions`, and kestrel has taken
    /// the frame by the time this ends.
    async fn shown(&mut self, sessions: &[&str], mark: &str) {
        shows(&self.kestrel, &mut self.writing, sessions, mark).await;
    }

    /// Skiff names one session more than a frame takes, whatever
    /// the bound is, and kestrel has read the frame by the time
    /// this ends.
    async fn shown_past_the_bound(&mut self, mark: &str) {
        let names: Vec<String> = (0..=WATCHED_MOST).map(|n| format!("s{n}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        self.shown(&names, mark).await;
    }

    /// `0e50` moves to the step `step`, and nothing else of it moves.
    fn moves_to(&self, step: &str) {
        self.kestrel.start_here("0e50", saying(step, None), true);
    }

    /// The steps kestrel says of `0e50` once `after` has gone by,
    /// up to its presence of `mark`, a session it starts then.
    async fn steps_after(&mut self, after: Duration, mark: &str) -> Vec<Value> {
        time_passes(after).await;
        steps(&told_now(&self.kestrel, &mut self.lines, mark).await)
    }
}

// Naming a session lets no burst through: one newly named goes as
// its own pace allows, so a launcher that opens onto fifty rows is
// told no row sooner than it would be told that row's next move.
#[tokio::test(start_paused = true)]
async fn a_session_newly_shown_goes_no_sooner_than_its_pace_allows() {
    let mut told = kestrel_telling_skiff().await;
    let titled = saying("thinks", Some(("title", json!("Step the mast"))));
    told.kestrel.start_here("0e50", titled, true);
    let went = told.steps_after(Duration::ZERO, "zulu-1").await;
    assert_eq!(went, ["thinks"], "0e50 went as its title moved");

    told.shown(&["0e50"], "lane-2").await;
    assert_eq!(
        told.steps_after(Duration::ZERO, "zulu-2").await,
        [] as [Value; 0],
        "what kestrel told skiff of 0e50 as skiff's viewers came to show it, inside \
         the pace since it last went"
    );
}

// A frame past the bound is dropped whole, so what that end shows
// is not known: rows could stand on his screen that kestrel holds
// as unnamed. It reads as an end that never said what it shows,
// and the step of a session nobody is joined to keeps the minute.
#[tokio::test(start_paused = true)]
async fn an_end_that_named_past_the_bound_keeps_the_minute() {
    let mut told = kestrel_telling_skiff().await;
    told.shown(&[], "lane-2").await;
    told.shown_past_the_bound("lane-3").await;
    told.moves_to("writes");
    assert_eq!(
        told.steps_after(paced::REFRESH, "zulu-1").await,
        ["writes"],
        "the steps kestrel told skiff of 0e50 a minute after its step moved alone, \
         skiff having last said a frame of one name more than the bound, which is \
         dropped whole"
    );
}

// A step held back as of a session that end shows nowhere must not
// outlast its view going unknown: once a frame past the bound
// comes, the step waits out the minute and no longer.
#[tokio::test(start_paused = true)]
async fn a_step_held_back_as_a_frame_past_the_bound_comes_keeps_the_minute() {
    let mut told = kestrel_telling_skiff().await;
    told.shown(&[], "lane-2").await;
    told.moves_to("writes");
    assert_eq!(
        told.steps_after(paced::PACE, "zulu-1").await,
        [] as [Value; 0],
        "the steps kestrel told skiff of 0e50 a pace after its step moved alone, \
         skiff's viewers showing none"
    );

    told.shown_past_the_bound("lane-3").await;
    assert_eq!(
        told.steps_after(paced::REFRESH, "zulu-2").await,
        ["writes"],
        "the steps kestrel told skiff of 0e50 a minute on, skiff having said a frame \
         of one name more than the bound after the step was held back"
    );
}

// A session skiff's viewers show is drawn there, whoever is joined
// to its hold on kestrel: its step goes on the pace, as a joined
// one's does, and never a minute late onto his screen.
#[tokio::test(start_paused = true)]
async fn a_step_of_an_unjoined_session_skiff_shows_keeps_the_pace() {
    let mut told = kestrel_telling_skiff().await;
    told.shown(&["0e50"], "lane-2").await;
    told.steps_after(paced::PACE, "zulu-1").await;

    told.moves_to("writes");
    assert_eq!(
        told.steps_after(paced::PACE, "zulu-2").await,
        ["writes"],
        "the steps kestrel told skiff of 0e50 a pace after its step moved alone, no \
         terminal joined to its hold and skiff's viewers showing it"
    );
}

// A row that comes into view is named then, and must not read as
// old as it was let go while nobody looked: naming it takes what
// was held back as its pace allows.
#[tokio::test(start_paused = true)]
async fn a_session_skiff_comes_to_show_takes_the_step_held_back_on_the_pace() {
    let mut told = kestrel_telling_skiff().await;
    told.shown(&[], "lane-2").await;
    told.moves_to("writes");
    assert_eq!(
        told.steps_after(paced::PACE, "zulu-1").await,
        [] as [Value; 0],
        "the steps kestrel told skiff of 0e50 a pace after its step moved alone, no \
         terminal joined and skiff's viewers showing none"
    );

    told.shown(&["0e50"], "lane-3").await;
    assert_eq!(
        told.steps_after(paced::PACE, "zulu-2").await,
        ["writes"],
        "the steps kestrel told skiff of 0e50 a pace after skiff's viewers came to \
         show it, its step held back until then"
    );
}

// An end that says what its viewers show and names no such session
// shows it nowhere, and nobody is joined to it here: its step alone
// goes as to a worker, each ten minutes, since the far machine pays
// for every file it is told and a minute saves it little. Each
// minute's keep goes by meanwhile and lets nothing through.
#[tokio::test(start_paused = true)]
async fn a_step_of_an_unjoined_session_skiff_says_it_shows_not_waits_ten_minutes() {
    let mut told = kestrel_telling_skiff().await;
    told.shown(&[], "lane-2").await;
    told.moves_to("writes");
    assert_eq!(
        told.steps_after(paced::REFRESH, "zulu-1").await,
        [] as [Value; 0],
        "the steps kestrel told skiff of 0e50 a minute after its step moved alone, no \
         terminal joined and skiff having said its viewers show none"
    );
    assert_eq!(
        told.steps_after(paced::WORKER_REFRESH, "zulu-2").await,
        ["writes"],
        "the steps kestrel told skiff of 0e50 ten minutes on"
    );
}
