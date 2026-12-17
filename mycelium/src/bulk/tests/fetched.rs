//! A fetch: that the end a key reached sends, at the asking of the
//! stream's first line, only what a carry of its own marked as going
//! to the key's machine, and that the end that dialled lands it as
//! any landing end lands. Tern dials and fetches; kestrel is reached
//! by tern's key and serves.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use tokio::io::BufReader;

use super::super::fetching::Fetching;
use super::super::ground::Ground;
use super::super::landing::land;
use super::super::lines::{self, Answered, Fetch, Part, Sent, Served, sum_of};
use super::super::sending::{Fared, Over};
use super::super::{refusals, unsent};
use super::sent::Kestrel;
use super::{End, QUEST, SESSION, Tern, bytes};
use crate::share::tree::content;

/// Kestrel's own handover of the cases' hypha.
fn handover(kestrel: &Kestrel) -> PathBuf {
    kestrel.scratch().join(QUEST).join("handover/kestrel")
}

/// Marks kestrel's carry of the cases' session as going to `to`, as
/// a carry marks it before it shares: for the done file that stands
/// there, by its hash.
fn going(kestrel: &Kestrel, to: &str) -> PathBuf {
    let handover = handover(kestrel);
    let done = fs::read(handover.join(format!("{SESSION}.done.json"))).expect("its done file");
    let mark = handover.join(format!("{SESSION}.going"));
    let said = format!("{SESSION}\n{to}\n{}\n", content(&done).hash);
    fs::write(&mark, said).expect("the mark is written");
    mark
}

/// Kestrel holding `parts` of the cases' session, its carry marked
/// as going to tern, and tern holding the done file that names them,
/// as a share of that carry laid it.
pub(super) fn carried(parts: &[&[u8]]) -> (Kestrel, Tern, Vec<Part>) {
    let (kestrel, said, _) = Kestrel::holding(parts);
    going(&kestrel, "tern");
    let tern = Tern::new();
    tern.done("kestrel", parts);
    (kestrel, tern, said)
}

/// What tern is to fetch of the cases' session from kestrel.
fn fetching(tern: &Tern) -> Fetching<&Tern> {
    Fetching::of(tern, "kestrel.example", QUEST, SESSION).expect("a done file names its parts")
}

/// Fetches over one stream that kestrel serves as the stream of
/// tern's key, to the end of both.
async fn served_by(kestrel: &Kestrel, fetching: &mut Fetching<&Tern>) -> Over {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);
    let (served, over) = tokio::join!(
        land(kestrel, "tern.example", far_reading, far_writing),
        fetching.over(reading, writing, || ())
    );
    served.expect("the stream itself held");
    over
}

/// Fetches over one stream whose far end `plays` plays, once it has
/// read the fetch asked of it, to the end of both; with what the
/// stream came to, the fetch as it was asked and what `plays` gave.
async fn played<T>(
    fetching: &mut Fetching<&Tern>,
    plays: impl AsyncFnOnce(End) -> T,
) -> (Over, Option<Sent>, T) {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);
    let far = async {
        let mut end = End {
            reading: BufReader::new(far_reading),
            writing: far_writing,
        };
        let asked = lines::read(&mut end.reading)
            .await
            .expect("a line is asked");
        (asked, plays(end).await)
    };
    let (over, (asked, gave)) = tokio::join!(fetching.over(reading, writing, || ()), far);
    (over, asked, gave)
}

/// What kestrel answers a stream of `from`'s key whose first line is
/// a fetch of `session`, with whether it then ended its stream.
async fn answered(kestrel: &Kestrel, from: &str, session: &str) -> (Option<Served>, bool) {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, mut writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);
    let asks = async {
        let fetch = Fetch {
            quest: QUEST.to_owned(),
            session: session.to_owned(),
        };
        lines::write(&mut writing, &Sent::Fetch(fetch))
            .await
            .expect("the fetch is asked");
        let mut reading = BufReader::new(reading);
        let first = lines::read::<Served>(&mut reading).await.ok().flatten();
        let ended = matches!(lines::read::<Served>(&mut reading).await, Ok(None));
        (first, ended)
    };
    let (served, answered) = tokio::join!(land(kestrel, from, far_reading, far_writing), asks);
    served.expect("the stream itself held");
    answered
}

/// How each part fared: the bytes held of it, the sum it landed by
/// and the words it was given up in.
fn fared(fetching: &Fetching<&Tern>) -> Vec<(u64, Option<String>, Option<String>)> {
    let each = |one: Fared| (one.sent, one.landed, one.refused);
    fetching.fared().into_iter().map(each).collect()
}

