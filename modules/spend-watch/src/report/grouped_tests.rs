//! The tallies a pass keeps are counted here, never timed: how often a
//! group is found by text, and each sum against the same pieces summed
//! by their text alone.

use super::*;
use crate::collection::tests::config;
use crate::history::History;
use crate::name::Name;
use crate::series::Source;
use crate::stats::count;
use crate::wasted::tests::turn;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z, a Wednesday

/// Forty-five days of turns seven hours apart, over five sessions, each
/// of one of two models and on one of two quests or none, in tenths of a
/// dollar, which no sum of them is exact in: summed in another order, a
/// name's dollars differ in their last bits. Every period holds some,
/// and the longer ones most.
fn picture() -> Picture {
    let history = History::memory();
    for i in 0..155_usize {
        let (at, cost) = (NOW - count(i) * 7.0 * 3600.0, 0.1 * count(1 + i % 7));
        turn(&history, &format!("0199aaaa-{:04}", i % 5), at, cost, i);
    }
    Picture::read(&history, &config(), NOW).unwrap()
}

/// Each of `pieces`' groups under `cut`, how many groups they fall in
/// and how many times a group was found by the text of its fields.
fn grouped(cut: Cut, pieces: &[Piece]) -> (Vec<usize>, usize, usize) {
    let mut finding = Finding::of(cut);
    let of = pieces.iter().map(|piece| finding.group(piece)).collect();
    (of, finding.texts.len(), finding.by_text)
}

/// A period's names and dollars under a cut, each group found by the
/// text of its fields and summed in its pieces' order, then each name
/// over its groups in theirs: what a tally says, made the long way.
fn by_text(picture: &Picture, period: Period, cut: Cut) -> Vec<(String, u64)> {
    let (from, to) = period.days(&picture.zone, picture.now);
    let mut firsts: Vec<&Piece> = Vec::new();
    let mut sums: HashMap<Fields<'_>, f64> = HashMap::new();
    for piece in picture.between(from, to) {
        let key = fields(cut, piece);
        if !sums.contains_key(&key) {
            firsts.push(piece);
        }
        *sums.entry(key).or_default() += piece.dollars;
    }
    let mut names: Vec<(String, f64)> = Vec::new();
    for (piece, (name, _)) in firsts.iter().zip(named(picture, cut, &firsts)) {
        let spent = sums[&fields(cut, piece)];
        match names.iter_mut().find(|(known, _)| *known == name) {
            Some((_, dollars)) => *dollars += spent,
            None => names.push((name, spent)),
        }
    }
    names
        .into_iter()
        .map(|(name, dollars)| (name, dollars.to_bits()))
        .collect()
}

// What the cut is for: a session spends in many hours, and its pieces all
// point at the one text of its id, so its group is found by text once and
// by where that text is held ever after. Found by text once a piece, the
// seventy tallies were 1.06 seconds of a pass over 180,000 pieces.
#[test]
fn a_group_is_found_by_text_once_however_many_pieces_are_in_it() {
    let picture = picture();
    let pieces = picture.pieces.len();
    assert!(pieces >= 150, "the fixture's turns made {pieces} pieces");
    // Five sessions on each of two quests or none, one tool, and two
    // models each as the agent's or a side call's.
    for (cut, groups) in [(Cut::Session, 15), (Cut::Tool, 1), (Cut::Model, 4)] {
        let (_, found, by_text) = grouped(cut, &picture.pieces);
        assert_eq!(
            (found, by_text),
            (groups, groups),
            "{} pieces under {} weren't found by text once a group",
            pieces,
            cut.id()
        );
    }
}

// Two keepers can hold one text in two places (`src/name.rs`), and pieces
// that point at either are alike under the cut: where a text is held only
// leads to its group, and the text decides it.
#[test]
fn one_text_held_in_two_places_is_one_group() {
    let piece = |session: &str, hour: i64| Piece {
        hour,
        tool: Name::from("pi"),
        model: Name::from("opus"),
        session: Name::from(session),
        quest: None,
        repo: Name::from("r"),
        kind: Name::from("agent"),
        persona: Name::default(),
        budget: Name::from("b"),
        machine: Name::default(),
        run: false,
        dollars: 1.0,
        list: 1.0,
        source: Source::List,
    };
    let pieces = [piece("one", 1), piece("two", 1), piece("one", 2)];
    assert_ne!(
        pieces[0].session.as_ptr(),
        pieces[2].session.as_ptr(),
        "the fixture's two names of one text are held in one place"
    );
    let (of, groups, by_text) = grouped(Cut::Session, &pieces);
    assert_eq!(
        (&of[..], groups),
        (&[0, 1, 0][..], 2),
        "a text held in two places wasn't one group, or two texts were"
    );
    assert_eq!(by_text, 3, "each place is asked its text once");
}

// Walking the pieces once for the seventy changes no figure: every period under
// every cut says what its own pieces say summed by their text alone, in
// their order, to the bit; and a period summed by itself says the same as
// one summed among the seventy.
#[test]
fn every_tally_is_its_period_s_pieces_summed_by_text_in_their_order() {
    let picture = picture();
    let kept = tallies(&picture);
    assert_eq!(kept.len(), 70, "a period under a cut was left out");
    for (period, cut, tally, of) in kept {
        let id = format!("{}/{}", period.id(), cut.id());
        let said: Vec<(String, u64)> = tally
            .names
            .iter()
            .map(|(name, dollars, _, _)| (name.clone(), dollars.to_bits()))
            .collect();
        assert_eq!(
            said,
            by_text(&picture, period, cut),
            "{id} isn't its pieces summed by text in their order"
        );
        assert_eq!(
            (tally, of),
            tally_of(&picture, period, cut),
            "{id} summed among the rest isn't {id} summed alone"
        );
    }
    let month: usize = tally(&picture, Period::Days30, Cut::Session).names.len();
    let today: usize = tally(&picture, Period::Today, Cut::Session).names.len();
    assert!(
        month > today && today > 0,
        "the fixture's periods don't differ: {month} names in thirty days, {today} today"
    );
}
