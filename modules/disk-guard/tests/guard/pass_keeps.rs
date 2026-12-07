//! The keeps judged again as a pass takes each thing: what a keep made
//! while the pass works holds of the folders it deletes, what the
//! guard remembers of a command held so, and what a keep holds of a
//! link.

use crate::daemon::{CALM, Home, nearly_full, tick, wall};
use crate::discover::dir;
use crate::producers::{band_run, held_by, runs, stepped_with_two_that_each_then};
use crate::store_roots::tree_linking;
use crate::survey::DAY;
use crate::surveying::after;
use disk_guard::band::Band;
use disk_guard::config::Source;
use disk_guard::keeps::keep;
use std::fs;

/// A keep made while a pass works holds a folder the pass would
/// delete, as it holds a command: a cache goes after the commands, so
/// one kept by a command the pass ran first, as `disk-guard keeps`
/// would beside it, stays whole, and the journal says which keep.
#[test]
fn a_keep_made_while_a_pass_works_holds_a_folder_it_would_delete() {
    let home = Home::new();
    let root = home.root.clone();
    let cache = root.join("cache");
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join("entry"), "refills").unwrap();
    fs::create_dir_all(root.join("work")).unwrap();
    // The keeps file a keep on the cache leaves, made beforehand in a
    // state folder of its own.
    let made = root.join("made");
    fs::create_dir_all(&made).unwrap();
    keep(&made, &cache, "just kept", wall().floor()).unwrap();
    let marker = root.join("ran");
    let mut config = nearly_full(&home);
    let mut first = band_run(&marker, &root.join("work"), false);
    if let Source::Producer { command, .. } = &mut first {
        command[2] = format!(
            "{} && cp {} {}",
            command[2],
            made.join("keeps.json").display(),
            root.join("state/keeps.json").display()
        );
    }
    config.sources.insert("first".to_owned(), first);
    config.sources.insert(
        "cache".to_owned(),
        Source::Cache {
            path: cache.clone(),
            from: Band::NearlyFull,
            protocol: None,
            rank: 5,
        },
    );
    home.guard(config)
        .step(&after(wall().floor(), 0.0), &CALM)
        .unwrap();
    let of_cache: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["path"] == cache.to_str().unwrap() && line["outcome"].is_string())
        .map(|line| (line["outcome"].clone(), line["reason"].clone()))
        .collect();
    assert!(
        runs(&marker) == 1
            && cache.join("entry").exists()
            && of_cache == [("kept".into(), held_by(&cache).into())],
        "a cache kept since its survey was deleted, or the command that kept it ran {} times, \
         or the journal didn't say which keep held it: {of_cache:?}",
        runs(&marker)
    );
}

/// A command a keep held as its pass reached it never ran, so it runs
/// at the first pass after the keep is let go. Noted as run, as one
/// its pass came to is, it waited an hour from then with its news
/// spent, the keep gone and the disk still nearly full.
#[test]
fn a_command_a_keep_held_as_its_pass_reached_it_runs_once_the_keep_is_let_go() {
    let home = Home::new();
    let root = home.root.clone();
    for name in ["one", "two"] {
        fs::create_dir_all(root.join(name)).unwrap();
        let made = root.join(format!("keeps-{name}"));
        fs::create_dir_all(&made).unwrap();
        keep(&made, &root.join(name), "just kept", wall().floor()).unwrap();
    }
    let keeps = root.join("state/keeps.json");
    let keep_other = |other: &str| {
        let made = root.join(format!("keeps-{other}/keeps.json"));
        format!("cp {} {}", made.display(), keeps.display())
    };
    let start = wall().floor();
    let mut guard =
        stepped_with_two_that_each_then(&home, start, |name| root.join(name), keep_other);
    let first = runs(&root.join("ran"));
    fs::remove_file(&keeps).unwrap();
    guard.step(&after(start, 600.0), &CALM).unwrap();
    let memory = home.memory();
    assert!(
        first == 1 && runs(&root.join("ran")) == 2,
        "{first} ran at the first pass, and {} by the pass after the keep was let go: the \
         guard remembers these as run: {}",
        runs(&root.join("ran")),
        memory["ran"]
    );
}

/// A keep promises that nothing on, around or inside its folder is
/// cleared. A tool's link was judged only where it points, in the
/// store, where no keep on its tree reaches, so a kept tree lost the
/// link and its shell's environment went at the next collection.
#[test]
fn a_keep_on_a_tree_holds_the_link_its_tool_keeps_there() {
    let home = Home::new();
    let gcroots = dir(&home.root.join("gcroots"));
    dir(&gcroots.join("auto"));
    let trees = dir(&home.root.join("trees"));
    // The environment is there in the store, as a live link's is.
    let store = dir(&home.root.join("store"));
    let env = dir(&store.join("abc-env"));
    let linked = |name| tree_linking(&gcroots, &trees, name, 3.0 * DAY, env.to_str().unwrap());
    let (kept, left) = (linked("kept"), linked("left"));
    let state = home.root.join("state");
    keep(&state, &trees.join("kept"), "back next week", wall()).unwrap();
    let mut config = nearly_full(&home);
    config.nix.roots = gcroots;
    config.nix.store = store;
    config.sources.insert(
        "envs".to_owned(),
        Source::StoreRoots {
            roots: vec![trees],
            pattern: r"^(?P<place>.*/\.dev)/shell-envs/[^/]+$".to_owned(),
            unused: disk_guard::units::Span::parse("1d").unwrap(),
        },
    );
    home.guard(config).step(&tick(), &CALM).unwrap();
    let there = |link: &std::path::Path| link.symlink_metadata().is_ok();
    assert!(
        there(&kept) && !there(&left),
        "a kept tree's link went ({}), or an unkept tree's link stayed ({}), so nothing \
         shows the pass took links at all",
        !there(&kept),
        there(&left)
    );
}

/// A command named through a link is judged by that name where the
/// link points and nowhere else: it clears there and leaves the link,
/// so a keep around the link alone, as on the tree a cache is linked
/// out of, holds nothing of it. Judged where the link lies as well, as
/// a link that is offered is, the pass held the command its survey
/// had just offered, at every pass, and no word said why it never ran.
#[test]
fn a_keep_around_a_commands_link_alone_doesnt_hold_the_command() {
    let home = Home::new();
    let root = home.root.canonicalize().unwrap();
    let (tree, cache) = (root.join("tree"), root.join("cache"));
    for folder in [&tree, &cache] {
        fs::create_dir_all(folder).unwrap();
    }
    let link = tree.join("cache");
    std::os::unix::fs::symlink(&cache, &link).unwrap();
    let start = wall().floor();
    keep(&root.join("state"), &tree, "back next week", start).unwrap();
    let marker = root.join("ran");
    let mut config = nearly_full(&home);
    config
        .sources
        .insert("gc".to_owned(), band_run(&marker, &link, false));
    home.guard(config).step(&after(start, 0.0), &CALM).unwrap();
    let kept: Vec<_> = home
        .journal()
        .into_iter()
        .filter(|line| line["outcome"] == "kept")
        .map(|line| line["reason"].clone())
        .collect();
    assert!(
        runs(&marker) == 1 && kept.is_empty(),
        "a command whose folder lies outside a keep ran {} times, held at its pass by the \
         keep around the link it is named through: {kept:?}",
        runs(&marker)
    );
}
