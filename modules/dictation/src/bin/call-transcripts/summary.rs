//! Sums a call up from its transcript in nothing but its own words: a
//! language model picks the lines worth reading and the words in each
//! worth keeping, and code copies those words from the line, so every
//! quote is what was said, by whom and when.
//!
//! Every earlier summarizer wrote sentences of its own, and each bent or
//! made up what was said (Phi-3.5 and Qwen3-8B on the NPU, Qwen3-14B on
//! the processor, and Gemma 4's own sentences, judged by itself), and a
//! wrong summary is worse than none. So the model here writes nothing
//! that's kept: it names lines by number, and its copy of a line's words
//! is kept only where code finds those words, in order, in that line.
//!
//! It asks for those in three narrow passes, as the prototype that held
//! on the Chad and Mohit calls did (2026-11-03):
//!
//! 1. Pick: a part of the call as numbered lines, and which numbers
//!    matter for someone who missed it.
//! 2. Quote: each picked line, with the lines around it, and the words
//!    in it that carry its point, found in the line or dropped.
//! 3. Keep: whether the quote alone says something worth knowing and
//!    reads clearly without the lines around it, the whole line in view,
//!    leaving out small talk and pay. It can only drop a quote.
//!
//! Each part keeps about a quote for every two minutes it lasts, taken
//! in the order the pick ranks its lines, so a long call reads in a few
//! minutes and what's cut is what mattered least.
//!
//! Before those, each part is asked by itself for the lines where
//! something is decided or someone is to do something, and a quote
//! from one that says so stands first in the summary, under words of
//! its own that say it was said. Read against their transcripts (2026-12-16), five summaries
//! of Joel's calls held no line that wasn't said and told nobody who
//! missed the call what was decided or what came next, the larger
//! model's as the smaller's: of 84 turns in them with words that settle
//! something, 11 were quoted, and stood unmarked among the rest.
//! Such a quote stands first only where its words name what they're
//! about (`summary_names.rs`) and two verdicts bear it out, since with
//! one, 16 of the 40 lines that stood first on four of his calls said
//! a decision, a task or what happens next.
//!
//! Long because the passes, the words each is asked in and the code
//! that holds a quote to its line are read against one another: a
//! prompt's wording is only right beside what takes its answer.
//!
//! What a speaker reports someone else saying is dropped by code before
//! the keep pass, from the words just before the quote, reaching back
//! into the speaker's line before (she said, he was like), from she's
//! like inside it, and from the speaker called by their own name (Joel,
//! you keep...), since the model passed such quotes as the speaker's own
//! on the Chad call.

use std::fmt::Write as _;

use dictation::transcript::{OTHERS, unnamed};

/// The most of a call's words one pick is asked over, in characters:
/// about a thousand tokens, which Gemma read whole and picked well from.
const PART_CHARS: usize = 4000;

/// How many lines a part's pick is asked for. Asked for eight, Gemma
/// passed over a speaker's news (an illness, a review on Thursday) that
/// mattered.
const MOST_PICKS: usize = 10;

/// How many of a part's picks are taken. Asked for eight, Gemma named
/// up to seventeen; past a few more, they cost time and add little.
const MOST_TAKEN: usize = 14;

/// How long of a call each quote kept stands for, in seconds. Kept
/// wherever a pick passed, the Chad call's 91 minutes gave 101 quotes,
/// too many to read.
const SECONDS_PER_QUOTE: u64 = 120;

/// A line of fewer words than this makes no point worth a quote.
const FEWEST_WORDS: usize = 6;

/// How many words a quote is asked to keep.
const MOST_QUOTE_WORDS: usize = 20;

/// How many it may keep: a longer copy is still the speaker's words, and
/// one past this is cut short, marked so.
const MOST_QUOTE_WORDS_TAKEN: usize = 30;

/// How many more words a quote of what comes of the call is asked for
/// and may keep: its sentence whole, so it says who does what.
const MORE_WORDS_OF_WHAT_COMES: usize = 10;

/// How many lines of a part are taken as saying what comes of the
/// call, beside the part's other quotes.
const MOST_COMES: usize = 3;

