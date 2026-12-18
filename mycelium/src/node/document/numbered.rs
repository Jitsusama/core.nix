//! The words a node's documents say, kept as small numbers.
//!
//! A chemosense's map ([`super::chemosense`]) keeps, for each
//! document, the key of each word it says ([`super::words::keys`]).
//! Kept as the keys themselves, four bytes a word, the map of one
//! laptop's node held 37 MiB. Documents of one store say the same
//! words over and over: that node's store, counted, held 14,808
//! documents that said 7,974,111 keys between them, and 665,086
//! different ones.
//!
//! So each key is known by a number, given in the order the keys are
//! first met ([`Known`]), which gives the words most documents say
//! the smallest; and a document keeps the numbers of its words
//! ascending, each written as how far it stands past the one before,
//! seven bits a byte ([`Said`]). Counted over that store, a word
//! takes 1.12 bytes of its document so, where its key took four.
//! Nothing is lost by it: a document says a word here exactly where
//! its keys held the word's key.
//!
//! A key once met stays known until the node ends, eight bytes each,
//! whether or not a document says it still: what bounds them is the
//! different words of every document the node read since it
//! started, 5.1 MiB of them at that store's count.

use std::collections::BTreeMap;

/// The number each key is known by: the count of keys met before it.
#[derive(Default)]
pub(super) struct Known {
    /// Each key met before the last settling ([`Self::settle`]) with
    /// its number, in the order of the keys.
    settled: Vec<(u32, u32)>,
    /// Each key met since, with its number.
    fresh: BTreeMap<u32, u32>,
}

impl Known {
    /// The number `key` is known by, or none where no document kept
    /// here said it.
    fn number(&self, key: u32) -> Option<u32> {
        let settled = self.settled.binary_search_by_key(&key, |&(key, _)| key);
        let settled = settled.ok().and_then(|at| self.settled.get(at));
        settled
            .map(|&(_, number)| number)
            .or_else(|| self.fresh.get(&key).copied())
    }

    /// The number `key` is known by, which is the next where it
    /// wasn't met before.
    fn learn(&mut self, key: u32) -> u32 {
        if let Some(number) = self.number(key) {
            return number;
        }
        // There are no more keys than a number counts, so the count
        // of those met before one not yet met is a number.
        let met = self.settled.len() + self.fresh.len();
        let number = u32::try_from(met).unwrap_or(u32::MAX);
        self.fresh.insert(key, number);
        number
    }

    /// The words whose keys are `keys`, kept as their numbers.
    pub(super) fn keep(&mut self, keys: &[u32]) -> Said {
        let mut numbers: Vec<u32> = keys.iter().map(|key| self.learn(*key)).collect();
        numbers.sort_unstable();
        numbers.dedup();
        let mut bytes = Vec::with_capacity(numbers.len() + numbers.len() / 8);
        let mut next = 0_u32;
        for number in numbers {
            let mut step = number.wrapping_sub(next);
            loop {
                let [low, ..] = step.to_le_bytes();
                step >>= 7;
                if step == 0 {
                    bytes.push(low & 0x7f);
                    break;
                }
                bytes.push(low | 0x80);
            }
            next = number.wrapping_add(1);
        }
        Said(bytes.into_boxed_slice())
    }

    /// Puts the keys met since the last settling among the settled,
    /// as a look ends: a key is then found by a search of one list of
    /// eight bytes a key, and the keys a look met cost a tree's room
    /// only until its end.
    pub(super) fn settle(&mut self) {
        if self.fresh.is_empty() {
            return;
        }
        let fresh = std::mem::take(&mut self.fresh);
        let mut all = Vec::with_capacity(self.settled.len() + fresh.len());
        let mut settled = std::mem::take(&mut self.settled).into_iter().peekable();
        for met in fresh {
            while let Some(one) = settled.next_if(|one| one.0 < met.0) {
                all.push(one);
            }
            all.push(met);
        }
        all.extend(settled);
        self.settled = all;
    }
}

