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
//! to ask. His ask is for the addresses in the words the page was last
//! set from, and no more: kept for the folder until the reader ended, it
//! had every later save fetch whatever its writer added, no key pressed,
//! and kept for the page's next set, whatever words that set read, it
//! fetched what a save between his look and that set had added. The next
//! set of the page ends the ask, taking it only where it reads those same
//! words. A page is judged by where its file leads as well as by the
//! folder its name lies in, and one a waiting page's words led to waits
//! too, as one a copy's words led to does: a link out of the folder was a
//! way round the wait. Its box says a page led to it, since its folder
//! may be his own.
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
/// What it says where the page waits only since another's words led to it.
pub const LED: &str = "not fetched: a page others wrote led to this one; :pictures fetches \
                       its pictures";
/// What he is told where his ask ended with nothing asked for, since the
/// set it brought was of other words than the ones shown as he asked.
pub const LAPSED: &str = "No picture asked for: the page is no longer as it was shown; \
                          :pictures asks again";
/// What he is told where it ended since the set it brought read no words,
/// or could not be set. It names when to ask: one made while the page
/// can't be read ends the same way, and nothing asks for him once it can.
pub const UNREAD: &str = "No picture asked for: the page could not be read; \
                          :pictures asks once it can be";
/// What he is told where it ended since he opened another file first.
pub const LEFT: &str = "No picture asked for: another page was opened first";
/// What he is told as he leaves a page whose ask a set of other words
/// had ended, its page yet to take the screen. It names the page left
/// and advises no ask: the line stands under the page being opened,
/// whose pictures an ask there would be for (a council, 2026-12-10).
pub const LEFT_LAPSED: &str =
    "No picture asked for on the page left: it was no longer as it was shown";
/// What he is told there where a set that read no words had ended it.
pub const LEFT_UNREAD: &str = "No picture asked for on the page left: it could not be read";

/// Why an ask ended with nothing asked for, where he is told later than
/// it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lapse {
    /// The set it brought was of other words than the ones shown.
    Changed,
    /// The set it brought read no words.
    Unread,
}

impl Lapse {
    /// What the foot says of it.
    pub fn said(self) -> &'static str {
        match self {
            Self::Changed => LAPSED,
            Self::Unread => UNREAD,
        }
    }

    /// What the foot says of it as another file is opened in the page's
    /// place.
    pub fn left(self) -> &'static str {
        match self {
            Self::Changed => LEFT_LAPSED,
            Self::Unread => LEFT_UNREAD,
        }
    }
}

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
    /// What its boxes say where it waits: that others write its folder,
    /// or, where it waits only since another page's words led to it,
    /// that one did, since nobody else need write in its folder.
    says: &'static str,
    /// Set for his ask (:pictures): each picture it names now is one he
    /// asked for.
    asking: bool,
    /// The pictures this set has tried again for his ask, so one the page
    /// names several times is sent for once.
    tried: Vec<String>,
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
            says: WAITS,
            asking: false,
            tried: Vec::new(),
            file: None,
        }
    }

    /// The page `file` is, judged by the folder its name lies in, by the
    /// one it leads to and by each it passes a link in on the way: a
    /// link to a page others write is theirs, wherever the link is kept,
    /// and so is whatever a link they keep leads on to. One a waiting
    /// page led to is known by
    /// the name it was led to by as well as by where that name led then:
    /// a name pointed elsewhere since is still the one its writer chose.
    pub fn of(file: &Path) -> Self {
        let named = crate::links::folder_of(file);
        let led = leads(file);
        let lies = led.parent().unwrap_or(named);
        let passed = hops(file);
        let theirs = [named, lies].into_iter().any(others_write)
            || passed.iter().any(|folder| others_write(folder));
        let led_to = was_led_to(&written(file)) || was_led_to(&led);
        Self {
            copy: is_copy(Some(named)) || is_copy(Some(lies)),
            waits: theirs || led_to,
            says: if theirs { WAITS } else { LED },
            asking: false,
            tried: Vec::new(),
            file: Some(kept_by(file)),
        }
    }

    /// The page `file` is as it is set from `words`, which takes his ask
    /// for its pictures where he made one of those words. An ask of a
    /// page that asks for its own, or may ask for none, ends here as any
    /// does, and `want` gives it nothing.
    pub fn set(file: &Path, words: &str) -> Self {
        let page = Self::of(file);
        let named = written(file);
        let asking = page.file.clone().is_some_and(|led| {
            let page = Asked { led, named };
            asks(|asks| asks.set_from(&page, words)).unwrap_or(false)
        });
        Self { asking, ..page }
    }

    /// Asks for a picture on the web to be fetched where this page may
    /// ask, or says why it isn't, for its box to say.
    pub fn want(&mut self, src: &str) -> Option<&'static str> {
        if self.copy {
            return Some(COPY);
        }
        if !self.waits {
            want(src, false);
            return None;
        }
        let why = self.says;
        let Some(file) = self.file.clone() else {
            return Some(why);
        };
        let named = (file, src.to_string());
        if self.asking {
            keep(&ASKED_FOR, named.clone());
        }
        let asked = ASKED_FOR.lock().is_ok_and(|asked| asked.contains(&named));
        if !asked {
            return Some(why);
        }
        // His ask tries one that failed again, once however often the
        // page names it; a save doesn't.
        let again = self.asking && !self.tried.iter().any(|one| one == src);
        if again {
            self.tried.push(src.to_string());
        }
        want(src, again);
        None
    }
}