/// How many of the lines a part's answer names are asked about for
/// those, so a model that names every line costs a part no more than
/// this many lines copied, twice where a copy isn't the line's, and
/// judged, twice where the first verdict is yes. A line too short to
/// quote is never asked about and isn't counted: agreement is often
/// a few words, named before the sentence that says what was agreed.
const MOST_COMES_TRIED: usize = 5;

/// How many of a line's words a quote may skip between two it keeps, as
/// filler left out, each skip shown by an ellipsis. Where the model's
/// copy says it left words out with an ellipsis of its own, any number
/// may be, since the summary shows that gap as one too.
const MOST_SKIPPED: usize = 3;

/// How many of a line's words before a quote are looked at for a speaker
/// telling what someone else said.
const REPORT_REACH: usize = 6;

/// The words that tell what someone said, after who said it: she said.
const REPORTING: [&str; 5] = ["said", "says", "told", "asked", "goes"];

/// The words before a reporting word that name nobody else: the speaker
/// in their own words (I was like, I went and said) or no one (it goes,
/// that said).
const OWN: [&str; 10] = [
    "i", "we", "and", "then", "it", "that", "this", "there", "which", "what",
];

/// Someone else, said with what they said: she's like.
const SOMEONE_LIKE: [&str; 3] = ["she's", "he's", "they're"];

/// The answer each pass is given room for, in tokens.
const PICK_TOKENS: usize = 80;
const QUOTE_TOKENS: usize = 70;
const VERDICT_TOKENS: usize = 3;

/// What the summary says of itself, so nobody reads a quote as more
/// than it is.
pub const HOW_MADE: &str = "These are the lines a language model on this laptop picked as \
    worth reading, each copied word for word from the transcript.";

/// What a summary made with the smaller model says of itself in place
/// of [`HOW_MADE`], so nobody reads its picks as the larger one's: on
/// the one meeting both were read on (2026-12-15) it picked fewer of
/// the lines where something was settled. It says nothing of why the
/// larger didn't, which is the journal's to say: it may have had no
/// memory to load into, or failed.
pub const HOW_MADE_BY_THE_SMALLER: &str = "These are the lines a smaller language model on this \
    laptop picked as worth reading, in the larger one's place, each copied word for word \
    from the transcript.";

/// What a summary with no line picked says.
const NONE_KEPT: &str = "- No line was picked as worth reading.";

/// What stands over the quotes that say what comes of the call, where
/// there are some. It says they were said, not that it is so: one
/// speaker's words and a model's yes, said twice, are all that put a
/// line here.
const WHAT_COMES: &str = "Said about what was decided, or who is to do what:";

/// What stands over the other quotes then.
const THE_REST: &str = "What else was said:";

/// What a quote kept tells its reader: what comes of the call (a thing
/// decided, or who is to do what) or something else worth knowing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Comes,
    Known,
}

impl Kind {
    /// How many words a quote of this kind is asked to keep.
    const fn asked_words(self) -> usize {
        match self {
            Self::Comes => MOST_QUOTE_WORDS + MORE_WORDS_OF_WHAT_COMES,
            Self::Known => MOST_QUOTE_WORDS,
        }
    }

    /// How many it may keep.
    const fn most_words(self) -> usize {
        match self {
            Self::Comes => MOST_QUOTE_WORDS_TAKEN + MORE_WORDS_OF_WHAT_COMES,
            Self::Known => MOST_QUOTE_WORDS_TAKEN,
        }
    }

    /// The room its copy is given, in tokens: two more for each word
    /// more, so a longer copy isn't cut off inside a word and lost.
    const fn tokens(self) -> usize {
        match self {
            Self::Comes => QUOTE_TOKENS + 2 * MORE_WORDS_OF_WHAT_COMES,
            Self::Known => QUOTE_TOKENS,
        }
    }
}

/// One paragraph of a transcript: who said it, when, and what.
#[derive(Debug, PartialEq)]
pub struct Said {
    pub who: String,
    pub stamp: String,
    pub text: String,
}

