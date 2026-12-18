//! Whether a start's command opens a new session of pi named bare,
//! whether a program is named pi at all, and whether it is the
//! person's pi.

use std::path::Path;

use super::PI;

/// Where a pi named by its path is the person's own: folders only the
/// system's own build points, so no agent can put a program of its own
/// there named `pi`. The store is not one, since anyone may build into it.
pub(super) const PIS_FOLDERS: [&str; 2] =
    ["/run/current-system/sw/bin/", "/etc/profiles/per-user/"];

/// Whether `program` is named pi, by any path.
pub(super) fn named_pi(program: &str) -> bool {
    Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        == Some(PI)
}

/// Whether `program` is the person's pi: named bare, as the person's
/// login finds it, or by a path in [`PIS_FOLDERS`].
#[must_use]
pub fn persons_pi(program: &str) -> bool {
    let persons = program == PI
        || (PIS_FOLDERS.iter().any(|folder| program.starts_with(folder))
            && !program.contains("/../"));
    named_pi(program) && persons
}

/// Whether `command` opens a new session of pi named bare, as a
/// harness's held spawn or a sprout starts one: after at most `env` and
/// the variables a harness sets for a new session, each judged by its
/// name and value, `pi` alone or `sh -c pi`, or a sprout's own command word for word
/// ([`crate::sprout::is_a_sprouts`]). No word of it reopens a session,
/// so there is no strict run of one it could let looser, and a room keeps
/// the fence such a start declares (KP0L6A, 2 December). Which pi the
/// room's login finds is the room's PATH's to say: the risk that one a
/// session wrote comes first is ISXEG8's R-room-bare-pi-told, closed by
/// a room running its kit's pi by its store path.
#[must_use]
pub fn opens_a_new_pi(command: &[String]) -> bool {
    if crate::sprout::is_a_sprouts(command) {
        return true;
    }
    let run = match command {
        [env, rest @ ..] if env == "env" => {
            let set = rest
                .iter()
                .take_while(|word| set_for_a_new_pi(word))
                .count();
            &rest[set..]
        }
        _ => command,
    };
    match run {
        [program] => program == PI,
        [sh, c, script] => sh == "sh" && c == "-c" && script == PI,
        _ => false,
    }
}

/// Whether `word` sets a variable a harness's held spawn gives a new pi,
/// each named and held to the shape its writer gives: a fenced sandbox
/// and the mark that keeps it, its first
/// text where that reads as a prompt, the quest it loads and the
/// token naming its first words, each a plain word, that it draws
/// no screen of its own, which only has it hand its session to its
/// realm's host and tend it from its hold, the listing the fence's
/// stage names it by (`PI_FENCE_STAGE`, [`a_stage_listing`]), which
/// only fences it, the word of the starter that chose its realm
/// (`PI_REALM_CHOSEN_BY`, [`a_starters_word`]), which names no realm,
/// and why its session stays on the machine it starts on
/// (`PI_SESSION_STAYS`, [`says_why_it_stays`]), which its own harness
/// reads again and settles there. Anything else, such
/// as `PATH` or `NODE_OPTIONS`, could load code into pi or point it at
/// a session, and no sandbox at all is never told.
fn set_for_a_new_pi(word: &str) -> bool {
    let plain = |value: &str| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    match word.split_once('=') {
        Some(("PI_SANDBOX", value)) => matches!(value, "fence" | "strict"),
        Some(("PI_FENCE_DECLARED", value)) => value == "1",
        Some(("PI_SCREEN", value)) => value == "none",
        Some(("QUEST_WORKFLOW_FIRST_TEXT", value)) => crate::sprout::reads_as_a_prompt(value),
        Some(("QUEST_WORKFLOW_AUTOLOAD_ID" | "QUEST_WORKFLOW_FIRST_WORDS", value)) => plain(value),
        Some(("PI_FENCE_STAGE", value)) => a_stage_listing(value),
        Some(("PI_REALM_CHOSEN_BY", value)) => a_starters_word(value),
        Some(("PI_SESSION_STAYS", value)) => says_why_it_stays(value),
        _ => false,
    }
}

