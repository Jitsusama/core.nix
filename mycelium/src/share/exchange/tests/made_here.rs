//! A quest kept on a worker machine that nothing ever shared, as the
//! worker's link to the machine that made it looks: the worker's node
//! shares it itself, whatever a session's harness asked or didn't.

use super::*;

/// A quest a session on tern made, which nothing shared.
const MADE: &str = "QEST-20261211-MADE01";

/// What tern's log says of each quest its walk shares, past its id.
const SHARED: &str = "a hypha made here that nothing had shared, as its link to skiff looked: \
                      skiff takes it up where it holds no hypha of that id and fewer than 1024 \
                      hyphae this machine began stand there";

/// What tern's log says of a quest its walk was refused, before why.
const REFUSED: &str = "is kept here and shared by nothing, and this node's own share of it as \
                       its link to skiff looked was refused: ";

/// How tern's log ends what it says of a quest its walk was refused.
const AGAIN: &str = ". A later walk tries it again; this is said once an hour while that \
                     link stands";

/// What tern's log says once more went unshared than it names.
const MORE: &str = "more hyphae kept here and shared by nothing went unshared so than the 8 \
                    named, none of them named; this is said once an hour while that link \
                    stands";

/// The README of a quest that ended where it was made.
const ENDED: &str = "---\nstatus: concluded\n---\n# Ended there\n";

/// How tern's log opens what it says of the quests a walk left.
const LEFT: &str = "this node leaves unshared what is kept here, shared by nothing and said \
                    ended by its own README or that of a hypha above it: ";

/// Skiff's end of a link to tern, a worker that skiff made, and
/// tern's end of it.
fn linked(skiff: &Machine, tern: &Machine) -> (Exchange, Exchange) {
    let mut far = tern.exchange(skiff);
    far.made = Made::ByTheOther;
    (skiff.exchange(tern).for_worker(), far)
}

/// As [`linked`], tern's first walk due at its next look, as on a
/// link that heard what skiff shares.
fn linked_due(skiff: &Machine, tern: &Machine) -> (Exchange, Exchange) {
    let (near, mut far) = linked(skiff, tern);
    due_again(&mut far);
    (near, far)
}

/// Lays quest `id` on `machine` as a session there makes one: a
/// record with a README, which nothing shares.
fn made(machine: &Machine, id: &str) {
    written(machine, id, &format!("# {id}, made there\n"));
}

/// Lays quest `id` on `machine` with a link for its README, which
/// no share of a session's kind reads, so its share is refused.
fn made_unread(machine: &Machine, id: &str) {
    let record = machine.places.quests.join(id);
    fs::create_dir_all(&record).expect("the record made");
    std::os::unix::fs::symlink("/nowhere/README.md", record.join("README.md")).expect("a link");
}

/// Has `far`'s walk of the quests made on its machine be due at its
/// next look, as ten minutes of a link that stands make it.
fn due_again(far: &mut Exchange) {
    far.made_here.again = Some(Instant::now());
}

/// Has `far`'s first walk be due at its next look though it heard
/// nothing of what the other end shares, as ten minutes of a link
/// make it.
fn first_due(far: &mut Exchange) {
    far.made_here.first = Some(Instant::now());
}

/// Has `far` walk the quests made on its machine now, apart from any
/// look.
fn walks(far: &mut Exchange) {
    due_again(far);
    far.shares_made_here();
}

/// Has `far` walk the quests made on its machine now ([`walks`]),
/// and answers the quests it came to, in their order: each one
/// whose README it read to tell whether it ended.
fn walked(far: &mut Exchange) -> Vec<String> {
    let _ = ended_read_here();
    walks(far);
    ended_read_here()
}

/// The README of a quest made under quest `above`.
fn under(above: &str) -> String {
    format!("---\nparent: {above}\n---\n# Under {above}\n")
}

