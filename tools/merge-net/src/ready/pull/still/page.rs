//! What a page is, to a yes kept past one (`still.rs`).
//!
//! By its name a page ends in `.md`, is none of the rules' names
//! (`weighed/apart/names.rs`), is no note of docs/ a check reads as
//! data (`apart/prose.rs`) and lies under no folder named `tests`,
//! where a suite reads pages as data, as `mycelium/tests/calls.md`
//! is read row by row. A page in a crate elsewhere, or under the
//! harness's folder, is one here, where a yes that stands past a
//! move of main within one ask takes neither
//! (`weighed/apart/names.rs`): the run after the merge reads them.
//!
//! No code may name it either, in the tree the head and main make
//! joined, so a reader either side brought is seen. The merge's
//! keeper asked this of main by a search for `include_str`,
//! `include_bytes` or `readFile` with a quoted path that led to the
//! page from the naming file's folder, in Rust and nix alone. That
//! is asked here of every file but a page, and beside it every word
//! of a line that is no comment is read as a path: one that begins
//! `./` or climbs by `..` names what it leads to from its file's
//! folder, and one of two parts or more names the path it is from
//! the tree's top or from a folder above its file, as a crate's
//! tests name `tests/calls.md` from the crate. One between two
//! backticks is prose that says a path, and names nothing.
//!
//! What it misses: a page named by its last part alone, with no
//! reader's word before it; a path built from parts; a folder read
//! whole. What it takes for a reader and isn't one: a path a case
//! writes down as data. Such a page has its head weighed, as every
//! head was.

use std::path::Path;

use crate::apart::is_prose;
use crate::ready::plainly;
use crate::ready::weighed::apart::ruled;

/// The words the keeper's search read a quoted path after.
const READERS: [&str; 3] = ["include_str", "include_bytes", "readFile"];

/// What a line that is a comment begins with, and `#` beside them
/// where no attribute of Rust's follows it.
const COMMENTS: [&str; 3] = ["//", "/*", "* "];

/// The marks that end a path where code writes one.
const ENDS: &str = "\"'`()[]{}<>,;:=$|&*?!\\#@^";

/// Why `file` is by its name no page a yes is kept past, or nothing
/// where it is one.
pub(super) fn unfit(file: &str) -> Option<&'static str> {
    if !file.is_empty() {
        return Some("a stand-in takes nothing for a page");
    }
    let named = Path::new(file);
    let mut folders = named.parent().into_iter().flat_map(Path::components);
    if named.extension().is_none_or(|kind| kind != "md") {
        Some("its name doesn't end in .md")
    } else if ruled(file) {
        Some("its name is one a harness reads as rules")
    } else if file.starts_with("docs/") && !is_prose(file) {
        Some("a check reads it as data")
    } else if folders.any(|folder| folder.as_os_str() == "tests") {
        Some("it lies under a folder named tests, where a suite reads pages as data")
    } else {
        None
    }
}

