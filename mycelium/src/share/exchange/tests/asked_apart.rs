//! A quest more than one end names to a machine that holds none of
//! its texts, each over a link of its own: which texts that machine
//! asks each end for, how many bodies cross for the texts it lacked,
//! and what it says of a text another link laid before its turn.

use super::beside_record::{lacked_by_tern, link_home, made_two};
use super::held_already::{asked_at_a_look, asks_in, heard_each, keys_of, named_by, sent_in};
use super::*;

/// As many texts as twelve rounds of asks take: enough that two
/// ends asked in orders of their own are seldom asked the same
/// text, and few enough to cross in a moment.
const TEXTS: usize = 12 * ASKED_AT_ONCE;

/// The paths of the texts.
fn texts() -> Vec<String> {
    (0..TEXTS)
        .map(|at| format!("attachments/text-{at:03}.md"))
        .collect()
}

/// The keys the texts are kept under.
fn text_keys() -> Vec<String> {
    keys_of(texts())
}

/// Passes what each end says to the other until neither has more to
/// say, as [`talk`] does, for as many rounds as the texts take:
/// [`talk`] gives up after twenty, fewer than these cross in.
fn talk_on(one: &mut Exchange, two: &mut Exchange) {
    one.watch.hear_anything();
    two.watch.hear_anything();
    let mut to_two = one.look().expect("one looks");
    let mut to_one = two.look().expect("two looks");
    for _ in 0..=TEXTS {
        if to_one.is_empty() && to_two.is_empty() {
            return;
        }
        let next_two = heard_each(std::mem::take(&mut to_two), two);
        to_two = heard_each(std::mem::take(&mut to_one), one);
        to_one = next_two;
    }
    panic!("the two ends never stopped talking");
}

/// Osprey's end and a worker's of a link begun now, talking until
/// the worker holds all osprey does.
fn brought_by(osprey: &Machine, worker: &Machine) {
    let (mut near, mut far) = link_home(osprey, worker);
    talk_on(&mut near, &mut far);
}

/// Kestrel, a third worker osprey made and gave [`QUEST`] to write,
/// each of the three workers told of the others.
fn made_third(osprey: &Machine, skiff: &Machine, tern: &Machine) -> Machine {
    let kestrel = Machine::new("kestrel");
    let given = osprey.places.give_to_write("kestrel", QUEST);
    given.expect("given to kestrel");
    for worker in [&kestrel, skiff, tern] {
        brought_by(osprey, worker);
    }
    kestrel
}

/// The links tern takes the texts over, each as its sender's end
/// and tern's, osprey's first.
type Links = Vec<(Exchange, Exchange)>;

/// Tern's links to osprey and to each of `workers` beside it,
/// skiff the first of them, and what tern asks on each as its
/// sender names the texts skiff wrote, which every sender holds by
/// then and tern holds none of: a round of them a link, the rest
/// waiting their turn.
fn named_by_each(
    (osprey, skiff, tern): (&Machine, &Machine, &Machine),
    workers: &[&Machine],
) -> (Links, Vec<Vec<Say>>) {
    let mut links = vec![link_home(osprey, tern)];
    links.extend(workers.iter().map(|worker| beside(worker, tern)));
    for (sender, far) in &mut links {
        talk(sender, far);
    }
    for name in texts() {
        skiff.write(&name, "written on skiff\n");
    }
    let keys = text_keys();
    for worker in workers {
        brought_by(osprey, worker);
        assert_eq!(
            named_by(worker, &keys),
            named_by(osprey, &keys),
            "the control: each worker beside tern holds every text as osprey does"
        );
    }
    let ask = |(sender, far): &mut (Exchange, Exchange)| asked_at_a_look(sender, far);
    let asked: Vec<Vec<Say>> = links.iter_mut().map(ask).collect();
    let rounds: Vec<usize> = asked.iter().map(|asks| asks_in(asks)).collect();
    assert_eq!(
        rounds,
        vec![ASKED_AT_ONCE; links.len()],
        "the control: tern asks each end for a round of the texts at once"
    );
    (links, asked)
}

/// How many bodies cross as each sender answers what tern `asked`
/// of it and tern hears each answer, a round a link in turn, the
/// first `stand` of `links` alone going on past the first round,
/// until tern asks nothing more.
fn bodies_crossing(
    links: &mut [(Exchange, Exchange)],
    mut asked: Vec<Vec<Say>>,
    stand: usize,
) -> usize {
    let mut bodies = 0;
    for _ in 0..=TEXTS {
        if asked.iter().all(Vec::is_empty) {
            return bodies;
        }
        let mut sent = Vec::new();
        for ((sender, _), asks) in links.iter_mut().zip(asked.drain(..)) {
            sent.push(heard_each(asks, sender));
        }
        bodies += sent.iter().map(|says| sent_in(says).len()).sum::<usize>();
        for ((_, far), says) in links.iter_mut().zip(sent).take(stand) {
            asked.push(heard_each(says, far));
        }
    }
    panic!("tern never stopped asking");
}

