//! What the earlier commits of a head's change say for it, when the head
//! has no run of its own: `ready` merges a rebased head on one, and
//! `needs` reads what one named moved rather than evaluating again. Beside
//! it, whether a review round read a head or an earlier commit of it
//! (`same`) or a commit under it (`under`), what the harness's rounds
//! say they read (`seen`), and which
//! heads only pin repos those rounds already review (`pins`), and
//! whether one left a critical finding nobody decided (`critical`),
//! and the lines a change's patch adds that set a pin (`patch`).

pub mod critical;
mod patch;
mod pins;
pub mod same;
mod seen;
mod under;

pub use pins::caches_swept as pin_caches_swept;

use std::cell::{LazyCell, RefCell};
use std::path::Path;

use crate_reach::Crates;

use crate::gits::{patch_id, same_tree};
use crate::state::short;
use crate::{git_at, ready, stands, touched_in};

/// The record of the run that passed at an earlier commit of `commit`'s
/// change and speaks for it on `main` as `ready` takes one, since main
/// hasn't moved its files or the crates beside them, so `needs` at a
/// rebased head reads what that run named rather than evaluating again.
/// With it, the commit that lent the run, where the head is lent it
/// ([`names_what_moved`]).
pub fn pass(commit: &str, main: &str) -> Option<(String, Option<String>)> {
    let on_main = |base: &str| {
        crate::gits::git()
            .args(["merge-base", "--is-ancestor", base, main])
            .status()
            .is_ok_and(|status| status.success())
    };
    let before = judged(commit, main, &on_main).ok()?.before;
    if let Some(said) = unlent(commit, &before) {
        eprintln!("{said}");
    }
    let (checked, lender) = names_what_moved(&before)?;
    Some((ready::record(checked), lender.map(str::to_owned)))
}

/// The commit whose passed run names what moved for a head judged
/// `before`, as `needs` reads it, and that commit again as the lender
/// where the head is lent that run rather than carried it, which is
/// what `needs` says. It is the one that lets the head merge
/// as it stands; or, where main has since moved files of the change,
/// the one whose second step `ready` lends the head across each of
/// them (`ready/writers/lent.rs`): the head's change holds no file
/// that one's doesn't, and what main moved of it is pages and notes
/// the lend already answers for. Main moving any other file of the
/// change, or code of a crate it has a file in, leaves `needs` to
/// be asked of the head, which [`unlent`] says.
pub(crate) fn names_what_moved(before: &ready::Before) -> Option<(&str, Option<&str>)> {
    if let Some(checked) = before.speaker() {
        return Some((checked, None));
    }
    let ready::Before::Shares(checked, shared) = before else {
        return None;
    };
    let beyond = ready::writers::lent::beyond(checked, shared)?;
    let checked = checked.as_str();
    beyond.is_empty().then_some((checked, Some(checked)))
}

/// What `needs` at `commit`, judged `before`, says where a head lends
/// it its second step and not its `needs`: which file main moved that
/// the step isn't lent across, the first of them and how many more,
/// so whoever reads a `needs` that evaluates at a head lent a step
/// knows which file sent it there.
pub(crate) fn unlent(commit: &str, before: &ready::Before) -> Option<String> {
    let ready::Before::Shares(lender, shared) = before else {
        return None;
    };
    let beyond = ready::writers::lent::beyond(lender, shared)?;
    let (first, rest) = beyond.split_first()?;
    let more = match rest.len() {
        0 => String::new(),
        count => format!(" and {count} more"),
    };
    Some(format!(
        "merge-net: {head} is lent {lender}'s second step and not its `needs`: since that \
         head's base origin's main has moved {first}{more}, which the step isn't lent \
         across, so what moved is evaluated at {head}, which `ready` never starts: ask \
         `merge-net needs` at the head, then `ready` again",
        head = short(commit),
        lender = short(lender),
        first = ready::plainly(first)
    ))
}

