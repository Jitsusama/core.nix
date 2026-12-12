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
use disk_guard::daemon::Explained;
use disk_guard::keeps::keep;
use std::fs;
use std::path::Path;

/// Has `source`'s command leave in the state folder under `root`, as
/// it runs, the keeps file a keep on `kept` leaves: made beforehand in
/// a state folder of its own, as `disk-guard keeps` would beside a
/// pass.
fn keeping_as_it_runs(mut source: Source, root: &Path, kept: &Path) -> Source {
    let made = root.join("made");
    fs::create_dir_all(&made).unwrap();
    keep(&made, kept, "just kept", wall().floor()).unwrap();
    if let Source::Producer { command, .. } = &mut source {
        command[2] = format!(
            "{} && cp {} {}",
            command[2],
            made.join("keeps.json").display(),
            root.join("state/keeps.json").display()
        );
    }
    source
}

/// What the journal says came of the `kind` offered at `path`: each
/// outcome and its reason.
fn came_of(home: &Home, path: &Path, kind: &str) -> Vec<(serde_json::Value, serde_json::Value)> {
    home.journal()
        .into_iter()
        .filter(|line| line["path"] == path.to_str().unwrap() && line["kind"] == kind)
        .filter(|line| line["outcome"].is_string())
        .map(|line| (line["outcome"].clone(), line["reason"].clone()))
        .collect()
}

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
    let marker = root.join("ran");
    let mut config = nearly_full(&home);
    let first = band_run(&marker, &root.join("work"), false);
    let first = keeping_as_it_runs(first, &root, &cache);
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
    let of_cache = came_of(&home, &cache, "cache");
    assert!(
        runs(&marker) == 1
            && cache.join("entry").exists()
            && of_cache == [("kept".into(), held_by(&cache).into())],
        "a cache kept since its survey was deleted, or the command that kept it ran {} times, \
         or the journal didn't say which keep held it: {of_cache:?}",
        runs(&marker)
    );
}

/// What a keep made while a pass works holds is told by the offer's
/// kind as well as its path, since a folder may lie at a command's
/// very name. Told by the path alone, the folder was judged where
/// the command runs, so a keep made on it as the pass worked held
/// nothing; or the command was judged at the folder, and the folder
/// held then stood for the command too, which counted as never run
/// and ran again at the next pass.
#[test]
fn a_keep_made_while_a_pass_works_holds_the_folder_at_a_commands_name_and_not_the_command() {
    let home = Home::new();
    let root = home.root.clone();
    fs::create_dir_all(root.join("work")).unwrap();
    // A cache at the very name of the command's candidate.
    let cache = root.join("work#sweep");
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join("entry"), "refills").unwrap();
    let marker = root.join("ran");
    let mut config = nearly_full(&home);
    // The command keeps the cache as it runs, before the pass reaches
    // the cache.
    let sweep = band_run(&marker, &root.join("work"), false);
    let sweep = keeping_as_it_runs(sweep, &root, &cache);
    config.sources.insert("sweep".to_owned(), sweep);
    config.sources.insert(
        "cache".to_owned(),
        Source::Cache {
            path: cache.clone(),
            from: Band::NearlyFull,
            protocol: None,
            rank: 5,
        },
    );
    let start = wall().floor();
    let mut guard = home.guard(config);
    guard.step(&after(start, 0.0), &CALM).unwrap();
    let first = runs(&marker);
    // Within the hour a command run from a band waits.
    guard.step(&after(start, 600.0), &CALM).unwrap();
    let of_cache = came_of(&home, &cache, "cache");
    assert!(
        first == 1
            && runs(&marker) == 1
            && cache.join("entry").exists()
            && of_cache.first() == Some(&("kept".into(), held_by(&cache).into())),
        "a cache at a command's name, kept as the command ran, was deleted; or the command \
         ran {first} times at the first pass and {} by the next, held for the cache's keep \
         or counted as never run; or the journal didn't say which keep held the cache: \
         {of_cache:?}",
        runs(&marker)
    );
}

