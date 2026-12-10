use super::pictures::{Unread, held_to, read_whole};
use super::tables::is_figure;
use super::{Costs, Pieces, picture_kind, program};
use crate::world::PageWorld;

/// The Typst program a page called notes walks to, set for a whole
/// window, with nothing of it set before.
fn walked(world: &PageWorld, markdown: &str) -> String {
    walked_in(world, markdown, None)
}

/// The name a page walked in a folder is read by.
const NOTES: &str = "notes.md";

/// The same, for a page in the folder `base`, which its pictures' paths
/// start from and which says whether it is a copy.
fn walked_in(world: &PageWorld, markdown: &str, base: Option<&std::path::Path>) -> String {
    program(
        markdown,
        "notes",
        base.map(|base| base.join(NOTES)).as_deref(),
        &Pieces::new(),
        world,
        crate::page::Width::whole(),
        &mut Costs::default(),
    )
}

#[test]
fn without_mitex_an_equation_shows_as_written_and_the_page_still_sets() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let mut costs = Costs::default();
    let typst = program(
        "Before $x^2$ after.\n",
        "page",
        None,
        &Pieces::new(),
        &world,
        crate::page::Width::whole(),
        &mut costs,
    );
    assert!(typst.contains("#broken(\"x^2\")"), "{typst}");
    assert!(!typst.contains("#mx("), "{typst}");
}

#[test]
fn a_title_opening_the_page_has_the_eyebrow_over_it_and_its_lede_after() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let walk = |markdown: &str| walked(&world, markdown);
    let titled = walk("# Title\n\nThe lede.\n\nThe words.\n");
    assert!(
        titled.contains("#about(titled: true)[#\"notes\"]"),
        "{titled}"
    );
    assert!(titled.contains("] <title>"), "{titled}");
    assert!(
        titled.contains("#lede[#metadata(\"s 3-3\")#\"The lede.\"]"),
        "{titled}"
    );
    assert!(
        titled.contains("#opening[#metadata(\"s 5-5\")#\"The words.\""),
        "{titled}"
    );
    let untitled = walk("The words.\n\n# Later\n\nMore.\n");
    assert!(untitled.contains("#about(titled: false)"), "{untitled}");
    assert!(
        !untitled.contains("] <title>"),
        "a later title isn't the page's: {untitled}"
    );
    assert!(
        untitled.contains("#par[#metadata(\"s 5-5\")#\"More.\""),
        "only the page's title has a lede: {untitled}"
    );
}

#[test]
fn each_piece_selected_whole_is_marked_with_the_lines_it_was_written_on() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let typst = program(
        "- One item\n- Two\n  - Inside\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```sh\necho one\necho two\n```\n\n    indented\n",
        "notes",
        None,
        &Pieces::new(),
        &world,
        crate::page::Width::whole(),
        &mut Costs::default(),
    );
    assert!(
        typst.contains("[#metadata(\"s 1-1\")#\"One item\""),
        "{typst}"
    );
    assert!(
        typst.contains("[#metadata(\"s 2-2\")#\"Two \"#list("),
        "an item is its own words, down to the list in it: {typst}"
    );
    assert!(
        typst.contains("[#metadata(\"s 3-3\")#\"Inside\""),
        "{typst}"
    );
    assert!(typst.contains("head: ([#metadata(\"s 5-5\")"), "{typst}");
    assert!(typst.contains("rows: (([#metadata(\"s 7-7\")"), "{typst}");
    assert!(
        typst.contains("#box[#metadata(\"s 10-10\")]#text("),
        "a fenced block's code starts after its fence: {typst}"
    );
    assert!(
        typst.contains("#box[#metadata(\"s 11-11\")]#text("),
        "{typst}"
    );
    assert!(
        typst.contains("#box[#metadata(\"s 14-14\")]#text("),
        "an indented block's starts on its own first line: {typst}"
    );
}

