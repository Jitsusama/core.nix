//! What an end takes a machine held by its reach for, asked of what
//! it keeps of the two machines by hand, past the room of the file
//! that holds the rest of such cases (`../../declared_heard.rs`):
//! when its leaving is spread, and what the words it keeps are said
//! to wait on.

use super::*;
use crate::link::{Here, Homed, Reached, Rehomed, There};

/// What skiff's end of a link with tern keeps of the two machines
/// once skiff has said what it declares, `own`, and tern what it
/// does, `other`, each judged by `guarded`; tern `made` skiff or
/// didn't.
fn taken(
    own: Option<&crate::declared::Declared>,
    other: Option<&crate::declared::Declared>,
    guarded: &Guarded,
    made: bool,
) -> Homed {
    let mut homed = Homed::new(
        true,
        Here::Asking,
        There::Unheard,
        made,
        Reached::AsItDeclares,
    );
    says_itself(&mut homed, own, guarded);
    homed.heard(other, other.is_none(), guarded);
    homed.settle();
    homed
}

/// Has skiff say to `homed` what it declares, `own`, or that it
/// declares nothing, judged by `guarded`.
fn says_itself(homed: &mut Homed, own: Option<&crate::declared::Declared>, guarded: &Guarded) {
    let mut skiff = crate::placement::tests::machine("skiff", "linux", 60, &[]);
    skiff.declared = own.cloned();
    skiff.declares_nothing = own.is_none();
    homed.said(&skiff, guarded);
}

/// Whether `homed`'s link, ending now, leaves after its part of
/// ten seconds and not at once.
fn leaves_spread(homed: &Homed) -> bool {
    homed.leaves == crate::link::node_away::Leaves::Spread
}

/// What the words skiff keeps from tern are said to wait on, as
/// `homed` takes the two machines.
fn waits_because(homed: &Homed) -> String {
    messages::sent::held_back::waited_on(homed, "skiff", "tern")
}

/// What skiff's log is told at a keep of the words it keeps from
/// tern, where `counts` of them wait and are set aside, as `homed`
/// takes the two machines.
fn waits_told(homed: &Homed, counts: (usize, usize)) -> String {
    let why = waits_because(homed);
    messages::sent::held_back::waits_said(("skiff", "tern"), counts, &why)
}

/// What skiff's log is told as its link to tern ends having
/// `let_go` of words that waited.
fn ends_told(let_go: usize) -> String {
    messages::sent::held_back::let_go_said("skiff", "tern", let_go)
}

/// Why skiff answers tern no quest as a machine beside it, over a
/// link `proven` or not, as `homed` takes the two machines.
fn beside_told(homed: &Homed, proven: bool) -> Option<String> {
    let stands = stands_beside((homed.here, homed.there), false, proven);
    let held = matches!(homed.here, Here::Held);
    asks::quests::no_quest_beside(stands, held, "skiff", "tern")
}

/// A machine that costs money, which makes it a worker under any
/// answer.
fn paid() -> crate::declared::Declared {
    serde_json::from_value(json!({
        "reach": ["cove"], "outlives": [], "costs_money": true, "taints": []
    }))
    .expect("a declaration")
}

