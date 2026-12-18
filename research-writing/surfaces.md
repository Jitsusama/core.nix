# What Each Surface Must Do

Ten places where the system writes to the person or for him, from one line to a page (the
commit message and the pull request description share a section). For each: the moment
the reader is in, how much they will take in, what the text must
carry, its shape, and how to test it. The budgets come from a reading rate of 238 words
a minute (Brysbaert 2019), from what eyetracking shows people look at, and from the
limits the tools already set. The rules come from `research.md`; the question numbers
in brackets say where. Every example is made up.

One rule holds on all ten: each surface is complete at its own size. The line does not
need the paragraph, and the paragraph does not need the page, because most readers stop
at the level they are on (Q2).

## At a Glance

| Surface | Reading time | Budget | Must carry |
| --- | --- | --- | --- |
| Status strip line | 3 seconds | About 80 characters | One state, in a whole sentence |
| Notice or look-list row | 5 to 15 seconds | Title of a few words; what happened in 100 characters; why it matters in 200 | What changed, and what it changes for him |
| An ask | 20 to 30 seconds | One decision; four options at most | The decision, what led to it, what waits on it, where each option leads, the writer's pick |
| First paragraph of a reply | 25 seconds | Under 100 words | The answer, where the whole effort stands, what it means, whether anything needs him |
| Whole status reply | 1 to 2 minutes | 150 to 400 words | The first paragraph, then each part's state with its reason |
| Walk-through | 2 to 5 minutes | 300 to 900 words | One case traced through the mechanism, then the rule |
| Report | Skimmed, then searched | A summary that stands alone, then parts under headings that state their findings | What was found, how sure, what follows |
| Commit message | 3 seconds, then on demand | Subject of 50 characters; body as needed | What changed and why |
| Pull request description | 8 seconds, then on demand | The format's four sections and their limits | What changed for whom, the problem, the mechanism, the evidence |
| Brief to another session | Read whole, acted on literally | As long as it needs, in plain prose | The goal, who reads the result, what done is, the limits, the reasons |
| Words on a web page | Scanned | The web guide's counted budgets | A title, a lede and headings that give the argument alone |

The word ranges for the status reply, the walk-through and the brief are my proposals,
set from reading time. No standard of the person's gives them and no study tests them.

## The Status Strip

Three pinned lines say what last landed, what is happening now and what is being
waited on. The reader glances between other things and does not read on.

- Write one short whole sentence a line, in plain words: a subject, a verb and the
  state. "The sync fix is merged and reaches your machine at the next switch."
- Put the thing first and its state second, since the eye takes the first two words
  (Q7).
- Say what the state means where it could mislead. "Merged" and "live on your
  machine" are different facts to him.
- Use no id, path or coined name. Name the thing as he would.
- Test: show the line alone to a reader who knows the product and ask what is true
  now. They should not need the other two lines.

Fails: "QEST-1F3A p2 done, 14/14" (ids, a fraction with no noun, no verb).

## The Notice and the Look-List Row

A row asks for attention he did not offer, hours later and out of context. The title is
read in a list among others; the two sentences are read if the title earns it.

- The title names the thing and what happened to it, most distinctive word first:
  "Status bar keeps cost at narrow widths".
- What happened is one plain sentence of at most 100 characters, about the thing and
  not about the session.
- Why it matters is his stake in at most 200 characters: what he could not do before,
  what it saves, or what he would otherwise be surprised by.
- The button says what pressing it does, verb first, in at most four words. Choices
  are four at most, no two alike, each followed by what it leads to.
- Send it only when something changed for him, and never twice for the same thing
  (Q3, Q7).
- Test: give a cold reader the title alone and ask what it is about and whether it can
  wait. Then give the whole row and ask what they would do.

Fails: a title that teases ("One thing about the status bar"), a happened line that
recounts the work, a matters line that restates the happened line.

## The Ask

He has to decide something, on the spot, without opening anything.

- The first line says only what is being decided, as a thing that could be answered
  yes or no or by picking one: "whether search results may be up to an hour old".
- What led to it is the fact that forced the question, in a sentence.
- What it holds up says what waits and what carries on meanwhile.
- The options are four at most (about what can be held at once, Cowan 2001), each with
  where it leads in the same sentence.