// A person's own machine dials the workers a provider lent it, and
// none of them can dial it: what a worker's carry marked as going
// there crosses only if the machine that dials asks for it.
#[tokio::test]
async fn a_fetch_is_sent_the_parts_a_carry_marked_as_going_to_its_asker_and_each_lands() {
    let (first, second) = (bytes(70_000), bytes(77));
    let (kestrel, tern, said) = carried(&[&first, &second]);
    let mut fetching = fetching(&tern);

    let over = served_by(&kestrel, &mut fetching).await;

    assert_eq!(over, Over::Landed);
    let laid = |part: &Part| fs::read(tern.bulk("kestrel").join(&part.file)).expect("it lies");
    assert_eq!(laid(&said[0]), first, "the first part lies whole on tern");
    assert_eq!(laid(&said[1]), second, "and the second");
    assert_eq!(
        fared(&fetching),
        [
            (70_000, Some(sum_of(&first)), None),
            (77, Some(sum_of(&second)), None),
        ],
        "each fared as a send's does: its bytes, and the sum hashed where it lies"
    );
}

#[tokio::test]
async fn a_fetch_no_carry_marked_for_its_asker_is_refused_in_one_sentence_whatever_is_unlike() {
    let held = bytes(100);
    let one_sentence = |from: &str, session: &str| {
        Some(Served::Refused(refusals::no_carry_going(
            "kestrel", from, session,
        )))
    };
    let refused_so = |answered: (Option<Served>, bool), from: &str, session: &str, why: &str| {
        assert_eq!(answered.0, one_sentence(from, session), "{why}");
        assert!(answered.1, "and its stream is ended: {why}");
    };

    // A carry that was never marked as going anywhere.
    let (kestrel, _, _) = Kestrel::holding(&[&held]);
    let unmarked = answered(&kestrel, "tern.example", SESSION).await;
    refused_so(unmarked, "tern", SESSION, "no mark stands");

    // One marked as going to tern, asked by osprey's key.
    let mark = going(&kestrel, "tern");
    let anothers = answered(&kestrel, "osprey.example", SESSION).await;
    refused_so(anothers, "osprey", SESSION, "it goes to another machine");

    // A session kestrel holds nothing of, and one named as a path.
    let unheld = answered(&kestrel, "tern.example", "0193-cd").await;
    refused_so(unheld, "tern", "0193-cd", "no done file is held");
    let path = answered(&kestrel, "tern.example", "../0193-ab").await;
    refused_so(path, "tern", "../0193-ab", "a path names no session");

    // A mark of another done file than the one that stands: its
    // session was carried again since, and wrote its done file anew.
    fs::write(&mark, format!("{SESSION}\ntern\nanother-hash\n")).expect("the mark is written");
    let stale = answered(&kestrel, "tern.example", SESSION).await;
    refused_so(stale, "tern", SESSION, "the mark is of another done file");

    // A mark older than the done file, though it names its hash: a
    // session carried again may write its done file the same.
    let mark = going(&kestrel, "tern");
    let before = SystemTime::now() - Duration::from_secs(3600);
    let file = fs::File::options().write(true).open(&mark);
    file.and_then(|file| file.set_modified(before))
        .expect("the mark is made older");
    let older = answered(&kestrel, "tern.example", SESSION).await;
    refused_so(
        older,
        "tern",
        SESSION,
        "the mark is older than the done file",
    );

    // A link where the mark is to be, to one that would pass.
    fs::rename(&mark, mark.with_extension("aside")).expect("the mark is moved");
    going(&kestrel, "tern");
    fs::remove_file(&mark).expect("the mark is taken away");
    std::os::unix::fs::symlink(mark.with_extension("aside"), &mark).expect("a link is laid");
    let linked = answered(&kestrel, "tern.example", SESSION).await;
    refused_so(linked, "tern", SESSION, "the mark is a link");

    assert_eq!(
        refusals::no_carry_going("kestrel", "tern", SESSION),
        "kestrel holds no done file of its own naming parts of 0193-ab for a carry going to \
         tern; carry it to tern from kestrel and fetch again"
    );
}

// The end that dialled lands by its own done file, whatever the end
// it reached sends: a machine it fetches from lays nothing on it
// that a carry didn't say first.
#[tokio::test]
async fn the_end_that_fetches_lands_only_what_a_done_file_it_holds_names() {
    let held = bytes(100);
    let tern = Tern::new();
    let named = tern.done("kestrel", &[&held]).remove(0);
    let mut fetching = fetching(&tern);
    let unnamed = Part {
        sha256: sum_of(b"other bytes"),
        ..named.clone()
    };

    let (over, asked, answer) =
        played(&mut fetching, async |mut far| far.part(&unnamed).await).await;

    assert_eq!(
        asked,
        Some(Sent::Fetch(Fetch {
            quest: QUEST.to_owned(),
            session: SESSION.to_owned(),
        })),
        "its stream opens by asking the session's parts"
    );
    let words = refusals::no_done_file("tern", "kestrel", &named.file);
    assert_eq!(answer, Answered::Refused(words.clone()));
    assert_eq!(over, Over::Refused);
    assert_eq!(fared(&fetching), [(0, None, Some(words))]);
    assert!(
        !tern.bulk("kestrel").exists(),
        "and nothing lies on tern for it"
    );
}