#[test]
fn a_task_list_hangs_its_boxes_and_holds_each_tasks_words() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let typst = program(
        "- [x] Done it\n- [ ] Still to do\n",
        "notes",
        None,
        &Pieces::new(),
        &world,
        crate::page::Width::whole(),
        &mut Costs::default(),
    );
    assert!(typst.contains("#list(marker: no-mark, "), "{typst}");
    assert!(typst.contains("#task(true)[#\"Done it\"]"), "{typst}");
    assert!(typst.contains("#task(false)[#\"Still to do\"]"), "{typst}");
}

#[test]
fn a_quote_and_an_alert_hold_only_their_words() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let typst = program(
        "> Quoted words.\n\n> [!NOTE]\n> Noted words.\n",
        "notes",
        None,
        &Pieces::new(),
        &world,
        crate::page::Width::whole(),
        &mut Costs::default(),
    );
    assert!(
        typst.contains("#quote(block: true)[#par[#metadata(\"s 1-1\")#\"Quoted words.\"]"),
        "{typst}"
    );
    assert!(
        typst.contains("#alert(\"note\")[#par[#metadata(\"s 4-4\")#\"Noted words.\"]"),
        "the alert's kind is its eyebrow, not a paragraph too: {typst}"
    );
    assert!(
        !typst.contains("#\" \""),
        "a blank line between blocks: {typst}"
    );
}

/// What a copy's box says after what its picture shows.
const UNSHOWN: &str = crate::web::COPY;

#[test]
fn a_copy_reads_no_file_its_words_name_and_its_box_says_why() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let own = crate::test_folder::TestFolder::new("walk-plate");
    let plate = own.join("plate.svg");
    std::fs::write(&plate, "<svg xmlns=\"http://www.w3.org/2000/svg\"/>").expect("a plate");
    let walk = |markdown: &str, base: &std::path::Path| walked_in(&world, markdown, Some(base));
    let by_path = format!("![A plate]({})\n", plate.display());
    for named in ["![A plate](plate.svg)\n", by_path.as_str()] {
        let his = walk(named, &own);
        assert!(
            his.contains("#pic(\"/pictures/0.svg\", \"A plate\""),
            "a page of his own shows the file {named} names: {his}"
        );
    }
    let runtime = crate::web::tests::runtime();
    let copied = walk(&by_path, &runtime);
    assert!(
        copied.contains(&format!("#picture(\"A plate ({UNSHOWN})\")")),
        "a copy's picture in a file is a box saying what it shows and why it isn't: {copied}"
    );
    assert!(
        !copied.contains("#pic("),
        "a copy had the file its words name read: {copied}"
    );
    let unsaid = walk(&format!("![]({})\n", plate.display()), &runtime);
    assert!(
        unsaid.contains(&format!("#picture(\"A picture, {UNSHOWN}\")")),
        "a copy's picture that says nothing of itself still says why it isn't shown: {unsaid}"
    );
    let missing = walk("![A plate](missing.svg)\n", &own);
    assert!(
        missing.contains("#picture(\"A plate\")"),
        "a page of his own says only what a missing picture shows: {missing}"
    );
}

