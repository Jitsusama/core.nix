//! The harness's unit asked to take a build, and the node waiting on
//! what the unit does and says.

use std::time::Duration;

use tokio::sync::mpsc;

use super::*;

/// How long a unit has to read an ask, and then to say how it ended.
const WITHIN: (Duration, Duration) = (harness::READ_WITHIN, harness::SAID_WITHIN);

/// A machine's places with its harness's profile naming the build
/// `before`, and a build to take.
fn with_a_harness() -> (Stood, PathBuf, PathBuf) {
    let tern = stood();
    let before = tern.build("nnn-harness", false);
    let path = tern.build("ooo-harness", false);
    std::os::unix::fs::symlink(&before, tern.given.harness.profiles.join(harness::NAME))
        .expect("its profile");
    (tern, before, path)
}

/// As [`with_a_harness`], on a machine whose unit says how an ask ended.
fn with_a_harness_whose_unit_says() -> (Stood, PathBuf, PathBuf) {
    let (tern, before, path) = with_a_harness();
    std::fs::create_dir(&tern.given.harness.said).expect("where its unit says");
    (tern, before, path)
}

/// The unit says `word` of an ask: written beside, then moved into
/// place, as the unit does.
fn unit_says(places: &harness::Places, word: &str) {
    let (beside, said) = (format!(".{}.new", places.profile.name), places.profile.name);
    let beside = places.said.join(beside);
    std::fs::write(&beside, format!("{word}\n")).expect("its word is written");
    std::fs::rename(&beside, places.said.join(said)).expect("and moved into place");
}

/// Asks the unit to take `path`, as a node that found it signed does.
fn asks(places: &harness::Places, path: &Path) {
    harness::write(places, path, "sha256-AAAA").expect("the ask is written");
}

/// What the unit of `tern` is asked by `take`, a harness's, once its
/// ask is moved into place. No unit reads an ask here, so the take is
/// left waiting on one, and one that ends before it asks is a failure.
pub(super) async fn asked_of_its_unit(tern: &Stood, take: &Take) -> String {
    let ask = tern.given.harness.asks.join(harness::NAME);
    let (_watching, mut moved) = asks_watched(tern);
    let written = async {
        loop {
            if let Ok(asked) = std::fs::read_to_string(&ask) {
                return asked;
            }
            moved.recv().await;
        }
    };
    tokio::select! {
        ended = here(&tern.given, take) => {
            panic!("it ended with no unit to read its ask: {ended:?}")
        }
        asked = written => asked,
    }
}

/// A watch of `tern`'s folder of asks, kept as long as it is held, and
/// what hears each thing made, moved or removed there.
fn asks_watched(tern: &Stood) -> (notify::RecommendedWatcher, mpsc::UnboundedReceiver<()>) {
    let (heard, moved) = mpsc::unbounded_channel();
    let mut watching = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
        let _ = heard.send(());
    })
    .expect("a watch is made");
    notify::Watcher::watch(
        &mut watching,
        &tern.given.harness.asks,
        notify::RecursiveMode::NonRecursive,
    )
    .expect("its asks are watched");
    (watching, moved)
}

/// How a take of the harness at `path` ends on `tern`, whose unit
/// reads each ask as it is written and says of it the next of `words`,
/// `seen` looking at the machine as each ask lies there. An ask past
/// the last word is left unread, as by a unit that isn't there.
async fn ended_as_its_unit_says(
    tern: &Stood,
    path: &Path,
    words: &[String],
    mut seen: impl FnMut(),
) -> Result<Value, String> {
    let ask = tern.given.harness.asks.join(harness::NAME);
    let (_watching, mut moved) = asks_watched(tern);
    let take = floor::harness_take(path);
    let taking = here(&tern.given, &take);
    tokio::pin!(taking);
    let mut words = words.iter();
    loop {
        tokio::select! {
            ended = &mut taking => return ended,
            _ = moved.recv() => {}
        }
        if ask.exists()
            && let Some(word) = words.next()
        {
            seen();
            std::fs::remove_file(&ask).expect("the ask is read");
            unit_says(&tern.given.harness, word);
        }
    }
}

