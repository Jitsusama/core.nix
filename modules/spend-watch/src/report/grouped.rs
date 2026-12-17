//! A period's spend under a cut, summed by name: the tally a report is
//! laid out from, and every period's under every cut as a pass keeps them.
//!
//! A pass keeps seventy, seven periods under ten cuts, and the pieces of
//! the periods overlap: a month's are the week's and today's too. Each
//! tally used to find every piece's group by the text of its fields, so a
//! pass over 180,000 pieces looked up 3.5 million texts, 1.06 of its 2.4
//! seconds on 16 December with no row read for it. A name is one text
//! many pieces point at (`src/name.rs`), so a piece's group is found here
//! by where its fields' texts are held, and by the texts themselves only
//! the first time a place is met: once a cut, not once a period. Two
//! keepers can hold one text in two places, so the places only lead to
//! the group the text decides, and the groups are the ones the texts
//! alone would make.
//!
//! The pieces are walked once for the seventy. A window's are some 70 MB,
//! and walked once a cut to find their groups and again for each period
//! to sum them, they were fetched from memory eighty times a pass, which
//! was most of what the tallies took once the texts were out of it. Each
//! piece is asked every cut's group while it is at hand, and added to
//! every period that holds it, in the pieces' order, so every sum is the
//! sum it was, to the bit.

use super::cuts::{Cut, Fields, Period, Tally, fields, source_line};
use super::row_of::{RowOf, named};
use crate::folded::Fold;
use crate::picture::Picture;
use crate::series::{self, Piece};
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

/// Where the texts of a piece's fields are held, with its number: pieces
/// alike in these are alike in their fields, though not only they.
type Held = ([(usize, usize); 4], i64);

/// A name with its dollars, whether any are estimated and its first
/// hour, as a tally holds it.
type Named = (String, f64, bool, i64);

/// One cut's groups as they are found, a piece at a time: pieces are in
/// one group when the fields their name is made of are the same text.
struct Finding<'a> {
    cut: Cut,
    held: HashMap<Held, usize, Fold>,
    texts: HashMap<Fields<'a>, usize>,
    /// How many times a piece's group was found by the text of its
    /// fields: once for each place its fields' texts are held, however
    /// many pieces point there. Counted for the cases alone.
    #[cfg(test)]
    by_text: usize,
}

impl<'a> Finding<'a> {
    fn of(cut: Cut) -> Finding<'a> {
        Finding {
            cut,
            held: HashMap::default(),
            texts: HashMap::new(),
            #[cfg(test)]
            by_text: 0,
        }
    }

    /// `piece`'s group, found by where its fields' texts are held, and
    /// by the texts themselves the first time a place is met.
    fn group(&mut self, piece: &'a Piece) -> usize {
        let fields = fields(self.cut, piece);
        let places = fields.0.map(|text| (text.as_ptr().addr(), text.len()));
        *self.held.entry((places, fields.1)).or_insert_with(|| {
            #[cfg(test)]
            {
                self.by_text += 1;
            }
            let next = self.texts.len();
            *self.texts.entry(fields).or_insert(next)
        })
    }
}

/// One period's groups under one cut as they are summed, a piece at a
/// time: each group's dollars, whether any are estimated, its first hour
/// and its first piece.
#[derive(Default)]
struct Summing<'a> {
    /// Where each group met is in `groups`, by the group.
    at: Vec<usize>,
    /// The groups in the order of their first piece in the period, so a
    /// name's dollars are summed in the same order every pass.
    groups: Vec<(f64, bool, i64, &'a Piece)>,
}

impl<'a> Summing<'a> {
    fn add(&mut self, group: usize, piece: &'a Piece) {
        if group >= self.at.len() {
            self.at.resize(group + 1, usize::MAX);
        }
        if self.at[group] == usize::MAX {
            self.at[group] = self.groups.len();
            self.groups.push((0.0, false, piece.hour, piece));
        }
        let entry = &mut self.groups[self.at[group]];
        entry.0 += piece.dollars;
        entry.1 |= piece.source.estimated() && piece.dollars > 0.005;
        entry.2 = entry.2.min(piece.hour);
    }

