//! Pictures on the web. A page names them; the first set draws each as a
//! box saying what it shows, and one thread fetches them, without cookies
//! or a referrer, into the reader's cache. When the last of a batch has
//! come, the page is set again with them, as a save sets it, so the view
//! stays on its words. A picture fetched once is read from the cache after,
//! so it is there from the first frame.
//!
//! A page in the runtime folder asks for none. What is written there is a
//! copy of words that came from another machine (the launcher writes the
//! file a cloud session points him at there), and an address those words
//! name would be fetched by this machine the moment the page opens: a way
//! for them to learn it was read, and to reach whatever answers on this
//! machine's own network. Such a page shows a picture fetched before, and
//! a box for any other. A file he keeps anywhere else is his own.
//!
//! With no runtime folder named, nothing is a copy: the launcher names
//! the folder it writes a copy to by the same variable.
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::Duration;

/// The most a picture may weigh, fetched or read from a file; anything
/// larger stays a box.
pub const AT_MOST: u64 = 20 * 1024 * 1024;
/// How long one picture may take, start to end.
const TAKES_AT_MOST: Duration = Duration::from_secs(15);

struct Fetcher {
    wanted: mpsc::Sender<String>,
    /// Every picture asked for, so one that failed isn't asked again each
    /// time the page sets.
    asked: Mutex<HashSet<String>>,
}

static FETCHER: OnceLock<Fetcher> = OnceLock::new();
static FETCHED: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
/// A batch came before anyone said what to do with it.
static PENDING: AtomicBool = AtomicBool::new(false);

/// Says what to do once a batch of pictures has come: set the page again.
/// A batch that came already is done at once.
pub fn when_fetched(then: impl Fn() + Send + Sync + 'static) {
    let _ = FETCHED.set(Box::new(then));
    if PENDING.swap(false, Ordering::SeqCst) {
        fetched();
    }
}

fn fetched() {
    if let Some(then) = FETCHED.get() {
        then();
        return;
    }
    PENDING.store(true, Ordering::SeqCst);
    // Said between the look and the flag: do it here instead.
    if FETCHED.get().is_some() && PENDING.swap(false, Ordering::SeqCst) {
        fetched();
    }
}

/// Whether a picture's address is on the web.
pub fn is_web(src: &str) -> bool {
    src.starts_with("https://") || src.starts_with("http://")
}

/// The file a picture's bytes are kept in, named for its address.
fn kept_at(src: &str) -> Option<PathBuf> {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))?;
    let mut name = DefaultHasher::new();
    src.hash(&mut name);
    Some(
        cache
            .join("reader")
            .join("web")
            .join(format!("{:016x}", name.finish())),
    )
}

/// A picture fetched before, if the cache has it.
pub fn cached(src: &str) -> Option<Vec<u8>> {
    std::fs::read(kept_at(src)?).ok()
}

/// The runtime folder, where copies of another machine's words are written.
/// A name of the tests' own stands for it as they run, since they are
/// threads of one process and can't each set the environment.
fn runtime() -> Option<PathBuf> {
    #[cfg(not(test))]
    let named = std::env::var_os("XDG_RUNTIME_DIR");
    #[cfg(test)]
    let named = Some(tests::runtime().into_os_string());
    folder_named(named)
}

/// The folder the environment names, none where it names nothing: unset,
/// or set to no words.
fn folder_named(named: Option<std::ffi::OsString>) -> Option<PathBuf> {
    named.filter(|folder| !folder.is_empty()).map(PathBuf::from)
}

/// Whether a page in `folder` is one written under `runtime`: there, or
/// anywhere beneath it, by either folder's name or by where it leads.
fn copied_into(folder: &Path, runtime: &Path) -> bool {
    let leads = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    folder.starts_with(runtime) || leads(folder).starts_with(leads(runtime))
}

/// Whether a page in `folder` is a copy in the runtime folder, which asks
/// for no picture and reads no file its words name. A page in no folder
/// is one read from no file, and is his own. Asked once as a page is set,
/// since it follows each folder to where it leads.
pub fn is_copy(folder: Option<&Path>) -> bool {
    match (folder, runtime()) {
        (Some(folder), Some(runtime)) => copied_into(folder, &runtime),
        _ => false,
    }
}

/// Asks for a picture to be fetched, once. Never for a copy's (`is_copy`).
pub fn want(src: &str) {
    let fetcher = FETCHER.get_or_init(|| {
        let (wanted, asked_for) = mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("web".into())
            .spawn(move || {
                // As the tests run, what is asked for is kept and nothing
                // is fetched: they ask for addresses that lead nowhere,
                // and each was looked up all the same.
                if cfg!(test) {
                    asked_for.iter().for_each(drop);
                } else {
                    fetch_all(&asked_for);
                }
            });
        Fetcher {
            wanted,
            asked: Mutex::new(HashSet::new()),
        }
    });
    let fresh = fetcher
        .asked
        .lock()
        .is_ok_and(|mut asked| asked.insert(src.to_string()));
    if fresh {
        let _ = fetcher.wanted.send(src.to_string());
    }
}