/// The paragraphs of a transcript as transcript.rs writes them,
/// `**Who**, 1:23: what was said`.
pub fn lines(transcript: &str) -> Vec<Said> {
    transcript
        .split("\n\n")
        .filter_map(|paragraph| {
            let (who, rest) = paragraph.trim().strip_prefix("**")?.split_once("**, ")?;
            let (stamp, text) = rest.split_once(": ")?;
            let timed = !stamp.is_empty()
                && stamp
                    .split(':')
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
            timed.then(|| Said {
                who: who.to_owned(),
                stamp: stamp.to_owned(),
                text: text.split_whitespace().collect::<Vec<_>>().join(" "),
            })
        })
        .collect()
}

/// What a transcript says first of who the others were, as transcript.rs
/// writes it: the paragraphs after its heading and before its first line
/// said, where it says who was on the call and what its voices are.
fn notes(transcript: &str) -> Vec<&str> {
    transcript
        .split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .skip_while(|paragraph| paragraph.starts_with('#'))
        .take_while(|paragraph| !paragraph.starts_with("**") && !paragraph.starts_with('#'))
        .collect()
}

/// The summary of the call `transcript` writes down, titled `title`,
/// asking `ask` each question with the most tokens its answer may take.
/// It says of itself `how` it was made, [`HOW_MADE`] or what the model
/// asked has in its place. Joel is called `me` where that's known, as it is to the daemon that
/// wrote the transcript, so a voice of theirs named by who was in the
/// Meet is never taken for him; where it isn't, he's guessed. The others
/// on it are called `them` where the call knows who they are, and Others
/// where it doesn't.
///
/// # Errors
///
/// When `ask` fails, as it does once it's stopped; nothing is written
/// then, since a summary of part of a call reads as the whole.
pub fn summarize_as(
    ask: &mut dyn FnMut(&str, usize) -> Result<String, String>,
    how: &str,
    title: &str,
    me: Option<&str>,
    them: Option<&str>,
    transcript: &str,
) -> Result<String, String> {
    let mut said = lines(transcript);
    // Unknown, Joel is whoever isn't them, by name, as Others or as a
    // voice told apart, since a transcript can open with their line.
    let me = me
        .or_else(|| {
            said.iter()
                .map(|line| line.who.as_str())
                .find(|who| !unnamed(who) && Some(*who) != them)
        })
        .unwrap_or("Me")
        .to_owned();
    if let Some(them) = them {
        for line in said.iter_mut().filter(|line| line.who == OTHERS) {
            them.clone_into(&mut line.who);
        }
    }
    let theirs = |line: &&Said| them.is_none() && line.who != me && line.who != OTHERS;
    let voiced = said.iter().any(|line| theirs(&line));
    let named = said.iter().any(|line| theirs(&line) && !unnamed(&line.who));
    let call = Call {
        said: &said,
        me,
        them: them.map(str::to_owned),
        voiced,
        named,
    };
    let parts = parts(&said, PART_CHARS);
    let mut kept = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let end = parts
            .get(at + 1)
            .map_or(&said[said.len() - 1], |next| &said[next[0]]);
        let lasts = seconds(&end.stamp).saturating_sub(seconds(&said[part[0]].stamp));
        let room = ((lasts + SECONDS_PER_QUOTE / 2) / SECONDS_PER_QUOTE).max(1);
        // What comes of the call first, asked for by itself and not
        // counted against the part's room: a call hands things out in
        // a few minutes of it, most often its last.
        let answer = ask(&call.comes_prompt(part), PICK_TOKENS)?;
        let mut comes = 0;
        let named = chosen_of(&answer, part).into_iter();
        for index in named
            .filter(|&index| call.says_enough(index))
            .take(MOST_COMES_TRIED)
        {
            if comes == MOST_COMES {
                break;
            }
            if let Some(quote) = call.quote(ask, index, Kind::Comes)? {
                kept.push((index, Kind::Comes, quote));
                comes += 1;
            }
        }
        let answer = ask(&call.pick_prompt(part), PICK_TOKENS)?;
        let chosen = chosen_of(&answer, part);
        let mut taken = 0;
        for index in chosen.into_iter().take(MOST_TAKEN) {
            if taken == room {
                break;
            }
            if kept.iter().any(|(at, _, _)| *at == index) {
                continue;
            }
            if let Some(quote) = call.quote(ask, index, Kind::Known)? {
                kept.push((index, Kind::Known, quote));
                taken += 1;
            }
        }
    }
    kept.sort_unstable_by_key(|(index, _, _)| *index);
    let of = |kind| -> Vec<&str> {
        let quotes = kept.iter().filter(|(_, its, _)| *its == kind);
        quotes.map(|(_, _, quote)| quote.as_str()).collect()
    };
    let (comes, known) = (of(Kind::Comes), of(Kind::Known));
    let mut summary = String::new();
    // On one line, as the call's file heads it, since a calendar title
    // can hold line breaks, and a line of it left under the Summary
    // heading could pass for the Transcript's.
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if !title.is_empty() {
        let _ = write!(summary, "# {title}\n\n");
    }
    let _ = write!(summary, "{how}\n\n");
    // Their name is only as sure as where it came from, so the summary
    // says so as the transcript does.
    for note in notes(transcript) {
        let _ = write!(summary, "{note}\n\n");
    }
    // What comes of the call stands first, under its own words, so a
    // reader finds it without reading every line; where no quote says
    // so, the quotes stand as one list with nothing over them.
    if kept.is_empty() {
        summary.push_str(NONE_KEPT);
    } else if comes.is_empty() {
        summary.push_str(&known.join("\n"));
    } else {
        let _ = write!(summary, "{WHAT_COMES}\n\n{}", comes.join("\n"));
        if !known.is_empty() {
            let _ = write!(summary, "\n\n{THE_REST}\n\n{}", known.join("\n"));
        }
    }
    Ok(summary)
}

