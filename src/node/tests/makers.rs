//! The tests of a machine that keeps which one made it: what its link's
//! end says that maker relayed is the person's, whatever its node says
//! of who works there, and every other machine's relay is an agent's.

use super::*;

/// The machine kept as having made skiff.
const MAKER: &str = "tern";

/// A room beside skiff, which made nothing.
pub(super) const BESIDE: &str = "wren";

/// What skiff keeps of the machine that made it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Keeps {
    /// No record, on a machine that declares itself a worker: one made
    /// before any was kept.
    None,
    /// [`MAKER`], on a machine that declares itself a worker, as a
    /// room does.
    AsAWorker,
    /// [`MAKER`], on a machine that declares itself no worker: the
    /// person's own, where an end said first that it made it.
    AsNoWorker,
}

/// Skiff as [`a_room_opening_nothing`] makes it, a room whose asker is
/// a link's end, keeping of its maker what `keeps` says, and a person
/// working on it where `attended` does, with the start that room's
/// tests relay.
pub(super) fn a_room(dir: &Path, keeps: Keeps, attended: bool) -> (Shared<Memory>, Start) {
    let (mut link, fenced) = a_room_opening_nothing(dir);
    if keeps != Keeps::AsNoWorker {
        let said = fs::read(&link.declared).expect("it declares");
        let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
        said["reach"] = json!(["remote", "aquifer"]);
        fs::write(
            &link.declared,
            serde_json::to_vec(&said).expect("it is JSON"),
        )
        .expect("this machine's declaration is written");
    }
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("its state is made");
    if keeps != Keeps::None {
        fs::write(state.join("made-by"), MAKER).expect("its maker is kept");
    }
    link.shares = Some(Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state,
    }));
    if attended {
        link.processes = Arc::new(Processes::Folder(dir.join("proc")));
    }
    (link, fenced)
}

/// `fenced`, declaring no fence.
fn declaring_none(fenced: &Start) -> Start {
    Start {
        work: work(vec![Need::Machine("skiff".to_owned())]),
        ..fenced.clone()
    }
}

/// What `link` answers `start` relayed from `from` by an end that says
/// `proven` and `made` as given, asked as its socket is: the fence it
/// began in, by the words its holder's stand-in keeps in `dir`, or why
/// it began nothing.
pub(super) async fn relayed_as(
    link: &Shared<Memory>,
    dir: &Path,
    (from, proven, made): (&str, bool, bool),
    start: Start,
) -> Result<&'static str, String> {
    let given = dir.join("given");
    let _ = fs::remove_file(&given);
    let relayed = Request::Relayed {
        from: from.to_owned(),
        start,
        proven,
        made,
    };
    match answered(link, Ok(relayed)).await {
        Answer::Ok(_) => {}
        Answer::Err(why) => return Err(why),
        Answer::Refused(refused) => return Err(refused.why),
    }
    let words = fs::read_to_string(given).expect("the holder was given its words");
    let fences = ["FENCED=fence", "FENCED=strict"];
    Ok((fences.into_iter())
        .find(|fence| words.contains(fence))
        .unwrap_or("unfenced"))
}

/// Who the newest line of the book of starts in `dir` says asked, the
/// machine it says relayed it, and whether it was refused.
pub(super) fn booked_last(dir: &Path) -> (Value, Value, bool) {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let line: Value =
        serde_json::from_str(book.lines().last().expect("a line")).expect("the book's line");
    (
        line["by"].clone(),
        line["relayed_from"].clone(),
        !line["refused"].is_null(),
    )
}

/// What the run `asked` of `link` wrote as it ran, or why it ran
/// nothing.
async fn ran_on(link: &Shared<Memory>, asked: Run) -> Result<String, String> {
    let (_, mut said) = link.run(asked).await?;
    let mut out = Vec::new();
    loop {
        let ran = tokio::time::timeout(PATIENCE, said.recv()).await;
        match ran.expect("the run ends in time") {
            Some(Ran::Out(piece)) => out.extend(run::bytes(&piece).expect("base64")),
            Some(Ran::Err(_)) => {}
            Some(Ran::Exited(_)) | None => return Ok(String::from_utf8_lossy(&out).into_owned()),
            Some(Ran::Failed(why)) => return Err(why),
        }
    }
}

