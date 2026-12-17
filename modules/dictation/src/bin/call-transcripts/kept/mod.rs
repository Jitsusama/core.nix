//! Who a voice is by how that person sounded on earlier calls, for a call
//! where who was in the Meet as each voice spoke (presence.rs) can't say,
//! as when everyone is there throughout.
//!
//! A person's voice is kept as a `Sound`: the embeddings of the pieces
//! heard of it (`dictation::voices`), each scaled to length one, summed,
//! with how many there were. Two sounds are as far apart as their sums
//! point apart, so a voice told apart in a call is held against a kept
//! one in one sum, and no piece of anyone's voice is kept on its own.
//!
//! A voice takes a kept voice's name only where that is clear: the person
//! whose kept voice is nearest is no further than `NEAR`, the next
//! nearest person of all those kept, on the call or not, is further by
//! `CLEAR` or more, the person is on the call, and no other voice of the
//! call is within `NEAR` of them or less than `CLEAR` further from them.
//! A voice of a person with none kept, or of two who sound alike, stays
//! a numbered voice, since a wrong name is worse than none.
//!
//! What is kept under a name is taken on trust: a voice kept under the
//! wrong one names for it, and nothing heard later tells it from a right
//! one. A person kept from several calls sounds as all of them together,
//! each by its share of the pieces, and nothing here asks whether those
//! calls agree. So another's voice kept under a person's name names
//! nobody by itself only while its share is small: wholly unlike theirs
//! it takes the name over once it holds most of the pieces, their own
//! voice then left a numbered one, and as near theirs as two of the AMI
//! series' people were, 0.53, a quarter of the pieces is enough for the
//! other to be named them too. Whatever keeps a second call's voice of a
//! person must hold it against what it kept of them before, as
//! kept/store.rs does; this rule doesn't. No measure here keeps more
//! than one call's voice of anyone, so how well several name is
//! unmeasured.
//!
//! A voice is kept from a far end taken to be one person, and only where
//! it is that far end's one voice (`Largest::alone`): kept from the one
//! who spoke most of two at a seat, it would later give the other's
//! name to them. One person heard alone is still several groups of
//! pieces: of the AMI series' twelve, the largest held from a third to
//! nine tenths of what each said, and the next largest under a tenth
//! for ten of them. So it's the next largest that tells a second
//! person, not all that lies outside the largest. Someone who says nine
//! tenths of a far end named for another is kept as them all the same,
//! which nothing heard can tell.
//!
//! On three AMI series (kept/measured.rs) a voice was 0.04 to 0.26 from its own
//! person's kept voice and 0.50 or more from anyone else's, and two
//! people's kept voices 0.53 or more apart. Ten pieces drawn from a voice
//! or from a kept one were never more than 0.36 from their own and never
//! less than 0.45 from another's; three were up to 0.45 from their own
//! and as little as 0.44 from another's, which is why fewer than
//! `LEAST_PIECES` name nobody and keep nobody. Everyone kept, on a call
//! or not, can stand between a voice and its name, so the more people
//! are kept the fewer voices are named; the series keep nine, and how
//! naming thins past that is unmeasured.
//!
//! This is the rule alone. Where the voices are kept on a machine is
//! kept/store.rs, what a call does with them kept/call.rs, and how well
//! the rule names kept/measured.rs.

use dictation::voices::{self, Heard, LEAST_SHARE};
use serde::{Deserialize, Serialize};

pub mod call;
pub mod measured;
pub mod store;

/// How far apart, in cosine distance, a voice and a person's kept voice
/// may be and still be one person's.
pub const NEAR: f32 = 0.35;
/// How much further than the nearest person's kept voice the next
/// nearest person's must be, for the nearest to be clear.
pub const CLEAR: f32 = 0.2;
/// The fewest pieces a voice is heard in to be named, or kept: half a
/// minute of speech.
pub const LEAST_PIECES: usize = 10;

/// How a voice sounds over the pieces heard of it.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sound {
    sum: Vec<f32>,
    pieces: usize,
}

/// Says how many pieces it holds and never its sum, so no journal line
/// or failed case's message holds what a voice is told by.
impl std::fmt::Debug for Sound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "a sound of {} pieces", self.pieces)
    }
}

