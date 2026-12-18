//! A machine that holds sessions evaluates no changed-checks run where
//! it was asked, though it builds for itself: the run is turned away
//! aloud, with the machine's own words of where such a run goes. One
//! that sends its runs away says the same words to a run no builder
//! took, and either refuses changed-checks `--here`.
//!
//! A machine that builds for itself was taken to be one nobody works at
//! (`itself.rs`). One in the cloud holds sessions all the same, each at
//! work for a person: on 18 December a machine holding 74 of them read
//! 0.84 of its processors busy and a load of 99.5 while two sessions'
//! runs evaluated on it at once, at 15.8 and 19.9 processors, each
//! saying only that the machine builds for itself. Its four turns
//! (`turns.rs`) bound how many evaluate at once and not what one costs
//! the sessions beside it.
//!
//! The machine says so itself, with a file, as one that builds for
//! itself does. Whether it holds sessions changes while it is up, as a
//! placer fills it or keeps it for runs alone, so the file may name
//! marks, each a path whose being there says the machine holds none
//! now: only the machine knows who lays them. It's read from an absolute
//! folder alone, so no tree can hold one that says so for the machine.
//!
//! A build is not turned away so: what must touch the machine's own
//! hardware, and what no builder can take, has nowhere else to go, and
//! `--here` asks for it. It still ran beside the sessions at any load:
//! on 18 December two VM tests asked with `--here` were built on a
//! machine seating 61. So a build that would run on such a machine
//! runs only while its load over the last minute is under half the
//! processors it has online, and otherwise builds nothing and is told
//! the machine's words of where it goes.
//! The load is read as the build would start: one that has begun is
//! never ended for it.

use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::away::Named;

/// The file under XDG's config folder whose being there says this
/// machine holds sessions, as the home module writes it.
pub const NAMED: &str = "nix-offload/holds-sessions";

/// Where a run turned away is told to go by a machine that names
/// nowhere.
const ELSEWHERE: &str = "push its commit and run it on a machine that holds none";

/// What a machine that holds sessions says of the runs it turns away.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// What a run turned away is told to do instead, in the machine's
    /// words.
    pub says: Option<String>,
    /// Its file, where that isn't read as the home module writes it:
    /// one that can't be read names no mark and no words, and a mark it
    /// names by no whole path frees nothing. Said to a run turned away,
    /// whole, since nothing else says why a mark laid frees nothing or
    /// which file to open.
    pub misread: Option<PathBuf>,
}

/// What this machine says of holding sessions, as XDG's config folder,
/// `config`, holds it, or nothing where it doesn't say so or a mark its
/// file names is there, which says it holds none now. A folder that
/// isn't absolute says nothing, as for a machine that builds for itself.
/// A file that is there and can't be read as what the home module
/// writes still says so, naming no mark and no words, and a mark that
/// is no whole path frees nothing: a machine that said it holds
/// sessions mustn't evaluate beside them for a file gone wrong. Either
/// is said to the run turned away, with the file whole.
pub fn holds_sessions(config: &Path) -> Option<Held> {
    if !config.is_absolute() {
        return None;
    }
    let file = config.join(NAMED);
    // Only a file that isn't there says nothing: a link that leads
    // nowhere, as the home module's is once its store path is gone, and
    // a file that can't be asked after, are files gone wrong.
    if matches!(file.symlink_metadata(), Err(error) if error.kind() == ErrorKind::NotFound) {
        return None;
    }
    let named = Named::of(&file);
    let marks = named.each("unless");
    let holds_none = marks
        .iter()
        .any(|mark| whole(mark) && Path::new(mark).exists());
    let misread = !named.written() || marks.iter().any(|mark| !whole(mark));
    (!holds_none).then(|| Held {
        says: named.words("says"),
        misread: misread.then_some(file),
    })
}

/// Whether `mark` is a whole path, the only kind that frees a machine:
/// a name alone would be looked for wherever the run stands.
fn whole(mark: &str) -> bool {
    Path::new(mark).is_absolute()
}