/// A run of [`SAYS_ITS_FENCE`] on skiff asked from `from`, which says
/// `by` asked it, by an end that says `made` as given, and lets it as
/// no room beside's: an end that hands on what a machine asks itself
/// drops that mark as it hears the run.
fn run_from(from: &str, by: By, made: bool) -> Run {
    Run {
        from: Some(from.to_owned()),
        by: Some(by),
        proven: false,
        made,
        ..run_of("skiff", SAYS_ITS_FENCE)
    }
}

// KP0L6A, 6 December 2026 (33cf7f74), on the council's F18 and F19 of
// the maker's-record naming: a room whose node says a person works
// there took every relay of its link's as theirs, a room beside it's
// too, so a seat's lane begun beside ran as the person's start does,
// counted toward no cell. A machine that keeps which one made it takes
// as the person's only what its link's end says that maker relayed.
// Any other machine's is an agent's, judged as a room no person works
// on judges one: the fence it declares kept over a link a key proved,
// strict otherwise, booked as an agent's and held to an agent's bounds.
#[tokio::test]
async fn a_room_a_person_works_on_takes_a_room_besides_relay_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, true);
    let agents = |kind: &str| (json!({ "Agent": kind }), json!(BESIDE), false);
    let none = declaring_none(&fenced);
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), none.clone()).await,
        Ok("FENCED=strict"),
        "a proven sibling's start declaring no fence is an agent's, so strict"
    );
    assert_eq!(booked_last(dir.path()), agents("strict"), "booked so");
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), fenced.clone()).await,
        Ok("FENCED=fence"),
        "the agent fence it declares is kept, as this room opens nothing"
    );
    assert_eq!(
        booked_last(dir.path()),
        agents("fence"),
        "booked as an agent's, relayed from the room beside, and counted"
    );
    assert!(
        crate::lines::said().iter().any(|line| {
            line.contains("is taken as an agent's: this machine keeps which one made it")
        }),
        "and the log says how it was taken"
    );
    // Held to an agent's bounds: the person's stop on agents stops it.
    fs::write(dir.path().join("starts.stopped"), "").expect("the person's stop");
    let stopped = relayed_as(&link, dir.path(), (BESIDE, true, false), fenced.clone()).await;
    let why = stopped.expect_err("the person stopped agents");
    assert!(
        why.starts_with(
            "skiff takes a relayed start as an agent's where its link's end didn't say it \
             came from the machine that made skiff, and refused it: the person stopped agents"
        ),
        "refused as an agent's, saying how it was judged: {why}"
    );
    // Its maker's isn't, and lands as it always did: in the fence it
    // declares, one declaring none at the room's own level, booked as
    // the person's.
    let persons = (json!("Person"), json!(MAKER), false);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), none.clone()).await,
        Ok("FENCED=fence"),
        "its maker's start is the person's still, stopped by no stop on agents"
    );
    assert_eq!(booked_last(dir.path()), persons, "and booked the person's");
    fs::remove_file(dir.path().join("starts.stopped")).expect("the stop is lifted");
    let mut strict = fenced.clone();
    strict.work.fence = Some(DeclaredFence {
        kind: FenceKind::Strict,
        from: FenceFrom::Spawn,
    });
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), strict).await,
        Ok("FENCED=strict"),
        "and one its maker judged strict is strict"
    );
}

