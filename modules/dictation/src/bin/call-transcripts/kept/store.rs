//! The voices kept on this machine: one file, Joel's alone, holding how
//! each person sounded on a call that was sure of their name, so a later
//! call with several people on it can name their voice (kept.rs).
//!
//! They're kept only where the machine says so, the module's
//! `keepsVoices`, in `call-transcripts/voices.json` in the state folder,
//! beside what owed.rs keeps. Where it doesn't, no call keeps a voice,
//! no voice takes a name from one, and a file kept before is removed as
//! the daemon starts, so that one setting forgets every voice.
//!
//! What's kept of a voice is its name, when the call it was heard on
//! started, and its sound (kept.rs): 192 numbers summed over the pieces
//! heard and how many there were, about 2 KB. It holds nothing of what
//! was said and none of the call's sound, and is enough to tell that
//! voice from others, which is what it's for. It's read and written only
//! as a call is told apart, never sent anywhere, and at most
//! `MOST_OF_ONE` calls' are kept of one person, the oldest let go.
//!
//! A name is whatever the call gave: a guest at someone's desk, or
//! someone in a Meet under another's name, is kept as them, and the
//! first voice kept under a name has nothing to be held against. A
//! later one is: a call's voice unlike what several calls kept of the
//! person isn't kept, and one unlike the only call kept lets both go,
//! since nothing says which was them. So everything kept under a name
//! was, when kept, within `NEAR` of the rest together.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Kept, NEAR, Sound};
use crate::private::{make_folder, write_whole};

/// The most calls one person's voice is kept from.
pub const MOST_OF_ONE: usize = 8;

/// The most people voices are kept of: those heard longest ago are let
/// go past it, so the file stays under about 8 MB however many calls
/// there are.
pub const MOST_PEOPLE: usize = 500;

/// Where the voices are kept, and the speaker model their sounds are of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keeps {
    pub file: PathBuf,
    pub model: String,
}

/// One person's voice as one call heard it, the call said by when it
/// started, in milliseconds since the epoch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Voice {
    at: u64,
    sound: Sound,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Person {
    name: String,
    voices: Vec<Voice>,
}

/// The voices kept, of the speaker model `model`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KeptVoices {
    model: String,
    people: Vec<Person>,
}

/// What came of keeping a call's voice under a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    /// Kept, beside what was kept of them before.
    Kept,
    /// Not kept: it's unlike what several calls kept of them.
    Unlike,
    /// Not kept, and the one call kept of them let go: the two are
    /// unlike, and nothing says which was them.
    LetGo,
}

impl Keeps {
    /// Where voices are kept, where the service says they are, by
    /// `CALL_TRANSCRIPTS_KEEPS_VOICES` being 1: `voices.json` beside what
    /// owed.rs keeps in the state folder. None where it doesn't say so,
    /// or names no speaker model, and then a file kept before is
    /// removed; and none with no state folder to keep them in.
    pub fn settle(voices: Option<&Path>) -> Option<Self> {
        let file = crate::owed::file()?.with_file_name("voices.json");
        let keeps = std::env::var_os("CALL_TRANSCRIPTS_KEEPS_VOICES").is_some_and(|on| on == "1");
        Self::settled(file, keeps, voices)
    }

    fn settled(file: PathBuf, keeps: bool, voices: Option<&Path>) -> Option<Self> {
        match voices {
            Some(model) if keeps => Some(Self {
                file,
                model: model.to_string_lossy().into_owned(),
            }),
            _ => {
                if forget(&file) {
                    eprintln!("call-transcripts: the voices kept are forgotten, none being kept");
                }
                None
            }
        }
    }

    /// The voices kept; none where the file isn't there, can't be read,
    /// or holds another speaker model's, whose sounds say nothing of
    /// this one's.
    pub fn read(&self) -> KeptVoices {
        let fresh = || KeptVoices {
            model: self.model.clone(),
            people: Vec::new(),
        };
        let Ok(text) = std::fs::read_to_string(&self.file) else {
            return fresh();
        };
        match serde_json::from_str::<KeptVoices>(&text) {
            Ok(kept) if kept.model == self.model => kept,
            Ok(_) => {
                eprintln!("call-transcripts: the voices kept are another speaker model's, let go");
                fresh()
            }
            Err(why) => {
                eprintln!("call-transcripts: the voices kept can't be read: {why}");
                fresh()
            }
        }
    }

