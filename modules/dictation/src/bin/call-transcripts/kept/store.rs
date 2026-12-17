//! The voices kept on this machine: one file, Joel's alone, holding how
//! each person sounded on a call that was sure of their name, so a later
//! call with several people on it can name their voice (mod.rs).
//!
//! They're kept only where the machine says so, the module's
//! `keepsVoices`, in `call-transcripts/voices/kept.json` in the state
//! folder, beside what owed.rs keeps. The file has a folder of its own so
//! that a fence around a program run for Joel can hide the folder whole:
//! each write ends in a rename into place, which a hide laid on the file
//! alone wouldn't hold past. Where the service says it keeps none, no
//! call keeps a voice, no voice takes a name from one, and a file kept
//! before is removed as the daemon starts, so that one setting forgets
//! every voice; where the removal fails, the journal says so. It's
//! removed only by a service of this program starting with that said: a
//! machine that drops the module, or goes back to a program from before
//! voices were kept, leaves the file for Joel to remove. The folder is
//! never removed, so that what hides it has it to hide. Nothing kept
//! grows old: a voice is let go only by a newer one, by its call's
//! transcribing being stopped, or by all of them.
//!
//! What's kept of a voice is its name, when the call it was heard on
//! started, and its sound (mod.rs): 192 numbers summed over the pieces
//! heard and how many there were, about 2.5 KB. It holds nothing of what
//! was said and none of the call's sound, and is enough to tell that
//! voice from others, which is what it's for. It's read and written only
//! as a call is told apart, never sent anywhere, and at most
//! `MOST_OF_ONE` calls' are kept of one person, the oldest let go.
//!
//! A name is whatever the call gave, and a Meet gives what the other
//! person typed: a guest at someone's desk, or someone in a Meet under
//! another's name, is kept as them, and the first voice kept under a
//! name has nothing to be held against. So one call names nobody: a
//! voice is named only from a person `LEAST_CALLS` calls kept, each
//! within `NEAR` of the rest together when it was. A call's voice unlike
//! what several calls kept of the person isn't kept, and one unlike the
//! only call kept lets both go, since nothing says which was them. What
//! that costs is time: a person is named on a call of several only once
//! two calls with them alone have agreed. Two calls under a name that
//! both aren't theirs, and sound alike, are still kept as them.
//!
//! The two must be two sittings. A Meet with no calendar event is a new
//! call each time it's rejoined, so one conversation that dropped once,
//! or someone who hung up and called back, would be both calls and
//! agree with itself. Calls that start within `SITTING` of one another
//! are therefore one: the later takes the earlier's place.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Kept, NEAR, Sound};
use crate::private::{make_folder, write_whole};

/// The most calls one person's voice is kept from.
pub const MOST_OF_ONE: usize = 8;

/// The most people voices are kept of: those heard longest ago are let
/// go past it, so the file stays under about 10 MB however many calls
/// there are.
pub const MOST_PEOPLE: usize = 500;

/// The fewest calls that kept a person's voice for a voice to be named
/// from them: the second agreed with the first, which one call alone
/// has nothing to do.
pub const LEAST_CALLS: usize = 2;

/// How far apart two calls start, in milliseconds, for the second to be
/// another call and not the first rejoined: half a day, which one
/// conversation doesn't outlast and the next day's is always past.
pub const SITTING: u64 = 12 * 60 * 60 * 1000;

