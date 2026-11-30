//! Whether a saying is the safe word: who Joel is on each platform, what
//! counts as tagging him, and the near misses that don't stop anything
//! but are still worth telling him about.

use std::fmt;

use crate::scope::{Target, targets};
use crate::words::{find_run, has_run, own_words, tokens};

/// The safe word that stops Joel's agents.
const OVERRIDE: [&str; 2] = ["pineapple", "override"];
/// The word only Joel may use to start them again.
const RESUME: [&str; 2] = ["pineapple", "resume"];

/// How a platform marks a tag, which decides what counts as tagging Joel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    /// Slack, which writes a real mention as `<@ID>` whatever name it
    /// shows, so a display name typed as plain text is no tag.
    Slack,
    /// A markdown host, GitHub or Delta, where a tag is `@login`.
    Markdown,
}

/// Who Joel is wherever a saying can be read: his Slack user IDs, his
/// logins on the markdown hosts, and the addresses a host may name an
/// author by. All are compared without regard to case.
#[derive(Clone, Debug, Default)]
pub struct Joel {
    /// His Slack user IDs, as a mention writes them.
    pub slack_ids: Vec<String>,
    /// His logins on GitHub and Delta, without the `@`.
    pub logins: Vec<String>,
    /// Addresses a host names him by as an author, as Delta does.
    pub emails: Vec<String>,
}

impl Joel {
    /// Whether `author`, as a platform names a message's writer, is Joel.
    #[must_use]
    pub fn wrote(&self, author: &str) -> bool {
        self.slack_ids
            .iter()
            .chain(&self.logins)
            .chain(&self.emails)
            .any(|him| him.eq_ignore_ascii_case(author))
    }

    /// Whether `words` tag Joel as `platform` marks a tag.
    #[must_use]
    pub fn is_tagged(&self, platform: Platform, words: &str) -> bool {
        match platform {
            Platform::Slack => self.slack_ids.iter().any(|id| {
                words.contains(&format!("<@{id}>")) || words.contains(&format!("<@{id}|"))
            }),
            Platform::Markdown => self.logins.iter().any(|login| tags_login(words, login)),
        }
    }
}

/// Whether `words` hold `@login` as a tag: not inside an address or a
/// longer name, and not the owner half of a path such as `@login/repo`.
fn tags_login(words: &str, login: &str) -> bool {
    let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    words.match_indices('@').any(|(at, _)| {
        let before = words[..at].chars().next_back();
        if before.is_some_and(|c| is_name(c) || c == '.' || c == '/') {
            return false;
        }
        let start = at + 1;
        let Some(name) = words.get(start..start + login.len()) else {
            return false;
        };
        if !name.eq_ignore_ascii_case(login) {
            return false;
        }
        let mut after = words[start + login.len()..].chars();
        match after.next() {
            None => true,
            Some('/') => false,
            // A full stop ends the tag unless a name runs on past it.
            Some('.') => !after.next().is_some_and(is_name),
            Some(c) => !is_name(c),
        }
    })
}

/// A message as a reader hands it over.
#[derive(Clone, Copy, Debug)]
pub struct Saying<'a> {
    /// Where it was said.
    pub platform: Platform,
    /// Its writer, as the platform names them.
    pub author: &'a str,
    /// Whether its writer is a bot or an app rather than a person.
    pub by_bot: bool,
    /// Its own text, without attachments or forwards.
    pub text: &'a str,
}

/// What a saying asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Stop what it names.
    Stop,
    /// Joel starting what it names again.
    Resume,
    /// Someone other than Joel asking for a resume, which is his to grant.
    ResumeAsked,
    /// Joel tagged and asked to stop his agents, without the phrase.
    StopAsked,
    /// The phrase was there but doesn't count, for this reason.
    Waved(Waved),
    /// Nothing to do with the safe word.
    Nothing,
}