/// How long from now `far`'s next walk is due: none where it has
/// walked none.
fn next_walk(far: &Exchange) -> Option<Duration> {
    let due = |again: Instant| again.saturating_duration_since(Instant::now());
    far.made_here.again.map(due)
}

/// The quests `machine` shares, in the order of their ids.
fn shares(machine: &Machine) -> Vec<String> {
    let mut quests = machine
        .places
        .ledgers()
        .quests()
        .expect("its ledgers listed");
    quests.sort_unstable();
    quests
}

#[test]
fn a_quest_made_on_a_worker_that_nothing_shared_reaches_its_maker_once_its_shares_are_heard() {
    const PLAN: &str = "plans/PLAN-20261211-MADE01.md";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, MADE);
    put(&tern.places.quests, &format!("{MADE}/{PLAN}"), "# A plan\n");
    // A quest skiff shares with tern, so its first look says what
    // it shares.
    skiff.write("README.md", "# Skiff's\n");
    let given = skiff.places.offer_to("tern", QUEST, &[]);
    given.expect("skiff shares it with tern");
    let (mut near, mut far) = linked(&skiff, &tern);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        [QUEST],
        "tern's first look, which has heard nothing of what skiff shares, walks nothing"
    );
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);

    let plan = fs::read_to_string(skiff.places.quests.join(MADE).join(PLAN)).ok();
    assert_eq!(
        (readme(&skiff, MADE), plan),
        (
            Some(format!("# {MADE}, made there\n")),
            Some("# A plan\n".to_owned())
        ),
        "the quest no session asked to share reaches the machine that made tern, whole"
    );
    assert!(
        skiff.places.given_to_write("tern", MADE),
        "as a quest tern began, given to it to write"
    );
    assert_eq!(
        crate::lines::said_holding(SHARED),
        [format!("this node shared {MADE}, {SHARED}")],
        "and tern's log says once that its node shared it"
    );
    let next = next_walk(&far).map(|next| next.as_secs());
    assert!(
        next.is_some_and(|next| (590..=600).contains(&next)),
        "and the link's next walk is due ten minutes on: {next:?}"
    );
}

#[test]
fn only_a_link_to_the_machine_that_made_this_one_shares_a_quest_made_here() {
    let (skiff, tern, osprey) = (
        Machine::new("skiff"),
        Machine::new("tern"),
        Machine::new("osprey"),
    );
    made(&tern, MADE);
    let mut beside = tern.exchange(&osprey);
    due_again(&mut beside);
    talk(&mut osprey.exchange(&tern), &mut beside);
    assert_eq!(
        shares(&tern),
        Vec::<String>::new(),
        "a link to a machine that didn't make tern shares nothing made there"
    );

    // A quest skiff keeps to itself, as a person's own machine may.
    made(&skiff, "QEST-20261211-KEPT01");
    let (mut near, mut far) = linked_due(&skiff, &tern);
    near.made = Made::ByThisEnd;
    talk(&mut near, &mut far);
    assert_eq!(shares(&tern), [MADE], "and the link to its maker shares it");
    assert_eq!(
        shares(&skiff),
        [MADE],
        "the machine that made tern takes that one up, and shares none of its own"
    );
}

#[test]
fn a_quest_shared_once_or_stopped_by_a_person_is_never_shared_by_the_walk() {
    const STOPPED: &str = "QEST-20261211-STOP01";
    const ONCE: &str = "QEST-20261211-ONCE01";
    const LINKED: &str = "QEST-20261211-LINK01";
    const FILED: &str = "QEST-20261211-FILE01";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, MADE);
    // One a person stopped sharing here.
    shared(&tern, STOPPED, "# Stopped by its person\n");
    tern.places.ledgers().stop(STOPPED).expect("stopped");
    // One shared once, whose kept line of the share's stop can't be
    // read: not knowing how it stopped is not never shared.
    made(&tern, ONCE);
    put(
        &tern.places.state,
        &format!("shared/{ONCE}.stopped"),
        "no line that reads",
    );
    // A link to a quest's record, and a file, each at a quest's name.
    put(&tern.places.home, "apart/README.md", "# Apart\n");
    std::os::unix::fs::symlink(
        tern.places.home.join("apart"),
        tern.places.quests.join(LINKED),
    )
    .expect("a link laid among the quests");
    put(&tern.places.quests, FILED, "a file, no record\n");
    put(&tern.places.quests, "notes/README.md", "# No quest's id\n");

    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    due_again(&mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        [MADE],
        "only the quest never shared is shared, at the first walk and the one after"
    );
    assert!(
        tern.places.ledgers().unshared(STOPPED),
        "and the person's stop stands"
    );
    assert_eq!(
        crate::lines::said_holding(REFUSED),
        Vec::<String>::new(),
        "none of the others is so much as asked for, so none is said refused"
    );
}

