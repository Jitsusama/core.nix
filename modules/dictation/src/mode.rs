//! How what's said is typed, by the window it lands in. A shell takes a
//! command, which Whisper writes as a sentence ("Git status."), so there
//! it loses the capital and the full stop; everything else, pi's prompt
//! included, takes the words as Whisper writes them. No model is asked,
//! so nothing waits: Joel asked for no delayed voice. The window is
//! niri's focused one as the words are typed, asked over niri's socket in
//! about 2 ms, so it's where the words land, not where the chord went down.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use terminal_kit::environment::Environment;
use terminal_kit::ink;

/// What the focused window takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Sentences, as Whisper writes them.
    Prose,
    /// A command line: no capital to start, no full stop to end.
    Shell,
}

/// The terminals a shell runs in, by the app id niri knows them by.
const TERMINALS: &[&str] = &[
    "kitty",
    "foot",
    "Alacritty",
    "com.mitchellh.ghostty",
    "org.wezfurlong.wezterm",
];

/// The mode for a window with this app id and title. A pi session runs
/// in a terminal too, but its prompt takes sentences: its app id says so
/// when the harness opened it, and its title, π, when not. A portal
/// titles its terminal by `portal`, its mark, a space, and then what
/// the program it shows titled it, so a title is read from past those.
/// It's the reading the launcher makes of a terminal's title
/// (modules/quickshell/launcher/KeyLayers.js, `portalTitled`) and the
/// windows daemon makes of a window's (modules/windows/src/entries.rs,
/// `portal_titled`), which change with this one: only the mark at the
/// title's start counts, and with no mark given no title is a portal's.
pub fn mode(app_id: &str, title: &str, portal: &str) -> Mode {
    let shown = title
        .strip_prefix(portal)
        .filter(|_| !portal.is_empty())
        .and_then(|rest| rest.strip_prefix(' '))
        .unwrap_or(title);
    let pi = app_id.starts_with("pi-session.")
        || app_id.starts_with("pi-spawned.")
        || shown.starts_with('π');
    if !pi && TERMINALS.contains(&app_id) {
        Mode::Shell
    } else {
        Mode::Prose
    }
}

/// `text` as `mode` takes it.
pub fn shaped(text: &str, mode: Mode) -> String {
    let text = text.trim();
    match mode {
        Mode::Prose => text.to_owned(),
        Mode::Shell => {
            let text = text.strip_suffix(['.', '!', '?']).unwrap_or(text);
            let mut chars = text.chars();
            match (chars.next(), chars.clone().next()) {
                // A capital before a lower-case letter is a sentence's;
                // one before another capital is a name's, such as NIX_PATH.
                (Some(first), Some(second)) if first.is_uppercase() && second.is_lowercase() => {
                    first.to_lowercase().chain(chars).collect()
                }
                _ => text.to_owned(),
            }
        }
    }
}

/// The focused window's mode, or prose when niri can't be asked, since
/// words typed as heard are never worse than they were before modes.
pub fn focused() -> Mode {
    ask_niri().map_or(Mode::Prose, |reply| {
        from_reply(&reply, &portals_mark(&Environment::here()))
    })
}