    /// Writes `kept` whole, readable by Joel alone, in a folder made his
    /// alone where it isn't there.
    pub fn write(&self, kept: &KeptVoices) -> std::io::Result<()> {
        let text = serde_json::to_string(kept).map_err(std::io::Error::other)?;
        self.file.parent().map_or(Ok(()), make_folder)?;
        write_whole(&self.file, &text)
    }
}

impl KeptVoices {
    /// Keeps how `name` sounded on the call that started `at`, in place
    /// of what was kept of them from that call before, as when it's
    /// rejoined, where it's within `NEAR` of the rest kept of them
    /// together, or nothing else is. Unlike what several calls kept, it
    /// isn't kept; unlike the one call kept, neither is. Their oldest
    /// past `MOST_OF_ONE` are let go, and the people heard longest ago
    /// past `MOST_PEOPLE`.
    pub fn keep(&mut self, name: &str, at: u64, sound: Sound) -> Keeping {
        let known = self.people.iter().position(|person| person.name == name);
        let index = known.unwrap_or_else(|| {
            self.people.push(Person {
                name: name.to_owned(),
                voices: Vec::new(),
            });
            self.people.len() - 1
        });
        let person = &mut self.people[index];
        person.voices.retain(|voice| voice.at != at);
        let mut rest = Sound::default();
        for voice in &person.voices {
            rest.join(&voice.sound);
        }
        let like =
            person.voices.is_empty() || sound.apart(&rest).is_some_and(|apart| apart <= NEAR);
        let keeping = match (like, person.voices.len()) {
            (true, _) => Keeping::Kept,
            (false, 1) => Keeping::LetGo,
            (false, _) => Keeping::Unlike,
        };
        match keeping {
            Keeping::Kept => person.voices.push(Voice { at, sound }),
            Keeping::LetGo => person.voices.clear(),
            Keeping::Unlike => {}
        }
        person.voices.sort_by_key(|voice| voice.at);
        let over = person.voices.len().saturating_sub(MOST_OF_ONE);
        person.voices.drain(..over);
        self.people.retain(|person| !person.voices.is_empty());
        let last = |person: &Person| person.voices.iter().map(|voice| voice.at).max();
        self.people
            .sort_by_key(|person| std::cmp::Reverse(last(person)));
        self.people.truncate(MOST_PEOPLE);
        keeping
    }

    /// How many people have a voice kept.
    pub fn people(&self) -> usize {
        self.people.len()
    }

    /// The voices a call's are named from: every one kept, under its
    /// person's name.
    pub fn naming(&self) -> Vec<Kept> {
        self.people
            .iter()
            .flat_map(|person| {
                person.voices.iter().map(|voice| Kept {
                    name: person.name.clone(),
                    sound: voice.sound.clone(),
                })
            })
            .collect()
    }
}

/// Removes the voices kept in `file`, and a part of it a write left;
/// whether there were any.
fn forget(file: &Path) -> bool {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let _ = std::fs::remove_file(file.with_file_name(format!(".{name}.part")));
    std::fs::remove_file(file).is_ok()
}