/// The folders a name passes a link in as it is followed, the last link
/// to its file among them: whoever writes such a folder chose where the
/// name goes on from it. Judged by its first folder and its last alone,
/// a name led through a folder others write to a file outside it
/// waited for no ask (a council, 2026-12-10). Each is the folder as it
/// was reached, every link before it followed. A name with more links
/// than a system follows gives those met by then.
fn hops(file: &Path) -> Vec<PathBuf> {
    const MOST: usize = 40;
    let parts = |path: &Path| -> Vec<std::ffi::OsString> {
        let parts = path.components().rev();
        parts.map(|part| part.as_os_str().to_owned()).collect()
    };
    // What is left to follow, the next part last.
    let mut left = parts(&written(file));
    let (mut at, mut passed) = (PathBuf::new(), Vec::new());
    while let Some(part) = left.pop() {
        if part == "/" {
            at = PathBuf::from("/");
        } else if part == ".." {
            at.pop();
        } else if part != "." {
            let next = at.join(&part);
            match std::fs::read_link(&next) {
                Ok(to) if passed.len() < MOST => {
                    passed.push(at.clone());
                    left.extend(parts(&to));
                }
                _ => at = next,
            }
        }
    }
    passed
}

/// Where a name leads, or the name itself where it leads nowhere.
fn leads(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// What the page `file` is kept by: where its name leads, or, with the
/// file gone, where it led when last asked here. Kept by the name alone
/// then, an ask made of a page opened by a link or from the folder he
/// stood in was missed by the set that found its file gone, and stood
/// for whichever set came next (a council, 2026-12-10).
fn kept_by(file: &Path) -> PathBuf {
    let named = written(file);
    // Followed before the lock is taken: a name may lead through a
    // folder others write, slow to answer, and the window and the
    // reloader both wait on this lock (a council, 2026-12-10).
    let led = std::fs::canonicalize(file);
    let Ok(mut led_before) = NAMED.lock() else {
        return led.unwrap_or_else(|_| file.to_path_buf());
    };
    if let Ok(led) = led {
        led_before.retain(|(of, _)| *of != named);
        led_before.push((named, led.clone()));
        return led;
    }
    led_before
        .iter()
        .find(|(of, _)| *of == named)
        .map_or_else(|| file.to_path_buf(), |(_, led)| led.clone())
}

/// A name as it is written, from the root, wherever it leads.
fn written(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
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

/// A page as his ask knows it: where its name led as he asked, and the
/// name he asked by. An ask is a page's by either. Known by where the
/// name leads alone, an ask of a name its writer turned before he left
/// was looked for under the page the name led to then, found by nobody,
/// and stood for whichever set of the first page came next (a council,
/// 2026-12-10).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Asked {
    led: PathBuf,
    named: PathBuf,
}

impl Asked {
    /// The page `file` is now. It follows the name, so it is made before
    /// the asks are locked: the window and the reloader both wait on
    /// that lock, and a name may lead through a folder slow to answer.
    fn of(file: &Path) -> Self {
        Self {
            led: kept_by(file),
            named: written(file),
        }
    }

    /// Whether `other` is this page, by where either led or by its name.
    fn is(&self, other: &Self) -> bool {
        self.led == other.led || self.named == other.named
    }
}

/// His asks for pictures (:pictures) and what became of each that ended
/// with nothing asked for. One lock holds both, and each door takes it
/// once: an ask ends and its ending is kept in one step. Under a lock
/// each, the reloader could end an ask, the window find neither it nor
/// its ending as he left, and the ending be kept after, to be said
/// whenever he next came back (a council, 2026-12-10).
struct Asks {
    /// Each page he asked the pictures of, with the words his ask was
    /// for, until it is next set.
    standing: Vec<(Asked, String)>,
    /// Each page whose ask ended with nothing asked for, and why, until
    /// he is told.
    lapsed: Vec<(Asked, Lapse)>,
}

static ASKS: Mutex<Asks> = Mutex::new(Asks {
    standing: Vec::new(),
    lapsed: Vec::new(),
});

/// Does `what` with his asks, held for no longer; nothing where a
/// thread died holding them.
fn asks<T>(what: impl FnOnce(&mut Asks) -> T) -> Option<T> {
    ASKS.lock().ok().map(|mut asks| what(&mut asks))
}

impl Asks {
    /// Takes his ask of `page` for `words`, in place of any earlier ask
    /// of it and of any ending yet to be told: a new ask starts over.
    fn ask(&mut self, page: Asked, words: String) {
        self.taken(&page);
        self.standing.retain(|(of, _)| !of.is(&page));
        self.standing.push((page, words));
    }

    /// Gives whether he asked for the pictures of the `words` that
    /// `page` is set from. An ask of the page ends at this set either
    /// way: left to wait for a later one, it had a save fetch what its
    /// writer had added, no key pressed. One of other words is kept as
    /// lapsed, for him to be told.
    fn set_from(&mut self, page: &Asked, words: &str) -> bool {
        let (mut asked, mut other) = (false, false);
        self.standing.retain(|(of, shown)| {
            if !of.is(page) {
                return true;
            }
            asked |= shown == words;
            other |= shown != words;
            false
        });
        if other && !asked {
            self.lapse(page, Lapse::Changed);
        }
        asked
    }

    /// Ends his ask of `page` where no set will take it, as when another
    /// file is opened in its place. Left standing, it was taken by
    /// whichever set of the page came next, no key pressed then. Gives
    /// whether one stood.
    fn over(&mut self, page: &Asked) -> bool {
        let stood = self.standing.len();
        self.standing.retain(|(of, _)| !of.is(page));
        self.standing.len() < stood
    }

    /// Keeps `page` as one whose ask ended with nothing asked for, and
    /// why, in place of an earlier ending of it.
    fn lapse(&mut self, page: &Asked, why: Lapse) {
        self.lapsed.retain(|(of, _)| !of.is(page));
        self.lapsed.push((page.clone(), why));
    }

    /// Takes why an ask of `page` ended with nothing asked for.
    fn taken(&mut self, page: &Asked) -> Option<Lapse> {
        let mut why = None;
        self.lapsed.retain(|(of, lapse)| {
            let this = of.is(page);
            if this {
                why = Some(*lapse);
            }
            !this
        });
        why
    }
}

/// The words each page was set from as it shows, by where its file
/// leads: what an ask of it is for.
static SHOWN: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());
/// Where each page asked after led when its file was last there, by its
/// name as written (`kept_by`).
static NAMED: Mutex<Vec<(PathBuf, PathBuf)>> = Mutex::new(Vec::new());
/// The pictures he asked for, each with the page that named it as it was
/// set for his ask.
static ASKED_FOR: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());
/// The pages a waiting page's words led to, each by its name as written
/// and by where that led.
static LED_TO: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Keeps `one` in `kept`, once.
fn keep<T: PartialEq>(kept: &Mutex<Vec<T>>, one: T) {
    if let Ok(mut kept) = kept.lock()
        && !kept.contains(&one)
    {
        kept.push(one);
    }
}

