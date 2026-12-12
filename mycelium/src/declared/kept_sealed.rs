//! What a machine's file declares to a reader that takes its word
//! only where the file is sealed: the words a fence's launcher is run
//! by, and an act's. A node asks them on the thread that serves it,
//! so neither the walk of the file's seal, nor the file, nor where a
//! launcher's program leads is waited on there: all are of the one
//! reading the keeper keeps ([`super::kept`]), made on its thread and
//! given up on as that is. While the file is silent what it last
//! gave is taken, seal and words of one reading; where it gave
//! nothing yet, nothing is taken, since nothing says the file is
//! sealed.

use std::path::Path;
use std::time::{Duration, Instant};

use super::keeper::{ANSWERS_WITHIN, Keeper, asked, keeper_held};
use super::raw::Raw;

/// Why nothing is taken of a file that has never answered.
pub(crate) const UNANSWERED: &str = "its file has given no answer, and no reading of it is kept";

/// What `take` makes of the reading [`super::kept`] keeps of the
/// configuration at `file`, taken only where no account but
/// `declarers` could change the file as that reading walked the way
/// to it, before it read the file and after ([`super::sealed`]).
///
/// # Errors
///
/// When the file wasn't sealed so, saying why, or has given no answer
/// yet ([`UNANSWERED`]).
pub(super) fn kept_sealed<T>(
    file: &Path,
    declarers: &[u32],
    take: impl FnOnce(&Raw) -> T,
) -> Result<T, String> {
    keeper_held(|keeper| {
        let now = Instant::now();
        sealed_of(keeper, file, declarers, Raw::of, ANSWERS_WITHIN, now).map(take)
    })
}

/// What `file` holds, of the reading [`kept_sealed`] takes and taken
/// as it is: a pipe in its place is never waited on
/// (`crate::plain_file::read`).
///
/// # Errors
///
/// When the file wasn't sealed so or couldn't be read, saying why, or
/// has given no answer yet ([`UNANSWERED`]).
pub(crate) fn text_sealed(file: &Path, declarers: &[u32]) -> Result<Vec<u8>, String> {
    kept_sealed(file, declarers, |raw| raw.text().map(<[u8]>::to_vec))?
}