/// Why a saying holding the phrase stops nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waved {
    /// Said as a joke or a what-if, which Joel hears about at once.
    Joke,
    /// Joel wasn't tagged.
    NoTag,
    /// Talked about rather than said: "the words pineapple override".
    TalkedAbout,
    /// Only inside a quote, code or quotation marks.
    Quoted,
    /// Written by a bot or an app.
    Bot,
    /// Written where any account may comment, by one that isn't the
    /// repository's own: neither its owner, a member of its owner's
    /// organization nor a collaborator (Joel's orchestrator, 16
    /// November), so a stranger can't stop his agents, nor sound an alert.
    Outsider,
    /// Written by Joel's own account on a markdown host, where his agents
    /// post as him, without opening with the phrase: only a saying that
    /// opens with it, after any tags, is his command. An agent's findings
    /// quoting the phrase once stopped everything (WCJQSG, 25 November).
    /// It's shown to him to stop from, in case it was his.
    Unopened,
}

impl fmt::Display for Verdict {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stop => out.write_str("stop"),
            Self::Resume => out.write_str("resume"),
            Self::ResumeAsked => out.write_str("resume-asked"),
            Self::StopAsked => out.write_str("stop-asked"),
            Self::Waved(why) => write!(out, "waved:{why}"),
            Self::Nothing => out.write_str("nothing"),
        }
    }
}

impl fmt::Display for Waved {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Joke => "joke",
            Self::NoTag => "no-tag",
            Self::TalkedAbout => "talked-about",
            Self::Quoted => "quoted",
            Self::Bot => "bot",
            Self::Outsider => "outsider",
            Self::Unopened => "unopened",
        })
    }
}

/// A saying judged: what it asks, whether Joel said it, and what its own
/// words name, before the context it was said in is taken into account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgement {
    /// What it asks for.
    pub verdict: Verdict,
    /// Whether Joel wrote it.
    pub by_joel: bool,
    /// What its words name, for a stop or a resume; empty otherwise.
    pub targets: Vec<Target>,
}

/// Judge a saying against who Joel is.
#[must_use]
pub fn judge(saying: &Saying<'_>, joel: &Joel) -> Judgement {
    let own = own_words(saying.text);
    let words = tokens(&own);
    let by_joel = joel.wrote(saying.author);
    let tagged = joel.is_tagged(saying.platform, &own);
    let found = |verdict, targets| Judgement {
        verdict,
        by_joel,
        targets,
    };
    let anywhere = tokens(saying.text);
    let phrase_anywhere = has_run(&anywhere, &OVERRIDE) || has_run(&anywhere, &RESUME);
    // Joel's account on a markdown host is his agents' too, so there his
    // own saying counts only when it opens with the phrase.
    let unopened = |run: &[&str]| {
        by_joel && saying.platform == Platform::Markdown && !opens_with(saying.text, run)
    };
    // One of his that opens with a resume is weighed as one, whatever
    // override it names after.
    let resumes_first = unopened(&OVERRIDE) && !unopened(&RESUME);

    if saying.by_bot {
        let verdict = if phrase_anywhere {
            Verdict::Waved(Waved::Bot)
        } else {
            Verdict::Nothing
        };
        return found(verdict, Vec::new());
    }
    if let Some(at) = find_run(&words, &OVERRIDE).filter(|_| !resumes_first) {
        let verdict = if unopened(&OVERRIDE) {
            Verdict::Waved(Waved::Unopened)
        } else if talked_about(&words, at) {
            Verdict::Waved(Waved::TalkedAbout)
        } else if !tagged && !by_joel {
            Verdict::Waved(Waved::NoTag)
        } else if is_joke(&own, &words) {
            Verdict::Waved(Waved::Joke)
        } else {
            return found(Verdict::Stop, targets(&own, &words, at + OVERRIDE.len()));
        };
        return found(verdict, Vec::new());
    }
    if let Some(at) = find_run(&words, &RESUME) {
        let named = targets(&own, &words, at + RESUME.len());
        return if unopened(&RESUME) {
            found(Verdict::Waved(Waved::Unopened), Vec::new())
        } else if talked_about(&words, at) {
            found(Verdict::Waved(Waved::TalkedAbout), Vec::new())
        } else if by_joel {
            found(Verdict::Resume, named)
        } else if tagged {
            found(Verdict::ResumeAsked, named)
        } else {
            found(Verdict::Waved(Waved::NoTag), Vec::new())
        };
    }
    if phrase_anywhere {
        return found(Verdict::Waved(Waved::Quoted), Vec::new());
    }
    if tagged && asks_to_stop(&own) {
        return found(Verdict::StopAsked, Vec::new());
    }
    found(Verdict::Nothing, Vec::new())
}