/// A call's lines, what Joel is called in them, who the others are
/// where the call knows, whether their voices are told apart, and
/// whether some of those are named.
struct Call<'a> {
    said: &'a [Said],
    me: String,
    them: Option<String>,
    voiced: bool,
    named: bool,
}

impl Call<'_> {
    /// Who a line is said to: Joel for the others' lines, the others for
    /// his. Their names are never guessed from a meeting's title.
    fn listener(&self, speaker: &str) -> String {
        if speaker == self.me {
            self.them.clone().unwrap_or_else(|| "the others".to_owned())
        } else {
            self.me.clone()
        }
    }

    /// What the others' lines are under, or what they are together when
    /// their voices are told apart.
    fn others(&self) -> &str {
        match &self.them {
            Some(them) => them,
            None if self.voiced => "the others",
            None => OTHERS,
        }
    }

    /// Who the call is between, for a prompt.
    fn between(&self) -> String {
        match &self.them {
            Some(them) => format!("a call between {} and {them}", self.me),
            None if self.named => format!(
                "a call between {} and the others on it, whose voices are told apart by how \
                 they sound and called by name where only that person was in the Meet as it \
                 spoke, Voice 1, Voice 2 and so on where not, or {OTHERS} where none was sure",
                self.me
            ),
            None if self.voiced => format!(
                "a call between {} and the others on it, whose voices are called Voice 1, \
                 Voice 2 and so on by how they sound, or {OTHERS} where none was sure",
                self.me
            ),
            None => format!(
                "a call between {} and the others on it, called {OTHERS}",
                self.me
            ),
        }
    }

    /// Whether the line `index` has the words to be quoted, so the
    /// model is asked about it at all.
    fn says_enough(&self, index: usize) -> bool {
        self.said[index].text.split_whitespace().count() >= FEWEST_WORDS
    }

    /// The line `index` as a quote to keep, or nothing when the model
    /// finds no point in it, its copy isn't the line's, the words are
    /// someone else's, or they aren't worth keeping.
    fn quote(
        &self,
        ask: &mut dyn FnMut(&str, usize) -> Result<String, String>,
        index: usize,
        kind: Kind,
    ) -> Result<Option<String>, String> {
        let line = &self.said[index];
        if !self.says_enough(index) {
            return Ok(None);
        }
        let most = kind.most_words();
        let answer = ask(&self.quote_prompt(index, kind), kind.tokens())?;
        // Read as a copy first: a sentence asked for whole starts where
        // it starts, and one that opens on None (None of this ships
        // until...) is the line's words, where a refusal's aren't.
        let mut quote = quoted(&line.text, &answer, most);
        if quote.is_none() {
            if none(&answer) {
                return Ok(None);
            }
            // Asked once more, since the Chad call's review on Thursday
            // was lost to a copy that left words out unmarked.
            let again = ask(&self.again_prompt(index, kind, &answer), kind.tokens())?;
            quote = quoted(&line.text, &again, most);
        }
        let Some(Quote {
            words,
            reported: false,
            start,
        }) = quote
        else {
            return Ok(None);
        };
        if self.told_before(index, start) || named(&words, &line.who) {
            return Ok(None);
        }
        let borne = match kind {
            // Code first, which costs no question, then the second
            // verdict only on what the first bore out.
            Kind::Comes => {
                names::its_thing(&words)
                    && yes(ask, &self.comes_of_it_prompt(index, &words))?
                    && yes(ask, &self.to_come_prompt(index, &words))?
            }
            Kind::Known => yes(ask, &self.keep_prompt(index, &words))?,
        };
        Ok(borne.then(|| {
            format!(
                "- {}, to {}: \"{words}\" [{}]",
                line.who,
                self.listener(&line.who),
                line.stamp
            )
        }))
    }

    /// Whether a quote starting `start` words into line `index` follows
    /// its speaker telling what someone else said at the end of their
    /// line before: on the Chad call, "she's like but also", then "Yeah,
    /// you're autistic" in the next.
    fn told_before(&self, index: usize, start: usize) -> bool {
        if start >= REPORT_REACH {
            return false;
        }
        let who = &self.said[index].who;
        let Some(before) = self.said[..index]
            .iter()
            .rev()
            .find(|line| &line.who == who)
        else {
            return false;
        };
        let mut words = plain_words(&before.text);
        words.extend(plain_words(&self.said[index].text).into_iter().take(start));
        reported(&words[words.len().saturating_sub(REPORT_REACH)..])
    }

    fn shown(&self, index: usize) -> String {
        let line = &self.said[index];
        format!("L{index} [{}] {}: {}", line.stamp, line.who, line.text)
    }

    fn pick_prompt(&self, part: &[usize]) -> String {
        let numbered: Vec<String> = part.iter().map(|&index| self.shown(index)).collect();
        format!(
            "These are numbered lines from {}.\n\n{}\n\nWhich lines matter most for someone \
             who missed the call: news about someone's health, work or plans, what {them} \
             told {me}, what {me} told them, every request, offer or worry, and every line \
             where someone says they or another will do something? Skip greetings, filler and \
             small talk. Answer with at most {MOST_PICKS} line numbers like L12, the most \
             important first, separated by commas, and nothing else.",
            self.between(),
            numbered.join("\n"),
            me = self.me,
            them = self.others(),
        )
    }

    /// The lines around a line, for a prompt: the two before, the line
    /// marked, and the one after.
    fn around(&self, index: usize) -> String {
        let mut shown: Vec<String> = (index.saturating_sub(2)..index)
            .map(|at| self.shown(at))
            .collect();
        shown.push(format!(">>> {}", self.shown(index)));
        if index + 1 < self.said.len() {
            shown.push(self.shown(index + 1));
        }
        shown.join("\n")
    }

    /// Which of a part's lines say what comes of the call, asked apart
    /// from which matter most: asked together, the lines where
    /// something was settled or handed out were few among the picks.
    fn comes_prompt(&self, part: &[usize]) -> String {
        let numbered: Vec<String> = part.iter().map(|&index| self.shown(index)).collect();
        format!(
            "From {}, these are numbered lines.\n\n{}\n\nIn which lines is something decided \
             or agreed, does someone say what they or another will do, or does someone ask \
             another to do something? Skip lines about the call itself, such as who speaks \
             next. Answer with at most {MOST_COMES} line numbers like L12, the clearest \
             first, separated by commas, and nothing else, or NONE if no line does.",
            self.between(),
            numbered.join("\n"),
        )
    }

    fn quote_prompt(&self, index: usize, kind: Kind) -> String {
        let speaker = &self.said[index].who;
        let (wanted, unless) = match kind {
            Kind::Comes => (
                format!(
                    "the whole sentence in which {speaker} says what is decided or who will \
                     do what"
                ),
                "says neither",
            ),
            Kind::Known => (
                format!("the words that carry the point {speaker} makes"),
                "makes no clear point",
            ),
        };
        format!(
            "From {}, the lines before, the marked line, and the line after:\n\n{}\n\nCopy, \
             word for word from the marked line, {wanted}, at most {} words. You may leave \
             out filler such as you know, I mean, like or um, but change no word and add \
             none. Answer with the copied words only, or NONE if the line {unless}.",
            self.between(),
            self.around(index),
            kind.asked_words(),
        )
    }

    /// The quote question again, after a copy that wasn't the line's.
    fn again_prompt(&self, index: usize, kind: Kind, answer: &str) -> String {
        format!(
            "{}\n\nIt was answered \"{answer}\", which isn't the marked line's words as \
             written. Copy one unbroken run of the marked line's words, exactly as written, \
             leaving none out, at most {} words. Answer with the copied words only, or NONE.",
            self.quote_prompt(index, kind),
            kind.asked_words(),
        )
    }

    /// Whether a quote says what comes of the call, asked of the quote
    /// alone with its line in view, so a line the pick named for a
    /// word in it (a part that decides, a will that's a wish) is
    /// dropped: what stands under those words has to be that. It is
    /// told to answer yes only where the words state it, since asked
    /// whether they say something is decided, Gemma 4 E4B passed
    /// nine lines of nineteen that didn't on one meeting. Told as
    /// well to refuse small talk and a quote that leaves out words
    /// that turn its line, it refused that meeting's main decision,
    /// so it isn't told that.
    fn comes_of_it_prompt(&self, index: usize, quote: &str) -> String {
        let line = &self.said[index];
        format!(
            "From {}, {} said: \"{}\"\n\nQuoted from it: \"{quote}\"\n\nAnswer YES only if \
             the quoted words alone state a decision that was reached, a task someone takes \
             on or is given, or what will happen after the call. Answer NO if they only \
             describe, explain or wonder, if they are about the call itself, such as who \
             speaks or presents next or moving on, if they are garbled, are about pay, money \
             or a raise, or can't be understood without the lines around them, such as a \
             they or that with nothing it points to.",
            self.between(),
            line.who,
            line.text,
        )
    }

    /// Whether a quote the verdict before bore out is of something
    /// still to come, asked of the quote by itself in other words, so
    /// the two err apart. Of 62 quotes read by hand (a public
    /// meeting's and ones written as calls are spoken, 2026-12-16),
    /// 20 said a decision, a task or what happens next, 36 didn't and
    /// 6 could be read either way. That verdict alone kept 18 of the
    /// 20 and let 10 of the 36 by; with this one the same 18 are kept
    /// and 7 let by, 5 of them agreements that name nothing, which
    /// code drops before either is asked. This one alone let 18 by,
    /// so it's asked second, and only of what the first passed. Its
    /// ask refuses a question and not a request: of 4 tasks asked of
    /// someone as a question it kept all 4.
    fn to_come_prompt(&self, index: usize, quote: &str) -> String {
        format!(
            "On a call, {} said: \"{quote}\"\n\nAnswer YES only if these words are about \
             something still to be done or something just decided. Answer NO if they tell \
             of something that already happened, explain how or why something is, give an \
             opinion, ask or wonder, joke, or say goodbye.",
            self.said[index].who,
        )
    }

    /// Whether a quote is worth showing, asked with the whole line in
    /// view, so a quote that drops what turns its meaning is seen to.
    /// Asked for a point worth knowing and the speaker's own view, Gemma
    /// turned down plain news (a review on Thursday, an offer to help) on
    /// the Chad call, so it's asked what someone would learn, and what
    /// would make a quote unfit, rather than whether it's a view.
    fn keep_prompt(&self, index: usize, quote: &str) -> String {
        let line = &self.said[index];
        format!(
            "From {}, {} said: \"{}\"\n\nQuoted from it: \"{quote}\"\n\nWould someone who \
             missed the call learn something from the quoted words alone: news, a worry, a \
             plan, a request, an offer or a view? Answer NO if the quoted words are small \
             talk, are garbled, are about pay, money or a raise, or can't be understood \
             without the lines around them, such as a they or that with nothing it points to. \
             Otherwise answer YES.",
            self.between(),
            line.who,
            line.text,
        )
    }
}