// Our council 000018, four of its reviewers: the mark that spreads
// a leaving was set by any step out of the hold and never taken
// back, so a link that left its hold and went on slept at an
// ending days later, and told its log of an answer that moved
// nothing. A link leaves spread only where a machine left its hold
// as the end came to hold an answer, and the judging that follows
// ends the link: the end's own machine, with something of a quest
// let go meanwhile, or the other end's. One that left its hold
// with the link going on leaves at once whenever it ends after,
// and so does one whose machine left its hold by what it declares
// under the same silence.
#[test]
fn a_link_leaves_spread_only_where_an_answer_ends_it_by_taking_a_machine_out_of_its_hold() {
    let (unanswered, none) = (Guarded::of_no_node(), Guarded::of(&[]));
    let (cove, plain) = (reaches("cove"), crate::declared::Declared::default());

    let mut own = taken(Some(&cove), Some(&cove), &unanswered, false);
    assert!(
        own.now().is_none() && !own.over(),
        "two held ends share nothing"
    );
    own.lets_go();
    says_itself(&mut own, Some(&cove), &none);
    assert_eq!(
        own.settle(),
        Some(Rehomed::Again),
        "an answer, and it would begin"
    );
    assert!(
        own.over() && leaves_spread(&own),
        "the end's own machine left its hold by an answer, which ends the link: spread"
    );

    let mut other = taken(Some(&plain), Some(&cove), &unanswered, false);
    other.heard(Some(&cove), false, &none);
    assert!(
        other.settle().is_some() && other.over(),
        "it moves how they share"
    );
    assert!(
        leaves_spread(&other),
        "the other end's machine left its hold by an answer, which ends the link: spread"
    );

    let mut goes_on = taken(Some(&cove), Some(&plain), &unanswered, false);
    assert!(
        goes_on.now().is_some(),
        "a held end shares with a lasting one"
    );
    says_itself(&mut goes_on, Some(&cove), &none);
    assert!(
        goes_on.settle().is_none() && !goes_on.over() && !leaves_spread(&goes_on),
        "it left its hold by an answer and the link goes on, so the mark is taken back"
    );
    goes_on.heard(Some(&paid()), false, &none);
    assert!(
        goes_on.settle().is_some() && goes_on.over(),
        "tern costs money now"
    );
    assert!(
        !leaves_spread(&goes_on),
        "an ending for another cause, long after, leaves at once"
    );

    let mut begins = taken(Some(&cove), Some(&cove), &unanswered, false);
    says_itself(&mut begins, Some(&cove), &none);
    assert!(
        matches!(begins.settle(), Some(Rehomed::Began(_))) && !leaves_spread(&begins),
        "it left its hold by an answer and the link begins, so the mark is taken back"
    );

    let mut own_declared = taken(Some(&cove), Some(&paid()), &unanswered, false);
    own_declared.lets_go();
    says_itself(&mut own_declared, Some(&paid()), &unanswered);
    assert_eq!(
        own_declared.settle(),
        Some(Rehomed::Again),
        "skiff costs money now"
    );
    assert!(
        own_declared.over() && !leaves_spread(&own_declared),
        "its own machine left its hold by what it declares, under the same silence: at once"
    );

    let mut declared = taken(Some(&plain), Some(&cove), &unanswered, false);
    declared.heard(Some(&paid()), false, &unanswered);
    assert!(
        declared.settle().is_some() && declared.over(),
        "tern costs money now"
    );
    assert!(
        !leaves_spread(&declared),
        "it left its hold by what it declares, under the same silence: at once"
    );
}

// The same council: nothing read what the words an end keeps are
// said to wait on, where an arm moved would tell of a held machine
// that it has yet to say what it declares, which it has said. A
// held end waits on its own node's answer, and says who to ask; so
// does a worker's end of a held machine; an end whose node has yet
// to say what its machine declares waits on that; and any other on
// what the other end has yet to declare.
#[test]
fn the_words_an_end_keeps_are_said_to_wait_on_the_answer_that_holds_a_machine_by_its_reach() {
    let (unanswered, none) = (Guarded::of_no_node(), Guarded::of(&[]));
    let cove = reaches("cove");
    let asks = "skiff's node has given no answer of the networks it guards, which this end \
                asks of it at each keep; where none comes, ask whoever started skiff's node";

    let own = taken(Some(&cove), None, &unanswered, false);
    assert_eq!(
        waits_because(&own),
        format!("skiff says it always reaches a network and {asks}"),
        "a held end"
    );
    let other = taken(Some(&paid()), Some(&cove), &unanswered, false);
    assert_eq!(
        waits_because(&other),
        format!(
            "tern says it always reaches a network and {asks}; counted with them are the \
             words skiff's own sessions said that a worker can't use, which wait as they do"
        ),
        "a worker's end, of a held machine, which holds its own sessions' words for it too"
    );
    let mut silent = Homed::new(
        true,
        Here::Asking,
        There::Unheard,
        false,
        Reached::AsItDeclares,
    );
    assert_eq!(
        waits_because(&silent),
        "skiff's node has yet to say whether skiff is a worker",
        "an end whose node has yet to say what its machine declares"
    );
    silent.heard(Some(&cove), false, &unanswered);
    assert_eq!(
        waits_because(&silent),
        "skiff's node has yet to say whether skiff is a worker",
        "which is what waits there, whatever the other end is"
    );
    let mut awaited = Homed::new(
        true,
        Here::Asking,
        There::Unheard,
        false,
        Reached::AsItDeclares,
    );
    says_itself(&mut awaited, Some(&paid()), &none);
    awaited.heard(None, false, &none);
    assert_eq!(
        waits_because(&awaited),
        "tern has yet to say what it declares",
        "a worker's end of one yet to declare itself"
    );
}

