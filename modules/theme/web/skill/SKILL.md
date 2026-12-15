---
name: web-design
description: >
  How to design any website Joel sees or shares so it's as good as the ones
  he's proud of: a way of thinking and a process that start from the
  page's situation, drawn from six of them (a proposal, a tour, a site of
  several pages, a tracker, a diagnosis with its plan and a proposal for
  buy-in), with a design language,
  worked examples, his rulings, the kit and the gates beside it, each
  loaded when the task needs it. Use before designing, building,
  restyling or writing any web page, site, web app, dashboard, status
  page, proposal, tour, teaser, docs site, changelog, HTML or CSS, a chart
  or diagram for a page, or the words on one.
---

# Designing Joel's Websites

Joel is proud of six sites, studied here under made-up names: a proposal
(the Ledger), a tour (the Crossing), a site of several pages (the Spring),
a tracker (Slack Water), a diagnosis with its plan (the Forest Floor) and
a proposal for buy-in (the Rehearsal).
Each was designed. Each has a world of its own (a book with a seal, a
harbour at night, water under stone, slack water where rivers meet, a
forest floor at night, a rehearsal room), a first screen that carries the
whole idea in type and one drawing, and a voice. On 15 November 2026 five
newer pages, built from a long list of rules on one shared kit, all came
out the same: left-aligned, a tiny
mark, the key line as a bar of chrome, mono labels everywhere, rows in
filled boxes. He said they looked designed by an engineer, and asked
for this instead: a way of thinking first, and resources pulled in as
needed rather than a rulebook to drown in.

So this file teaches how to think about a page. Everything else is a file
beside it, loaded when the step below names it.

## The Situation First

A page's form comes from its situation, never from its subject or from the
study that looks nearest. On the evening of 13 December 2026, his time, three pages
built with care to this skill were sent back for being the wrong kind of
thing: a plan built as a diagnosis ("it feels like a call to arms rather
than an actual plan"), a change he was to decide on built as an essay, and
a sketch built as three options. Each had passed every probe. So before
anything else, write five lines:

1. Who opens it, and in what moment.
2. What they do when they close it: go back to work knowing, say where
   it's wrong, work differently, decide, try the thing, or work in it.
3. Whether it's his alone, on his machine, or shared with other people.
4. How long it may be, in screens and in words a part.
5. The question it must not leave open, in the reader's words.

Line two picks the form:

| They will | So it is | Which opens with |
| --- | --- | --- |
| go back to work knowing | an answer to something he asked | the answer as its title, and what waits on him |
| say where it's wrong | a proposal other people will weigh | the whole case in short, each part leading deeper |
| work differently | a plan to change how people work | the whole plan drawn, each problem with its fix |
| decide how we work | a change put to him | what's wrong, what's good, what exactly changes |
| try it | a sketch of something he'd see or use | the thing at true size, against today |
| decide from where things stand | a readiness or status page | the drawing of now, and who decides |
| decide what to repair first | a diagnosis and its plan | the counts, drawn, then the changes in order |
| follow a new design through | a tour, or a site of several pages | a walk in stepped drawings |
| work in it | an interface | a sentence over the work |

`situations.md` has each: his words that made it, its shape, its length,
the study to open, and what a cold reader must be able to say after one
pass. Read that situation's part before any study.

## Think First

Answer these before writing any HTML, in a sentence each, and keep the
answers: every later choice is judged against them.

1. **What is it for?** One argument, one picture of now, or a place to work.
   A page to read carries one idea to a reader who wasn't there; an
   interface lets someone work all day without thinking about the page.
   Decide which, because they're designed differently (`interface.md` for
   the second).
2. **Who reads it, and in what moment?** A CEO with two minutes, an
   engineer weighing a proposal, Joel mid-task with forty windows open.
   Name every kind of reader, since a page he shares is seldom his alone:
   "this page is not written for me, it is written for me, [a colleague]
   and the compliance folk" (2026-12-11). What does each already know, and
   what's the one thing they must leave with?
3. **What's the one sentence?** The title is that sentence, three to six
   words, with a turn: "The log *is* the record.", "Start new, *drain
   old.*", "A machine of your own, *in moments.*", "38 open, *6
   moving.*" If you can't write it, you don't know what the page is yet.
