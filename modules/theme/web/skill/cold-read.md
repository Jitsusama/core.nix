# The Cold Read

The one gate no look can pass. Before a page is shown to Joel or to
anyone, readers who know nothing of it read it as built and write back
what it says, why it matters to them and what it asks of them. A judge
who never sees the page holds their answers to the message its builder
wrote before designing it (SKILL.md, The Message, Before Any Look). A page that
fails isn't shown, and is rewritten from its message down.

It came from a proposal that had passed every probe here. Of it he said
"i have tried reading that site and it is written and presented so
poorly, I have no clue what it is trying to say", and of the skill, "we
need our web design skills to encapsulate effective communication in
writing, hierarchy, flow and so forth so we stop wasting time with sites
that are shit at communicating to users" (2026-12-15). The readers this
skill then asked for were handed a page a part at a time by the session
that wrote it, and asked what each part meant. Nobody asked a stranger
what the page was for.

A model reads harder than he does. On that page a reader given no
bounds worked out, from nine coined step names, most of what the builder
meant, and called it clear. So the readers here are told to read as he
does, once and without working at it, and a guess counts as a miss. Even
so, the reader given that whole page took its point where he hadn't, and
the ones given its first screen or its headings alone did not. They
carry the verdict, with the lists every reader makes.

Run on four real pages that day, each held to its owner's own message,
it passed the one he had loved on all seven marks and failed the two he
had sent back for their words. It also failed a sketch he had liked,
whose headings were topics and whose first screen left out half its
claim. A pass here says the page communicates, never that he'll like it.

## What It Takes

- **The message**, `message.md` beside the page's source, written before
  the design: three lines, Says, Matters and Asks, each one sentence of
  thirty words at most. No reader ever sees it.
- **The page as built**, served as his home would serve it, with its
  faces loaded (`sites.md`, A Page Built Away From His Machine).
- **What each reader is given**, read from the page by `cold.js`, never
  chosen by the builder. Run `seen.js` and then `cold.js` in the page at
  1440 by 900 and again at 390 by 844, as `checks.md` runs any probe. It
  saves four files at each window, named for the page and the width:
  the first screen's words, the headings, the whole page's words and
  each part's opening sentence. Take a picture of the window at each
  size, and of the whole page at the desk's.
- **Four folders**, so no reader can open another's:
  - `first/`: the two windows' pictures and the two first-screen files.
  - `headings/`: the desk's headings file.
  - `whole/`: the desk's whole-page file and the whole page's pictures.
  - `judge/`: empty until the readers answer; `message.md` sits one
    folder up, where only the judge is sent.
- **Four fresh readers**, each a subagent with no context, no skills and
  only `read` and `ls`, started in its own folder. A reader is never
  asked twice: after a rewrite the readers are new.

## The Reader's Line

Each reader is told who they are in one or two sentences, from the first
of the page's five lines (`situations.md`): who opens it, what they
already know and their moment. Where the page answers something he
asked, the line holds what he asked, in his words. It never says what
the page says, what was found or what is proposed: that is the page's
job, and a line that does it has passed the page by hand.

For a page of his own: "You run your own system of software agents,
which review your colleagues' code changes in your name. Yesterday you
told them their reviews send authors round in loops, and asked for
reviews that give more confidence with fewer loops." For a shared page,
the reader is the kind who knows least, and the readers are run again
for each other kind the page names.

## The Readers' Words

Every reader's instructions open with the same words, the line set in
where it says:

```text
You are reading a web page for the first time. You know nothing about
who made it or why, and there is nobody to ask.

Who you are: <the reader's line>

You read as that person does: once, in the middle of other work, often
tired. You will not work to understand. When a sentence needs a second
read, or leans on a name or a label you don't already use, you don't
solve it: you note it and read on. Answer only from what landed without
effort. Where the page didn't tell you, write "It doesn't say." Where it
would take work to make out, write "It would take work." Answer in plain
words of your own, as you would tell a colleague who hasn't seen the
page, and never hand the page's own phrases or names back.
```

Then each is told what it has, and asked:

```text
THE FIRST SCREEN. You have only what is in this folder: pictures of the
page's first screen at a desk's window and at a phone's, and the words
drawn on each. That is all you see: you can't scroll. Look at the
pictures and read the words once, then answer, each in at most three
sentences, under these labels and nothing else:

SAYS: What is this page telling you?
MATTERS: Why does that matter to you?
ASKS: What does it want from you? If nothing, say nothing.
NEXT: What would you do next?
WORDS: Each word, name or label you didn't already know, one a line.
SURE: For each of SAYS, MATTERS and ASKS: sure, guessing or lost.
```

```text
THE HEADINGS. You have only the page's title and headings, in order, in
the one file in this folder. Read them once, then answer, each in at
most three sentences, under these labels and nothing else:

SAYS: What does this page tell you, from start to end?
EMPTY: Each heading that told you nothing by itself, one a line.
```

