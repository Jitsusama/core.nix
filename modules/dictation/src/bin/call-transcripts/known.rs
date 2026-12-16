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
//! call is as near them. A voice of a person with none kept, or of two
//! who sound alike, stays a numbered voice, since a wrong name is worse
//! than none.
//!
//! On three AMI series (knowing.rs) a voice was 0.04 to 0.26 from its own
//! person's kept voice and 0.50 or more from anyone else's, and two
//! people's kept voices 0.53 or more apart. Ten pieces drawn from a voice
//! or from a kept one were never more than 0.36 from their own and never
//! less than 0.45 from another's; three were up to 0.45 from their own
//! and as little as 0.44 from another's, which is why fewer than
//! `LEAST_PIECES` name nobody and keep nobody.

use dictation::voices::{self, Heard};

/// How far apart, in cosine distance, a voice and a person's kept voice
/// may be and still be one person's.
pub const NEAR: f32 = 0.35;
/// How much further than the nearest person's kept voice the next
/// nearest person's must be, for the nearest to be clear.
pub const CLEAR: f32 = 0.2;
/// The fewest pieces a voice is heard in to be named, or kept: half a
/// minute of speech.
pub const LEAST_PIECES: usize = 10;
/// The least of a far end's worded speech its largest voice holds for
/// that voice to be kept as the one person's on it.
pub const ONE_VOICE: f64 = 0.5;

/// How a voice sounds over the pieces heard of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sound {
    sum: Vec<f32>,
    pieces: usize,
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
/// person heard on several calls has one from each.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub name: String,
    pub sound: Sound,
}

/// Whose kept voice each of `voices` is, by name, of those `present` on
/// the call. A person is as near a voice as the nearest of their `kept`
/// voices. A voice heard in `LEAST_PIECES` pieces or more, whose nearest
/// person is within `NEAR` with the next nearest further by `CLEAR` or
/// more, is that person where they're on the call, under a name nobody
/// else on it goes by, and no other voice is within `NEAR` of them too.
pub fn who<'a>(voices: &[Sound], kept: &'a [Kept], present: &[&str]) -> Vec<Option<&'a str>> {
    let mut people: Vec<&str> = Vec::new();
    for person in kept {
        if !people.contains(&person.name.as_str()) {
            people.push(&person.name);
        }
    }
    let apart: Vec<Vec<Option<f32>>> = voices
        .iter()
        .map(|voice| {
            people
                .iter()
                .map(|person| {
                    kept.iter()
                        .filter(|one| one.name == *person)
                        .filter_map(|one| voice.apart(&one.sound))
                        .min_by(f32::total_cmp)
                })
                .collect()
        })
        .collect();
    let clear: Vec<Option<usize>> = voices
        .iter()
        .zip(&apart)
        .map(|(voice, apart)| {
            let mut near: Vec<(usize, f32)> = apart
                .iter()
                .enumerate()
                .filter_map(|(person, apart)| Some((person, (*apart)?)))
                .collect();
            near.sort_by(|a, b| a.1.total_cmp(&b.1));
            let &(person, nearest) = near.first()?;
            let next = near.get(1).map_or(f32::INFINITY, |&(_, apart)| apart);
            (voice.pieces >= LEAST_PIECES && nearest <= NEAR && next - nearest >= CLEAR)
                .then_some(person)
        })
        .collect();
    (0..voices.len())
        .map(|voice| {
            let person = clear[voice]?;
            let there = present.iter().filter(|&&one| one == people[person]).count() == 1;
            let another = (0..voices.len()).any(|other| {
                other != voice && apart[other][person].is_some_and(|apart| apart <= NEAR)
            });
            (there && !another).then_some(people[person])
        })
        .collect()
}

/// The sound of a far end that is one person, to keep under their name:
/// that of its largest voice's worded pieces, where that voice holds
/// `ONE_VOICE` of the far end's worded speech and `LEAST_PIECES` pieces.
/// None for a far end where nobody holds that much, as when two share a
/// seat, or one heard too little.
pub fn alone(heard: &[Heard]) -> Option<Sound> {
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
    let groups = voices::groups(heard);
    let largest = groups.iter().max_by_key(|group| said(group))?;
    if as_f64(said(largest)) < ONE_VOICE * as_f64(said(&everything)) {
        return None;
    }
    let sound = Sound::of(
        worded(largest)
            .iter()
            .map(|&piece| heard[piece].embedding.as_slice()),
    );
    (sound.pieces >= LEAST_PIECES).then_some(sound)
}

fn as_f64(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: [f32; 3] = [1.0, 0.0, 0.0];
    const B: [f32; 3] = [0.0, 1.0, 0.0];

    /// An embedding `apart` from A's and as far as can be from B's.
    fn from_a(apart: f32) -> [f32; 3] {
        let along = 1.0 - apart;
        [along, 0.0, (1.0 - along * along).sqrt()]
    }

    fn sound(embedding: &[f32], pieces: usize) -> Sound {
        Sound::of(std::iter::repeat_n(embedding, pieces))
    }

    fn kept(name: &str, embedding: &[f32]) -> Kept {
        Kept {
            name: name.to_owned(),
            sound: sound(embedding, 40),
        }
    }

    fn book() -> [Kept; 2] {
        [kept("A", &A), kept("B", &B)]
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
    }

    #[test]
    fn a_voice_near_one_person_kept_and_far_from_the_rest_takes_their_name() {
        let voices = [sound(&from_a(0.3), 12), sound(&B, 12)];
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
    fn two_voices_near_one_person_are_neither_named() {
        let voices = [sound(&A, 12), sound(&from_a(0.2), 12), sound(&B, 12)];
        assert_eq!(
            who(&voices, &book(), &["A", "B"]),
            [None, None, Some("B")],
            "two voices near A's kept voice weren't both left numbered, or B's lost its name"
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
    fn a_person_kept_from_several_calls_is_as_near_as_their_nearest() {
        let twice = [kept("A", &A), kept("A", &from_a(0.2)), kept("B", &B)];
        assert_eq!(
            who(&[sound(&from_a(0.1), 12)], &twice, &["A", "B"]),
            [Some("A")],
            "a person's second kept voice was taken for another person as near"
        );
    }

    fn heard(embedding: &[f32], worded: bool) -> Heard {
        Heard {
            embedding: embedding.to_vec(),
            samples: 3 * dictation::mel::RATE,
            worded,
        }
    }

    fn far_end(said: &[(&[f32], usize)]) -> Vec<Heard> {
        said.iter()
            .flat_map(|&(embedding, pieces)| (0..pieces).map(move |_| heard(embedding, true)))
            .collect()
    }

    #[test]
    fn a_far_end_of_one_voice_is_kept_from_its_worded_pieces() {
        let mut one = far_end(&[(&A, 12)]);
        one.extend((0..30).map(|_| heard(&B, false)));
        assert_eq!(
            alone(&one),
            Some(sound(&A, 12)),
            "a far end of one voice and hold music wasn't kept as that voice alone"
        );
    }

    #[test]
    fn a_far_end_nobody_holds_half_of_is_not_kept() {
        let three = far_end(&[(&A, 12), (&B, 10), (&[0.0, 0.0, 1.0], 10)]);
        assert_eq!(
            alone(&three),
            None,
            "a far end of three voices, the largest three eighths of it, was kept as one person's"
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