4. **What world does it live in?** Every loved site took a metaphor from
   its subject and let it run through everything: the colours, the mark,
   the ornament, the figures, the words for states. A log is a stem with
   leaves; a deploy is a harbour where the new boat comes in as the old
   one leaves; a tracker is water with tides and buoys. Name the world in
   one line, as Slack Water's stylesheet does ("Slack Water: cold
   bathymetric teal for the ground, warm sediment for what speaks, one
   painted buoy for where the keys go"). A page with no world falls back
   to the kit's defaults, and that's the engineered page.
5. **What's the one drawing?** The figure that explains the idea at a
   glance, drawn in the world's own terms. It starts on the first screen,
   at a desk's window and a phone's. A page with words alone has failed
   before it starts. A
   page arguing that something should change draws it twice, how it
   stands today beside what it becomes, so that what differs is the first
   thing seen; where most of a large drawing stays the same it's drawn
   once, what exists quiet and what's added in the second hue. A page
   proposing something he would look at or use sketches that thing
   (`examples/sketch.md`).

## The Process

1. **Open a model and study it.** Pick the loved site the situation
   names (The Situation First), never the one whose subject looks
   nearest, and read its worked example in `examples/` in full, then look
   at its pictures: a one-page proposal or an essay starts from
   `proposal.md`, a proposal other people will weigh or a plan that asks
   them to change from `buy-in.md`, a guided walk from `tour.md`, a site
   of several pages with a live proof from
   `site-of-pages.md`, an interface or anything worked in all day from
   `tracker.md`, a diagnosis, the order of a repair or any case made of
   counts and
   changes in order from `diagnosis.md`, a sketch of something he would
   see or use from `sketch.md`, and a home, an index or a list of places from the
   Your Sites home itself (`modules/local-sites/home/`, in `rulings.md`'s
   What He's Loved). Where another skill layers the real sites' studies over
   these, read those too. Read `what-went-wrong.md` once, so you know the
   page you must not build.
2. **Choose the world's materials**, from `language.md`: the tint and the
   ground's turn, the faces and how each is used, the mark, the ornament,
   the figure's style, and the words for states. Write them as the
   stylesheet's opening comment before any rule.
3. **Draw the first screen whole**, before any other part: the crest or
   mark, the eyebrow, the title with its turn, the lede, the standing line
   and the one drawing, and nothing else. No row of stops, no line of key
   help and no switch between the looks: the keys work unannounced, one
   quiet "?" opens the Keys list that holds them and the switch, and a
   site of several pages names its pages in one run above the title or
   under the page's words (`rulings.md`, The First Screen). Look at it at
   1440 by 900 and 390 by 844 beside the model's first screen: the drawing
   starts inside both. If it doesn't stand next
   to the model, redesign it now, while it's cheap.
4. **Walk the rest** in the order a sceptical reader asks, each part
   opening with its point, carrying its own figure, and ending on the
   question the next answers. Depth goes in folds whose summary is the
   reader's question. The words follow `writing.md`.
5. **Judge it beside the model**, screenshot against screenshot, at both
   widths, part by part. List what the model has that this lacks (a
   drawing, an ornament, a turn of phrase, a quiet line where this has
   chrome) and add each, or say why it's gone. Then hold it to the
   aesthetic skill's questions. This is the step that makes it his.
6. **Then verify**, with `gates.md` and `checks.md` and the probes beside
   them: accessibility, keys, parts, layout, words. Fix what fails in its
   detail, never by retreating to the kit's defaults.
7. **Ship small, and say what's unfinished.** Post early, keep it
   current, and call anything that hasn't passed both the judging and the
   gates unfinished, never done. Every deploy over a live page measures
   it before and after, shots side by side, and puts the old copy back
   on a look lost (`checks.md`, Before and After).

## What His Loved Sites Share

Whatever the world, these held on every one of them, and none of
the five he turned down had them. The one part said here as a ruling
rather than as what they did is how a page shows its contents and its
keys, which his verdict of 11 December 2026 changed:

- **Type is the design.** A huge, soft, wonky serif title with an italic
  turn in the tint; an italic lede; small tracked mono only for eyebrows,
  numbers and labels. Rank by weight and voice before size.
- **A composed first screen.** Centred and symmetrical for a page to read
  (crest, eyebrow, title, lede, standing line, the drawing), or a split of
  claim beside proof (the Spring), or a sentence over the work (Slack
  Water).
  Never a generic header bar with the page underneath, and never a head so
  tall the reader scrolls to reach the point.
- **Drawn, not boxed.** Inline SVG in the world's metaphor, hairlines and
  space instead of cards, ornament at thresholds and joins.
- **Their own colour.** A tint and a ground turned to the subject (gold on
  forest, azure on night, teal for water, buoy orange on slack water, spore
  gold on loam),
  with every state a colour and always a word.
- **Navigation as typography, and little of it.** Two named groups of
  italic links, a quiet row of place words, or a thread of numbered pages,
  where a site has several pages to name; a page read in one scroll has
  none, its headings being its contents. Some of the five ran their
  parts as a contents line and said their keys in a quiet line, and none
  had a "?"; the Forest Floor shipped with no line of key help and no
  switch, and he loved it. A page built to this skill that carried a row
  of stops, a key line and the switch he turned down on 11 December 2026
  (`rulings.md`, The First Screen), so none of the three is copied now:
  the keys work unannounced, behind one quiet "?".
- **A voice.** Titles with a turn, ledes that are the whole argument, leads
  that hand over to the next part, folds that ask the reader's question,
  and a little whimsy at the thresholds.

## What Becomes the Default

On 5 December 2026 he said of the Forest Floor, "i really love the visuals and
style ... they are beautiful and the text is pretty nice to read. how can we
make everything default to those design and text, and layout concepts?" What
he asked to be the default is its way of making, and that is now in these
files: the pair of drawings and the sketch (`language.md`, Figures), the count
that says where and when it was read and the row that labels and decides
(`writing.md`, Words That Label and Decide), the thread of pages, and the
parts the kit now carries (`sites.md`, The Kit). The gates are no part of what
changed: a site made this way runs every one of them (`gates.md`), which the
Forest Floor did not, as its study says. Its world is not the default.
The forest floor, its five pigments and its mark stay that site's, and the
next site makes its own, or it's the 15 November pages again in a nicer
colour.

## Beside This File

Load each when its step needs it, not before.

| File | Load it when |
| --- | --- |
| `situations.md` | first, once the five lines are written: the one situation's part |
| `examples/proposal.md` | modelling a one-page proposal, an essay or any page to read |
| `examples/buy-in.md` | modelling a proposal other people will weigh, or a plan that asks them to change |
| `examples/tour.md` | modelling a guided tour, a walk with stepped diagrams |
| `examples/site-of-pages.md` | modelling a site of several pages, a replay as the hero |
| `examples/tracker.md` | modelling an interface, a tracker, a live dashboard |
| `examples/diagnosis.md` | modelling a diagnosis, a plan, counts and changes in order |
| `examples/sketch.md` | modelling a sketch of something he would see or use |
| `examples/what-went-wrong.md` | once per site, to know the engineered page on sight |
| `language.md` | choosing the world's materials: type, colour, space, ornament, figures, motion, words |
| `writing.md` | writing any words on the page |
| `interface.md` | the site is an interface, or holds a replay or a walked map |
| `rulings.md` | a question the language doesn't settle, or checking against his past verdicts |
| `craft.md` | the CSS for a technique: faces' axes, the switch, folds, side sheets, replays, diagrams |
| `sites.md` | making, placing or publishing a site: the local home, links home, the kit |
| `gates.md` | verifying, after the design is judged |
| `checks.md` | running the verification, with `seen.js`, `gate.js`, `help.js`, `layout.js`, `column.js`, `map.js`, `homes.js`, `svgtext.js`, `looks.js`, `pixels.js`, `first.js`, `walls.js`, `rest.js`, `floor.js`, `orphans.js`, `words.js` and `names.js` |

The kit (`~/.local/share/jitsusama/web/`, `sites.md`) gives a site its
colours, faces, space ladder and a sensible base. It's a palette to
start from, not a uniform: a site sets its own world on top, with its own
tint, turn, type scale and ornament, and overrides the base wherever its
design says so.

## Judging Without Him

- **Don't hand it back to him to judge.** "I've done that before, and you
  keep missing the mark" (2026-09-22). A question this skill doesn't
  answer is a gap in it: once he answers, write it into the right file
  here, in core.nix's `modules/theme/web/skill/`.
- **Gates aren't taste.** All five pages he turned down on 15 November
  passed the probes. The only judge of the design is the model beside it
  and the aesthetic skill's questions.
- **A page can pass, read well and be the wrong thing.** The three sent
  back on 13 December passed the probes, and one passed three rounds of
  cold readers, who were asked what each part meant and never what the
  page was for. Ask a cold reader the situation's own question
  (`situations.md`), and believe a "no".
- **Fix the concept before the pixels.** When polish doesn't register, the
  fault is the world, the first screen or the type's roles. Redesign
  those, however much it undoes.
- **Would it hang beside the Ledger?** If not, it isn't done.