- The writer's choice is stated, because a stated default is what most people take
  (Jachimowicz and others 2019) and withholding it hands him the work.
- Ask only what changes an outcome he cares about or cannot be undone. Everything else
  the writer decides and reports.
- Test: a cold reader answers it at once and says what they had to guess.

Fails: options by letter, options without consequences, two decisions in one ask, a
question that evidence already answers.

## The First Paragraph of a Reply

He may read nothing else. It is the whole message in under 100 words, about 25 seconds.

- First sentence: the answer to what he asked, or, when reporting, what this is about
  in words he would recognize cold.
- Then where the whole effort stands against his goal, what that means for him, and
  whether anything needs him. If something does, it is one question with the writer's
  choice. If nothing does, say so.
- Plain connected sentences. No id, path, label or pointer to something said earlier.
- Test: the first-sentence test (rubric property 1), then the keyed quiz on the
  paragraph alone.

## The Whole Status Reply

He asked where things are. He is holding several other things.

- The first paragraph as above.
- Below it, each part of the work in a short paragraph: its state, the reason for the
  state, and what happens next. Done, now and left is a good order for the parts. It is
  not a set of headings.
- Reasons stay in sentences. A list is for parts that are truly alike, such as three
  checks that all passed, after a sentence that says what they are.
- Leave out how the work was done. Keep a correction only when he may have acted on
  the wrong thing.
- Report the full state every time, since he should never have to ask where things
  are overall.
- Test: the keyed quiz for yield, and lost-the-thread marks for ease, reported
  together with the word count.

## The Walk-Through

He needs to understand how something works in order to decide about it.

- Start with what the thing is for, in a sentence.
- Trace one concrete case through it, in the order things happen, each step leading to
  the next with "so" and "which means". Use real names and a real figure.
- Then say the general rule, and then where it stops holding.
- Measurements and names come after the picture, not before it.
- Explain what is new to him. Do not explain his own system back to him (Q2).
- Test: a what-if question that only a reader with the model can answer (Q8). Never
  "was this clear".

## The Report

It will be skimmed once and searched later.

- A summary first that stands alone and says what was found, not what the report
  covers.
- Headings that state findings, so that the headings read in order give the argument.
- Under each heading, the finding in the first sentence, then the evidence and how
  strong it is. A cause that has not been tested is called a reading.
- Tables for figures he will compare. Prose for why.
- What was not checked, said once and plainly, near the end.
- Test: give a reader the title, headings and first sentences only and ask what the
  report says (rubric property 12). Then the keyed quiz on the whole.

## The Commit Message and the Pull Request Description

Both are read by people who were not there, often long afterwards, and both are posted
under his name.

- The commit subject follows the convention its readers know: type and scope, the
  imperative, 50 characters, the change and not the activity. This is the one surface
  where a clipped phrase is right (Q7).
- The commit body says what changed and why in sentences, and nothing about what comes
  next.
- The pull request follows its format. The research adds nothing to it except weight
  for three of its rules: keep the reasons, give one concrete case, and say where the
  checks stop.
- Neither mentions how the work was produced. Text suspected of being machine-made is
  trusted less, and the cost lands on the person whose name is on it (Q4).
- Test: the description's own gate, then a cold reader told only what a reviewer on
  the team would know.

## The Brief to Another Session

The reader is a model that will do what the words say, with none of this session's
context.

- Say the goal and why it matters, who will read what comes back, and what done looks
  like.
- Say the limits as limits and give the reason for each, since a model generalizes
  from the reason.
- Write it in the plain prose wanted back. The makers' guides agree that the style of
  an instruction leaks into the output (Q4).
- Name things as the receiving session will find them: the real path, the real branch,
  the tool by its name. This is the one surface where ids belong, because this reader
  must act on them.
- Say what form the answer should take and how long.
- Test: give the brief alone to a fresh session and ask it to say back the goal, the
  finish line and the limits before it starts.

## The Words on a Web Page

The page is scanned, at a size chosen by the reader's interest.

- The title, the lede and the headings, read alone, give the message. The web guide's
  counted budgets apply as they stand.
- Each part opens with its point. Detail goes in a fold.
- Labels, errors and empty states are sentences that say what is so and what to do,
  with one name for each thing everywhere.
- Test: the cold read as it is written. It is the best-supported practice in any of
  the standards (Q9).