#[tokio::test]
async fn a_fetch_goes_on_from_what_is_staged_where_a_stream_ended() {
    let held = bytes(3000);
    let (kestrel, tern, said) = carried(&[&held]);
    let mut fetching = fetching(&tern);

    // A stream that ends once a chunk of the part is staged.
    let (ended, _, staged) = played(&mut fetching, async |mut far| {
        assert_eq!(far.part(&said[0]).await, Answered::Staged(0));
        far.chunk(0, &held[..1000]).await
    })
    .await;
    let over = served_by(&kestrel, &mut fetching).await;

    assert_eq!(staged, Answered::Staged(1000));
    assert!(
        matches!(ended, Over::Ended { more: true, .. }),
        "a stream that staged more ended with more held: {ended:?}"
    );
    assert_eq!(over, Over::Landed);
    let laid = fs::read(tern.bulk("kestrel").join(&said[0].file)).expect("it lies");
    assert_eq!(laid, held, "the part lies whole, its start staged once");
    assert_eq!(fared(&fetching), [(3000, Some(sum_of(&held)), None)]);
}

// A node from before a fetch reads the ask as no line of a stream.
// Its words say to send a part's line first, which misleads whoever
// fetched: they are read, and what is told is that its node is old.
#[tokio::test]
async fn a_node_from_before_a_fetch_is_told_by_the_words_it_refuses_in() {
    let tern = Tern::new();
    tern.done("kestrel", &[&bytes(100)]);
    let mut fetching = fetching(&tern);

    let (over, _, ()) = played(&mut fetching, async |mut far| {
        let no_line = Answered::Refused(refusals::no_line("kestrel"));
        lines::write(&mut far.writing, &no_line)
            .await
            .expect("it refuses");
    })
    .await;

    assert_eq!(over, Over::Refused);
    assert_eq!(
        fared(&fetching),
        [(0, None, Some(unsent::old_fetch_node("kestrel")))]
    );
    assert_eq!(
        unsent::old_fetch_node("kestrel"),
        "kestrel's node is from before a bulk fetch, so no part is fetched from it; carry it \
         by a machine both reach, or again once kestrel's node is updated"
    );
}

#[tokio::test]
async fn a_part_the_end_that_serves_cant_send_is_given_up_in_its_words_where_it_was_fetched() {
    let (first, second) = (bytes(100), bytes(50));
    let (kestrel, tern, said) = carried(&[&first, &second]);
    let file = kestrel.scratch().join(QUEST).join("bulk/kestrel");
    fs::write(file.join(&said[1].file), &second[..20]).expect("the part is written short");
    let mut fetching = fetching(&tern);

    let over = served_by(&kestrel, &mut fetching).await;

    assert_eq!(over, Over::Refused);
    assert_eq!(
        fared(&fetching),
        [
            (100, Some(sum_of(&first)), None),
            (
                0,
                None,
                Some(unsent::another_length("kestrel", &said[1].file, 20, 50))
            ),
        ],
        "the first landed, and the second is told in kestrel's own words"
    );
}

#[tokio::test]
async fn a_fetch_refused_where_it_was_asked_is_told_in_that_ends_words() {
    let held = bytes(100);
    // Kestrel's carry was never marked as going to tern.
    let (kestrel, _, _) = Kestrel::holding(&[&held]);
    let tern = Tern::new();
    tern.done("kestrel", &[&held]);
    let mut fetching = fetching(&tern);

    let over = served_by(&kestrel, &mut fetching).await;

    assert_eq!(over, Over::Refused);
    let words = refusals::no_carry_going("kestrel", "tern", SESSION);
    assert_eq!(fared(&fetching), [(0, None, Some(words))]);
}

#[test]
fn a_machine_that_holds_no_done_file_from_the_far_one_fetches_nothing() {
    let tern = Tern::new();
    // A done file of tern's own lies here, and none kestrel shared.
    tern.done("tern", &[&b"a part of tern's"[..]]);

    let none = Fetching::of(&tern, "kestrel.example", QUEST, SESSION).map(|_| ());

    assert_eq!(
        none,
        Err(
            "tern holds no done file from kestrel naming parts of 0193-ab; carry again once its \
             handover has crossed"
                .to_owned()
        )
    );
}

// A fetch lands as a stream a key opened lands, so it is counted
// with them: one from a machine, two in all.
#[tokio::test]
async fn a_fetch_is_counted_among_the_streams_its_machine_lands() {
    let tern = Tern::new();
    tern.done("kestrel", &[&bytes(100)]);
    let first = fetching(&tern);

    let again = Fetching::of(&tern, "kestrel.example", QUEST, SESSION).map(|_| ());
    // Refused before a line of it is read.
    let pushed = super::stream(&tern, "kestrel", async |mut end| end.heard().await).await;
    drop(first);
    let after = Fetching::of(&tern, "kestrel.example", QUEST, SESSION).map(|_| ());

    let taken = refusals::one_a_pair("tern", "kestrel");
    assert_eq!(again, Err(taken.clone()), "a second fetch from kestrel");
    assert_eq!(pushed, Answered::Refused(taken), "and a stream it sends");
    assert_eq!(after, Ok(()), "a fetch that ended holds no place");
}