/// Whether the model answers `prompt` yes.
fn yes(
    ask: &mut dyn FnMut(&str, usize) -> Result<String, String>,
    prompt: &str,
) -> Result<bool, String> {
    let verdict = ask(prompt, VERDICT_TOKENS)?;
    // Gemma sometimes answers in bold, **NO**.
    let verdict = verdict.trim().trim_matches('*').trim().to_uppercase();
    Ok(verdict.starts_with("YES"))
}

/// The lines of `part` an answer names, each once, in the answer's order.
fn chosen_of(answer: &str, part: &[usize]) -> Vec<usize> {
    let mut chosen: Vec<usize> = Vec::new();
    for index in numbers(answer) {
        if part.contains(&index) && !chosen.contains(&index) {
            chosen.push(index);
        }
    }
    chosen
}

/// The lines cut into parts of about `most` characters of what was said,
/// by index, every line in one part.
fn parts(said: &[Said], most: usize) -> Vec<Vec<usize>> {
    let mut parts = Vec::new();
    let mut part = Vec::new();
    let mut size = 0;
    for (index, line) in said.iter().enumerate() {
        if !part.is_empty() && size + line.text.len() > most {
            parts.push(std::mem::take(&mut part));
            size = 0;
        }
        part.push(index);
        size += line.text.len();
    }
    if !part.is_empty() {
        parts.push(part);
    }
    parts
}