/// What `future` has answered by now, polled once.
fn futures_now<F: Future + Unpin>(future: &mut F) -> Option<F::Output> {
    use std::task::{Context, Poll, Waker};
    match std::pin::Pin::new(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

#[tokio::test(start_paused = true)]
async fn a_harness_is_asked_of_its_unit_and_taken_once_the_unit_says_so() {
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let places = &tern.given.harness;
    // An earlier ask for the same build left the unit's word of it.
    unit_says(places, &format!("took {}", path.display()));
    let before = harness::said_before(places);
    asks(places, &path);
    let ask = places.asks.join("node-harness");
    assert_eq!(
        std::fs::read_to_string(&ask).ok(),
        Some(format!("{} sha256-AAAA\n", path.display())),
        "the ask is the path, a space and its hash, a line, under the profile's name"
    );
    assert_eq!(
        std::fs::read_dir(&places.asks).expect("its asks").count(),
        1,
        "nothing is left beside it"
    );
    let (tells, mut moved) = mpsc::unbounded_channel();
    let waiting = harness::taken(places, (&path, before), &mut moved, WITHIN);
    tokio::pin!(waiting);
    assert!(
        futures_now(&mut waiting).is_none(),
        "the unit's word of an earlier ask isn't its word of this one"
    );
    // The unit takes the ask away as it reads it.
    std::fs::remove_file(&ask).expect("the ask is read");
    tells.send(()).expect("the watch tells it");
    assert!(
        futures_now(&mut waiting).is_none(),
        "an ask read is waited on until the unit says how it ended"
    );
    unit_says(places, "took /nix/store/another-harness");
    tells.send(()).expect("the watch tells it");
    assert!(
        futures_now(&mut waiting).is_none(),
        "its word of another build isn't its word of this one"
    );
    unit_says(places, &format!("took {}", path.display()));
    tells.send(()).expect("the watch tells it");
    assert_eq!(
        futures_now(&mut waiting),
        Some(Ok(())),
        "it is taken as soon as the unit says so, on no clock"
    );
}

#[tokio::test(start_paused = true)]
async fn a_harness_its_unit_refuses_is_refused_in_the_units_words() {
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let places = &tern.given.harness;
    let before = harness::said_before(places);
    asks(places, &path);
    let (_tells, mut moved) = mpsc::unbounded_channel();
    std::fs::remove_file(places.asks.join("node-harness")).expect("the ask is read");
    unit_says(
        places,
        &format!(
            "refused {}: it is older than the image's own",
            path.display()
        ),
    );
    assert_eq!(
        harness::taken(places, (&path, before), &mut moved, WITHIN).await,
        Err(format!(
            "the harness's unit refused {}: it is older than the image's own",
            path.display()
        )),
        "why is the unit's to say, and is passed on"
    );
}

#[tokio::test(start_paused = true)]
async fn a_units_refusal_crosses_without_a_caches_secrets() {
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let places = &tern.given.harness;
    let before = harness::said_before(places);
    asks(places, &path);
    let (_tells, mut moved) = mpsc::unbounded_channel();
    std::fs::remove_file(places.asks.join("node-harness")).expect("the ask is read");
    unit_says(
        places,
        &format!(
            "refused {}: https://builder:hunter2@cache.example/abc.narinfo names no key",
            path.display()
        ),
    );
    assert_eq!(
        harness::taken(places, (&path, before), &mut moved, WITHIN).await,
        Err(format!(
            "the harness's unit refused {}: https://-@cache.example/abc.narinfo names no key",
            path.display()
        )),
        "what its cache is reached with isn't passed on"
    );
}

// A machine's unit refused every harness its node asked it to take,
// a minute apart for hours, and nothing a program reads said so: the
// node told whoever asked and kept only the last take that stood.
// Paused, so the time a unit has is waited on no clock.
#[tokio::test(start_paused = true)]
async fn a_build_the_unit_refuses_is_counted_on_this_machine_and_an_ask_unread_is_not() {
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let older = format!("{}: it is older than the image's own", path.display());
    for (profile, counted) in [
        (&harness::HARNESS, vec!["take:harness"]),
        (&harness::PI, vec!["take:harness", "take:pi"]),
    ] {
        let places = tern.given.harness.of(profile);
        let before = harness::said_before(&places);
        asks(&places, &path);
        let (_tells, mut moved) = mpsc::unbounded_channel();
        std::fs::remove_file(places.asks.join(profile.name)).expect("the ask is read");
        unit_says(&places, &format!("refused {older}"));
        let untaken = harness::ended(&places, (&path, before), &mut moved, WITHIN)
            .await
            .expect_err("the unit refused it");
        assert_eq!(
            tern.given.untaken(profile, untaken),
            format!("the harness's unit refused {older}"),
            "whoever asked is told as it was"
        );
        assert_eq!(
            crate::unlike::counted_here(),
            counted,
            "and the refusal is counted, by the profile asked"
        );
    }
    // The unit's word of the harness stands from above, so this ask
    // is one nothing reads: a unit that isn't there refuses nothing.
    let places = &tern.given.harness;
    let before = harness::said_before(places);
    asks(places, &path);
    let (_tells, mut moved) = mpsc::unbounded_channel();
    let unread = harness::ended(places, (&path, before), &mut moved, WITHIN)
        .await
        .expect_err("nothing read it");
    assert!(!unread.refused, "no unit said it refused: {unread:?}");
    let _told = tern.given.untaken(&harness::HARNESS, unread);
    assert_eq!(
        crate::unlike::counted_here(),
        ["take:harness", "take:pi"],
        "so nothing more is counted"
    );
}

// Paused, so the time a unit has is waited on no clock.
#[tokio::test(start_paused = true)]
async fn an_ask_nothing_reads_or_says_nothing_of_is_refused_saying_which() {
    let (tern, before, path) = with_a_harness_whose_unit_says();
    let places = &tern.given.harness;
    let ask = places.asks.join("node-harness");
    let (_tells, mut moved) = mpsc::unbounded_channel();

    asks(places, &path);
    assert_eq!(
        harness::taken(places, (&path, None), &mut moved, WITHIN).await,
        Err(format!(
            "nothing read the ask at {} within 60s, so the harness still names {} and the ask \
             is taken away: is the unit that takes asks, node-harness-take, there?",
            ask.display(),
            before.display()
        )),
        "an ask nothing read is said as that"
    );
    assert!(
        !ask.exists(),
        "and taken away, so nothing moves unasked later"
    );

    asks(places, &path);
    // The unit reads it, and ends before it says anything.
    std::fs::remove_file(&ask).expect("the ask is read");
    assert_eq!(
        harness::taken(places, (&path, None), &mut moved, WITHIN).await,
        Err(format!(
            "the harness's unit read the ask and has said nothing of {} after 900s, and the \
             harness names {}: its journal says more, as `node-harness-take`",
            path.display(),
            before.display()
        )),
        "an ask read is given as long as a build's check may take, and is no refusal"
    );
}

#[tokio::test(start_paused = true)]
async fn a_unit_that_says_nothing_anywhere_is_answered_by_its_profile() {
    let (tern, _, path) = with_a_harness();
    let places = &tern.given.harness;
    let ask = places.asks.join("node-harness");
    asks(places, &path);
    let (tells, mut moved) = mpsc::unbounded_channel();
    {
        let waiting = harness::taken(places, (&path, None), &mut moved, WITHIN);
        tokio::pin!(waiting);
        assert!(
            futures_now(&mut waiting).is_none(),
            "it waits while the profile names the build before"
        );
        // The unit takes the ask away and moves the profile, as nix
        // does: to a link of its own that names the build.
        std::fs::remove_file(&ask).expect("the ask is read");
        let profile = places.profiles.join(harness::NAME);
        std::os::unix::fs::symlink(&path, places.profiles.join("node-harness-2-link"))
            .expect("the profile's next link");
        std::fs::remove_file(&profile).expect("the profile moves");
        std::os::unix::fs::symlink("node-harness-2-link", &profile).expect("the profile moves");
        tells.send(()).expect("the watch tells it");
        assert_eq!(
            futures_now(&mut waiting),
            Some(Ok(())),
            "it is taken once the profile resolves to the build, through its links"
        );
    }

    let other = tern.build("ppp-harness", false);
    asks(places, &other);
    // The unit reads it, and the profile stays where it was.
    std::fs::remove_file(&ask).expect("the ask is read");
    assert_eq!(
        harness::taken(places, (&other, None), &mut moved, WITHIN).await,
        Err(format!(
            "the harness's unit read the ask and the harness still names {} after 60s, so it \
             refused {} or is still checking it: its journal says which, as \
             `node-harness-take`",
            path.display(),
            other.display()
        )),
        "an ask read with the profile left is never a bare timeout"
    );
}

// The worker image's writer, root's, reads an ask as a path and the
// hash it must have, and takes the path only where its own hash of it
// is that one: an ask of the path alone it refuses, every time.
#[tokio::test]
async fn a_harness_is_asked_of_its_unit_by_its_path_and_the_hash_nix_gives_it() {
    let (tern, _, path) = with_a_harness();
    let take = Take {
        kind: Kind::Harness,
        path: path.clone(),
        onward: Onward::No,
        named: false,
    };
    let asked = asked_of_its_unit(&tern, &take).await;
    assert_eq!(
        asked,
        format!("{} sha256-AAAA\n", path.display()),
        "the path, one space, the hash nix's record of it holds, a line"
    );
}

// DU4LUY's finding on the take (76c616a1): a harness and a build of
// mycelium say how they ended in the one `taken` fact, and only a
// build of mycelium waited on one on trial. A harness taken meanwhile
// wrote `took` over what whoever waits on the trial reads.
#[tokio::test]
async fn a_harness_waits_while_a_build_of_mycelium_proves_itself() {
    let (tern, _, path) = with_a_harness();
    // Its profile names the build already, so a unit that says nothing
    // anywhere would be answered by it, at once.
    let profile = tern.given.harness.profiles.join(harness::NAME);
    std::fs::remove_file(&profile).expect("its profile is let go");
    std::os::unix::fs::symlink(&path, &profile).expect("its profile names the build");
    let trial = tern.build("ppp-mycelium", true);
    here(&tern.given, &mycelium_at(&trial))
        .await
        .expect("a build of mycelium is taken");
    let asked = tern.asked_of_nix();
    let take = Take {
        kind: Kind::Harness,
        path: path.clone(),
        onward: Onward::No,
        named: false,
    };
    let ended = tokio::time::timeout(Duration::from_secs(30), here(&tern.given, &take)).await;
    assert_eq!(
        ended,
        Ok(Err(format!(
            "the build taken last, {}, hasn't proved itself yet, so {} waits: ask again once \
             the `taken` fact says how that ended",
            trial.display(),
            path.display()
        ))),
        "it waits as a build of mycelium does"
    );
    assert_eq!(tern.asked_of_nix(), asked, "nix is asked nothing of it");
    assert!(
        !tern.given.harness.asks.join(harness::NAME).exists(),
        "its unit is asked nothing"
    );
    assert_eq!(
        tern.fact(),
        None,
        "and the fact is left for the trial to say"
    );
}

// On a worker machine nix's own collector swept a harness between the
// node's fetch of it and its unit's look at it: nothing held the path
// against a pass but the fetch itself.
#[tokio::test]
async fn a_harness_fetched_is_held_by_a_root_of_the_nodes_until_its_units_word_is_read() {
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let root = tern.given.links.join("node-harness.fetched");
    let took = [format!("took {}", path.display())];
    let mut held = None;
    let looks = || held = std::fs::read_link(&root).ok();
    let ended = ended_as_its_unit_says(&tern, &path, &took, looks).await;
    assert!(ended.is_ok(), "it is taken: {ended:?}");
    assert_eq!(
        tern.asked_of_nix().first(),
        Some(&format!(
            "nix-store --add-root {} --realise {}",
            root.display(),
            path.display()
        )),
        "nix is asked to hold it as it fetches it"
    );
    assert_eq!(
        held.as_deref(),
        Some(path.as_path()),
        "and holds it while its unit looks"
    );
    assert!(
        root.symlink_metadata().is_err(),
        "the root is let go once the unit's word is read, the profile holding it from then"
    );
}

// The unit looked for a harness its node had fetched and found the
// store without it, a collector's pass having swept it between the
// two, and refused it; the node told whoever asked and fetched
// nothing, so each later ask ended the same.
#[tokio::test]
async fn a_harness_its_unit_finds_the_store_lacks_is_fetched_and_asked_once_more() {
    let fetches = |tern: &Stood| {
        let asked = tern.asked_of_nix();
        asked
            .iter()
            .filter(|one| one.contains("--realise "))
            .count()
    };
    let again = |path: &Path| {
        format!(
            "mycelium: the harness's unit says the store lacks {}, so it is fetched again and \
             asked once more",
            path.display()
        )
    };
    let mut said_again = Vec::new();
    // Each way the unit says so, the path after a colon.
    for lacks in [
        "not valid in the store",
        "not held in the store as it was taken",
        "not read valid in the store once its link was made, and the link is as it was",
    ] {
        let (tern, _, path) = with_a_harness_whose_unit_says();
        let lacked = format!("refused {0}: {lacks}: {0}", path.display());
        let words = [lacked, format!("took {}", path.display())];
        let ended = ended_as_its_unit_says(&tern, &path, &words, || {}).await;
        assert!(ended.is_ok(), "it is taken once fetched again: {ended:?}");
        assert_eq!(fetches(&tern), 2, "fetched a second time: {lacks}");
        said_again.push(again(&path));
    }

    // One the store lacks a second time is refused as the unit said,
    // and counted as the one refusal whoever asked was told.
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let lacked = format!("refused {0}: not valid in the store: {0}", path.display());
    let words = [lacked.clone(), lacked];
    assert_eq!(
        ended_as_its_unit_says(&tern, &path, &words, || {}).await,
        Err(format!(
            "the harness's unit refused {0}: not valid in the store: {0}",
            path.display()
        )),
        "told as the unit said it"
    );
    assert_eq!(fetches(&tern), 2, "and fetched no third time");
    said_again.push(again(&path));
    assert_eq!(
        crate::lines::said_holding("the store lacks"),
        said_again,
        "the log says each time it fetched again"
    );
    assert_eq!(crate::unlike::counted_here(), ["take:harness"]);

    // A build refused for anything else is fetched once.
    let (tern, _, path) = with_a_harness_whose_unit_says();
    let older = format!("{}: it is older than the image's own", path.display());
    assert_eq!(
        ended_as_its_unit_says(&tern, &path, &[format!("refused {older}")], || {}).await,
        Err(format!("the harness's unit refused {older}")),
    );
    assert_eq!(
        fetches(&tern),
        1,
        "what a fetch doesn't mend is fetched once"
    );
}

// The bound only keeps the run short where the take is left waiting on
// a unit, as before this it was: a take refused ends on no clock.
#[tokio::test]
async fn a_harness_whose_hash_nix_spells_otherwise_is_asked_of_no_unit() {
    let tern = stood();
    for (name, found) in [
        ("unhashed-harness", "\"sha256:1bbb\""),
        ("unspelled-harness", "{\"algorithm\":\"sha256\"}"),
    ] {
        let path = tern.build(name, false);
        let take = Take {
            kind: Kind::Harness,
            path: path.clone(),
            onward: Onward::No,
            named: false,
        };
        let ended = tokio::time::timeout(Duration::from_secs(30), here(&tern.given, &take)).await;
        assert_eq!(
            ended,
            Ok(Err(format!(
                "nix describes the hash of {} as {found}, not as one word opening sha256-, \
                 so the harness's unit, which takes a build by that hash, isn't asked",
                path.display()
            ))),
            "refused saying what nix described"
        );
        assert!(
            !tern.given.harness.asks.join(harness::NAME).exists(),
            "and no ask is written"
        );
    }
}
