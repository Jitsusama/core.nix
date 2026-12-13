//! The walk of a machine's own rows at its edges, and the rows the build
//! judges too: each row the build refuses as under a cache refuses every
//! ask here, and each it passes refuses none; what no ask mends is said
//! before what another tree mends; a row under an ask's history is its
//! command's to move as one in its tree is; and the walk's own bounds,
//! a cache that is itself a link, a step through a file and forty links.

use std::os::unix::fs::symlink;
use std::path::Path;

use super::steered::{asked_from, movable, of_row, unread};
use super::{LISTED, beside, found, holds, released, released_beside, row_keys};
use crate::common::Running;

/// The rows the build's check judges too, which reads the same file
/// (checks.nix), by their kind: `fine`, `wrong` or `cached`.
fn judged(kind: &str) -> Vec<String> {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../hidden-rows.json"))
        .expect("the judged rows are no JSON");
    rows[kind]
        .as_array()
        .unwrap_or_else(|| panic!("the judged rows hold no list of {kind} rows"))
        .iter()
        .map(|row| row.as_str().expect("a judged row is no text").to_owned())
        .collect()
}

/// Has the daemon answer once, which it does only past its start. It
/// is started with no wait for it, so a case that lays a place and
/// then reads the journal for what the start said of its rows, or for
/// what a release said after, raced the start: what is laid after this
/// is laid after the start's line.
fn past_its_start(running: &Running) {
    row_keys(&mut running.client());
}

/// The caches every released command writes, as the home names them.
const WRITTEN: [&str; 3] = [".cache", ".npm/_cacache", ".npm/_logs"];

/// Makes each cache a command writes a folder in `home`.
fn written_in(home: &Path) {
    for cache in WRITTEN {
        std::fs::create_dir_all(home.join(cache)).unwrap();
    }
}

#[test]
fn a_row_the_build_refuses_as_under_a_cache_refuses_every_ask_here() {
    // The build judges a row by its name and the daemon by what is
    // there. Held to one file of rows, the build passes for a cache
    // nothing the daemon refuses where each cache is a folder, as
    // `written_in` makes them here, so no switch carries a row that
    // turns every ask off. The other way they part, and are meant to:
    // where a cache is a link or isn't there the daemon hides a row
    // the build refuses by its name (the link case below, and
    // home.nix's option text).
    for (at, row) in judged("cached").iter().enumerate() {
        let test = format!("asks-walked-cached-{at}");
        let running = Running::releasing_hiding(&test, &[LISTED], &[row.as_str()]);
        let home = running.folder.join("home");
        written_in(&home);
        let cache = WRITTEN
            .iter()
            .find(|cache| row.starts_with(&format!("{cache}/")))
            .unwrap_or_else(|| panic!("the row {row:?} lies under no cache named here"));
        let cache = std::fs::canonicalize(home.join(cache)).unwrap();
        let answered = asked_from(
            &running,
            &beside(&running),
            "9123456789abcdef0123456789abcdef",
        );
        assert_eq!(
            (answered["state"].as_str(), answered["why"].as_str()),
            (Some("refused"), Some(movable(row, &cache).as_str())),
            "the answer over {row:?}, which the build refuses: {answered}"
        );
    }
}

