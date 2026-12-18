//! Whose browser a page is in: the word this server keeps where no
//! command in a fence can read it, the cookie a browser proves itself
//! by, and the ticket a browser is handed that cookie for.
//!
//! Any process here that reaches the port can say any origin (door.rs),
//! so an origin alone would let a command in a fence ask whatever a page
//! may. A fence hides one folder from every command it runs, and the
//! server keeps a word there. A browser that says the word in its cookie
//! is the person's own, and only a page in such a browser may act.
//!
//! The word reaches a browser by a ticket. `local-sites prove`, which
//! the desktop runs outside any fence when a page follows the proving
//! link, lays a file in the same folder under a name it alone made, and
//! opens `/proven?ticket=` with that name in the person's browser. The
//! server takes a ticket once, within a minute of its laying, and sets
//! the cookie. Whoever asks for a proving never learns the ticket, so a
//! command that can reach the desktop's opener proves his browser and
//! nothing of its own.
//!
//! An unlock asks more than the cookie, since the server asks net as the
//! person's own program and net then opens the door for it: a browser
//! proven within the last minute, once. A ticket taken sets a second
//! cookie, kept a minute, and the server keeps that ticket as taken; an
//! unlock spends it, so the next asks a proving anew. A command driving
//! a browser that holds the word's cookie then unlocks nothing unless a
//! proving opens in the person's own browser, in front of him. Neither
//! cookie is carried out of his browser into one a session drives: the
//! harness copies no cookie for a page this machine serves
//! (harness/lib/core/web/cookies/this-machine.ts). The word kept before
//! that copy held them back may sit in a session's browser, so it is no longer
//! read: its file is removed and the word made anew under a name of its
//! own, which proves his browser again at the next map he opens.
//!
//! The folder is taken as it is found. The harness makes it before each
//! fence, so the server makes it only where it is missing, never removes
//! or renames it, writes every byte inside it, and refuses whatever
//! stands there that isn't a folder of this account's alone: a file or a
//! link a command laid at its name before any fence made it.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The cookie a proven browser says the word in.
pub const COOKIE: &str = "proven";

/// The cookie a browser proven within the last minute says its ticket
/// in, which an unlock spends.
pub const FRESHLY: &str = "proven-freshly";

/// What an unlock from a browser not proven within the last minute is
/// refused in, under its own code, `unproven`, so the page proves it.
pub const STALE: &str = "an unlock asks this browser proven within the last minute, once: \
     prove it again, then ask it again";

/// The link a page follows to have its browser proven: a scheme the
/// module gives the desktop, which runs `local-sites prove` for it.
pub const LINK: &str = "sites-prove:";

/// What a page in a browser not yet proven is refused in.
pub const UNPROVEN: &str = "this browser isn't proven as the person's, so it asks no act here: \
     open the map again, which proves it";

/// The file in the folder that holds the word.
const WORD: &str = "house-word";

/// The file that held the word before the harness kept proving cookies
/// out of the browsers sessions drive: a copy of that word may be out.
const FORMER: &str = "word";

/// What a ticket's file name begins with, the ticket following.
const TICKET: &str = "ticket-";

/// How long after its laying a ticket is taken.
const FRESH: Duration = Duration::from_secs(60);

/// How long a browser keeps the cookie, in seconds: 400 days, the most
/// a browser keeps one, so a browser is proven once and not once a day.
const KEPT: u64 = 400 * 24 * 60 * 60;

/// The letters of a word and of a ticket: 32 bytes of the kernel's own
/// chance, in hex.
const LETTERS: usize = 64;

/// The word this server keeps, and the folder it keeps it in.
#[derive(Debug)]
pub struct Proof {
    folder: PathBuf,
    word: String,
    /// The tickets taken in the last minute, with when, each spent by an
    /// unlock.
    taken: Mutex<Vec<(String, Instant)>>,
}