#[test]
fn nine_quests_made_there_are_shared_eight_at_the_first_walk_and_the_ninth_at_the_next() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let nth = |nth: usize| format!("QEST-20261211-NINE0{nth}");
    for one in 0..9 {
        made(&tern, &nth(one));
    }
    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        (1..9).map(nth).collect::<Vec<_>>(),
        "the first walk shares eight, the newest id first"
    );

    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern).len(),
        8,
        "a look inside ten minutes of the walk shares no more"
    );

    due_again(&mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        (0..9).map(nth).collect::<Vec<_>>(),
        "and the next walk shares the ninth, the oldest"
    );
}

#[test]
fn a_quest_above_one_made_there_is_shared_before_it_whatever_their_ids() {
    const UNDER: &str = "QEST-20261211-ZZZZ01";
    const ABOVE: &str = "QEST-20261211-AAAA01";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, ABOVE);
    written(&tern, UNDER, &under(ABOVE));
    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    let said = crate::lines::said_holding(SHARED);
    let named: Vec<&str> = said
        .iter()
        .filter_map(|said| said.split(' ').nth(3))
        .collect();
    assert_eq!(
        named,
        [format!("{ABOVE},"), format!("{UNDER},")],
        "both are shared at one walk, the quest above first though the walk comes to \
         the one under it first"
    );
    assert_eq!(
        crate::lines::said_holding(REFUSED),
        Vec::<String>::new(),
        "and neither is said refused"
    );
}

#[test]
fn a_quest_whose_share_is_refused_is_said_once_an_hour_and_keeps_no_ledger() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let nth = |nth: usize| format!("QEST-20261211-RFSD0{nth}");
    for one in 0..10 {
        made_unread(&tern, &nth(one));
    }
    made(&tern, MADE);
    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        [MADE],
        "the quest beside those refused is shared"
    );
    let named = crate::lines::said_holding(REFUSED);
    assert_eq!(named.len(), 8, "eight refused are named: {named:?}");
    let why = format!(
        "{refused} {REFUSED}{refused} isn't shared, since the README of {refused} can't be read: ",
        refused = nth(9)
    );
    assert!(
        named[0].starts_with(&why) && named[0].ends_with(AGAIN),
        "each by its id, why, and when it is tried again: {:?}",
        named[0]
    );
    assert_eq!(
        crate::lines::said_holding("more hyphae kept here"),
        [MORE],
        "and those past them are said once, as more"
    );

    let kept = crate::share::ledger::kept_here();
    walked(&mut far);
    assert_eq!(
        crate::share::ledger::kept_here(),
        kept,
        "a walk of quests refused before keeps no ledger, so no look reads a file of one"
    );
    let said = || {
        (
            crate::lines::said_holding(REFUSED).len(),
            crate::lines::said_holding("more hyphae kept here").len(),
        )
    };
    assert_eq!(said(), (8, 1), "and says nothing a second time");
    // Said once in a link's life, what stands on its second day
    // would go unsaid.
    for _ in 0..4 {
        walked(&mut far);
    }
    assert_eq!(said(), (8, 1), "nor at the sixth walk");
    walked(&mut far);
    assert_eq!(
        said(),
        (16, 2),
        "the seventh, an hour on at the least, says what stands again"
    );

    // One of them mended: its README a file that reads.
    let mended = tern.places.quests.join(nth(9)).join("README.md");
    fs::remove_file(&mended).expect("the link taken away");
    fs::write(&mended, "# Mended\n").expect("a README written");
    walked(&mut far);
    assert_eq!(
        shares(&tern),
        [MADE.to_owned(), nth(9)],
        "a quest refused is judged again at a later walk, and shared once it may be"
    );
}