impl Held {
    /// What a changed-checks run turned away is told: the machine, why,
    /// and last where the run goes, in the machine's own words where it
    /// has some.
    pub fn turns_away(&self) -> String {
        format!(
            "this machine holds sessions, so no changed-checks run is evaluated on it{}: {}",
            self.unread(),
            self.way()
        )
    }

    /// What is said of its file where that isn't read as the home
    /// module writes it, to go on from what the machine does; nothing
    /// where it is.
    fn unread(&self) -> String {
        self.misread.as_ref().map_or_else(String::new, |file| {
            format!(
                ", and its file {} isn't read as the home module writes it, so a mark laid may \
                 free nothing",
                file.display()
            )
        })
    }

    /// Where what the machine doesn't take goes, in its own words
    /// where it has some.
    fn way(&self) -> &str {
        self.says.as_deref().unwrap_or(ELSEWHERE)
    }

    /// What a build that would run on this machine is let do at
    /// `load`, the machine's now or why that couldn't be read: the
    /// words it builds under, while the load is under half the
    /// processors, and otherwise what it is told as it builds nothing:
    /// the machine, its load, and last where the build goes. A load
    /// that can't be read lets nothing build, since a machine that
    /// said it holds sessions mustn't build beside them at a load
    /// nobody knows.
    pub fn builds_beside(&self, load: &Result<Load, String>) -> Result<String, String> {
        let stands = match load {
            Ok(load) if load.has_room() => {
                return Ok(format!(
                    "this machine holds sessions and its load, {:.2}, is under half its {} \
                     processors, so this builds here",
                    load.one, load.processors
                ));
            }
            Ok(load) => format!(
                "its load, {:.2}, is at or over half its {} processors",
                load.one, load.processors
            ),
            Err(why) => format!("its load can't be read ({why})"),
        };
        Err(format!(
            "this machine holds sessions and {stands}, so --here builds nothing on it now{}: {}",
            self.unread(),
            self.way()
        ))
    }
}

/// What a build that would run on this machine is let do beside the
/// sessions it holds ([`Held::builds_beside`]), at its load now; nothing
/// where it holds none now, says nothing of holding any, or has no
/// config folder to say it in.
pub fn beside() -> Option<Result<String, String>> {
    let held = holds_sessions(&crate::gate::config()?)?;
    Some(held.builds_beside(&Load::now()))
}

/// How busy a machine is: its load over the last minute, and the
/// processors it has online.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Load {
    one: f64,
    processors: u32,
}

impl Load {
    /// This machine's load now, or why it couldn't be read: from the
    /// kernel's two files, or from the file each variable names in its
    /// place, as a test's does.
    fn now() -> Result<Self, String> {
        let file = |named: &str, kept: &str| {
            env::var_os(named).map_or_else(|| PathBuf::from(kept), PathBuf::from)
        };
        Self::read_from(
            &file("NIX_OFFLOAD_LOADAVG", "/proc/loadavg"),
            &file(
                "NIX_OFFLOAD_PROCESSORS_ONLINE",
                "/sys/devices/system/cpu/online",
            ),
        )
    }

    /// The load the file `loadavg` opens with, on the processors the
    /// file `online` counts, each as the kernel keeps it, or why either
    /// isn't read as that. The processors are the machine's, as its
    /// load is, and never those this process may use: a build in a
    /// unit bounded to a few would be told it has those, and the whole
    /// machine's load read against them.
    fn read_from(loadavg: &Path, online: &Path) -> Result<Self, String> {
        let said = |file: &Path| {
            fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))
        };
        let load = said(loadavg)?;
        let counted = said(online)?;
        let first = load.split_whitespace().next();
        let one = first
            .and_then(|first| first.parse::<f64>().ok())
            .filter(|one| one.is_finite() && *one >= 0.0)
            .ok_or_else(|| {
                let load = load.trim();
                format!("{} opens with no load: `{load}`", loadavg.display())
            })?;
        let processors = processors(&counted).ok_or_else(|| {
            let counted = counted.trim();
            format!("{} counts no processors: `{counted}`", online.display())
        })?;
        Ok(Self { one, processors })
    }

    /// Whether a build has room beside the sessions: the load under
    /// half the processors. At half, every other processor already has
    /// work, and a build takes all it is given.
    fn has_room(self) -> bool {
        self.one * 2.0 < f64::from(self.processors)
    }
}