/// A plan lists each thing a pass would take as the offer it is, told
/// by its kind: found by the path alone, an entry lying at a command's
/// very name and the command were both listed as the first of the two.
#[test]
fn a_plan_lists_an_entry_and_the_command_at_its_name_each_as_itself() {
    let home = Home::new();
    let work = home.root.join("scratch/plain");
    fs::create_dir_all(&work).unwrap();
    let entry = home.cold_scratch("plain#sweep");
    let mut config = nearly_full(&home);
    let sweep = band_run(&home.root.join("ran"), &work, true);
    config.sources.insert("sweep".to_owned(), sweep);
    let (_, plans) = home
        .guard(config)
        .preview(&tick(), Some(Band::NearlyFull), None, true)
        .unwrap();
    let mut kinds: Vec<&str> = plans
        .iter()
        .flat_map(|plan| &plan.taken)
        .filter(|taken| taken.path == entry)
        .map(|taken| taken.class.kind())
        .collect();
    kinds.sort_unstable();
    assert_eq!(
        kinds,
        ["producer", "scratch"],
        "a plan listed an entry and the command at its name as one of the two, twice"
    );
}

/// Asked why a path in an entry goes or stays, the guard answers for
/// the entry. A command's candidate at the entry's very name is no
/// file, and of the two the one the survey offered last answered: the
/// command's kind and windows, for a folder a scratch source deletes.
/// With no entry there the command answers for its name, which is how
/// a plan lists it: left out for the entry's sake, a row copied from
/// a plan was told no source offers it.
#[test]
fn a_path_at_a_commands_name_is_explained_by_an_entry_there_and_else_by_the_command() {
    // The survey offers by its sources' names, so one command's name
    // sorts before the scratch source's and one after.
    for source in ["a", "zz"] {
        let home = Home::new();
        let work = home.root.join("scratch/plain");
        fs::create_dir_all(&work).unwrap();
        let entry = home.cold_scratch(&format!("plain#{source}"));
        let mut config = nearly_full(&home);
        let sweep = band_run(&home.root.join("ran"), &work, true);
        config.sources.insert(source.to_owned(), sweep);
        let explained = home.guard(config).explain(&tick(), &entry.join("out"));
        let kind = match explained.unwrap() {
            Explained::Offered { candidate, .. } => candidate.class.kind(),
            other => panic!("an entry's file beside a command named {source}: {other:?}"),
        };
        assert_eq!(
            kind, "scratch",
            "a file in an entry at the name of a command named {source} was explained as the \
             command's"
        );
    }
    let home = Home::new();
    let work = home.root.join("scratch/plain");
    fs::create_dir_all(&work).unwrap();
    let mut config = nearly_full(&home);
    let sweep = band_run(&home.root.join("ran"), &work, true);
    config.sources.insert("sweep".to_owned(), sweep);
    let named = home.root.join("scratch/plain#sweep");
    let explained = home.guard(config).explain(&tick(), &named).unwrap();
    assert!(
        matches!(&explained, Explained::Offered { candidate, .. }
            if candidate.path == named && candidate.class.kind() == "producer"),
        "a command's name, no entry at it, isn't explained as the command: {explained:?}"
    );
}

/// A clear asked of a folder tells whether a command lies in it by the
/// command's name as it is spelled, which is no file. Followed where
/// a link at that very name led, the command went into a clear of the
/// folder the link led into and out of a clear of the one it is named
/// in.
#[test]
fn a_clear_asked_places_a_command_by_its_name_and_not_by_a_link_at_that_name() {
    // How often the command ran in a clear asked of `asked`, a link
    // at its candidate's name leading to `led`.
    let ran = |led: &str, asked: &str| {
        let home = Home::new();
        let root = home.root.clone();
        let work = root.join("scratch/plain");
        fs::create_dir_all(work.join("sub")).unwrap();
        fs::create_dir_all(root.join("other")).unwrap();
        std::os::unix::fs::symlink(root.join(led), root.join("scratch/plain#sweep")).unwrap();
        let marker = root.join("ran");
        let mut config = home.config("0%", "0%");
        let sweep = band_run(&marker, &work, false);
        config.sources.insert("sweep".to_owned(), sweep);
        disk_guard::clears::ask(&root.join("state"), &root.join(asked), 0.0).unwrap();
        home.guard(config).step(&tick(), &CALM).unwrap();
        runs(&marker)
    };
    assert_eq!(
        ran("other", "scratch"),
        1,
        "a clear of the folder a command is named in left it out, a link at its name leading \
         out of that folder"
    );
    assert_eq!(
        ran("scratch/plain/sub", "scratch/plain/sub"),
        0,
        "a clear of a folder inside the one a command runs in ran it, a link at its name \
         leading into that folder"
    );
}