#[test]
fn the_rows_the_build_passes_refuse_no_ask_here() {
    // A cache named whole is no row under one: it is read from the home,
    // which no command writes, and made empty as any folder is. Each
    // row's place is laid, a folder where the row ends in a stroke or
    // names a cache and a file otherwise: with none there, a row beside
    // a cache (`.cachet/token`) ended at its first entry and was never
    // held against the cache, so a daemon that told a cache by the
    // opening of a name passed here (a council, 2026-12-13).
    let fine = judged("fine");
    let rows: Vec<&str> = fine.iter().map(String::as_str).collect();
    let running = Running::releasing_hiding("asks-walked-fine", &[LISTED], &rows);
    let home = running.folder.join("home");
    written_in(&home);
    past_its_start(&running);
    let named = |row: &str| row.trim_end_matches('/').to_owned();
    let folder = |row: &str| row.ends_with('/') || WRITTEN.contains(&named(row).as_str());
    for row in &fine {
        let place = home.join(named(row));
        if folder(row) {
            std::fs::create_dir_all(&place).unwrap();
        } else {
            std::fs::create_dir_all(place.parent().unwrap()).unwrap();
            std::fs::write(&place, "a token").unwrap();
        }
    }
    let args = released_beside(&running, "9223456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(home).unwrap();
    let null = Path::new("/dev/null");
    for row in &fine {
        let place = home.join(named(row));
        // A row inside a folder another row makes empty is hidden by
        // that folder, and given no mount of its own.
        let emptied = fine
            .iter()
            .any(|other| folder(other) && named(row).starts_with(&format!("{}/", named(other))));
        if folder(row) {
            let run = [
                Path::new("--tmpfs"),
                &place,
                Path::new("--remount-ro"),
                &place,
            ];
            assert!(
                found(&args, &run).is_some(),
                "the folder the row {row:?} names wasn't made empty: {args:?}"
            );
        } else {
            assert_eq!(
                found(&args, &[Path::new("--ro-bind"), null, &place]).is_some(),
                !emptied,
                "whether the file the row {row:?} names was read as empty by a mount of its \
                 own, which it is but inside a folder made empty: {args:?}"
            );
        }
    }
    let logged = running.logged();
    assert!(
        logged
            .lines()
            .rfind(|line| line.contains("s rows") && line.contains("that is there"))
            .is_some_and(|line| line.contains("names something that is there again")),
        "the journal's last line on rows that name nothing doesn't say each names something \
         once every row's place was laid: {logged}"
    );
}

#[test]
fn what_no_ask_mends_is_said_before_what_another_tree_mends() {
    // An ask sent to another tree by a row in its own was refused there
    // too, over a later row under a cache or one that can't be read; so
    // was one made from a tree that holds the cache, which the walk met
    // first (a council, 2026-12-13).
    let within = ".work/inner/token";
    let cached = ".cache/tool/token";
    let running = Running::releasing_hiding("asks-walked-first", &[LISTED], &[within, cached]);
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".work/inner")).unwrap();
    let cache = std::fs::canonicalize(home.join(".cache")).unwrap();
    for (tree, id) in [
        (home.join(".work"), "9323456789abcdef0123456789abcdef"),
        (running.folder.clone(), "9423456789abcdef0123456789abcdef"),
    ] {
        let answered = asked_from(&running, &tree, id);
        assert_eq!(
            (answered["state"].as_str(), answered["why"].as_str()),
            (Some("refused"), Some(movable(cached, &cache).as_str())),
            "the answer to an ask made from {}: {answered}",
            tree.display()
        );
    }
    let looped = ".own-loop/token";
    let running = Running::releasing_hiding("asks-walked-unread", &[LISTED], &[within, looped]);
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".work/inner")).unwrap();
    symlink(".own-loop", home.join(".own-loop")).unwrap();
    let answered = asked_from(
        &running,
        &home.join(".work"),
        "9523456789abcdef0123456789abcdef",
    );
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (
            Some("refused"),
            Some(unread(looped, "more than 40 links on the way").as_str())
        ),
        "the answer to an ask made from a row's tree, beside a row that can't be read: \
         {answered}"
    );
}

#[test]
fn a_row_under_an_asks_history_refuses_that_ask_alone() {
    // A command made from a folder of a repository writes the
    // repository's objects, refs and logs, which lie outside its tree:
    // a row there is its to move as one in its tree is.
    let row = "src/repo/.git/objects/token";
    let running = Running::releasing_hiding("asks-walked-history", &[LISTED], &[row]);
    let home = running.folder.join("home");
    let git = home.join("src/repo/.git");
    for folder in ["objects", "refs", "hooks"] {
        std::fs::create_dir_all(git.join(folder)).unwrap();
    }
    std::fs::write(git.join("config"), "").unwrap();
    std::fs::write(git.join("objects/token"), "a token").unwrap();
    std::fs::create_dir_all(home.join("src/repo/part")).unwrap();
    let home = std::fs::canonicalize(home).unwrap();
    let answered = asked_from(
        &running,
        &home.join("src/repo/part"),
        "9623456789abcdef0123456789abcdef",
    );
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (
            Some("refused"),
            Some(
                format!(
                    "{} lies under {}, which this ask's command would write, so it could move \
                     it from under its name; ask from a tree whose command wouldn't write there",
                    of_row(row),
                    home.join("src/repo/.git/objects").display()
                )
                .as_str()
            )
        ),
        "the answer to an ask made from a folder of the repository the row is in: {answered}"
    );
    assert!(!released(&running), "the manager was asked to release");
    let args = released_beside(&running, "9723456789abcdef0123456789abcdef");
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            Path::new("/dev/null"),
            &home.join(row),
        ],
    );
}