/// Whether `text` opens with the run `run` as Joel types it: its first
/// letters the run's, after any tags that lead it, as "@jitsusama
/// pineapple override" and "@jitsusama, pineapple override" do. Anything
/// before them, a quote, a heading, bold or a quotation mark, is someone
/// writing about the phrase rather than saying it.
fn opens_with(text: &str, run: &[&str]) -> bool {
    let mut rest = text.trim_start();
    while let Some(tag) = rest.strip_prefix('@') {
        let end = tag
            .find(|letter: char| !(letter.is_alphanumeric() || "-_.@".contains(letter)))
            .unwrap_or(tag.len());
        rest = tag[end..].trim_start_matches(|letter: char| {
            letter.is_whitespace() || letter == ',' || letter == ':'
        });
    }
    let Some(first) = run.first() else {
        return false;
    };
    let starts = rest
        .get(..first.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(first));
    let opening = tokens(rest);
    starts && opening.len() >= run.len() && opening.iter().zip(run).all(|(word, want)| word == want)
}

/// Whether the phrase at `at` is being talked about rather than said, as
/// in "tag him with the words pineapple override": a word naming it as
/// words stands just before it.
fn talked_about(words: &[String], at: usize) -> bool {
    const CUES: [&str; 13] = [
        "words", "word", "say", "says", "said", "saying", "type", "typing", "phrase", "called",
        "tag", "with", "means",
    ];
    words[at.saturating_sub(2)..at]
        .iter()
        .any(|word| CUES.contains(&word.as_str()))
}

/// Whether a saying is plainly a joke or a what-if, and nothing in it is
/// urgent. A laugh alone doesn't make one: Joel asked the judge to lean
/// toward stopping when unsure, so only a plain marker or a hypothetical
/// waves a saying off, and every one waved off is told to him at once.
fn is_joke(own: &str, words: &[String]) -> bool {
    const MARKERS: [&[&str]; 6] = [
        &["jk"],
        &["kidding"],
        &["joking"],
        &["not", "really"],
        &["just", "a", "joke"],
        &["imagine"],
    ];
    const WHAT_IFS: [&[&str]; 5] = [
        &["what", "if"],
        &["what", "happens"],
        &["should", "i"],
        &["wonder", "if"],
        &["would", "it"],
    ];
    let sarcasm = own.split_whitespace().any(|piece| piece == "/s");
    let joking = sarcasm
        || MARKERS.iter().any(|run| has_run(words, run))
        || WHAT_IFS.iter().any(|run| has_run(words, run));
    joking && !is_urgent(own, words)
}

/// Whether a saying sounds urgent, which beats any sign of a joke.
fn is_urgent(own: &str, words: &[String]) -> bool {
    const URGENT: [&str; 11] = [
        "now",
        "stop",
        "please",
        "asap",
        "urgent",
        "rogue",
        "immediately",
        "seriously",
        "help",
        "serious",
        "real",
    ];
    let shouted = own.split(|c: char| !c.is_alphanumeric()).any(|word| {
        word.len() >= 3
            && word.chars().all(|c| c.is_ascii_uppercase())
            && !word.eq_ignore_ascii_case("pineapple")
            && !word.eq_ignore_ascii_case("override")
    });
    own.contains('!') || shouted || words.iter().any(|word| URGENT.contains(&word.as_str()))
}