// The same ruling, of a link no key proved: a machine kept as made by
// another takes nothing over it as the person's, whatever name the
// far end gives and whatever its end says of that name. It is an
// agent's start whose declared fence isn't kept, so it runs strict.
#[tokio::test]
async fn a_relay_no_key_proved_is_never_the_persons_where_a_maker_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, true);
    for (from, made) in [(BESIDE, false), (MAKER, false), (MAKER, true)] {
        assert_eq!(
            relayed_as(&link, dir.path(), (from, false, made), fenced.clone()).await,
            Ok("FENCED=strict"),
            "from {from}, said made {made}: an agent's, its declared fence not kept"
        );
        assert_eq!(
            booked_last(dir.path()),
            (json!({ "Agent": "strict" }), json!(from), false),
            "booked as an agent's"
        );
    }
    assert!(
        crate::lines::said().iter().any(|line| {
            line.contains("declares a looser fence than strict, which isn't kept, as no link's")
        }),
        "and the log says why the fence it declared wasn't kept"
    );
    // A key proved its maker's link and the end didn't say so of this
    // relay, as an end from before it said the word: an agent's too.
    assert_eq!(
        relayed_as(
            &link,
            dir.path(),
            (MAKER, true, false),
            declaring_none(&fenced)
        )
        .await,
        Ok("FENCED=strict"),
        "its maker's name alone makes nothing the person's"
    );
}

// A room's journal said of a proven sibling's start only that its
// asker wasn't a link's end, of an end that read from outside as one
// that speaks: nothing told which bar held, nor what the start ran as
// in place of the fence it declared. The line names both.
#[tokio::test]
async fn a_fence_unkept_for_its_asker_says_which_bar_held_and_what_it_starts_as() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, true);
    let unkept = |cause: &str, started_as: &str| {
        let wanted = format!(
            "a start relayed from \"wren\" declares a looser fence than strict, which isn't \
             kept, as its asker isn't a link's end, since {cause}, so it is taken as \
             {started_as}'s: "
        );
        crate::lines::said()
            .iter()
            .any(|said| said.contains(&wanted))
    };
    // The id its end connected by was another's by the time it was read.
    link.client_started = Some(311);
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), fenced.clone()).await,
        Ok("FENCED=strict"),
        "an end whose id was taken again speaks for no link, so strict"
    );
    assert!(
        unkept(
            "its process id was taken again since it connected, or when it started can't be \
             read now",
            "a strictly fenced agent"
        ),
        "the log names the bar and what it starts as: {:?}",
        crate::lines::said()
    );
    // An end a fence bars from gaining privileges, as a session's is:
    // no link's end either, so strict too, and the line names that bar.
    link.client_started = Some(310);
    let status = dir.path().join("proc/31/status");
    fs::write(&status, "Name:\tmycelium\nPPid:\t30\nNoNewPrivs:\t1\n").expect("it is barred");
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), fenced.clone()).await,
        Ok("FENCED=strict"),
        "a barred end speaks for no link, so strict"
    );
    assert!(
        unkept(
            "it is barred from gaining privileges, as a fence bars it",
            "a strictly fenced agent"
        ),
        "the log names that bar in its turn: {:?}",
        crate::lines::said()
    );
}

// The other half: a room whose node says no person works there took
// its maker's relay as any agent's, strict where it declared no fence,
// which a room's launcher refuses, and ran nothing asked from another
// machine, its maker's packing among it. Keeping which machine made
// it, it takes what its link's end says that one relayed as a machine
// a person works on takes its link's relay.
#[tokio::test]
async fn a_room_no_person_works_on_takes_its_makers_relay_as_the_persons() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let none = declaring_none(&fenced);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), none.clone()).await,
        Ok("FENCED=fence"),
        "one declaring no fence begins at the room's own level, its agent fence"
    );
    assert_eq!(
        booked_last(dir.path()),
        (json!("Person"), json!(MAKER), false),
        "booked as the person's, relayed from its maker"
    );
    assert!(
        crate::lines::said().iter().any(|line| {
            line.contains("a start relayed from \"tern\" is taken as the person's")
        }),
        "and the log says so, for the hand that reads how a room's starts landed"
    );
    // A room beside it is key-proved too, and its end says no such
    // word of it; nor is the word taken of a link no key proved, or of
    // a carry's arrival, whose look before it was judged its asker's.
    let arriving = Start {
        carries: true,
        ..none.clone()
    };
    for (marked, start) in [
        ((BESIDE, true, false), none.clone()),
        ((MAKER, false, true), none.clone()),
        ((MAKER, true, true), arriving),
    ] {
        assert_eq!(
            relayed_as(&link, dir.path(), marked, start).await,
            Ok("FENCED=strict"),
            "{marked:?} is an agent's start, as before"
        );
    }
    // The log says each by what it was held to: a relay its maker's
    // word wasn't said of by this machine's record of it, and a
    // carry's arrival, never weighed by that word, as before.
    let said = crate::lines::said();
    for taken in [
        "from \"wren\" is taken as an agent's: this machine keeps which one made it",
        "from \"tern\" is taken as an agent's: no person works on this machine",
    ] {
        assert!(
            said.iter().any(|line| line.contains(taken)),
            "the log says {taken:?}: {said:?}"
        );
    }
    // The word is believed only of a link's end: where sessions run as
    // the node's own account any of them opens this socket and says
    // it, and a session's process forked from the pi that fenced it is
    // no link's end.
    link.starts_apart = false;
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), none.clone()).await,
        Ok("FENCED=strict"),
        "where sessions run as its node's account the word is no proof"
    );
    link.starts_apart = true;
    link.client = Some(50);
    link.client_started = Some(500);
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), none).await,
        Ok("FENCED=strict"),
        "a fenced process saying its relay is its maker's, strict"
    );
}

