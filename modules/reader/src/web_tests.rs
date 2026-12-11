//! The tests of what a page's pictures may do and of asking the web for
//! one: which pages wait, what his ask covers, and what is sent for.

use std::path::{Path, PathBuf};

use super::{
    COPY, LAPSED, LED, LEFT, LEFT_LAPSED, LEFT_UNREAD, Lapse, Page, UNREAD, WAITS, ask_of,
    ask_over, ask_unread, asked, beneath, folder_named, folders_named_in, is_copy, led_to,
    left_said, shows, take_lapse, unset_said, want,
};
use crate::test_folder::TestFolder;

/// Holds the folder others write in to one case at a time, where a
/// case makes files in it.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A folder made beneath the one others write in, for a case that
/// needs files there. One case at a time holds it, and it goes as the
/// case ends, with the folder above it, so a case that fails leaves
/// none.
pub struct Theirs {
    path: PathBuf,
    _one: std::sync::MutexGuard<'static, ()>,
}

/// Makes the folder `what` beneath the one others write in.
pub fn theirs(what: &str) -> Theirs {
    let one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let path = others().join(what);
    std::fs::create_dir_all(&path).expect("a folder others write in");
    Theirs { path, _one: one }
}

impl Drop for Theirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(others());
    }
}

impl std::ops::Deref for Theirs {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

/// The name that stands for the runtime folder while the tests run.
/// No folder is made: a name that leads nowhere is judged as written.
pub fn runtime() -> PathBuf {
    PathBuf::from("/reader-tests/runtime")
}

/// The folder that stands for one others write in while the tests run:
/// a name alone, under the temporary folder, so a case that needs a
/// file beside a page can make a folder of its own beneath it
/// (`theirs`).
pub fn others() -> PathBuf {
    std::env::temp_dir().join(format!("reader-others-{}", std::process::id()))
}

/// The settings file's words while the tests run, naming that folder.
pub fn others_said() -> String {
    serde_json::json!({ "folders": [others()] }).to_string()
}

#[test]
fn the_settings_name_the_folders_others_write_in_and_any_other_words_name_none() {
    let (named, wrong) =
        folders_named_in(r#"{"folders": ["/home/someone/quests", "notes", 3, "/shared"]}"#);
    assert_eq!(
        named,
        [
            PathBuf::from("/home/someone/quests"),
            PathBuf::from("/shared")
        ],
        "the folders named, but one named from no root and one that is no words"
    );
    // A folder passed over in silence is one whose pages wait for no
    // ask, with nothing to say the wait is off.
    assert_eq!(
        wrong,
        [
            "\"notes\" is no path from the root, so it names none",
            "3 is no path from the root, so it names none"
        ],
        "what is said of the two that name no folder"
    );
    for said in [
        "",
        "[]",
        "{}",
        r#"{"folders": "/shared"}"#,
        "{\"folders\": [",
    ] {
        let (named, wrong) = folders_named_in(said);
        assert_eq!(named, Vec::<PathBuf>::new(), "the folders {said:?} names");
        assert_eq!(
            wrong.len(),
            1,
            "{said:?} names none, and of that is said {wrong:?}"
        );
    }
    assert_eq!(
        folders_named_in(r#"{"folders": []}"#),
        (Vec::new(), Vec::new()),
        "settings that name no folder are wrong in nothing"
    );
}

#[test]
fn a_page_others_write_waits_and_no_other_page_does() {
    let own = TestFolder::new("web-waits-own");
    let theirs = others().join("QEST-1");
    for (folder, waits, what) in [
        (Some(theirs.as_path()), true, "a page others write"),
        (
            Some(others().as_path()),
            true,
            "a page in the folder itself",
        ),
        (Some(&*own), false, "a page of his own"),
        (None, false, "a page read from no file"),
    ] {
        assert_eq!(Page::in_folder(folder).waits, waits, "whether {what} waits");
    }
    assert!(
        Page::of(&theirs.join("README.md")).waits && !Page::of(&own.join("notes.md")).waits,
        "a page is judged by its file's name as by its folder's"
    );
}

/// What a page says of a picture on the web as it is set from `words`,
/// and whether the picture was asked for by then.
fn set_wanting(file: &Path, words: &str, src: &str) -> (Option<&'static str>, bool) {
    let why = Page::set(file, words).want(src);
    (why, asked(src))
}

#[test]
fn his_ask_is_for_the_words_the_page_shows_and_no_more() {
    let page = others().join("QEST-4").join("README.md");
    let named = |what: &str| format!("https://reader.invalid/an-ask-of-{what}.png");
    assert_eq!(
        set_wanting(&page, "one", &named("one")),
        (Some(WAITS), false),
        "a page others write, set with no ask"
    );
    // Set, it may still be drawing: only what shows is his to ask of.
    assert!(
        !ask_of(&page),
        "an ask of a page set and not yet shown was taken"
    );
    shows(&page, "one");
    assert!(ask_of(&page), "his ask of the page as shown was not taken");
    assert_eq!(
        set_wanting(&page, "one", &named("one")),
        (None, true),
        "the page set for his ask"
    );
    assert_eq!(
        take_lapse(&page),
        None,
        "an ask its next set took was said lapsed"
    );
    // The one hole his ask was: a save after it fetched whatever its
    // writer had added, no key pressed.
    assert_eq!(
        set_wanting(&page, "one and added", &named("added")),
        (Some(WAITS), false),
        "a picture its writer added after his ask, at the next set"
    );
    assert_eq!(
        set_wanting(&page, "one and added", &named("one")).0,
        None,
        "the picture he asked for, at a later set"
    );
    // And the hole left after it: a save between his look and the set
    // his ask brought had that set fetch what he never saw, and an ask no
    // set took waited for whatever a later save held. The page shows
    // "one" still, the set above not having taken the screen.
    assert!(ask_of(&page), "his second ask was not taken");
    assert_eq!(
        set_wanting(&page, "one and added", &named("drawing")),
        (Some(WAITS), false),
        "a picture in words set and still drawing as he asked of the page shown"
    );
    assert_eq!(
        (take_lapse(&page), take_lapse(&page)),
        (Some(Lapse::Changed), None),
        "why his ask, ended by a set of other words, lapsed, and that it is said once"
    );
    assert_eq!(
        set_wanting(&page, "one", &named("unseen")),
        (Some(WAITS), false),
        "a later set of the words he asked of, his ask ended by the set between"
    );
    for (other, what) in [
        (others().join("QEST-4").join("plan.md"), "beside it"),
        (
            others().join("QEST-4").join("below").join("README.md"),
            "beneath it",
        ),
        (others().join("README.md"), "above it"),
    ] {
        assert_eq!(
            set_wanting(&other, "one", &named(what)),
            (Some(WAITS), false),
            "another page {what}, after his ask of the one"
        );
        assert_eq!(
            Page::set(&other, "one").want(&named("one")),
            Some(WAITS),
            "the picture he asked one page for, named by another {what}"
        );
    }
}

#[test]
fn a_page_is_judged_by_where_its_file_leads_and_asked_of_by_either_name() {
    let own = TestFolder::new("web-leads-own");
    let theirs = theirs("led");
    let page = theirs.join("README.md");
    std::fs::write(&page, "# Theirs\n").expect("a page others write");
    std::os::unix::fs::symlink(&page, own.join("link.md")).expect("a link to the page");
    std::os::unix::fs::symlink(&*theirs, own.join("alias")).expect("a link to its folder");
    std::fs::write(own.join("notes.md"), "# His\n").expect("a page of his own");
    // A name led through their folder and out again: where it goes on
    // from there is theirs to choose, though it lies and ends in his.
    for (link, to) in [
        (theirs.join("out.md"), own.join("notes.md")),
        (own.join("through.md"), theirs.join("out.md")),
        (theirs.join("back"), own.to_path_buf()),
        (own.join("by-theirs"), theirs.join("back")),
        (own.join("his-link.md"), own.join("notes.md")),
    ] {
        std::os::unix::fs::symlink(to, link).expect("a link of the walk");
    }
    for (file, waits) in [
        ("link.md", true),
        ("alias/README.md", true),
        ("through.md", true),
        ("by-theirs/notes.md", true),
        ("his-link.md", false),
        ("notes.md", false),
    ] {
        assert_eq!(
            Page::of(&own.join(file)).waits,
            waits,
            "whether {file}, in a folder of his own, waits"
        );
    }
    // Asked of by one name and set by another, it is the one page.
    let named = "https://reader.invalid/asked-by-a-link.png";
    assert_eq!(
        set_wanting(&page, "# Theirs\n", named),
        (Some(WAITS), false),
        "the page set by its own name, with no ask"
    );
    shows(&page, "# Theirs\n");
    assert!(
        ask_of(&own.join("link.md")),
        "his ask by a link to the page was not taken"
    );
    assert_eq!(
        set_wanting(&page, "# Theirs\n", named),
        (None, true),
        "the page set by its own name, asked of by a link to it"
    );
}

#[test]
fn a_page_a_waiting_pages_words_led_to_waits_too() {
    let own = TestFolder::new("web-led-own");
    let (reached, beside) = (own.join("reached.md"), own.join("beside.md"));
    led_to(&own.join("notes.md"), &beside);
    assert!(
        !Page::of(&beside).waits,
        "a page of his own that one of his own led to waits"
    );
    led_to(&others().join("QEST-5").join("README.md"), &reached);
    assert!(
        Page::of(&reached).waits,
        "a page of his own that a waiting page's words led to waits for no ask"
    );
    // And so on from it, since its words are no more his own.
    led_to(&reached, &beside);
    assert!(
        Page::of(&beside).waits,
        "a page led to from one that was itself led to waits for no ask"
    );
    // Its box says a page led to it: nobody else need write in a folder
    // of his own.
    let named = "https://reader.invalid/named-by-one-led-to.png";
    assert_eq!(
        set_wanting(&reached, "words", named),
        (Some(LED), false),
        "what a page of his own that was led to says of its picture"
    );
    // A copy's words are another machine's as much, and lead as a
    // waiting page's do.
    let from_a_copy = own.join("from-a-copy.md");
    led_to(&runtime().join("look.md"), &from_a_copy);
    assert!(
        Page::of(&from_a_copy).waits,
        "a page of his own that a copy's words led to waits for no ask"
    );
}

#[test]
fn a_name_a_waiting_page_led_to_waits_wherever_it_leads_since() {
    let own = TestFolder::new("web-led-name");
    let (first, second, link) = (
        own.join("first.md"),
        own.join("second.md"),
        own.join("link.md"),
    );
    std::fs::write(&first, "# First\n").expect("a page of his own");
    std::fs::write(&second, "# Second\n").expect("another of his own");
    std::os::unix::fs::symlink(&first, &link).expect("a link to the first");
    led_to(&others().join("QEST-7").join("README.md"), &link);
    // Its writer points the name elsewhere under the open page: kept
    // only by where it led, the mark was shed at the next save.
    std::fs::remove_file(&link).expect("the link taken away");
    std::os::unix::fs::symlink(&second, &link).expect("a link to the second");
    assert!(
        Page::of(&link).waits,
        "a name a waiting page led to, pointed elsewhere since, waits for no ask"
    );
    assert!(
        Page::of(&first).waits,
        "the page the name led to as it was followed waits for no ask"
    );
    assert!(
        !Page::of(&own.join("third.md")).waits,
        "a page beside them that nothing led to waits"
    );
}

#[test]
fn an_environment_naming_no_runtime_folder_names_none() {
    assert_eq!(folder_named(None), None, "no runtime folder named");
    assert_eq!(
        folder_named(Some("".into())),
        None,
        "a runtime folder named in no words"
    );
    assert_eq!(
        folder_named(Some("/run/user/1000".into())),
        Some(PathBuf::from("/run/user/1000")),
        "a runtime folder named"
    );
}

#[test]
fn a_page_is_a_copy_in_the_runtime_folder_or_beneath_it_and_nowhere_else() {
    let runtime = Path::new("/run/user/1000");
    for (folder, copy) in [
        ("/run/user/1000", true),
        ("/run/user/1000/looks", true),
        ("/run/user/1000/../elsewhere", true),
        ("/run/user/10000", false),
        ("/run/user", false),
        ("/home/someone/notes", false),
        ("notes", false),
    ] {
        assert_eq!(
            beneath(Path::new(folder), runtime),
            copy,
            "a page in {folder}, with the runtime folder at /run/user/1000"
        );
    }
}

#[test]
fn a_folder_that_leads_into_the_runtime_folder_is_one_of_its_copies() {
    let dir = TestFolder::new("web-leads");
    let runtime = dir.join("runtime");
    std::fs::create_dir_all(runtime.join("looks")).expect("the runtime folder");
    std::os::unix::fs::symlink(runtime.join("looks"), dir.join("alias")).expect("a link");
    std::os::unix::fs::symlink(&runtime, dir.join("named")).expect("a link to it");
    assert!(
        beneath(&dir.join("alias"), &runtime),
        "a link into the runtime folder is read as where it leads"
    );
    assert!(
        beneath(&runtime.join("looks"), &dir.join("named")),
        "a runtime folder named by a link is read as where it leads"
    );
    std::fs::create_dir_all(dir.join("elsewhere")).expect("a folder elsewhere");
    let out = runtime.join("out");
    std::os::unix::fs::symlink(dir.join("elsewhere"), &out).expect("a link out");
    assert!(
        beneath(&out, &runtime),
        "a folder named beneath the runtime folder is its copy wherever it leads"
    );
    assert!(
        !beneath(&dir, &runtime),
        "the folder the runtime folder is in holds none of its copies"
    );
}

#[test]
fn a_page_in_the_runtime_folder_is_a_copy_and_one_of_his_own_or_in_no_file_is_not() {
    let own = TestFolder::new("web-own");
    assert!(
        is_copy(Some(&runtime())),
        "a page in the runtime folder is no copy"
    );
    assert!(
        is_copy(Some(&runtime().join("beneath"))),
        "a page beneath the runtime folder is no copy"
    );
    assert!(
        !is_copy(Some(&own)),
        "a page in a folder of his own is a copy"
    );
    assert!(!is_copy(None), "a page read from no file is a copy");
}

#[test]
fn a_page_asks_for_a_picture_only_where_it_is_his_own_and_a_copy_never() {
    let own = TestFolder::new("web-page-own");
    let mut his = Page::in_folder(Some(&own));
    let (copy, theirs) = (runtime(), others().join("QEST-3"));
    let named = |by: &str| format!("https://reader.invalid/a-page-by-{by}.png");
    assert_eq!(
        (his.want(&named("him")), asked(&named("him"))),
        (None, true),
        "a page of his own and its picture: {his:?}"
    );
    for (folder, by, why) in [(&copy, "a-copy", COPY), (&theirs, "others", WAITS)] {
        let mut page = Page::in_folder(Some(folder));
        assert_eq!(
            (page.want(&named(by)), asked(&named(by))),
            (Some(why), false),
            "a page by {by} and its picture: {page:?}"
        );
    }
    // An ask of a copy fetches none, and ends at its next set as any does.
    let page = copy.join("look.md");
    shows(&page, "words");
    assert!(ask_of(&page), "his ask of a copy as shown was not taken");
    assert_eq!(
        set_wanting(&page, "words", &named("a-copy-asked-of")),
        (Some(COPY), false),
        "a copy set after he asked for its pictures"
    );
    assert!(!ask_over(&page), "an ask of a copy stood past its next set");
}

#[test]
fn an_ask_no_set_took_ends_when_told_to_and_says_why_once_where_told_later() {
    let page = others().join("QEST-7").join("README.md");
    let named = "https://reader.invalid/an-ask-ended.png";
    ask_unread(&page);
    assert_eq!(
        (ask_over(&page), take_lapse(&page)),
        (false, None),
        "whether a page never asked of had an ask ended, and why one lapsed"
    );
    // A set with no ask standing is no lapse: he asked for nothing.
    set_wanting(&page, "words", named);
    assert_eq!(take_lapse(&page), None, "a set with no ask to end");
    shows(&page, "words");
    assert!(ask_of(&page), "his ask of the page as shown was not taken");
    assert!(ask_over(&page), "his ask, standing, was not ended");
    assert_eq!(
        set_wanting(&page, "words", named),
        (Some(WAITS), false),
        "the words he asked of, set after his ask was ended"
    );
    // Ended with no set to end it, nothing is kept to tell: as he
    // leaves he is told there, and no line waits for another page.
    assert_eq!(take_lapse(&page), None, "an ask ended by no set");
    assert!(ask_of(&page), "his ask after one ended was not taken");
    ask_unread(&page);
    assert_eq!(
        (ask_over(&page), take_lapse(&page), take_lapse(&page)),
        (false, Some(Lapse::Unread), None),
        "whether an ask ended by a set that read none stood, and why it lapsed, once"
    );
    assert_eq!(
        (Lapse::Changed.said(), Lapse::Unread.said()),
        (LAPSED, UNREAD),
        "what the foot says of each ending"
    );
    assert_ne!(LAPSED, UNREAD, "two endings say one thing");
    // An ask made while the page can't be read ends the same way, so
    // its line advises none at once.
    assert!(
        !UNREAD.contains("asks again"),
        "the line for a page that could not be read advises an ask at once: {UNREAD}"
    );
    // A new ask starts over: one that lapsed before says nothing of it.
    assert!(ask_of(&page), "his ask after two ended was not taken");
    ask_unread(&page);
    assert!(ask_of(&page), "his ask after three ended was not taken");
    assert_eq!(
        take_lapse(&page),
        None,
        "a lapse before his new ask was said after it"
    );
}

#[test]
fn leaving_a_page_or_a_set_that_fails_says_what_became_of_his_ask() {
    let page = others().join("QEST-8").join("README.md");
    let named = "https://reader.invalid/left-or-unset.png";
    assert_eq!(
        (left_said(&page), unset_said(&page)),
        (None, None),
        "what leaving, and a failed set, say of a page he never asked of"
    );
    // His ask standing as another file opens ends there, and is said.
    shows(&page, "words");
    assert!(ask_of(&page), "his ask of the page as shown was not taken");
    assert_eq!(
        (left_said(&page), ask_over(&page), left_said(&page)),
        (Some(LEFT), false, None),
        "what leaving says of an ask standing, whether it stood after, and said again"
    );
    // One a set of other words ended, its page yet to take the screen,
    // is told as he leaves: kept, it was said when he next came back.
    assert!(ask_of(&page), "his ask after one ended was not taken");
    set_wanting(&page, "other words", named);
    assert_eq!(
        (left_said(&page), take_lapse(&page)),
        (Some(LEFT_LAPSED), None),
        "what leaving says of an ask a set ended already, and what stays kept"
    );
    // And one a set that read no words ended.
    assert!(ask_of(&page), "his ask after two ended was not taken");
    ask_unread(&page);
    assert_eq!(
        (left_said(&page), take_lapse(&page)),
        (Some(LEFT_UNREAD), None),
        "what leaving says of an ask a set that read none ended, and what stays kept"
    );
    // Each line said as he leaves stands under the page being opened:
    // it names the page left where it is not that page's ending, and
    // none advises an ask, which there would be for the page opened.
    for said in [LEFT, LEFT_LAPSED, LEFT_UNREAD] {
        assert!(
            !said.contains(":pictures"),
            "a line said under the page being opened advises an ask: {said}"
        );
    }
    assert_eq!(
        (Lapse::Changed.left(), Lapse::Unread.left()),
        (LEFT_LAPSED, LEFT_UNREAD),
        "what the foot says of each ending as its page is left"
    );
    // The two for an ask a set had ended open by naming the page left,
    // and the window's case counts them by that opening.
    for said in [LEFT_LAPSED, LEFT_UNREAD] {
        assert!(
            said.starts_with("No picture asked for on the page left: "),
            "a line for an ask a set had ended does not name the page left: {said}"
        );
    }
    // A set that fails says the page could not be read, whatever ended
    // the ask: the line for changed words advises an ask that fails too.
    assert!(ask_of(&page), "his ask after three ended was not taken");
    set_wanting(&page, "other words", named);
    assert_eq!(
        (unset_said(&page), unset_said(&page)),
        (Some(UNREAD), None),
        "what a failed set says of an ask ended by changed words, and said again"
    );
}

#[test]
fn an_ask_by_a_name_is_found_by_it_wherever_the_name_leads_since() {
    let own = TestFolder::new("web-ask-name");
    let (first, second, link) = (
        own.join("first.md"),
        own.join("second.md"),
        own.join("link.md"),
    );
    std::fs::write(&first, "# First\n").expect("a page");
    std::fs::write(&second, "# Second\n").expect("another");
    let turn = |to: &Path| {
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(to, &link).expect("the link turned");
    };
    turn(&first);
    shows(&link, "words");
    assert!(ask_of(&link), "his ask by the link was not taken");
    // Its writer turns the name before he leaves. Looked for by where
    // the name leads now, his ask stood, unsaid, for the first page's
    // next set to take.
    turn(&second);
    assert_eq!(
        (left_said(&link), ask_over(&first)),
        (Some(LEFT), false),
        "what leaving says of an ask by a name turned since, and whether it stood after"
    );
    // A set by the name turned ends it too, and its ending is told by
    // the name.
    turn(&first);
    assert!(ask_of(&link), "his ask after one ended was not taken");
    turn(&second);
    let _ = Page::set(&link, "other words");
    assert_eq!(
        (ask_over(&first), take_lapse(&link)),
        (false, Some(Lapse::Changed)),
        "whether an ask stood past a set by its name turned since, and why it lapsed"
    );
    // And one a set that read none ended, the name turned after, is
    // told as he leaves by that name.
    turn(&first);
    assert!(ask_of(&link), "his ask after two ended was not taken");
    ask_unread(&link);
    turn(&second);
    assert_eq!(
        (left_said(&link), left_said(&link)),
        (Some(LEFT_UNREAD), None),
        "what leaving says of an ending kept before the name turned, and said again"
    );
}

#[test]
fn his_ask_tries_again_a_picture_asked_for_before_and_a_save_does_not() {
    let page = others().join("QEST-6").join("README.md");
    let named = "https://reader.invalid/asked-again.png";
    let sent = || {
        let sent = super::SENT.lock().expect("what was sent to be fetched");
        sent.iter().filter(|one| *one == named).count()
    };
    shows(&page, "words");
    assert!(ask_of(&page), "his ask of the page as shown was not taken");
    Page::set(&page, "words").want(named);
    Page::set(&page, "words").want(named);
    assert_eq!(
        sent(),
        1,
        "how often his one ask and a set after it sent for it"
    );
    assert!(ask_of(&page), "his second ask was not taken");
    // Named twice by the page, it is tried again once: each mention sent
    // for it anew, a quarter of a minute apiece on the one thread.
    let mut twice = Page::set(&page, "words");
    twice.want(named);
    twice.want(named);
    assert_eq!(
        sent(),
        2,
        "how often it was sent for once he asked again of a page naming it twice"
    );
}

#[test]
fn a_picture_wanted_is_asked_for_and_one_never_wanted_is_not() {
    let wanted = "https://reader.invalid/wanted.png";
    want(wanted, false);
    assert!(asked(wanted), "a picture wanted was never asked for");
    assert!(
        !asked("https://reader.invalid/never-wanted.png"),
        "a picture nothing wanted was asked for"
    );
}
