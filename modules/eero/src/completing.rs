//! The names Tab offers where eero's help can only say `<name>`. The
//! terminal kit completes eero's words from its tree (commands.rs), as
//! it does any command's, and asks here for what the tree can't spell:
//! the nodes, devices and profiles the record holds now, each by the
//! name its view finds it by (views/names.rs). The old `eero watch`
//! takes a view's words, so its first is a view and, after a collection,
//! one of that collection's names.

use terminal_kit::{Asked, Help};

use crate::commands;
use crate::live;
use crate::model::HomeNetwork;
use crate::views::names::{self, Named};

/// The names eero knows where the line stands, read from the record the
/// daemon keeps, or none where there's no record to read: Tab then
/// offers nothing, and the line entered says why.
pub fn names(asked: &Asked) -> Vec<Named> {
    let record = || live::file().and_then(|file| live::read(&file)).ok();
    known(&commands::help(), asked, record)
}

/// The same, of a record read only where a name of it is wanted.
fn known(root: &Help, asked: &Asked, record: impl FnOnce() -> Option<HomeNetwork>) -> Vec<Named> {
    let path: Vec<&str> = asked.path.iter().map(String::as_str).collect();
    let given: Vec<&str> = asked.given.iter().map(String::as_str).collect();
    let held = |collection: &str| {
        let of: fn(&HomeNetwork) -> Vec<Named> = match collection {
            "nodes" => names::nodes,
            "devices" => names::devices,
            "profiles" => names::profiles,
            _ => return Vec::new(),
        };
        record().map_or_else(Vec::new, |model| names::on_a_line(of(&model)))
    };
    match (path.as_slice(), given.as_slice()) {
        (["watch"], []) => watched(root),
        (["watch"], [view]) => held(collection(root, view)),
        ([collection], []) => held(collection),
        _ => Vec::new(),
    }
}

/// The views a watch may draw: each listed command that takes `--watch`.
fn watched(root: &Help) -> Vec<Named> {
    let watches = |sub: &&Help| sub.listed && sub.options.iter().any(|flag| flag.name == "--watch");
    root.subs
        .iter()
        .filter(watches)
        .map(|sub| (sub.name.clone(), sub.about.clone()))
        .collect()
}

/// The collection a word names, by its name or its singular, or the
/// word itself where it names none.
fn collection<'a>(root: &'a Help, word: &'a str) -> &'a str {
    root.subs
        .iter()
        .find(|sub| sub.aliases.iter().any(|alias| alias == word))
        .map_or(word, |sub| sub.name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::golden::MODEL;

    /// The names offered after the words of `path`, a level's own names
    /// among them after a bar, over the golden record.
    fn offered(line: &str) -> Vec<String> {
        let (path, given) = line.split_once('|').unwrap_or((line, ""));
        let words = |words: &str| words.split_whitespace().map(str::to_owned).collect();
        let asked = Asked {
            path: words(path),
            argument: "<name>".to_owned(),
            given: words(given),
            within: std::time::Duration::from_secs(1),
        };
        let record = || serde_json::from_str(MODEL).ok();
        let named = known(&commands::help(), &asked, record);
        named.into_iter().map(|(name, _)| name).collect()
    }

    #[test]
    fn after_a_collection_the_names_the_record_holds_of_it_are_offered() {
        assert_eq!(offered("nodes"), ["Hall", "Study", "Den"]);
        for (collection, name) in [("devices", "tablet 1"), ("profiles", "profile 1")] {
            let names = offered(collection);
            assert!(names.iter().any(|held| held == name), "{name}: {names:?}");
        }
    }

    #[test]
    fn no_name_is_offered_where_eero_knows_none() {
        for line in ["nodes|Study", "sign-in", "devices reserve", "nodes devices"] {
            assert_eq!(offered(line), [""; 0], "eero {line}");
        }
    }

    #[test]
    fn the_old_watch_is_offered_a_view_and_then_a_collections_names() {
        let views = offered("watch");
        for view in ["status", "nodes", "devices", "profiles", "events"] {
            assert!(views.iter().any(|word| word == view), "{view}: {views:?}");
        }
        for other in ["sign-in", "daemon", "completion", "node", "watch"] {
            assert!(
                !views.iter().any(|word| word == other),
                "{other}: {views:?}"
            );
        }
        assert_eq!(offered("watch|nodes"), ["Hall", "Study", "Den"]);
        assert_eq!(offered("watch|node"), offered("nodes"), "by its singular");
        assert_eq!(offered("watch|status"), [""; 0]);
        assert_eq!(offered("watch|nodes Study"), [""; 0]);
    }

    #[test]
    fn the_record_is_read_only_where_a_name_of_it_is_wanted() {
        let asked = |path: &str| Asked {
            path: vec![path.to_owned()],
            argument: "<name>".to_owned(),
            given: Vec::new(),
            within: std::time::Duration::from_secs(1),
        };
        let unread = || panic!("the record was read for no name");
        let views = known(&commands::help(), &asked("watch"), unread);
        assert_eq!(views[0].0, "status", "a view is no name of the record's");
        assert_eq!(known(&commands::help(), &asked("sign-in"), unread), []);
        // With no record to read nothing is offered, and nothing fails.
        assert_eq!(known(&commands::help(), &asked("nodes"), || None), []);
    }

    #[test]
    fn the_kit_completes_eeros_words_from_its_tree() {
        // Each line Tab is asked about, and the words the kit answers
        // from the tree alone. Where a name goes it asks eero, which
        // reads the record: tests/tab.rs holds that, run as the binary
        // over one.
        let help = commands::help();
        let tabbed = |line: &str| -> Vec<String> {
            let mut args = vec!["__complete".to_owned(), "--".to_owned()];
            args.extend(line.split(' ').map(str::to_owned));
            let environment = terminal_kit::Environment::of([false; 3], &[]);
            let ending = terminal_kit::run(&help, "1.0", &environment, args, |_| Ok(()));
            assert_eq!(ending.exit, terminal_kit::Exit::Done, "{}", ending.stderr);
            let word = |line: &str| line.split('\t').next().unwrap_or_default().to_owned();
            ending.stdout.lines().map(word).collect()
        };
        let bare = tabbed("");
        for listed in [
            "status",
            "nodes",
            "devices",
            "profiles",
            "radios",
            "internet",
            "completion",
        ] {
            assert!(bare.iter().any(|word| word == listed), "{listed}: {bare:?}");
        }
        for old in ["node", "device", "sqm", "speedtest", "watch", "names"] {
            assert!(!bare.iter().any(|word| word == old), "{old}: {bare:?}");
        }
        assert_eq!(tabbed("nodes Study "), ["devices", "radios"]);
        assert_eq!(tabbed("node Study "), ["devices", "radios"]);
        assert_eq!(tabbed("profiles Kids --json "), ["devices"]);
        assert_eq!(tabbed("devices Pixel "), ["reserve", "unreserve"]);
        assert_eq!(tabbed("internet "), ["sqm"]);
        assert_eq!(tabbed("internet sqm "), ["on", "off"]);
        assert_eq!(tabbed("sqm "), ["on", "off"], "the old sqm still completes");
        assert_eq!(tabbed("speeds "), ["run"]);
        for line in ["devises ", "internet sqm on ", "nodes Study devices "] {
            assert_eq!(tabbed(line), [""; 0], "eero {line}");
        }
    }
}