/// The store's cases, whose `keeps` call.rs's cases share.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::kept::tests::sound;

    const A: [f32; 3] = [1.0, 0.0, 0.0];
    const B: [f32; 3] = [0.0, 1.0, 0.0];

    /// Voices kept in `folder`, of one speaker model.
    pub(crate) fn keeps(folder: &Path) -> Keeps {
        Keeps {
            file: folder.join("state/voices.json"),
            model: "/models/titanet".to_owned(),
        }
    }

    fn sounds<'a>(kept: &'a [Kept], name: &str) -> Vec<&'a Sound> {
        let theirs = kept.iter().filter(|one| one.name == name);
        theirs.map(|one| &one.sound).collect()
    }

    #[test]
    fn a_voice_kept_is_read_back_as_it_was_and_by_joel_alone() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let mut kept = keeps.read();
        kept.keep("Ada", 10, sound(&A, 12));
        keeps.write(&kept).unwrap();
        assert_eq!(
            keeps.read(),
            kept,
            "a voice kept wasn't read back as written"
        );
        let mode = std::fs::metadata(&keeps.file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the voices kept were readable by others");
    }

    #[test]
    fn voices_of_another_speaker_model_are_let_go() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let mut kept = keeps.read();
        kept.keep("Ada", 10, sound(&A, 12));
        keeps.write(&kept).unwrap();
        let newer = Keeps {
            model: "/models/titanet-2".to_owned(),
            ..keeps
        };
        assert_eq!(
            newer.read().people(),
            0,
            "a voice of another speaker model was held against this one's"
        );
    }

    #[test]
    fn a_call_rejoined_keeps_one_voice_and_the_oldest_calls_are_let_go() {
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10, sound(&A, 12));
        kept.keep("Ada", 10, sound(&B, 12));
        assert_eq!(
            kept.people[0].voices,
            [Voice {
                at: 10,
                sound: sound(&B, 12)
            }],
            "a call rejoined kept its voice twice, or kept the first"
        );
        for at in 11..20 {
            kept.keep("Ada", at, sound(&B, 12));
        }
        let ats: Vec<u64> = kept.people[0].voices.iter().map(|voice| voice.at).collect();
        assert_eq!(
            ats,
            [12, 13, 14, 15, 16, 17, 18, 19],
            "more than MOST_OF_ONE calls were kept of one person, or not the newest"
        );
    }

    #[test]
    fn the_people_heard_longest_ago_are_let_go_past_the_most() {
        let mut kept = KeptVoices::default();
        for at in 0..=u64::try_from(MOST_PEOPLE).unwrap() {
            kept.keep(&format!("Person {at}"), at, sound(&A, 12));
        }
        assert_eq!(
            (
                kept.people(),
                kept.people.last().map(|one| one.name.as_str())
            ),
            (MOST_PEOPLE, Some("Person 1")),
            "more than MOST_PEOPLE were kept, or not those heard last"
        );
    }

    #[test]
    fn a_voice_unlike_the_one_call_kept_of_a_person_lets_both_go() {
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10, sound(&A, 12));
        kept.keep("Bo", 10, sound(&B, 12));
        assert_eq!(
            kept.keep("Ada", 11, sound(&B, 12)),
            Keeping::LetGo,
            "a voice unlike the one call kept of Ada wasn't said to let both go"
        );
        let naming = kept.naming();
        assert_eq!(
            (sounds(&naming, "Ada").len(), sounds(&naming, "Bo").len()),
            (0, 1),
            "two calls' voices of one person that sound unlike were named from, or Bo's was lost"
        );
    }

    #[test]
    fn a_voice_unlike_what_several_calls_kept_of_a_person_is_not_kept() {
        let mut kept = KeptVoices::default();
        assert_eq!(
            [
                kept.keep("Ada", 10, sound(&A, 12)),
                kept.keep("Ada", 11, sound(&A, 20)),
                kept.keep("Ada", 12, sound(&B, 12)),
            ],
            [Keeping::Kept, Keeping::Kept, Keeping::Unlike],
            "a second call's like voice wasn't kept, or a third's unlike one was"
        );
        assert_eq!(
            sounds(&kept.naming(), "Ada"),
            [&sound(&A, 12), &sound(&A, 20)],
            "what two calls kept of Ada didn't stay as it was once a third sounded unlike"
        );
    }

    #[test]
    fn where_none_are_kept_a_file_kept_before_is_removed() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let model = Path::new("/models/titanet");
        keeps.write(&KeptVoices::default()).unwrap();
        assert_eq!(
            Keeps::settled(keeps.file.clone(), true, Some(model)),
            Some(keeps.clone()),
            "voices weren't kept where the machine says they are"
        );
        assert!(
            keeps.file.exists(),
            "the voices kept were removed while kept"
        );
        assert_eq!(
            Keeps::settled(keeps.file.clone(), false, Some(model)),
            None,
            "voices were kept where the machine doesn't say so"
        );
        assert!(
            !keeps.file.exists(),
            "the voices kept before stayed once none are kept"
        );
    }
}
