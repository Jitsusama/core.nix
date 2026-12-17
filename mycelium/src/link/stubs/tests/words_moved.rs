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
        many: false,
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

#[test]
fn a_session_that_says_another_state_has_no_links_stubs_chosen_anew() {
    // Proves a making that moves only what one stub says is taken by
    // each link's choice: none is chosen anew, a link told that stub
    // is told the one made last and every other as it was told it,
    // and a link not told it is told what it was. Each link takes
    // what moved once, and is handed what is kept for it, shared: no
    // copy of it is made for a pass.
    let mut realm = realm("said");
    let (mut tern, mut kestrel) = (Chosen::default(), Chosen::default());
    let first = Reading::new(realm.clone());
    let before = told_by(&first, TERN, 0, &mut tern);
    told_by(&first, KESTREL, 0, &mut kestrel);
    built::taken("chosen");

    says(&mut realm, 0, "state", "busy");
    let next = Reading::new(realm);
    let peer = told_by(&next, TERN, 0, &mut tern);
    let worker = told_by(&next, KESTREL, 0, &mut kestrel);
    let [chosen, taken] = built::taken_each(["chosen", "taken"]);
    assert_eq!(
        chosen, 0,
        "one session said another state, and the two links' stubs were chosen anew {chosen} \
         times"
    );
    assert_eq!(
        taken, 2,
        "each of the two links took what moved once, and they took it {taken} times"
    );
    assert_eq!(
        peer.stubs["said-k0"]["state"], "busy",
        "the peer is told what the session says now: {peer:?}"
    );
    for session in ["said-k1", "said-k2", "said-w0", "said-w1", "said-w2"] {
        assert!(
            Arc::ptr_eq(&before.stubs[session], &peer.stubs[session]),
            "{session}, which said nothing, is the very stub the peer was told"
        );
    }
    assert_eq!(
        peer,
        told_anew(&next, TERN, 0),
        "the peer is told what a choosing anew tells it"
    );
    assert_eq!(
        worker,
        told_anew(&next, KESTREL, 0),
        "and so is the worker, which is told no stub of its own session"
    );
    let once = handed_by(&next, TERN, 0, &mut tern);
    let again = handed_by(&next, TERN, 0, &mut tern);
    let (once, again): (&Told, &Told) = (once.borrow(), again.borrow());
    assert!(
        std::ptr::eq(once, again),
        "the peer is handed what is kept for it at each pass, and no copy of it"
    );
}

#[test]
fn a_run_of_makings_that_move_words_alone_tells_each_link_as_a_choosing_anew_would() {
    // Proves a choice follows makings one after another: a state, a
    // title and a fence, of a worker's session, of a peer's and of
    // one living here, a fence being told to no worker. After each
    // the two links are told what a choosing anew tells them, and
    // over them all nothing was chosen anew. Between any two a
    // thread of its own makes stubs, as a link housed apart does,
    // so the makings this thread keeps are numbered with gaps.
    let mut realm = realm("run");
    let (mut tern, mut kestrel) = (Chosen::default(), Chosen::default());
    let first = Reading::new(realm.clone());
    told_by(&first, TERN, 0, &mut tern);
    told_by(&first, KESTREL, 0, &mut kestrel);
    built::taken("chosen");

    // Each the place of a presence in the realm, and what it says.
    let said = [
        (0, "state", "busy"),
        (4, "title", "another lane"),
        (6, "state", "busy"),
        (0, "state", "idle"),
        (3, "fence", "strict"),
        (7, "title", "a third lane"),
        (8, "state", "busy"),
        (3, "fence", "none"),
    ];
    let mut chosen = 0;
    for (nth, field, value) in said {
        says(&mut realm, nth, field, value);
        let apart = || {
            told_anew(&Reading::new(vec![lane("far-k0", "kestrel", &[])]), TERN, 0);
        };
        std::thread::spawn(apart)
            .join()
            .expect("a thread of its own makes stubs of its own");
        let reading = Reading::new(realm.clone());
        let peer = told_by(&reading, TERN, 0, &mut tern);
        let worker = told_by(&reading, KESTREL, 0, &mut kestrel);
        chosen += built::taken("chosen");
        assert_eq!(
            peer,
            told_anew(&reading, TERN, 0),
            "what the peer is told once the presence at {nth} said the {field} {value}"
        );
        assert_eq!(
            worker,
            told_anew(&reading, KESTREL, 0),
            "what the worker is told once the presence at {nth} said the {field} {value}"
        );
        built::taken("chosen");
    }
    assert_eq!(
        chosen, 0,
        "eight makings that moved words alone had the two links' stubs chosen anew {chosen} \
         times"
    );
}

