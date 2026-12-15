//! A look at something on the web: an address there is the only
//! thing of a look's that names the same thing on every machine,
//! so it is what the desktop's opener is handed wherever the portal
//! runs. It is a word from outside all the same, and one that names
//! its host otherwise than plainly is said and never opened.
//!
//! A page of this machine's own sites is opened as one on the web
//! too, whichever machine its session is on, as his launcher opens
//! it (`LookCopies.js`): a session says "the page is on your
//! laptop" by pointing at it. Read as something on its cell's
//! machine, its look led to its cell and its session was told he
//! saw a page that never opened (15 December 2026).

use super::Kind;

/// What the address of every page of this machine's own sites
/// begins with (`modules/local-sites`), which serve on loopback
/// alone.
const SITES: &str = "http://sites.localhost:8484/";

/// Whether `letter` is one that hides or sets how text runs, or a
/// control: an address that holds one reads on his row otherwise
/// than the one his browser is sent (the launcher's `unseen`).
fn unseen(letter: char) -> bool {
    let hides = matches!(
        letter,
        '\u{ad}'
            | '\u{61c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}'
    );
    hides || letter.is_control()
}

/// Whether `target` is a page of this machine's own sites. It names
/// no account and holds no backslash, as a page on the web is held
/// to, nothing unseen, and its path holds no step with nothing in it: a browser may
/// ask for one as a path begun by two slashes, which the sites may
/// answer by sending it on to the host named after them. What
/// follows a question mark or a hash is no part of that path.
fn site(target: &str) -> bool {
    let Some(rest) = target.strip_prefix(SITES) else {
        return false;
    };
    let path = rest.split(['?', '#']).next().unwrap_or(rest);
    let odd = |letter: char| letter.is_whitespace() || unseen(letter) || "\\@".contains(letter);
    !rest.contains(odd) && !path.starts_with('/') && !path.contains("//")
}

/// Whether `target` is an address on the web, the only thing of a
/// look's that names the same thing on every machine.
fn web(target: &str) -> bool {
    let host = target
        .strip_prefix("https://")
        .map(|rest| rest.split('/').next());
    host.flatten().is_some_and(|host| !host.is_empty()) && !target.contains(char::is_whitespace)
}

/// Whether an address on the web is a pull request's: its fourth
/// step is `pull` and its fifth a number.
fn pull(target: &str) -> bool {
    let mut steps = target.split('/').skip(5);
    let numbered =
        |step: &str| !step.is_empty() && step.bytes().all(|digit| digit.is_ascii_digit());
    steps.next() == Some("pull") && steps.next().is_some_and(numbered)
}

/// What a look on the web is, where it says it is a page, a pull
/// request or nothing and its target is an address there: a pull
/// request where it says so or its address is one's. A page of
/// this machine's own sites is a page whatever its look says it
/// is, since pages are all they serve.
pub(super) fn on_the_web(said: &str, target: &str) -> Option<Kind> {
    if site(target) {
        return Some(Kind::Page);
    }
    let may = matches!(said, "pr" | "page" | "") && web(target);
    let kind = if said == "pr" || pull(target) {
        Kind::Pull
    } else {
        Kind::Page
    };
    may.then_some(kind)
}

/// Whether an address names its host plainly. A browser goes to
/// what follows an `@` in the host's place and takes what stands
/// before it as a name to sign in by, so `https://one@other/` reads
/// as one and opens the other; and some read a backslash as a
/// slash. No look a session lays in good faith holds either.
pub(super) fn plain(target: &str) -> bool {
    let rest = target.strip_prefix("https://").unwrap_or(target);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    !host.contains('@') && !target.contains('\\')
}

#[cfg(test)]
mod tests {
    use super::*;

    // His launcher opens a page of this machine's own sites in his
    // browser, whatever its session called it and whichever machine
    // the session is on. Read as anything else here, its look led
    // to its cell and was told seen with the page unopened.
    #[test]
    fn a_page_of_this_machines_own_sites_is_a_page_whatever_it_is_called() {
        let site = "http://sites.localhost:8484/tern/";
        for said in ["page", "", "pr", "file", "terminal"] {
            assert_eq!(on_the_web(said, site), Some(Kind::Page), "called {said:?}");
        }
        for page in [
            "http://sites.localhost:8484/",
            "http://sites.localhost:8484/tern/nest/pull/12",
            "http://sites.localhost:8484/tern/../nest/?by=//a#b//c",
        ] {
            assert_eq!(on_the_web("page", page), Some(Kind::Page), "{page}");
        }
    }

    // Only that host and port over a path with no step left empty,
    // which a browser may ask for as a path begun by two slashes
    // and the sites may answer by sending it on to another host;
    // and it names no account and holds no backslash, as a page on
    // the web is held to.
    #[test]
    fn an_address_that_only_looks_like_one_of_the_sites_is_no_page() {
        for (target, why) in [
            ("http://sites.localhost:8484", "no path"),
            ("http://sites.localhost:8485/tern/", "another port"),
            ("http://sites.localhost.example:8484/tern/", "another host"),
            ("http://tern.example/plan", "a page sent in the clear"),
            ("http://sites.localhost:8484//tern.example/", "two slashes"),
            ("http://sites.localhost:8484/tern//nest", "an empty step"),
            ("http://sites.localhost:8484/tern@nest", "an at"),
            ("http://sites.localhost:8484/tern?by=a@b", "an at later"),
            ("http://sites.localhost:8484/tern\\nest", "a backslash"),
            ("http://sites.localhost:8484/tern#a\\b", "a backslash later"),
            ("http://sites.localhost:8484/a b", "a space"),
            ("http://sites.localhost:8484/a\u{7}b", "a control"),
            ("http://sites.localhost:8484/a\u{feff}b", "a mark unseen"),
            ("http://sites.localhost:8484/a\u{202e}b", "words turned"),
            ("http://sites.localhost:8484/a\u{200b}b", "no width"),
            ("http://sites.localhost:8484/a\u{2060}b", "a joiner unseen"),
            ("http://sites.localhost:8484/a\u{ad}b", "a soft hyphen"),
            ("http://sites.localhost:8484/a\u{61c}b", "a mark that turns"),
        ] {
            assert_eq!(on_the_web("page", target), None, "{why}: {target:?}");
        }
    }
}