/// Whether `value` names a listing of the fence's stage as a harness
/// writes one: an id as pi makes them, 32 lowercase hexadecimal digits
/// in groups of 8, 4, 4, 4 and 12 with a dash between. It names a
/// listing only pi wrote, so a harness reading it fences its session
/// or reads nothing by it.
fn a_stage_listing(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(at, byte)| match at {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => matches!(byte, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// Whether `value` is a starter's word for having chosen a session's
/// realm, as a harness holds one (its `presence-realm.ts`) and a sprout
/// says its own: a lowercase letter and at most 31 more of lowercase
/// letters, digits and dashes.
fn a_starters_word(value: &str) -> bool {
    let rest = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    value.len() <= 32
        && value.starts_with(|first: char| first.is_ascii_lowercase())
        && value.bytes().all(rest)
}

/// The most a why holds, counted as the harness that writes it counts:
/// in UTF-16 units.
const WHY_MOST: usize = 240;

/// Whether `value` says why a session stays on the machine it starts
/// on, as a harness's spawn writes it (its `presence-stays.ts`): one
/// JSON object holding `why`, a string on one line of 1 to
/// [`WHY_MOST`] with a letter in it, at most `by` beside it, the
/// address of the cell that gives the word ([`a_givers_address`]), and
/// no other key. The session's own harness reads the word again on
/// its machine and settles whether it is taken, so this judges only
/// that the start is a held spawn's.
fn says_why_it_stays(value: &str) -> bool {
    let Ok(serde_json::Value::Object(said)) = serde_json::from_str(value) else {
        return false;
    };
    let why = said.get("why").and_then(serde_json::Value::as_str);
    let by = said.get("by").map(serde_json::Value::as_str);
    why.is_some_and(a_why)
        && by.is_none_or(|by| by.is_some_and(a_givers_address))
        && said.keys().all(|key| key == "why" || key == "by")
}

/// Whether `why` is a sentence of why: one line, holding no control
/// character and no separator of lines or paragraphs, of 1 to
/// [`WHY_MOST`], with a letter in it.
fn a_why(why: &str) -> bool {
    let breaks = |each: char| each.is_control() || matches!(each, '\u{2028}' | '\u{2029}');
    (1..=WHY_MOST).contains(&why.encode_utf16().count())
        && !why.chars().any(breaks)
        && why.chars().any(char::is_alphabetic)
}

/// Whether `by` is shaped as the address of a cell that gives a word,
/// as a harness holds one: 6 to 8 ASCII letters and digits, a hypha's
/// six or a session's own eight, and neither the person nor the
/// machine, which no cell goes by.
fn a_givers_address(by: &str) -> bool {
    (6..=8).contains(&by.len())
        && by.bytes().all(|byte| byte.is_ascii_alphanumeric())
        && !by.eq_ignore_ascii_case("person")
        && !by.eq_ignore_ascii_case("machine")
}

#[cfg(test)]
mod tests {
    use super::opens_a_new_pi;

    // A pi told to draw no screen of its own is a new pi still: the
    // word reopens nothing and loads no code, and any other value of
    // it is one no harness sets.
    #[test]
    fn a_new_pi_told_to_draw_no_screen_is_a_new_pi_still() {
        let owned =
            |words: &[&str]| -> Vec<String> { words.iter().map(|&word| word.to_owned()).collect() };
        for command in [
            owned(&["env", "PI_SCREEN=none", "pi"]),
            owned(&[
                "env",
                "PI_SANDBOX=fence",
                "PI_SCREEN=none",
                "sh",
                "-c",
                "pi",
            ]),
        ] {
            assert!(opens_a_new_pi(&command), "{command:?}");
        }
        for command in [
            owned(&["env", "PI_SCREEN=", "pi"]),
            owned(&["env", "PI_SCREEN=tui", "pi"]),
            owned(&["env", "PI_SCREEN=none", "pi", "--session", "s-gone"]),
        ] {
            assert!(!opens_a_new_pi(&command), "{command:?}");
        }
    }

    /// A harness's held spawn that sets `sets` before the `sh -c pi`
    /// it ends on.
    fn held(sets: &[&str]) -> Vec<String> {
        let words = ["env"].iter().chain(sets).chain(&["sh", "-c", "pi"]);
        words.map(|&word| word.to_owned()).collect()
    }

    /// A held spawn telling its pi why its session stays, in `said`.
    fn staying(said: &str) -> Vec<String> {
        held(&[&format!("PI_SESSION_STAYS={said}")])
    }

    // An inoculate that says why its session stays hands the why to
    // its pi as one JSON object, quotes, braces and spaces in it, and
    // the start was read as no new pi: a second session on a hypha
    // was not refused and a relay's fence not kept. The word is taken
    // at the shape its writer gives and at no other.
    #[test]
    fn a_new_pi_told_why_its_session_stays_is_a_new_pi_still() {
        let longest = format!(r#"{{"why":"{}"}}"#, "y".repeat(240));
        for said in [
            r#"{"why":"its work reads the screen of the machine it starts on","by":"4UHC5Q"}"#,
            r#"{"why":"it said \"stay\" {here}, so it stays"}"#,
            r#"{"why":"y"}"#,
            r#"{"why":"a session's own address gave it","by":"0a1b2c3d"}"#,
            r#"{ "by": "4UHC5Q", "why": "as any writer of JSON lays it" }"#,
            &longest,
        ] {
            assert!(opens_a_new_pi(&staying(said)), "{said}");
        }
        let too_long = format!(r#"{{"why":"{}"}}"#, "y".repeat(241));
        // Counted as its writer counts, which takes two for each of these.
        let too_long_past_the_plane = format!(r#"{{"why":"{}"}}"#, "\u{1D4B4}".repeat(121));
        for (said, why) in [
            ("", "no value"),
            ("stays", "a bare word"),
            (r#""it stays""#, "a string and no object"),
            (r#"["it stays"]"#, "a list"),
            ("{}", "no why"),
            (r#"{"by":"4UHC5Q"}"#, "a giver and no why"),
            (r#"{"why":""}"#, "an empty why"),
            (r#"{"why":"1234 5678"}"#, "a why with no letter"),
            (too_long.as_str(), "a why past 240"),
            (
                too_long_past_the_plane.as_str(),
                "a why past 240 as its writer counts",
            ),
            (r#"{"why":"two\nlines"}"#, "a why on two lines"),
            (r#"{"why":"a bell\u0007 in it"}"#, "a control in the why"),
            (r#"{"why":"two\u2028lines"}"#, "a line separator"),
            (r#"{"why":7}"#, "a why that is no string"),
            (r#"{"why":{"why":"nested"}}"#, "a why nested"),
            (r#"{"why":["listed"]}"#, "a why listed"),
            (r#"{"why":"y","by":"4UHC5"}"#, "a giver of five"),
            (r#"{"why":"y","by":"4UHC5Q789"}"#, "a giver of nine"),
            (r#"{"why":"y","by":"4UHC-Q"}"#, "a giver with a dash"),
            (r#"{"why":"y","by":"person"}"#, "the person as giver"),
            (r#"{"why":"y","by":"Machine"}"#, "the machine as giver"),
            (r#"{"why":"y","by":null}"#, "a giver that is nothing"),
            (r#"{"why":"y","by":{"by":"4UHC5Q"}}"#, "a giver nested"),
            (r#"{"why":"y","at":"2026-12-18T10:00:00Z"}"#, "another key"),
            (r#"{"why":"y"} {"why":"y"}"#, "two objects"),
            (r#"{"why":"y""#, "an object left open"),
        ] {
            assert!(!opens_a_new_pi(&staying(said)), "{why}: {said}");
        }
    }

    // A starter that hands its own session's chosen realm on says so
    // in one short lowercase word, as a sprout's own command does.
    #[test]
    fn a_new_pi_told_who_chose_its_realm_is_a_new_pi_still() {
        let longest = format!("PI_REALM_CHOSEN_BY=i{}", "n".repeat(31));
        for set in [
            "PI_REALM_CHOSEN_BY=inoculate",
            "PI_REALM_CHOSEN_BY=sprout",
            "PI_REALM_CHOSEN_BY=s",
            "PI_REALM_CHOSEN_BY=re-open2",
            &longest,
        ] {
            assert!(opens_a_new_pi(&held(&[set])), "{set}");
        }
        let too_long = format!("PI_REALM_CHOSEN_BY=i{}", "n".repeat(32));
        for (set, why) in [
            ("PI_REALM_CHOSEN_BY=", "no value"),
            ("PI_REALM_CHOSEN_BY=Inoculate", "a capital"),
            ("PI_REALM_CHOSEN_BY=2nd", "a digit first"),
            ("PI_REALM_CHOSEN_BY=-inoculate", "a dash first"),
            ("PI_REALM_CHOSEN_BY=in_oculate", "an underscore"),
            ("PI_REALM_CHOSEN_BY=inoculate now", "two words"),
            ("PI_REALM_CHOSEN_BY=inoculate/..", "a path"),
            (too_long.as_str(), "a word of 33"),
        ] {
            assert!(!opens_a_new_pi(&held(&[set])), "{why}: {set}");
        }
    }

    // A spawn the fence's stage lists before its session has an id is
    // named to its listing by an id of the spawner's making, which
    // only fences it: the id as pi writes one, and nothing else.
    #[test]
    fn a_new_pi_named_to_its_fence_stage_is_a_new_pi_still() {
        let staged = "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789ab";
        assert!(opens_a_new_pi(&held(&[staged])), "{staged}");
        for (set, why) in [
            ("PI_FENCE_STAGE=", "no value"),
            ("PI_FENCE_STAGE=staged", "a word"),
            (
                "PI_FENCE_STAGE=01937A2E-5B7C-7D3E-9F4A-0123456789AB",
                "capitals",
            ),
            (
                "PI_FENCE_STAGE=01937a2e5b7c7d3e9f4a0123456789ab",
                "no dashes",
            ),
            (
                "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789a",
                "a letter short",
            ),
            (
                "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789abc",
                "a letter over",
            ),
            (
                "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789ag",
                "a letter past f",
            ),
            (
                "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-01234567/../",
                "a path",
            ),
            (
                "PI_FENCE_STAGE=01937a2e_5b7c_7d3e_9f4a_0123456789ab",
                "other marks between",
            ),
        ] {
            assert!(!opens_a_new_pi(&held(&[set])), "{why}: {set}");
        }
    }

    // The three ride a held spawn together, as an inoculate that says
    // `stays` writes one. Nothing they are taken beside may load code
    // into pi or point it at a session, after them as before.
    #[test]
    fn a_held_spawn_setting_all_three_opens_a_new_pi_and_nothing_looser() {
        let sets = [
            "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-20261107-HARBOR",
            "QUEST_WORKFLOW_FIRST_WORDS=01937a2e-5b7c-7d3e-9f4a-0123456789ac",
            "PI_FENCE_STAGE=01937a2e-5b7c-7d3e-9f4a-0123456789ab",
            "PI_SANDBOX=fence",
            "PI_FENCE_DECLARED=1",
            "PI_REALM_CHOSEN_BY=inoculate",
            r#"PI_SESSION_STAYS={"why":"only this machine holds the screen","by":"4UHC5Q"}"#,
        ];
        assert!(opens_a_new_pi(&held(&sets)), "{sets:?}");
        for (more, why) in [
            ("NODE_OPTIONS=--require=/tmp/x.js", "code loaded into pi"),
            ("PATH=/tmp", "another pi found first"),
            ("PI_SESSION_ID=s-gone", "a session named"),
            ("PI_SESSION_STAYS_FILE=/tmp/x", "a name only begun alike"),
            ("PI_REALM=work", "a realm named"),
            ("PI_FENCE_STAGE_FOLDER=/tmp", "where the stage is kept"),
        ] {
            let mut sets = sets.to_vec();
            sets.push(more);
            assert!(!opens_a_new_pi(&held(&sets)), "{why}: {more}");
        }
        let mut reopening = held(&sets);
        reopening.pop();
        reopening.push("pi --session s-gone".to_owned());
        assert!(!opens_a_new_pi(&reopening), "a reopening behind them");
    }
}