/// What `ready` knows of a head's change from its earlier commits: where
/// the head stands, whether it's behind main, its files, and which earlier
/// run speaks for it.
pub struct Judged {
    pub stands: String,
    pub behind: bool,
    pub files: Vec<String>,
    pub before: ready::Before,
}

/// What `ready` knows of `commit`, a head on `main` with no run of its
/// own, from the earlier commits of its change, `on_main` saying whether
/// a run's base is on main.
pub fn judged(commit: &str, main: &str, on_main: &dyn Fn(&str) -> bool) -> Result<Judged, String> {
    judged_among(
        Path::new("."),
        commit,
        main,
        on_main,
        &ready::recent_records(),
        &ready::record,
    )
}

/// [`judged`], in the repo at `repo`, reading the earlier runs from
/// the `recent` commits that have a record and from what `record` says
/// of each.
pub fn judged_among(
    repo: &Path,
    commit: &str,
    main: &str,
    on_main: &dyn Fn(&str) -> bool,
    recent: &[String],
    record: &dyn Fn(&str) -> String,
) -> Result<Judged, String> {
    // The change is what the head adds to the main it branched from, which
    // is main itself unless the head is behind it.
    let branched = git_at(repo, &["merge-base", main, commit])?;
    let behind = branched != main;
    let stands = stands(commit, main, behind);
    let files = touched_in(repo, &branched, commit)?;
    let renamed = ready::gone_in(repo, &branched, commit)?;
    // A file git couldn't show is no empty file: it is taken as one
    // main's moves reach, since what it names can't be read. Each is
    // said once, and counts against the earlier commit it was read for.
    let (unshown, told) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let at = |rev: &str, file: &str| {
        ready::text_at(repo, rev, file).unwrap_or_else(|why| {
            if !told.borrow().iter().any(|known| known == file) {
                let (why, path) = (ready::plainly(&why), ready::plainly(file));
                eprintln!("merge-net: {why}; so {path} is taken as one main's moves reach");
                told.borrow_mut().push(file.to_owned());
            }
            unshown.borrow_mut().push(file.to_owned());
            String::new()
        })
    };
    let at_head = |file: &str| at(commit, file);
    let at_main = |file: &str| at(main, file);
    let change = patch_id(repo, &branched, commit);
    let base_of = |candidate: &str| git_at(repo, &["merge-base", candidate, main]).ok();
    // What main did since `base`: the files it changed and the paths it
    // took away. The files are named as the tree has them: in git's
    // quoting, one with a quote or an accent in its name was a path no
    // commit has, and so read as holding nothing.
    let since = |base: &str| {
        let since = touched_in(repo, base, main).ok()?;
        let taken_away = ready::gone_in(repo, base, main).ok()?;
        Some((since, taken_away))
    };
    let id_of = |base: &str, candidate: &str| patch_id(repo, base, candidate);
    // What main moved in a crate the change's crates are in, read or are
    // read by, no run of an earlier base speaks for. Where git can't
    // say which crates the head has, whatever main moved is taken to
    // reach it: a search that failed, taken for a tree with no crates
    // as it was until 8 December, let a pass stand that main's moves
    // in the change's own crate had left stale. No head is refused
    // for it, since a git that works but warns would be refused at
    // every ask; and it is asked only once a pass may need it. Main's
    // crates are read beside the head's: a crate main added since
    // that reads the change's is no part of the head's own tree, and
    // what main moved in it reached nothing by the head's alone. A
    // clone cut without files is first given main's, which the search
    // fetches none of: `needs` asks here with no fetch before it.
    let crates = LazyCell::new(|| {
        ready::partial::fetched(repo, main);
        let both = Crates::read(repo, commit)
            .and_then(|own| Crates::read(repo, main).map(|mains| (own, mains)));
        both.inspect_err(|why| {
            eprintln!(
                "merge-net: {why}; so whatever origin's main has moved since an earlier \
                 pass is taken to reach the change"
            );
        })
    });
    let branch = ready::Side {
        changed: &files,
        gone: &renamed,
        text: &at_head,
    };
    // A head behind main is judged apart by what merging it makes of each
    // file, as a rebased head's own files are: its own lack main's moves,
    // so on 16 November 42 heads behind main were sent to build a check
    // for each description main added beside theirs.
    // It merges only once a shared file is judged.
    let merged = LazyCell::new(|| behind.then(|| merged_tree(repo, main, commit)).flatten());
    let at_merged = |file: &str| {
        merged
            .as_deref()
            .map_or_else(|| at_head(file), |tree| at(tree, file))
    };
    let rebased = ready::Side {
        changed: &files,
        gone: &renamed,
        text: &at_merged,
    };
    let shared_since = |candidate: &str, base: String| {
        unshown.borrow_mut().clear();
        let (since, taken_away) = since(&base)?;
        let main_side = ready::Side {
            changed: &since,
            gone: &taken_away,
            text: &at_main,
        };
        let mut shared = ready::shared(&branch, &main_side);
        let (at_base, checked) = (|f: &str| at(&base, f), |f: &str| at(candidate, f));
        shared.retain(|file| !ready::stands_apart(file, &rebased, &main_side, &at_base, &checked));
        for file in unshown.borrow().iter() {
            if !shared.contains(file) {
                shared.push(file.clone());
            }
        }
        let beside = match &*crates {
            Ok((own, mains)) => own.beside_in_either(mains, &files, &since),
            Err(_) => since.clone(),
        };
        shared.retain(|file| !beside.contains(file));
        shared.extend(beside);
        Some(judged_too(shared, &files, &since))
    };
    let same = |candidate: &str| {
        let whole = ready::when_same(candidate, change.as_deref()?, base_of, id_of, |base| {
            // The id only finds it: its pass speaks for the head where
            // it makes the head's own tree, or one that differs from it
            // in mycelium's pages alone (`ready/writers/lent.rs`).
            let carried = same_tree(repo, (&base, candidate), (&branched, commit))
                || ready::writers::lent::recut(repo, main, candidate, commit);
            carried.then(|| shared_since(candidate, base)).flatten()
        });
        // Or its id is the head's once the notes are left out of both.
        let noteless = || ready::writers::lent::unnoted(repo, main, candidate, commit);
        whole.or_else(|| shared_since(candidate, noteless()?))
    };
    let candidates = ready::speakers(
        commit,
        behind,
        &crate::candidates_at(repo, commit, main, &files, recent)?,
    );
    let before = ready::checked_before(&candidates, record, on_main, &same);
    Ok(Judged {
        stands,
        behind,
        files,
        before,
    })
}