impl Proof {
    /// The proof kept in `folder`: its word as it was left there, or a
    /// new one where none was or what was left is no word.
    pub fn held(folder: &Path) -> Result<Self, String> {
        trusted(folder)?;
        // A word copied out of his browser would otherwise act on the
        // house for the cookie's 400 days, with no browser at all.
        let _ = fs::remove_file(folder.join(FORMER));
        let word = if let Some(word) = word_in(folder) {
            word
        } else {
            let word = chance()?;
            lay(folder, WORD, &word)?;
            word
        };
        Ok(Self {
            folder: folder.to_owned(),
            word,
            taken: Mutex::default(),
        })
    }

    /// Whether a request's `Cookie` header says the word.
    pub fn proven(&self, cookies: Option<&str>) -> bool {
        let said = cookies.into_iter().flat_map(|all| all.split(';'));
        said.filter_map(|one| one.trim().strip_prefix(COOKIE)?.strip_prefix('='))
            .any(|word| alike(word, &self.word))
    }

    /// Takes `ticket`, once: whether a prover laid it within the last
    /// minute. A ticket found is removed whether or not it was fresh,
    /// and one that can't be removed isn't taken, so none is taken twice.
    pub fn takes(&self, ticket: &str) -> bool {
        if !lettered(ticket) {
            return false;
        }
        let file = self.folder.join(format!("{TICKET}{ticket}"));
        let Ok(about) = fs::symlink_metadata(&file) else {
            return false;
        };
        let fresh = about.is_file()
            && about
                .modified()
                .ok()
                .and_then(|laid| laid.elapsed().ok())
                .is_some_and(|since| since <= FRESH);
        let taken = fs::remove_file(&file).is_ok() && fresh;
        if taken {
            let mut kept = self.taken.lock().unwrap_or_else(PoisonError::into_inner);
            kept.retain(|(_, when)| when.elapsed() <= FRESH);
            kept.push((ticket.to_owned(), Instant::now()));
        }
        taken
    }

    /// The ticket a request's `Cookie` header says it was proven by
    /// freshly, where it says one of a ticket's shape.
    pub fn freshly(cookies: Option<&str>) -> Option<String> {
        let said = cookies.into_iter().flat_map(|all| all.split(';'));
        let mut freshly =
            said.filter_map(|one| one.trim().strip_prefix(FRESHLY)?.strip_prefix('='));
        freshly.find(|ticket| lettered(ticket)).map(str::to_owned)
    }

    /// Spends `ticket` on an unlock: whether it was taken within the last
    /// minute and not spent since.
    pub fn spends(&self, ticket: &str) -> bool {
        let mut kept = self.taken.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|(_, when)| when.elapsed() <= FRESH);
        let found = kept.iter().position(|(taken, _)| alike(taken, ticket));
        found.map(|at| kept.swap_remove(at)).is_some()
    }

    /// The `Set-Cookie` a browser just proven by `ticket` says so by, for
    /// a minute, kept as the word's cookie is.
    pub fn fresh_cookie(ticket: &str) -> String {
        let minute = FRESH.as_secs();
        format!("{FRESHLY}={ticket}; Max-Age={minute}; Path=/; HttpOnly; SameSite=Strict")
    }

    /// The `Set-Cookie` a browser is proven by: the word, for this name
    /// alone, kept from every script and sent with no request another
    /// site began.
    pub fn cookie(&self) -> String {
        format!(
            "{COOKIE}={}; Max-Age={KEPT}; Path=/; HttpOnly; SameSite=Strict",
            self.word
        )
    }
}

/// Lays a ticket in `folder` and gives it: the prover's half, run
/// outside any fence. Tickets left past their minute go as it does.
pub fn ticket(folder: &Path) -> Result<String, String> {
    trusted(folder)?;
    let left = fs::read_dir(folder).map_err(|why| unreadable(folder, &why))?;
    for entry in left.flatten() {
        let stale = entry.file_name().to_string_lossy().starts_with(TICKET)
            && entry
                .metadata()
                .ok()
                .and_then(|about| about.modified().ok())
                .and_then(|laid| laid.elapsed().ok())
                .is_some_and(|since| since > FRESH);
        if stale {
            // One that stays is refused as stale when it is shown.
            let _ = fs::remove_file(entry.path());
        }
    }
    let ticket = chance()?;
    let file = folder.join(format!("{TICKET}{ticket}"));
    let made = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file);
    made.map(|_| ticket)
        .map_err(|why| format!("no ticket could be laid in {}: {why}", folder.display()))
}