#[test]
fn a_word_of_one_of_two_presences_of_a_session_moves_only_the_stub_a_link_is_told() {
    // Proves a link told the stub of one of two presences of a
    // session, on two machines, takes a word of that one and none of
    // the other's: it is told of the machine it was told of, as a
    // choosing anew tells it, and nothing is chosen anew.
    let mut twins = vec![
        lane("twin-s0", "kestrel", &[]),
        lane("twin-s0", "wren", &[]),
        lane("twin-k1", "kestrel", &[]),
    ];
    let mut tern = Chosen::default();
    let first = told_by(&Reading::new(twins.clone()), TERN, 0, &mut tern);
    let lives_on = first.stubs["twin-s0"][RELAYED_FROM].clone();
    built::taken("chosen");

    for (nth, state) in [(0, "busy"), (1, "busy"), (0, "idle"), (1, "idle")] {
        says(&mut twins, nth, "state", state);
        let reading = Reading::new(twins.clone());
        let told = told_by(&reading, TERN, 0, &mut tern);
        let chosen = built::taken("chosen");
        assert_eq!(
            chosen, 0,
            "the presence at {nth} said it is {state}, and tern's stubs were chosen anew \
             {chosen} times"
        );
        assert_eq!(
            told.stubs["twin-s0"][RELAYED_FROM], lives_on,
            "tern is told of the session on the machine it was told of: {told:?}"
        );
        assert_eq!(
            told,
            told_anew(&reading, TERN, 0),
            "what tern is told once the presence at {nth} said it is {state}"
        );
        built::taken("chosen");
    }
}

#[test]
fn a_stub_standing_out_of_reach_stays_told_through_a_word_and_ends_when_it_lapses() {
    // Proves a choice that holds a stub standing with no link
    // carrying its session takes a word of another session as any
    // does, the stub standing told, and is chosen anew once that
    // stub stands no longer, which ends it at the link: as the link
    // looks again with nothing moved, the way a lapse comes, and
    // once a word has been said too.
    let mut realm = realm("apart");
    realm[3].unreachable_since = Some(1);
    let mut tern = Chosen::default();
    let first = told_by(&Reading::new(realm.clone()), TERN, 2, &mut tern);
    assert!(
        first.stubs.contains_key("apart-w0"),
        "one out of reach that tern was told of stands told: {first:?}"
    );
    built::taken("chosen");

    says(&mut realm, 0, "state", "busy");
    let reading = Reading::new(realm.clone());
    let told = told_by(&reading, TERN, 3, &mut tern);
    let chosen = built::taken("chosen");
    assert_eq!(
        chosen, 0,
        "another session said a word, and tern's stubs were chosen anew {chosen} times"
    );
    assert_eq!(
        told,
        told_anew(&reading, TERN, 3),
        "tern is told what a choosing anew tells it, the stub out of reach standing"
    );

    let late = 2 + i64::try_from(STANDS.as_millis()).expect("a stub stands minutes");
    let lapsed = told_by(&reading, TERN, late, &mut tern);
    assert_eq!(
        (lapsed.stubs.contains_key("apart-w0"), lapsed.lapsed),
        (false, 1),
        "past its hold, nothing having moved, the stub is told no more and counted as \
         ended: {lapsed:?}"
    );
    says(&mut realm, 1, "state", "busy");
    let after = told_by(&Reading::new(realm), TERN, late, &mut tern);
    assert_eq!(
        (after.stubs.contains_key("apart-w0"), after.lapsed),
        (false, 1),
        "past its hold the stub is told no more and counted as ended: {after:?}"
    );
    assert_eq!(
        after.stubs["apart-k1"]["state"], "busy",
        "and the word said meanwhile is told: {after:?}"
    );
}

#[test]
fn a_link_as_far_behind_as_makings_are_kept_takes_what_moved_at_each() {
    // Proves a link that asked at none of as many makings as are
    // kept takes what moved at every one of them when it asks, with
    // nothing chosen anew.
    let mut realm = realm("kept");
    let (mut tern, mut kestrel) = (Chosen::default(), Chosen::default());
    told_by(&Reading::new(realm.clone()), TERN, 0, &mut tern);
    for nth in 0..KEPT_BACK {
        let title = format!("lane {nth}");
        says(&mut realm, nth % 6, "title", &title);
        told_by(&Reading::new(realm.clone()), KESTREL, 0, &mut kestrel);
    }
    built::taken("chosen");

    let reading = Reading::new(realm);
    let told = told_by(&reading, TERN, 0, &mut tern);
    let chosen = built::taken("chosen");
    assert_eq!(
        chosen, 0,
        "tern, {KEPT_BACK} makings behind, had its stubs chosen anew {chosen} times"
    );
    assert_eq!(
        told,
        told_anew(&reading, TERN, 0),
        "and is told what a choosing anew tells it, each title the last said"
    );
}
