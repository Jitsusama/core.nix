//! A line of the talk as pi shows it. The model writes markdown, and
//! so may Joel: pi's screen shows a run between two stars in bold
//! and one between backticks in a string's colour, the marks gone,
//! where the record wrote the line as its source, stars and all
//! (Joel, 2026-12-11: ":Record mode looks fucking weird"). This
//! reads a line as pi's own reader shows it (pi-tui's markdown.js):
//!
//! - a heading is strong and bold, its hashes gone above its third
//!   depth, and the first depth is underlined;
//! - a run between `**` or `__` is bold, one between `*` or `_`
//!   slanted, one between backticks code, each without its marks;
//! - a list's mark is muted, a quote's angle a rule beside muted
//!   slanted words, and a line of three dashes a rule across;
//! - a fence's own line is the rule's ink, and what stands between
//!   two is set in two squares and read as written, mark for mark.
//!
//! A mark that nothing ends on its own line stays as written, so a
//! star in a sum or a path's wildcard is never taken for one. A
//! link and a table stay as written too: they aren't read yet.

/// The ink a run is written in, each a role of the theme's but the
/// first, which is its line's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Ink {
    #[default]
    Plain,
    Strong,
    Muted,
    Rule,
    Code,
}

/// How a run of a line's letters is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Face {
    pub ink: Ink,
    pub bold: bool,
    pub slanted: bool,
    pub under: bool,
}

impl Face {
    fn of(ink: Ink) -> Self {
        Self {
            ink,
            ..Self::default()
        }
    }

    /// This face with what the marks around a run say of it.
    fn worn(self, bold: bool, slanted: bool, code: bool) -> Self {
        Self {
            ink: if code { Ink::Code } else { self.ink },
            bold: self.bold || bold,
            slanted: self.slanted || slanted,
            under: self.under,
        }
    }
}

/// A line as it's shown: its letters, and the face of each run of
/// them by where the run ends.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Marked {
    pub text: String,
    runs: Vec<(usize, Face)>,
}

/// The widest a rule is drawn, as pi draws one.
const RULE: usize = 80;

impl Marked {
    /// A line of one face from end to end, which is its own.
    pub fn plain(text: &str) -> Self {
        let mut marked = Self::default();
        marked.push(text, Face::default());
        marked
    }

    /// A call's line: the tool's name strong and bold, as pi's
    /// screen titles a call, and what it was called with after it
    /// in the line's own ink.
    pub fn called(line: &str) -> Self {
        let name = line.find(' ').unwrap_or(line.len());
        let title = Face {
            ink: Ink::Strong,
            bold: true,
            ..Face::default()
        };
        let mut marked = Self::default();
        marked.push(&line[..name], title);
        marked.push(&line[name..], Face::default());
        marked
    }

    /// A note's line: when it was said and over which cell muted,
    /// its `lead`, and what was `said` after it in the line's own
    /// ink, so the eye runs down what was said.
    pub fn noted(lead: &str, said: &str) -> Self {
        let mut marked = Self::default();
        marked.push(lead, Face::of(Ink::Muted));
        marked.push(said, Face::default());
        marked
    }

    /// A line of markdown as pi shows it, in a row `room` squares
    /// wide. `fenced` is whether the line before it stood inside a
    /// fence, and is left as whether the next one does.
    pub fn of(line: &str, fenced: &mut bool, room: usize) -> Self {
        let mut marked = Self::default();
        let lead = line.len() - line.trim_start_matches(' ').len();
        let (inset, words) = line.split_at(lead);
        if words.starts_with("```") || words.starts_with("~~~") {
            *fenced = !*fenced;
            marked.push(line, Face::of(Ink::Rule));
        } else if *fenced {
            marked.push("  ", Face::default());
            marked.push(line, Face::default());
        } else if ruled(words) {
            marked.push(&"─".repeat(room.clamp(1, RULE)), Face::of(Ink::Rule));
        } else if let Some((hashes, title)) = headed(words) {
            let face = Face {
                ink: Ink::Strong,
                bold: true,
                under: hashes == 1,
                ..Face::default()
            };
            if hashes >= 3 {
                marked.push(&words[..=hashes], face);
            }
            marked.inline(title, face);
        } else if let Some(said) = words.strip_prefix('>') {
            let face = Face {
                ink: Ink::Muted,
                slanted: true,
                ..Face::default()
            };
            marked.push(inset, Face::default());
            marked.push("│ ", Face::of(Ink::Rule));
            marked.inline(said.trim_start(), face);
        } else {
            let mark = listed(words);
            marked.push(inset, Face::default());
            marked.push(&words[..mark], Face::of(Ink::Muted));
            marked.inline(&words[mark..], Face::default());
        }
        marked
    }