/// The keys of the files `says` ask for, in the order asked.
fn asked_in(says: &[Say]) -> Vec<String> {
    let asked = |say: &Say| match say {
        Say::Want { file, .. } => Some(file.clone()),
        _ => None,
    };
    says.iter().filter_map(asked).collect()
}

// Seen as a hypha of some seven thousand files was given to a
// machine that held none of it, six ends naming it there: each link
// asked for the same files in the same order, so every end sent a
// body of nearly every file, six times the bytes the hypha holds,
// and a wait on its maker gave up with the last files still behind
// bodies that changed nothing.
#[test]
fn two_ends_that_name_a_quest_to_a_machine_holding_none_of_it_are_asked_for_unlike_texts() {
    let (osprey, skiff, tern) = made_two(true);
    let (_, asked) = named_by_each((&osprey, &skiff, &tern), &[&skiff]);
    let mut asked = asked.iter().map(|asks| asked_in(asks));
    let (of_osprey, of_skiff) = (asked.next(), asked.next());
    assert_ne!(
        of_osprey, of_skiff,
        "tern asks skiff for a round of other texts than the round it asks osprey for"
    );
}

// Each link goes on asking as its own bodies land, so a text asked
// of two ends at once still crosses twice, and the last texts are
// every link's. All the rest cross once.
#[test]
fn the_texts_of_a_quest_two_ends_name_cross_about_once_and_not_once_from_each_end() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut links, asked) = named_by_each((&osprey, &skiff, &tern), &[&skiff]);
    let ends = links.len();
    let bodies = bodies_crossing(&mut links, asked, ends);
    assert!(
        bodies <= TEXTS + TEXTS / 2,
        "{bodies} bodies cross for {TEXTS} texts: fewer than half again as many, where \
         each of two ends once sent them all"
    );
    let keys = text_keys();
    assert_eq!(
        (named_by(&tern, &keys), lacked_by_tern(&osprey)),
        (named_by(&osprey, &keys), Vec::new()),
        "tern holds every text, and a wait on osprey reads it so"
    );
}

#[test]
fn the_texts_of_a_quest_three_ends_name_cross_fewer_than_twice_and_not_once_from_each_end() {
    let (osprey, skiff, tern) = made_two(true);
    let kestrel = made_third(&osprey, &skiff, &tern);
    let workers = [&skiff, &kestrel];
    let (mut links, asked) = named_by_each((&osprey, &skiff, &tern), &workers);
    let ends = links.len();
    let bodies = bodies_crossing(&mut links, asked, ends);
    assert!(
        bodies <= 2 * TEXTS,
        "{bodies} bodies cross for {TEXTS} texts: fewer than twice as many, where each \
         of three ends once sent them all"
    );
    let keys = text_keys();
    assert_eq!(
        (named_by(&tern, &keys), lacked_by_tern(&osprey)),
        (named_by(&osprey, &keys), Vec::new()),
        "tern holds every text, and a wait on osprey reads it so"
    );
}

// A text another link laid by its turn is passed over on a link to
// a worker beside too, at the hash that worker named: no body of it
// is asked there. The word that it is held stays the maker's alone.
#[test]
fn a_text_the_maker_brought_by_its_turn_on_the_link_beside_is_asked_of_no_worker_beside() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut links, mut asked) = named_by_each((&osprey, &skiff, &tern), &[&skiff]);
    let mut beside = links.pop().expect("tern's link to skiff");
    let asked = asked.pop().expect("what tern asked skiff for");
    brought_by(&osprey, &tern);
    let keys = text_keys();
    assert_eq!(
        named_by(&tern, &keys),
        named_by(&osprey, &keys),
        "the control: osprey brought every text first"
    );

    let sent = heard_each(asked, &mut beside.0);
    assert_eq!(
        sent_in(&sent).len(),
        ASKED_AT_ONCE,
        "the control: skiff sends the round of texts asked of it before osprey brought them"
    );
    let said = heard_each(sent, &mut beside.1);
    assert_eq!(
        (asks_in(&said), said.len()),
        (0, 0),
        "tern asks skiff for no text whose turn comes, and says to it of none that it \
         holds it"
    );
}