impl Sound {
    /// The sound of the pieces with these `embeddings`, each weighing the
    /// same however long its embedding is; one of no length, or not of as
    /// many numbers as the first, is left out.
    pub fn of<'a>(embeddings: impl IntoIterator<Item = &'a [f32]>) -> Self {
        let mut sound = Self::default();
        for embedding in embeddings {
            let length = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
            let fits = sound.sum.is_empty() || sound.sum.len() == embedding.len();
            if !fits || !length.is_normal() {
                continue;
            }
            sound.sum.resize(embedding.len(), 0.0);
            for (sum, x) in sound.sum.iter_mut().zip(embedding) {
                *sum += x / length;
            }
            sound.pieces += 1;
        }
        sound
    }

    /// How many pieces it was heard in.
    pub fn pieces(&self) -> usize {
        self.pieces
    }

    /// Takes in `other`'s pieces, as though heard with its own; one not
    /// of as many numbers, as another model's is, is left out, unless
    /// this holds nothing yet.
    pub fn join(&mut self, other: &Self) {
        if self.sum.is_empty() {
            self.sum.resize(other.sum.len(), 0.0);
        }
        if self.sum.len() != other.sum.len() {
            return;
        }
        for (sum, x) in self.sum.iter_mut().zip(&other.sum) {
            *sum += x;
        }
        self.pieces += other.pieces;
    }

    /// How far apart it and `other` are, in cosine distance; none where
    /// either holds nothing, or they aren't of one model's embeddings.
    pub fn apart(&self, other: &Self) -> Option<f32> {
        if self.sum.len() != other.sum.len() {
            return None;
        }
        let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
        let lengths = (dot(&self.sum, &self.sum) * dot(&other.sum, &other.sum)).sqrt();
        lengths
            .is_normal()
            .then(|| 1.0 - dot(&self.sum, &other.sum) / lengths)
    }
}

/// A person's voice as one call heard it, kept under their name. A
/// person heard on several calls has one from each, and sounds as all of
/// them together.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub name: String,
    pub sound: Sound,
}

/// Whose kept voice each of `voices` is, by name, of those `present` on
/// the call. A person sounds as all their `kept` voices together. A
/// voice heard in `LEAST_PIECES` pieces or more, whose nearest person is
/// within `NEAR` and kept from as many, with the next nearest further by
/// `CLEAR` or more, is that person where they're on the call, under a
/// name nobody else on it goes by, and no other voice of the call is
/// within `NEAR` of them too, or less than `CLEAR` further from them than
/// it is. A voice that can't be held against someone kept, as one of
/// another model's embeddings, is nobody: whoever it can't be held
/// against may be who it is. Another voice of the call that can't be
/// is no rival, though: within a call that is a voice with no worded
/// piece, which has no line to name, and it would otherwise take every
/// name from a call it coughed through.
pub fn who<'a>(voices: &[Sound], kept: &'a [Kept], present: &[&str]) -> Vec<Option<&'a str>> {
    let people = people(kept);
    let apart: Vec<Option<Vec<f32>>> = voices
        .iter()
        .map(|voice| people.iter().map(|(_, sound)| voice.apart(sound)).collect())
        .collect();
    let clear: Vec<Option<usize>> = voices
        .iter()
        .zip(&apart)
        .map(|(voice, apart)| {
            let mut near: Vec<(usize, f32)> = apart.as_ref()?.iter().copied().enumerate().collect();
            near.sort_by(|a, b| a.1.total_cmp(&b.1));
            let &(person, nearest) = near.first()?;
            let next = near.get(1).map_or(f32::INFINITY, |&(_, apart)| apart);
            let heard = voice.pieces.min(people[person].1.pieces) >= LEAST_PIECES;
            (heard && nearest <= NEAR && next - nearest >= CLEAR).then_some(person)
        })
        .collect();
    (0..voices.len())
        .map(|voice| {
            let person = clear[voice]?;
            let name = people[person].0;
            let there = present.iter().filter(|&&one| one == name).count() == 1;
            let own = apart[voice].as_ref()?[person];
            let another = (0..voices.len()).any(|other| {
                let rivals = |theirs: f32| theirs <= NEAR || theirs - own < CLEAR;
                other != voice && apart[other].as_ref().is_some_and(|all| rivals(all[person]))
            });
            (there && !another).then_some(name)
        })
        .collect()
}

