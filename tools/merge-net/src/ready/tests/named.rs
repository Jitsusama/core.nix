//! How `ready` names a path: as the tree has it, and as a file that
//! names it may spell it.

use super::super::*;

#[test]
fn a_path_is_found_as_the_tree_has_it_and_as_a_string_of_code_spells_it() {
    let path = "data/a \"b\"\tc\\d.json";
    let spelling = "data/a \\\"b\\\"\\tc\\\\d.json";
    assert_eq!(
        (
            as_code_spells(path).as_deref(),
            as_code_spells("data/e.json")
        ),
        (Some(spelling), None),
        "a path wasn't spelt as a string of code spells it, or a plain one was spelt \
         another way"
    );
    for (text, file) in [
        (format!("see {path} here"), "list"),
        (format!("[ \"{spelling}\" ]"), "list.json"),
        (
            "import \"./a \\\"b\\\"\\tc\\\\d.json\"".to_owned(),
            "data/default.nix",
        ),
    ] {
        assert!(
            names(&text, file, path),
            "{file}, holding {text:?}, wasn't read as naming the path"
        );
    }
    assert!(
        !names("data/a b c d.json, data/a", "list", path),
        "a file that names another path was read as naming this one"
    );
}

// A file both sides changed apart stands as two would, unless it names
// a path either took away, however it spells it.
#[test]
fn a_shared_file_naming_a_path_taken_away_as_code_spells_it_stands_as_one() {
    let file = "modules/shell/checks.nix";
    let around = |entries: &str| format!("{{ pkgs }}:\nlet\n  x = 1;\nin\n{{{entries}}}\n");
    let (one, more) = ("\n  a = x;\n", "\n  b = \"data/a \\\"b\\\".json\";\n");
    let (base, ours) = (around(one), around(&format!("{one}{more}")));
    let theirs = around("\n  a = x + 1;\n");
    let head = around(&format!("\n  a = x + 1;\n{more}"));
    let (files, gone) = (vec![file.to_owned()], vec!["data/a \"b\".json".to_owned()]);
    let (at_head, at_main) = (|_: &str| head.clone(), |_: &str| theirs.clone());
    let (at_base, checked) = (|_: &str| base.clone(), |_: &str| ours.clone());
    let apart = |taken: &[String]| {
        let side = |text| Side {
            changed: &files,
            gone: &[],
            text,
        };
        let main = Side {
            gone: taken,
            ..side(&at_main)
        };
        stands_apart(file, &side(&at_head), &main, &at_base, &checked)
    };
    assert_eq!(
        (apart(&[]), apart(&gone)),
        (true, false),
        "a folder's checks changed apart didn't stand apart, or did where one names, as \
         a string spells it, a path main took away"
    );
}

#[test]
fn what_git_says_went_away_is_each_old_name_or_no_list_at_all() {
    let named = |names: &[&str]| Ok(names.iter().map(|name| (*name).to_owned()).collect());
    assert_eq!(
        taken_away("R100\0old\0new\0D\0one \"gone\"\0"),
        named(&["old", "one \"gone\""]),
        "a path renamed and one deleted weren't each named once, by the old name"
    );
    assert_eq!(taken_away(""), named(&[]), "nothing gone was read as some");
    for odd in [
        "M\0changed\0",
        "D\0",
        "R100\0old\0",
        "R100\0old\0\0",
        "old\0D\0",
    ] {
        let read = taken_away(odd);
        assert!(
            read.is_err(),
            "{odd:?}, which is no list of paths deleted or renamed, was read as {read:?}"
        );
    }
}

// A tree holds any bytes whatever a disk keeps, so the index is given
// the names: one in bytes that are no text, and beside it one truly
// named as that is read.
#[cfg(target_os = "linux")]
#[test]
fn a_name_in_bytes_that_are_no_text_is_no_file_git_is_asked_for() {
    use std::os::unix::ffi::OsStrExt;
    let repo = crate::tests::scratch("named-no-text");
    fs::write(repo.join("w"), "none yet\n").unwrap();
    crate::tests::git_in(&repo, &["add", "."]);
    let before = crate::tests::commit(&repo, "one\n");
    let blob = crate::tests::git_in(&repo, &["rev-parse", "HEAD:w"]);
    for name in [&b"caf\xe9"[..], "caf\u{fffd}".as_bytes()] {
        let entry = [format!("100644,{blob},").as_bytes(), name].concat();
        let added = crate::gits::git()
            .arg("-C")
            .arg(&repo)
            .args(["update-index", "--add", "--cacheinfo"])
            .arg(std::ffi::OsStr::from_bytes(&entry))
            .status();
        assert!(
            added.is_ok_and(|status| status.success()),
            "git took no entry named {name:?}"
        );
    }
    crate::tests::git_in(&repo, &["commit", "-qm", "named"]);
    let after = crate::tests::git_in(&repo, &["rev-parse", "HEAD"]);
    let touched = crate::touched_in(&repo, &before, &after);
    let read = text_at(&repo, &after, "caf\u{fffd}");
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        touched,
        Ok(vec!["caf\u{fffd}".to_owned(); 2]),
        "the two files weren't each named, the one in no text with the mark"
    );
    assert!(
        read.as_ref().is_err_and(|why| why.contains("no text")),
        "the file truly named with the mark was read in the other's place: {read:?}"
    );
}