```text
THE WHOLE PAGE. You have only what is in this folder: pictures of the
whole page, top to bottom, and a file of every word drawn on it. Read it
once from the top, looking at the pictures as you go, and don't go back.
Then answer, each in at most three sentences, under these labels and
nothing else:

SAYS: What is this page telling you?
MATTERS: Why does that matter to you?
ASKS: What does it want from you? If nothing, say nothing.
NEXT: What would you do next?
STOPPED: Where would you have stopped reading, if anywhere, and why?
LOST: Each place you lost the thread or would have had to read twice.
WORDS: Each word, name or label you didn't already know, one a line.
NOT FOR YOU: What was about how the page or the work was made, rather
than something you needed.
SURE: For each of SAYS, MATTERS and ASKS: sure, guessing or lost.
```

Where the situation has a question of its own (`situations.md`, the
fifth line), the whole page's reader is asked it too, as one more label
before SURE: `QUESTION:` and the question in the reader's words. The
judge doesn't mark it. The builder reads the answer, and a "no" or a
wrong one sends the page back to its form.

## The Judge's Words

The readers' answers go into `judge/` as written, a file each, and a
fourth fresh reader is started there:

```text
You mark whether readers took from a web page what its writer meant it
to say. You have never seen the page and won't be shown it. You have the
writer's message in three lines (Says, Matters, Asks) in ../message.md,
and in this folder what three readers wrote back: one saw only the
page's first screen, one only its headings, one read the whole page
once. The writer wants a pass, so be exact rather than kind.

First hold the message to its own rule. Says is a claim someone could
disagree with, never what kind of page it is or what it holds. Matters
is what follows for the reader, in their terms. Asks is something the
reader can do, or the word nothing. Each is one sentence of thirty
words at most. A message that breaks the rule fails the page before any
reader is marked.

Then mark each reader's SAYS, MATTERS and ASKS against the message's
line of that name:
- same: the answer holds the line's point, every main part of it, in
  whatever words, and the reader was sure.
- part: it holds some of the point and lacks a main part, or holds it
  as a guess, as the reader's own inference, or as work still to do.
- miss: the point is absent or wrong, or the reader wrote that the page
  doesn't say, that it would take work, or that they were lost.
A reader who hands the page's phrases back without showing what they
mean has not understood: that is part or miss. What a reader took that
the message doesn't hold is no fault of the reader: list it as extra.
The headings' reader had a few words to go on and isn't asked how sure
they are: mark their SAYS same when it holds the claim Says makes, part
when it holds only what the page is about, and miss otherwise.

The page passes only when the message keeps its rule, the first screen's
reader is same on all three, the headings' reader is same on SAYS, and
the whole page's reader is same on all three. Answer in this shape and
nothing else:

MESSAGE: <holds|breaks its rule>, and how if it breaks
FIRST SCREEN: says <same|part|miss>, matters <...>, asks <...>
HEADINGS: says <same|part|miss>
WHOLE PAGE: says <same|part|miss>, matters <...>, asks <...>
VERDICT: <PASS|FAIL>
WHY: a line for each mark that isn't same: the main part of the message
that reader didn't come away with.
EXTRA: what a reader took as the page's point that the message lacks.
```

## What Passes

- **The judge's verdict is PASS**, on readers who had never seen the page
  or its message, and the builder marked nothing.
- **Every list a reader made is answered**, line by line, in the record.
  A word under WORDS on the first screen is said in plain words there or
  leaves it, unless it's the real reader's own word for their own thing,
  which a stranger couldn't know: the record says which. A place under
  LOST is rewritten. A thing under NOT FOR YOU leaves the page or goes
  behind a fold. A heading under EMPTY is rewritten as a claim. A place
  under STOPPED that isn't the page's end is where the page is cut or
  reordered.
- **What a reader took that the message lacks** is weighed. When two
  readers took the same extra point, either the page leads with the
  wrong thing or the message was wrong, and one of the two changes.

## After a Fail

A miss is a rewrite, not a tweak. Start at the message: is it still what
the page is for? Then the first screen, which is the message in the
page's own form: its title is what the page says, its lede why that
matters, and its standing line what's asked. Then the headings, each
rewritten until read alone they tell it. Only then the parts. Changing
the word a reader tripped on and asking again is how a page passes a
reader and fails him. The readers after a rewrite are new ones, and the
judge is too.

## The Record

`cold-record.md` beside the page's source holds the message, the reader's
line, each reader's answer and the judge's as they wrote them, each
list's answers and the date, for the build that is shown. A page with no
record of a pass on the words it now holds isn't shown: not to him, not
as a draft, not "to see if it's the right direction". Say it's
unfinished, and what the readers took instead.