/// Those `kept`, by name, each once, in the order they're first kept,
/// and how each sounds over all that's kept of them. A kept voice
/// holding nothing is nobody's.
fn people(kept: &[Kept]) -> Vec<(&str, Sound)> {
    let mut people: Vec<(&str, Sound)> = Vec::new();
    for one in kept.iter().filter(|one| one.sound.pieces > 0) {
        if let Some(at) = people.iter().position(|(name, _)| *name == one.name) {
            people[at].1.join(&one.sound);
        } else {
            people.push((&one.name, one.sound.clone()));
        }
    }
    people
}

/// How far `voice` is from each person `kept`, nearest first: what `who`
/// weighs, for saying why a voice took a name or kept its number.
pub fn nearest(voice: &Sound, kept: &[Kept]) -> Vec<f32> {
    let mut near: Vec<f32> = people(kept)
        .iter()
        .filter_map(|(_, sound)| voice.apart(sound))
        .collect();
    near.sort_by(f32::total_cmp);
    near
}

/// How each voice of a call sounds, by its number: the sound of the
/// worded pieces of those `heard` that were `grouped` into it.
pub fn of_voices(heard: &[Heard], grouped: &[Option<usize>]) -> Vec<Sound> {
    let voices = grouped.iter().flatten().max().map_or(0, |most| most + 1);
    (0..voices)
        .map(|voice| {
            Sound::of(
                heard
                    .iter()
                    .zip(grouped)
                    .filter(|(piece, of)| piece.worded && **of == Some(voice))
                    .map(|(piece, _)| piece.embedding.as_slice()),
            )
        })
        .collect()
}

/// The least of a far end's worded speech its largest voice holds to be
/// kept as the one person's on it.
pub const ONE_VOICE: f64 = 0.5;

/// A far end's largest voice: how it sounds over its worded pieces, how
/// many samples of the far end's worded speech it `holds` and how many
/// the `next` largest does, `of` how many in all.
#[derive(Clone, Debug, PartialEq)]
pub struct Largest {
    pub sound: Sound,
    pub holds: usize,
    pub next: usize,
    pub of: usize,
}

impl Largest {
    /// Its sound, to keep under the name of the one person on the far
    /// end, where it is that far end's one voice: it holds `ONE_VOICE` of
    /// the worded speech, the next largest holds less than `LEAST_SHARE`
    /// of it, short of what `voices::group` takes for a voice, and it
    /// was heard in `LEAST_PIECES` pieces or more. None where the next
    /// holds more, as when two share a seat and the other says a tenth
    /// of it or more, since whoever spoke most there needn't be who the
    /// far end is named for.
    pub fn alone(self) -> Option<Sound> {
        let most = as_f64(self.holds) >= ONE_VOICE * as_f64(self.of);
        let only = as_f64(self.next) < LEAST_SHARE * as_f64(self.of);
        (most && only && self.sound.pieces >= LEAST_PIECES).then_some(self.sound)
    }
}

/// The largest of the voices a far end's pieces group into, by the worded
/// speech each holds; none for a far end with no worded speech.
pub fn largest(heard: &[Heard]) -> Option<Largest> {
    let worded = |pieces: &[usize]| -> Vec<usize> {
        pieces
            .iter()
            .copied()
            .filter(|&piece| heard[piece].worded)
            .collect()
    };
    let said = |pieces: &[usize]| {
        worded(pieces)
            .iter()
            .map(|&piece| heard[piece].samples)
            .sum::<usize>()
    };
    let everything: Vec<usize> = (0..heard.len()).collect();
    let mut groups = voices::groups(heard);
    groups.sort_by_cached_key(|group| std::cmp::Reverse(said(group)));
    let largest = groups.first()?;
    let all = said(&everything);
    if all == 0 {
        return None;
    }
    let sound = Sound::of(
        worded(largest)
            .iter()
            .map(|&piece| heard[piece].embedding.as_slice()),
    );
    Some(Largest {
        sound,
        holds: said(largest),
        next: groups.get(1).map_or(0, |group| said(group)),
        of: all,
    })
}

