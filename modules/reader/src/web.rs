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
//!
//! A page in a folder others write in waits to be asked. The settings
//! name such folders (`folders` of reader/others.json in the configuration
//! home), as the one his quests are kept in: a session on another machine
//! writes pages there that come home by a share, and one fenced from the
//! net writes there too. Its files are his to read, so a picture beside
//! it is shown, but an address its words name is fetched only once he
//! asks (:pictures): fetched unasked, it told the writer the page was
//! read, and was a way out of a fence that has no net. Its box says how
//! to ask. His ask is for the addresses that page names as it is next
//! set, and no more: kept for the folder until the reader ended, it had
//! every later save fetch whatever its writer added, no key pressed. A
//! page is judged by where its file leads as well as by the folder its
//! name lies in, and one a waiting page's words led to waits too: a link
//! out of the folder was a way round the wait.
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
    /// time the page sets, only when he asks (:pictures).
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

/// Whether a page in `folder` is one written under `above`: there, or
/// anywhere beneath it, by either folder's name or by where it leads.
fn beneath(folder: &Path, above: &Path) -> bool {
    folder.starts_with(above) || leads(folder).starts_with(leads(above))
}

/// What a copy's box says of a picture it names. It says where the page
/// lies, which is all the reader knows of whose words it holds.
pub const COPY: &str = "not shown: this page lies in the runtime folder, where copies of another \
                        machine's words are written";
/// What the box of a picture that waits to be asked for says.
pub const WAITS: &str = "not fetched: others write in this page's folder; :pictures fetches \
                         its pictures";

/// What a page's pictures may do, by where it lies: worked out once as
/// the page is set, since it follows each name to where it leads, and
/// the one door a picture is asked for by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// A copy of another machine's words: no picture is fetched for it
    /// and no file its words name is read.
    pub copy: bool,
    /// One others write, or one such a page's words led to: a picture is
    /// fetched for it only where he asked for it.
    pub waits: bool,
    /// Set for his ask (:pictures): each picture it names now is one he
    /// asked for.
    asking: bool,
    /// Where its file leads, which his asks are kept by; none for a page
    /// known by its folder alone.
    file: Option<PathBuf>,
}

impl Page {
    /// A page known only by its `folder`; one in no folder is read from
    /// no file, and is his own.
    pub fn in_folder(folder: Option<&Path>) -> Self {
        Self {
            copy: is_copy(folder),
            waits: folder.is_some_and(others_write),
            asking: false,
            file: None,
        }
    }

    /// The page `file` is, judged by the folder its name lies in and by
    /// the one it leads to: a link to a page others write is theirs,
    /// wherever the link is kept.
    pub fn of(file: &Path) -> Self {
        let named = crate::links::folder_of(file);
        let led = leads(file);
        let lies = led.parent().unwrap_or(named);
        Self {
            copy: is_copy(Some(named)) || is_copy(Some(lies)),
            waits: others_write(named) || others_write(lies) || was_led_to(&led),
            asking: false,
            file: Some(led),
        }
    }

    /// The page `file` is as it is set, which takes his ask for its
    /// pictures where he made one.
    pub fn set(file: &Path) -> Self {
        let page = Self::of(file);
        let asking = (page.file.as_deref()).is_some_and(takes_ask);
        Self { asking, ..page }
    }

    /// Asks for a picture on the web to be fetched where this page may
    /// ask, or says why it isn't, for its box to say.
    pub fn want(&self, src: &str) -> Option<&'static str> {
        if self.copy {
            return Some(COPY);
        }
        if !self.waits {
            want(src, false);
            return None;
        }
        let Some(file) = self.file.clone() else {
            return Some(WAITS);
        };
        let named = (file, src.to_string());
        if self.asking {
            keep(&ASKED_FOR, named.clone());
        }
        let asked = ASKED_FOR.lock().is_ok_and(|asked| asked.contains(&named));
        if asked {
            // His ask tries one that failed again; a save doesn't.
            want(src, self.asking);
            None
        } else {
            Some(WAITS)
        }
    }
}

/// Where a name leads, or the name itself where it leads nowhere.
fn leads(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Whether a page in `folder` is a copy in the runtime folder. A page in
/// no folder is one read from no file, and is his own.
fn is_copy(folder: Option<&Path>) -> bool {
    match (folder, runtime()) {
        (Some(folder), Some(runtime)) => beneath(folder, &runtime),
        _ => false,
    }
}

/// The file that names the folders others write in. The tests give its
/// words themselves (`others`).
#[cfg(not(test))]
fn others_file() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config.join("reader").join("others.json"))
}