/// The reading `keeper` keeps of `file`, asked by `reads` at `now`
/// and waited on `within`, where it is sealed for `declarers` as
/// [`kept_sealed`] says.
fn sealed_of<'kept, F>(
    keeper: &'kept mut Keeper<Raw>,
    file: &Path,
    declarers: &[u32],
    _reads: F,
    _within: Duration,
    now: Instant,
) -> Result<&'kept Raw, String>
where
    F: Fn(&Path) -> Raw + Clone + Send + 'static,
{
    // As its readers did before this seam: the seal is walked by the
    // thread that asks, and the file is waited on however long it
    // takes.
    super::sealed(file, declarers)?;
    asked(keeper, file, Raw::of, Duration::MAX, now).ok_or_else(|| UNANSWERED.to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex, mpsc};

    use super::super::keeper::tests::{AT_ONCE, HELD, PATIENT};
    use super::super::{Declared, Kind};
    use super::*;

    /// The accounts a case's file is sealed for: its own among them.
    fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    /// A configuration at `file` whose strict fence runs a command
    /// after `runs`, and whose one act `wake` runs them too.
    fn declaring(file: &Path, runs: &[&str]) {
        let declared = serde_json::json!({
            "reach": [], "outlives": [], "costs_money": false, "taints": [],
            "fence": {"strict": {"builders": [], "forges": [], "secrets": [],
                                  "runs": runs}},
            "acts": {"wake": {"runs": runs}}
        });
        fs::write(file, declared.to_string()).expect("the configuration is written");
    }

    /// A folder, and a configuration in it that runs `one --`.
    fn declared_one() -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        declaring(&file, &["one", "--"]);
        (folder, file)
    }

    /// A reader that reads its file only once its `Sender` says so or
    /// is dropped, or by itself after [`HELD`].
    fn held() -> (
        mpsc::Sender<()>,
        impl Fn(&Path) -> Raw + Clone + Send + 'static,
    ) {
        let (lets_go, waits) = mpsc::channel::<()>();
        let waits = Arc::new(Mutex::new(waits));
        let reader = move |file: &Path| {
            let _ = (waits.lock().expect("its own")).recv_timeout(HELD);
            Raw::of(file)
        };
        (lets_go, reader)
    }

    /// The words the strict fence of a reading of `file` runs a
    /// command after, where the reading was taken.
    fn runs(file: &Path, read: Result<&Raw, String>) -> Result<Vec<String>, String> {
        let declared: Option<Declared> = read?.declared(file, &mut None);
        Ok(declared
            .and_then(|declared| declared.fence)
            .and_then(|mut fences| fences.remove(&Kind::Strict))
            .map(|doors| doors.runs)
            .unwrap_or_default())
    }

    /// A mode set on `entry`.
    fn moded(entry: &Path, mode: u32) {
        fs::set_permissions(entry, fs::Permissions::from_mode(mode)).expect("its mode is set");
    }

    /// Ways to a file, each named, with the folder that holds it for
    /// as long as it is kept and the path asked.
    fn ways() -> Vec<(&'static str, tempfile::TempDir, PathBuf)> {
        let mut ways = Vec::new();
        let mut way = |what, lay: &dyn Fn(&Path) -> PathBuf| {
            let folder = tempfile::tempdir().expect("a temporary folder");
            let file = folder.path().join("declared.json");
            declaring(&file, &["one", "--"]);
            let asked = lay(folder.path());
            ways.push((what, folder, asked));
        };
        way("a sealed file", &|folder| folder.join("declared.json"));
        way("a file others may write", &|folder| {
            moded(&folder.join("declared.json"), 0o666);
            folder.join("declared.json")
        });
        way("a file in a folder others may write", &|folder| {
            let open = folder.join("open");
            fs::create_dir(&open).expect("a folder");
            fs::copy(folder.join("declared.json"), open.join("declared.json")).expect("a copy");
            moded(&open, 0o777);
            open.join("declared.json")
        });
        way("a link to a sealed file", &|folder| {
            symlink(folder.join("declared.json"), folder.join("link")).expect("a link");
            folder.join("link")
        });
        way("a link that leads back to itself", &|folder| {
            symlink(folder.join("there"), folder.join("here")).expect("a link");
            symlink(folder.join("here"), folder.join("there")).expect("a link");
            folder.join("here")
        });
        way("no file at all", &|folder| folder.join("none.json"));
        ways
    }

    // A launcher's words were read by the thread that asked for them,
    // seal and file, so a file that never answered held a node's
    // serving thread for good at its next measuring. They go by the
    // keeper: a reading never answered and none kept is refused, and
    // refuses closed, since nothing says the file is sealed.
    #[test]
    fn a_sealed_reading_of_a_file_that_never_answers_is_refused_where_none_is_kept() {
        let (_folder, file) = declared_one();
        let mut keeper = Keeper::new();
        let (lets_go, silent) = held();
        let read = sealed_of(
            &mut keeper,
            &file,
            &declarers(),
            silent,
            AT_ONCE,
            Instant::now(),
        );
        assert_eq!(
            runs(&file, read),
            Err(UNANSWERED.to_owned()),
            "nothing is taken of a file whose seal nobody has seen"
        );
        drop(lets_go);
    }

    // And while a file that answered once is silent, what it last
    // gave is taken, seal and words of the one reading, judged for
    // whoever asks: as stale as every other reader's of that file.
    #[test]
    fn a_sealed_reading_of_a_silent_file_is_the_reading_last_kept_judged_for_its_asker() {
        let (_folder, file) = declared_one();
        let (mut keeper, now) = (Keeper::new(), Instant::now());
        let read = sealed_of(&mut keeper, &file, &declarers(), Raw::of, PATIENT, now);
        assert_eq!(
            runs(&file, read),
            Ok(vec!["one".to_owned(), "--".to_owned()])
        );
        declaring(&file, &["two", "--"]);
        let (lets_go, silent) = held();
        let read = sealed_of(
            &mut keeper,
            &file,
            &declarers(),
            silent.clone(),
            AT_ONCE,
            now,
        );
        assert_eq!(
            runs(&file, read),
            Ok(vec!["one".to_owned(), "--".to_owned()]),
            "the reading kept before the silence, which nothing has read past"
        );
        let own = rustix::process::getuid().as_raw();
        let read = sealed_of(&mut keeper, &file, &[0, 65534], silent, AT_ONCE, now);
        assert!(
            runs(&file, read).is_err_and(|why| why.ends_with(&format!(
                "belongs to account {own}, which isn't trusted to declare it"
            ))),
            "the same reading says nothing to an asker who doesn't trust its account"
        );
        drop(lets_go);
    }

    // The seal judged is the kept reading's own walk, never one made
    // again by the thread that asks: of each way to a file it says
    // what a walk of that way says, and says it still once the way
    // has gone from the disk and the file is silent.
    #[test]
    fn a_kept_reading_says_of_each_way_to_its_file_what_a_walk_of_it_said() {
        for (what, folder, file) in ways() {
            let was = super::super::sealed(&file, &declarers());
            let (mut keeper, now) = (Keeper::new(), Instant::now());
            let read = sealed_of(&mut keeper, &file, &declarers(), Raw::of, PATIENT, now);
            assert_eq!(read.map(drop), was, "{what}, while it answers");
            drop(folder);
            let (lets_go, silent) = held();
            let read = sealed_of(&mut keeper, &file, &declarers(), silent, AT_ONCE, now);
            assert_eq!(
                read.map(drop),
                was,
                "{what}, once it has gone and nothing answers"
            );
            drop(lets_go);
        }
    }

    // A reading looks at the way to its file before it reads the file
    // and again after, so what it read lay between two looks however
    // long the disk took over it: a way that stood open by the time
    // the file was read seals that reading for nobody, though the
    // way is closed again by the time anyone asks.
    #[test]
    fn a_reading_whose_way_stood_open_once_its_file_was_read_is_sealed_for_nobody_after() {
        let (_folder, file) = declared_one();
        let (mut keeper, now) = (Keeper::new(), Instant::now());
        let opens = |file: &Path| {
            Raw::between(file, |file| {
                let text = crate::plain_file::read(file);
                moded(file, 0o666);
                text
            })
        };
        let _ = sealed_of(&mut keeper, &file, &declarers(), opens, PATIENT, now);
        moded(&file, 0o644);
        let (lets_go, silent) = held();
        let read = sealed_of(&mut keeper, &file, &declarers(), silent, AT_ONCE, now);
        assert_eq!(
            read.map(drop),
            Err(format!(
                "{} may be written by others than its owner",
                file.display()
            )),
            "the look after the read found the way open"
        );
        drop(lets_go);
    }

    // Where a launcher's program leads was asked of the disk by the
    // thread that asked for its words, so a launcher on a silent disk
    // held that thread as the file did. It is of the kept reading
    // too: what the reading found is what is said while the file is
    // silent, whatever the disk holds by then.
    #[test]
    fn a_launchers_program_leads_where_the_kept_reading_found_it_to() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let (file, real) = (
            folder.path().join("declared.json"),
            folder.path().join("real"),
        );
        let program = folder.path().join("launcher");
        fs::write(&real, "").expect("a program");
        symlink(&real, &program).expect("a link to it");
        let named = program.to_str().expect("a path that is text");
        declaring(&file, &[named, "--"]);
        let real = fs::canonicalize(&real).expect("where it really is");
        let (mut keeper, now) = (Keeper::new(), Instant::now());
        let kept = sealed_of(&mut keeper, &file, &declarers(), Raw::of, PATIENT, now);
        assert_eq!(kept.map(|raw| raw.led(named)), Ok(Ok(real.clone())));
        fs::remove_file(&program).expect("the link is taken away");
        let (lets_go, silent) = held();
        let kept = sealed_of(&mut keeper, &file, &declarers(), silent, AT_ONCE, now);
        assert_eq!(
            kept.map(|raw| raw.led(named)),
            Ok(Ok(real)),
            "where the reading kept before the silence found it to lead"
        );
        drop(lets_go);
    }

    // An act's words are read from the same file, sealed the same,
    // and waited on the same.
    #[test]
    fn a_sealed_files_text_is_refused_where_it_never_answers_and_none_is_kept() {
        let (_folder, file) = declared_one();
        let mut keeper = Keeper::new();
        let (lets_go, silent) = held();
        let now = Instant::now();
        let text = |read: Result<&Raw, String>| read?.text().map(<[u8]>::to_vec);
        assert_eq!(
            text(sealed_of(
                &mut keeper,
                &file,
                &declarers(),
                silent,
                AT_ONCE,
                now
            )),
            Err(UNANSWERED.to_owned()),
            "nothing is taken of a file whose seal nobody has seen"
        );
        drop(lets_go);
        // The reading let go answers by itself, so this ends.
        let held = loop {
            match text(sealed_of(
                &mut keeper,
                &file,
                &declarers(),
                Raw::of,
                PATIENT,
                now,
            )) {
                Ok(held) => break held,
                Err(why) => assert_eq!(why, UNANSWERED, "it is refused for no other reason"),
            }
            std::thread::yield_now();
        };
        assert_eq!(
            held,
            fs::read(&file).expect("it is there"),
            "and once it answers, what it holds"
        );
    }
}