    /// The runs of the line from one of its bytes to another, each
    /// with its face: what a row of it holds.
    pub fn runs(&self, from: usize, to: usize) -> impl Iterator<Item = (Face, &str)> {
        let starts = std::iter::once(0).chain(self.runs.iter().map(|(end, _)| *end));
        let runs = starts.zip(&self.runs);
        runs.filter_map(move |(start, (end, face))| {
            let (start, end) = (start.max(from), (*end).min(to));
            (start < end).then(|| (*face, &self.text[start..end]))
        })
    }

    fn push(&mut self, letters: &str, face: Face) {
        if letters.is_empty() {
            return;
        }
        self.text.push_str(letters);
        match self.runs.last_mut() {
            Some((end, last)) if *last == face => *end = self.text.len(),
            _ => self.runs.push((self.text.len(), face)),
        }
    }

    /// Takes on `words` with the marks inside a line read: each run
    /// in `base`'s face but for what its marks say of it.
    fn inline(&mut self, words: &str, base: Face) {
        let letters: Vec<char> = words.chars().collect();
        let (mut bold, mut slanted, mut code) = (None, None, false);
        let mut run = String::new();
        let mut at = 0;
        while let Some(&letter) = letters.get(at) {
            let face = base.worn(bold.is_some(), slanted.is_some(), code);
            let twice = letters.get(at + 1) == Some(&letter);
            let pair = [letter; 2];
            let mark = if twice { &pair[..] } else { &pair[..1] };
            // What a mark does, and how many letters of the line it
            // is: none where it is no mark here.
            let turn = match letter {
                '`' if code => Some(Turn::Code(false)),
                _ if code => None,
                '`' if letters[at + 1..].contains(&'`') => Some(Turn::Code(true)),
                '\\' if letters.get(at + 1).is_some_and(char::is_ascii_punctuation) => {
                    Some(Turn::Said)
                }
                '*' | '_' if twice && bold == Some(letter) && closes(&letters, at, mark) => {
                    Some(Turn::Bold(None))
                }
                '*' | '_' if twice && bold.is_none() && opens(&letters, at, mark) => {
                    Some(Turn::Bold(Some(letter)))
                }
                '*' | '_' if slanted == Some(letter) && closes(&letters, at, &[letter]) => {
                    Some(Turn::Slanted(None))
                }
                '*' | '_' if !twice && slanted.is_none() && opens(&letters, at, mark) => {
                    Some(Turn::Slanted(Some(letter)))
                }
                _ => None,
            };
            let Some(turn) = turn else {
                run.push(letter);
                at += 1;
                continue;
            };
            self.push(&std::mem::take(&mut run), face);
            match turn {
                Turn::Code(on) => (code, at) = (on, at + 1),
                Turn::Bold(by) => (bold, at) = (by, at + 2),
                Turn::Slanted(by) => (slanted, at) = (by, at + 1),
                Turn::Said => {
                    run.push(letters[at + 1]);
                    at += 2;
                }
            }
        }
        self.push(&run, base.worn(bold.is_some(), slanted.is_some(), code));
    }
}

/// What a mark inside a line does to the run after it.
enum Turn {
    Code(bool),
    /// Bold from here by this mark, or no longer.
    Bold(Option<char>),
    Slanted(Option<char>),
    /// The letter after it is said as itself.
    Said,
}

/// Whether the `mark` at `at` starts a run: a letter follows it, the
/// same mark ends the run later in the line, and no letter stands
/// before an underscore, which is how a name's own are told.
fn opens(letters: &[char], at: usize, mark: &[char]) -> bool {
    let after = at + mark.len();
    let inside = |letter: &char| !letter.is_whitespace() && *letter != mark[0];
    let apart = mark[0] != '_' || at == 0 || !letters[at - 1].is_alphanumeric();
    letters.get(after).is_some_and(inside)
        && apart
        && (after + 1..letters.len()).any(|end| closes(letters, end, mark))
}

/// Whether the `mark` at `at` ends a run: a letter stands before it,
/// it is the whole of the stars or underscores there, and no letter
/// follows an underscore.
fn closes(letters: &[char], at: usize, mark: &[char]) -> bool {
    let after = letters.get(at + mark.len());
    let before = at.checked_sub(1).map(|before| letters[before]);
    letters[at..].starts_with(mark)
        && before.is_some_and(|before| !before.is_whitespace() && before != mark[0])
        && after != Some(&mark[0])
        && (mark[0] != '_' || after.is_none_or(|after| !after.is_alphanumeric()))
}