/// The mark a portal opens its terminal's title with: the theme's, read
/// from the file the portal reads it from each time words are typed,
/// so a theme changed under the service is followed; none where no
/// theme says one, and then no title is read as a portal's.
fn portals_mark(environment: &Environment) -> String {
    ink::theme(environment)
        .and_then(|theme| {
            theme["marks"]["portal"]["glyph"]
                .as_str()
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

/// The mode niri's answer to `"FocusedWindow"` names, prose for no window.
fn from_reply(reply: &str, portal: &str) -> Mode {
    let reply: serde_json::Value = serde_json::from_str(reply).unwrap_or_default();
    let window = &reply["Ok"]["FocusedWindow"];
    mode(
        window["app_id"].as_str().unwrap_or_default(),
        window["title"].as_str().unwrap_or_default(),
        portal,
    )
}

fn ask_niri() -> Option<String> {
    let stream = UnixStream::connect(socket()?).ok()?;
    let wait = Some(Duration::from_millis(200));
    stream.set_read_timeout(wait).ok()?;
    stream.set_write_timeout(wait).ok()?;
    (&stream).write_all(b"\"FocusedWindow\"\n").ok()?;
    let mut reply = String::new();
    BufReader::new(&stream).read_line(&mut reply).ok()?;
    Some(reply)
}

/// niri's socket: the one the user manager was told of, or, since the
/// service can start from its own socket before niri says, the one niri
/// keeps in the runtime folder.
fn socket() -> Option<PathBuf> {
    if let Some(socket) = std::env::var_os("NIRI_SOCKET") {
        return Some(socket.into());
    }
    let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?);
    std::fs::read_dir(&runtime)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            let niris = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("niri."));
            niris
                && path
                    .extension()
                    .is_some_and(|extension| extension == "sock")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_takes_a_command_not_a_sentence() {
        assert_eq!(shaped(" Git status.", Mode::Shell), "git status");
        assert_eq!(shaped("Ls dash la?", Mode::Shell), "ls dash la");
    }

    #[test]
    fn a_shell_keeps_a_name_in_capitals() {
        assert_eq!(shaped("NIX_PATH is set.", Mode::Shell), "NIX_PATH is set");
        assert_eq!(shaped("I", Mode::Shell), "I");
    }

    #[test]
    fn prose_is_typed_as_heard() {
        assert_eq!(
            shaped(" Hello, this is a test.", Mode::Prose),
            "Hello, this is a test."
        );
    }

    /// A mark of the tests' own for the portal's, the house, so none is
    /// spelt here that the theme might change.
    const PORTAL: &str = "\u{2302}";

    #[test]
    fn pi_takes_sentences_though_it_runs_in_a_terminal() {
        let sessions = "pi-session.1794413231989";
        assert_eq!(mode(sessions, "π", PORTAL), Mode::Prose);
        assert_eq!(
            mode("pi-spawned.1794413365886", "π core.nix", PORTAL),
            Mode::Prose
        );
        assert_eq!(mode("kitty", "π", PORTAL), Mode::Prose);
    }

    #[test]
    fn a_terminal_takes_commands_and_anything_else_prose() {
        assert_eq!(mode("kitty", "~/src/core.nix", PORTAL), Mode::Shell);
        assert_eq!(mode("foot", "zsh", PORTAL), Mode::Shell);
        assert_eq!(mode("google-chrome", "Inbox", PORTAL), Mode::Prose);
        assert_eq!(mode("", "", PORTAL), Mode::Prose);
    }

    #[test]
    fn a_portal_takes_what_the_program_it_shows_takes() {
        let over_pi = format!("{PORTAL} π - Gate on a Room - core.nix");
        assert_eq!(mode("kitty", &over_pi, PORTAL), Mode::Prose);
        let over_a_shell = format!("{PORTAL} ~/src/core.nix");
        assert_eq!(mode("kitty", &over_a_shell, PORTAL), Mode::Shell);
        assert_eq!(mode("kitty", PORTAL, PORTAL), Mode::Shell);
        // Only the mark and its space open a portal's title, and only
        // the theme's mark is one.
        let run_on = format!("{PORTAL}π - Gate on a Room");
        assert_eq!(mode("kitty", &run_on, PORTAL), Mode::Shell);
        // Further on in a title the mark is a cell's own word.
        let within = format!("π - Gate {PORTAL} on a Room");
        assert_eq!(mode("kitty", &within, PORTAL), Mode::Prose);
        let after = format!("zsh {PORTAL} π - Gate on a Room");
        assert_eq!(mode("kitty", &after, PORTAL), Mode::Shell);
        // A portal titled by its cell's name alone, as one is whose
        // cell the node holds no title for, shows no program to go by.
        let named = format!("{PORTAL} Gate on a Room");
        assert_eq!(mode("kitty", &named, PORTAL), Mode::Shell);
    }

    #[test]
    fn with_no_mark_for_the_portal_every_title_is_read_as_it_was() {
        let over_pi = format!("{PORTAL} π - Gate on a Room - core.nix");
        assert_eq!(mode("kitty", &over_pi, ""), Mode::Shell);
        assert_eq!(mode("kitty", " π - Gate on a Room", ""), Mode::Shell);
        assert_eq!(mode("kitty", "π - Gate on a Room", ""), Mode::Prose);
        assert_eq!(mode("kitty", "~/src/core.nix", ""), Mode::Shell);
        assert_eq!(mode("google-chrome", "Inbox", ""), Mode::Prose);
    }

    /// A home whose theme's file says `theme`, or holds none.
    fn home(theme: Option<&str>) -> (tempfile::TempDir, Environment) {
        let config = tempfile::tempdir().expect("a folder of the test's own");
        if let Some(theme) = theme {
            let folder = config.path().join("jitsusama");
            std::fs::create_dir(&folder).expect("the theme's folder is made");
            std::fs::write(folder.join("theme.json"), theme).expect("the theme is written");
        }
        let at = config.path().to_str().expect("a path in words").to_owned();
        let environment = Environment::of([false; 3], &[("XDG_CONFIG_HOME", &at)]);
        (config, environment)
    }

    /// niri's answer for a kitty window titled so.
    fn kittys(title: &str) -> String {
        serde_json::json!({"Ok": {"FocusedWindow": {"id": 7, "title": title, "app_id": "kitty"}}})
            .to_string()
    }

    #[test]
    fn the_portal_s_mark_is_the_one_the_theme_s_file_says_now() {
        let themed = |mark: &str| {
            serde_json::json!({"marks": {"portal": {"glyph": mark, "console": "H"}}}).to_string()
        };
        let over_pi = kittys(&format!("{PORTAL} π - Gate on a Room - core.nix"));
        let (_kept, environment) = home(Some(&themed(PORTAL)));
        let mark = portals_mark(&environment);
        assert_eq!(mark, PORTAL);
        assert_eq!(from_reply(&over_pi, &mark), Mode::Prose);
        // A theme changed under a portal still open: its title opens
        // with a mark the file no longer says, and is read as it was
        // before portals were, a terminal's.
        let (_kept, environment) = home(Some(&themed("another")));
        assert_eq!(
            from_reply(&over_pi, &portals_mark(&environment)),
            Mode::Shell
        );
        // No theme, one that says no such mark, and one that isn't
        // JSON: no mark, and every title read as it was.
        for theme in [None, Some(r#"{"marks": {}}"#), Some("not json")] {
            let (_kept, environment) = home(theme);
            let mark = portals_mark(&environment);
            assert_eq!(mark, "", "{theme:?}");
            assert_eq!(from_reply(&over_pi, &mark), Mode::Shell);
            let pi = kittys("π - Gate on a Room - core.nix");
            assert_eq!(from_reply(&pi, &mark), Mode::Prose);
        }
    }

    #[test]
    fn niris_answer_names_the_window() {
        let kitty = r#"{"Ok":{"FocusedWindow":{"id":7,"title":"zsh","app_id":"kitty"}}}"#;
        assert_eq!(from_reply(kitty, PORTAL), Mode::Shell);
        let null = r#"{"Ok":{"FocusedWindow":null}}"#;
        assert_eq!(from_reply(null, PORTAL), Mode::Prose);
        assert_eq!(from_reply("not json", PORTAL), Mode::Prose);
    }
}