fn fetch_all(asked_for: &mpsc::Receiver<String>) {
    let tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(TAKES_AT_MOST))
        .tls_config(tls)
        .build();
    let agent = ureq::Agent::new_with_config(config);
    while let Ok(first) = asked_for.recv() {
        let mut came = 0;
        let mut next = Some(first);
        // Everything asked for while a batch is fetched joins it, so the
        // page sets again once for all of them.
        while let Some(src) = next {
            match fetch(&agent, &src) {
                Ok(()) => came += 1,
                Err(error) => eprintln!("reader: can't fetch {src}: {error}"),
            }
            next = asked_for.try_recv().ok();
        }
        if came > 0 {
            fetched();
        }
    }
}

fn fetch(agent: &ureq::Agent, src: &str) -> Result<(), String> {
    let kept = kept_at(src).ok_or("no cache folder")?;
    let mut answer = agent.get(src).call().map_err(|e| e.to_string())?;
    let bytes = answer
        .body_mut()
        .with_config()
        .limit(AT_MOST)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    if crate::walk::picture_kind(&bytes).is_none() {
        return Err("not a picture the reader can set".into());
    }
    if let Some(folder) = kept.parent() {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    }
    let fresh = kept.with_extension(format!("{}.part", std::process::id()));
    std::fs::write(&fresh, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&fresh, &kept).map_err(|e| e.to_string())
}

/// Whether a picture was asked for, as the tests ask.
#[cfg(test)]
pub fn asked(src: &str) -> bool {
    FETCHER
        .get()
        .is_some_and(|fetcher| fetcher.asked.lock().is_ok_and(|asked| asked.contains(src)))
}

#[cfg(test)]
pub mod tests {
    use std::path::{Path, PathBuf};

    use super::{asked, copied_into, folder_named, is_copy, want};
    use crate::test_folder::TestFolder;

    /// The name that stands for the runtime folder while the tests run.
    /// No folder is made: a name that leads nowhere is judged as written.
    pub fn runtime() -> PathBuf {
        PathBuf::from("/reader-tests/runtime")
    }

    #[test]
    fn an_environment_naming_no_runtime_folder_names_none() {
        assert_eq!(folder_named(None), None, "no runtime folder named");
        assert_eq!(
            folder_named(Some("".into())),
            None,
            "a runtime folder named in no words"
        );
        assert_eq!(
            folder_named(Some("/run/user/1000".into())),
            Some(PathBuf::from("/run/user/1000")),
            "a runtime folder named"
        );
    }

    #[test]
    fn a_page_is_a_copy_in_the_runtime_folder_or_beneath_it_and_nowhere_else() {
        let runtime = Path::new("/run/user/1000");
        for (folder, copy) in [
            ("/run/user/1000", true),
            ("/run/user/1000/looks", true),
            ("/run/user/1000/../elsewhere", true),
            ("/run/user/10000", false),
            ("/run/user", false),
            ("/home/someone/notes", false),
            ("notes", false),
        ] {
            assert_eq!(
                copied_into(Path::new(folder), runtime),
                copy,
                "a page in {folder}, with the runtime folder at /run/user/1000"
            );
        }
    }

    #[test]
    fn a_folder_that_leads_into_the_runtime_folder_is_one_of_its_copies() {
        let dir = TestFolder::new("web-leads");
        let runtime = dir.join("runtime");
        std::fs::create_dir_all(runtime.join("looks")).expect("the runtime folder");
        std::os::unix::fs::symlink(runtime.join("looks"), dir.join("alias")).expect("a link");
        std::os::unix::fs::symlink(&runtime, dir.join("named")).expect("a link to it");
        assert!(
            copied_into(&dir.join("alias"), &runtime),
            "a link into the runtime folder is read as where it leads"
        );
        assert!(
            copied_into(&runtime.join("looks"), &dir.join("named")),
            "a runtime folder named by a link is read as where it leads"
        );
        std::fs::create_dir_all(dir.join("elsewhere")).expect("a folder elsewhere");
        let out = runtime.join("out");
        std::os::unix::fs::symlink(dir.join("elsewhere"), &out).expect("a link out");
        assert!(
            copied_into(&out, &runtime),
            "a folder named beneath the runtime folder is its copy wherever it leads"
        );
        assert!(
            !copied_into(&dir, &runtime),
            "the folder the runtime folder is in holds none of its copies"
        );
    }

    #[test]
    fn a_page_in_the_runtime_folder_is_a_copy_and_one_of_his_own_or_in_no_file_is_not() {
        let own = TestFolder::new("web-own");
        assert!(
            is_copy(Some(&runtime())),
            "a page in the runtime folder is no copy"
        );
        assert!(
            is_copy(Some(&runtime().join("beneath"))),
            "a page beneath the runtime folder is no copy"
        );
        assert!(
            !is_copy(Some(&own)),
            "a page in a folder of his own is a copy"
        );
        assert!(!is_copy(None), "a page read from no file is a copy");
    }

    #[test]
    fn a_picture_wanted_is_asked_for_and_one_never_wanted_is_not() {
        let wanted = "https://reader.invalid/wanted.png";
        want(wanted);
        assert!(asked(wanted), "a picture wanted was never asked for");
        assert!(
            !asked("https://reader.invalid/never-wanted.png"),
            "a picture nothing wanted was asked for"
        );
    }
}