/// A heading's depth and its words: one to six hashes, then a space.
fn headed(words: &str) -> Option<(usize, &str)> {
    let hashes = words.len() - words.trim_start_matches('#').len();
    let title = words[hashes..].strip_prefix(' ')?;
    (1..=6).contains(&hashes).then_some((hashes, title.trim()))
}

/// Whether a line is a rule across: three or more of one of a dash,
/// a star or an underscore, and nothing else.
fn ruled(words: &str) -> bool {
    let of = |mark: char| words.len() >= 3 && words.chars().all(|letter| letter == mark);
    of('-') || of('*') || of('_')
}

/// How many bytes the mark a list's item opens with takes, its space
/// with it: a dash, star or plus, or a number with its dot or
/// bracket. None where the line opens with a word.
fn listed(words: &str) -> usize {
    let Some((mark, rest)) = words.split_once(' ') else {
        return 0;
    };
    let counts = |digits: &str| {
        (1..=3).contains(&digits.len()) && digits.bytes().all(|digit| digit.is_ascii_digit())
    };
    let numbered = mark.strip_suffix(['.', ')']).is_some_and(counts);
    if !rest.is_empty() && (matches!(mark, "-" | "*" | "+") || numbered) {
        mark.len() + 1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::broken::broken;

    const PLAIN: Face = Face {
        ink: Ink::Plain,
        bold: false,
        slanted: false,
        under: false,
    };
    const BOLD: Face = Face {
        bold: true,
        ..PLAIN
    };
    const SLANTED: Face = Face {
        slanted: true,
        ..PLAIN
    };
    const CODE: Face = Face {
        ink: Ink::Code,
        ..PLAIN
    };
    const MUTED: Face = Face {
        ink: Ink::Muted,
        ..PLAIN
    };
    const RULED: Face = Face {
        ink: Ink::Rule,
        ..PLAIN
    };

    /// A line outside a fence as its runs, in a row eighty wide.
    fn runs(line: &str) -> Vec<(Face, String)> {
        let marked = Marked::of(line, &mut false, 80);
        let runs = marked.runs(0, marked.text.len());
        runs.map(|(face, run)| (face, run.to_owned())).collect()
    }

    fn run(face: Face, letters: &str) -> (Face, String) {
        (face, letters.to_owned())
    }

    #[test]
    fn a_run_between_marks_is_drawn_as_pi_draws_it_and_its_marks_are_gone() {
        let bold = runs("**Main is at the 1432nd,** no red.");
        let wanted = [run(BOLD, "Main is at the 1432nd,"), run(PLAIN, " no red.")];
        assert_eq!(bold, wanted);
        let mixed = runs("Run `make gate` and *wait* for __it__, _please_.");
        let wanted = [
            run(PLAIN, "Run "),
            run(CODE, "make gate"),
            run(PLAIN, " and "),
            run(SLANTED, "wait"),
            run(PLAIN, " for "),
            run(BOLD, "it"),
            run(PLAIN, ", "),
            run(SLANTED, "please"),
            run(PLAIN, "."),
        ];
        assert_eq!(mixed, wanted);
        // A run inside another wears both, and code reads no mark.
        let both = Face { bold: true, ..CODE };
        let nested = runs("**see `a*b*c` here**");
        let wanted = [run(BOLD, "see "), run(both, "a*b*c"), run(BOLD, " here")];
        assert_eq!(nested, wanted);
    }

    #[test]
    fn a_mark_nothing_ends_and_a_names_own_underscores_stay_as_written() {
        for written in [
            "2 * 3 * 4 is 24",
            "every *.rs under src",
            "the entries_with flag and recalls_with beside it",
            "a ** b and a lone ` tick",
            "**unended bold",
            "snake_case_names_ stay",
        ] {
            assert_eq!(runs(written), [run(PLAIN, written)], "{written}");
        }
        let said = runs(r"a \*star\* said as itself");
        assert_eq!(said, [run(PLAIN, "a *star* said as itself")]);
    }

    #[test]
    fn a_heading_a_list_a_quote_and_a_rule_are_each_drawn_as_pi_draws_them() {
        let strong = Face {
            ink: Ink::Strong,
            bold: true,
            ..PLAIN
        };
        let first = Face {
            under: true,
            ..strong
        };
        assert_eq!(runs("# The gate"), [run(first, "The gate")]);
        assert_eq!(runs("## What ran"), [run(strong, "What ran")]);
        assert_eq!(runs("### Rooms"), [run(strong, "### Rooms")]);
        assert_eq!(runs("#9577 merged"), [run(PLAIN, "#9577 merged")]);
        // Hashes with no space after them head nothing.
        assert_eq!(runs("###"), [run(PLAIN, "###")]);
        assert_eq!(runs("###x"), [run(PLAIN, "###x")]);
        assert_eq!(runs("### "), [run(strong, "### ")], "no title");
        let item = [run(PLAIN, "  "), run(MUTED, "- "), run(BOLD, "Core:")];
        assert_eq!(runs("  - **Core:** two landed")[..3], item);
        let numbered = [run(MUTED, "12. "), run(PLAIN, "Then merge.")];
        assert_eq!(runs("12. Then merge."), numbered);
        assert_eq!(runs("- "), [run(PLAIN, "- ")], "a dash and no item");
        let quiet = Face {
            slanted: true,
            ..MUTED
        };
        let quoted = [run(RULED, "│ "), run(quiet, "small and quick")];
        assert_eq!(runs("> small and quick"), quoted);
        assert_eq!(runs("---"), [run(RULED, &"─".repeat(80))]);
        let narrow = Marked::of("***", &mut false, 12);
        assert_eq!(narrow.text, "─".repeat(12), "no wider than its row");
        assert_eq!(runs("--"), [run(PLAIN, "--")], "two dashes are words");
    }

    #[test]
    fn what_stands_between_two_fences_is_set_in_and_read_as_written() {
        let mut fenced = false;
        let mut shown = Vec::new();
        for line in ["```rust", "let a = b * c * d;", "  **x**", "```", "*done*"] {
            let marked = Marked::of(line, &mut fenced, 80);
            let runs = marked.runs(0, marked.text.len());
            shown.push(
                runs.map(|(face, run)| (face, run.to_owned()))
                    .collect::<Vec<_>>(),
            );
        }
        let wanted = [
            vec![run(RULED, "```rust")],
            vec![run(PLAIN, "  let a = b * c * d;")],
            vec![run(PLAIN, "    **x**")],
            vec![run(RULED, "```")],
            vec![run(SLANTED, "done")],
        ];
        assert_eq!(shown, wanted);
        assert!(!fenced, "the second fence ended the first");
    }

    #[test]
    fn a_row_of_a_line_holds_the_runs_between_its_two_ends() {
        let marked = Marked::of("one **two three** four", &mut false, 80);
        assert_eq!(marked.text, "one two three four");
        let row: Vec<_> = marked.runs(0, 7).collect();
        assert_eq!(row, [(PLAIN, "one "), (BOLD, "two")]);
        let row: Vec<_> = marked.runs(8, 18).collect();
        assert_eq!(row, [(BOLD, "three"), (PLAIN, " four")]);
        let whole = Marked::plain("bash make gate");
        let row: Vec<_> = whole.runs(5, 9).collect();
        assert_eq!(row, [(PLAIN, "make")]);
        // A call is titled by its tool's name, whatever follows it.
        let title = Face {
            ink: Ink::Strong,
            bold: true,
            ..PLAIN
        };
        let call = Marked::called("bash make **gate**");
        let row: Vec<_> = call.runs(0, call.text.len()).collect();
        assert_eq!(row, [(title, "bash"), (PLAIN, " make **gate**")]);
        let bare = Marked::called("standing");
        let row: Vec<_> = bare.runs(0, 8).collect();
        assert_eq!(row, [(title, "standing")]);
    }

    #[test]
    fn a_row_broken_inside_a_run_of_wide_letters_ends_between_two_of_them() {
        // A row cut inside a letter of several bytes would end the
        // record's program, not a row: each row is sliced of the line.
        let line = "**naïve — 日本語を読む 🎉 façade** *über* `→` then";
        let marked = Marked::of(line, &mut false, 80);
        // A break takes the blanks it fell on, so the blanks aren't
        // counted here: the breaking's own cases hold what it keeps.
        let letters = |text: &str| text.replace(' ', "");
        for cells in 1..=marked.text.len() {
            let rows = broken(&marked.text, cells);
            let read: String = rows
                .iter()
                .flat_map(|row| marked.runs(row.from, row.to))
                .map(|(_, run)| run)
                .collect();
            assert_eq!(letters(&read), letters(&marked.text), "at {cells} squares");
        }
    }
}