// The council on this change (F1): a machine says of itself whether an
// arrival keeps the fence it declares, and the machine carrying a
// session there tells it to carry and end by that word. Where a person
// works it said so of every link, which a machine that keeps a maker
// now does only of that maker's: a room beside's arrival is an
// agent's, kept its fence only as a room keeps one. A carry told to
// end by the old word would then begin strict, or nowhere. So such a
// machine says it as a room does, whatever its node says of a person.
#[tokio::test]
async fn a_machine_keeping_a_maker_says_an_arrival_keeps_its_fence_as_a_room_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, true);
    assert!(
        link.keeps_an_arrivals_fence(),
        "one whose agent fence opens nothing keeps a proven arrival's"
    );
    let opens_a_forge = |declared: &Path| {
        declares_agent_fence(declared, |doors| {
            doors.forges.insert("github".to_owned());
        });
    };
    opens_a_forge(&link.declared);
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), fenced).await,
        Ok("FENCED=strict"),
        "where that fence opens a forge, a room beside's relay isn't kept its fence"
    );
    assert!(
        !link.keeps_an_arrivals_fence(),
        "so it says an arrival isn't kept the fence it declares"
    );
    // One that keeps none says what it always did where a person
    // works: every link's arrival is theirs, in the fence it declares.
    let other = tempfile::tempdir().expect("a temporary folder");
    let (link, _) = a_room(other.path(), Keeps::None, true);
    opens_a_forge(&link.declared);
    assert!(link.keeps_an_arrivals_fence(), "as before");
}

// The same of a run: what its link's end says its maker asked runs as
// on a machine a person works on, the person's as theirs and an
// agent's in the fence its maker's node judged it in.
#[tokio::test]
async fn a_room_no_person_works_on_runs_what_its_maker_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let nothing = "runs nothing asked from another machine but the one its link's end says \
                   made it";
    assert_eq!(
        ran_on(&link, run_from(MAKER, By::Person, true)).await,
        Ok("unfenced\n".to_owned()),
        "the person's run its maker hands on runs as theirs"
    );
    let agent = By::Agent(crate::declared::Kind::Strict);
    assert_eq!(
        ran_on(&link, run_from(MAKER, agent, true)).await,
        Ok("strict\n".to_owned()),
        "an agent's, through the launcher of the fence its maker judged it in"
    );
    let siblings = ran_on(&link, run_from(BESIDE, By::Person, false)).await;
    assert!(
        matches!(&siblings, Err(why) if why.contains(nothing)),
        "a room beside's, which no end says made this one, runs nothing: {siblings:?}"
    );
    link.starts_apart = false;
    let shared = ran_on(&link, run_from(MAKER, By::Person, true)).await;
    assert!(
        matches!(&shared, Err(why) if why.contains(nothing)),
        "where sessions run as its node's account the word is no proof: {shared:?}"
    );
    link.starts_apart = true;
    link.client = Some(50);
    link.client_started = Some(500);
    let forged = ran_on(&link, run_from(MAKER, By::Person, true)).await;
    assert!(
        matches!(&forged, Err(why) if why.contains(nothing)),
        "a fenced process saying its run is its maker's runs nothing: {forged:?}"
    );
}

