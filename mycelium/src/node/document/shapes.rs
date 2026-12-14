//! The shapes of a token a text may hold, each told in one walk of
//! the text: a document, a name or a title that holds one leaves this
//! node nowhere.

/// The longest unbroken run of letters and digits after a `_` that is
/// still read as a word: a token minted with a prefix, as most are now,
/// follows it with thirty or more.
const PREFIXED: usize = 30;

/// The longest a signed web token's first part is looked along, and the
/// longest a web address's name and password are: past it neither is
/// one, and no text is walked twice over for either.
const LONGEST_PART: usize = 4096;

/// How many bytes from `at` on `fits` holds of, counting no further
/// than `most`.
fn run(bytes: &[u8], at: usize, most: usize, fits: impl Fn(u8) -> bool) -> usize {
    bytes.get(at..).map_or(0, |rest| {
        rest.iter()
            .take(most)
            .take_while(|byte| fits(**byte))
            .count()
    })
}

/// Whether `at` begins a word: nothing, or no letter or digit, is before
/// it.
fn begins_word(bytes: &[u8], at: usize) -> bool {
    at.checked_sub(1)
        .and_then(|before| bytes.get(before))
        .is_none_or(|before| !before.is_ascii_alphanumeric())
}

/// A letter or digit.
const fn plain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

/// A letter or digit of a token's body, or `-` or `_`.
const fn of_a_token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

/// A capital or a digit.
const fn capital(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit()
}