// The same council, and a hand fault that lived: no case read the
// line a keep says of the words that wait, or the one a link's end
// says of those it lets go. Each whole, of a held end with three
// that wait and two set aside, and of an end that let five go.
#[test]
fn the_log_is_told_how_many_words_wait_and_are_set_aside_and_how_many_a_links_end_lets_go() {
    let own = taken(Some(&reaches("cove")), None, &Guarded::of_no_node(), false);
    assert_eq!(
        waits_told(&own, (3, 2)),
        "skiff passes tern none of the words it keeps that its own sessions didn't say: 3 \
         wait, each read again once a minute for an hour from when it was sent, and 2 more \
         that waited are set aside and read no more for now, as no more than 4096 are read \
         again once a minute; all are judged again once the wait ends on this link, and \
         where the link ends first, its end leaving in order, it keeps for the next link to \
         judge no more than 4096 of them, those that wait and then those set aside last, \
         and lets the others go. They wait because skiff says it always reaches a network \
         and skiff's node has given no answer of the networks it guards, which this end \
         asks of it at each keep; where none comes, ask whoever started skiff's node"
    );
    assert_eq!(
        ends_told(5),
        "skiff's link to tern ends with 5 words that waited let go, past the 4096 it keeps \
         for the next link to judge"
    );
}

// Our council 000019: no row held that a held end refuses an end
// yet to say what it declares, and one yet to say its machine was
// refused nothing, where a worker's end weighs its every word as a
// worker's. A held end refuses what each end asks that didn't make
// it and isn't known to be one of the person's lasting machines:
// one yet to say its machine, one waited on, one yet to declare,
// one held by its reach and a worker, and nothing of an end that
// made it, of a lasting one or of one that declares nothing.
#[test]
fn a_held_end_refuses_the_asks_of_each_end_not_known_to_be_lasting_that_didnt_make_it() {
    let (unanswered, cove) = (Guarded::of_no_node(), reaches("cove"));
    let plain = crate::declared::Declared::default();
    let before = |there: There, made: bool| {
        let mut homed = Homed::new(true, Here::Asking, there, made, Reached::AsItDeclares);
        says_itself(&mut homed, Some(&cove), &unanswered);
        homed
    };
    let refused = |homed: &Homed| homed.refuses_asks() || homed.hears_a_worker();
    for made in [false, true] {
        for there in [There::Unheard, There::Awaited, There::Unsaid] {
            let homed = before(there, made);
            assert_eq!(
                homed.here,
                Here::Held,
                "skiff says a reach and its node gave no answer, so it is held"
            );
            assert_eq!(
                homed.refuses_asks(),
                !made,
                "{there:?}, which made it: {made}"
            );
            assert!(
                !homed.hears_a_worker(),
                "and takes {there:?} for no worker, which made it: {made}"
            );
        }
        let after = |other: Option<&crate::declared::Declared>| {
            let mut homed = taken(Some(&cove), other, &unanswered, false);
            homed.made = made;
            refused(&homed)
        };
        assert_eq!(after(Some(&cove)), !made, "one held by its reach, {made}");
        assert_eq!(after(Some(&paid())), !made, "a worker, {made}");
        assert!(!after(Some(&plain)), "a lasting machine, {made}");
        assert!(!after(None), "one that declares nothing, {made}");
    }
}

