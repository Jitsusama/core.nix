//! That the landing end tells its ground once every part a done
//! file names lies whole, as the last lands or is found laid, and
//! that a node which takes no word of it fails nothing of a stream.

use std::fs;
use std::sync::Mutex;

use tokio::io::BufReader;

use super::super::fetching::Fetching;
use super::super::ground::Ground;
use super::super::landing::land;
use super::super::lines::Answered;
use super::super::told::Telling;
use super::fetched::carried;
use super::{End, QUEST, SESSION, Tern, bytes};

/// Each word a landing end said that a session's parts all landed:
/// the hypha, the session and the machine they came from.
type Said = Mutex<Vec<[String; 3]>>;

/// Tern as a landing end stands on it whose node takes each word
/// and keeps it in `said`.
fn keeping<'a>(
    tern: &'a Tern,
    said: &'a Said,
) -> Telling<&'a Tern, impl Fn(&str, &str, &str) -> Result<(), String> + 'a> {
    Telling {
        ground: tern,
        asks: move |quest: &str, session: &str, from: &str| {
            let word = [quest, session, from].map(str::to_owned);
            said.lock().expect("the words kept").push(word);
            Ok(())
        },
    }
}

/// The words kept in `said` so far.
fn kept(said: &Said) -> Vec<[String; 3]> {
    said.lock().expect("the words kept").clone()
}

/// The one word of the cases' session landed from kestrel.
fn of_kestrel() -> [String; 3] {
    [QUEST, SESSION, "kestrel"].map(str::to_owned)
}

/// Lands on `ground` a stream `from` sends as `sends` plays it, to
/// the end of both, and gives what `sends` gave.
async fn stream<T>(ground: &impl Ground, from: &str, sends: impl AsyncFnOnce(End) -> T) -> T {
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let end = End {
        reading: BufReader::new(reading),
        writing,
    };
    let (far_reading, far_writing) = tokio::io::split(far);
    let (landed, sent) = tokio::join!(land(ground, from, far_reading, far_writing), sends(end));
    landed.expect("the stream itself held");
    sent
}

#[tokio::test]
async fn the_landing_end_tells_its_ground_once_the_last_part_a_done_file_names_has_landed() {
    let tern = Tern::new();
    let said = Said::default();
    let (first, second) = (bytes(9000), bytes(700));
    let parts = tern.done("kestrel", &[&first, &second]);
    let ground = keeping(&tern, &said);

    let one = stream(&ground, "kestrel", async |mut end| {
        end.whole(&parts[0], &first, 4000).await
    })
    .await;
    let before = kept(&said);
    let both = stream(&ground, "kestrel", async |mut end| {
        end.whole(&parts[1], &second, 700).await
    })
    .await;

    assert!(
        matches!(one, Answered::Landed(_)) && matches!(both, Answered::Landed(_)),
        "a part of the two didn't land: {one:?}, {both:?}"
    );
    assert_eq!(
        before,
        Vec::<[String; 3]>::new(),
        "a ground is told while a part its done file names has yet to land"
    );
    assert_eq!(
        kept(&said),
        [of_kestrel()],
        "a ground isn't told once, by hypha, session and machine, as the last part lands"
    );
}

// A stream that ended between the last part's rename and its answer
// is dialled again and finds the part laid, so that finding tells
// too. And a lay takes each part away as it lays it, so a stream
// that then finds one part laid tells of nothing whole.
#[tokio::test]
async fn a_stream_that_finds_the_last_part_laid_tells_again_until_a_lay_takes_a_part_away() {
    let tern = Tern::new();
    let said = Said::default();
    let (first, second) = (bytes(3000), bytes(500));
    let parts = tern.done("kestrel", &[&first, &second]);
    let ground = keeping(&tern, &said);
    stream(&ground, "kestrel", async |mut end| {
        end.whole(&parts[0], &first, 3000).await;
        end.whole(&parts[1], &second, 500).await;
    })
    .await;

    let found = stream(&ground, "kestrel", async |mut end| {
        end.part(&parts[1]).await
    })
    .await;
    let found_laid = kept(&said);
    fs::remove_file(tern.bulk("kestrel").join(&parts[0].file)).expect("a lay takes the first");
    let alone = stream(&ground, "kestrel", async |mut end| {
        end.part(&parts[1]).await
    })
    .await;

    assert!(
        matches!(found, Answered::Landed(_)) && matches!(alone, Answered::Landed(_)),
        "a part that lies whole isn't answered as landed: {found:?}, {alone:?}"
    );
    assert_eq!(
        found_laid,
        [of_kestrel(), of_kestrel()],
        "a stream that finds the last part laid doesn't tell its ground again"
    );
    assert_eq!(
        kept(&said),
        found_laid,
        "a ground is told of a scratch one part of which lies there no longer"
    );
}

#[tokio::test]
async fn a_fetch_tells_the_ground_it_lands_on_as_its_last_part_lands() {
    let part = bytes(5000);
    let (kestrel, tern, _) = carried(&[&part]);
    let said = Said::default();
    let ground = keeping(&tern, &said);
    let mut fetching = Fetching::of(&ground, "kestrel.example", QUEST, SESSION)
        .expect("a done file names its parts");
    let (near, far) = tokio::io::duplex(64 * 1024);
    let (reading, writing) = tokio::io::split(near);
    let (far_reading, far_writing) = tokio::io::split(far);

    let (served, _) = tokio::join!(
        land(&kestrel, "tern.example", far_reading, far_writing),
        fetching.over(reading, writing, || ())
    );

    served.expect("the stream itself held");
    assert_eq!(
        fs::read(
            tern.bulk("kestrel")
                .join(format!("{SESSION}.scratch.1.tar"))
        )
        .ok(),
        Some(part),
        "the fetch didn't land its one part"
    );
    assert_eq!(
        kept(&said),
        [of_kestrel()],
        "a fetch doesn't tell the ground it lands on as its last part lands"
    );
}

// A node from before the word answers it as no request, and one of
// this build refuses a word out of shape in words of its own: the
// landing end takes both alike, says so in its log and goes on with
// its stream, since the session's own turn lays what no node did.
#[tokio::test]
async fn a_node_that_takes_no_word_of_a_landing_is_said_in_the_log_and_fails_no_stream() {
    let older = "not a request: unknown variant `BulkLanded`, expected one of `Realm`, `Run`";
    let refused = "tern's node reads no landing in that: `quest`, `session` and `from` are \
                   each a plain name of 64 bytes at most; the session's own turn lays its scratch";
    let mut expected = Vec::new();
    for why in [older, refused] {
        let tern = Tern::new();
        let part = bytes(2000);
        let parts = tern.done("kestrel", &[&part]);
        let ground = Telling {
            ground: &tern,
            asks: |_: &str, _: &str, _: &str| Err(why.to_owned()),
        };

        let (landed, again) = stream(&ground, "kestrel", async |mut end| {
            let landed = end.whole(&parts[0], &part, 2000).await;
            (landed, end.part(&parts[0]).await)
        })
        .await;

        assert!(
            matches!(landed, Answered::Landed(_)) && matches!(again, Answered::Landed(_)),
            "a stream whose node said {why:?} didn't go on: {landed:?}, {again:?}"
        );
        let line = format!(
            "{SESSION}'s parts from kestrel all landed, and this machine's node didn't take \
             the word of it, so the session's own turn lays its scratch: {why}"
        );
        expected.extend([line.clone(), line]);
    }
    assert_eq!(
        crate::lines::said_holding("didn't take the word of it"),
        expected,
        "each word a node didn't take isn't said once in the log, with why"
    );
}