/// A token told by how it opens: what it opens with, how many more
/// follow at the least, and what those are.
type Opened = (&'static [u8], usize, fn(u8) -> bool);

/// The tokens told by how they open, at a word's start.
const OPENED: [Opened; 20] = [
    // A key some services mint.
    (b"sk-", 20, of_a_token),
    // A payments service's secret and restricted keys.
    (b"sk_live_", 16, plain),
    (b"sk_test_", 16, plain),
    (b"rk_live_", 16, plain),
    (b"rk_test_", 16, plain),
    // A cloud's access key, lasting and passing.
    (b"AKIA", 16, capital),
    (b"ASIA", 16, capital),
    // Another cloud's key, and its token for a signed-in account.
    (b"AIza", 35, of_a_token),
    (b"ya29.", 20, of_a_token),
    // A forge's own token, and a package index's.
    (b"glpat-", 20, of_a_token),
    (b"pypi-", 20, of_a_token),
    // Another forge's tokens, a package registry's and a model hub's,
    // each as long as it is minted: told by a prefix alone they need a
    // digit among their letters, which one in some hundreds lacks.
    (b"ghp_", 36, plain),
    (b"gho_", 36, plain),
    (b"ghu_", 36, plain),
    (b"ghs_", 36, plain),
    (b"ghr_", 36, plain),
    (b"github_pat_", 22, of_a_token),
    (b"npm_", 36, plain),
    (b"hf_", 34, plain),
    // A file-encryption tool's secret key.
    (b"AGE-SECRET-KEY-1", 20, capital),
];

/// Whether a token told by how it opens begins at `at`, a word's start:
/// one of [`OPENED`], or a chat service's, `xox`, a letter, a `-` and
/// ten or more. None is looked along further than its least.
fn opened_at(bytes: &[u8], at: usize) -> bool {
    let rest = &bytes[at..];
    let at_least =
        |from: usize, least: usize, fits: fn(u8) -> bool| run(bytes, from, least, fits) == least;
    let chat = rest.starts_with(b"xox")
        && bytes.get(at + 3).is_some_and(u8::is_ascii_lowercase)
        && bytes.get(at + 4) == Some(&b'-')
        && at_least(at + 5, 10, of_a_token);
    chat || OPENED.iter().any(|(opens, least, fits)| {
        rest.starts_with(opens) && at_least(at + opens.len(), *least, *fits)
    })
}

/// Whether a signed web token begins at `at`: two parts each beginning
/// `eyJ` and ten or more long, a `.` between. It is looked for only
/// where a run of a token's letters begins, so no run is walked from
/// each of its own letters.
fn signed_at(bytes: &[u8], at: usize) -> bool {
    let begins = at
        .checked_sub(1)
        .and_then(|before| bytes.get(before))
        .is_none_or(|before| !of_a_token(*before));
    if !begins || !bytes[at..].starts_with(b"eyJ") {
        return false;
    }
    let first = run(bytes, at, LONGEST_PART, of_a_token);
    let second = at + first + 1;
    first >= 10
        && bytes.get(at + first) == Some(&b'.')
        && bytes
            .get(second..)
            .is_some_and(|rest| rest.starts_with(b"eyJ"))
        && run(bytes, second, 10, of_a_token) == 10
}

/// Whether what a request's header carries begins at `at`, a word's
/// start: the word `bearer`, a space, and twenty or more unbroken with
/// a digit among them; or the word `basic`, a space, and twenty or more
/// of the letters a name and password are carried in, which no word
/// after it in a sentence is.
fn borne_at(bytes: &[u8], at: usize) -> bool {
    let opens = |word: &[u8]| {
        bytes
            .get(at..at + word.len())
            .is_some_and(|found| found.eq_ignore_ascii_case(word))
            .then_some(at + word.len())
    };
    if let Some(body) = opens(b"basic ") {
        let carried = |byte: u8| plain(byte) || b"+/=".contains(&byte);
        return run(bytes, body, 20, carried) == 20;
    }
    let Some(body) = opens(b"bearer ") else {
        return false;
    };
    let carried = |byte: u8| of_a_token(byte) || b"._~+/=".contains(&byte);
    let long = run(bytes, body, usize::MAX, carried);
    long >= 20 && bytes[body..body + long].iter().any(u8::is_ascii_digit)
}

/// Whether the address whose `://` ends at `at` carries a secret before
/// its `@`: a `:` and a password, after a name or none, as a remote
/// does that was given a token to push with; or a name alone that is
/// twenty or more long with a letter and a digit, as a token given for
/// the name is.
fn carries_a_password(bytes: &[u8], at: usize) -> bool {
    // A password holds whatever its writer put there but these, which
    // an address writes another way.
    let ends = |byte: u8| byte == b'/' || byte == b'@' || byte.is_ascii_whitespace();
    let named = run(bytes, at, LONGEST_PART, |byte| !ends(byte));
    if bytes.get(at + named) != Some(&b'@') {
        return false;
    }
    let named_as = &bytes[at..at + named];
    match named_as.iter().position(|byte| *byte == b':') {
        Some(colon) => colon + 1 < named,
        None => {
            named >= 20
                && named_as.iter().any(u8::is_ascii_digit)
                && named_as.iter().any(u8::is_ascii_alphabetic)
        }
    }
}

/// The shape of a token `text` holds, in the node's own words, if it
/// holds any: no document that does leaves this node. The shapes, few,
/// and each told in one walk of the text however it was written:
///
/// - a private key's opening line, `-----BEGIN` … `PRIVATE KEY`;
/// - a token minted with a prefix: a letter or digit, a `_`, then
///   [`PREFIXED`] or more letters and digits unbroken with both among
///   them, as a forge's and a shop's tokens are;
/// - a token told by how it opens ([`opened_at`]), at a word's start
///   and as long as it is minted;
/// - a signed web token: two runs each beginning `eyJ`, a `.` between;
/// - what a request's header carries: the word `bearer`, a space, and
///   twenty or more unbroken with a digit among them, or the word
///   `basic`, a space, and twenty or more letters, digits, `+`, `/`
///   and `=`;
/// - a web address carrying a password, `://name:word@`, or a token for
///   its name.
///
/// A commit's id, a checksum and a store path are none of these, so a
/// plan that names them is sent; one joined to a word by a `_`, and an
/// address written out with a password though it is nobody's, read as
/// tokens, since nothing tells them from one.
pub(in crate::node) fn shape_of(text: &str) -> Option<&'static str> {
    let bytes = text.as_bytes();
    let key = text.lines().any(|line| {
        line.split_once("-----BEGIN ")
            .is_some_and(|(_, rest)| rest.contains("PRIVATE KEY"))
    });
    if key {
        return Some("a private key");
    }
    (0..bytes.len()).find_map(|at| match bytes[at] {
        b'_' => {
            let long = run(bytes, at + 1, usize::MAX, plain);
            let body = &bytes[at + 1..at + 1 + long];
            let minted = at > 0
                && plain(bytes[at - 1])
                && long >= PREFIXED
                && body.iter().any(u8::is_ascii_digit)
                && body.iter().any(u8::is_ascii_alphabetic);
            minted.then_some("a token minted with a prefix")
        }
        b':' if bytes[at..].starts_with(b"://") => {
            carries_a_password(bytes, at + 3).then_some("an address carrying a password")
        }
        _ if signed_at(bytes, at) => Some("a signed web token"),
        _ if !begins_word(bytes, at) => None,
        _ if opened_at(bytes, at) => Some("a token told by how it opens"),
        _ => borne_at(bytes, at).then_some("what a request's header carries"),
    })
}