/// How many processors the kernel `said` are online, as numbers and
/// ranges of them between commas, `0-47` or `0-3,8-11`; none where it
/// says anything else, or more than a count holds.
fn processors(said: &str) -> Option<u32> {
    let mut count = 0_u32;
    for range in said.trim().split(',') {
        let (first, last) = range.split_once('-').unwrap_or((range, range));
        let span = last.parse::<u32>().ok()?.checked_sub(first.parse().ok()?)?;
        count = count.checked_add(span.checked_add(1)?)?;
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A config folder under `within` whose file holds `text`, where
    /// there is some.
    fn config_in(within: &Path, text: Option<&str>) -> tempfile::TempDir {
        let config = tempfile::tempdir_in(within).expect("a config folder");
        let file = config.path().join(NAMED);
        let folder = file.parent().expect("the file's folder");
        fs::create_dir_all(folder).expect("the file's folder is made");
        if let Some(text) = text {
            fs::write(&file, text).expect("the machine's file is written");
        }
        config
    }

    /// [`config_in`] the temporary folder.
    fn config(text: Option<&str>) -> tempfile::TempDir {
        config_in(&std::env::temp_dir(), text)
    }

    /// What the file says when it names `marks` as the paths that each
    /// say the machine holds no session now.
    fn unless(marks: &[&Path]) -> String {
        serde_json::json!({ "unless": marks, "says": "lay it by the run road" }).to_string()
    }

    #[test]
    fn a_machine_with_no_file_holds_no_sessions() {
        assert_eq!(holds_sessions(config(None).path()), None);
    }

    #[test]
    fn the_machine_holds_sessions_until_a_mark_of_its_is_there() {
        let marks = tempfile::tempdir().expect("a folder for the marks");
        let mark = marks.path().join("runs-only");
        let config = config(Some(&unless(&[&marks.path().join("builds"), &mark])));
        assert_eq!(
            holds_sessions(config.path()),
            Some(Held {
                says: Some("lay it by the run road".to_owned()),
                misread: None,
            }),
            "with no mark laid, the machine didn't say it holds sessions"
        );
        fs::write(&mark, "").expect("the mark is laid");
        assert_eq!(
            holds_sessions(config.path()),
            None,
            "with its mark laid, the machine still said it holds sessions"
        );
        fs::remove_file(&mark).expect("the mark is taken away");
        assert!(
            holds_sessions(config.path()).is_some(),
            "with its mark taken away, the machine held no sessions"
        );
    }

    #[test]
    fn a_file_made_by_hand_may_name_its_one_mark_alone() {
        let marks = tempfile::tempdir().expect("a folder for the mark");
        let named = serde_json::json!({ "unless": marks.path() }).to_string();
        assert_eq!(
            holds_sessions(config(Some(&named)).path()),
            None,
            "a mark named alone, and there, freed nothing"
        );
    }

    #[test]
    fn a_file_that_names_nothing_still_says_so() {
        for text in [
            "{}",
            r#"{"unless":[],"says":""}"#,
            r#"{"unless":null,"says":null}"#,
            r#"{"unless":[7]}"#,
        ] {
            assert_eq!(
                holds_sessions(config(Some(text)).path()),
                Some(Held::default()),
                "a file holding {text:?} didn't say the machine holds sessions"
            );
        }
    }

    /// What a machine says whose file under `config` is there and isn't
    /// read as the home module writes it.
    fn misread(config: &Path) -> Held {
        Held {
            says: None,
            misread: Some(config.join(NAMED)),
        }
    }

    #[test]
    fn a_file_that_cant_be_read_still_says_so_and_names_itself_whole() {
        for text in ["", "not what is written", "[]", "null"] {
            let config = config(Some(text));
            assert_eq!(
                holds_sessions(config.path()),
                Some(misread(config.path())),
                "a file holding {text:?} didn't say the machine holds sessions, or which file \
                 isn't read"
            );
        }
        // A mark laid then frees nothing, and nothing else says why or
        // which file to open.
        assert_eq!(
            misread(Path::new("/home/of/an/account/.config")).turns_away(),
            "this machine holds sessions, so no changed-checks run is evaluated on it, and its \
             file /home/of/an/account/.config/nix-offload/holds-sessions isn't read as the home \
             module writes it, so a mark laid may free nothing: push its commit and run it on a \
             machine that holds none"
        );
    }

    #[test]
    fn a_file_that_is_a_link_to_nothing_still_says_so() {
        let config = config(None);
        let gone = config.path().join("gone-from-the-store");
        std::os::unix::fs::symlink(gone, config.path().join(NAMED)).expect("a link is made");
        assert_eq!(holds_sessions(config.path()), Some(misread(config.path())));
    }

    #[test]
    fn a_file_that_cant_be_asked_after_still_says_so() {
        // Its folder is a file, so asking after it fails, and not as
        // for one that isn't there.
        let config = tempfile::tempdir().expect("a config folder");
        let folder = Path::new(NAMED).parent().expect("the file's folder");
        fs::write(config.path().join(folder), "").expect("a file where the folder goes");
        assert_eq!(holds_sessions(config.path()), Some(misread(config.path())));
    }

    #[test]
    fn a_mark_named_by_no_whole_path_frees_nothing() {
        // A name alone would be looked for wherever the run stands, which
        // is a tree a commit can put the mark in. The home module writes
        // none, so a file made by hand that does is said, as nothing
        // else tells whoever lays the mark why it frees nothing.
        for named in [
            r#"{"unless":"."}"#,
            r#"{"unless":["."]}"#,
            r#"{"unless":[7, ""]}"#,
        ] {
            let config = config(Some(named));
            assert_eq!(
                holds_sessions(config.path()),
                Some(misread(config.path())),
                "a file holding {named} freed the machine by a path that is no whole one, or \
                 didn't say its file isn't as the home module writes it"
            );
        }
    }

    #[test]
    fn a_folder_that_isnt_absolute_says_nothing() {
        // With no home it's read from wherever the run stands, which is
        // a tree a commit can put the file in. The folder is made under
        // the one the tests run in, to be named from there.
        let here = std::env::current_dir().expect("the folder the tests run in");
        let config = config_in(&here, Some("{}"));
        let named = config.path().strip_prefix(&here).expect("a path from here");
        assert!(
            named.join(NAMED).exists(),
            "the file isn't found from the folder the tests run in"
        );
        assert_eq!(holds_sessions(named), None);
        assert_eq!(holds_sessions(config.path()), Some(Held::default()));
    }

    #[test]
    fn a_run_turned_away_is_told_the_machine_why_and_last_where_it_goes() {
        let named = Held {
            says: Some("lay it by the run road".to_owned()),
            misread: None,
        };
        assert_eq!(
            named.turns_away(),
            "this machine holds sessions, so no changed-checks run is evaluated on it: lay it \
             by the run road"
        );
        let unnamed = Held::default().turns_away();
        assert!(
            unnamed.ends_with(": push its commit and run it on a machine that holds none"),
            "a machine that names nowhere gave a run turned away no way to take: {unnamed}"
        );
    }

    /// A machine at `one` on `processors`.
    fn at(one: f64, processors: u32) -> Load {
        Load { one, processors }
    }

    #[test]
    fn a_build_beside_sessions_is_let_run_only_under_half_the_processors() {
        let named = Held {
            says: Some("lay it by the run road".to_owned()),
            misread: None,
        };
        for (load, said) in [(at(23.99, 48), "23.99"), (at(0.0, 1), "0.00")] {
            let processors = load.processors;
            assert_eq!(
                named.builds_beside(&Ok(load)),
                Ok(format!(
                    "this machine holds sessions and its load, {said}, is under half its \
                     {processors} processors, so this builds here"
                )),
                "a load under half the processors didn't let the build run, or didn't say so"
            );
        }
        // At half, and over it.
        for (load, said) in [(at(24.0, 48), "24.00"), (at(99.5, 48), "99.50")] {
            assert_eq!(
                named.builds_beside(&Ok(load)),
                Err(format!(
                    "this machine holds sessions and its load, {said}, is at or over half its 48 \
                     processors, so --here builds nothing on it now: lay it by the run road"
                )),
                "a load at or over half the processors let the build run, or the build wasn't \
                 told the machine, its load and last where it goes"
            );
        }
    }

    #[test]
    fn a_build_beside_sessions_at_a_load_nobody_read_is_told_why_and_where_it_goes() {
        let unread = Err("/proc/loadavg: No such file or directory".to_owned());
        assert_eq!(
            Held::default().builds_beside(&unread),
            Err(
                "this machine holds sessions and its load can't be read (/proc/loadavg: No such \
                 file or directory), so --here builds nothing on it now: push its commit and run \
                 it on a machine that holds none"
                    .to_owned()
            ),
            "a load that couldn't be read let the build run, or the build wasn't told why"
        );
        // A file gone wrong is said here too, since a mark laid frees
        // nothing then and the build would be asked again in vain.
        let told = misread(Path::new("/home/of/an/account/.config")).builds_beside(&Ok(at(9.0, 8)));
        assert_eq!(
            told,
            Err(
                "this machine holds sessions and its load, 9.00, is at or over half its 8 \
                 processors, so --here builds nothing on it now, and its file \
                 /home/of/an/account/.config/nix-offload/holds-sessions isn't read as the home \
                 module writes it, so a mark laid may free nothing: push its commit and run it \
                 on a machine that holds none"
                    .to_owned()
            ),
            "a build not made on a machine whose file isn't read wasn't told which file"
        );
    }

    #[test]
    fn a_machines_load_is_read_from_the_kernels_two_files_or_says_why_not() {
        let folder = tempfile::tempdir().expect("a folder for the files");
        let loadavg = folder.path().join("loadavg");
        let online = folder.path().join("online");
        let read = |load: &str, counted: &str| {
            fs::write(&loadavg, load).expect("the load is written");
            fs::write(&online, counted).expect("the processors are written");
            Load::read_from(&loadavg, &online)
        };
        assert_eq!(
            read("42.38 40.10 39.77 51/2203 991\n", "0-47\n"),
            Ok(at(42.38, 48)),
            "the last minute's load and the processors online weren't read"
        );
        assert_eq!(
            read("0.00 0.01 0.05 1/90 7\n", "0-3,8-11,16\n"),
            Ok(at(0.0, 9)),
            "processors said as ranges and one alone weren't counted"
        );
        for (load, counted, why) in [
            ("", "0-7", "loadavg opens with no load: ``"),
            (
                "-1.00 0 0",
                "0-7",
                "loadavg opens with no load: `-1.00 0 0`",
            ),
            ("NaN 0 0", "0-7", "loadavg opens with no load: `NaN 0 0`"),
            ("1.00 0 0", "", "online counts no processors: ``"),
            ("1.00 0 0", "7-0", "online counts no processors: `7-0`"),
            (
                "1.00 0 0",
                "0-4294967295",
                "online counts no processors: `0-4294967295`",
            ),
        ] {
            let unread = read(load, counted).expect_err("a file that says no such thing was read");
            assert!(
                unread.ends_with(why),
                "a load of {load:?} on {counted:?} was unread for «{unread}», not «{why}»"
            );
        }
        fs::remove_file(&online).expect("the processors' file is taken away");
        let gone =
            Load::read_from(&loadavg, &online).expect_err("a file that isn't there was read");
        assert!(
            gone.starts_with(&format!("{}: ", online.display())),
            "a file that isn't there wasn't named: {gone}"
        );
    }

    #[test]
    fn the_machines_words_are_said_on_one_line() {
        // Cut as the words of a machine that sends its builds away are
        // (`away.rs` holds the cut's own cases).
        let config = config(Some(r#"{"says":"lay it\nby the run road"}"#));
        assert_eq!(
            holds_sessions(config.path()).and_then(|held| held.says),
            Some("lay it by the run road".to_owned())
        );
    }
}