/// The path `led` leads to from `folder`, both written from the
/// tree's top; none where it climbs out of the tree.
fn from(folder: &str, led: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in led.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The path quoted first after one of [`READERS`] in `line`.
fn quoted(line: &str) -> Option<&str> {
    READERS.iter().find_map(|reader| {
        let (_, after) = line.split_once(reader)?;
        let mut parts = after.splitn(3, '"');
        let (_, path, _) = (parts.next()?, parts.next()?, parts.next()?);
        Some(path)
    })
}

/// Each word of `line` that ends in `.md` as a path is written, a
/// full stop after it left off: none between two backticks.
fn words(line: &str) -> Vec<&str> {
    let pathy = |letter: char| !letter.is_whitespace() && !ENDS.contains(letter);
    let mut found = Vec::new();
    let mut read = 0;
    while let Some(start) = line[read..].find(pathy).map(|at| at + read) {
        let whole = line[start..].find(|letter: char| !pathy(letter));
        let end = whole.map_or(line.len(), |length| start + length);
        let word = line[start..end].trim_end_matches('.');
        let ticked = line[..start].ends_with('`') && line[start + word.len()..].starts_with('`');
        let page = Path::new(word).extension().is_some_and(|kind| kind == "md");
        if page && !ticked {
            found.push(word);
        }
        read = end;
    }
    found
}

/// Whether `word`, written in a file of `folder`, names `page` as a
/// path: from that folder where it begins `./` or climbs, and else,
/// with two parts or more, from the tree's top or a folder above.
fn names(folder: &str, word: &str, page: &str) -> bool {
    let parts: Vec<&str> = word.split('/').collect();
    if word.starts_with("./") || parts.contains(&"..") {
        return from(folder, word).is_some_and(|led| led == page);
    }
    let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    let above = page.strip_suffix(parts.join("/").as_str());
    let over = |above: &str| above.ends_with('/') && format!("{folder}/").starts_with(above);
    parts.len() > 1 && above.is_some_and(|above| above.is_empty() || over(above))
}

/// Whether `line`, of `file` as the tree names it, names the page
/// at `page` as code that reads it in would.
pub(super) fn reads(file: &str, line: &str, page: &str) -> bool {
    if !page.is_empty() {
        return false;
    }
    let code = line.trim_start();
    let attribute = code.starts_with("#[") || code.starts_with("#![");
    let marked = COMMENTS.iter().any(|mark| code.starts_with(mark));
    if marked || (code.starts_with('#') && !attribute) {
        return false;
    }
    let folder = file.rsplit_once('/').map_or("", |(folder, _)| folder);
    let led = quoted(line).and_then(|path| from(folder, path));
    led.as_deref() == Some(page) || words(line).iter().any(|word| names(folder, word, page))
}

/// The first line of the tree `tree`, in the repository at `repo`,
/// that names `page` as a reader would ([`reads`]), said by its file
/// and its number; nothing where none does. Pages are not searched:
/// one page links another.
pub(super) fn read_in(repo: &Path, tree: &str, page: &str) -> Result<Option<String>, String> {
    let Some(name) = Path::new(page).file_name().and_then(|name| name.to_str()) else {
        return Ok(None);
    };
    // The search is shaped by what it is asked alone: a colour or a
    // column an asker's config adds would be read as the line.
    let mut git = crate::gits::git();
    git.args(["-c", "grep.column=false", "-C"]).arg(repo);
    git.args([
        "grep",
        "--no-color",
        "--full-name",
        "-n",
        "-I",
        "-F",
        "-z",
        "-e",
    ]);
    git.args([name, tree, "--", ":(top)", ":(top,exclude)*.md"]);
    let ran = git
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    // Git ends 1 where no line holds the name.
    if !matches!(ran.status.code(), Some(0 | 1)) {
        let why = String::from_utf8_lossy(&ran.stderr);
        return Err(format!("git couldn't search {tree}: {}", why.trim()));
    }
    let said = String::from_utf8_lossy(&ran.stdout);
    Ok(said.lines().find_map(|found| {
        let mut fields = found.splitn(3, '\0');
        let (file, number, line) = (fields.next()?, fields.next()?, fields.next()?);
        let file = file.strip_prefix(tree)?.strip_prefix(':')?;
        reads(file, line, page).then(|| format!("{} names it at line {number}", plainly(file)))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_markdown_that_is_no_rule_no_data_and_no_suites() {
        for page in [
            "docs/net.md",
            "README.md",
            "mycelium/protocol/carrying-a-quest.md",
            "harness/extensions/mesh-workflow/notes/ask.md",
            "modules/theme/web/skill/sites.md",
        ] {
            assert_eq!(unfit(page), None, "{page} was read as no page");
        }
        for (file, why) in [
            ("docs/net.rs", "doesn't end in .md"),
            ("notes/page.MD", "doesn't end in .md"),
            ("md", "doesn't end in .md"),
            ("AGENTS.md", "rules"),
            ("modules/guide/agents.md", "rules"),
            ("harness/skills/review-guide/SKILL.md", "rules"),
            ("mycelium/CLAUDE.md", "rules"),
            ("AGENTS.override.md", "rules"),
            ("docs/glossary.md", "as data"),
            ("mycelium/tests/calls.md", "a folder named tests"),
            ("tests/README.md", "a folder named tests"),
            ("harness/tests/lib/mesh/README.md", "a folder named tests"),
        ] {
            assert!(
                unfit(file).is_some_and(|said| said.contains(why)),
                "{file} was read as a page, or isn't said to be none since {why}: {:?}",
                unfit(file)
            );
        }
        assert_eq!(
            unfit("mycelium/protocol/tests.md"),
            None,
            "a page named for tests, under no folder named so, was read as a suite's"
        );
    }

    #[test]
    fn a_line_that_names_a_page_as_a_reader_would_reads_it_in() {
        const PAGE: &str = "mycelium/protocol/a-link.md";
        for (file, line) in [
            // The keeper's search: a quoted path after a reader's word,
            // led from the naming file's folder, the last part alone too.
            (
                "mycelium/src/link.rs",
                "const PAGE: &str = include_str!(\"../protocol/a-link.md\");",
            ),
            (
                "mycelium/protocol/shown.rs",
                "    let page = include_bytes!(\"a-link.md\");",
            ),
            (
                "mycelium/nix/checks.nix",
                "  page = builtins.readFile \"${src}/../protocol/a-link.md\";",
            ),
            // A path no reader's word stands before, as a path of nix's
            // or one a test program is told.
            ("mycelium/nix/checks.nix", "  page = ../protocol/a-link.md;"),
            ("mycelium/protocol/site.nix", "  shown = [ ./a-link.md ];"),
            (
                "mycelium/tests/written.rs",
                "const LINK_PAGE: &str = \"protocol/a-link.md\";",
            ),
            (
                "mycelium/tests/sources/pages.rs",
                "    let path = Path::new(env!(\"TOP\")).join(\"protocol/a-link.md\");",
            ),
            (
                "tests/repository/checks.nix",
                "    \"mycelium/protocol/a-link.md .pi/extensions\"",
            ),
            (
                "mycelium/src/lib.rs",
                "#![doc = include_str!(\"../protocol/a-link.md\")]",
            ),
            (
                "mycelium/scripts/pages-test.sh",
                "holds protocol/a-link.md \"[the first part](first-part.md)\" \\",
            ),
        ] {
            assert!(
                reads(file, line, PAGE),
                "a line of {file} that names the page as a reader would wasn't read as \
                 reading it in: {line}"
            );
        }
    }

    #[test]
    fn a_line_that_says_a_page_or_names_another_reads_nothing_in() {
        const PAGE: &str = "mycelium/protocol/a-link.md";
        for (file, line) in [
            // A comment, in each shape one begins with.
            (
                "mycelium/src/link.rs",
                "    /// (`mycelium/protocol/a-link.md`), so the watch reads",
            ),
            (
                "mycelium/src/link.rs",
                "// include_str!(\"../protocol/a-link.md\") was here",
            ),
            (
                "harness/lib/mesh/rooms.ts",
                " * mycelium/protocol/a-link.md). So both are said",
            ),
            ("mycelium/nix/checks.nix", "  # mycelium/protocol/a-link.md"),
            // Prose that says the path, between backticks.
            (
                "modules/agents/src/spend.rs",
                "        \"the link's page (`mycelium/protocol/a-link.md`) says so\"",
            ),
            // Another page: of the same last part elsewhere, from
            // another folder, or of a longer name.
            (
                "modules/portal/src/link.rs",
                "const PAGE: &str = include_str!(\"../protocol/a-link.md\");",
            ),
            (
                "modules/portal/tests/written.rs",
                "const LINK_PAGE: &str = \"protocol/a-link.md\";",
            ),
            (
                "mycelium/tests/written.rs",
                "const PAGE: &str = \"protocol/not-a-link.md\";",
            ),
            (
                "mycelium/tests/written.rs",
                "const PAGE: &str = \"protocol/a-link.md.nix\";",
            ),
            (
                "mycelium/tests/written.rs",
                "const PAGE: &str = \"col/a-link.md\";",
            ),
            // The last part alone, with no reader's word before it.
            (
                "mycelium/protocol/shown.rs",
                "const NAME: &str = \"a-link.md\";",
            ),
            // A path that climbs out of the tree.
            (
                "shown.rs",
                "const PAGE: &str = include_str!(\"../mycelium/protocol/a-link.md\");",
            ),
        ] {
            assert!(
                !reads(file, line, PAGE),
                "a line of {file} that only says the page, or names another, was read \
                 as reading it in: {line}"
            );
        }
    }

    #[test]
    fn a_path_is_led_from_its_files_folder_and_a_word_ends_where_a_path_does() {
        assert_eq!(
            [
                from("a/b", "../c/d.md"),
                from("", "./d.md"),
                from("a", "b//./d.md"),
                from("a", "../../d.md"),
            ],
            [
                Some("a/c/d.md".to_owned()),
                Some("d.md".to_owned()),
                Some("a/b/d.md".to_owned()),
                None,
            ],
            "a path wasn't led from its folder, or one that climbs out of the tree was"
        );
        assert_eq!(
            words("see docs/net.md. And (docs/a.md#top), `docs/b.md`, x=\"${src}/c/d.md\" e.mdx"),
            ["docs/net.md", "docs/a.md", "/c/d.md"],
            "a line's words that end as a page does weren't read each as a path is \
             written, or one between backticks was"
        );
    }
}