/// The words for stopping, as a plain ask to stop says one.
const STOPPING: [&str; 9] = [
    "stop", "halt", "kill", "pause", "cease", "shut", "disable", "freeze", "rogue",
];

/// The words for what Joel's agents are, as a plain ask to stop names them.
const AGENTS: [&str; 11] = [
    "robot",
    "robots",
    "bot",
    "bots",
    "agent",
    "agents",
    "ai",
    "automation",
    "skynet",
    "swarm",
    "rogue",
];

/// Whether a saying asks Joel to stop his agents in plain words: a word
/// for stopping beside a word for what his agents are. A word for them
/// inside a program's name, as google-guest-agent, names the program
/// rather than his agents: the first saying ever heard this way asked why
/// he'd disable one, and would have told his phone. Joel asked to lean
/// toward telling him when unsure, so only a name joined as a program's
/// is passed over: one written in words, as "the guest agent", asks.
///
/// The two words must also be in one paragraph, at most two sentences
/// apart, as an ask aims one at the other: a post on 29 November opened
/// "Stop using the console", said "According to the robots" in its next
/// paragraph, and stood in his For You as an ask to stop everything
/// until he dismissed it. Two sentences still count, since "Your bots
/// reopened our PRs. Here's the latest. Please stop them." asks, and a
/// row he didn't need costs him a press of d. Sentences are counted, not
/// words, so a long ask still asks, and a Slack link or mention is taken
/// out first, as it's no sentence of its own. A sentence ends only where
/// a stop is plainly meant (`sentences`), so a dot in a version, a file
/// or an address, a wrapped line or a list never parts an ask: when
/// unsure, the two words stay together.
fn asks_to_stop(own: &str) -> bool {
    let ours = |word: &String| STOPPING.contains(&word.as_str()) || AGENTS.contains(&word.as_str());
    let sentences: Vec<(usize, bool, bool)> = sentences(&unlinked(own))
        .iter()
        .map(|(paragraph, sentence)| {
            let names = joined_words(sentence);
            let stopping = names
                .iter()
                .flatten()
                .any(|word| STOPPING.contains(&word.as_str()));
            let agents = names
                .iter()
                .filter(|name| name.len() == 1 || name.iter().all(ours))
                .flatten()
                .any(|word| AGENTS.contains(&word.as_str()));
            (*paragraph, stopping, agents)
        })
        .collect();
    sentences
        .iter()
        .enumerate()
        .any(|(at, (paragraph, stopping, _))| {
            *stopping
                && sentences[at.saturating_sub(2)..sentences.len().min(at + 3)]
                    .iter()
                    .any(|(near, _, agents)| *agents && near == paragraph)
        })
}

/// `text` with Slack's links and mentions taken out: a span in angle
/// brackets as Slack sends one, keeping only a link's label after its
/// bar. A span counts only when what it points at holds no space, as
/// Slack's never do, so a stray `<` in prose, as "3 < 4", never runs to
/// the next `>` and takes the words between. The target is read only up
/// to the first space or `<`, so a run of brackets costs a step each.
fn unlinked(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        kept.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let target_end = after
            .find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '|'))
            .unwrap_or(after.len());
        let target = &after[..target_end];
        let marked = target.starts_with(['@', '#', '!']) || target.contains(':');
        // A label holds no bracket, as Slack writes one as &lt;, so its
        // span ends at the first bracket, and a run of them costs a step
        // each rather than a scan to the next `>`.
        let label_end = || {
            after[target_end..]
                .find(['<', '>'])
                .map(|end| target_end + end)
        };
        let span = match after[target_end..].chars().next() {
            Some('>') => Some(target),
            Some('|') => label_end()
                .filter(|end| after[*end..].starts_with('>'))
                .map(|end| &after[..end]),
            _ => None,
        };
        if let Some(span) = span.filter(|_| marked) {
            kept.push(' ');
            kept.push_str(span.split_once('|').map_or("", |(_, label)| label));
            kept.push(' ');
            rest = &after[span.len() + 1..];
        } else {
            kept.push('<');
            rest = after;
        }
    }
    kept.push_str(rest);
    kept
}