// The same council: a held end that asks no quest over a link
// nothing proves, and one that answers none to a machine beside
// it, each said only «ask again», which works only once its node
// answers what it guards. Each says whose answer is waited on and
// who to ask where none comes, before the words a node reads such
// a refusal by: who to ask first, since a node keeps of a
// machine's why only its first letters, and the one that asks says
// after it that its end asks at each keep.
#[test]
fn a_held_end_that_asks_or_answers_no_quest_says_whose_answer_it_waits_on_and_who_to_ask() {
    let (unanswered, cove) = (Guarded::of_no_node(), reaches("cove"));
    let held = taken(Some(&cove), Some(&paid()), &unanswered, false);
    let asks = sends_a_quest(held.here, false).refusal("skiff", "tern");
    assert_eq!(
        asks.as_deref(),
        Some(
            "skiff is held by its reach until its node says what networks it guards, and where \
             none comes ask whoever started that node; its end asks that node at each keep of \
             the link, and neither a key nor a line of skiff's SSH file proves this link is \
             tern's, so no quest is asked of it yet; ask again"
        )
    );
    for proven in [false, true] {
        assert_eq!(
            beside_told(&held, proven).as_deref(),
            Some(
                "skiff answers no machine beside it until its node says what it guards, and \
                 where none comes ask whoever started that node; ask again"
            ),
            "proven {proven}"
        );
    }
}

/// Whether `homed` tells the other end each session as a worker
/// beside it reads one.
fn told_beside(homed: &Homed) -> bool {
    homed.told_as_beside()
}

/// Whether `homed` tells the other end few only for a hold.
fn few_held(homed: &Homed) -> bool {
    homed.few_by_a_hold()
}

// A reach holds a machine to a worker's rules and gives it none of
// a worker's standing, and nothing a hold takes may be lost when
// it lifts. So a worker's end tells a held machine no more of its
// sessions than it tells a worker, each as a worker beside reads
// one, which it undoes whole once the machine is judged one of the
// person's own; it keeps each session a held machine says, since
// nothing asks again for one left out; and it takes none for a
// sibling. An end whose own machine is held answers each as one
// yet to learn what it declares does: what it left out, let go or
// said ended would cost a lasting machine for a hold of a minute.
// The end that made this machine is its home through all of it.
#[test]
fn an_end_tells_a_held_machine_few_keeps_all_it_says_and_takes_none_for_a_sibling() {
    let (unanswered, cove, plain) = (
        Guarded::of_no_node(),
        reaches("cove"),
        crate::declared::Declared::default(),
    );
    let asked = |homed: &Homed| {
        let told = (homed.tells_few(), told_beside(homed));
        (told, homed.keeps_few(), homed.siblings())
    };
    let of = |own: &crate::declared::Declared, other: &crate::declared::Declared, made: bool| {
        asked(&taken(Some(own), Some(other), &unanswered, made))
    };
    let (few_beside, neither) = ((true, true), (false, false));
    assert_eq!(
        of(&paid(), &cove, false),
        (few_beside, false, false),
        "a worker's end, of a held machine"
    );
    assert_eq!(
        of(&paid(), &paid(), false),
        (few_beside, true, true),
        "two workers"
    );
    let others = [
        (&paid(), "a worker"),
        (&cove, "a held machine"),
        (&plain, "a lasting one"),
    ];
    for (other, what) in others {
        assert_eq!(
            of(&cove, other, false),
            (neither, false, false),
            "an end whose own machine is held, of {what}"
        );
    }
    assert_eq!(
        of(&plain, &cove, false),
        (neither, false, false),
        "a lasting end, of a held machine"
    );
    for (own, other) in [(&cove, &paid()), (&cove, &cove), (&paid(), &cove)] {
        assert_eq!(
            of(own, other, true),
            (neither, false, false),
            "the end that made this machine is its home: {own:?}, {other:?}"
        );
    }
    // What the other end is taken for before it has said what it
    // declares: a worker's end tells one yet to say its machine few,
    // whole, and no other; a held end tells none of them few.
    let before = |here: Here, there: There| {
        asked(&Homed::new(true, here, there, false, Reached::AsItDeclares))
    };
    for there in [
        There::Unheard,
        There::Awaited,
        There::Unsaid,
        There::Nothing,
    ] {
        let few = matches!(there, There::Unheard);
        assert_eq!(
            before(Here::Worker, there),
            ((few, false), false, false),
            "a worker's end, of an end {there:?}"
        );
        assert_eq!(
            before(Here::Held, there),
            (neither, false, false),
            "a held end, of an end {there:?}"
        );
    }
}