// Eight bounds what a walk shares, and nothing bounded what it
// judged: a worker keeping many quests whose share is refused would
// judge each of them again at every walk.
#[test]
fn a_walk_judges_sixteen_at_most_and_the_next_begins_past_the_last_it_came_to() {
    const LAST: &str = "QEST-20261211-ALAST1";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let nth = |nth: usize| format!("QEST-20261211-RFSD{nth:02}");
    for one in 0..17 {
        made_unread(&tern, &nth(one));
    }
    made(&tern, LAST);
    let (_, mut far) = linked_due(&skiff, &tern);
    assert_eq!(
        walked(&mut far),
        (1..17).rev().map(nth).collect::<Vec<_>>(),
        "the first walk comes to the sixteen newest and no further"
    );
    assert_eq!(
        (shares(&tern), crate::lines::said_holding(REFUSED).len()),
        (Vec::new(), 8),
        "each of them refused"
    );
    assert_eq!(
        walked(&mut far),
        [nth(0), LAST.to_owned()],
        "the next walk begins past the sixteenth, and comes to none of them again"
    );
    assert_eq!(shares(&tern), [LAST], "so the quest after them is shared");
    assert_eq!(
        walked(&mut far).first(),
        Some(&nth(16)),
        "and a walk that came to the last begins the next at the newest"
    );
}

// Those a walk shared have left the list, so one that stopped for
// having shared its most has nothing to begin past: begun past the
// last it came to, a quest made since would wait for every walk of
// the backlog.
#[test]
fn a_quest_made_after_a_walk_that_shared_its_most_is_shared_at_the_next() {
    const NEWEST: &str = "QEST-20261213-MADE01";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let refused = |nth: usize| format!("QEST-20261212-RFSD0{nth}");
    let live = |nth: usize| format!("QEST-20261211-LIVE0{nth}");
    for one in 0..8 {
        made_unread(&tern, &refused(one));
    }
    for one in 0..9 {
        made(&tern, &live(one));
    }
    let (_, mut far) = linked_due(&skiff, &tern);
    walked(&mut far);
    assert_eq!(
        shares(&tern),
        (1..9).map(live).collect::<Vec<_>>(),
        "the first walk shares eight past the eight refused, its most of each"
    );
    made(&tern, NEWEST);
    let came: Vec<String> = [NEWEST.to_owned()]
        .into_iter()
        .chain((0..8).rev().map(refused))
        .chain([live(0)])
        .collect();
    assert_eq!(
        walked(&mut far),
        came,
        "the next begins at the newest again"
    );
    assert!(
        shares(&tern).contains(&NEWEST.to_owned()),
        "so the quest made since is shared at it"
    );
}