#[test]
fn a_pictures_file_is_read_only_where_it_is_a_file_of_a_pictures_weight() {
    let own = crate::test_folder::TestFolder::new("walk-weight");
    let plate = own.join("plate.svg");
    std::fs::write(&plate, "<svg/>").expect("a plate");
    assert_eq!(
        read_whole(&plate).ok().as_deref(),
        Some(b"<svg/>".as_slice()),
        "a file of a picture's weight is read whole"
    );
    let heavy = own.join("heavy.svg");
    std::fs::File::create(&heavy)
        .and_then(|file| file.set_len(crate::web::AT_MOST + 1))
        .expect("a file one byte over a picture's weight");
    assert!(
        matches!(read_whole(&heavy), Err(Unread::Heavy)),
        "a file one byte over a picture's weight is {:?}, not refused as heavy",
        read_whole(&heavy).map(|bytes| bytes.len())
    );
    let most = own.join("most.svg");
    std::fs::File::create(&most)
        .and_then(|file| file.set_len(crate::web::AT_MOST))
        .expect("a file of just a picture's weight");
    assert_eq!(
        read_whole(&most)
            .ok()
            .map(|bytes| u64::try_from(bytes.len()).ok()),
        Some(Some(crate::web::AT_MOST)),
        "a file of just a picture's weight wasn't read whole"
    );
    // A device that gives nothing is read as no bytes where only its weight
    // is asked, and one that never ends is caught by its weight's limit
    // alone, so each kind of thing that is no file is tried.
    for none in [own.to_path_buf(), "/dev/null".into(), "/dev/zero".into()] {
        assert!(
            matches!(read_whole(&none), Err(Unread::NoFile)),
            "{} is {:?}, not refused as no file",
            none.display(),
            read_whole(&none).map(|bytes| bytes.len())
        );
    }
    assert!(
        matches!(read_whole(&own.join("missing.svg")), Err(Unread::Failed(_))),
        "a file that isn't there was read as a picture's file"
    );
}

#[test]
fn a_read_is_held_to_the_weight_its_file_was_judged_by() {
    assert_eq!(
        held_to([7_u8; 8].as_slice(), 8).ok(),
        Some(vec![7; 8]),
        "what gives just its limit is read whole"
    );
    assert!(
        matches!(held_to([7_u8; 9].as_slice(), 8), Err(Unread::Heavy)),
        "what gives a byte past its limit was read: a file may grow once judged"
    );
}

#[test]
fn a_picture_too_heavy_or_of_no_file_is_a_box_saying_why_on_his_own_page() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let own = crate::test_folder::TestFolder::new("walk-heavy");
    // A plate with a picture's first bytes, then made a byte heavier than one
    // may be: read to its end by its name, it was set, whatever it weighed.
    let heavy = own.join("heavy.svg");
    std::fs::write(&heavy, "<svg xmlns=\"http://www.w3.org/2000/svg\"/>").expect("a plate");
    std::fs::OpenOptions::new()
        .write(true)
        .open(&heavy)
        .and_then(|file| file.set_len(crate::web::AT_MOST + 1))
        .expect("the plate made a byte over a picture's weight");
    let walk = |markdown: &str| walked_in(&world, markdown, Some(&own));
    let weighed = walk("![A plate](heavy.svg)\n");
    assert!(
        weighed.contains("#picture(\"A plate (not shown: its file weighs more than 20 MiB)\")"),
        "a picture a byte too heavy is a box saying so: {weighed}"
    );
    let folder = walk("![A plate](.)\n");
    assert!(
        folder.contains("#picture(\"A plate (not shown: what it names is no file)\")"),
        "a picture naming a folder is a box saying so: {folder}"
    );
}

#[test]
fn a_page_others_write_shows_a_picture_beside_it_and_fetches_none_until_he_asks() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let theirs = crate::web::tests::theirs("walk-waits");
    std::fs::write(
        theirs.join("plate.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
    )
    .expect("a plate beside the page");
    let named = "https://reader.invalid/named-by-others.png";
    let page = format!("![A plate](plate.svg)\n\n![A chart]({named})\n");
    let waiting = walked_in(&world, &page, Some(&theirs));
    let unasked = !crate::web::asked(named);
    // The window says what shows; the walk must set from those very words
    // for his ask of them to be taken.
    crate::web::shows(&theirs.join(NOTES), &page);
    let taken = crate::web::ask_of(&theirs.join(NOTES));
    let asked = walked_in(&world, &page, Some(&theirs));
    // What its writer adds after his ask is no part of it.
    let added = "https://reader.invalid/added-by-others.png";
    let later = walked_in(
        &world,
        &format!("{page}\n![A late one]({added})\n"),
        Some(&theirs),
    );
    assert!(
        waiting.contains("#pic(\"/pictures/0.svg\", \"A plate\""),
        "a page others write has the picture beside it shown: {waiting}"
    );
    assert!(
        waiting.contains(&format!("#picture(\"A chart ({})\")", crate::web::WAITS)),
        "its picture on the web is a box saying how to ask for it: {waiting}"
    );
    assert!(unasked, "a page others write had {named} asked for unasked");
    assert!(taken, "his ask of the page as shown was not taken");
    assert!(
        asked.contains("#picture(\"A chart\")") && crate::web::asked(named),
        "once he asked, its picture on the web is asked for, its box saying only what it \
         shows: {asked}"
    );
    assert!(
        later.contains("#picture(\"A chart\")")
            && later.contains(&format!("#picture(\"A late one ({})\")", crate::web::WAITS))
            && !crate::web::asked(added),
        "a picture added after his ask waits for one of its own, beside the one he asked \
         for: {later}"
    );
}