    /// Each name's dollars, whether any are estimated and its first
    /// hour; and the one session, machine or repository each name is a
    /// row of, where it's one. The groups were gathered before any name
    /// is made, so a name is made once a group rather than once a piece:
    /// made for each of a month's pieces under every cut, names were most
    /// of what a pass spent on its reports on 16 November.
    fn names(self, picture: &Picture, cut: Cut) -> (Vec<Named>, BTreeMap<String, RowOf>) {
        // Summed in the order of each name's first group, so a name's
        // dollars come out the same every pass.
        let mut places: HashMap<String, usize> = HashMap::new();
        let mut names: Vec<Named> = Vec::new();
        let mut of: BTreeMap<String, Option<RowOf>> = BTreeMap::new();
        let pieces_named: Vec<&Piece> = self.groups.iter().map(|group| group.3).collect();
        let names_of = named(picture, cut, &pieces_named);
        for ((spent, estimated, first, _), (name, one)) in self.groups.into_iter().zip(names_of) {
            // A name two stand under, or one and spend that's of nothing,
            // is a row of neither.
            let held = of.entry(name.clone()).or_insert_with(|| one.clone());
            if *held != one {
                *held = None;
            }
            let at = *places.entry(name.clone()).or_insert_with(|| {
                names.push((name, 0.0, false, first));
                names.len() - 1
            });
            let entry = &mut names[at];
            entry.1 += spent;
            entry.2 |= estimated;
            entry.3 = entry.3.min(first);
        }
        let of = of.into_iter().filter_map(|(name, one)| Some((name, one?)));
        (names, of.collect())
    }
}

/// A period's pieces and what every cut of it says alike: its days, its
/// whole, whether any of it is estimated and where its figures came from.
struct Spent<'a> {
    pieces: &'a [Piece],
    tally: Tally,
}

impl<'a> Spent<'a> {
    fn of(picture: &'a Picture, period: Period) -> Spent<'a> {
        let (from, to) = period.days(&picture.zone, picture.now);
        let pieces = picture.between(from, to);
        Spent {
            pieces,
            tally: Tally {
                at: picture.now,
                from,
                to,
                total: series::total(pieces),
                estimated: series::estimated(pieces),
                source: source_line(pieces),
                names: Vec::new(),
            },
        }
    }

    /// Which of the picture's pieces are the period's, by their order.
    fn within(&self, picture: &Picture) -> Range<usize> {
        let before = self.pieces.as_ptr().addr() - picture.pieces.as_ptr().addr();
        let first = before / size_of::<Piece>();
        first..first + self.pieces.len()
    }
}

/// A period's spend, cut one way, summed by name.
pub fn tally(picture: &Picture, period: Period, cut: Cut) -> Tally {
    tally_of(picture, period, cut).0
}

/// A period's spend, cut one way, summed by name, and the one session,
/// machine or repository each name is a row of, where it's one.
pub fn tally_of(picture: &Picture, period: Period, cut: Cut) -> (Tally, BTreeMap<String, RowOf>) {
    let Spent { pieces, mut tally } = Spent::of(picture, period);
    let (mut finding, mut summing) = (Finding::of(cut), Summing::default());
    for piece in pieces {
        summing.add(finding.group(piece), piece);
    }
    let (names, of) = summing.names(picture, cut);
    tally.names = names;
    (tally, of)
}

/// One period's spend under one cut, with what each name is a row of.
pub type Kept = (Period, Cut, Tally, BTreeMap<String, RowOf>);

/// Every period's spend under every cut, each as [`tally_of`] sums it, a
/// cut at a time: the pieces any period holds are walked once, each
/// grouped under every cut and added to every period that holds it.
pub fn tallies(picture: &Picture) -> Vec<Kept> {
    let periods = Period::ALL.map(|period| (period, Spent::of(picture, period)));
    let within = periods.each_ref().map(|(_, spent)| spent.within(picture));
    let mut cuts = Cut::ALL.map(|cut| {
        let sums = Period::ALL.map(|_| Summing::default());
        (Finding::of(cut), sums)
    });
    let first = within.iter().map(|held| held.start).min().unwrap_or(0);
    for (nth, piece) in picture.pieces.iter().enumerate().skip(first) {
        let holds = within.each_ref().map(|held| held.contains(&nth));
        for (finding, sums) in &mut cuts {
            let group = finding.group(piece);
            for (summing, holds) in sums.iter_mut().zip(holds) {
                if holds {
                    summing.add(group, piece);
                }
            }
        }
    }
    let mut kept = Vec::with_capacity(Cut::ALL.len() * periods.len());
    for (finding, sums) in cuts {
        for (summing, (period, spent)) in sums.into_iter().zip(&periods) {
            let (names, of) = summing.names(picture, finding.cut);
            let tally = Tally {
                names,
                ..spent.tally.clone()
            };
            kept.push((*period, finding.cut, tally, of));
        }
    }
    kept
}

#[cfg(test)]
#[path = "grouped_tests.rs"]
mod tests;