fn as_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The rule's cases, whose `sound`, `kept`, `from_a` and `far_end` the
/// cases under kept/ and hear.rs's share.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const A: [f32; 3] = [1.0, 0.0, 0.0];
    const B: [f32; 3] = [0.0, 1.0, 0.0];

    /// The sound of a far end to keep under its one person's name, as a
    /// call's end asks for it.
    fn alone(heard: &[Heard]) -> Option<Sound> {
        largest(heard)?.alone()
    }

    /// An embedding `apart` from A's and as far as can be from B's, for
    /// the cases here and under kept/.
    pub(crate) fn from_a(apart: f32) -> [f32; 3] {
        let along = 1.0 - apart;
        [along, 0.0, (1.0 - along * along).sqrt()]
    }

    /// A voice heard in `pieces` that each sound as `embedding` does, for
    /// the cases here and under kept/.
    pub(crate) fn sound(embedding: &[f32], pieces: usize) -> Sound {
        Sound::of(std::iter::repeat_n(embedding, pieces))
    }

    /// Such a voice of forty pieces, kept under `name`.
    pub(crate) fn kept(name: &str, embedding: &[f32]) -> Kept {
        Kept {
            name: name.to_owned(),
            sound: sound(embedding, 40),
        }
    }

    fn book() -> [Kept; 2] {
        [kept("A", &A), kept("B", &B)]
    }

    #[test]
    fn a_sound_printed_says_its_pieces_and_none_of_its_numbers() {
        assert_eq!(
            format!("{:?}", sound(&[0.25, 0.5], 12)),
            "a sound of 12 pieces",
            "a sound printed, as in a failed case's message, holds what a voice is told by"
        );
    }

    #[test]
    fn a_sound_weighs_each_piece_alike_however_long_its_embedding() {
        let quiet = Sound::of([&[1.0, 0.0][..], &[0.0, 1.0][..]]);
        let loud = Sound::of([&[10.0, 0.0][..], &[0.0, 1.0][..]]);
        let apart = quiet.apart(&loud);
        assert!(
            apart.is_some_and(|apart| apart.abs() < 1e-6),
            "the same two pieces, one ten times as long, are {apart:?} apart, not 0"
        );
    }

    #[test]
    fn a_sound_holding_nothing_or_of_another_model_is_no_distance_from_any() {
        let empty = Sound::of([&[0.0, 0.0, 0.0][..]]);
        assert_eq!(
            (empty.pieces(), empty.apart(&sound(&A, 3))),
            (0, None),
            "a piece of no length was counted, or was some distance from a voice"
        );
        assert_eq!(
            sound(&[1.0, 0.0], 3).apart(&sound(&A, 3)),
            None,
            "sounds of two and of three numbers were some distance apart"
        );
        assert_eq!(
            Sound::of([&A[..], &[1.0, 0.0][..]]),
            sound(&A, 1),
            "a piece of two numbers was taken into a sound of three"
        );
    }

    #[test]
    fn a_sound_holding_nothing_takes_in_another_whole_and_then_only_its_like() {
        let mut joined = Sound::default();
        joined.join(&sound(&A, 3));
        joined.join(&sound(&A, 4));
        joined.join(&sound(&[1.0, 0.0], 5));
        assert_eq!(
            joined,
            sound(&A, 7),
            "two sounds joined into none weren't both taken in, or one of other numbers was"
        );
    }

    #[test]
    fn a_voice_near_one_person_kept_and_far_from_the_rest_takes_their_name() {
        let voices = [sound(&from_a(0.3), LEAST_PIECES), sound(&B, LEAST_PIECES)];
        assert_eq!(
            who(&voices, &book(), &["A", "B"]),
            [Some("A"), Some("B")],
            "voices within NEAR of one kept voice each weren't given those names"
        );
    }

    #[test]
    fn a_voice_further_than_near_from_everyone_kept_keeps_its_number() {
        assert_eq!(
            who(&[sound(&from_a(0.4), 12)], &book(), &["A", "B"]),
            [None],
            "a voice 0.4 from the nearest kept voice was given its name"
        );
    }

    #[test]
    fn a_voice_between_two_people_kept_keeps_its_number_though_one_isnt_there() {
        let alike = [kept("A", &A), kept("C", &from_a(0.3))];
        assert_eq!(
            who(&[sound(&from_a(0.1), 12)], &alike, &["A"]),
            [None],
            "a voice as near a kept voice of someone not on the call was named for the one who is"
        );
    }

    #[test]
    fn a_voice_is_named_only_where_the_next_person_kept_is_clear_of_the_nearest() {
        let alike = [kept("A", &A), kept("C", &from_a(0.15))];
        assert_eq!(
            who(&[sound(&A, 12)], &alike, &["A", "C"]),
            [None],
            "a voice only 0.15 nearer A's kept voice than C's, short of CLEAR, was named"
        );
        let apart = [kept("A", &A), kept("C", &from_a(0.25))];
        assert_eq!(
            who(&[sound(&A, 12)], &apart, &["A", "C"]),
            [Some("A")],
            "a voice 0.25 nearer A's kept voice than C's, past CLEAR, wasn't named for A"
        );
    }

    #[test]
    fn a_person_not_on_the_call_names_no_voice() {
        assert_eq!(
            who(&[sound(&A, 12)], &book(), &["B"]),
            [None],
            "a voice was named for someone the call doesn't hold"
        );
    }

    #[test]
    fn a_name_two_on_the_call_go_by_names_no_voice() {
        assert_eq!(
            who(&[sound(&A, 12)], &book(), &["A", "A", "B"]),
            [None],
            "a voice was given a name two people on the call go by"
        );
    }

    #[test]
    fn two_voices_near_one_person_are_neither_named_however_much_nearer_one_is() {
        let voices = [sound(&A, 12), sound(&from_a(0.3), 12), sound(&B, 12)];
        assert_eq!(
            who(&voices, &book(), &["A", "B"]),
            [None, None, Some("B")],
            "of two voices within NEAR of A's kept voice, 0.3 apart, one was named, or B's \
             lost its name"
        );
    }

    #[test]
    fn a_voice_is_named_only_clear_of_the_calls_other_voices() {
        let rivals = [sound(&from_a(0.3), 12), sound(&from_a(0.4), 12)];
        assert_eq!(
            who(&rivals, &book(), &["A", "B"]),
            [None, None],
            "a voice 0.3 from A's kept voice was named with another of the call only 0.1 further"
        );
        let clear = [sound(&from_a(0.1), 12), sound(&from_a(0.4), 12)];
        assert_eq!(
            who(&clear, &book(), &["A", "B"]),
            [Some("A"), None],
            "a voice 0.1 from A's kept voice, the call's other 0.3 further, wasn't named for A"
        );
    }

    #[test]
    fn a_voice_heard_in_too_few_pieces_keeps_its_number() {
        assert_eq!(
            who(&[sound(&A, LEAST_PIECES - 1)], &book(), &["A", "B"]),
            [None],
            "a voice heard in fewer than LEAST_PIECES pieces was named"
        );
    }

    #[test]
    fn a_person_kept_too_little_names_no_voice() {
        let thin = Kept {
            name: "A".to_owned(),
            sound: sound(&A, LEAST_PIECES - 1),
        };
        assert_eq!(
            who(&[sound(&A, 12)], &[thin, kept("B", &B)], &["A", "B"]),
            [None],
            "a voice was named for someone kept from fewer than LEAST_PIECES pieces"
        );
    }

    #[test]
    fn a_person_kept_from_several_calls_sounds_as_all_of_them_together() {
        let odd = Kept {
            name: "A".to_owned(),
            sound: sound(&B, 10),
        };
        for book in [[odd.clone(), kept("A", &A)], [kept("A", &A), odd]] {
            assert_eq!(
                who(&[sound(&A, 12), sound(&B, 12)], &book, &["A"]),
                [Some("A"), None],
                "of someone kept in forty pieces of one voice and ten of another, the forty \
                 didn't name their voice, or the ten named the other by themselves"
            );
        }
    }

    /// What trusting a name costs, pinned so that whoever keeps a second
    /// call's voice of a person reads it: the rule doesn't ask whether a
    /// person's kept voices agree.
    #[test]
    fn anothers_voice_kept_under_a_name_takes_it_once_its_share_is_large() {
        let long = Kept {
            name: "A".to_owned(),
            sound: sound(&B, 100),
        };
        assert_eq!(
            who(
                &[sound(&A, 12), sound(&B, 12)],
                &[kept("A", &A), long],
                &["A"]
            ),
            [None, Some("A")],
            "of someone kept in forty pieces of their voice and a hundred of another, the \
             hundred didn't take the name, or the forty still named their own voice"
        );
        let alike = from_a(0.53);
        let some = Kept {
            name: "A".to_owned(),
            sound: sound(&alike, 14),
        };
        assert_eq!(
            who(&[sound(&alike, 12)], &[kept("A", &A), some], &["A"]),
            [Some("A")],
            "a voice 0.53 from A's, kept under A's name in fourteen pieces beside A's forty, \
             wasn't named A"
        );
        assert_eq!(
            who(&[sound(&alike, 12)], &[kept("A", &A)], &["A"]),
            [None],
            "a voice 0.53 from A's kept voice was named A with nothing of its own kept"
        );
    }

    #[test]
    fn a_voice_that_cant_be_held_against_someone_kept_is_nobody() {
        let other = Kept {
            name: "B".to_owned(),
            sound: sound(&[1.0, 0.0], 40),
        };
        assert_eq!(
            who(&[sound(&A, 12)], &[kept("A", &A), other], &["A", "B"]),
            [None],
            "a voice was named with someone kept it can't be held against, who may sound as near"
        );
        let nothing = Kept {
            name: "B".to_owned(),
            sound: Sound::default(),
        };
        assert_eq!(
            who(&[sound(&A, 12)], &[kept("A", &A), nothing], &["A", "B"]),
            [Some("A")],
            "a kept voice holding nothing stood between a voice and its name"
        );
    }

    fn heard(embedding: &[f32], worded: bool) -> Heard {
        Heard {
            embedding: embedding.to_vec(),
            samples: 3 * dictation::mel::RATE,
            worded,
        }
    }

    /// A far end's worded pieces: so many that sound as each embedding
    /// does, one after another, for the cases here and under kept/.
    pub(crate) fn far_end(said: &[(&[f32], usize)]) -> Vec<Heard> {
        said.iter()
            .flat_map(|&(embedding, pieces)| (0..pieces).map(move |_| heard(embedding, true)))
            .collect()
    }

    #[test]
    fn a_far_end_of_one_voice_is_kept_from_its_worded_pieces() {
        let mut one = far_end(&[(&A, LEAST_PIECES)]);
        one.extend((0..2).map(|_| heard(&A, false)));
        one.extend((0..30).map(|_| heard(&B, false)));
        assert_eq!(
            alone(&one),
            Some(sound(&A, LEAST_PIECES)),
            "a far end of one voice and hold music wasn't kept as that voice's worded pieces alone"
        );
    }

    #[test]
    fn a_far_end_is_kept_only_where_no_second_voice_holds_a_tenth_of_it() {
        assert_eq!(
            alone(&far_end(&[(&A, 14), (&B, 10)])),
            None,
            "a far end two share was kept as the voice of whoever said most of it"
        );
        assert_eq!(
            alone(&far_end(&[(&A, 26), (&B, 3)])),
            None,
            "a far end whose second voice holds 3 pieces of 29 was kept as one person's"
        );
        assert_eq!(
            alone(&far_end(&[(&A, 28), (&B, 3)])),
            Some(sound(&A, 28)),
            "a far end whose second voice holds 3 pieces of 31 wasn't kept"
        );
    }

    /// A far end of `pieces` of one voice and thirteen more pieces, each
    /// a voice of its own that sounds like no other.
    fn in_pieces(pieces: usize) -> (Vec<Heard>, Sound) {
        let voice = |at: usize| {
            let mut voice = vec![0.0_f32; 14];
            voice[at] = 1.0;
            voice
        };
        let mut heard: Vec<Heard> = (0..pieces).map(|_| self::heard(&voice(0), true)).collect();
        heard.extend((1..14).map(|at| self::heard(&voice(at), true)));
        (heard, sound(&voice(0), pieces))
    }

    #[test]
    fn a_far_end_in_pieces_is_kept_only_where_its_largest_voice_holds_half_of_it() {
        let (short, _) = in_pieces(12);
        assert_eq!(
            alone(&short),
            None,
            "a far end whose largest voice holds 12 pieces of 25 was kept as one person's"
        );
        let (half, kept) = in_pieces(14);
        assert_eq!(
            alone(&half),
            Some(kept),
            "a far end whose largest voice holds 14 pieces of 27, no other a tenth, wasn't kept"
        );
    }

    #[test]
    fn a_far_end_heard_too_little_is_not_kept() {
        assert_eq!(
            alone(&far_end(&[(&A, LEAST_PIECES - 1)])),
            None,
            "a far end heard in fewer than LEAST_PIECES pieces was kept"
        );
    }
}
