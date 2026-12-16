//! Where a hand-off's line says what it gave him, and where those words
//! end: a quote of the words `For the person:` that isn't them, the
//! heading a line written whole goes on to, and words that say he has
//! nothing to try yet and then name what an update brings.

use super::super::{Gave, gave};

#[test]
fn a_line_that_says_nothing_to_try_yet_and_names_what_an_update_brings_gave_him_that() {
    let of = |words: &str| gave(&format!("ABC123 landed core.nix#1, A Title. {words}"));
    let later = [
        "Nothing to try yet: after the next update and a :restart, :3b opens buffer 3",
        "Nothing to try until an update carries it: finishing a hypha then removes its trees",
        "Nothing to try yet: :2bn goes two buffers round; on main and in no update",
        "nothing to TRY YET: a row says who merged it",
        // Words alone can't tell groundwork from what he will see.
        "Nothing to try yet: groundwork for the row a later change draws",
    ];
    assert_eq!(
        later.map(|words| of(&format!("For the person: {words}. https://e.test/1"))),
        later.map(|words| Gave::Words(words.to_owned())),
        "words that open as nothing does, say he has nothing to try yet, or until \
         something, before their first colon and go on to name what an update brings \
         him were read as giving him nothing"
    );
    for words in [
        "For the person: Nothing to try yet.",
        "For the person: Nothing to try yet: https://e.test/1",
        "For the person: Nothing to try yet: none.",
        "For the person: Nothing to try yet: nothing on your machines changes.",
        "For the person: Nothing to try yet. Tests: 12 new cases until the next.",
        "For the person: Nothing changes. To try it yet: wait for the update.",
        "For the person: Nothing to try: a test now holds the row until a later change.",
        "For the person: Nothing he can see until the next switch.",
        "For the person: Nothing to try, as yet",
        "For the person: Nothing you can try or see yet: the portal asks a far record.",
        "For the person: Nothing changes until you try it: a test moved.",
        "For the person: Nothing to try on it yet: a test moved.",
        "For the person: Nothing to retry in the yeti's den: a test moved.",
        "For the person: Nothing you see yet: the portal asks a far record newest first.",
        "For the person: Not yet: once an update carries it, a key opens the drawer.",
    ] {
        assert_eq!(
            of(words),
            Gave::Nothing,
            "{words:?} doesn't open with the words nothing to try yet, or nothing to try \
             until something, in one sentence, and go on after the colon to more than \
             another nothing, and was read as giving him something"
        );
    }
}

#[test]
fn what_a_line_gave_him_is_read_where_it_says_so_not_where_it_quotes_the_words() {
    let of = |words: &str| gave(&format!("ABC123 landed core.nix#1 «A Title». {words}"));
    assert_eq!(
        [
            of(
                "KNOWN WRONG: a landing whose note has no «For the person:» is passed over. \
                 For the person: The card names who merges."
            ),
            of("A note with no \"For the person:\" says nothing. For the person: \"A key\"."),
            of(
                "It reads `For the person:` and what follows. For the person: `cadence \
                 landed` lists them."
            ),
            of("A note with no “For the person:” says nothing. For the person: 2 new keys."),
            of("A note with no 'For the person:' says nothing. For the person: 3 new keys."),
            of("A note with no ‘For the person:’ says nothing. For the person: 4 new keys."),
            of("A note with no \"For the person:\", as some have. For the person: 5 new keys."),
            of("A note may say (For the person:) in passing. For the person: 6 new keys."),
            of("Its rows [For the person:] are read. For the person: 7 new keys."),
        ],
        [
            "The card names who merges",
            "A key",
            "`cadence landed` lists them",
            "2 new keys",
            "3 new keys",
            "4 new keys",
            "5 new keys",
            "6 new keys",
            "7 new keys",
        ]
        .map(|words| Gave::Words(words.to_owned())),
        "a line that quotes the words `For the person:`, or sets them in brackets, before \
         it says them was read from there, so what followed was taken for what it gave him"
    );
    assert_eq!(
        [
            of(
                "KNOWN WRONG: a note with no «For the person:» is passed over. For the person: \
                 none."
            ),
            of("KNOWN WRONG: a note with no «For the person:» is passed over."),
        ],
        [Gave::Nothing, Gave::Unsaid],
        "a line that quotes the words and then says none, or never says them, was read \
         as giving him what follows the quote"
    );
    assert_eq!(
        [
            of("For the person:\"A key opens it\". https://e.test/1"),
            of("For the person:`cadence landed` lists them. https://e.test/1"),
            of("For the person:'til the update, the old key. https://e.test/1"),
            of("For the person:’til the update, the old key. https://e.test/1"),
            of("For the person:`:3b` opens buffer 3. https://e.test/1"),
        ],
        [
            "A key opens it",
            "`cadence landed` lists them",
            "'til the update, the old key",
            "’til the update, the old key",
            "`:3b` opens buffer 3",
        ]
        .map(|words| Gave::Words(words.to_owned())),
        "a line that says the words and opens what it gave him with a mark straight \
         after them, no space between, was read as only quoting the words"
    );
    assert_eq!(
        [
            of("It reads \"For the person:\"; the rest is his. https://e.test/1"),
            of("Does a note say 'For the person:'? https://e.test/1"),
            of("A note ends `For the person:`"),
        ],
        [Gave::Unsaid, Gave::Unsaid, Gave::Unsaid],
        "a line that quotes the words and goes on with a stop, or ends there, was read \
         as saying them"
    );
    assert_eq!(
        of("`For the person:` A key opens it."),
        Gave::Unsaid,
        "a line that sets the words themselves in marks, with what it gave him after, \
         can't be told from one that quotes them, and is read as not saying"
    );
}

