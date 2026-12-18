//! How long a refusal stands before its link is dialled once more,
//! on a node told a span of its own and on one told none. No case
//! waits real seconds: a record is aged by the time its file says it
//! was written, and the clock the wait sleeps by stands in.

use std::time::SystemTime;

use super::*;

/// The span a node told none lets a refusal stand.
const HOUR: Duration = Duration::from_secs(3600);

/// What SSH says of a host key that isn't the one this machine holds.
const HOST_KEY: &str = "Host key verification failed.";

fn kestrel() -> Vec<String> {
    ["ssh", "-t", "--", "kestrel"].map(str::to_owned).to_vec()
}

/// Has the record `refusals` keeps of `words` read as written `ago`.
fn aged(refusals: &Refusals, words: &[String], ago: Duration) {
    let record = refusals.record(words).expect("a record is kept");
    let written = SystemTime::now()
        .checked_sub(ago)
        .expect("a time that long ago");
    fs::File::options()
        .write(true)
        .open(record)
        .expect("the record opens")
        .set_modified(written)
        .expect("the record's time is set");
}

/// Whether the refusal `refusals` keeps of `words` still stands once
/// `within` of the stand-in clock has passed.
async fn stands_through(refusals: &Refusals, words: &[String], within: Duration) -> bool {
    tokio::time::timeout(within, refusals.withdrawn(words))
        .await
        .is_err()
}

// A refusal that stands until a hand removes its record is the one
// state of a link that never mends itself, and on a machine with one
// way in nothing reaches in to remove it. So a node told no span
// dials it once more each hour, as a node told a span does at its own.
#[tokio::test(start_paused = true)]
async fn a_node_told_no_span_dials_a_kept_refusal_once_more_after_an_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refusals = Refusals::kept_in(dir.path().join("refused")).lapsing(None);
    let kestrel = kestrel();
    refusals
        .remember(&kestrel, HOST_KEY)
        .expect("the refusal is remembered");
    assert!(
        stands_through(&refusals, &kestrel, HOUR / 2).await,
        "one just written stands"
    );

    aged(&refusals, &kestrel, HOUR);
    let lapsed = tokio::time::timeout(LOOK_EVERY / 2, refusals.withdrawn(&kestrel))
        .await
        .expect("one that stood the hour is dialled once more");
    assert!(lapsed, "it lapsed rather than was withdrawn");
    assert!(
        refusals.stands(&kestrel),
        "its record stays, for the next try to keep or forget"
    );

    // The try is refused again, so the record is written again.
    refusals
        .remember(&kestrel, HOST_KEY)
        .expect("the refusal is remembered again");
    assert!(
        stands_through(&refusals, &kestrel, HOUR / 2).await,
        "a try refused again waits the hour again"
    );
}

#[tokio::test(start_paused = true)]
async fn a_node_told_no_span_that_keeps_no_record_dials_once_more_after_an_hour() {
    let refusals = Refusals::default().lapsing(None);
    let kestrel = kestrel();
    assert!(
        stands_through(&refusals, &kestrel, HOUR / 2).await,
        "not before the hour"
    );
    let began = tokio::time::Instant::now();
    let lapsed = tokio::time::timeout(HOUR * 2, refusals.withdrawn(&kestrel))
        .await
        .expect("a refusal kept only while the node runs lapses as well");
    assert!(lapsed, "it lapsed");
    assert_eq!(
        began.elapsed(),
        HOUR,
        "once it stood the hour, from its ask"
    );
}

// A node told a span, as one whose links go only to machines whose
// keys are let in as each is made, keeps the span it was told,
// shorter than the hour or longer: the hour is for a node told none.
#[tokio::test(start_paused = true)]
async fn a_span_told_is_kept_and_only_a_node_told_none_takes_the_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let told = |secs: Option<u64>| Refusals::kept_in(dir.path().join("refused")).lapsing(secs);
    let kestrel = kestrel();
    let none = told(None);
    none.remember(&kestrel, HOST_KEY)
        .expect("the refusal is remembered");
    aged(&none, &kestrel, HOUR);

    let longer = told(Some(HOUR.as_secs() * 2));
    assert!(
        stands_through(&longer, &kestrel, HOUR / 2).await,
        "a node told two hours leaves one an hour old undialled"
    );
    for (secs, whose) in [(Some(300), "a node told 300 s"), (None, "a node told none")] {
        let lapsed = tokio::time::timeout(LOOK_EVERY / 2, told(secs).withdrawn(&kestrel))
            .await
            .unwrap_or_else(|_| panic!("{whose} dials one an hour old once more"));
        assert!(lapsed, "{whose}: it lapsed rather than was withdrawn");
    }
}