#[test]
fn a_row_under_a_cache_that_is_a_link_is_hidden_where_it_leads() {
    // A ~/.cache that is a link is bound nowhere, so no command writes
    // it: a row under it is walked through the link and hidden there,
    // and refused for nothing.
    let row = ".cache/tool/token";
    let running = Running::releasing_hiding("asks-walked-linked-cache", &[LISTED], &[row]);
    let home = running.folder.join("home");
    let kept = running.folder.join("kept-cache");
    std::fs::create_dir_all(kept.join("tool")).unwrap();
    std::fs::write(kept.join("tool/token"), "a token").unwrap();
    std::fs::remove_dir_all(home.join(".cache")).unwrap();
    symlink(&kept, home.join(".cache")).unwrap();
    let args = released_beside(&running, "9823456789abcdef0123456789abcdef");
    let kept = std::fs::canonicalize(kept).unwrap();
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            Path::new("/dev/null"),
            &kept.join("tool/token"),
        ],
    );
    let home = std::fs::canonicalize(running.folder.join("home")).unwrap();
    for cache in [home.join(".cache"), kept] {
        assert!(
            found(&args, &[Path::new("--bind"), &cache]).is_none(),
            "a cache that is a link was bound writable at {}: {args:?}",
            cache.display()
        );
    }
}

#[test]
fn a_row_that_steps_through_a_file_names_nothing_and_refuses_no_ask() {
    // A step through what is no folder leads nowhere, as a step to what
    // isn't there does: read as a failure, it refused every ask over a
    // row that was only mistyped.
    let row = ".own-plain/token";
    // A second row names nothing as the daemon starts and a file by the
    // release, so the journal's last line on such rows is one the
    // release wrote: with the one row, the line read was the start's,
    // said before the file was there (a council, 2026-12-13).
    let late = ".own-late";
    let running = Running::releasing_hiding("asks-walked-file", &[LISTED], &[row, late]);
    let home = running.folder.join("home");
    past_its_start(&running);
    std::fs::write(home.join(".own-plain"), "a file").unwrap();
    std::fs::write(home.join(late), "a token").unwrap();
    let args = released_beside(&running, "9923456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(home).unwrap();
    for place in [home.join(".own-plain"), home.join(row)] {
        assert!(
            found(&args, &[&place]).is_none(),
            "bubblewrap was told to mount on {}, the file a row steps through or the \
             place past it: {args:?}",
            place.display()
        );
    }
    let logged = running.logged();
    assert!(
        logged
            .lines()
            .rfind(|line| line.contains("these name nothing that is there"))
            .is_some_and(|line| line.ends_with(": [\".own-plain/token\"]")),
        "the journal's last line on rows that name nothing isn't of the row through a file: \
         {logged}"
    );
}

/// Lays `links` links in `home`, each leading to the next and the last
/// to the file `.own-chained`, and gives the first one's name.
fn chain(home: &Path, links: usize) -> String {
    std::fs::write(home.join(".own-chained"), "a token").unwrap();
    for at in 1..=links {
        let next = if at == links {
            ".own-chained".to_owned()
        } else {
            format!(".own-chain-{}", at + 1)
        };
        symlink(next, home.join(format!(".own-chain-{at}"))).unwrap();
    }
    ".own-chain-1".to_owned()
}

#[test]
fn a_row_is_walked_through_forty_links_and_no_more() {
    // The kernel follows forty links on one path and no more, so a row
    // it could still read is hidden where it leads, and one past that
    // refuses every ask as what can't be read.
    let row = ".own-chain-1";
    let running = Running::releasing_hiding("asks-walked-forty", &[LISTED], &[row]);
    let home = running.folder.join("home");
    assert_eq!(chain(&home, 40), row, "the chain's first link");
    let args = released_beside(&running, "9a23456789abcdef0123456789abcdef");
    let home = std::fs::canonicalize(home).unwrap();
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            Path::new("/dev/null"),
            &home.join(".own-chained"),
        ],
    );
    let running = Running::releasing_hiding("asks-walked-forty-one", &[LISTED], &[row]);
    assert_eq!(
        chain(&running.folder.join("home"), 41),
        row,
        "the chain's first link"
    );
    let answered = asked_from(
        &running,
        &beside(&running),
        "9b23456789abcdef0123456789abcdef",
    );
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (
            Some("refused"),
            Some(unread(row, "more than 40 links on the way").as_str())
        ),
        "the answer over a row forty-one links long: {answered}"
    );
}