/// The folders a settings file's words name as ones others write in: its
/// `folders`, each a path from the root. Words that aren't the file's
/// shape name none, and with the folders comes what is wrong with the
/// words, a line a fault: a folder left unnamed is one whose pages wait
/// for no ask, so each is said (`others`) and none is passed over.
fn folders_named_in(said: &str) -> (Vec<PathBuf>, Vec<String>) {
    let folders = serde_json::from_str::<serde_json::Value>(said)
        .ok()
        .and_then(|file| {
            file.get("folders")
                .and_then(|named| named.as_array().cloned())
        });
    let Some(folders) = folders else {
        return (
            Vec::new(),
            vec!["it is no {\"folders\": [...]}, so it names none".into()],
        );
    };
    let mut named = Vec::new();
    let mut wrong = Vec::new();
    for folder in folders {
        match folder.as_str().map(PathBuf::from) {
            Some(folder) if folder.is_absolute() => named.push(folder),
            _ => wrong.push(format!(
                "{folder} is no path from the root, so it names none"
            )),
        }
    }
    (named, wrong)
}

/// The folders others write in, read once. Names of the tests' own stand
/// for them as they run.
fn others() -> &'static [PathBuf] {
    static OTHERS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    OTHERS.get_or_init(|| {
        #[cfg(test)]
        let said = Some(tests::others_said());
        #[cfg(not(test))]
        let said = others_file().and_then(|file| match std::fs::read_to_string(&file) {
            Ok(said) => Some(said),
            // No settings written names no folder, as an account that
            // keeps none has it.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                eprintln!("reader: can't read {}: {error}", file.display());
                None
            }
        });
        let (folders, wrong) = said.map(|said| folders_named_in(&said)).unwrap_or_default();
        for fault in wrong {
            eprintln!("reader: the folders others write in: {fault}");
        }
        folders
    })
}

/// Whether a page in `folder` is one others write.
fn others_write(folder: &Path) -> bool {
    others().iter().any(|above| beneath(folder, above))
}

/// The pages he asked the pictures of (:pictures), each by where its file
/// leads, until it is next set.
static ASKS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
/// The pictures he asked for, each with the page that named it as it was
/// set for his ask.
static ASKED_FOR: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());
/// The pages a waiting page's words led to.
static LED_TO: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Keeps `one` in `kept`, once.
fn keep<T: PartialEq>(kept: &Mutex<Vec<T>>, one: T) {
    if let Ok(mut kept) = kept.lock()
        && !kept.contains(&one)
    {
        kept.push(one);
    }
}

/// Takes his ask for the pictures the page `file` names as it is next
/// set.
pub fn ask_of(file: &Path) {
    keep(&ASKS, leads(file));
}

/// Whether he asked for the pictures of the page that leads to `led`, an
/// ask one set of it takes.
fn takes_ask(led: &Path) -> bool {
    ASKS.lock().is_ok_and(|mut asks| {
        let before = asks.len();
        asks.retain(|one| one != led);
        asks.len() < before
    })
}

/// Says the page `from` led to `file`, by a link or a name in its words:
/// where `from` waits, `file` waits too, whose ever folder it lies in.
pub fn led_to(from: &Path, file: &Path) {
    if Page::of(from).waits {
        keep(&LED_TO, leads(file));
    }
}

/// Whether a waiting page's words led to the page that leads to `led`.
fn was_led_to(led: &Path) -> bool {
    LED_TO
        .lock()
        .is_ok_and(|kept| kept.iter().any(|one| one == led))
}

/// Each picture sent to be fetched, as the tests count them.
#[cfg(test)]
static SENT: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Asks for a picture to be fetched, once, or `again` though it was asked
/// for before. Reached through `Page::want` alone, which asks for none of
/// a copy's, nor of a page that waits.
fn want(src: &str, again: bool) {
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
    if fresh || again {
        if crate::keys_logged() {
            eprintln!("fetching: {src}");
        }
        #[cfg(test)]
        if let Ok(mut sent) = SENT.lock() {
            sent.push(src.to_string());
        }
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
#[path = "web_tests.rs"]
pub mod tests;