// A quest is shared only under one that is, so each of a chain under
// a quest a person stopped is refused: sixteen of them fill a walk
// before it comes to the one they lie above.
#[test]
fn a_chain_that_fills_a_walk_keeps_no_quest_past_it_from_its_turn() {
    const STOPPED: &str = "QEST-20261210-STOP01";
    const LAST: &str = "QEST-20261211-ALAST1";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&tern, STOPPED, "# Stopped by its person\n");
    tern.places.ledgers().stop(STOPPED).expect("stopped");
    let nth = |nth: usize| format!("QEST-20261212-CHAN{nth:02}");
    written(&tern, &nth(1), &under(STOPPED));
    for one in 2..=17 {
        written(&tern, &nth(one), &under(&nth(one - 1)));
    }
    made(&tern, LAST);
    let (_, mut far) = linked_due(&skiff, &tern);
    assert_eq!(
        walked(&mut far),
        (1..17).map(nth).collect::<Vec<_>>(),
        "the first walk judges the sixteen above the newest, the topmost first"
    );
    walked(&mut far);
    walked(&mut far);
    assert_eq!(
        shares(&tern),
        [LAST],
        "a walk passes one quest at the least, so the quest past the chain is come to"
    );
    let refused = crate::lines::said_holding(REFUSED);
    assert!(
        !refused.iter().any(|said| said.starts_with(&nth(17))),
        "the quest under the sixteen is passed unjudged, and never said refused: {refused:?}"
    );
}

// Begun past the last it came to where that is the last there is,
// the next walk would come to nothing.
#[test]
fn a_walk_that_judged_its_most_and_came_to_the_last_begins_the_next_at_the_newest() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let nth = |nth: usize| format!("QEST-20261211-RFSD{nth:02}");
    for one in 0..16 {
        made_unread(&tern, &nth(one));
    }
    let (_, mut far) = linked_due(&skiff, &tern);
    let all: Vec<String> = (0..16).rev().map(nth).collect();
    assert_eq!(walked(&mut far), all, "the first walk judges all sixteen");
    assert_eq!(
        walked(&mut far),
        all,
        "and the next, none being left past them, judges them again from the newest"
    );
}

#[test]
fn a_walk_that_cant_tell_what_was_never_shared_shares_nothing_and_says_so_once_an_hour() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, MADE);
    // A file where the ledgers' folder would be: whether a ledger,
    // a stop or a line of one is kept there can't be looked for.
    put(&tern.places.state, "shared", "no folder\n");
    let (_, mut far) = linked_due(&skiff, &tern);
    walked(&mut far);
    walked(&mut far);
    let unknown = format!(
        "this node can't tell whether {MADE} was shared here before, so no hypha made here \
         that nothing shared is shared until it can: {} can't be looked for: ",
        tern.places
            .state
            .join(format!("shared/{MADE}.json"))
            .display()
    );
    let said = crate::lines::said_holding("this node can't tell whether");
    assert_eq!(said.len(), 1, "said once over two walks: {said:?}");
    assert!(
        said[0].starts_with(&unknown),
        "naming the quest and the file it couldn't look for: {:?}",
        said[0]
    );
    assert_eq!(
        crate::lines::said_holding(SHARED),
        Vec::<String>::new(),
        "and neither walk shared a quest"
    );
    fs::remove_file(tern.places.state.join("shared")).expect("the file taken away");
    walked(&mut far);
    assert_eq!(
        shares(&tern),
        [MADE],
        "a walk once it can tell shares what was never shared"
    );

    // A file where the quests' folder would be can't be listed.
    let (heron, gull) = (Machine::new("heron"), Machine::new("gull"));
    put(
        gull.places.quests.parent().expect("a folder holds it"),
        "quests",
        "no folder\n",
    );
    let (_, mut far) = linked_due(&heron, &gull);
    for _ in 0..6 {
        walked(&mut far);
    }
    let unlisted = format!(
        "this node can't list its hyphae's folder, {}, so a hypha made here that nothing \
         shared stays unshared until it can: ",
        gull.places.quests.display()
    );
    let said = crate::lines::said_holding("this node can't list its hyphae's folder");
    assert_eq!(said.len(), 1, "said once over six walks: {said:?}");
    assert!(
        said[0].starts_with(&unlisted),
        "naming the folder it couldn't list: {:?}",
        said[0]
    );
    walked(&mut far);
    assert_eq!(
        crate::lines::said_holding("this node can't list its hyphae's folder").len(),
        2,
        "and again at the seventh, an hour on at the least, while it holds"
    );
}