/// Holds `folder` to a folder of this account's alone, making it where
/// nothing stands at its name.
fn trusted(folder: &Path) -> Result<(), String> {
    if fs::symlink_metadata(folder).is_err() {
        let made = DirBuilder::new().mode(0o700).create(folder);
        made.map_err(|why| format!("{} couldn't be made: {why}", folder.display()))?;
    }
    let about = fs::symlink_metadata(folder).map_err(|why| unreadable(folder, &why))?;
    if !about.is_dir() {
        return Err(format!(
            "{} isn't a folder, so no word is kept there",
            folder.display()
        ));
    }
    if about.permissions().mode() & 0o077 != 0 {
        return Err(format!(
            "{} is open to other accounts, so no word is kept there",
            folder.display()
        ));
    }
    Ok(())
}

/// The word `folder` holds, where its file is a plain one that holds one.
fn word_in(folder: &Path) -> Option<String> {
    let file = folder.join(WORD);
    let plain = fs::symlink_metadata(&file).is_ok_and(|about| about.is_file());
    // No file there holds no word yet, and one that can't be read is
    // written over by the word made next, or that write says why not.
    let held = fs::read_to_string(file).ok().filter(|_| plain)?;
    let word = held.trim();
    lettered(word).then(|| word.to_owned())
}

/// Writes `text` as `name` in `folder`, under a new name first and then
/// its own, so no reader finds half of it and nothing is written beside
/// the folder.
fn lay(folder: &Path, name: &str, text: &str) -> Result<(), String> {
    let new = folder.join(format!("{name}.new"));
    let unwritten = |why: std::io::Error| format!("{} couldn't be written: {why}", new.display());
    // What stands at the new name is another start's half, or a link a
    // command laid: it goes first, so the write makes its own file.
    let _ = fs::remove_file(&new);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .map_err(unwritten)?;
    file.write_all(text.as_bytes()).map_err(unwritten)?;
    file.sync_all().map_err(unwritten)?;
    fs::rename(&new, folder.join(name)).map_err(unwritten)
}

/// Sixty-four letters of hex from the kernel's own chance.
fn chance() -> Result<String, String> {
    let mut bytes = [0_u8; LETTERS / 2];
    let read = fs::File::open("/dev/urandom").and_then(|mut source| source.read_exact(&mut bytes));
    read.map_err(|why| format!("the kernel gave no chance to make a word of: {why}"))?;
    let letter = |half: u8| char::from(b"0123456789abcdef"[usize::from(half)]);
    let letters = bytes
        .iter()
        .flat_map(|byte| [letter(byte >> 4), letter(byte & 0x0f)]);
    Ok(letters.collect())
}