// KP0L6A, 6 December 2026 (0bbe6c93), on the council's F19 of the
// change above: one reading both denied and granted. A record or a
// declaration that can't be read is read as kept and as a worker's,
// the stricter reading of every other machine's relay, and that same
// reading let the maker's word buy the person's starts and runs where
// no person works. There the word grants only on what the node reads
// for itself: its record names the machine that relayed, and what it
// declares was read and is a worker's.
#[tokio::test]
async fn a_room_no_person_works_on_believes_its_makers_word_only_on_what_it_reads_itself() {
    /// What a case leaves in the room's state and of what it declares.
    type Left = fn(&Path, &Path);
    /// Leaves a folder where `file` was, which can't be read as one.
    fn unreadable(file: &Path) {
        let _ = fs::remove_file(file);
        fs::create_dir(file).expect("a folder where the file was");
    }
    let nothing = "runs nothing asked from another machine but the one its link's end says \
                   made it";
    let another = |state: &Path, _: &Path| {
        fs::write(state.join("made-by"), "osprey").expect("another's name");
    };
    let no_record = |state: &Path, _: &Path| unreadable(&state.join("made-by"));
    let undeclared = |_: &Path, declared: &Path| {
        fs::remove_file(declared).expect("its declaration is gone");
    };
    let no_declaration = |_: &Path, declared: &Path| unreadable(declared);
    let cases: [(&str, Left, &str, bool); 4] = [
        ("a record naming another", another, "names \"osprey\"", true),
        (
            "a record it can't read",
            no_record,
            "couldn't be read",
            true,
        ),
        ("no declaration", undeclared, "wasn't read", false),
        (
            "a declaration it can't read",
            no_declaration,
            "wasn't read",
            false,
        ),
    ];
    for (left, leave, why, starts) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
        leave(&dir.path().join("state"), &link.declared);
        let before = crate::lines::said().len();
        let run = ran_on(&link, run_from(MAKER, By::Person, true)).await;
        assert!(
            matches!(&run, Err(refused) if refused.contains(nothing)),
            "{left}: a run its link's end says its maker asked runs nothing: {run:?}"
        );
        if starts {
            let none = declaring_none(&fenced);
            assert_eq!(
                relayed_as(&link, dir.path(), (MAKER, true, true), none).await,
                Ok("FENCED=strict"),
                "{left}: and a start so said is an agent's, strict"
            );
            assert_eq!(
                booked_last(dir.path()).0,
                json!({ "Agent": "strict" }),
                "{left}: booked as one"
            );
        }
        let said = crate::lines::said();
        assert!(
            said[before..].iter().any(|line| {
                line.contains("that \"tern\" made it grants nothing where no person works")
                    && line.contains(why)
            }),
            "{left}: the log says what the node read: {:?}",
            &said[before..]
        );
    }
}

