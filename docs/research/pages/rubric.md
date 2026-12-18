# A Rubric for a Page at Three Depths

First draft, 16 December 2026. It scores whether a web page's presentation
and layout communicate to a reader who gives it five seconds, thirty
seconds, or a full read. It is for the trial that has four models build
pages, and for any later check of a page before it is shown.

It does not score taste, truth to the page's sources, or how well the
sentences flow. Those have their own judges. It sits beside the cold read
the web-design skill already runs (`cold-read.md`), which asks strangers
what a page says; this rubric adds what the eye does with the page and
what a script can count.

## The Three Depths and Their Budgets

A reader's eye has a budget at each depth, and the page has to deliver
inside it. The budgets come from measured reading and viewing behaviour,
and each row of the rubric is held to one of them.

| Depth | Time | What the eye can do | What the page must deliver |
| --- | --- | --- | --- |
| Glance | 5 s | A verdict on appeal in 0.05 to 0.5 s, from the blurred shape of the page; then 12 to 20 fixations; about 20 words read | What kind of page this is, its one claim, whether it asks anything, and no reason to distrust it |
| Skim | 30 s | About 120 words at reading pace, taken from headings, marked words, first lines, figures and captions; mostly the first two screens | The argument's skeleton, the main figure's point, where each kind of detail lives, and what to do next |
| Full read | minutes | Sustained reading at about 240 words a minute, top to bottom, with returns to figures | Every part understood on one pass, the reader never lost, and nothing that tires or distracts |

The evidence for the budgets:

- **Appeal is judged in 50 to 500 ms**, and the judgement holds on longer
  viewing. Three experiments by Lindgaard and others (2006) found ratings
  after 50 ms closely matched ratings after 500 ms; Tractinsky and others
  (2006) found the same at 500 ms against 10 s. Replicated.
  [Lindgaard 2006][lindgaard2006], [Tractinsky 2006][tractinsky2006]
- **A fixation lasts about 200 to 250 ms in reading**, so five seconds
  holds 12 to 20 of them once the first orienting ones are spent.
  Replicated. [Rayner 1998][rayner1998]
- **Adults read non-fiction silently at about 238 words a minute**
  (meta-analysis of 190 studies), so 5 s is about 20 words and 30 s about
  120. Reading faster than that trades away comprehension. Replicated.
  [Brysbaert 2019][brysbaert2019], [Rayner 2016][rayner2016]
- **Most visits are short and top-heavy.** Dwell time on a page follows a
  Weibull curve with the highest chance of leaving in the first 10 to 20
  seconds ([Liu 2010][liu2010]); eye-tracking by Nielsen Norman Group put
  57% of viewing time above the fold and 74% in the first two screens
  ([NN/g 2018][nng-scroll]); and a log study found time for at most 28% of
  a page's words on an average visit ([Nielsen 2008][nng-little]). Each is
  a single large study; together they agree.
- **Five seconds is a convention, not a constant.** The five-second test
  is a practitioner's method ([Perfetti][perfetti5s]). One controlled
  study found that visually complex pages need longer than 5 s before
  viewers can say what the page is for, and that viewers with lower
  working memory recall less ([Kuric 2023][kuric2023]). So a page that
  fails at five seconds is retried at ten before the fault is put down to
  its message rather than its complexity.

## How to Read a Row

Each property has a number (G for glance, S for skim, R for full read)
and five parts:

- **Definition.** What must be true of the page.
- **Evidence.** The strongest source, what it measured and on whom, and
  one of five marks: **replicated** (independent studies agree),
  **single** (one study or one lab), **standard** (a standards body
  requires it), **lore** (practitioners agree, little or no test), or
  **built here** (an operational definition made for this rubric, to be
  calibrated against pages the person has already judged).
- **Script.** The measure in `measures.md` that computes it, by its id,
  and the threshold. A threshold marked provisional is a starting value,
  not a finding.
