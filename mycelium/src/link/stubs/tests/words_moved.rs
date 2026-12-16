//! What a link is told as the stubs are made again and again: where
//! a making moves only what stubs say, each link's choice takes the
//! stubs that moved and none is chosen anew; where it moves who
//! lives where, or a link is further behind than makings are kept,
//! its stubs are chosen anew. Each case holds what the link is then
//! told to what a choosing anew tells it, so the one road is never
//! told apart from the other by what crosses a link.
//!
//! A module of `../../stubs.rs`'s tests, kept apart since that file
//! is past the length a file may have.

use std::borrow::Borrow;

use super::super::super::built;
use super::*;

/// The link with tern, a peer: its name, and that it is no worker's.
const TERN: (&str, bool) = ("tern", false);

/// The link with kestrel, a worker.
const KESTREL: (&str, bool) = ("kestrel", true);

/// The makings a thread keeps of what moved, as the stubs' choice
/// keeps them: a link this many behind still takes what moved. It
/// is said here by hand and not read from the choice, so that a
/// bound moved there is a case red here.
const KEPT_BACK: usize = 64;

/// Three sessions of kestrel's and three of wren's, both workers,
/// two of tern's, a peer, and one living here, in that order, each
/// id opening with `of` so no other case's stubs are theirs.
fn realm(of: &str) -> Vec<Presence> {
    let mut realm = Vec::new();
    for (machine, count) in [("kestrel", 3), ("wren", 3), ("tern", 2)] {
        for nth in 0..count {
            let session = format!("{of}-{}{nth}", &machine[..1]);
            realm.push(lane(&session, machine, &[]));
        }
    }
    let here = format!("{of}-h0");
    realm.push(presence(&here, None, json!({"session": here})));
    realm
}

/// Has the presence at `nth` of `realm` say `value` in `field`, in a
/// body of its own, as a session's presence written anew is read.
fn says(realm: &mut [Presence], nth: usize, field: &str, value: &str) {
    let mut body = Value::clone(&realm[nth].body);
    body[field] = json!(value);
    realm[nth].body = Arc::new(body);
}

/// What the link with `name`, one to a worker or not, is handed of
/// `reading` at `now` by the choice `kept` for it, a link that was
/// told of every session before: what it is told, as the choice
/// hands it on.
fn handed_by(
    reading: &Reading,
    (name, worker): (&str, bool),
    now: i64,
    kept: &mut Chosen,
) -> impl Borrow<Told> + use<> {
    let none = BTreeSet::new();
    let there = There {
        name,
        worker,
        bare: worker,
        links: &none,
        held: &none,
    };
    chosen_for(reading, there, workers, |_| true, |_, _| false, now, kept)
}

/// What that link is told of `reading` at `now` by the choice `kept`
/// for it, as a copy of its own.
fn told_by(reading: &Reading, link: (&str, bool), now: i64, kept: &mut Chosen) -> Told {
    let handed = handed_by(reading, link, now, kept);
    let told: &Told = handed.borrow();
    told.clone()
}

/// What that link is told of `reading` at `now` with nothing kept for
/// it: its stubs chosen anew.
fn told_anew(reading: &Reading, link: (&str, bool), now: i64) -> Told {
    told_by(reading, link, now, &mut Chosen::default())
}

#[test]
fn a_link_further_behind_than_makings_are_kept_has_its_stubs_chosen_anew() {
    // Proves what is kept of the stubs' makings is bounded: a link
    // that asked at none of more makings than are kept is told by a
    // choosing anew, once, and told what any choosing tells it.
    let mut realm = realm("behind");
    let (mut tern, mut kestrel) = (Chosen::default(), Chosen::default());
    told_by(&Reading::new(realm.clone()), TERN, 0, &mut tern);
    for nth in 0..=KEPT_BACK {
        let state = if nth % 2 == 0 { "busy" } else { "idle" };
        says(&mut realm, 0, "state", state);
        told_by(&Reading::new(realm.clone()), KESTREL, 0, &mut kestrel);
    }
    built::taken("chosen");

    let reading = Reading::new(realm);
    let told = told_by(&reading, TERN, 0, &mut tern);
    let chosen = built::taken("chosen");
    assert_eq!(
        chosen, 1,
        "tern, one making further behind than the {KEPT_BACK} kept, had its stubs chosen \
         {chosen} times"
    );
    assert_eq!(
        told,
        told_anew(&reading, TERN, 0),
        "and is told what a choosing anew tells it"
    );
}

#[test]
fn a_session_that_comes_goes_or_falls_out_of_reach_has_each_links_stubs_chosen_anew() {
    // Proves a making that moves who lives where, in reach or out of
    // it, has every link's stubs chosen anew, a word said in the same
    // making or none: those are what a choice is made by. A session
    // comes, goes and falls out of reach; and, with as many presences
    // after as before, one takes another's place, one comes to live
    // on another machine and one says it ended, which ends its stub.
    let mut realm = realm("came");
    let (mut tern, mut kestrel) = (Chosen::default(), Chosen::default());
    let first = Reading::new(realm.clone());
    told_by(&first, TERN, 2, &mut tern);
    told_by(&first, KESTREL, 2, &mut kestrel);
    built::taken("chosen");

    let mut moved = |what: &str, realm: &[Presence]| {
        let reading = Reading::new(realm.to_vec());
        let peer = told_by(&reading, TERN, 2, &mut tern);
        let worker = told_by(&reading, KESTREL, 2, &mut kestrel);
        let chosen = built::taken("chosen");
        assert_eq!(
            chosen, 2,
            "{what}, and the two links' stubs were chosen {chosen} times"
        );
        assert_eq!(
            peer,
            told_anew(&reading, TERN, 2),
            "{what}: what the peer is told"
        );
        assert_eq!(
            worker,
            told_anew(&reading, KESTREL, 2),
            "{what}: what the worker is told"
        );
        built::taken("chosen");
    };
    realm.push(lane("came-w9", "wren", &[]));
    moved("a session came", &realm);
    realm.remove(1);
    moved("a session went", &realm);
    realm[2].unreachable_since = Some(1);
    moved("a session fell out of reach", &realm);
    says(&mut realm, 0, "state", "busy");
    realm.push(lane("came-w8", "wren", &[]));
    moved("a session said a word as another came", &realm);
    realm[3] = lane("came-w7", "wren", &[]);
    moved("a session took another's place", &realm);
    realm[1] = lane("came-k2", "wren", &[]);
    moved("a session came to live on another machine", &realm);
    says(&mut realm, 4, "ended", "now");
    moved("a session living elsewhere said it ended", &realm);
}