// A session's logs are the largest bodies a carry leaves, and a
// handover's files are asked ahead of the rest: asked by name,
// every end that named them was asked for the same four at once.
#[test]
fn the_files_of_a_handover_two_ends_name_are_asked_of_each_for_unlike_ones() {
    let tern = Machine::new("tern");
    shared(&tern, QUEST, "# Carried\n");
    let state = holding(b"written on skiff\n");
    let asked_of = |sender: &'static str| {
        let mut far = tern.exchange(&Machine::new(sender));
        for at in 0..TEXTS {
            let bundle = format!("scratch/handover/skiff/old-{at:03}.bundle");
            far.queue(QUEST, bundle, &state);
            far.queue(QUEST, format!("record/attachments/text-{at:03}.md"), &state);
        }
        let asked = asked_in(&far.ask_more(QUEST));
        let (carried, rest): (Vec<String>, Vec<String>) =
            asked.into_iter().partition(|key| in_handover(key));
        assert_eq!(
            (carried.len(), rest.len()),
            (HANDOVER_AT_ONCE, ASKED_AT_ONCE - HANDOVER_AT_ONCE),
            "the control: half the asks made of {sender} are the handover's"
        );
        carried
    };
    assert_ne!(
        asked_of("skiff"),
        asked_of("osprey"),
        "tern asks each end for other files of the handover"
    );
}

// An ask that lapsed and waits again was to wait behind the files
// that waited already. Asked by name, it took the first turn its
// name came to, ahead of every file named after it.
#[test]
fn a_text_queued_again_unnamed_waits_behind_those_the_other_end_named() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    shared(&tern, QUEST, "# Shared\n");
    let mut far = tern.exchange(&skiff);
    let state = holding(b"written on skiff\n");
    for key in text_keys().into_iter().take(2 * ASKED_AT_ONCE) {
        far.queue(QUEST, key, &state);
    }
    // Its name sorts ahead of every text's.
    let again = "record/attachments/again.md";
    let queued = far.to_want.entry(QUEST.to_owned()).or_default();
    queued.insert(again.to_owned());
    let first = asked_in(&far.ask_more(QUEST));
    assert_eq!(first.len(), ASKED_AT_ONCE, "the control: a round is asked");
    assert!(
        first.iter().all(|key| key != again),
        "it takes no turn while a text the other end named waits: {first:?}"
    );
    // Each round lands, and its turns go to the next.
    far.wanted.clear();
    let second = asked_in(&far.ask_more(QUEST));
    assert_eq!(second.len(), ASKED_AT_ONCE, "the control: the rest are");
    far.wanted.clear();
    assert_eq!(
        asked_in(&far.ask_more(QUEST)),
        [again],
        "and is asked once each of them has had its turn"
    );
}

// The asks made together are said by name, whatever texts they are
// of, so the other end reads its disk in that order and a quest of
// few files is asked whole as it always was.
#[test]
fn a_quest_with_no_more_texts_waiting_than_are_asked_at_once_is_asked_for_them_by_name() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut near, mut far) = link_home(&osprey, &tern);
    talk(&mut near, &mut far);
    let names: Vec<String> = texts().into_iter().take(ASKED_AT_ONCE).collect();
    for name in &names {
        skiff.write(name, "written on skiff\n");
    }
    brought_by(&osprey, &skiff);
    let asked = asked_in(&asked_at_a_look(&mut near, &mut far));
    let keys: Vec<String> = names.iter().map(|name| format!("record/{name}")).collect();
    assert_eq!(
        asked, keys,
        "tern asks osprey for every text at once, the first by name first"
    );
}

// Every text waits its turn on every link that named it, so an end
// that stops sending leaves none unasked: the link that goes on
// asks in its turn for each text the other never brought.
#[test]
fn a_quest_one_of_two_ends_stops_sending_is_laid_whole_by_the_end_that_goes_on() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut links, asked) = named_by_each((&osprey, &skiff, &tern), &[&skiff]);
    let bodies = bodies_crossing(&mut links, asked, 1);
    assert_eq!(
        bodies,
        TEXTS + ASKED_AT_ONCE,
        "the control: skiff sends the one round asked of it, which never comes, and \
         osprey sends every text"
    );
    let keys = text_keys();
    assert_eq!(
        (named_by(&tern, &keys), lacked_by_tern(&osprey)),
        (named_by(&osprey, &keys), Vec::new()),
        "tern holds every text, and a wait on osprey reads it so"
    );
}