- **Cold viewer.** What a viewer who has never seen the page is asked,
  by the label in [The Cold Viewer's Protocols](#the-cold-viewers-protocols).
- **Fails when.** What a failing page looks like.

A row with a script and a viewer is scored by both, and a disagreement
between them is reported rather than averaged: the script may be
measuring the wrong thing.

## The Glance: Five Seconds

### G1. One Thing Leads the Eye

- **Definition.** On the first screen one thing is plainly first: the
  title that states the claim, alone or with the one drawing. No more
  than two other things come close to it in visual weight.
- **Evidence.** A unique feature (size, colour, motion) is found without
  search, and the effect weakens as more items share the feature:
  replicated in the laboratory ([Treisman 1980][treisman1980],
  [Wolfe 2017][wolfe2017]). On web pages, position (top and left) and
  distinctiveness predict where the eye lands first, and size alone does
  not: two eye-tracking studies found a size-led hierarchy model
  predicted entry points poorly ([Still 2018][still2018]), and position
  was the strongest predictor across 361 pages ([Buscher 2009][buscher2009]).
  That three is the limit is built here.
- **Script.** M12 competing emphases: at most 3 masses at or above half
  the strongest mass (provisional), and the strongest overlaps the `h1`
  or the main figure. M13 saliency share: the `h1`, lede and main figure
  together hold at least half of predicted attention (provisional).
- **Cold viewer.** FIRST: name the first, second and third thing seen.
  The first is the title or the drawing in at least two of three viewers.
- **Fails when.** A navigation bar, a badge row, a coloured callout or a
  second headline is as loud as the title; or the title is body-sized.

### G2. The Claim Fits in the Glance

- **Definition.** The words a five-second reader can take in, about the
  twenty largest-first words of the first screen, state what the page
  claims, not what kind of page it is.
- **Evidence.** The reading-rate budget above (replicated). Front-loading
  the conclusion improved measured usability in a five-version experiment:
  single study ([Morkes 1997][morkes1997]). Titles and text are what
  viewers fixate and later recall from a chart: single study with eye
  tracking ([Borkin 2016][borkin2016]).
- **Script.** M5 glance words: the first 20 words in size-then-position
  order include the title whole; the title is 3 to 8 words. M4 first
  screen: at most 75 words of the page's own in the first desk window
  (provisional).
- **Cold viewer.** SAYS at the glance stimulus, marked against the
  message's Says line as the cold read marks it.
- **Fails when.** The title is a topic ("Review Loops"), a sentence too
  long to take in, or the claim only appears in the lede's third
  sentence.

### G3. The First Screen Starts the Explanation

- **Definition.** The first thing that explains (the drawing, a table or
  the page's first words of its own) begins inside the first screen at a
  desk's window and a phone's, and what only helps a reader move takes
  little of it.
- **Evidence.** Attention falls sharply below the fold: 57% of viewing
  time in the first screen, 17% in the second ([NN/g 2018][nng-scroll],
  single large study; the earlier 2010 study found 80%). The skill's own
  `first.js` already measures the first half of this.
- **Script.** `first.js` as it stands. M4 adds the shares: navigation and
  controls hold under 15% of the first screen's words and under 10% of
  its inked area (provisional).
- **Cold viewer.** None; the script decides.
- **Fails when.** A tall masthead, a contents list or a hero image pushes
  the first sentence or drawing under the fold.

### G4. Low to Moderate Visual Complexity

- **Definition.** The first screen is not busy: few distinct blocks,
  few edges for its size, room around its groups.
- **Evidence.** Pages of low visual complexity are rated more appealing
  within 17 to 50 ms of exposure ([Tuch 2012][tuch2012]); complexity was
  the strongest predictor of first-impression appeal across 450 sites and
  548 raters, with image statistics explaining about half the variance
  ([Reinecke 2013][reinecke2013]); eight automatic metrics explained up
  to 49% of variance in webpage appeal ([Miniukovich 2015][miniukovich2015]).
  Replicated in direction; the best amount of complexity varies with the
  viewer's age, education and country ([Reinecke 2014][reinecke2014]).
- **Script.** M14 contour density at or under 0.0495, the top third of
  the AIM reference set being "dense" ([AIM][aim]). M15 compressed size
  per pixel and M16 block count are reported beside it. Thresholds for a
  page to read are provisional until calibrated.
- **Cold viewer.** BUSY: a rating from 1 (calm) to 7 (busy). A median of
  5 or more fails.
- **Fails when.** Many small boxes, rules, icons and colours share the
  screen; nothing has room; the eye has no resting place.

### G5. It Looks Like What It Is

- **Definition.** A viewer can say within the glance what kind of thing
  the page is (a proposal, a status page, a tour, a place to work), and
  its familiar parts are where such pages keep them.
- **Evidence.** Prototypical pages are rated more appealing at 50 ms,
  and prototypicality interacts with complexity ([Tuch 2012][tuch2012],
  single lab). People hold expectations of where page parts sit
  ([Roth 2010][roth2010], single). Fluent processing is experienced as
  pleasure: replicated in psychology ([Reber 2004][reber2004]).
- **Script.** None directly. M4 reports whether the title is in the top
  third and the main column is where the body starts.
- **Cold viewer.** KIND: what kind of page is this, in a phrase. Marked
  against the form the builder chose from the page's situation.
- **Fails when.** A plan reads as a manifesto, a status page as an
  essay, or a document as an app.

### G6. Colour Is Rationed and Figure Stands Off Ground

- **Definition.** One accent hue (two where two hues carry an argument)
  on a quiet ground, with text and figure clearly separated from it.
- **Evidence.** Perceived colourfulness predicts first-impression appeal
  less strongly than complexity, and its preferred level varies by
  viewer ([Reinecke 2013][reinecke2013], [Reinecke 2014][reinecke2014]).
  High figure-ground contrast raises fluency and liking
  ([Reber 2004][reber2004]).
  Rationing the accent so that it marks what matters follows from the
  pop-out findings under G1. Mixed strength: the direction is replicated,
  the amounts are not.
- **Script.** M17 colourfulness (Hasler and Süsstrunk) reported; M18 hue
  count at most 3 hue clusters above 0.5% of pixels on the first screen,
  and the accent under 10% of pixels (provisional).
- **Cold viewer.** None at the glance; G1's FIRST catches a colour that
  steals the eye.
- **Fails when.** Every label, link, badge and rule is in the accent; or
  several saturated hues compete; or pale text sits on a pale ground.

### G7. Groups Show at a Squint

- **Definition.** Blurred until no word can be read, the first screen
  still shows a few separate groups, and their order is the reading
  order.
- **Evidence.** Grouping by proximity and common region is among the
  best-replicated findings in perception ([Wagemans 2012][wagemans2012]).
  First impressions of websites are carried mostly by low spatial
  frequencies, the blurred layout ([Thielsch 2012][thielsch2012], single
  lab). On character displays the number and size of groups predicted
  search time ([Tullis 1983][tullis1983]). The squint test itself is
  lore; this measure of it is built here.
- **Script.** M12 blur masses: 2 to 7 masses on the first screen
  (provisional), none of them touching the window's edge unintended.
- **Cold viewer.** FIRST on the quarter-scale picture already tests it.
- **Fails when.** The blur is one grey slab, or a scatter of ten or more
  equal specks.

### G8. The Ask or the State Is on the First Screen, in Words

- **Definition.** Where the page asks something of its reader or shows
  how things stand, the first screen says so in words a glance can take:
  what is asked, or the state and when it was read.
- **Evidence.** The first-screen and dwell-time findings above. That a
  state is never colour alone is a standard ([WCAG 1.4.1][wcag]). The
  form (a standing line with the ask after it) is the skill's own.
- **Script.** M4: the element the builder marks as the ask
  (`data-ask`) or standing line lies wholly in the first screen at both
  windows. Where nothing is asked, the page says "nothing" there.
- **Cold viewer.** ASKS at the glance stimulus, marked against the
  message's Asks.
- **Fails when.** The ask is the page's last line only; or the state is
  a green dot with no word.

### G9. Nothing Moves, Shifts or Looks Broken

- **Definition.** In the first five seconds nothing animates without
  being asked, nothing shifts as it loads, and nothing overlaps, spills
  or sits off its edge.
- **Evidence.** The onset of motion captures attention involuntarily:
  replicated ([Abrams 2003][abrams2003]); moving marks distract from a
  primary task more than colour or shape changes ([Bartram 2003][bartram2003],
  single). People judge a site's credibility first by its look: 46.1% of
  2,684 people's comments named the design ([Fogg 2003][fogg2003],
  single large study); design faults were the main reason health sites
  were rejected ([Sillence 2004][sillence2004], small study).
- **Script.** M26 motion census: no animation running at 2 s and 5 s
  after load but an arrival that has ended; cumulative layout shift
  under 0.02. The skill's `pixels.js`, `layout.js`, `column.js` and
  `orphans.js` cover overlap, spill and edges.
- **Cold viewer.** WRONG: name anything that looks broken or out of
  place. Any item two of three viewers name fails.
- **Fails when.** A carousel turns, a figure redraws on a loop, a font
  swap jolts the title, or a label runs over a line.

## The Skim: Thirty Seconds

### S1. The Headings Alone Tell the Story

- **Definition.** Read in order with nothing else, the title and
  headings give the page's argument. Each is a claim with a subject and
  a verb.
- **Evidence.** Readers scanning text fix on headings and skip to them
  (the layer-cake pattern in NN/g eye tracking, [NN/g scanning][nng-scan],
  practitioner research). Headings improve recall of a text's topics and
  organisation: replicated ([Lorch 1989][lorch1989], [Hyönä 2004][hyona2004]).
  Signals of structure improve learning from text and pictures in a
  meta-analysis ([Schneider 2018][schneider2018]).
- **Script.** M6 skim layer: every heading has 3 to 12 words; no
  heading is one or two nouns; no two headings share their first two
  words. The claim test itself is a viewer's.
- **Cold viewer.** HEADINGS, as the cold read's headings reader: SAYS
  marked against the message, and EMPTY listing headings that said
  nothing alone.
- **Fails when.** "Overview", "The Design", "Costs", "Next Steps".

### S2. The Skim Layer Fits in Thirty Seconds

- **Definition.** The title, lede, headings, marked phrases, captions
  and each part's first sentence, taken together, are short enough to
  read in the skim and say the page whole.
- **Evidence.** The reading-rate budget (replicated). Halving the words
  raised measured usability 58% and a scannable layout 47% in one
  experiment ([Morkes 1997][morkes1997], single). That the layer should
  be these elements is built here from the scanning patterns.
- **Script.** M6: the core of the layer (title, lede and headings) is
  40 to 120 words, which is thirty seconds at reading pace; the whole
  layer, with captions, marked phrases and opening sentences, is at
  most 350, which is thirty seconds passed over at a skim's pace (both
  provisional); headings fall at most 400 words apart.