/// How far into a call a stamp, 1:05:28 or 3:14, is, in seconds.
fn seconds(stamp: &str) -> u64 {
    stamp
        .split(':')
        .fold(0, |sum, part| sum * 60 + part.parse::<u64>().unwrap_or(0))
}

/// Whether an answer that isn't a copy of its line says the line makes
/// no point: nothing, or the word none first, in bold or quotes as
/// Gemma sometimes writes it, with or without its reason after.
fn none(answer: &str) -> bool {
    let marks = ['"', '*', '\u{201c}', '\u{201d}'];
    let answer = answer.trim().trim_start_matches(marks);
    let word = answer.get(..4);
    let more = answer.get(4..).unwrap_or_default();
    answer.is_empty()
        || word.is_some_and(|word| word.eq_ignore_ascii_case("none"))
            && !more.starts_with(char::is_alphabetic)
}

/// Whether a quote calls its own speaker by name, as in "Joel, you keep
/// giving them fuel" or "it's like Joel" said by Joel: words someone
/// else said to them, as Joel told his wife's on the Chad call.
fn named(quote: &str, speaker: &str) -> bool {
    if unnamed(speaker) {
        return false;
    }
    let Some(name) = speaker.split_whitespace().next().map(plain) else {
        return false;
    };
    let spans = spans(quote);
    spans.iter().enumerate().any(|(at, &(a, b))| {
        plain(&quote[a..b]) == name
            && (quote[b..].starts_with(',')
                || at.checked_sub(1).is_some_and(|before| {
                    plain(&quote[spans[before].0..spans[before].1]) == "like"
                }))
    })
}