// The same ruling, on F20: a room that kept no record took as its
// maker the first end a key proved to say it made it, a room beside it
// as readily, and where no person works that word then bought the
// person's starts and runs. A record so kept is marked as said, and
// grants nothing there until a hand that knows the maker has checked
// the name and taken the mark away. Where a person works nothing
// changes: the maker's relay stood on that record before the word
// granted anything.
#[tokio::test]
async fn a_room_no_person_works_on_grants_nothing_on_a_maker_kept_at_an_ends_first_word() {
    /// What lays a mark of some shape at its path.
    type Laid = fn(&Path);
    let nothing = "runs nothing asked from another machine but the one its link's end says \
                   made it";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let none = declaring_none(&fenced);
    // As this machine's end of a link lays it when it keeps an end's
    // first word.
    let said_first = dir.path().join("state").join("said-made-by");
    fs::write(&said_first, MAKER).expect("the mark of a first word");
    let before = crate::lines::said().len();
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), none.clone()).await,
        Ok("FENCED=strict"),
        "a start from a maker kept at its first word is an agent's, strict"
    );
    assert_eq!(
        booked_last(dir.path()).0,
        json!({ "Agent": "strict" }),
        "booked as one"
    );
    let run = ran_on(&link, run_from(MAKER, By::Person, true)).await;
    assert!(
        matches!(&run, Err(refused) if refused.contains(nothing)),
        "and its run runs nothing: {run:?}"
    );
    let said = crate::lines::said();
    let said_so = said[before..].iter().filter(|line| {
        line.contains("that \"tern\" made it grants nothing where no person works")
            && line.contains("kept on the first word of an end")
    });
    assert_eq!(
        said_so.count(),
        1,
        "the log says the record was said, not laid, once for the two: {:?}",
        &said[before..]
    );
    // Anything at the mark's name is the mark, whatever it holds (our
    // council, F8): one a power loss left empty, one naming another
    // end than the record, as two that say the word at once can leave
    // it, and a link to nothing.
    let shapes: [(&str, Laid); 3] = [
        ("an empty mark", |mark| {
            fs::write(mark, "").expect("an empty mark");
        }),
        ("a mark naming another end", |mark| {
            fs::write(mark, "osprey").expect("another's name");
        }),
        ("a mark that links nowhere", |mark| {
            std::os::unix::fs::symlink("nowhere", mark).expect("a link to nothing");
        }),
    ];
    for (shape, lay) in shapes {
        let marked = tempfile::tempdir().expect("a temporary folder");
        let (end, _its_fenced) = a_room(marked.path(), Keeps::AsAWorker, false);
        lay(&marked.path().join("state").join("said-made-by"));
        assert_eq!(
            relayed_as(&end, marked.path(), (MAKER, true, true), none.clone()).await,
            Ok("FENCED=strict"),
            "{shape}: its maker's start is an agent's, strict"
        );
        let run = ran_on(&end, run_from(MAKER, By::Person, true)).await;
        assert!(
            matches!(&run, Err(refused) if refused.contains(nothing)),
            "{shape}: and its run runs nothing: {run:?}"
        );
    }
    // The hand's mend: the name checked, the mark taken away.
    fs::remove_file(&said_first).expect("the mark is taken away");
    assert_eq!(
        relayed_as(&link, dir.path(), (MAKER, true, true), none.clone()).await,
        Ok("FENCED=fence"),
        "a record with no such mark is one laid as the machine was made"
    );
    assert_eq!(
        ran_on(&link, run_from(MAKER, By::Person, true)).await,
        Ok("unfenced\n".to_owned()),
        "and its maker's run is the person's"
    );
    let worked_on = tempfile::tempdir().expect("a temporary folder");
    let (link, _fenced) = a_room(worked_on.path(), Keeps::AsAWorker, true);
    fs::write(worked_on.path().join("state").join("said-made-by"), MAKER).expect("the mark");
    assert_eq!(
        relayed_as(&link, worked_on.path(), (MAKER, true, true), none).await,
        Ok("FENCED=fence"),
        "where a person works its maker's start is theirs as before, marked or not"
    );
    assert_eq!(
        ran_on(&link, run_from(MAKER, By::Person, true)).await,
        Ok("unfenced\n".to_owned()),
        "and its run"
    );
}

// And of a run on a room a person works on: a room beside it's ran as
// the person's, unfenced. It runs as an agent's, strictly fenced,
// whoever the room beside says asked it, and its maker's as before.
#[tokio::test]
async fn a_room_a_person_works_on_runs_a_room_besides_ask_strictly_fenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, _fenced) = a_room(dir.path(), Keeps::AsAWorker, true);
    assert_eq!(
        ran_on(&link, run_from(BESIDE, By::Person, false)).await,
        Ok("strict\n".to_owned()),
        "a room beside's run is an agent's, strictly fenced"
    );
    assert_eq!(
        ran_on(&link, run_from(MAKER, By::Person, true)).await,
        Ok("unfenced\n".to_owned()),
        "its maker's is the person's still"
    );
    let fence = By::Agent(crate::declared::Kind::Fence);
    assert_eq!(
        ran_on(&link, run_from(MAKER, fence, true)).await,
        Ok("fence\n".to_owned()),
        "and an agent's its maker hands on runs in the fence that node judged"
    );
    assert_eq!(
        ran_on(&link, run_of("skiff", SAYS_ITS_FENCE)).await,
        Ok("unfenced\n".to_owned()),
        "and one asked here, from no other machine, runs as it always did"
    );
    a_machine_keeping_no_maker_takes_a_relay_as_it_always_did().await;
}