/// `shared`, the files a change and main's moves since share, with a list
/// file one side moved where the other side moved how it's judged: no
/// crate's build reads the quarantine list, but its check does
/// (`quarantine_list::judged_anew`), so a pass of either side's doesn't
/// vouch for the two together.
fn judged_too(mut shared: Vec<String>, change: &[String], since: &[String]) -> Vec<String> {
    if let Some(file) = quarantine_list::judged_anew(change, since)
        && !shared.contains(file)
    {
        shared.push(file.clone());
    }
    shared
}

/// The tree with no file in it, which git knows in every repository.
const NO_FILE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// The tree merging `commit` into `main` in the repository at `folder`
/// makes, which a head behind main lands as; none where they conflict.
/// A file one side added in a folder the other renamed is a conflict
/// whatever the asker's git is set to: told to follow such a rename,
/// git would carry the file into a folder whose gate never read it.
/// The merge is the plain one the host makes, whatever the tree or
/// its asker says of how a file merges: attributes are read from a
/// tree with no file in it, and the asker's own default and list of
/// them aren't heeded. A page marked to merge by union would else
/// read as merged here where the host's merge clashes, and a yes
/// stands past a page both moved on this answer alone.
pub(crate) fn merged_tree(folder: &Path, main: &str, commit: &str) -> Option<String> {
    let merged = crate::gits::git()
        .args(["-c", "merge.directoryRenames=conflict"])
        .args(["-c", "merge.default=text", "-c", "core.attributesFile="])
        .arg("-C")
        .arg(folder)
        .arg(format!("--attr-source={NO_FILE}"))
        .args(["merge-tree", "--write-tree", main, commit])
        .output()
        .ok()?;
    // A conflict exits 1 and writes a tree with its markers in, which no
    // file of the change would land as. Any other failure reads the same,
    // the head's own copy, and is said, since it looks like a clash.
    if !matches!(merged.status.code(), Some(0 | 1)) {
        eprintln!(
            "merge-net: merging {commit} into {main} to judge it apart failed: {}",
            String::from_utf8_lossy(&merged.stderr).trim()
        );
    }
    let said = String::from_utf8_lossy(&merged.stdout);
    let tree = said.lines().next().unwrap_or_default();
    (merged.status.success() && !tree.is_empty()).then(|| tree.to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::tests::git_in;

    /// A list of modules, a line importing each name.
    fn imports(names: &[&str]) -> String {
        let body: String = names
            .iter()
            .flat_map(|name| ["  ./", name, ".nix\n"])
            .collect();
        format!("[\n{body}]\n")
    }

    // A search for the head's crates that fails is no tree without
    // crates: what main moved is then taken to reach the head.
    #[test]
    fn a_head_whose_crates_git_cant_read_is_reached_by_whatever_main_moved() {
        let repo = crate::tests::scratch("judged-unread");
        fs::create_dir(repo.join("a")).unwrap();
        fs::write(repo.join("a/Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
        fs::write(repo.join("a/x.rs"), "x\n").unwrap();
        fs::write(repo.join("beside"), "beside\n").unwrap();
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "a"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        fs::write(repo.join("a/x.rs"), "the change's\n").unwrap();
        git_in(&repo, &["commit", "-qam", "gated"]);
        let gated = git_in(&repo, &["rev-parse", "HEAD"]);
        // Main moves a file no crate holds.
        git_in(&repo, &["checkout", "-q", &base]);
        fs::write(repo.join("beside"), "main's\n").unwrap();
        git_in(&repo, &["commit", "-qam", "main's"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        fs::write(repo.join("a/x.rs"), "the change's\n").unwrap();
        git_in(&repo, &["commit", "-qam", "gated"]);
        let head = git_in(&repo, &["rev-parse", "HEAD"]);
        let record = |_: &str| "{\"run\":[\"changed-checks\"]}\n".to_owned();
        let recent = vec![gated.clone()];
        let before = || {
            judged_among(&repo, &head, &main, &|_| true, &recent, &record)
                .map(|judged| judged.before)
        };
        let read = before();
        // The manifest's object goes, as from a clone that lacks it.
        let manifest = git_in(&repo, &["rev-parse", &format!("{head}:a/Cargo.toml")]);
        let (folder, file) = manifest.split_at(2);
        fs::remove_file(repo.join(".git/objects").join(folder).join(file)).unwrap();
        let unread = before();
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            (read, unread),
            (
                Ok(ready::Before::Clean(gated.clone())),
                Ok(ready::Before::Shares(gated, vec!["beside".to_owned()]))
            ),
            "a head main moved nothing of, in no crate of its own, doesn't merge as it \
             stands; or one whose crates git couldn't read was refused, or judged as \
             though it had none"
        );
    }

    // The head's crates and main's are each read strictly: one tree's
    // manifest git can't read is no tree without crates, whichever
    // tree's it is.
    #[test]
    fn crates_git_cant_read_in_either_tree_are_reached_by_whatever_main_moved() {
        let repo = crate::tests::scratch("judged-unread-either");
        let named = |name: &str| format!("[package]\nname = \"{name}\"\n");
        for name in ["a", "k"] {
            fs::create_dir(repo.join(name)).unwrap();
            fs::write(repo.join(name).join("Cargo.toml"), named(name)).unwrap();
        }
        fs::write(repo.join("a/x.rs"), "x\n").unwrap();
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "a"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        fs::write(repo.join("a/x.rs"), "the change's\n").unwrap();
        git_in(&repo, &["commit", "-qam", "gated"]);
        let gated = git_in(&repo, &["rev-parse", "HEAD"]);
        // Main moves the manifest of a crate nothing ties to the change's,
        // so each tree holds one the other doesn't.
        git_in(&repo, &["checkout", "-q", &base]);
        fs::write(repo.join("k/Cargo.toml"), named("k") + "# main's\n").unwrap();
        git_in(&repo, &["commit", "-qam", "main's"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        let record = |_: &str| "{\"run\":[\"changed-checks\"]}\n".to_owned();
        let recent = vec![gated.clone()];
        let before = || {
            judged_among(&repo, &gated, &main, &|_| true, &recent, &record)
                .map(|judged| judged.before)
        };
        // What is judged while the manifest at `rev` can't be read.
        let without = |rev: &str| {
            let id = git_in(&repo, &["rev-parse", &format!("{rev}:k/Cargo.toml")]);
            let object = repo.join(".git/objects").join(&id[..2]).join(&id[2..]);
            let words = fs::read(&object).unwrap();
            fs::remove_file(&object).unwrap();
            let judged = before();
            fs::write(&object, words).unwrap();
            judged
        };
        let (read, heads, mains) = (before(), without(&gated), without(&main));
        fs::remove_dir_all(&repo).unwrap();
        let shares = Ok(ready::Before::Shares(
            gated.clone(),
            vec!["k/Cargo.toml".to_owned()],
        ));
        assert_eq!(
            read,
            Ok(ready::Before::Clean(gated)),
            "main's move in a crate nothing ties to the change's reached the head"
        );
        assert_eq!(
            heads, shares,
            "a head whose own crates git couldn't read was judged as though it had none"
        );
        assert_eq!(
            mains, shares,
            "a head was judged as though main had no crates, where git couldn't read them"
        );
    }

    // A file whose object git can't read is no empty file: main's
    // file that names a path the head took away reaches the head
    // whether or not it can be shown. A path main took away holds
    // nothing at main, and is no file git couldn't show.
    #[test]
    fn a_file_git_cant_show_is_taken_as_one_mains_moves_reach() {
        let repo = crate::tests::scratch("judged-unshown");
        // One has a name git says in quotes.
        for name in ["list", "go\"ne", "left", "qu\"oted"] {
            fs::write(repo.join(name), format!("{name}'s\n")).unwrap();
        }
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "a"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["rm", "-q", "go\"ne"]);
        git_in(&repo, &["commit", "-qm", "gated"]);
        let gated = git_in(&repo, &["rev-parse", "HEAD"]);
        // Main names the path the head took away, as the tree had it
        // and as a string of code spells it, and takes another.
        git_in(&repo, &["checkout", "-q", &base]);
        for (name, spelling) in [("list", "go\"ne"), ("qu\"oted", "go\\\"ne")] {
            fs::write(repo.join(name), format!("main's, reading {spelling}\n")).unwrap();
        }
        git_in(&repo, &["rm", "-q", "left"]);
        git_in(&repo, &["commit", "-qam", "main's"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        let record = |_: &str| "{\"run\":[\"changed-checks\"]}\n".to_owned();
        let recent = vec![gated.clone()];
        let before = || {
            judged_among(&repo, &gated, &main, &|_| true, &recent, &record)
                .map(|judged| judged.before)
        };
        let read = before();
        let id = git_in(&repo, &["rev-parse", &format!("{main}:list")]);
        fs::remove_file(repo.join(".git/objects").join(&id[..2]).join(&id[2..])).unwrap();
        let unread = before();
        fs::remove_dir_all(&repo).unwrap();
        let shares = |files: [&str; 2]| {
            Ok(ready::Before::Shares(
                gated.clone(),
                files.map(str::to_owned).to_vec(),
            ))
        };
        assert_eq!(
            read,
            shares(["list", "qu\"oted"]),
            "main's files naming a path the head took away, one as the tree had it and \
             one as code spells it, didn't each reach the head, one by a name git says \
             in quotes; or the path main took away, which holds nothing at main, was \
             taken as unshown"
        );
        assert_eq!(
            unread,
            shares(["qu\"oted", "list"]),
            "main's file that git couldn't show was read as an empty one, naming nothing"
        );
    }

    // A crate main added since the pass, which reads the change's, is
    // in main's tree and not in the head's own; a reading the head
    // adds is in its own and not in main's. A crate main added that
    // neither ties to the change reaches nothing.
    #[test]
    fn what_main_moved_in_a_crate_it_added_that_reads_the_changes_reaches_the_head() {
        let repo = crate::tests::scratch("judged-lands");
        let named = |name: &str| format!("[package]\nname = \"{name}\"\n");
        for name in ["a", "c"] {
            fs::create_dir(repo.join(name)).unwrap();
            fs::write(repo.join(name).join("Cargo.toml"), named(name)).unwrap();
            fs::write(repo.join(name).join("x.rs"), "x\n").unwrap();
        }
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "a"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let reads_c = named("a") + "[dependencies]\nc = { path = \"../c\" }\n";
        fs::write(repo.join("a/Cargo.toml"), reads_c).unwrap();
        git_in(&repo, &["commit", "-qam", "gated"]);
        let gated = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["checkout", "-q", &base]);
        fs::create_dir(repo.join("z")).unwrap();
        let reads = "[package]\nname = \"z\"\n[dependencies]\na = { path = \"../a\" }\n";
        fs::write(repo.join("z/Cargo.toml"), reads).unwrap();
        fs::create_dir(repo.join("u")).unwrap();
        fs::write(repo.join("u/Cargo.toml"), named("u")).unwrap();
        fs::write(repo.join("c/x.rs"), "main's\n").unwrap();
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "main's"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        let record = |_: &str| "{\"run\":[\"changed-checks\"]}\n".to_owned();
        let recent = vec![gated.clone()];
        // The gated commit itself, behind main.
        let before = judged_among(&repo, &gated, &main, &|_| true, &recent, &record)
            .map(|judged| judged.before);
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            before,
            Ok(ready::Before::Shares(
                gated,
                vec!["c/x.rs".to_owned(), "z/Cargo.toml".to_owned()]
            )),
            "a head behind main wasn't judged by its own crates and main's both: its own \
             tree lacks the crate main added that reads its own, main's lacks the reading \
             the head added, and neither ties main's other new crate to the change"
        );
    }

    // A clone cut without files holds no manifest main added since,
    // and the search fetches none: unless main's are fetched first,
    // whatever main moved reaches every head there.
    #[test]
    fn a_clone_cut_without_files_is_given_mains_before_its_crates_are_read() {
        let (from, clone) = ready::partial::tests::cut("judged-cut", "--filter=blob:none");
        let named = |name: &str| format!("[package]\nname = \"{name}\"\n");
        fs::create_dir(from.join("a")).unwrap();
        fs::write(from.join("a/Cargo.toml"), named("a")).unwrap();
        git_in(&from, &["add", "."]);
        let base = crate::tests::commit(&from, "the base\n");
        git_in(&clone, &["fetch", "-q", "origin", "main"]);
        git_in(&clone, &["checkout", "-q", &base]);
        fs::write(clone.join("a/x.rs"), "the change's\n").unwrap();
        git_in(&clone, &["add", "."]);
        git_in(&clone, &["commit", "-qm", "gated"]);
        let gated = git_in(&clone, &["rev-parse", "HEAD"]);
        for name in ["u", "z"] {
            fs::create_dir(from.join(name)).unwrap();
        }
        fs::write(from.join("u/Cargo.toml"), named("u")).unwrap();
        let reads = named("z") + "[dependencies]\na = { path = \"../a\" }\n";
        fs::write(from.join("z/Cargo.toml"), reads).unwrap();
        git_in(&from, &["add", "."]);
        let main = crate::tests::commit(&from, "main's\n");
        git_in(&clone, &["fetch", "-q", "origin", "main"]);
        let record = |_: &str| "{\"run\":[\"changed-checks\"]}\n".to_owned();
        let recent = vec![gated.clone()];
        let before = judged_among(&clone, &gated, &main, &|_| true, &recent, &record)
            .map(|judged| judged.before);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            before,
            Ok(ready::Before::Shares(
                gated,
                vec!["z/Cargo.toml".to_owned()]
            )),
            "in a clone cut without files, main's crates weren't read: the crate main \
             added that reads the change's wasn't reached, or one nothing ties to it was"
        );
    }

    // The whole judging, in a repository: until 8 December the id
    // alone said which commit's pass a head rode, and a head amended
    // to move its own lines within a file rode its gated commit's.
    #[test]
    fn a_pass_is_carried_to_a_rebase_of_its_change_and_not_to_an_amend_of_its_lines() {
        let repo = crate::tests::scratch("judged-trees");
        let lines = |lines: &str| lines.replace(' ', "\n") + "\n";
        fs::write(repo.join("w"), lines("a b c d e f g")).unwrap();
        fs::write(repo.join("v"), "v\n").unwrap();
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let gated = crate::tests::commit(&repo, &lines("a b x c d e f g"));
        git_in(&repo, &["checkout", "-q", &base]);
        let amended = crate::tests::commit(&repo, &lines("a b c d x e f g"));
        git_in(&repo, &["checkout", "-q", &base]);
        fs::write(repo.join("v"), "main's\n").unwrap();
        git_in(&repo, &["commit", "-qam", "main's"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        let rebased = crate::tests::commit(&repo, &lines("a b x c d e f g"));
        // Only the gated commit has a run that passed and built.
        let record = |commit: &str| {
            if commit == gated {
                "{\"run\":[\"changed-checks\"]}\n".to_owned()
            } else {
                String::new()
            }
        };
        let recent = vec![gated.clone()];
        let before = |head: &str| {
            judged_among(&repo, head, &main, &|_| true, &recent, &record)
                .map(|judged| judged.before)
        };
        let came = [before(&rebased), before(&amended)];
        let ids = [
            patch_id(&repo, &base, &gated),
            patch_id(&repo, &base, &amended),
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids[0].is_some() && ids[0] == ids[1],
            "the case no longer has an amend its id can't tell from the gated commit: {ids:?}"
        );
        assert_eq!(
            came,
            [
                Ok(ready::Before::Clean(gated.clone())),
                Ok(ready::Before::Unchecked)
            ],
            "a rebase over a main that moved another file doesn't ride its gated \
             commit's pass, or an amend that moved its lines does"
        );
    }

    #[test]
    fn a_list_file_is_shared_where_the_other_side_moved_how_its_judged() {
        let owned = |files: &[&str]| {
            files
                .iter()
                .map(|&file| file.to_owned())
                .collect::<Vec<_>>()
        };
        let (list, judge) = (
            "tools/merge-net/quarantine/vm-a.json",
            "tools/merge-net/checks.nix",
        );
        assert_eq!(
            judged_too(Vec::new(), &owned(&[judge]), &owned(&[list])),
            [list],
            "a change to how the list is judged stood apart from a list file main moved"
        );
        assert_eq!(
            judged_too(Vec::new(), &owned(&[list]), &owned(&[judge])),
            [list],
            "a change to a list file stood apart from main moving how it's judged"
        );
        assert_eq!(
            judged_too(owned(&[list]), &owned(&[judge]), &owned(&[list])),
            [list],
            "a list file already shared was named twice"
        );
        assert!(
            judged_too(
                Vec::new(),
                &owned(&["tools/merge-net/src/rerun.rs"]),
                &owned(&[list])
            )
            .is_empty(),
            "a change judging no list was held over a list file main moved"
        );
    }

    #[test]
    fn a_line_beside_mains_stands_apart_as_merged_not_as_its_own() {
        // 16 November: 42 heads behind main whose only shared file was the
        // descriptions' one table then were sent to build a list's check
        // again; a list of modules is read the same way.
        let file = "examples/laptop.nix".to_owned();
        let (files, none) = (vec![file.clone()], Vec::new());
        let base = |_: &str| imports(&["b", "d", "f"]);
        let own = |_: &str| imports(&["b", "d", "e", "f"]);
        let merged = |_: &str| imports(&["a", "b", "d", "e", "f"]);
        let main_text = |_: &str| imports(&["a", "b", "d", "f"]);
        let main = ready::Side {
            changed: &files,
            gone: &none,
            text: &main_text,
        };
        let as_merged = ready::Side {
            changed: &files,
            gone: &none,
            text: &merged,
        };
        let as_its_own = ready::Side {
            changed: &files,
            gone: &none,
            text: &own,
        };
        assert!(
            ready::stands_apart(&file, &as_merged, &main, &base, &own),
            "a line merged beside main's didn't stand apart from it"
        );
        assert!(
            !ready::stands_apart(&file, &as_its_own, &main, &base, &own),
            "a head's own copy, lacking main's line, stood apart from it"
        );
    }

    #[test]
    fn a_head_behind_main_is_read_as_merged_into_it() {
        let repo = std::env::temp_dir().join(format!("merge-net-behind-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(&repo).unwrap();
        git_in(&repo, &["init", "-q", "-b", "main"]);
        let entry = |name: &str, says: &str| format!("  {name} = ''\n    {says}\n  '';\n");
        let commit = |entries: &[(&str, &str)]| {
            let body: String = entries
                .iter()
                .map(|(name, says)| entry(name, says))
                .collect();
            fs::write(repo.join("d.nix"), format!("{{\n{body}}}\n")).unwrap();
            git_in(&repo, &["add", "d.nix"]);
            git_in(&repo, &["commit", "-qm", "d"]);
            git_in(&repo, &["rev-parse", "HEAD"])
        };
        let base = commit(&[("b", "proves"), ("d", "proves"), ("f", "proves")]);
        let head = commit(&[
            ("b", "proves"),
            ("d", "proves"),
            ("e", "proves"),
            ("f", "proves"),
        ]);
        git_in(&repo, &["checkout", "-q", &base]);
        let main = commit(&[
            ("a", "proves"),
            ("b", "proves"),
            ("d", "proves"),
            ("f", "proves"),
        ]);
        let merged = merged_tree(&repo, &main, &head);
        let said = merged.map(|tree| git_in(&repo, &["show", &format!("{tree}:d.nix")]));
        let both = ["a", "b", "d", "e", "f"]
            .map(|name| entry(name, "proves"))
            .concat();
        assert_eq!(
            said.as_deref(),
            Some(format!("{{\n{both}}}").as_str()),
            "a head behind main wasn't read as merged into it"
        );
        let clash = commit(&[
            ("a", "proves"),
            ("b", "proves"),
            ("d", "holds"),
            ("f", "proves"),
        ]);
        git_in(&repo, &["checkout", "-q", &head]);
        let other = commit(&[
            ("b", "proves"),
            ("d", "fails"),
            ("e", "proves"),
            ("f", "proves"),
        ]);
        assert_eq!(
            merged_tree(&repo, &clash, &other),
            None,
            "a head conflicting with main was read as merged into it"
        );
        fs::remove_dir_all(&repo).unwrap();
    }
}