- **Cold viewer.** SKIM SAYS and SKIM PARTS at the skim stimulus: what
  the page argues, and its parts in order with what each claims. Marked
  against the message and against the builder's own list of parts.
- **Fails when.** The layer runs to 500 words because every paragraph
  opens with a long sentence; or it is 30 words of labels that say
  nothing.

### S3. The Type Shows Rank in Few, Distinct Steps

- **Definition.** Title, heading, body and small text are told apart at
  a glance, by size or by weight and voice, and there are few steps.
- **Evidence.** Lore, from typographic practice ([Bringhurst][bringhurst]),
  with the pop-out findings under G1 behind it: a difference too small
  to see at a glance signals nothing. No study sets the number of steps.
- **Script.** M3 type scale: at most 6 sizes carrying text in `main`
  (provisional); no two adjacent sizes closer than a ratio of 1.12
  unless they differ in weight or style; each heading level is larger
  than, or heavier than, the one below it.
- **Cold viewer.** None; G1 and S1 catch its effects.
- **Fails when.** Seven near-equal sizes; an `h3` that looks like body
  text in bold; a heading smaller than the text under it.

### S4. Emphasis Is Rare Enough to Mean Something

- **Definition.** Bold, italic, colour and capitals inside running text
  mark little of it, so a skimming eye lands on what matters.