// A look stops the share of a quest ended here that the other end
// doesn't name, and it names none it never heard of: one shared by
// a walk would be kept and ended at every walk. A quest is shared
// only under one that is, so one under a quest left so is left
// with it.
#[test]
fn a_quest_that_ended_there_unshared_is_left_with_those_under_it_and_costs_no_judging() {
    const UNDER: &str = "QEST-20261212-UNDR01";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    // More that ended than a walk judges, each made after the live
    // one, so a walk comes to them first.
    let nth = |nth: usize| format!("QEST-20261212-ENDD{nth:02}");
    for one in 0..17 {
        written(&tern, &nth(one), ENDED);
    }
    written(&tern, UNDER, &under(&nth(0)));
    made(&tern, MADE);
    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        [MADE],
        "the live quest past seventeen that ended is shared at the first walk"
    );
    due_again(&mut far);
    talk(&mut near, &mut far);
    assert_eq!(shares(&tern), [MADE], "and no ended one at either");
    assert_eq!(
        crate::lines::said_holding(SHARED).len(),
        1,
        "and the log says one quest shared, once"
    );
    assert_eq!(
        crate::lines::said_holding(REFUSED),
        Vec::<String>::new(),
        "none is said refused, the one under an ended quest among them"
    );
    let first: Vec<String> = [nth(0), UNDER.to_owned()]
        .into_iter()
        .chain((11..17).rev().map(nth))
        .collect();
    assert_eq!(
        crate::lines::said_holding(LEFT),
        [format!(
            "{LEFT}{}, and 10 more that this walk came to",
            first.join(", ")
        )],
        "those left are said once: eight by name as the walk came to them, the rest counted"
    );
}

// A file of the machine's own that fails a share is no refusal of
// the judging's: the quest's ledger may stand kept by then.
#[test]
fn a_share_that_a_file_of_the_machines_own_fails_is_said_as_failed_once_an_hour() {
    use std::os::unix::fs::PermissionsExt;
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, MADE);
    // The ledgers' folder shut to writing: what is kept there can be
    // looked for, and no ledger kept.
    let ledgers = tern.places.state.join("shared");
    fs::create_dir_all(&ledgers).expect("the ledgers' folder made");
    let moded = |mode| fs::set_permissions(&ledgers, fs::Permissions::from_mode(mode));
    moded(0o555).expect("shut to writing");
    if fs::write(ledgers.join("probe"), "").is_ok() {
        // An account that writes past a folder's mode shuts nothing.
        return;
    }
    let (_, mut far) = linked_due(&skiff, &tern);
    walked(&mut far);
    walked(&mut far);
    moded(0o755).expect("opened again");
    let said = crate::lines::said_holding("looked failed: ");
    let opens = format!(
        "{MADE} is kept here and shared by nothing, and this node's own share of it as its \
         link to skiff looked failed: "
    );
    let ends = ". A later walk tries it again unless its ledger was kept by then, which \
                shares it; this is said once an hour while that link stands";
    assert_eq!(said.len(), 1, "said once over two walks: {said:?}");
    assert!(
        said[0].starts_with(&opens) && said[0].ends_with(ends),
        "as a share that failed, with what follows: {:?}",
        said[0]
    );
    walked(&mut far);
    assert_eq!(shares(&tern), [MADE], "and a later walk shares it");
}

// A quest left for having ended is come to before or after those
// under it, as their ids fall: either way they are left with it.
#[test]
fn each_quest_under_one_that_ended_is_left_whichever_the_walk_comes_to_first() {
    const ABOVE: &str = "QEST-20261212-ZEND01";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let kid = |nth: usize| format!("QEST-20261212-AKID0{nth}");
    written(&tern, ABOVE, ENDED);
    for one in 0..2 {
        written(&tern, &kid(one), &under(ABOVE));
    }
    made(&tern, MADE);
    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    assert_eq!(shares(&tern), [MADE], "the live quest alone is shared");
    assert_eq!(
        crate::lines::said_holding(REFUSED),
        Vec::<String>::new(),
        "neither quest under the ended one, each come to after it, is judged and refused"
    );
    assert_eq!(
        crate::lines::said_holding(LEFT),
        [format!("{LEFT}{ABOVE}, {}, {}", kid(1), kid(0))],
        "each is said left with it"
    );
}