/// Pinned from the test above, since none of it changed: a machine
/// that keeps none as having made it, the person's own among them,
/// is untouched. Where a person works its link's relay is theirs
/// whatever its end says, and where none does every relay is an
/// agent's and no run asked from another machine runs.
async fn a_machine_keeping_no_maker_takes_a_relay_as_it_always_did() {
    // Nor is one that declares itself no worker and keeps a record,
    // as the person's own would where an end said first that it made
    // it: no such word makes its other links' relays an agent's.
    for keeps in [Keeps::None, Keeps::AsNoWorker] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_room(dir.path(), keeps, true);
        let start = declaring_none(&fenced);
        assert_eq!(
            relayed_as(&link, dir.path(), (BESIDE, true, false), start).await,
            Ok("FENCED=fence"),
            "where a person works a link's relay is theirs"
        );
        assert_eq!(
            booked_last(dir.path()),
            (json!("Person"), json!(BESIDE), false),
            "booked as the person's"
        );
        assert_eq!(
            ran_on(&link, run_from(BESIDE, By::Person, false)).await,
            Ok("unfenced\n".to_owned()),
            "and so is a run its link hands on"
        );
    }
    let apart = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(apart.path(), Keeps::None, false);
    let none = declaring_none(&fenced);
    assert_eq!(
        relayed_as(&link, apart.path(), (MAKER, true, true), none).await,
        Ok("FENCED=strict"),
        "where none works, and none is kept as its maker, the word makes nothing theirs"
    );
    let refused = ran_on(&link, run_from(MAKER, By::Person, true)).await;
    assert_eq!(
        refused,
        Err(
            "no person works on this machine, so its node takes whoever asks it, a link's \
             end too, for an agent, and runs nothing asked from another machine"
                .to_owned()
        ),
        "nor does it run what another machine asks, in the words it always said"
    );
}