#[test]
fn a_link_written_as_a_files_address_is_words_and_no_link() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    // Followed, it would go to the desktop as an address, and one to
    // markdown would open in a second reader that knew nothing of the
    // page that led to it, so its pictures were fetched as it opened.
    for written in [
        "[A way out](file:///shared/other.md)",
        "[A way out](FILE://localhost/shared/other.md)",
        "<file:///shared/other.md>",
    ] {
        let set = walked(&world, &format!("Words, and {written}.\n"));
        assert!(
            !set.contains("#link("),
            "{written} was set as a link to follow: {set}"
        );
    }
    let set = walked(&world, "Words, and [a way out](other.md).\n");
    assert!(
        set.contains("#link(\"other.md\")["),
        "a link to a file beside the page was set as no link: {set}"
    );
}

#[test]
fn a_copy_in_the_runtime_folder_asks_for_none_of_the_pictures_it_names() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let own = crate::test_folder::TestFolder::new("walk-own");
    let walk = |markdown: &str, base: &std::path::Path| walked_in(&world, markdown, Some(base));
    let copied = "https://reader.invalid/named-by-a-copy.png";
    let boxed = walk(
        &format!("![What it shows]({copied})\n"),
        &crate::web::tests::runtime(),
    );
    assert!(
        boxed.contains(&format!("#picture(\"What it shows ({UNSHOWN})\")")),
        "a copy's picture on the web is a box saying what it shows and why it isn't: {boxed}"
    );
    assert!(
        !crate::web::asked(copied),
        "a copy in the runtime folder had {copied} asked for"
    );
    let his = "https://reader.invalid/named-by-his-own.png";
    walk(&format!("![What it shows]({his})\n"), &own);
    assert!(
        crate::web::asked(his),
        "a page in a folder of his own never had {his} asked for"
    );
}

#[test]
fn a_picture_alone_is_a_figure_and_one_among_words_stays_in_its_line() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let walk = |markdown: &str| walked(&world, markdown);
    let alone = walk("![What it shows](missing.png)\n");
    assert!(
        alone.contains("#alone[#picture(\"What it shows\")][]"),
        "one that can't be shown says its words once, with no caption: {alone}"
    );
    let among = walk("Words ![What it shows](missing.png) and more.\n");
    assert!(!among.contains("#alone"), "{among}");
    assert!(among.contains("#opening["), "{among}");
}