/// The line numbers an answer names, as L12, in the order it names them.
fn numbers(answer: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut rest = answer;
    while let Some(at) = rest.find('L') {
        rest = &rest[at + 1..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(number) = digits.parse() {
            found.push(number);
        }
    }
    found
}

/// A word as it's compared: lowercase, with a typeset apostrophe as a
/// plain one.
fn plain(word: &str) -> String {
    word.to_lowercase().replace('\u{2019}', "'")
}

/// Where each of `text`'s words is, a word being letters, digits and
/// apostrophes.
fn spans(text: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices() {
        let inside = c.is_alphanumeric() || c == '\'' || c == '\u{2019}';
        match (inside, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                spans.push((from, at));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(from) = start {
        spans.push((from, text.len()));
    }
    spans
}

/// A quote copied from a line, and whether the words just before it, or
/// within it, say the speaker is telling what someone else said.
#[derive(Debug, PartialEq)]
struct Quote {
    words: String,
    reported: bool,
    /// How many of the line's words come before it.
    start: usize,
}

/// A line's words as they're compared.
fn plain_words(text: &str) -> Vec<String> {
    spans(text)
        .into_iter()
        .map(|(a, b)| plain(&text[a..b]))
        .collect()
}

/// The words of `answer` as `text` spells them, or nothing when they
/// aren't `text`'s: each must come in the line's order, at most
/// `MOST_SKIPPED` of its words apart unless the answer marks a gap with
/// an ellipsis, and words left out between show as an ellipsis, so
/// nothing reads as said that wasn't. Past `most` words it is cut short
/// and marked so, and what the answer says past them isn't looked for:
/// a copy that ran on until its room ended inside a word was lost whole
/// for that last piece of one.
fn quoted(text: &str, answer: &str, most: usize) -> Option<Quote> {
    let answer = answer.trim().trim_matches(['"', '\u{201c}', '\u{201d}']);
    // Each word wanted, and whether the answer left words out before it.
    let mut want: Vec<(String, bool)> = Vec::new();
    for piece in answer
        .split("...")
        .flat_map(|piece| piece.split('\u{2026}'))
    {
        let gap = !want.is_empty();
        for (at, (a, b)) in spans(piece).into_iter().enumerate() {
            want.push((plain(&piece[a..b]), gap && at == 0));
        }
    }
    if want.len() < 3 {
        return None;
    }
    let ran_on = want.len() > most;
    want.truncate(most);
    let spans = spans(text);
    let line = plain_words(text);
    // Of every place the words are found, the closest together, so a
    // word said twice (I was like, I do not) starts where it's meant.
    let found = (0..line.len())
        .filter(|&start| line[start] == want[0].0)
        .filter_map(|start| {
            let mut picked = vec![start];
            for (word, gap) in &want[1..] {
                let at = *picked.last()?;
                let reach = if *gap {
                    line.len()
                } else {
                    (at + 2 + MOST_SKIPPED).min(line.len())
                };
                let next = (at + 1..reach).find(|&j| line[j] == *word)?;
                picked.push(next);
            }
            Some(picked)
        })
        .min_by_key(|picked| picked[picked.len() - 1] - picked[0])?;
    // Marked as cut short only where the line itself goes on.
    let goes_on = found[found.len() - 1] + 1 < line.len();
    let tail = if ran_on && goes_on { " ..." } else { "" };
    // Someone else's words told inside the quote count too: on the Chad
    // call a quote ran on into "She's like your 50th percentile".
    let reported = reported(&line[found[0].saturating_sub(REPORT_REACH)..found[0]])
        || someone_like(&line[found[0]..=found[found.len() - 1]]);
    // Each unbroken run keeps the line's own text, punctuation and all.
    let mut runs = Vec::new();
    let mut first = found[0];
    for (at, &word) in found.iter().enumerate() {
        let next = found.get(at + 1);
        if next != Some(&(word + 1)) {
            runs.push(&text[spans[first].0..spans[word].1]);
            if let Some(&next) = next {
                first = next;
            }
        }
    }
    Some(Quote {
        words: runs.join(" ... ") + tail,
        reported,
        start: found[0],
    })
}

/// Whether the words before a quote say its speaker is telling what
/// someone else said (she said, my boss told me, he was like, she's
/// like) rather than saying it themselves (I was like, it goes).
fn reported(before: &[String]) -> bool {
    let someone = |who: &String| !OWN.contains(&who.as_str());
    let said = before
        .windows(2)
        .any(|pair| someone(&pair[0]) && REPORTING.contains(&pair[1].as_str()))
        || someone_like(before);
    let was_like = before.windows(3).any(|three| {
        someone(&three[0])
            && matches!(three[1].as_str(), "was" | "is" | "were")
            && three[2] == "like"
    });
    said || was_like
}

/// Whether `words` tell what someone else said with she's like, he's like
/// or they're like. The other reporting words are looked for only before a
/// quote, since inside one they're as often the speaker's own: you have
/// asked, my brain is like.
fn someone_like(words: &[String]) -> bool {
    words
        .windows(2)
        .any(|pair| SOMEONE_LIKE.contains(&pair[0].as_str()) && pair[1] == "like")
}

/// Whether a quote names what it's about.
#[path = "summary_names.rs"]
mod names;

#[cfg(test)]
#[path = "summary_tests.rs"]
mod tests;