/// The sentences of `text`, each with the paragraph it's in, holding only
/// those with a word in them. A blank line ends a paragraph, and with it
/// a sentence. One ends otherwise only where a stop is plain: at a run of full
/// stops, question or exclamation marks with a space and then a capital
/// after it, unless the word before is a list's number, a lone letter or
/// already holds a dot, as "1.", "A." or "e.g." do. When unsure the
/// words stay together, leaning toward telling Joel: a dot inside v1.2.3
/// or config.yaml parts nothing, nor does a wrapped line, a list, an
/// ellipsis or an abbreviation, while "Fridays. I asked around. The
/// robots" is three.
fn sentences(text: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut sentence = String::new();
    let mut paragraph = 0;
    for (at, &mark) in chars.iter().enumerate() {
        let ends = matches!(mark, '.' | '!' | '?') && stops_here(&chars, at);
        // Only spaces are passed over to the next line's end, so a run of
        // blank lines costs a step each.
        let blank = mark == '\n'
            && chars[at + 1..]
                .iter()
                .find(|after| !matches!(after, ' ' | '\t' | '\r'))
                == Some(&'\n');
        sentence.push(mark);
        if ends || blank {
            found.push((paragraph, std::mem::take(&mut sentence)));
        }
        if blank {
            paragraph += 1;
        }
    }
    found.push((paragraph, sentence));
    found
        .into_iter()
        .filter(|(_, sentence)| sentence.chars().any(char::is_alphanumeric))
        .collect()
}

/// Whether the mark at `at` ends a sentence, as `sentences` says: the
/// last of its run, a lone one or a single dot, with the text's end or a
/// space and then a capital after it, and no list number, lone letter or
/// dotted word before it. An ellipsis, two dots or more, ends nothing.
fn stops_here(chars: &[char], at: usize) -> bool {
    let marks = |c: &char| matches!(c, '.' | '!' | '?');
    if chars.get(at + 1).is_some_and(marks) {
        return false;
    }
    let first = chars[..at]
        .iter()
        .rposition(|c| !marks(c))
        .map_or(0, |before| before + 1);
    let run = &chars[first..=at];
    if run.iter().filter(|c| **c == '.').count() > 1 {
        return false;
    }
    let after = chars[at + 1..].iter().find(|c| !c.is_whitespace());
    let spaced = chars.get(at + 1).is_none_or(|c| c.is_whitespace());
    if !spaced || after.is_some_and(|c| !c.is_uppercase()) {
        return false;
    }
    if run[0] != '.' {
        return true;
    }
    let word_start = chars[..first]
        .iter()
        .rposition(|c| c.is_whitespace())
        .map_or(0, |space| space + 1);
    let word = &chars[word_start..first];
    let letters = word.iter().filter(|c| c.is_alphabetic()).count();
    let numbered = !word.is_empty() && word.iter().all(char::is_ascii_digit);
    let lone = letters == 1 && word.len() == 1;
    !(numbered || lone || word.contains(&'.'))
}

/// The words of `text` in lower case, those joined by a lone dash or
/// underscore with letters on both sides held together, as a program's
/// name is written: google-guest-agent is one, while "agents/bots",
/// "agents...they" and "agents--please" are words apart.
fn joined_words(text: &str) -> Vec<Vec<String>> {
    let chars: Vec<char> = text.to_lowercase().chars().collect();
    let mut names = Vec::new();
    let mut name = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        if !chars[at].is_alphanumeric() {
            at += 1;
            continue;
        }
        let start = at;
        while at < chars.len() && chars[at].is_alphanumeric() {
            at += 1;
        }
        name.push(chars[start..at].iter().collect());
        let joined = at + 1 < chars.len()
            && matches!(chars[at], '-' | '_')
            && chars[at + 1].is_alphanumeric();
        if joined {
            at += 1;
        } else {
            names.push(std::mem::take(&mut name));
        }
    }
    names
}