- **Evidence.** In one experiment readers recalled underlined content
  better when 5% of the text was marked and not when half was
  ([Lorch 1995][lorch1995], single). An item that differs from its
  neighbours is remembered better (the isolation effect, replicated in
  memory research). The 10% line is built here.
- **Script.** M7 emphasis ratio: at most 10% of body words are marked
  (provisional); no run of capitals over 4 words in body text; no italic
  run over 60 words outside the lede.
- **Cold viewer.** None.
- **Fails when.** Every paragraph has three bold phrases; whole
  paragraphs are italic or in the accent.

### S5. Each Part Opens on Its Point

- **Definition.** The first sentence under each heading is that part's
  conclusion, short enough to take in on a skim.
- **Evidence.** Scanning eyes read the first lines and first words of
  blocks far more than the rest (the F pattern, [NN/g F][nng-f],
  practitioner eye tracking on over 45 people per page). The inverted
  pyramid is lore from journalism with the Morkes experiment behind it.
- **Script.** M6: each part's first sentence is at most 30 words.
  `cold.js` already saves each part's opening sentence.
- **Cold viewer.** OPENINGS: given only the opening sentences in order,
  SAYS marked against the message.
- **Fails when.** Parts open on method, history, a definition or a name.

### S6. Each Figure Says Its Point Without the Text

- **Definition.** Every drawing, chart and table has, on or beside it,
  words that say what it shows and what to take from it; its labels sit
  on the things they name.
- **Evidence.** Viewers fixate a chart's title and text most and recall
  the message from them ([Borkin 2016][borkin2016], 33 people, 393
  charts). A title's slant changes the message viewers report
  ([Kong 2018][kong2018]). Readers preferred charts with the most
  annotation and took their points from it ([Stokes 2022][stokes2022],
  302 people). Putting words next to the picture they describe helps
  learning in every one of 22 experiments reviewed by Mayer
  ([Mayer 2021][mayer2021]). Replicated.
- **Script.** M21 figure census: every figure has a caption or title
  within 24 px; captions are 5 to 40 words; drawn labels are 12 px or
  larger; a legend is flagged where labels could sit on the marks.