#[test]
fn the_pages_first_paragraph_of_words_opens_it() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let walk = |markdown: &str| walked(&world, markdown);
    // Past the title, its lede and a section's heading, the first words
    // open the page, and only they do.
    let opened = walk("# Title\n\nThe lede.\n\n## Summary\n\nFirst words.\n\nMore words.\n");
    assert!(
        opened.contains("#opening[#metadata(\"s 7-7\")#\"First words.\""),
        "{opened}"
    );
    assert!(
        opened.contains("#par[#metadata(\"s 9-9\")#\"More words.\""),
        "{opened}"
    );
    assert_eq!(opened.matches("#opening[").count(), 1, "{opened}");
    // A page whose words begin with a list, a table or code has begun
    // before its first paragraph, which stands as any other.
    let listed = walk("- One\n- Two\n\nWords after.\n");
    assert!(!listed.contains("#opening["), "{listed}");
    // A quote's words are the quote's.
    let quoted = walk("> Quoted words.\n\nWords after.\n");
    assert!(!quoted.contains("#opening["), "{quoted}");
    // A picture before them is the page's plate, titled or not, and the
    // words under it open the page.
    for pictured in [
        "![A plate](plate.png)\n\nWords after.\n",
        "# Title\n\n![A plate](plate.png)\n\nWords after.\n",
    ] {
        let pictured = walk(pictured);
        assert_eq!(pictured.matches("#opening[").count(), 1, "{pictured}");
    }
}

#[test]
fn a_page_ends_with_its_mark_on_a_line_of_its_own() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    let walk = |markdown: &str| walked(&world, markdown);
    let words = walk("First.\n\n---\n\nLast words.\n");
    assert!(words.contains("#rule()"), "{words}");
    let before = words.trim_end().strip_suffix("#the-end()");
    assert!(
        before.is_some_and(|before| before.trim_end().ends_with("#\"Last words.\"]")),
        "{words}"
    );
    let code = walk("Words.\n\n```\ncode\n```\n");
    assert!(code.trim_end().ends_with("\n#the-end()"), "{code}");
    assert_eq!(code.matches("#the-end").count(), 1, "{code}");
    assert!(!walk("").contains("#the-end"), "an empty page has no end");
}

#[test]
fn a_picture_is_known_by_its_first_bytes_not_its_name() {
    assert_eq!(picture_kind(b"\x89PNG\r\n\x1a\n...."), Some("png"));
    assert_eq!(picture_kind(b"\xff\xd8\xff\xe0...."), Some("jpg"));
    assert_eq!(picture_kind(b"GIF89a...."), Some("gif"));
    assert_eq!(picture_kind(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
    assert_eq!(picture_kind(b"%PDF-1.7\n"), Some("pdf"));
    assert_eq!(
        picture_kind(b"<?xml version=\"1.0\"?>\n<svg xmlns="),
        Some("svg")
    );
    assert_eq!(picture_kind(b"not a picture"), None);
    assert_eq!(picture_kind(b""), None);
}

#[test]
fn math_in_a_cell_is_measured_word_by_word_and_code_as_one_span() {
    let world = PageWorld::new(&[], std::path::Path::new("/nowhere"));
    // Dollars give a span, and dollars around backticks a code element,
    // which only its math style keeps from being measured as code.
    for sum in ["$x^2 + y^2 = z^2$", "$`x^2 + y^2 = z^2`$"] {
        let typst = walked(
            &world,
            &format!("| Sum | Run |\n|---|---|\n| {sum} | `cargo test --lib` |\n"),
        );
        // What the sheet is told of each column, before its rows.
        let from = typst
            .find("#sheet(")
            .unwrap_or_else(|| panic!("no table's sheet in {typst}"));
        let sheet = &typst[from..];
        let sheet = &sheet[..sheet.find("head:").unwrap_or(sheet.len())];
        assert!(
            sheet.contains("text(\"x^2\")") && !sheet.contains("least-code(\"x^2"),
            "{sum} is drawn as an equation, so measured as words: {sheet}"
        );
        assert!(
            sheet.contains("least-code(\"cargo test --lib\")"),
            "code is one span, measured as the page sets it: {sheet}"
        );
    }
}

#[test]
fn only_a_cell_of_figures_is_a_figure() {
    for figure in ["42", "3.5", "$1,200", "-4%", "12:30", "2 \u{d7} 3"] {
        assert!(is_figure(figure), "{figure} is a figure");
    }
    for words in ["none", "v2", "", "-", "12 ms"] {
        assert!(!is_figure(words), "{words} isn't a figure");
    }
}