/// The words one document says, as the numbers its node knows them
/// by ([`Known::keep`]).
pub(super) struct Said(Box<[u8]>);

impl Said {
    /// Marks in `found` each of `wanted` this says, `wanted` being
    /// numbers ascending, each once, and `found` as long: in one walk
    /// of its bytes, which ends at the last number wanted.
    fn marks(&self, wanted: &[u32], found: &mut [bool]) {
        let mut wanted = wanted.iter().zip(found.iter_mut()).peekable();
        let (mut number, mut step, mut shift) = (0_u32, 0_u32, 0_u32);
        for byte in self.0.iter() {
            if wanted.peek().is_none() {
                return;
            }
            step |= u32::from(byte & 0x7f).checked_shl(shift).unwrap_or(0);
            if byte & 0x80 != 0 {
                shift += 7;
                continue;
            }
            number = number.wrapping_add(step);
            while wanted.next_if(|(want, _)| **want < number).is_some() {}
            if let Some((_, found)) = wanted.next_if(|(want, _)| **want == number) {
                *found = true;
            }
            (number, step, shift) = (number.wrapping_add(1), 0, 0);
        }
    }

    /// How many bytes it takes.
    #[cfg(test)]
    fn bytes(&self) -> usize {
        self.0.len()
    }
}

/// An ask's words as the numbers their parts' keys are known by.
pub(super) struct Asked {
    /// Every number a word of the ask has, ascending, each once.
    numbers: Vec<u32>,
    /// For each word, where each of its parts' numbers stands among
    /// those, or none where a part's key is known of no document.
    words: Vec<Option<Vec<usize>>>,
    /// Which of the numbers the document last asked of says.
    found: Vec<bool>,
}

impl Asked {
    /// `words`, each the keys of a word's parts, as `known` numbers
    /// them.
    pub(super) fn of(known: &Known, words: &[Vec<u32>]) -> Self {
        let numbered = |word: &Vec<u32>| -> Option<Vec<u32>> {
            word.iter().map(|key| known.number(*key)).collect()
        };
        let numbered: Vec<Option<Vec<u32>>> = words.iter().map(numbered).collect();
        let mut numbers: Vec<u32> = numbered.iter().flatten().flatten().copied().collect();
        numbers.sort_unstable();
        numbers.dedup();
        let place = |number: &u32| numbers.binary_search(number).ok();
        let places = |word: &Vec<u32>| word.iter().map(place).collect::<Option<Vec<usize>>>();
        let words = (numbered.iter())
            .map(|word| word.as_ref().and_then(places))
            .collect();
        let found = vec![false; numbers.len()];
        Self {
            numbers,
            words,
            found,
        }
    }