- **Cold viewer.** FIGURE: shown each main figure with its caption and
  nothing else, say what it shows. For a before-and-after pair, point
  at what differs (the skill's own first-sight test).
- **Fails when.** A bare diagram with numbered parts and a legend far
  below; a caption that says "Figure 2: architecture".

### S7. Related Things Sit Together, on Few Edges

- **Definition.** A heading is nearer the text it heads than the text
  before it; a caption nearer its figure than the next paragraph; the
  space between parts is larger than the space within them; and blocks
  share one or two left edges.
- **Evidence.** Proximity and alignment grouping: replicated
  ([Wagemans 2012][wagemans2012]). Grouping and alignment predicted
  search time on screens ([Tullis 1983][tullis1983],
  [Parush 1998][parush1998]). Fewer alignment points went with higher
  appeal ([Miniukovich 2015][miniukovich2015]).
- **Script.** M8 proximity ratio: the gap above a heading is at least
  1.5 times the gap below it for 90% of headings (provisional). M9
  alignment edges: at most 2 left edges each holding 5% or more of
  blocks. The skill's `column.js` is stricter on edges and stands.
- **Cold viewer.** None.
- **Fails when.** Headings float midway between parts; captions drift;
  every block has its own indent.

### S8. Links and Folds Say What Is Behind Them

- **Definition.** A link's own words, and a fold's summary, tell a
  skimmer what they will get, so a reader can choose where to dig.
- **Evidence.** Information foraging: people follow the cues that best
  predict what they want and leave when the cues weaken
  ([Pirolli 1999][pirolli1999], a well-supported theory). In usability
  tests a correct first click went with task success far more often than
  a wrong one ([Bailey 2009][bailey2009], practitioner study).
- **Script.** M19 scent: no link in `main` named "here", "more", "this"
  or the like; link names are 2 to 8 words; fold summaries are 3 to 15
  words.
- **Cold viewer.** WHERE: given two or three things a reader might want
  (from the page's situation), name the heading, link or fold to go to.
  Marked against the builder's key.
- **Fails when.** "Details", "Read more", "Click here"; folds named for
  their kind ("Notes") rather than their content.

### S9. The Page Shows There Is More, and How Much

- **Definition.** The first screen shows that the page continues, and a
  site of several pages shows that it has them.
- **Evidence.** Lore from usability testing (the "illusion of
  completeness" when a screen looks finished at the fold), with the
  scrolling data above behind it. the person's own ruling asks that it be
  plain at once that there is more than one page.
- **Script.** M4 fold cue: at each window some content crosses the
  bottom edge, or the band above it is not empty; M22 reports the page's
  length in screens.
- **Cold viewer.** SKIM NEXT: what would you do next, and is there more
  to this than you saw.
- **Fails when.** A full-height hero with nothing crossing the fold.

### S10. The Skimmer Knows What to Do Next

- **Definition.** After the skim a reader can say the one act the page
  wants, or that it wants none.
- **Evidence.** The skill's own message rule (Asks). Supported by the
  first-click finding under S8.
- **Script.** None beyond G8's.
- **Cold viewer.** SKIM ASKS, marked against the message's Asks.
- **Fails when.** Three calls to act of equal weight, or none.

## The Full Read

### R1. The Line Is a Comfortable Length

- **Definition.** Body text runs about 45 to 80 characters a line at a
  desk and 30 to 50 on a phone.
- **Evidence.** Reading speed from screens rises with line length up to
  about 95 to 100 characters, while comprehension is flat or best near
  55 and readers prefer medium lines ([Dyson 2001][dyson2001],
  [Dyson 2004][dyson2004], replicated in direction, small effects). The
  ceiling of 80 is a standard at the highest level ([WCAG 1.4.8][wcag148]);
  45 to 75 is lore ([Bringhurst][bringhurst]). So the range is a
  comfortable compromise, not a cliff.
- **Script.** M1 measure: the median line of body prose is 45 to 80
  characters at 1440 px, 30 to 50 at 390 px, and the 95th percentile
  line is at most 90. The top is the person's ruling (45 to 80, a 36 em
  column, which in his serif averages about 78) and the standard's
  ceiling. The skill's `checks.md` says no line over 75, which its own
  kit cannot meet; `audit.md` has the detail.
- **Cold viewer.** None.
- **Fails when.** A paragraph spans the window at 140 characters, or a
  narrow card holds four words a line.

### R2. The Text Is Large Enough

- **Definition.** Body text is at least 16 px, and its x-height subtends
  about 0.2 degrees or more at the distance the page is read from.
- **Evidence.** Reading is fluent across x-heights from about 0.2 to 2
  degrees and slows sharply below ([Legge 2011][legge2011], a review of
  vision science). On a text-heavy site, 104 people read and understood
  better at 18 points and above than at 10 to 14, measured by eye
  tracking ([Rello 2016][rello2016], single). Direction replicated; the
  best size is not settled.
- **Script.** M2 body type: font size at least 16 px (floor), x-height
  at least 8 px, which is about 0.17 degrees at a desk, with 9.4 px
  (0.2 degrees) as the target (provisional). `gate.js` holds 15 px.
- **Cold viewer.** None.
- **Fails when.** 13 px grey body text; long passages in the small
  label face.

### R3. The Lines Have Room

- **Definition.** Body line height is about 1.4 to 1.6 times the font
  size, and paragraphs are set apart by more than a line's gap.
- **Evidence.** Very tight and very loose spacing both impaired reading
  in eye tracking, with a broad plateau between ([Rello 2016][rello2016]);
  wider spacing helped search on web pages ([Ling 2007][ling2007]). 1.5
  is a standard at the highest level ([WCAG 1.4.8][wcag148]). Weak to
  moderate.
- **Script.** M2: line height ratio 1.4 to 1.7 for body; paragraph gap
  at least 0.5 of the line height.
- **Cold viewer.** None.
- **Fails when.** Solid blocks at 1.15; or lines so far apart the
  paragraph stops reading as one.

### R4. The Text Stands Off Its Ground

- **Definition.** Body text meets 4.5 to 1 against what is painted
  behind it, and 7 to 1 where it can; thin or small text is given more.
- **Evidence.** Reading speed holds until contrast is low and then
  falls ([Legge 1987][legge1987], replicated in vision science). The
  ratios are a standard ([WCAG 1.4.3 and 1.4.6][wcag]). Dark text on a
  light ground gave better acuity and proofreading than the reverse, for
  young and old ([Piepenbrock 2013][piepenbrock2013], replicated by the
  same lab). That bears on a dark look: small, light-weight text on a
  dark ground has less in hand.
- **Script.** The skill's `words.js` and `svgtext.js`. M10 adds the APCA
  lightness contrast for body text and reports body weight under 400 on
  a dark ground.
- **Cold viewer.** None.
- **Fails when.** Muted captions at 3 to 1; hairline-weight text on
  near-black.

### R5. No Wall of Words

- **Definition.** Paragraphs are short, no long stretch runs without a
  heading or a figure, and each part stays within a counted budget.
- **Evidence.** The Morkes experiment (concise and scannable versions
  scored higher); breaking material into segments helps learning in
  Mayer's review and a later meta-analysis ([Mayer 2021][mayer2021]).
  The skill's own bounds (400 words between drawings, 300 a part) come
  from pages the person loved and turned down.
- **Script.** `walls.js` as it stands. M11 paragraph stats: median
  paragraph at most 80 words and none over 150 (provisional).
- **Cold viewer.** STOPPED and LOST from the cold read's whole-page
  reader.
- **Fails when.** A screen of unbroken prose.

### R6. Running Text Is Set for Reading

- **Definition.** Body text is left-aligned with a ragged right, in
  upper and lower case, upright; centred, italic and capital setting is
  kept to short runs.
- **Evidence.** Justified text without good hyphenation opens uneven
  gaps and is barred at the highest level ([WCAG 1.4.8][wcag148]); all
  capitals read slower in classic print studies (Tinker, replicated,
  old); left alignment aided search on web pages ([Ling 2007][ling2007]).
  Evidence on italic and centred text is thin: the limit is on length,
  not on use.
- **Script.** M20 alignment: no justified body text; no centred block
  over 3 lines; M7's limits on capitals and italics.
- **Cold viewer.** None.
- **Fails when.** A centred paragraph of six lines; a justified column
  with rivers; a paragraph in tracked capitals.

### R7. A Figure Sits With the Words About It

- **Definition.** Each figure is next to the text that explains it, the
  text names the figure's parts by the names drawn on them, and neither
  outweighs the other.
- **Evidence.** Spatial contiguity: words and pictures placed together
  beat the same content placed apart in all 22 experiments Mayer
  reviews, with a large median effect ([Mayer 2021][mayer2021]).
  Replicated.
- **Script.** M21: the paragraph that first names a figure's drawn
  labels is adjacent to the figure (within one block).
- **Cold viewer.** LOST from the whole-page reader.
- **Fails when.** "See the diagram above" three screens later; a legend
  apart from the marks.

### R8. The Reader Knows Where They Are

- **Definition.** On a long page a reader can tell which part they are
  in, what came before and what remains, and can reach any part.
- **Evidence.** People reading on screens understand expository text a
  little less well than on paper, more so under time pressure
  ([Delgado 2018][delgado2018], meta-analysis, 171,055 participants);
  scrolling hurt comprehension of complex text for readers with lower
  working memory ([Sanchez 2009][sanchez2009], two experiments); an
  overview beside the detail gave better essays and was preferred,
  at some cost in time ([Hornbaek 2003][hornbaek2003], 20 people).
  Moderate. That bears on a long page with no visible outline.
- **Script.** M22 wayfinding: one `h1`, no heading level skipped, every
  `h2` linkable; past 6 screens (provisional) the page reports whether
  any outline or position cue exists. Reported, not failed, since the
  skill rules that a page read in one scroll carries none.
- **Cold viewer.** WHERE from the skim; LOST from the whole-page reader.
- **Fails when.** Twelve screens of parts with no way to tell the
  third from the ninth.

### R9. Depth Is Behind a Fold, the Argument Is Not

- **Definition.** Detail a careful reader wants is one press away under
  a summary that names it; nothing the message needs is hidden.
- **Evidence.** Showing the common things first and the rest on request
  reduced errors and learning time for new users
  ([Carroll 1984][carroll1984], small study); "overview first, details
  on demand" is an influential guideline with thin direct testing
  ([Shneiderman 1996][shneiderman1996]); progressive disclosure is
  practitioner doctrine ([NN/g disclosure][nng-disclosure]). Lore with
  some support.
- **Script.** M23 disclosure: the share of words inside closed folds is
  reported; each content word of the message's three lines appears
  outside a fold.
- **Cold viewer.** The whole-page reader's marks, read with folds
  closed.
- **Fails when.** The cost or the ask lives only inside a fold; or
  there are no folds and the page is 5,000 words.

### R10. Data Is Shown in the Form That Fits the Question

- **Definition.** Values to look up are a table; a trend or a
  comparison is a chart that encodes by position or length; each has a
  title that says its point, direct labels and few colours.
- **Evidence.** Position and length are judged more accurately than
  angle, area or colour: replicated ([Cleveland 1984][cleveland1984],
  [Heer 2010][heer2010]). Tables suit exact values and graphs suit
  relations ([Vessey 1991][vessey1991], a theory that organises a mixed
  literature). A review of what works is [Franconeri 2021][franconeri2021].
- **Script.** M24 table census: numeric columns right-aligned with
  tabular figures; header cells present; no cell over 25 words. M21:
  at most 7 categorical hues in one figure (provisional).
- **Cold viewer.** FIGURE, as S6.
- **Fails when.** A pie of nine slices; a table of sentences; a chart
  with a legend of eight look-alike colours.

### R11. The Access Floor Holds

- **Definition.** WCAG 2.2 AA throughout; no state by colour alone;
  nothing lost at 200% zoom or 320 px; less motion when asked.
- **Evidence.** Standard ([WCAG 2.2][wcag]). About 8% of men of
  European descent have a colour vision deficiency, so red against
  green alone fails many readers (replicated in vision science).
- **Script.** The skill's gate, axe and probes. M25 colour alone: state
  colours stay apart under simulated deuteranopia and protanopia, and
  each has a word.
- **Cold viewer.** None.
- **Fails when.** Red and green dots with no words.

### R12. One Kind of Thing Looks One Way

- **Definition.** Every heading of a level, caption, link, fold and row
  label has a single look across the page and the site.
- **Evidence.** Inconsistent pages produced more errors in one study
  ([Ozok 2000][ozok2000], single); consistency is one of the ten
  usability heuristics (lore with long use).
- **Script.** M27 consistency: each role has one style signature.
- **Cold viewer.** WRONG from the glance, on later screens.
- **Fails when.** Three caption styles; links underlined in one part
  and coloured in another.

### R13. Nothing Distracts While Reading

- **Definition.** While a reader reads, nothing moves, nothing sticks
  over the text beyond a thin bar, and the page scrolls one way.
- **Evidence.** As G9 for motion; moving content must be pausable
  ([WCAG 2.2.2][wcag]). Limits on sticky bars are lore.
- **Script.** M26 at rest and after a scroll; fixed and sticky parts
  take under 10% of the window's height (provisional).
- **Cold viewer.** None.
- **Fails when.** A sticky header a fifth of the window tall; a figure
  that replays on each scroll past.

### R14. Polish Does Not Outrun the Evidence

- **Definition.** What is measured, sketched or made up is marked as
  such where it stands, so the page's finish claims no more than its
  facts.
- **Evidence.** A good-looking interface is judged more usable and more
  trustworthy than its performance warrants: replicated in ratings
  ([Tractinsky 2000][tractinsky2000], [Lindgaard 2011][lindgaard2011]),
  though its effect on real performance is small (meta-analysis, g of
  0.12, [Thielsch 2019][thielsch2019]). Claims that a chart or a picture
  alone makes a statement more believed have not held up on replication
  ([Dragicevic 2018][dragicevic2018]). So the risk is over-trust in a
  finished look, not a magic of charts.
- **Script.** M21: each count has a line saying where and when it was
  read; each sketch says it is one.
- **Cold viewer.** The whole-page reader is asked SOLID: which of the
  page's claims are measured, which are proposed, which are made up.
  Marked against the builder's key.
- **Fails when.** A mock-up with invented numbers reads as a
  measurement.

## The Cold Viewer's Protocols

A cold viewer has never seen the page, its message or the session that
made it. In the trial the viewers are models that see pictures; a person
may take the same protocol. The cold read's own rules stand: each viewer
answers once, in a folder holding only its stimulus, and judges who never
see the page mark the answers against the message.

Three things are known about models as viewers, and the protocols are
built round them:

- **A model reads harder than a person.** Given a full-size picture it
  reads every word, so it cannot stand in for a glance. The glance and
  skim stimuli are therefore cut down to what a person could take in.
- **Models rank designs better than they score them, and miss small
  faults.** Against 500 raters on 30 interfaces, three models were within
  one point of the human score about three times in four but matched it
  exactly about one time in three, and their pairwise choices were near
  chance when people's scores were close ([Luera 2025][luera2025]). GPT-4o
  tracked human judgements of alignment, overlap and white space but could
  not see small differences ([Haraguchi 2024][haraguchi2024]). On 300
  real A/B tests models picked the winner barely above chance and
  favoured whichever picture came second ([Jeon 2025][wiserui]). So fine
  faults go to scripts, pairs are shown in both orders, and three viewers
  answer each question.
- **A model's critique is partly wrong.** Designers rated 52% of GPT-4's
  design comments accurate ([Duan 2024][duan2024]). A viewer's WRONG list
  is a lead to check on the page, never a verdict.

### The Glance Stimulus

Two things, made by measure M28 from the first screen at 1440 by 900 and
at 390 by 844:

1. The picture at quarter scale (360 by 225, and 98 by 211), so body
   text cannot be read and display type can.
2. The glance words: the first 20 words of the first screen in order of
   drawn size, largest first, then top to bottom.

```text
You are seeing a web page for the first time, for about five seconds.
You have a small picture of its first screen and the few words you had
time to read. You can't scroll and you can't look again. Answer each in
one short sentence, from what landed without effort. Where it didn't
land, write "It didn't land."

KIND: What kind of page is this?
FIRST: What did you see first, second and third?
SAYS: What is it telling you?
ASKS: What does it want from you? If nothing, say nothing.
BUSY: One number, 1 (calm) to 7 (busy).
TRUST: One number, 1 (I'd doubt it) to 7 (I'd trust it), and the one
thing that most set it.
WRONG: Anything that looks broken or out of place, or "nothing".
```

Where a glance fails on SAYS or KIND, it is run once more with 40 words
in place of 20 (the ten-second retry), and the report says which.

### The Skim Stimulus

Made by M28: the whole page as pictures at half scale, a window at a
time, and the skim layer's words (M6) in page order, cut at 350 words
with the count of what was cut.

```text
You have thirty seconds with a web page you have never seen. You have
small pictures of the whole page and the words a skimming reader takes
in: its title, headings, marked phrases, captions and first lines. Read
once. Answer from what landed.

SKIM SAYS: What does the page argue, in two sentences?
SKIM PARTS: Its parts in order, a line each: what each claims.
FIGURE: What does the main picture show?
WHERE: For each of these, name the heading, link or fold you would go
to: <two or three things a reader might want, from the situation>.
SKIM ASKS: What does it want from you?
SKIM NEXT: What would you do next? Is there more than you saw?
```

### The Full Read

The cold read's whole-page reader, unchanged, with two labels added
before SURE:

```text
SOLID: Which of the page's claims are measured, which are proposed and
which are made up for illustration? A line each for the main ones.
QUESTIONS: <six questions written from the page's sources by someone
other than its builder: four that the page answers in so many words,
two that need two parts of it put together>
```

QUESTIONS is marked right or wrong against a key written with the
questions. It is the one mark here that tests understanding rather than
gist.

### Pairs

Where two builds of one page are compared, each viewer is shown both at
the same stimulus and asked which better delivers SAYS and ASKS, twice,
with the order swapped. A choice that flips with the order counts for
neither. A pair is reported with the script measures of both beside it.

## Scoring

- A property passes when its script passes and, where it has a viewer,
  at least two of three viewers pass it. A property with no script is
  the viewers' alone.
- **The glance passes** when G1, G2, G3 and G8 pass and no more than one
  of G4 to G7 and G9 fails.
- **The skim passes** when S1, S2, S5, S6 and S10 pass and no more than
  one other fails.
- **The full read passes** when R1 to R5, R7 and R11 pass, QUESTIONS
  scores five of six, and no more than two others fail.
- Report all three verdicts, each failing property with its number, and
  every disagreement between a script and the viewers. A page that
  passes the full read and fails the glance is the common fault, and the
  one the trial is looking for.

## What Is Still Open

- Every threshold marked provisional wants calibrating on pages the person has
  already judged: the ones he loved must pass and the ones he turned
  down for being unreadable must fail, or the threshold moves.
- The glance stimulus (quarter scale with 20 words) is built here. If
  viewers pass pages at it that the person could not read at a glance, it is
  too generous and the word count comes down.
- Saliency models were trained mostly on other kinds of image; their
  agreement with eyes on pages like these is moderate at best, so M13 is
  reported beside M12 and never decides alone.

[abrams2003]: https://doi.org/10.1111/1467-9280.01458
[aim]: https://github.com/aalto-ui/aim
[bailey2009]: https://doi.org/10.1007/978-3-642-02806-9_1
[bartram2003]: https://doi.org/10.1016/S1071-5819(03)00021-1
[borkin2016]: https://doi.org/10.1109/TVCG.2015.2467732
[bringhurst]: https://en.wikipedia.org/wiki/The_Elements_of_Typographic_Style
[brysbaert2019]: https://doi.org/10.1016/j.jml.2019.104047
[buscher2009]: https://doi.org/10.1145/1518701.1518705
[carroll1984]: https://doi.org/10.1145/358198.358218
[cleveland1984]: https://doi.org/10.1080/01621459.1984.10478080
[delgado2018]: https://doi.org/10.1016/j.edurev.2018.09.003
[dragicevic2018]: https://doi.org/10.1109/TVCG.2017.2744298
[duan2024]: https://arxiv.org/abs/2403.13139
[dyson2001]: https://doi.org/10.1006/ijhc.2001.0458
[dyson2004]: https://doi.org/10.1080/01449290410001715714
[fogg2003]: https://doi.org/10.1145/997078.997097
[franconeri2021]: https://doi.org/10.1177/15291006211051956
[haraguchi2024]: https://arxiv.org/abs/2410.08885
[heer2010]: https://doi.org/10.1145/1753326.1753357
[hornbaek2003]: https://doi.org/10.1145/772047.772050
[hyona2004]: https://doi.org/10.1016/j.learninstruc.2004.01.001
[kong2018]: https://doi.org/10.1145/3173574.3174012
[kuric2023]: https://doi.org/10.1080/0144929X.2023.2272747
[legge1987]: https://doi.org/10.1016/0042-6989(87)90028-9
[legge2011]: https://doi.org/10.1167/11.5.8
[lindgaard2006]: https://doi.org/10.1080/01449290500330448
[lindgaard2011]: https://doi.org/10.1145/1959022.1959023
[ling2007]: https://doi.org/10.1016/j.displa.2007.04.003
[liu2010]: https://doi.org/10.1145/1835449.1835513
[lorch1989]: https://doi.org/10.1007/BF01320135
[lorch1995]: https://doi.org/10.1006/ceps.1995.1003
[luera2025]: https://arxiv.org/abs/2510.08783
[mayer2021]: https://doi.org/10.1017/9781316941355
[miniukovich2015]: https://doi.org/10.1145/2702123.2702575
[morkes1997]: https://www.nngroup.com/articles/concise-scannable-and-objective-how-to-write-for-the-web/
[nng-disclosure]: https://www.nngroup.com/articles/progressive-disclosure/
[nng-f]: https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/
[nng-little]: https://www.nngroup.com/articles/how-little-do-users-read/
[nng-scan]: https://www.nngroup.com/articles/text-scanning-patterns-eyetracking/
[nng-scroll]: https://www.nngroup.com/articles/scrolling-and-attention/
[ozok2000]: https://doi.org/10.1080/001401300184332
[parush1998]: https://doi.org/10.1207/s15327590ijhc1004_3
[perfetti5s]: https://articles.centercentre.com/five_second_test/
[piepenbrock2013]: https://doi.org/10.1080/00140139.2013.790485
[pirolli1999]: https://doi.org/10.1037/0033-295X.106.4.643
[rayner1998]: https://doi.org/10.1037/0033-2909.124.3.372
[rayner2016]: https://doi.org/10.1177/1529100615623267
[reber2004]: https://doi.org/10.1207/s15327957pspr0804_3
[reinecke2013]: https://doi.org/10.1145/2470654.2481281
[reinecke2014]: https://doi.org/10.1145/2556288.2557052
[rello2016]: https://doi.org/10.1145/2858036.2858204
[roth2010]: https://doi.org/10.1016/j.intcom.2009.10.004
[sanchez2009]: https://doi.org/10.1177/0018720809352788
[schneider2018]: https://doi.org/10.1016/j.edurev.2017.11.001
[shneiderman1996]: https://doi.org/10.1109/VL.1996.545307
[sillence2004]: https://doi.org/10.1145/985692.985776
[still2018]: https://doi.org/10.1016/j.chb.2018.03.014
[stokes2022]: https://arxiv.org/abs/2208.01780
[thielsch2012]: https://doi.org/10.1080/00140139.2012.665496
[thielsch2019]: https://doi.org/10.1145/3340764.3340794
[tractinsky2000]: https://doi.org/10.1016/S0953-5438(00)00031-X
[tractinsky2006]: https://doi.org/10.1016/j.ijhcs.2006.06.009
[treisman1980]: https://doi.org/10.1016/0010-0285(80)90005-5
[tuch2012]: https://doi.org/10.1016/j.ijhcs.2012.06.003
[tullis1983]: https://doi.org/10.1177/001872088302500604
[vessey1991]: https://doi.org/10.1111/j.1540-5915.1991.tb00344.x
[wagemans2012]: https://doi.org/10.1037/a0029333
[wcag]: https://www.w3.org/TR/WCAG22/
[wcag148]: https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html
[wiserui]: https://arxiv.org/abs/2505.05026
[wolfe2017]: https://doi.org/10.1038/s41562-017-0058