// KP0L6A, 6 December 2026 (81f95296): a room's node writes each seat's
// presence itself, as the seat reaches it by its worker socket, and
// names its own process the owner. Read as the seat's claim, that put
// the node above every process it starts, so a link it dialled was
// charged to the seat and marked as running below one: the room booked
// its seat as starting what a cell on the room beside it sprouted, and
// started it strict, as its asker was no link's end.
#[tokio::test]
async fn a_room_whose_node_owns_its_seats_presence_takes_its_links_relay_as_a_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    // The link's end is one the node dialled, so the node is its parent.
    let node = std::process::id();
    let procs = dir.path().join("proc");
    let dialled = format!("Name:\tmycelium\nPPid:\t{node}\n");
    fs::write(procs.join("31").join("status"), dialled).expect("its parent is the node");
    let own = procs.join(node.to_string());
    fs::create_dir_all(&own).expect("the node's own folder is made");
    fs::write(own.join("status"), "Name:\tmycelium\nPPid:\t1\n").expect("its status");
    let group = "0::/user.slice/user-1000.slice/session-4.scope\n";
    fs::write(own.join("cgroup"), group).expect("its group");
    let seat = json!({
        "session": "s-seat", "addresses": ["SEAT01"], "groups": [],
        "state": "working", "at": "2026-12-06T14:36:00Z", "fence": "none",
    });
    // Written as the worker socket writes it, the node naming itself its
    // owner, and read into what the node judges, as its loop reads it.
    (link.store)
        .put_own_presence("s-seat", &seat)
        .expect("the node writes its seat's presence");
    link.read_sessions();

    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), fenced.clone()).await,
        Ok("FENCED=fence"),
        "the fence a proven sibling's start declares is kept, as a link's end asked it"
    );
    let starts = fs::read_to_string(dir.path().join("starts.jsonl")).expect("a book");
    let newest = starts.lines().last().expect("a line");
    let booked: Value = serde_json::from_str(newest).expect("the book's line");
    assert_eq!(
        (&booked["started_by"], &booked["relayed_from"]),
        (&Value::Null, &json!(BESIDE)),
        "booked as relayed from the room beside, and as no seat's start: {booked}"
    );
    assert!(
        crate::lines::said().iter().any(|line| {
            line.contains("runs in the agent fence it declares")
                && line.ends_with("and it is charged to None")
        }),
        "and the log says so, naming no cell it counts toward"
    );

    // The bound of that, at the node's own door: with the node's claim
    // marking nothing, a seat's own process is told from a link's end
    // by its fence's marks alone. One barred from gaining privileges,
    // as a fence bars it and this node isn't, speaks for no link with
    // its seat present, so the fence its relay declares isn't kept.
    let barred = format!("Name:\tmycelium\nPPid:\t{node}\nNoNewPrivs:\t1\n");
    fs::write(procs.join("31").join("status"), barred).expect("a fence bars it");
    let before = crate::lines::said().len();
    assert_eq!(
        relayed_as(&link, dir.path(), (BESIDE, true, false), fenced).await,
        Ok("FENCED=strict"),
        "a fenced process's relay is an agent's, whatever fence it declares"
    );
    assert!(
        crate::lines::said()[before..]
            .iter()
            .any(|line| line.contains("it is barred from gaining privileges, as a fence bars it")),
        "and the log says which mark told it"
    );
}

// KP0L6A ac362be4 (6 December): an agent's start that names a zone and
// begins at home for want of its folder ran its command there where no
// tree was cut for it, so a lane did its work in no tree and held a
// seat's time. It runs nothing, as a strict one does, and says why
// last. The maker's relay, taken as the person's, begins where it would
// have, as it always has, whatever fence it declares; and an agent's
// whose folder is there begins in it whatever the cut does.
#[tokio::test]
async fn a_room_runs_nothing_of_an_agents_start_at_home_where_no_tree_is_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let theirs = dir.path().join("worker");
    fs::create_dir_all(&theirs).expect("the sessions' home is made");
    link.launches_as = Some(rustix::process::geteuid().as_raw());
    link.launches_home = Some(theirs);
    let mut said = crate::declared::read(&link.declared).expect("it declares");
    said.trees = Some(crate::declared::Trees {
        cut: dir.path().join("cut"),
    });
    fs::write(&link.declared, serde_json::to_vec(&said).expect("JSON")).expect("written");
    let lacking = Start {
        zone: Some(PathBuf::from("areas/rows")),
        folder: Some(PathBuf::from("world/trees/w-main/src")),
        ..fenced.clone()
    };
    let given = || fs::read_to_string(dir.path().join("given")).expect("its words");
    let nowhere = || given().contains("so it begins nowhere");

    let agents = relayed_as(&link, dir.path(), (BESIDE, true, false), lacking.clone()).await;
    assert_eq!(agents, Ok("FENCED=fence"), "a room beside's is an agent's");
    assert!(
        nowhere(),
        "an agent's at home runs nothing where no tree is cut: {}",
        given()
    );

    let persons = relayed_as(&link, dir.path(), (MAKER, true, true), lacking.clone()).await;
    assert_eq!(persons, Ok("FENCED=fence"), "its maker's is the person's");
    assert!(
        given().contains("so it begins in") && !nowhere(),
        "the person's begins where it would have: {}",
        given()
    );

    let there = Start {
        folder: fenced.folder.clone(),
        ..lacking
    };
    let agents = relayed_as(&link, dir.path(), (BESIDE, true, false), there).await;
    assert_eq!(agents, Ok("FENCED=fence"), "a room beside's is an agent's");
    assert!(
        given().contains("so it begins in") && !nowhere(),
        "an agent's whose folder is there begins in it: {}",
        given()
    );
}