/// Says the page `file` shows now, set from `words`. The window says it
/// as a page takes the screen, since only it knows what shows: a page
/// set since may still be drawing, from words he has not seen.
pub fn shows(file: &Path, words: &str) {
    let led = kept_by(file);
    if let Ok(mut shown) = SHOWN.lock() {
        shown.retain(|(of, _)| *of != led);
        shown.push((led, words.to_string()));
    }
}

/// Takes his ask for the pictures named in the words the page `file`
/// was set from as it shows, in place of any earlier ask of it. False
/// where none shows yet, so there is nothing his ask could be for.
pub fn ask_of(file: &Path) -> bool {
    let page = Asked::of(file);
    let words = SHOWN.lock().ok().and_then(|shown| {
        shown
            .iter()
            .find(|(of, _)| *of == page.led)
            .map(|(_, words)| words.clone())
    });
    let Some(words) = words else {
        return false;
    };
    asks(|asks| asks.ask(page, words)).is_some()
}

/// Ends his ask of the page `file` and gives whether one stood. A
/// case's door alone: it is how one asks whether an ask still stands,
/// and the window ends one only as he leaves (`left_said`).
#[cfg(test)]
pub fn ask_over(file: &Path) -> bool {
    let page = Asked::of(file);
    asks(|asks| asks.over(&page)).unwrap_or(false)
}