/// The most of the file that's read, in bytes: three times what
/// `MOST_PEOPLE` of `MOST_OF_ONE` calls each come to.
const LARGEST: u64 = 32 * 1024 * 1024;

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
    /// `CALL_TRANSCRIPTS_KEEPS_VOICES`: `voices/kept.json` beside what
    /// owed.rs keeps in the state folder, or none with no state folder to
    /// keep them in.
    pub fn settle(voices: Option<&Path>) -> Option<Self> {
        let file = beside(&crate::owed::file()?);
        let said = std::env::var("CALL_TRANSCRIPTS_KEEPS_VOICES").ok();
        Self::settled(file, said.as_deref(), voices)
    }

    /// Voices are kept in `file` where the service `said` 1 and names a
    /// speaker model; where it said 0, none are and those kept before
    /// are removed. Said neither, as when the program is run by hand
    /// with nothing said, none are kept and nothing is removed: only the
    /// service's own word forgets them.
    fn settled(file: PathBuf, said: Option<&str>, voices: Option<&Path>) -> Option<Self> {
        match (said, voices) {
            (Some("1"), Some(model)) => Some(Self {
                file,
                model: model.to_string_lossy().into_owned(),
            }),
            (Some("0"), _) => {
                match forget(&file) {
                    Ok(true) => eprintln!("call-transcripts: the voices kept are forgotten"),
                    Ok(false) => {}
                    Err(why) => eprintln!(
                        "call-transcripts: the voices kept couldn't be forgotten, and are still \
                         in {}: {why}",
                        file.display()
                    ),
                }
                None
            }
            _ => None,
        }
    }

    /// The voices kept. There are none where none were written yet,
    /// where the file holds another speaker model's, whose sounds say
    /// nothing of this one's, and where it isn't what the daemon writes;
    /// the last two are said. The next call kept writes over another
    /// model's; a file that isn't what the daemon writes is set aside
    /// beside itself, so a slip in an edit made by hand doesn't cost
    /// every voice.
    /// Nothing is given back where the file is there and couldn't be
    /// read, which is said too, so that a call neither names from what
    /// it couldn't read nor writes over it.
    pub fn read(&self) -> Option<KeptVoices> {
        let fresh = || KeptVoices {
            model: self.model.clone(),
            people: Vec::new(),
        };
        let text = match crate::owed::text_of(&self.file, LARGEST) {
            Ok(text) => text,
            // Never written yet, it holds nothing.
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Some(fresh()),
            Err(why) => {
                eprintln!(
                    "call-transcripts: the voices kept couldn't be read, so none is named \
                     from or kept: {why}"
                );
                return None;
            }
        };
        match serde_json::from_str::<KeptVoices>(&text) {
            Ok(kept) if kept.model == self.model => Some(kept),
            Ok(_) => {
                eprintln!("call-transcripts: the voices kept are another speaker model's, let go");
                Some(fresh())
            }
            Err(why) => {
                eprintln!("call-transcripts: {}", misread(&why));
                if let Err(why) = std::fs::rename(&self.file, aside(&self.file)) {
                    eprintln!("call-transcripts: they couldn't be set aside: {why}");
                }
                Some(fresh())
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

/// The journal's line for voices that aren't as the daemon writes them:
/// what kind of fault and where, never serde's own words, which quote
/// what they met, and in this file that may be a person's name.
fn misread(why: &serde_json::Error) -> String {
    format!(
        "the voices kept aren't as the daemon writes them ({:?} at line {}, column {}), and \
         are set aside beside where they were",
        why.classify(),
        why.line(),
        why.column()
    )
}

impl KeptVoices {
    /// Keeps how `name` sounded on the call that started `at`, where
    /// it's within `NEAR` of what other calls kept of them together, or
    /// none did. Unlike what several calls kept, it isn't kept; unlike
    /// the one call kept, neither is. What this call kept of them
    /// before, as when it's rejoined, is no other call's, and nor is
    /// what a call that started within `SITTING` of it kept: it's
    /// replaced where the voice is kept, stays where it's unlike
    /// several, and goes with the rest where both are let go. Their
    /// oldest past
    /// `MOST_OF_ONE` are let go, and the people heard longest ago past
    /// `MOST_PEOPLE`.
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
        let own = move |voice: &Voice| voice.at.abs_diff(at) < SITTING;
        let others = person.voices.iter().filter(|voice| !own(voice));
        let calls = others.clone().count();
        let mut rest = Sound::default();
        for voice in others {
            rest.join(&voice.sound);
        }
        let like = calls == 0 || sound.apart(&rest).is_some_and(|apart| apart <= NEAR);
        let keeping = match (like, calls) {
            (true, _) => Keeping::Kept,
            (false, 1) => Keeping::LetGo,
            (false, _) => Keeping::Unlike,
        };
        match keeping {
            Keeping::Kept => {
                person.voices.retain(|voice| !own(voice));
                person.voices.push(Voice { at, sound });
            }
            Keeping::LetGo => person.voices.clear(),
            Keeping::Unlike => {}
        }
        // Calls needn't be kept in the order they started, a long one
        // ending after a short one begun later.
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

    /// Lets go what the call that started `at`, or one within `SITTING`
    /// of it, kept of `name`, as when its transcribing is stopped after
    /// an earlier leg of it kept their voice: whether there was any.
    pub fn let_go(&mut self, name: &str, at: u64) -> bool {
        let Some(person) = self.people.iter_mut().find(|person| person.name == name) else {
            return false;
        };
        let before = person.voices.len();
        person
            .voices
            .retain(|voice| voice.at.abs_diff(at) >= SITTING);
        let gone = person.voices.len() < before;
        self.people.retain(|person| !person.voices.is_empty());
        gone
    }

    /// How many people have a voice kept.
    pub fn people(&self) -> usize {
        self.people.len()
    }

    /// The voices a call's are named from, each under its person's
    /// name: those of everyone `LEAST_CALLS` calls or more kept.
    pub fn naming(&self) -> Vec<Kept> {
        let agreed = |person: &&Person| person.voices.len() >= LEAST_CALLS;
        self.people
            .iter()
            .filter(agreed)
            .flat_map(|person| {
                person.voices.iter().map(|voice| Kept {
                    name: person.name.clone(),
                    sound: voice.sound.clone(),
                })
            })
            .collect()
    }
}

/// Where voices are kept beside `owed`, the file owed.rs keeps: in a
/// folder of their own, which the module makes and a hide names.
fn beside(owed: &Path) -> PathBuf {
    owed.with_file_name("voices/kept.json")
}

/// Where voices that weren't as the daemon writes them are set aside:
/// beside `file`, in the folder a hide names, under a name no write
/// uses.
fn aside(file: &Path) -> PathBuf {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    file.with_file_name(format!("{name}.misread"))
}

/// Removes the voices kept in `file`, a part of it a write left and
/// what a misread set aside: whether there was any, or why one of them
/// is still there.
fn forget(file: &Path) -> std::io::Result<bool> {
    let gone = |file: &Path| match std::fs::remove_file(file) {
        Ok(()) => Ok(true),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(why) => Err(why),
    };
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    // Each is tried before any one's failure is said.
    let part = gone(&file.with_file_name(format!(".{name}.part")));
    let misread = gone(&aside(file));
    let whole = gone(file)?;
    Ok(part? || misread? || whole)
}

/// The store's cases, whose `keeps` call.rs's cases share.
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::kept::tests::{from_a, sound};

    const A: [f32; 3] = [1.0, 0.0, 0.0];
    const B: [f32; 3] = [0.0, 1.0, 0.0];
    /// A day, which calls here start apart by so each is its own sitting.
    const DAY: u64 = 24 * 60 * 60 * 1000;

    /// Voices kept in `folder`, of one speaker model.
    pub(crate) fn keeps(folder: &Path) -> Keeps {
        Keeps {
            file: folder.join("state/voices/kept.json"),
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
        let mut kept = keeps.read().unwrap();
        kept.keep("Ada", 10, sound(&A, 12));
        keeps.write(&kept).unwrap();
        assert_eq!(
            keeps.read(),
            Some(kept),
            "a voice kept wasn't read back as written"
        );
        let mode = std::fs::metadata(&keeps.file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the voices kept were readable by others");
        assert_eq!(
            std::fs::read_to_string(&keeps.file).unwrap(),
            concat!(
                r#"{"model":"/models/titanet","people":[{"name":"Ada","voices":"#,
                r#"[{"at":10,"sound":{"sum":[12.0,0.0,0.0],"pieces":12}}]}]}"#
            ),
            "the file isn't written as it was, which a program from before this one reads"
        );
    }

    #[test]
    fn voices_of_another_speaker_model_are_let_go() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let mut kept = keeps.read().unwrap();
        kept.keep("Ada", 10, sound(&A, 12));
        keeps.write(&kept).unwrap();
        let newer = Keeps {
            model: "/models/titanet-2".to_owned(),
            ..keeps
        };
        assert_eq!(
            newer.read().map(|kept| kept.people()),
            Some(0),
            "a voice of another speaker model was held against this one's"
        );
    }

    #[test]
    fn voices_that_cant_be_read_are_neither_named_from_nor_written_over() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        // A folder where the file goes can be opened and not read.
        std::fs::create_dir_all(&keeps.file).unwrap();
        assert_eq!(
            keeps.read(),
            None,
            "voices that couldn't be read were taken as none kept, to be written over"
        );
    }

    #[test]
    fn voices_not_as_the_daemon_writes_them_are_let_go_with_no_word_of_theirs_said() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        keeps.write(&KeptVoices::default()).unwrap();
        let odd = r#"{"model":"Ada Lovelace","people":7}"#;
        std::fs::write(&keeps.file, odd).unwrap();
        assert_eq!(
            keeps.read().map(|kept| kept.people()),
            Some(0),
            "a file of another shape wasn't taken as holding no voices"
        );
        let set_aside = std::fs::read_to_string(aside(&keeps.file)).unwrap();
        assert_eq!(
            (keeps.file.exists(), set_aside.as_str()),
            (false, odd),
            "a file of another shape wasn't set aside whole for Joel to mend"
        );
        // serde says of this one: invalid type: string "Ada Lovelace".
        let why = serde_json::from_str::<KeptVoices>(r#"{"model":"m","people":"Ada Lovelace"}"#);
        let said = misread(&why.unwrap_err());
        assert!(
            said.contains("(Data at line 1, column ") && !said.contains("Ada"),
            "the journal's line for a misread file isn't its kind and place alone: {said}"
        );
    }

    #[test]
    fn a_call_rejoined_keeps_one_voice_and_the_oldest_calls_are_let_go() {
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10 * DAY, sound(&A, 12));
        kept.keep("Ada", 10 * DAY, sound(&B, 12));
        assert_eq!(
            kept.people[0].voices,
            [Voice {
                at: 10 * DAY,
                sound: sound(&B, 12)
            }],
            "a call rejoined kept its voice twice, or kept the first"
        );
        // The call that started first is kept last, and is still the
        // first let go.
        for day in (11..20).chain([9]) {
            kept.keep("Ada", day * DAY, sound(&B, 12));
        }
        let days: Vec<u64> = kept.people[0]
            .voices
            .iter()
            .map(|voice| voice.at / DAY)
            .collect();
        assert_eq!(
            days,
            [12, 13, 14, 15, 16, 17, 18, 19],
            "more than MOST_OF_ONE calls were kept of one person, or not the newest"
        );
    }

    #[test]
    fn a_call_begun_again_within_a_sitting_is_the_same_call() {
        // A Meet with no calendar event starts anew at each rejoin, so
        // a drop a minute in would be a second call that agrees.
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10 * DAY, sound(&A, 12));
        let again = 10 * DAY + SITTING - 1;
        assert_eq!(
            (kept.keep("Ada", again, sound(&A, 20)), kept.naming()),
            (Keeping::Kept, Vec::new()),
            "one sitting begun twice was the two calls that agree, and named Ada"
        );
        assert_eq!(
            kept.people[0].voices,
            [Voice {
                at: again,
                sound: sound(&A, 20)
            }],
            "a sitting begun again didn't take the place of what it kept before"
        );
        kept.keep("Ada", again + SITTING, sound(&A, 12));
        assert_eq!(
            sounds(&kept.naming(), "Ada").len(),
            2,
            "a call a sitting after the last wasn't another call"
        );
        // Unlike the one other call, a sitting begun again lets all go.
        assert_eq!(
            kept.keep("Ada", again + SITTING + 1, sound(&B, 12)),
            Keeping::LetGo,
            "a sitting begun again was held against what it kept itself"
        );
    }

    #[test]
    fn a_calls_voice_is_let_go_alone_and_its_person_with_their_last() {
        let mut kept = KeptVoices::default();
        for day in [10, 11] {
            kept.keep("Ada", day * DAY, sound(&A, 12));
            kept.keep("Bo", day * DAY, sound(&B, 12));
        }
        assert_eq!(
            [
                kept.let_go("Ada", 11 * DAY + 60_000),
                kept.let_go("Ada", 11 * DAY),
                kept.let_go("Cy", 11 * DAY),
            ],
            [true, false, false],
            "a call's voice wasn't let go by a later leg of it, or one not kept was"
        );
        let naming = kept.naming();
        assert_eq!(
            (
                kept.people(),
                sounds(&naming, "Ada").len(),
                sounds(&naming, "Bo").len()
            ),
            (2, 0, 2),
            "letting one call's voice go took another call's, or another person's"
        );
        assert!(
            kept.let_go("Ada", 10 * DAY) && kept.people() == 1,
            "someone with no voice left was still kept"
        );
    }

    #[test]
    fn a_call_rejoined_that_sounds_unlike_leaves_what_it_kept_before() {
        let mut kept = KeptVoices::default();
        for day in [10, 11, 12] {
            kept.keep("Ada", day * DAY, sound(&A, 12));
        }
        assert_eq!(
            kept.keep("Ada", 12 * DAY, sound(&B, 12)),
            Keeping::Unlike,
            "a call rejoined sounding unlike the others kept wasn't said unlike them"
        );
        assert_eq!(
            sounds(&kept.naming(), "Ada"),
            [&sound(&A, 12); 3],
            "a call rejoined sounding unlike lost the voice it kept before"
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
    fn one_call_names_nobody_and_a_second_that_agrees_does() {
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10 * DAY, sound(&A, 12));
        assert_eq!(
            (kept.people(), kept.naming()),
            (1, Vec::new()),
            "a voice was named from the one call kept of Ada, which nothing agreed with"
        );
        // 0.3 from the first is within NEAR of it, and 0.4 isn't.
        assert_eq!(
            kept.keep("Ada", 11 * DAY, sound(&from_a(0.3), 12)),
            Keeping::Kept,
            "a second call's voice 0.3 from the first wasn't kept"
        );
        assert_eq!(
            sounds(&kept.naming(), "Ada").len(),
            2,
            "two calls that agreed didn't give Ada's voices to name from"
        );
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10 * DAY, sound(&A, 12));
        assert_eq!(
            kept.keep("Ada", 11 * DAY, sound(&from_a(0.4), 12)),
            Keeping::LetGo,
            "a second call's voice 0.4 from the first was kept as like it"
        );
    }

    #[test]
    fn a_voice_unlike_the_one_call_kept_of_a_person_lets_both_go() {
        let mut kept = KeptVoices::default();
        kept.keep("Ada", 10 * DAY, sound(&A, 12));
        kept.keep("Bo", 10 * DAY, sound(&B, 12));
        kept.keep("Bo", 11 * DAY, sound(&B, 12));
        assert_eq!(
            kept.keep("Ada", 11 * DAY, sound(&B, 12)),
            Keeping::LetGo,
            "a voice unlike the one call kept of Ada wasn't said to let both go"
        );
        let naming = kept.naming();
        assert_eq!(
            (
                kept.people(),
                sounds(&naming, "Ada").len(),
                sounds(&naming, "Bo").len()
            ),
            (1, 0, 2),
            "Ada stayed once both her calls were let go, or what's kept of Bo was lost"
        );
    }

    #[test]
    fn a_voice_unlike_what_several_calls_kept_of_a_person_is_not_kept() {
        let mut kept = KeptVoices::default();
        assert_eq!(
            [
                kept.keep("Ada", 10 * DAY, sound(&A, 12)),
                kept.keep("Ada", 11 * DAY, sound(&A, 20)),
                kept.keep("Ada", 12 * DAY, sound(&B, 12)),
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
    fn the_voices_kept_lie_in_a_folder_of_their_own_beside_what_is_owed() {
        assert_eq!(
            beside(Path::new("/state/call-transcripts/summaries.json")),
            Path::new("/state/call-transcripts/voices/kept.json"),
            "the voices kept aren't in the folder the module makes for them"
        );
    }

    #[test]
    fn only_the_services_own_word_forgets_the_voices_kept() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        let model = Path::new("/models/titanet");
        let part = keeps.file.with_file_name(".kept.json.part");
        let misread = aside(&keeps.file);
        keeps.write(&KeptVoices::default()).unwrap();
        std::fs::write(&part, "{").unwrap();
        std::fs::write(&misread, "{").unwrap();
        assert_eq!(
            Keeps::settled(keeps.file.clone(), Some("1"), Some(model)),
            Some(keeps.clone()),
            "voices weren't kept where the machine says they are"
        );
        assert_eq!(
            Keeps::settled(keeps.file.clone(), None, Some(model)),
            None,
            "voices were kept with nothing said of keeping them"
        );
        assert!(
            keeps.file.exists() && part.exists(),
            "the voices kept were removed while kept, or with nothing said of forgetting them"
        );
        assert_eq!(
            Keeps::settled(keeps.file.clone(), Some("0"), Some(model)),
            None,
            "voices were kept where the machine says none are"
        );
        assert!(
            !keeps.file.exists() && !part.exists() && !misread.exists(),
            "the voices kept, a part of them or those set aside stayed once none are kept"
        );
    }

    #[test]
    fn voices_that_cant_be_removed_arent_said_forgotten() {
        let folder = tempfile::tempdir().unwrap();
        let keeps = keeps(folder.path());
        // A folder with something in it, where the file goes, isn't
        // removed as a file is.
        std::fs::create_dir_all(keeps.file.join("held")).unwrap();
        assert!(
            forget(&keeps.file).is_err(),
            "voices that couldn't be removed were said forgotten, or never there"
        );
    }
}