#[test]
fn what_a_line_gave_him_ends_where_a_hand_off_goes_on_to_its_next_heading() {
    let of = |words: &str| gave(&format!("ABC123 landed core#1 «A Title». {words}"));
    assert_eq!(
        [
            of(
                "For the person: a change written under another address no longer merges; \
                 nothing on your machines changes. WHAT EVERY WRITER MEETS from main 3fbec5e8 \
                 on: ready refuses it."
            ),
            of(
                "For the person: The map draws its cells by their talk. MERGE 80bea5ea1492, \
                 13:53:17Z, parents 1a2b3c4d and 5e6f7a8b."
            ),
            of(
                "For the person: The card names who merges. KNOWN WRONG FIRST: (1) no gate \
                 ran it."
            ),
            of("For the person: The card names who merges. REVERT: `git revert -m 1 83e02325`."),
            of("For the person: A key opens it. THE FIVE TERMS. (1) merge-net, raw."),
            of("For the person: The card names who merges. WHAT'S LEFT: the page."),
            of("For the person: The card names who merges. KNOWN-WRONG: no gate ran it."),
            of("For the person: The card names who merges. **REVERT:** `git revert 83e02325`."),
            of("For the person: The card names who merges. ## KNOWN WRONG: no gate ran it."),
            of("For the person: Press Return. JSON output is as it was."),
            of("For the person: The page loads in half the time. VM tests ran whole."),
            of("For the person: A row says OK. MAIN 1a2b moved at 05:16Z."),
            of("For the person: MERGE opens the merge's page. It closes on q."),
            of("For the person: Pick plan B. A: the first row; B: the second."),
            of("For the person: Plug it in. USB C ports are listed."),
            of("For the person: The stamp shows. UTC 20261212 is today's."),
            of("For the person: Plug it in. USB HID devices are listed."),
            of("For the person: It shows more. GPU VRAM is listed by card."),
            of("For the person: Press m. MERGE requests open there."),
            of("For the person: It was fixed. MERGE defaced the old page."),
        ],
        [
            "a change written under another address no longer merges; nothing on your \
             machines changes",
            "The map draws its cells by their talk",
            "The card names who merges",
            "The card names who merges",
            "A key opens it",
            "The card names who merges",
            "The card names who merges",
            "The card names who merges",
            "The card names who merges",
            "Press Return. JSON output is as it was",
            "The page loads in half the time. VM tests ran whole",
            "A row says OK. MAIN 1a2b moved at 05:16Z",
            "MERGE opens the merge's page. It closes on q",
            "Pick plan B. A: the first row; B: the second",
            "Plug it in. USB C ports are listed",
            "The stamp shows. UTC 20261212 is today's",
            "Plug it in. USB HID devices are listed",
            "It shows more. GPU VRAM is listed by card",
            "Press m. MERGE requests open there",
            "It was fixed. MERGE defaced the old page",
        ]
        .map(|words| Gave::Words(words.to_owned())),
        "what a line gave him ran on into the hand-off's next heading, a sentence that \
         opens with three words in capitals, with fewer that end in a colon, or with \
         one and a commit, whatever marks they stand in; or words of his that only \
         hold a word or two in capitals, a letter and a colon, figures or a word of a \
         commit's letters were cut short"
    );
}