/// Whether `said` is shaped as a word or a ticket is: its letters, each
/// a small hex one, so it names no other file in the folder.
fn lettered(said: &str) -> bool {
    said.len() == LETTERS
        && said
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `said` is `word`, told in a time that doesn't say how much
/// of it was right.
fn alike(said: &str, word: &str) -> bool {
    let differing = said.bytes().zip(word.bytes());
    said.len() == word.len() && differing.fold(0, |all, (one, other)| all | (one ^ other)) == 0
}

/// What is said of a folder that can't be read.
fn unreadable(folder: &Path, why: &std::io::Error) -> String {
    format!("{} couldn't be read: {why}", folder.display())
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::time::SystemTime;

    use super::*;

    /// A folder of this case's own, empty, as the harness leaves one.
    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("local-sites-proof-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .expect("a folder");
        folder
    }

    /// The cookie header a browser proven by `proof` sends.
    fn sent(proof: &Proof) -> String {
        let set = proof.cookie();
        let pair = set.split(';').next().expect("the cookie's pair");
        format!("theme=dark; {pair}")
    }

    #[test]
    fn a_word_is_made_once_and_kept_from_start_to_start() {
        let folder = folder("kept");
        let first = Proof::held(&folder).expect("a first start");
        let second = Proof::held(&folder).expect("a second start");
        assert!(lettered(&first.word), "the word is no word: {}", first.word);
        assert_eq!(first.word, second.word, "a start made the word anew");
        let left: Vec<_> = fs::read_dir(&folder)
            .expect("the folder")
            .flatten()
            .collect();
        assert_eq!(left.len(), 1, "more than the word is left there: {left:?}");
    }

    #[test]
    fn a_word_kept_before_cookies_were_held_back_proves_nothing() {
        let folder = folder("former");
        let former = "a".repeat(LETTERS);
        fs::write(folder.join(FORMER), &former).expect("a word kept before");
        let proof = Proof::held(&folder).expect("a start");
        assert_ne!(proof.word, former, "the word kept before was kept");
        let said = format!("proven={former}");
        assert!(!proof.proven(Some(&said)), "the word kept before proved");
        assert!(
            !folder.join(FORMER).exists(),
            "the word kept before is left"
        );
    }

    #[test]
    fn a_word_that_is_none_is_made_anew() {
        let folder = folder("anew");
        fs::write(folder.join(WORD), "guessed").expect("a word laid by another");
        let proof = Proof::held(&folder).expect("a start");
        assert!(lettered(&proof.word), "what was left was kept as the word");
        assert!(!proof.proven(Some("proven=guessed")), "a guess proved");
    }

    #[test]
    fn a_browser_is_proven_only_by_the_word_in_its_cookie() {
        let proof = Proof::held(&folder("cookie")).expect("a start");
        assert!(proof.proven(Some(&sent(&proof))), "the word didn't prove");
        let wrong = "0".repeat(LETTERS);
        for cookies in [
            None,
            Some(""),
            Some("theme=dark"),
            Some("proven="),
            Some(&*format!("proven={wrong}")),
            Some(&*format!("unproven={}", proof.word)),
        ] {
            assert!(!proof.proven(cookies), "{cookies:?} proved a browser");
        }
    }

    #[test]
    fn the_cookie_is_kept_400_days_from_scripts_and_other_sites() {
        let proof = Proof::held(&folder("lasts")).expect("a start");
        let cookie = proof.cookie();
        for part in ["Max-Age=34560000", "Path=/", "HttpOnly", "SameSite=Strict"] {
            assert!(cookie.contains(part), "{cookie} doesn't say {part}");
        }
        assert!(
            !cookie.contains("Domain"),
            "{cookie} is for more than its name"
        );
    }

    #[test]
    fn a_ticket_is_taken_once() {
        let folder = folder("once");
        let proof = Proof::held(&folder).expect("a start");
        let ticket = ticket(&folder).expect("a ticket");
        assert!(proof.takes(&ticket), "a fresh ticket wasn't taken");
        assert!(!proof.takes(&ticket), "a ticket was taken twice");
    }

    #[test]
    fn a_ticket_taken_is_spent_by_one_unlock_alone() {
        let folder = folder("spent");
        let proof = Proof::held(&folder).expect("a start");
        let ticket = ticket(&folder).expect("a ticket");
        assert!(!proof.spends(&ticket), "a ticket never taken was spent");
        assert!(proof.takes(&ticket), "a fresh ticket wasn't taken");
        let set = Proof::fresh_cookie(&ticket);
        let pair = set.split(';').next().expect("the cookie's pair");
        let said = Proof::freshly(Some(&format!("{}; {pair}", sent(&proof))));
        assert_eq!(
            said.as_deref(),
            Some(&*ticket),
            "the fresh cookie wasn't read"
        );
        assert!(proof.spends(&ticket), "a ticket just taken wasn't spent");
        assert!(!proof.spends(&ticket), "a ticket was spent twice");
        for part in ["Max-Age=60", "Path=/", "HttpOnly", "SameSite=Strict"] {
            assert!(set.contains(part), "{set} doesn't say {part}");
        }
    }

    #[test]
    fn a_ticket_taken_past_its_minute_is_spent_by_no_unlock() {
        let folder = folder("aged");
        let proof = Proof::held(&folder).expect("a start");
        let ticket = ticket(&folder).expect("a ticket");
        assert!(proof.takes(&ticket), "a fresh ticket wasn't taken");
        let mut kept = proof.taken.lock().unwrap_or_else(PoisonError::into_inner);
        let long_since = Instant::now().checked_sub(2 * FRESH);
        kept[0].1 = long_since.expect("a machine up two minutes");
        drop(kept);
        assert!(!proof.spends(&ticket), "a proving past its minute unlocked");
        assert_eq!(
            Proof::freshly(Some("proven-freshly=guess")),
            None,
            "a guess was read"
        );
    }

    #[test]
    fn a_ticket_past_its_minute_is_refused_and_goes() {
        let folder = folder("stale");
        let proof = Proof::held(&folder).expect("a start");
        let ticket = ticket(&folder).expect("a ticket");
        let file = folder.join(format!("{TICKET}{ticket}"));
        let long_since = SystemTime::now() - 2 * FRESH;
        let laid = fs::File::options().write(true).open(&file);
        laid.and_then(|laid| laid.set_modified(long_since))
            .expect("the ticket aged");
        assert!(!proof.takes(&ticket), "a stale ticket was taken");
        assert!(!file.exists(), "a stale ticket shown was left there");
    }

    #[test]
    fn nothing_but_a_ticket_a_prover_laid_is_taken() {
        let folder = folder("shaped");
        let proof = Proof::held(&folder).expect("a start");
        fs::write(folder.join("ticket-guess"), "").expect("a file a ticket might name");
        for said in ["", "guess", "../word", &*"G".repeat(LETTERS), &*proof.word] {
            assert!(!proof.takes(said), "{said:?} was taken as a ticket");
        }
        assert!(folder.join(WORD).exists(), "the word went with a ticket");
    }

    #[test]
    fn a_prover_takes_away_the_tickets_left_past_their_minute() {
        let folder = folder("swept");
        let old = folder.join(format!("{TICKET}{}", "a".repeat(LETTERS)));
        let laid = fs::File::create(&old);
        laid.and_then(|laid| laid.set_modified(SystemTime::now() - 2 * FRESH))
            .expect("an old ticket");
        ticket(&folder).expect("a ticket");
        assert!(!old.exists(), "a ticket left past its minute stayed");
    }

    #[test]
    fn what_stands_there_and_is_no_folder_of_his_alone_is_refused() {
        let folder = folder("refused");
        let file = folder.join("a-file");
        fs::write(&file, "").expect("a file");
        let link = folder.join("a-link");
        symlink(&folder, &link).expect("a link");
        let open = folder.join("open");
        DirBuilder::new()
            .mode(0o755)
            .create(&open)
            .expect("a folder");
        for (stands, says) in [
            (&file, "isn't a folder"),
            (&link, "isn't a folder"),
            (&open, "open to other accounts"),
        ] {
            let refused = Proof::held(stands).expect_err("a word was kept there");
            assert!(refused.contains(says), "{refused} doesn't say {says}");
            let unlaid = ticket(stands).expect_err("a ticket was laid there");
            assert!(unlaid.contains(says), "{unlaid} doesn't say {says}");
        }
    }

    #[test]
    fn a_folder_that_is_missing_is_made_for_his_account_alone() {
        let folder = folder("made").join("word");
        Proof::held(&folder).expect("a start");
        let mode = fs::metadata(&folder)
            .expect("the folder")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700, "the folder made is open: {mode:o}");
    }
}