/// A command's folder may be configured through a link, as a Mac
/// names its temporary folders, and a clear's folder never is: the
/// command lies under its mark where its folder leads. By its name
/// as spelled, a clear of the folder above the one it runs in took
/// every entry there and left the command out, saying nothing.
#[test]
fn a_clear_asked_places_a_command_where_its_folder_leads_through_a_link() {
    let home = Home::new();
    let root = home.root.clone();
    fs::create_dir_all(root.join("scratch/plain")).unwrap();
    std::os::unix::fs::symlink(root.join("scratch"), root.join("linked")).unwrap();
    let marker = root.join("ran");
    let mut config = home.config("0%", "0%");
    let sweep = band_run(&marker, &root.join("linked/plain"), false);
    config.sources.insert("sweep".to_owned(), sweep);
    let asked = fs::canonicalize(root.join("scratch")).unwrap();
    disk_guard::clears::ask(&root.join("state"), &asked, 0.0).unwrap();
    home.guard(config).step(&tick(), &CALM).unwrap();
    assert_eq!(
        runs(&marker),
        1,
        "a clear of the folder a command's own leads into, through a link, left it out"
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

/// What a pass did is noted by the offer it did it for, told by its
/// kind as well as its path. Found by the path alone, an entry taken
/// at a command's very name and the command were each noted as the
/// first of the two offered: as the command, one a keep held that
/// pass, which never ran, counted as run and waited its hour with the
/// keep let go; as the entry, one that ran counted as never run and
/// ran again at the next pass.
#[test]
fn an_entry_taken_at_a_commands_name_and_the_command_are_each_noted_as_itself() {
    // How often the command ran at its first pass and by the pass ten
    // minutes on, within the hour a command run from a band waits, and
    // whether the entry at its name was taken: with the command held
    // at the first pass by a keep let go before the second, or free.
    let ran = |held: bool| {
        let home = Home::new();
        let root = home.root.clone();
        let work = root.join("scratch/plain");
        fs::create_dir_all(&work).unwrap();
        fs::create_dir_all(root.join("other")).unwrap();
        // An entry at the very name of the command's candidate.
        let entry = home.cold_scratch("plain#sweep");
        let marker = root.join("ran");
        let mut config = nearly_full(&home);
        if held {
            // Another command keeps this one's folder as it runs,
            // before the pass reaches this one.
            let first = band_run(&root.join("ran-first"), &root.join("other"), false);
            let first = keeping_as_it_runs(first, &root, &work);
            config.sources.insert("first".to_owned(), first);
        }
        let sweep = band_run(&marker, &work, false);
        config.sources.insert("sweep".to_owned(), sweep);
        let start = wall().floor();
        let mut guard = home.guard(config);
        guard.step(&after(start, 0.0), &CALM).unwrap();
        let first = runs(&marker);
        if held {
            fs::remove_file(root.join("state/keeps.json")).unwrap();
        }
        guard.step(&after(start, 600.0), &CALM).unwrap();
        (first, runs(&marker), !entry.exists())
    };
    assert_eq!(
        ran(true),
        (0, 1, true),
        "a command a keep held, an entry at its name taken that pass, didn't run once the \
         keep was let go, noted as run for the entry"
    );
    assert_eq!(
        ran(false),
        (1, 1, true),
        "a command that ran, an entry at its name taken that pass, ran again within its \
         hour, noted as the entry"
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