/// Ends his ask of the page `file` where the set it brought read no
/// words, and keeps why for him to be told: the reloader finds it, and
/// only the window speaks.
pub fn ask_unread(file: &Path) {
    let page = Asked::of(file);
    asks(|asks| {
        if asks.over(&page) {
            asks.lapse(&page, Lapse::Unread);
        }
    });
}

/// Takes why an ask of the page `file` ended with nothing asked for, if
/// one did since this was last taken or since his last ask of it: said
/// once, by whoever takes it.
pub fn take_lapse(file: &Path) -> Option<Lapse> {
    let page = Asked::of(file);
    asks(|asks| asks.taken(&page)).flatten()
}

/// What he is told as another file is opened in place of the page
/// `file`: that his ask of it, standing, ended there; or why one a set
/// ended already, kept for a page that never took the screen. Left
/// kept, that one was said whenever he next came back, of words long
/// gone (a council, 2026-12-10). Nothing where he asked for none.
pub fn left_said(file: &Path) -> Option<&'static str> {
    let page = Asked::of(file);
    asks(|asks| {
        if asks.over(&page) {
            // One standing had no ending kept: his ask let any go.
            return Some(LEFT);
        }
        asks.taken(&page).map(Lapse::left)
    })
    .flatten()
}

/// What he is told as a set of the page `file` fails, where an ask of
/// it ended with nothing asked for. Whatever ended it, the page could
/// not be read: asking again, as the line for changed words advises,
/// ends the same way while its sets fail.
pub fn unset_said(file: &Path) -> Option<&'static str> {
    take_lapse(file).map(|_| UNREAD)
}

/// Says the page `from` led to `file`, by a link or a name in its words:
/// where `from` waits or is a copy, `file` waits, whose ever folder it
/// lies in.
pub fn led_to(from: &Path, file: &Path) {
    let from = Page::of(from);
    if from.waits || from.copy {
        keep(&LED_TO, written(file));
        keep(&LED_TO, leads(file));
    }
}

/// Whether a waiting page's words led to `page`, a name as written or
/// where one leads.
fn was_led_to(page: &Path) -> bool {
    LED_TO
        .lock()
        .is_ok_and(|kept| kept.iter().any(|one| one == page))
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