// Only a hold has a worker's end keep what it told a machine and
// have each line for it wait: of a machine yet to be heard, of a
// worker and of a lasting one it cuts and holds as before, and so
// does every end that isn't a worker's or that made this machine.
#[test]
fn only_a_workers_end_that_didnt_make_a_machine_held_by_its_reach_tells_it_few_for_a_hold() {
    let (unanswered, cove, plain) = (
        Guarded::of_no_node(),
        reaches("cove"),
        crate::declared::Declared::default(),
    );
    let for_a_hold = |own: &crate::declared::Declared, other: &crate::declared::Declared, made| {
        few_held(&taken(Some(own), Some(other), &unanswered, made))
    };
    assert!(
        for_a_hold(&paid(), &cove, false),
        "a worker's end tells a held machine few for its hold"
    );
    let no_holds = [
        (&paid(), &paid(), false),
        (&cove, &cove, false),
        (&cove, &paid(), false),
        (&plain, &cove, false),
        (&paid(), &cove, true),
    ];
    for (own, other, made) in no_holds {
        assert!(
            !for_a_hold(own, other, made),
            "and no other end does: {own:?}, {other:?}, made {made}"
        );
    }
    let theres = [There::Unheard, There::Awaited, There::Unsaid];
    for there in theres
        .into_iter()
        .chain([There::Nothing, There::Worker, There::Lasting])
    {
        assert!(
            !few_held(&Homed::new(
                true,
                Here::Worker,
                there,
                false,
                Reached::AsItDeclares
            )),
            "nor a worker's end of an end {there:?}, which no reach holds"
        );
    }
}

// Nothing failed where an end that is not held was told what a
// held one is. One that would be a machine beside tern once its
// own node has said whether it is a worker says so in the words a
// node reads such a refusal by, and says nothing of the networks
// a node guards; and a held end says of a link nothing proves, or
// of an end that is neither, what any end does.
#[test]
fn an_end_that_is_not_held_answers_no_quest_in_the_words_it_had_and_names_no_guard() {
    use asks::quests::{Beside, no_quest_beside};
    assert_eq!(
        no_quest_beside(Beside::NotYet, false, "skiff", "tern").as_deref(),
        Some(
            "skiff answers tern, a machine beside it, once skiff's node has said whether \
             skiff is a worker; ask again"
        ),
        "an end that is not held, yet to learn whether its own machine is a worker"
    );
    for stands in [Beside::Unproven, Beside::Neither, Beside::Given, Beside::Is] {
        assert_eq!(
            no_quest_beside(stands, true, "skiff", "tern"),
            stands.refusal("skiff", "tern"),
            "a held end, standing {stands:?}"
        );
    }
}

/// The letters a node keeps of why a machine beside answered
/// nothing, where the why says to ask again: a source case holds
/// this to the node's own count.
const A_NODE_KEEPS: usize = 186;

/// The letters a node says such a why whole within, held to the
/// node's own count by the same source case.
const A_NODE_SAYS: usize = 200;

// A held end's two refusals ran past the letters a node keeps of
// one machine's why, so a session read each cut before who to ask
// where that end's node never answers, which every refusal ends
// by. Under names of the most letters a node takes a machine's
// name by, each says who to ask within those letters, and ends by
// the words a node keeps through its cut; and the one that answers
// no quest is said whole.
#[test]
fn a_held_ends_refusals_say_who_to_ask_within_the_letters_a_node_keeps_of_a_why() {
    use asks::quests::{Beside, no_quest_beside};
    let most = crate::node::demand::MOST_NAME_BYTES;
    let name = |first: &str| format!("{first}-{}", "n".repeat(most - 1 - first.len()));
    let (here, other) = (name("skiff"), name("tern"));
    let said = [
        sends_a_quest(Here::Held, false).refusal(&here, &other),
        no_quest_beside(Beside::NotYet, true, &here, &other),
    ];
    for why in said.map(|why| why.expect("a held end refuses each")) {
        let kept: String = why.chars().take(A_NODE_KEEPS).collect();
        let asks_whom =
            (kept.split("ask whoever started").nth(1)).is_some_and(|rest| rest.contains("node"));
        assert!(
            asks_whom && why.ends_with("; ask again"),
            "who to ask within the letters a node keeps, and to ask again last: {why}"
        );
    }
    let answers = no_quest_beside(Beside::NotYet, true, &here, &other).unwrap_or_default();
    assert!(
        answers.chars().count() <= A_NODE_SAYS,
        "a node says the refusal of an answer whole, under the longest names: {answers}"
    );
}