    /// Whether `said` says each word of the ask, in the ask's order:
    /// a word where it says every part of it, so a word of no parts
    /// everywhere and one with a part no document says nowhere.
    pub(super) fn said_by(&mut self, said: &Said) -> impl Iterator<Item = bool> + '_ {
        self.found.fill(false);
        said.marks(&self.numbers, &mut self.found);
        let found = &self.found;
        let says = move |at: &usize| found.get(*at).copied().unwrap_or(false);
        (self.words.iter()).map(move |word| word.as_ref().is_some_and(|at| at.iter().all(says)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Asked, Known, Said};

    /// The keys of a document that says the words numbered `words`:
    /// each word's key far from the next's, in the order of the keys.
    fn keys(words: impl Iterator<Item = u32>) -> Vec<u32> {
        let mut keys: Vec<u32> = words.map(key).collect();
        keys.sort_unstable();
        keys
    }

    /// The key of the word numbered `word`.
    fn key(word: u32) -> u32 {
        word.wrapping_mul(0x9e37_79b1)
    }

    /// Whether `said` says each of `words`, each the keys of its
    /// parts.
    fn says(known: &Known, said: &Said, words: &[Vec<u32>]) -> Vec<bool> {
        Asked::of(known, words).said_by(said).collect()
    }

    // Documents of one store say the same words. Kept as their keys,
    // a thousand words took four thousand bytes of every document
    // that said them.
    #[test]
    fn words_every_document_says_take_a_byte_each_of_a_document() {
        let mut known = Known::default();
        let shared = keys(0..1_000);
        let (first, second) = (known.keep(&shared), known.keep(&shared));
        assert_eq!(first.bytes(), 1_000, "a byte a word of the first");
        assert_eq!(second.bytes(), 1_000, "and of each that says them after");
    }

    #[test]
    fn a_document_says_each_word_it_was_kept_with_and_no_other() {
        let mut known = Known::default();
        let (one, other) = (known.keep(&keys(0..50)), known.keep(&keys(40..90)));
        known.settle();
        for word in 0..90 {
            let asked = [vec![key(word)]];
            let in_one = says(&known, &one, &asked);
            let in_other = says(&known, &other, &asked);
            assert_eq!(in_one, [word < 50], "the first says word {word} or not");
            assert_eq!(in_other, [word >= 40], "the second says word {word} or not");
        }
    }

    // A word is written as how far its number stands past the one
    // before: one byte up to 127 on, two up to 16,383, three up to
    // 2,097,151, and four past that.
    #[test]
    fn a_word_met_long_after_the_one_before_it_is_read_back_as_itself() {
        let mut known = Known::default();
        let fills = [1..201, 300..20_300, 30_000..2_230_000];
        let mut marks = vec![0];
        known.keep(&[key(0)]);
        for (mark, fill) in (10_000_000..).zip(fills) {
            known.keep(&keys(fill));
            known.keep(&[key(mark)]);
            marks.push(mark);
        }
        let apart = known.keep(&keys(marks.iter().copied()));
        assert_eq!(apart.bytes(), 1 + 2 + 3 + 4, "each step in its own bytes");
        let asked: Vec<Vec<u32>> = marks.iter().map(|mark| vec![key(*mark)]).collect();
        assert_eq!(
            says(&known, &apart, &asked),
            [true; 4],
            "and each read back"
        );
        let between = [vec![key(150)], vec![key(10_000)], vec![key(1_000_000)]];
        assert_eq!(says(&known, &apart, &between), [false; 3], "none between");
    }

    #[test]
    fn a_word_no_document_said_is_said_by_none() {
        let mut known = Known::default();
        let one = known.keep(&keys(0..10));
        let unsaid = key(77);
        let asked = [vec![unsaid], vec![key(3), unsaid], vec![key(3)], vec![]];
        let said = says(&known, &one, &asked);
        assert_eq!(
            said,
            [false, false, true, true],
            "by part, as its keys said"
        );
    }

    #[test]
    fn a_word_of_several_parts_is_said_only_where_each_part_is() {
        let mut known = Known::default();
        let (one, other) = (known.keep(&keys(0..10)), known.keep(&keys(5..15)));
        let asked = [
            vec![key(2), key(7)],
            vec![key(7), key(12)],
            vec![key(7), key(7)],
        ];
        assert_eq!(says(&known, &one, &asked), [true, false, true]);
        assert_eq!(says(&known, &other, &asked), [false, true, true]);
    }

    // The words a look meets are kept in a tree until its end, and
    // in the one list after: a word is known by the same number in
    // either.
    #[test]
    fn a_word_met_since_the_last_settling_is_found_as_one_settled_is() {
        let mut known = Known::default();
        let one = known.keep(&keys(0..10));
        known.settle();
        let other = known.keep(&keys(5..15));
        let asked = [vec![key(2)], vec![key(7)], vec![key(12)]];
        let before = (says(&known, &one, &asked), says(&known, &other, &asked));
        assert_eq!(before.0, [true, true, false], "of the one settled");
        assert_eq!(before.1, [false, true, true], "of the one met since");
        known.settle();
        let after = (says(&known, &one, &asked), says(&known, &other, &asked));
        assert_eq!(after, before, "and the same once all are settled");
        assert_eq!(known.keep(&keys(0..15)).bytes(), 15, "each by its number");
    }
}