// A quest that ended after it was shared keeps a line of the stop,
// so it is not never shared: a quest under it would be judged, and
// refused for a quest above that no ask can share for long.
#[test]
fn a_quest_under_one_that_ended_once_shared_is_left_and_one_under_a_persons_stop_refused() {
    const ONCE: &str = "QEST-20261210-ONCE01";
    const STOPPED: &str = "QEST-20261210-STOP01";
    const UNDER: &str = "QEST-20261212-UNDR01";
    const HELD: &str = "QEST-20261212-HELD01";
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    written(&tern, ONCE, ENDED);
    put(
        &tern.places.state,
        &format!("shared/{ONCE}.stopped"),
        "no line that reads",
    );
    written(&tern, UNDER, &under(ONCE));
    shared(&tern, STOPPED, "# Stopped by its person\n");
    tern.places.ledgers().stop(STOPPED).expect("stopped");
    written(&tern, HELD, &under(STOPPED));
    let (mut near, mut far) = linked_due(&skiff, &tern);
    talk(&mut near, &mut far);
    assert_eq!(
        crate::lines::said_holding(LEFT),
        [format!("{LEFT}{UNDER}")],
        "the quest under one that ended and is shared no longer is left"
    );
    let refused = crate::lines::said_holding(REFUSED);
    assert!(
        refused.len() == 1 && refused[0].starts_with(&format!("{HELD} {REFUSED}")),
        "and the one under a live quest a person stopped is refused, the stop being \
         theirs to lift: {refused:?}"
    );
    assert!(
        !shares(&tern)
            .iter()
            .any(|quest| quest == UNDER || quest == HELD),
        "neither is shared"
    );
}

// A machine beside this one may say it made it before its maker
// does, so a maker kept on its own first word is shared nothing
// that no session asked for.
#[test]
fn a_maker_kept_on_its_own_first_word_is_shared_nothing_by_the_walk() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, MADE);
    put(&tern.places.state, "said-made-by", "skiff");
    let (_, mut far) = linked_due(&skiff, &tern);
    for _ in 0..6 {
        walked(&mut far);
    }
    assert_eq!(shares(&tern), Vec::<String>::new(), "no walk shares it");
    let said = || crate::lines::said_holding("own first word");
    assert_eq!(
        said(),
        [
            "this node shares no hypha made here that nothing shared as its link to skiff \
          looks, since its record that skiff made this machine was kept on skiff's own \
          first word: a hand that knows its maker writes that machine's name to made-by in \
          this machine's state where it isn't the name there, and then removes the mark \
          said-made-by beside it, with the node stopped"
        ],
        "and six walks say once why, and what mends it"
    );
    walked(&mut far);
    assert_eq!(said().len(), 2, "the seventh says it again");
    fs::remove_file(tern.places.state.join("said-made-by")).expect("the mark taken away");
    walked(&mut far);
    assert_eq!(
        shares(&tern),
        [MADE],
        "a walk once the mark is gone shares it"
    );
}

// A maker that shares nothing with a worker says nothing of what it
// shares, so the first walk can wait for that word only so long.
#[test]
fn the_first_walk_of_a_link_that_hears_nothing_of_its_makers_shares_is_made_ten_minutes_in() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    made(&tern, MADE);
    let (mut near, mut far) = linked(&skiff, &tern);
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        (shares(&tern), next_walk(&far)),
        (Vec::new(), None),
        "looks that heard nothing of what skiff shares walk nothing"
    );
    first_due(&mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        shares(&tern),
        [MADE],
        "the first look ten minutes into the link walks, and shares it"
    );
}
