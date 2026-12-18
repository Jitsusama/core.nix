# What Makes a Page Communicate: The Research

16 December 2026. This is the evidence behind the rubric (`rubric.md`) and
the measures (`measures.md`). It asks one question eleven ways: what
makes a web page's presentation and layout get its message into a reader
who gives it five seconds, thirty seconds, or a full read.

It is about presentation and layout. It is not about whether the page's
claim is true, or how well its sentences are written, except where the
shape of the words (their length, their place, their headings) is part
of the layout.

## The Short Answer

Ten findings carry most of the weight. Each is argued, with its sources,
in the numbered part named after it.

1. **The verdict comes before the reading.** People judge a page's
   appeal within a twentieth of a second, the judgement barely moves with
   more time, and it colours what they think of the page's usability and
   trust. It rides on coarse shapes: how complex the page looks and
   whether it looks like what it is. (Part 4.)
2. **Five seconds is about twenty looks and twenty words.** A reader
   lands a fixation four times a second, takes in about a word each, and
   starts top left. Whatever must be known at a glance has to be one
   short claim, in the largest words, where the eye starts. (Parts 1
   and 3.)
3. **Most readers never read.** On an average visit people have time for
   at most 28% of the words; attention falls off steeply after the first
   screen and leans left. What they read is what stands out: headings,
   first sentences, figures and their captions. A page has a skim layer
   whether or not it was written. (Part 3.)
4. **Position and difference lead the eye, not size alone.** A model that
   ranks by size predicts where people look first poorly; where a thing
   sits and how unlike its surroundings it is predict better. Emphasis
   works only while it is rare. (Part 1.)
5. **Grouping is done by space before anything else, and clutter costs
   time.** Things near each other read as one; a shared region or a
   shared edge binds harder still. Measured clutter predicts slower
   search and a worse first impression. But emptiness is not the goal:
   grouped density is fast for people who know the screen. (Part 5.)
6. **For reading, a narrow band of settings works, and typeface is not
   in it.** A line of 45 to 80 characters, an x-height of at least a
   fifth of a degree, leading near 1.5, ragged right, dark on light.
   Serif against sans shows no reliable difference; people differ more
   from each other than faces do. Making text harder to read does not
   help memory. (Part 2.)
7. **Headings, overviews and figures beside their words are the
   best-tested aids to understanding.** Each has a meta-analysis behind
   it. A heading that states the point, an overview that stays in
   sight, and a figure set next to the sentence about it all raise
   what readers recall. (Parts 6 and 8.)
8. **A chart is read through its words.** People look at a chart's
   title and annotations first and remember them best, and take the
   title's slant as the message. The form should fit the question: a
   table to look a value up, a chart to see a pattern. (Part 7.)
9. **Beauty buys the first seconds and the benefit of the doubt, and
   nothing else.** A better-looking page is rated more usable and more
   credible before it is used. Across 25 experiments its effect on how
   well people actually do is close to nil. So polish can hide a page
   that says nothing, from its maker most of all. (Part 10.)
10. **A model can stand in for a first-time reader on gross questions
    and not on fine ones.** Vision models agree with crowds on overall
    quality to within a point on a seven-point scale about three times
    in four, fall to chance on close pairs, miss small faults, and favour
    whichever of two pictures came second. Scripts should count the fine
    things; viewers should answer keyed questions, not give ratings.
    (Part 11.)

## How Strong Each Claim Is

Every claim below carries one of five marks, the same five the rubric
uses.

- **Replicated.** Independent studies, a review or a meta-analysis agree.
- **Single.** One study or one laboratory. Believe the direction, not the
  number.
- **Standard.** A standards body requires it. A standard is a floor that
  was agreed, not a finding that was measured.
- **Lore.** Practitioners agree and little or nothing tests it. Lore
  includes the field reports of the Nielsen Norman Group where they give
  no method a reader could repeat; where they do give counts and methods
  they are marked single.
- **Built here.** A definition made for this work, to be calibrated.

Where a number is given, it was checked against the paper, its abstract
or its record. Where only the direction could be checked, no number is
given and the text says so.

## 1. Visual Hierarchy: What Leads the Eye

### What Is Known

**Attention is guided by five things, and only one of them is how loud
an element is.** The standard account of visual search names bottom-up
salience (difference from the surroundings), top-down guidance (what the
viewer is looking for), the structure and meaning of the scene (where
things of that kind usually are), what the viewer just did, and what has
paid off before ([Wolfe and Horowitz 2017][wolfe2017], a review;
replicated). A page's designer controls the first directly and borrows
the third by putting things where readers expect them.

**One unique feature is found without search; a combination is not.** An
item that differs from everything around it in a single feature (colour,
size, orientation, motion) is found in about the same time however many
other items there are. An item defined by a combination has to be
searched for one item at a time ([Treisman and Gelade 1980][treisman1980];
replicated, the base of [Healey and Enns's 2012 review][healey2012] for
visualization). The practical reading: a thing leads only while it is the
only one of its kind. The second bold phrase halves the first.

**On real pages, position and distinctiveness predict the first look;
size alone does not.** Faraday's 2000 model, the source of most "visual
hierarchy" teaching, ranks elements by motion, then size, then image,
colour, text style and position ([Faraday 2000][faraday2000]; a
proposal, never tested by its author, so lore). When it was tested
against eye movements it predicted entry points poorly; spatial position
and distinctiveness did better ([Still 2018][still2018]; two eye-tracking
studies, single laboratory). The larger data sets agree with the
correction. Across 361 pages and 20 people, the top-left region drew the
most and earliest attention whatever the task ([Buscher 2009][buscher2009];
single). Across 193 mobile screens and 30 people there was a strong bias
to the top left, to text and to images, "while bottom-up features such
as color or size affected saliency less", and classic saliency models
fit the data weakly ([Leiva 2020][leiva2020]; single). Free viewing of
web pages showed the same pull of the top left, of text and of faces
([Shen and Zhao 2014][shen2014]; single).

**Readers look where a thing of that kind usually is.** People share a
mental map of where a page's parts sit (search top right, navigation top
or left, and so on), and they find a part faster where the map says it
will be ([Roth 2010][roth2010], people placing objects on blank pages, robust
to sex and web experience; [Roth 2013][roth2013], eye-tracking; single
laboratory, two studies).
The reverse is banner blindness: a thing that looks like an
advertisement, or sits where advertisements sit, is skipped even when it
is the thing the reader wants ([Benway 1998][benway1998]; replicated in
the Nielsen Norman Group's eye-tracking, [NN/g][nng-banner]).

**A complex hierarchy scatters the eye.** On pages with many competing
levels, viewing was more scattered than on simpler pages and did not
follow the designer's intended order ([Djamasbi 2011][djamasbi2011];
single).

**In text, a typographic cue raises attention to what it marks and to
nothing else.** Underlining or capitals slowed readers on the marked
words and improved memory for them only (204 students, two experiments,
[Lorch 1995][lorch1995]; single). The same paper is the usual source
for the finding that marking a small share of a text helps and marking
half of it does not; the abstract I could open confirms the mechanism
and not the shares, so treat "about 5%" as a reported figure. Across
the wider literature, signals (headings, highlighting, colour cues)
reliably raise retention and transfer ([Schneider 2018][schneider2018],
a meta-analysis; replicated), with a median effect of d = 0.46 across
Mayer's own comparisons ([Mayer 2017][mayer2017]).

### Where Sources Disagree

Design teaching says size first. The eye-tracking says position and
distinctiveness first. Trust the eye-tracking: it measured where people
looked, on real pages, and three independent data sets agree. The two
are reconciled this way: size works through difference. A large title on
a calm page is distinct, so it leads. A large title among large things
is not, so it does not, however large it is.

A second disagreement is over the centre. In photographs the eye goes to
the centre first ([Tatler 2007][tatler2007]; replicated). On pages it
goes top left, because pages are read. A centred hero is not wrong, but
a claim placed mid-right or below a tall masthead starts behind.

### What It Means for a Page

- Put the one thing that must be seen at the top left of the first
  screen or directly under a short title there, and make it unlike
  everything around it in one feature. Rubric G1; measures M12 and M13.
- Rank by how many kinds of difference there are, and keep the kinds
  few. Rubric S3; measure M3.
- Ration emphasis. Rubric S4; measure M7.
- Do not dress the message as a banner, a badge row or a boxed callout
  in the place advertisements go. Rubric G1's failure list.
- Put conventional parts in conventional places. Rubric G5.

## 2. Typography on a Screen

### What Is Known

**Size: what matters is the angle the x-height makes at the eye.** Reading
speed is flat across a wide range and falls off below a critical size.
Reviewing vision science and typographic practice together, Legge and
Bigelow put the fluent range at an x-height of 0.2 to 2 degrees of
visual angle ([Legge and Bigelow 2011][legge2011]; replicated). At 60 cm
from a screen, 0.2 degrees is 2.1 mm, or about 8 CSS pixels of x-height.
For a face whose x-height is half its size that is a 16 px font; for one
at 0.45 it is 17.5 px; at 70 cm, a laptop at arm's length, it is 18.5 to
20.5 px. That is the floor of fluent reading, not its optimum. Web
studies point the same way: 18 point text beat smaller sizes on both
readability and comprehension, with eye-tracking, in 104 people
([Rello 2016][rello2016]; single) and in 28 readers with dyslexia
([Rello 2013][rello2013]; single), and smaller sizes lengthened
fixations in 82 people ([Beymer 2008][beymer2008]; single).

**Line length: medium for understanding, longer for speed.** At normal
and fast reading speeds a medium line (55 characters) gave the best
comprehension ([Dyson and Haselgrove 2001][dyson2001]; single), and
Dyson's review of the screen studies finds longer lines read faster and
medium lines understood and liked better ([Dyson 2004][dyson2004];
review). Longer lines let people scan
faster and shorter lines are liked better
([Ling and van Schaik 2006][ling2006]; single). The standard caps the
line at 80 characters ([WCAG 2.2, 1.4.8][wcag148]; standard, level AAA).

**Line spacing: more than single, less than double.** Wider spacing gave
faster and more accurate search of web text
([Ling and van Schaik 2007][ling2007]; single); spacings of 0.8 and 1.8
both hurt, and the middle values did not differ much
([Rello 2016][rello2016]). The standard asks for at least 1.5 within
paragraphs and that nothing break when a reader sets their own
([WCAG 1.4.8][wcag148] and [1.4.12][wcag]; standard).

**Typeface: no reliable winner, large differences between people.** Faces
that differed only in whether they had serifs showed no difference in
legibility ([Arditi and Cho 2005][arditi2005]; single, carefully
controlled). Arial against Times New Roman at 10 and 12 point showed no
difference in accuracy ([Bernard 2003][bernard2003]; single). With
hundreds of crowd readers and sizes equalized by eye, each person's
fastest face was 35% faster than their slowest with no loss of
comprehension, and the fastest face differed from person to person
([Wallace 2022][wallace2022]; single, large). So the choice of face is
taste and identity; what evidence constrains is its x-height, its
weight at small sizes and whether the reader can change it.

**Setting: ragged right; capitals are a size question.** Justified text
slowed the poorer readers ([Gregory and Poulton 1970][gregory1970];
single, print), and the standard forbids it for that reason
([WCAG 1.4.8][wcag148]). Capitals are the surprise. Lore says all
capitals read slower. At threshold sizes capitals are more legible than
lower case because the letters are simply bigger
([Arditi and Cho 2007][arditi2007]; single). For a short label set small
that favours capitals; for running text nobody has shown a benefit, and
practice favours lower case.

**Polarity: dark on light reads better.** Proofreading and reading were
consistently better with dark text on a light ground, whatever the room
lighting and whatever the colours ([Buchner and Baumgartner 2007][buchner2007]),
in young and old ([Piepenbrock 2013][piepenbrock2013]), and the cause
appears to be the brighter display narrowing the pupil
([Piepenbrock 2014][piepenbrock2014]). Under glance-length exposures the
time needed to read a word was longest for light-on-dark
([Dobres 2017][dobres2017]). Replicated, mostly by one group, with an
independent glance study.

**Pace.** Silent reading of non-fiction in English averages 238 words a
minute, fiction 260, aloud 183 ([Brysbaert 2019][brysbaert2019];
meta-analysis of 190 studies). An eye fixation lasts 200 to 250 ms and
takes in about a word ([Rayner 1998][rayner1998]; replicated). These two
numbers set the rubric's budgets.

**Screens cost a little, and more under time pressure.** Reading on a
screen gives slightly worse comprehension than paper: g = -0.21 across
171,055 people ([Delgado 2018][delgado2018]) and g = -0.25 across 33
experiments, -0.32 for expository text ([Clinton 2019][clinton2019]).
Replicated. The gap was larger when reading time was limited, which is
the condition a skim is in.

**Harder to read is not better remembered.** One well-known study found
that an ugly, hard face improved recall
([Diemand-Yauman 2011][diemand2011]). A meta-analysis of 25 articles and
3,135 people found no effect on recall (d = -0.01) or transfer
(d = 0.03), and a cost in time (d = 0.52)
([Xie 2018][xie2018]; replicated). And text that is hard to read makes
the thing it describes seem harder to do
([Song and Schwarz 2008][song2008]; single).

### Where Sources Disagree

On line length, speed studies favour long lines and comprehension and
preference studies favour medium ones. A page that must be understood
should take the medium; a list to be scanned can run longer. On size,
the vision science gives a floor and the web studies say bigger is
better up to about 18 point; the web studies used particular screens and
distances, so trust the angle, not the point size. On serifs, trust the
controlled null result over a century of confident lore in both
directions.

### What It Means for a Page

- Body text at an x-height of at least 8 px, with 9.4 px (a fifth of a
  degree for the CSS reference pixel at arm's length) as the target,
  which for most text faces is 17 to 20 px. Rubric R2; measure M2.
- Lines of 45 to 80 characters. Rubric R1; measure M1.
- Leading of about 1.5, paragraphs visibly apart, ragged right. Rubric
  R3 and R6; measures M2 and M20.
- Long reading dark on light. A dark theme is a cost paid for another
  reason, and it needs larger, heavier text to pay it. Rubric R4.
- Small labels are the weak point. A 10 to 12 px label has an x-height
  of 5 to 6 px, under the fluent range at any desk distance; capitals
  help because they are taller, tracking does not change the angle.

## 3. How People Look at a Page

### What Is Known

**Visits are short and the leaving is front-loaded.** Fitting dwell time
from a very large browsing log, nearly all pages showed "negative
ageing": the chance of leaving is highest in the first seconds and falls
the longer a reader stays. The authors call it "screen and glean": a
page is screened in the first 10 to 20 seconds and read only if it
passes ([Liu 2010][liu2010]; single, very large log). A long-term study of 25
people's browsing found it "a rapid activity even for pages with
substantial content" ([Weinreich 2008][weinreich2008]; single).

**Most words are not read.** From the same browsing data, on an average
visit readers had time for at most 28% of the words, and 20% is more
likely ([Nielsen 2008][nng-little]; single analysis). In an early test,
79% of users scanned any new page and 16% read word by word
([Nielsen 1997][nng-read]; single).

**Attention falls steeply down the page and leans left.** In 130,000
fixations from 120 people on a 1920 by 1080 screen, 57% of viewing time
was above the fold and 74% in the first two screens; in 2010 it had
been 80% above the fold. On general sites over 42% of time fell in the
top fifth of the page ([NN/g 2018][nng-scroll]; single, large). The left
half of the screen took 80% of viewing time ([NN/g][nng-left]; single).
People do scroll now. They scroll with less and less attention.

**The F-shape is what happens when the page gives no help.** The
"F-pattern" (two sweeps across the top, then a slide down the left) was
first reported in 2006. The group that named it later called it
"negative for users and businesses" and a fallback: it appears on walls
of text with no headings or marked phrases, and gives way to other
patterns when the page offers them ([NN/g 2017][nng-f]). With headings
readers move heading to heading, the "layer-cake" pattern, which the same
group calls the most effective way to scan ([NN/g][nng-layer],
[NN/g][nng-scan]). Lore with eye-tracking behind it; no counts a reader
could repeat.

**Skimmers satisfice, and it works when the text lets it.** Under time
pressure readers move on from a paragraph once it stops paying, and so
spend their time on the start of paragraphs and the early part of a
text; they did direct their attention to the most important
information, and it improved their memory for the text's meaning
([Duggan and Payne 2011][duggan2011]; single, eye-tracking). This is
foraging: people follow the scent of what they want and leave a patch
when its yield drops
([Pirolli and Card 1999][pirolli1999]; a theory with replicated
support).

**Writing for the scanner pays.** Rewriting one site to be concise
raised measured usability 58%, a scannable layout 47%, objective rather
than promotional language 27%, and all three together 124%
([Morkes and Nielsen 1997][morkes1997]; single, never replicated as a
whole and never contradicted).

**How much fits in a glance.** At four fixations a second, five seconds
is about twenty fixations, some spent on pictures and on finding where
to start. At reading pace it is twenty words. Thirty seconds is about
120 words read, with perhaps three times that passed over. The
arithmetic is from [Rayner 1998][rayner1998] and
[Brysbaert 2019][brysbaert2019]; the budgets are built here.

### Where Sources Disagree

Old lore said people do not scroll. The 2018 data say they do, and the
fall in attention is still steep. Both are true enough: design as if the
second screen gets a third of the attention of the first. Lore also
treats the F-pattern as a law to design toward. Its own authors now
treat it as a symptom. Trust the later reading.

### What It Means for a Page

- The first screen states the claim and begins the explanation; the page
  must be worth staying on inside ten seconds. Rubric G2 and G3;
  measures M4 and M5.
- The skim layer (title, lede, headings, first sentences, figure titles
  and captions, marked phrases) must tell the whole story in about 120
  words read. Rubric S1, S2, S5; measure M6.
- Put the point at the start: of the page, of each part, of each
  paragraph, of each heading and link. Rubric S5.
- Show that there is more, and how much, because attention will not go
  looking. Rubric S9.

## 4. First Impressions: Complexity, Familiarity, Trust

### What Is Known

**The appeal verdict is in within 50 ms and holds.** Ratings of web
pages shown for 50 ms correlated highly with ratings of the same pages
at 500 ms, across three studies ([Lindgaard 2006][lindgaard2006]). A
second group found the same consistency between very short and long
exposures ([Tractinsky 2006][tractinsky2006]). Replicated.

**Two things drive it: visual complexity and prototypicality.** Pages of
low complexity that looked like a typical page of their kind were judged
most appealing, and both effects were present at 17 ms; complexity was
the stronger ([Tuch 2012][tuch2012]; single laboratory, several
experiments). The judgement can be made from a blurred image: at very
short exposures it rides on low spatial frequencies, the coarse layout
of light and dark, and not on detail (92 people,
[Thielsch and Hirschfeld 2012][thielsch2012]; single).

**Image statistics predict it.** With 450 sites and 548 raters, a model
built from a screenshot's measured complexity and colourfulness
explained about half the variance in first-impression appeal; complexity
mattered most ([Reinecke 2013][reinecke2013]; single, large). Eight
automatic measures of clutter and layout explained up to 49% of the
variance in ratings of web pages ([Miniukovich and De Angeli
2015][miniukovich2015]; single). People's own ratings of complexity
track the count of visible parts (links, images, blocks of text) and run
against their ratings of looks
([Michailidou 2008][michailidou2008]; single). Structure (symmetry,
order, complexity) moved judgements more than colour did
([Seckler 2015][seckler2015]; single).

**Complexity costs more than appeal.** More complex pages slowed search
and hurt recognition memory, and raised measured arousal and lowered
pleasure ([Tuch 2009][tuch2009]; single). The laboratory measure of
clutter predicts search time in displays of many kinds
([Rosenholtz 2007][rosenholtz2007]; replicated across her own data
sets).

**Taste varies by who is looking.** The preferred level of complexity
and colour differs with age, education and country in a very large
online sample ([Reinecke and Gajos 2014][reinecke2014]; single, large).
The direction (simpler is safer at first sight) holds across groups; the
optimum does not.

**Looks decide trust first.** Asked how they judged a site's credibility,
2,684 people mentioned its design look in 46.1% of comments, more than
any other feature ([Fogg 2003][fogg2003]; single, large). In a study of
health sites the design led people to reject a site and the content led
them to choose one ([Sillence 2004][sillence2004]; 15 people, single).
The same content given a better visual treatment was judged more
credible ([Robins and Holmes 2008][robins2008]; single). Visual appeal
formed in the first instant dominated later judgements of
trustworthiness and usability ([Lindgaard 2011][lindgaard2011]; single).
The explanation with the most support is fluency: what is easy to
process is liked and believed more ([Reber 2004][reber2004]; a theory
with replicated support).

### Where Sources Disagree

An older line (Berlyne's) says people prefer a moderate level of
complexity, an inverted U. The web studies mostly find that simpler is
better at first sight, flattening at the low end. They can both hold: no
study finds high complexity preferred, and the bare end of the scale is
rarely tested on real pages. Trust "low to moderate", and do not read
the evidence as "emptier is always better" (see part 5).

### What It Means for a Page

- Keep measured complexity low to moderate on the first screen. Rubric
  G4; measures M14, M15 and M16.
- Look like the kind of page it is. Rubric G5.
- The first-sight verdict is made from the blur: masses, edges and one
  or two colours. Check the page blurred. Rubric G7; measure M12.
- A good first impression earns trust the content has not yet earned.
  That is a reason to check the content harder, not less. Rubric R14.

## 5. Grouping, White Space and Density

### What Is Known

**Nearness groups; a shared region or a join groups harder.** The
grouping principles are a century old and hold up under modern test:
proximity, similarity, common fate, good continuation, closure
([Wagemans 2012][wagemans2012]; review, replicated). Two later
principles are stronger than the classics: things inside one enclosing
region group even against proximity and similarity
([Palmer 1992][palmer1992]), and things joined by a line or a shared
surface group before either ([Palmer and Rock 1994][palmer1994]).
Replicated. For a page this orders the tools: space is the cheapest
grouping, a rule or a box is stronger and costs visual complexity each
time it is used.

**How a screen is spaced predicts how fast it is searched.** From a
review of the display studies, Tullis proposed four measures (overall
density, local density, number of groups, layout complexity) and showed
they could rank displays without testing them ([Tullis 1983][tullis1983];
review). A computed layout score built on alignment, grouping and
density predicted search time on real dialogue screens
([Parush 1998][parush1998]; single). Consistent placement and look
across pages cut errors ([Ozok and Salvendy 2000][ozok2000]; single).

**Working memory holds about four things.** The usual "seven, plus or
minus two" was a rhetorical figure; when rehearsal and chunking are
blocked the limit is three to five ([Cowan 2001][cowan2001]; review,
replicated). A reader comparing or holding groups in mind does it with
about four.

**White space helps reading and has a ceiling.** Margins around text
slowed reading slightly and raised comprehension
([Chaparro 2004][chaparro2004]; single, small, an in-house journal). One
study found usability fell once white space passed half the page
([Coursaris and Kripintris 2012][coursaris2012]; single, weak venue).
The interface-metrics work bands white space rather than maximizing it
([AIM][aim]).

**Dense is fast when it is grouped and familiar.** Nurses retrieving
laboratory results worked faster on one high-density screen than on
several sparse ones, with no loss of accuracy or satisfaction
([Staggers 1993][staggers1993]; single). Tullis's point was the same:
local density and grouping matter, not emptiness.

### Where Sources Disagree

Design lore says more white space is better. The search-time literature
says a well-grouped dense screen beats a sparse one for people who use
it often. They are answering different questions. A page to be read
once by a stranger wants generous space, because the space is doing the
grouping and the stranger has no map. A screen worked every day wants
grouped density. Trust each in its own setting, and in both, what is
measured is the ratio of space between groups to space within them, not
the total.

### What It Means for a Page

- Group by space first: the gap between groups clearly larger than the
  gap within. Rubric G7 and S7; measure M8.
- Use a box or a rule only where space cannot do it, and count each one
  as complexity. Rubric G4.
- Few alignment edges. Rubric S7; measure M9.
- No more than about four things to hold at once: four groups on the
  first screen, four steps, four columns to compare. Rubric G7.
- One kind of thing looks one way everywhere. Rubric R12; measure M27.

## 6. Levels of Detail and Progressive Disclosure

### What Is Known

**An overview that stays in sight helps understanding, and slows the
reader a little.** Twenty people read scientific papers in three
layouts: plain, a fisheye view that shrank the less important parts, and
an overview beside the detail. With the overview they wrote better
essays and preferred it; with the fisheye they were faster and
understood less ([Hornbaek and Frokjaer 2003][hornbaek2003]; single).
The overview also drew them on: they kept exploring after they had an
answer. A later review of such interfaces reached the same balance: an
overview beside the detail is liked and helps people keep their place,
at a cost in time for switching between the two
([Cockburn 2009][cockburn2009]; review). The best-known rule here,
"overview first, zoom and filter, then details on demand"
([Shneiderman 1996][shneiderman1996]), is a designer's proposal that has
been cited far more than it has been tested
([Craft and Cairns 2005][craft2005]). Lore, with the two studies above
behind its first clause.

**Telling readers the structure first helps most when they know
least.** Advance organizers (a short frame given before the material)
helped in the 44 studies Mayer reviewed when the text was poorly
organized or the reader lacked the background, and not otherwise
([Mayer 1979][mayer1979]; review). In multimedia teaching, giving the
names and parts first has a median effect of d = 0.46, breaking a lesson
into segments the learner steps through d = 0.70, and cutting
interesting but irrelevant material d = 0.70
([Mayer 2017][mayer2017]; replicated in one research programme, with
independent meta-analyses for several principles).

**Hiding advanced things helps beginners.** New users of a word
processor whose advanced functions were blocked learned faster and
understood more than users given the whole thing
([Carroll and Carrithers 1984][carroll1984]; single). The Nielsen
Norman Group's account of progressive disclosure rests on the same idea:
show the few options most people need and defer the rest, provided the
split is right and the way to the rest is plain
([NN/g][nng-disclosure]; lore).

**What helps a newcomer can hinder an expert.** Guidance that raises
novices' learning lowers experts', who must reconcile it with what they
already know: the expertise reversal effect
([Kalyuga 2003][kalyuga2003]; review, replicated). Signals that tie text
to picture show it too: they helped readers with little prior knowledge
and not those with much ([Richter 2016][richter2016]; meta-analysis).

**Every link and fold is a decision, and decisions cost.** Reviewing the
hypertext studies, more links and more freedom of order meant worse
comprehension, most for readers with low working memory or little prior
knowledge, because deciding whether to follow competes with
understanding ([DeStefano and LeFevre 2007][destefano2007]; review,
replicated).

### Where Sources Disagree

One line says hide detail until it is asked for. The other says what is
hidden is not found, and each fold is a decision that taxes the reader.
Both are measured. They are reconciled by what is hidden. Reference
matter, proofs, raw data and steps only some readers need can sit
behind a fold at no cost to the rest. The argument cannot: a reader who
opens nothing must still get the whole of it. And the fold's label must
say what is behind it, or the reader pays the decision without the
information to make it.

The second tension is audience. Structure, overviews and signals help
newcomers most and can irritate experts. A page for both leads with the
short version an expert can stop at, and lets the newcomer go on.

### What It Means for a Page

- Three levels at least: a claim, a skim layer, the full text. Each
  complete at its own depth. Rubric G2, S1, S2.
- Keep an overview of a long page in sight, or one move away. Rubric R8;
  measure M22.
- Fold away what only some readers need, never the argument, and label
  each fold with what it holds. Rubric S8 and R9; measures M19 and M23.
- Do not make the reader choose often. Few folds, few links in running
  text, each worth the decision.

## 7. Showing Data: Tables, Charts, Dashboards, Status Pages

### What Is Known

**Some encodings are read more accurately than others.** Judging values
from position on a common scale is most accurate, then length, then
angle and slope, then area, then colour and shade
([Cleveland and McGill 1984][cleveland1984]), and the ranking was
reproduced with crowd workers ([Heer and Bostock 2010][heer2010]).
Replicated. A pie is read from its arcs and areas, not its angles, and
a donut is read as well as a pie
([Skau and Kosara 2016][skau2016]; single).

**The form should fit the question.** Tables serve tasks that need exact
values; graphs serve tasks about relations, trends and comparisons; a
mismatch costs time and accuracy. That is cognitive fit, drawn from a
review of the conflicting graph-against-table studies
([Vessey 1991][vessey1991]; review, replicated). The advantage of a
graph depends on there being structure in the data and the reader
knowing to look for it ([Meyer 1999][meyer1999]; single). Bars invite
comparison of separate things and lines invite reading a trend, whatever
the data are ([Zacks and Tversky 1999][zacks1999]; single), and how bars
are arranged decides which comparison a viewer makes
([Xiong 2021][xiong2021]; single).

**People see some statistics at once and compare slowly.** A viewer gets
the rough mean, spread and outliers of a display in a glance, but
comparing particular values is serial, a few at a time, so a chart
should make the one intended comparison the easy one
([Franconeri 2021][franconeri2021]; a review of replicated findings).

**A chart is read through its words.** Tracking the eyes of 33 people
over 393 charts, titles and text drew the first and longest looks and
were what people recalled; a title that states the message was recalled
as the message ([Borkin 2016][borkin2016]; single). When title and chart
disagree, people report the title's slant as what the chart showed
([Kong 2018][kong2018]; single). Given charts with more or less text,
302 people preferred the most heavily annotated, and text that named
the statistical point led them to takeaways about it
([Stokes 2022][stokes2022]; single). Removing gridlines, extra labels
and colour raised ratings of professionalism; adding a headline, one
highlight colour and an annotation raised ratings of clarity and
improved memory for the highlighted pattern
([Ajani 2022][ajani2022]; single, students, memory tasks).

**Minimalism is not the finding.** Stripping a chart to its data does
not make it better understood. Embellished charts were described as
accurately as plain ones and remembered better two to three weeks later
([Bateman 2010][bateman2010]; single, small), and people prefer charts
that are not minimal ([Inbar 2007][inbar2007]; single). What the
evidence supports is removing what competes with the message and
keeping what states it.

**Charts persuade, and can mislead.** Cutting the axis makes a
difference look larger, and marking the cut does not undo it
([Correll 2020][correll2020]; single, several experiments). A chart was
more persuasive than a table for readers without a firm prior view
([Pandey 2014][pandey2014]; single; direction as reported). The claim
that any graph makes a text more believable
([Tal and Wansink 2014][tal2014]) did not hold up when the experiments
were run again ([Dragicevic and Jansen 2018][dragicevic2018]). Trust the
replication: a chart does not add belief by being a chart.

**Dashboards and status pages have practice, not experiments.**
"Dashboard" covers several different things (a wall display watched at
a glance, an analyst's tool, a report), each with its own good shape
([Sarikaya 2019][sarikaya2019]; a survey of practice), and the recurring
layouts have been catalogued ([Bach 2023][bach2023]). I found no
controlled study of status pages. What bears on them comes from
elsewhere: a single differing colour is found at once
([Healey and Enns 2012][healey2012]); colour alone fails about one man
in twelve ([Birch 2012][birch2012]) and is forbidden as the sole signal
([WCAG 1.4.1][wcag]); and a change made while the viewer looks away is
routinely missed ([Rensink 1997][rensink1997]; replicated), so a page
that is checked now and then must say what changed and when in words.

### Where Sources Disagree

Tufte's data-ink rule says remove everything that is not data. The
experiments say titles, annotations and even some decoration help
recall, and bare charts are liked less. Trust the experiments on what
to keep (words that state the point) and the rule on what to remove
(marks that state nothing). On tables against charts, a long literature
of contradictory results was settled by asking what the reader was
trying to do; trust cognitive fit.

### What It Means for a Page

- Every figure has a title that states its point, and the words that
  explain it sit on it or beside it. Rubric S6 and R7; measure M21.
- A table for looking up, a chart for seeing; in a chart, position on
  a shared scale before length before area. Rubric R10; measure M24.
- One comparison a figure. Highlight it with the one accent.
- A state is a word and a colour, never a colour alone, and a status
  page leads with the answer in words. Rubric G8; measure M25.

## 8. Long Documents: Headings, Navigation, Scent

### What Is Known

**Headings help readers find, recall and summarize.** Across a long
series of experiments with 14 and 15 year olds, headings improved
recall, search and retrieval, whether they were questions or
statements, and where they sat (margin or text) made no difference
([Hartley and Trueman 1985][hartley1985]; single programme, many
experiments). With eye-tracking, headings eased the reading of the
topic sentences under them and raised the number of topics in readers'
summaries ([Hyona and Lorch 2004][hyona2004]; single). Signals of
structure in general (headings, overviews, summaries, typographic cues)
improve memory for the structure and for what is marked
([Lorch 1989][lorch1989]; review, replicated).

**Scrolling a long text costs readers with less working memory.**
Reading a complex text as one scrolling page produced worse
understanding than reading it in pages, and the loss fell on readers
with low working-memory capacity
([Sanchez and Wiley 2009][sanchez2009]; single). The likely reason is
lost place: a scrolled text has no fixed positions to hang a mental map
on. Paper keeps them, and readers use them to navigate, to see the
whole and to cross-refer ([O'Hara and Sellen 1997][ohara1997]; single,
observational). The same reason is offered for the small, reliable
advantage of paper over screens in part 2.

**Keeping one's place needs landmarks.** Woods's "visual momentum" is
the idea that moving between views is cheap when each view shows where
it sits in the whole, through overlap, fixed landmarks and an overview
([Woods 1984][woods1984]; a concept, influential, lore by this
document's marks). The overview result in part 6 is its best test. For
long pages the practical forms are a table of contents at the top or
held at the side, with the current part marked
([NN/g][nng-toc]; lore).

**People follow scent.** Readers choose a link or a heading by how well
its words match what they want, and leave when the trail weakens
([Pirolli and Card 1999][pirolli1999]). Models built on that idea
predict where users go on real sites ([Chi 2001][chi2001]; single), and
links whose words are unfamiliar, or close in meaning to a rival link,
predict where they fail ([Blackmon 2002][blackmon2002]; single, later
extended). A moderately broad structure with clear labels beat both a
deep one and the broadest
([Larson and Czerwinski 1998][larson1998]; single). More descriptive
text with a result helped people looking for information and slowed
people looking for a known place ([Cutrell and Guan 2007][cutrell2007];
single, eye-tracking), which is the expert and newcomer split again.

**A figure belongs beside its words.** Putting the words about a picture
next to it instead of apart gave g = 0.63 across 58 comparisons and
2,426 learners ([Schroeder and Cenkci 2018][schroeder2018];
meta-analysis), d = 0.79 in Mayer's own tests
([Mayer 2017][mayer2017]). Replicated. On a long page this means a
figure is never parked at the end of its section or a screen away from
the sentence that needs it.

### Where Sources Disagree

Paging against scrolling has mixed results: one small study found
paging faster with no difference in comprehension (Baker 2003, in
Usability News, which has no stable address), and the Sanchez and
Wiley result favours paging for weaker readers on hard text. Nobody has
found scrolling better for understanding. On the web a single scrolling
page is the convention and has other merits (search, linking, no
waiting), so the sensible reading is not to page but to give the
scrolling page what pages gave: fixed landmarks, visible parts, a sense
of how far along one is.

### What It Means for a Page

- Headings that state each part's point, since the form of the heading
  matters less than its being there and being informative. Rubric S1.
- On a long page, a way to see the parts and where one is. Rubric R8;
  measure M22.
- Links and folds named in the reader's words for what is behind them.
  Rubric S8; measure M19.
- Figures within sight of the sentence about them. Rubric R7; measure
  M21.
- Parts short enough to hold: a long part under one heading is a
  scrolled text with no landmarks. Rubric R5; measure M11.

## 9. Colour, Contrast, Accessibility and Motion

### What Is Known

**The floor is a standard.** WCAG 2.2 sets a contrast ratio of at least
4.5 to 1 for text and 3 to 1 for large text (level AA), 7 to 1 and 4.5
to 1 at AAA, and 3 to 1 for the parts of controls and graphics needed
to understand them. It forbids colour as the only carrier of meaning,
requires text to survive 200% zoom and a reader's own spacing, requires
anything that moves for more than five seconds beside other content to
be pausable, forbids more than three flashes a second, and at AAA asks
that motion triggered by interaction can be turned off
([WCAG 2.2][wcag]; standard). The ratios were set by agreement from
what readers with moderately low vision need; they are a floor, not a
measured optimum. Reading speed in normal vision holds over a wide
range of contrast and falls only when contrast is low
([Legge 1987][legge1987]; replicated), which is why passing the floor
by a wide margin matters less than failing it.

**A newer contrast method disagrees with the standard in places.** APCA,
drafted for a future WCAG, weights text size and weight and treats
light-on-dark differently. It is not in any adopted standard and its
validation is its authors'. Use the WCAG ratio as the rule and APCA as
a second opinion on thin or small text and on dark themes, where the
two disagree most. Standard against draft: trust the standard.

**About one man in twelve does not see red against green as others
do.** Red-green deficiency affects about 8% of men and 0.4% of women of
European descent, less in other populations ([Birch 2012][birch2012];
review; the figures are the widely quoted ones and I could not open the
paper to check them). What such a reader sees can be simulated
([Machado 2009][machado2009]; a validated model), so a script can test
whether two states stay distinct.

**Few colours can be told apart at a glance.** When colours must be
identified quickly and without a key, only a handful (about five to
seven, chosen for separation) work
([Healey 1996][healey1996]; single). A page's colours beyond that are
decoration to the eye.

**Colour moves appeal and trust less than structure does, and its
effect depends on who is looking.** Colourfulness was the second
predictor of first impressions after complexity
([Reinecke 2013][reinecke2013]); structure outweighed colour
([Seckler 2015][seckler2015]); the same colour scheme earned different
trust and satisfaction in different countries
([Cyr 2010][cyr2010]; single); and a site's colours changed how people
used it and what they remembered
([Bonnardel 2011][bonnardel2011]; single). Preference for a colour
tracks what people associate with it
([Palmer and Schloss 2010][palmer2010]; single). No hue is "trusted".

**Motion takes attention whether or not the reader wants it to.** The
onset of motion captures attention ([Abrams and Christ 2003][abrams2003];
replicated), animate-looking motion most of all
([Pratt 2010][pratt2010]). Moving icons were detected in the edge of
vision far better than changes of colour or shape, and were more
distracting, some kinds of motion much more than others
([Bartram 2003][bartram2003]; single). So motion is the strongest
signal a page has and the costliest: anything moving beside text taxes
the reading of it.

**Animation rarely explains better than a still.** Where animated
graphics beat static ones, the animated version usually carried more
information or allowed interaction; with content made equal the
advantage mostly went ([Tversky 2002][tversky2002]; review). The
exception is change: an animated transition helps a viewer follow what
moved where between two states of a chart
([Heer and Robertson 2007][heer2007]; single), which is one of the few
jobs later reviews leave it ([Chevalier 2016][chevalier2016]).

**Things that shift under the reader are a measured fault.** Google's
layout-shift score counts how much visible content moves without the
reader's action, and treats more than 0.1 as needing work (an industry
threshold; standard in the loose sense).

### Where Sources Disagree

Beyond the standard against the draft, the live disagreement is dark
themes. Preference surveys favour them; the polarity experiments in
part 2 favour dark on light for reading. Trust the experiments for
pages meant to be read at length, and treat a dark theme as a choice of
character that must be paid for in size, weight and contrast.

### What It Means for a Page

- Meet the contrast floor everywhere, with room, and check thin and
  small text twice. Rubric R4 and R11; measure M10.
- One accent, used for the one thing; three hue families at most on
  the first screen. Rubric G6; measures M17 and M18.
- A state is never colour alone, and stays distinct under simulated
  red-green deficiency. Rubric G8; measure M25.
- Nothing moves at rest. Motion marks a change the reader caused, once.
  Nothing shifts. Rubric G9 and R13; measure M26.

## 10. Beauty and Use

### What Is Known

**What looks good is judged usable, before it is used.** People shown
layouts of a cash machine rated the better-looking ones easier to use,
and the ratings tracked looks more than they tracked the layouts' real
ease ([Kurosu and Kashimura 1995][kurosu1995]). The result was
repeated in another country ([Tractinsky 1997][tractinsky1997]) and
held after use: perceptions of usability followed the interface's looks
and not how usable it had been
([Tractinsky 2000][tractinsky2000]). Of 60 people given one of two
phones that worked identically, those with the attractive one rated it
more usable, and finished their tasks sooner
([Sonderegger and Sauer 2010][sonderegger2010]). Replicated: this is
the aesthetic-usability effect.

**After real use, the arrow turns round.** When usability and looks
were varied independently and people then did tasks, poor usability
lowered their rating of the thing's beauty, and beauty did not raise
their rating of its usability ([Tuch 2012][tuch2012b];
[Hamborg 2014][hamborg2014], 88 people). Beauty and "goodness" also
come apart with use: beauty stays tied to how the thing looks, goodness
moves with how it worked ([Hassenzahl 2004][hassenzahl2004]; single).
Replicated by two groups.

**Looks barely change how well people do.** Pooling 25 studies and
3,025 people, the effect of aesthetics on performance was g = 0.12
([Thielsch 2019][thielsch2019]; meta-analysis). A later experiment with
331 people found no effect on accuracy or time in search, creative or
transfer tasks ([Thielsch 2019][thielsch2019b]). One study found good
looks sped people up on a site with poor usability, perhaps by keeping
them trying ([Moshagen 2009][moshagen2009]; single). So: a real effect
on judgement, a negligible one on performance.

**Looks change belief.** Design is the most-cited reason for judging a
site credible, and the same content looks more credible when better
dressed (part 4). The mechanism with the most support is fluency: what
is processed easily is liked more and taken as truer
([Reber 2004][reber2004]). People judging credibility online mostly use
such shortcuts and do not check
([Metzger 2010][metzger2010]; focus groups, single).

**Where polish misleads.** Three places, each with evidence.

- *It hides faults from testers.* A good-looking design draws praise
  for its looks and forgiveness for small failures, so what people say
  understates what went wrong; watch what they do
  ([NN/g][nng-aesthetic]; lore, consistent with the experiments above).
- *It hides emptiness from readers and makers.* Because fluency reads
  as truth, a page that is easy on the eye is believed and approved
  before its claim has been examined. Ratings of a page therefore
  measure its polish. Only a question with a right answer (what does it
  say, what should I do, what is the number) measures whether it
  communicated.
- *It misleads model judges the same way.* Vision models asked to rate
  pages agree with people on looks and trust and are near chance on
  ease of use (part 11).

**Ugly does not help either.** The idea that harder-to-read material is
processed more deeply did not survive meta-analysis (part 2).

### Where Sources Disagree

"What is beautiful is usable" against "what is usable is beautiful".
They describe different moments. Before use and in short encounters,
beauty leads the judgement of usability; that is replicated across
three countries and two decades. After real tasks, usability leads the
judgement of beauty. A page read once, in thirty seconds, lives almost
entirely in the first moment, which is why polish is both worth having
and dangerous to judge by.

### What It Means for a Page

- Beauty is worth its cost: it buys the first seconds, patience and
  trust. Nothing here argues for a plain page.
- Never accept a rating as evidence that a page communicates. Ask keyed
  questions of someone who has not seen it. Rubric R14 and the viewer
  protocols.
- Check the trust a page earns by its looks against what it shows: a
  polished page with no evidence on it should fail. Rubric R14.

## 11. How Each of These Is Measured

### With People

**The five-second test.** Show a page for five seconds, take it away,
ask what it was about and what was remembered. It came from practice
([Perfetti][perfetti5s]; lore), and the 50 ms studies are its
laboratory cousins. It measures the first impression and whether the
main message landed. It does not measure whether a complex page can be
understood: with dense pages and with viewers of lower working memory,
five seconds was too short to form the impression the test assumes, and
answers were unreliable ([Kuric 2023][kuric2023]; single). Use it for
the claim and the look, not for content.

**The first click.** Give a task, record where the first click lands.
Its standing rests on the finding that people whose first click was
right completed the task far more often than those whose first click
was wrong ([Bailey 2009][bailey2009]; the figures usually quoted are
87% against 46%, which I could not open the paper to confirm). It
measures scent and the placing of the next step. A page with one
action needs it less than a page with many.

**Eye-tracking.** The only direct measure of where people look, and the
source of most of parts 1 and 3. It is costly and needs enough people
to average (the field's own advice is some tens for a heat map). Cheap
proxies exist and are imperfect: the cursor follows the eye only some
of the time and differently by task
([Huang 2012][huang2012]; single); on a phone, the time a region spends
in the viewport tracks gaze well
([Lagun 2014][lagun2014]; single).

**Comprehension and recall.** The oldest measures and the ones that
answer the question that matters: free recall of the main points, a
written summary scored for topics covered, questions with keyed
answers, each after a set reading time. The heading, signalling and
contiguity results in parts 6 and 8 were all measured this way.
Skimming is tested by limiting the time
([Duggan and Payne 2011][duggan2011]).

**Rating scales.** Validated questionnaires exist for looks: classical
against expressive aesthetics
([Lavie and Tractinsky 2004][lavie2004]) and the four-facet VisAWI
(simplicity, diversity, colourfulness, craftsmanship;
[Moshagen and Thielsch 2010][moshagen2010]). They measure appeal
reliably. By part 10 they do not measure communication.

### With a Script

**Counts from the page's structure.** Automated checks of pages are as
old as the web ([Ivory and Hearst 2001][ivory2001], a survey of the
methods): words, links, type sizes, colours, line lengths, contrast.
These are exact, cheap, and blind to how the page looks as a whole.
Tullis's four density and grouping measures
([Tullis 1983][tullis1983]) and the layout formulas for balance,
symmetry and alignment ([Ngo 2003][ngo2003];
[Bauerly and Liu 2006][bauerly2006]) are the classics; the formulas
predict ratings of abstract layouts better than of real pages.

**Statistics from a screenshot.** Clutter by feature congestion,
subband entropy and edge density predicts search time
([Rosenholtz 2007][rosenholtz2007]). Compressed file size, contour
density, colour counts, quadtree decomposition and symmetry together
explain about half of the variance in first-impression ratings of web
pages ([Reinecke 2013][reinecke2013];
[Miniukovich and De Angeli 2015][miniukovich2015]). The Aalto Interface
Metrics collect some thirty such measures with published code and
bands ([AIM][aim]). This is the best-supported kind of automatic
measure for the glance.

**Saliency models.** A model predicts where people will look in the
first seconds. The classic kind builds a map from colour, intensity and
orientation contrasts ([Itti 1998][itti1998]); the learned kind is
trained on eye-tracking ([Judd 2009][judd2009]). On interfaces the
classic kind does poorly and models trained on interfaces do much
better: on mobile screens one score rose from 0.66 to 0.84 with such
training ([Leiva 2020][leiva2020]), and there are now models trained on
web pages ([Shen and Zhao 2014][shen2014]), on graphic designs
([Bylinskii 2017][bylinskii2017]; [Fosco 2020][fosco2020]) and on a
large eye-tracked set of interface kinds ([UEyes 2023][ueyes]). Two
cautions. The scores used to grade these models measure different
things and rank models differently
([Bylinskii 2019][bylinskii2019]). And all of them predict free looking
for a few seconds, not looking with a purpose, which part 1 says is
the larger influence.

### With a Model as the Viewer

The studies that compare a vision-language model's judgement of a
design with people's agree on a pattern.

- **Gross quality, yes.** On 30 interfaces rated by 500 crowd workers,
  GPT-4o and Claude matched the human score exactly 35 to 38% of the
  time and within one point of seven 72 to 77% of the time, with the
  closest agreement on trustworthiness and visual hierarchy
  ([Luera 2025][luera2025]). GPT-4o's judgements of alignment, overlap
  and white space tracked 60 annotators better than the classic
  formulas did ([Haraguchi 2024][haraguchi2024]). A checklist-guided
  model judge ranked code-generating models 94.4% consistently with a
  human-preference leaderboard and agreed with experts on over 90% of
  pairs ([ArtifactsBench][artifactsbench]).
- **Close pairs, no.** Asked which of two real designs won its A/B
  test, models were near chance once the order of the two pictures was
  controlled, and several leaned to whichever came second
  ([WiserUI-Bench][wiserui], 300 pairs). In Luera's data pairwise
  accuracy was about 59% overall and near 50% for ease of use. A
  general model picked the better of two designs 51.6% of the time
  where a model trained for the task reached 75%
  ([UIClip][uiclip]).
- **Fine faults, no.** Models missed small misalignments and spacing
  errors that formulas catch ([Haraguchi 2024][haraguchi2024]). As a
  heuristic evaluator GPT-4 was judged accurate on 52% of its
  findings, partly so on 19% and wrong on 29%, and human evaluators
  found most of the violations it missed ([Duan 2024][duan2024]). The
  best model reached 0.73 accuracy on a benchmark of design-aesthetics
  judgements, and models built to reason did no better
  ([AesEval][aeseval]).
- **What helps.** A few worked examples in the prompt
  ([UICrit][uicrit]); a per-task checklist
  ([ArtifactsBench][artifactsbench]); keeping only judgements the model
  is confident in, which brought agreement with people up to the level
  of agreement between people on one task
  ([Beauty in the Eye of AI][llmnetvis], 27 participants, network
  diagrams);
  conditioning on who the reader is ([PerceptUI][perceptui]). And
  feeding a model's critique of the rendered page back to the model
  that wrote it improved the pages over three rounds
  ([Vision-guided refinement][vlmcritic]).

All single studies, most from 2024 to 2026, on models that have since
been replaced; the pattern across them is what to trust, not any one
number.

### Where Sources Disagree

One benchmark reports 94% agreement with human preference and another
reports chance. They measured different things. Ranking generators over
hundreds of tasks averages out the errors and mostly separates working
pages from broken ones. Picking the winner of one close A/B pair asks
for a judgement about behaviour that is not in the picture. A page
trial sits between: it compares a few pages that all work. So the
rubric uses a model viewer for what it sees and can say (what is this
about, what did you read first, what is the answer to this question),
counts with a script what a model sees badly, shows pairs in both
orders, and never takes a rating alone.

### What It Means for a Page Trial

- Glance: a five-second stimulus and keyed questions, with the
  screenshot statistics. Rubric G1 to G9; the glance protocol.
- Skim: the skim layer alone, read cold, and a summary scored against
  the page's own claims. Rubric S1 to S10; the skim protocol.
- Full read: keyed comprehension questions and the typographic counts.
  Rubric R1 to R14.
- Calibrate every provisional threshold on pages a person has already
  judged before trusting it. `measures.md`, Calibrating.

## What Runs Through All Eleven

Three ideas recur, and they are the ones to carry if nothing else is.

**The reader's time is spent before the reader decides to spend it.**
The verdict at 50 ms, the leaving in ten seconds, the 28% of words:
each says the page is judged and mostly consumed on what stands out.
So the message has to be in what stands out, at each depth, complete.

**Difference is the only signal.** A thing leads because it is unlike
its neighbours; a group reads because its gap is unlike the gaps
inside it; a state shows because its colour is unlike the rest;
emphasis marks because most text is unmarked. Every added loud thing
spends the signal of the others. This is why complexity, clutter,
competing emphasis and too many colours fail in the same way.

**What is easy is believed.** Fluency makes a page liked, trusted and
rated usable. That is the reason to set type well and keep the page
calm, and the reason a calm, well-set page must be tested by asking
what it said.

## What I Could Not Find

- A controlled study of status pages, or of dashboards read at a
  glance. The guidance there is assembled from neighbouring findings.
- A study of the five-second test's validity for long explanatory
  pages, beyond the one that found it unreliable for complex ones.
- Any human study of how many competing emphases a first screen can
  hold. The rubric's "three" is built here from the working-memory
  limit and has to be calibrated.
- Any test of whether a model shown a quarter-scale picture and twenty
  words behaves like a person with five seconds. That stimulus is
  built here on the evidence that first impressions ride on coarse
  shapes and that a model shown the full picture reads every word.
- Independent validation of the APCA contrast method.

[abrams2003]: https://doi.org/10.1111/1467-9280.01458
[aeseval]: https://arxiv.org/abs/2603.01083
[aim]: https://github.com/aalto-ui/aim
[ajani2022]: https://doi.org/10.1109/TVCG.2021.3068337
[arditi2005]: https://doi.org/10.1016/j.visres.2005.06.013
[arditi2007]: https://doi.org/10.1016/j.visres.2007.06.010
[artifactsbench]: https://arxiv.org/abs/2507.04952
[bach2023]: https://doi.org/10.1109/TVCG.2022.3209448
[bailey2009]: https://doi.org/10.1007/978-3-642-02806-9_1
[bartram2003]: https://doi.org/10.1016/S1071-5819(03)00021-1
[bateman2010]: https://doi.org/10.1145/1753326.1753716
[bauerly2006]: https://doi.org/10.1016/j.ijhcs.2006.01.002
[benway1998]: https://doi.org/10.1177/154193129804200504
[bernard2003]: https://doi.org/10.1016/S1071-5819(03)00121-6
[beymer2008]: https://www.semanticscholar.org/search?q=An%20eye%20tracking%20study%20of%20how%20font%20size%20and%20type%20influence%20online%20reading
[birch2012]: https://doi.org/10.1364/JOSAA.29.000313
[blackmon2002]: https://doi.org/10.1145/503376.503459
[bonnardel2011]: https://doi.org/10.1016/j.displa.2010.12.002
[borkin2016]: https://doi.org/10.1109/TVCG.2015.2467732
[brysbaert2019]: https://doi.org/10.1016/j.jml.2019.104047
[buchner2007]: https://doi.org/10.1080/00140130701306413
[buscher2009]: https://doi.org/10.1145/1518701.1518705
[bylinskii2017]: https://doi.org/10.1145/3126594.3126653
[bylinskii2019]: https://doi.org/10.1109/TPAMI.2018.2815601
[carroll1984]: https://doi.org/10.1145/358198.358218
[chaparro2004]: https://www.semanticscholar.org/search?q=Reading%20Online%20Text%3A%20A%20Comparison%20of%20Four%20White%20Space%20Layouts
[chevalier2016]: https://doi.org/10.1145/2909132.2909255
[chi2001]: https://doi.org/10.1145/365024.365325
[cleveland1984]: https://doi.org/10.1080/01621459.1984.10478080
[clinton2019]: https://doi.org/10.1111/1467-9817.12269
[cockburn2009]: https://doi.org/10.1145/1456650.1456652
[correll2020]: https://doi.org/10.1145/3313831.3376222
[coursaris2012]: https://doi.org/10.4018/jebr.2012010103
[cowan2001]: https://doi.org/10.1017/S0140525X01003922
[craft2005]: https://doi.org/10.1109/IV.2005.28
[cutrell2007]: https://doi.org/10.1145/1240624.1240690
[cyr2010]: https://doi.org/10.1016/j.ijhcs.2009.08.005
[delgado2018]: https://doi.org/10.1016/j.edurev.2018.09.003
[destefano2007]: https://doi.org/10.1016/j.chb.2005.08.012
[diemand2011]: https://doi.org/10.1016/j.cognition.2010.09.012
[djamasbi2011]: https://doi.org/10.1007/978-3-642-21602-2_36
[dobres2017]: https://doi.org/10.1016/j.apergo.2016.11.001
[dragicevic2018]: https://doi.org/10.1109/TVCG.2017.2744298
[duan2024]: https://arxiv.org/abs/2403.13139
[duggan2011]: https://doi.org/10.1145/1978942.1979114
[dyson2001]: https://doi.org/10.1006/ijhc.2001.0458
[dyson2004]: https://doi.org/10.1080/01449290410001715714
[faraday2000]: https://doi.org/10.1007/978-3-7091-6771-7_17
[fogg2003]: https://doi.org/10.1145/997078.997097
[fosco2020]: https://doi.org/10.1145/3379337.3415825
[franconeri2021]: https://doi.org/10.1177/15291006211051956
[gregory1970]: https://doi.org/10.1080/00140137008931157
[hamborg2014]: https://doi.org/10.1155/2014/946239
[haraguchi2024]: https://arxiv.org/abs/2410.08885
[hartley1985]: https://doi.org/10.1007/BF00052394
[hassenzahl2004]: https://doi.org/10.1207/s15327051hci1904_2
[healey1996]: https://doi.org/10.1109/VISUAL.1996.568118
[healey2012]: https://doi.org/10.1109/TVCG.2011.127
[heer2007]: https://doi.org/10.1109/TVCG.2007.70539
[heer2010]: https://doi.org/10.1145/1753326.1753357
[hornbaek2003]: https://doi.org/10.1145/772047.772050
[huang2012]: https://doi.org/10.1145/2207676.2208591
[hyona2004]: https://doi.org/10.1016/j.learninstruc.2004.01.001
[inbar2007]: https://doi.org/10.1145/1362550.1362587
[itti1998]: https://doi.org/10.1109/34.730558
[ivory2001]: https://doi.org/10.1145/503112.503114
[judd2009]: https://doi.org/10.1109/ICCV.2009.5459462
[kalyuga2003]: https://doi.org/10.1207/S15326985EP3801_4
[kong2018]: https://doi.org/10.1145/3173574.3174012
[kuric2023]: https://doi.org/10.1080/0144929X.2023.2272747
[kurosu1995]: https://doi.org/10.1145/223355.223680
[lagun2014]: https://doi.org/10.1145/2600428.2609631
[larson1998]: https://doi.org/10.1145/274644.274649
[lavie2004]: https://doi.org/10.1016/j.ijhcs.2003.09.002
[legge1987]: https://doi.org/10.1016/0042-6989(87)90028-9
[legge2011]: https://doi.org/10.1167/11.5.8
[leiva2020]: https://doi.org/10.1145/3379503.3403557
[lindgaard2006]: https://doi.org/10.1080/01449290500330448
[lindgaard2011]: https://doi.org/10.1145/1959022.1959023
[ling2006]: https://doi.org/10.1016/j.ijhcs.2005.08.015
[ling2007]: https://doi.org/10.1016/j.displa.2007.04.003
[liu2010]: https://doi.org/10.1145/1835449.1835513
[llmnetvis]: https://arxiv.org/abs/2604.03417
[lorch1989]: https://doi.org/10.1007/BF01320135
[lorch1995]: https://doi.org/10.1006/ceps.1995.1003
[luera2025]: https://arxiv.org/abs/2510.08783
[machado2009]: https://doi.org/10.1109/TVCG.2009.113
[mayer1979]: https://doi.org/10.1007/BF00117008
[mayer2017]: https://doi.org/10.1111/jcal.12197
[metzger2010]: https://doi.org/10.1111/j.1460-2466.2010.01488.x
[meyer1999]: https://doi.org/10.1518/001872099779656707
[michailidou2008]: https://doi.org/10.1145/1456536.1456581
[miniukovich2015]: https://doi.org/10.1145/2702123.2702575
[morkes1997]: https://www.nngroup.com/articles/concise-scannable-and-objective-how-to-write-for-the-web/
[moshagen2009]: https://doi.org/10.1080/00140130903061717
[moshagen2010]: https://doi.org/10.1016/j.ijhcs.2010.05.006
[ngo2003]: https://doi.org/10.1016/S0020-0255(02)00404-8
[nng-aesthetic]: https://www.nngroup.com/articles/aesthetic-usability-effect/
[nng-banner]: https://www.nngroup.com/articles/banner-blindness-old-and-new-findings/
[nng-disclosure]: https://www.nngroup.com/articles/progressive-disclosure/
[nng-f]: https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/
[nng-layer]: https://www.nngroup.com/articles/layer-cake-pattern-scanning/
[nng-left]: https://www.nngroup.com/articles/horizontal-attention-leans-left/
[nng-little]: https://www.nngroup.com/articles/how-little-do-users-read/
[nng-read]: https://www.nngroup.com/articles/how-users-read-on-the-web/
[nng-scan]: https://www.nngroup.com/articles/text-scanning-patterns-eyetracking/
[nng-scroll]: https://www.nngroup.com/articles/scrolling-and-attention/
[nng-toc]: https://www.nngroup.com/articles/table-of-contents/
[ohara1997]: https://doi.org/10.1145/258549.258787
[ozok2000]: https://doi.org/10.1080/001401300184332
[palmer1992]: https://doi.org/10.1016/0010-0285(92)90014-S
[palmer1994]: https://doi.org/10.3758/BF03200760
[palmer2010]: https://doi.org/10.1073/pnas.0906172107
[pandey2014]: https://doi.org/10.1109/TVCG.2014.2346419
[parush1998]: https://doi.org/10.1207/s15327590ijhc1004_3
[perceptui]: https://arxiv.org/abs/2606.05697
[perfetti5s]: https://articles.centercentre.com/five_second_test/
[piepenbrock2013]: https://doi.org/10.1080/00140139.2013.790485
[piepenbrock2014]: https://doi.org/10.1080/00140139.2014.948496
[pirolli1999]: https://doi.org/10.1037/0033-295X.106.4.643
[pratt2010]: https://doi.org/10.1177/0956797610387440
[rayner1998]: https://doi.org/10.1037/0033-2909.124.3.372
[reber2004]: https://doi.org/10.1207/s15327957pspr0804_3
[reinecke2013]: https://doi.org/10.1145/2470654.2481281
[reinecke2014]: https://doi.org/10.1145/2556288.2557052
[rello2013]: https://doi.org/10.1145/2461121.2461125
[rello2016]: https://doi.org/10.1145/2858036.2858204
[rensink1997]: https://doi.org/10.1111/j.1467-9280.1997.tb00427.x
[richter2016]: https://doi.org/10.1016/j.edurev.2015.12.003
[robins2008]: https://doi.org/10.1016/j.ipm.2007.02.003
[rosenholtz2007]: https://doi.org/10.1167/7.2.17
[roth2010]: https://doi.org/10.1016/j.intcom.2009.10.004
[roth2013]: https://doi.org/10.1016/j.ijhcs.2012.09.001
[sanchez2009]: https://doi.org/10.1177/0018720809352788
[sarikaya2019]: https://doi.org/10.1109/TVCG.2018.2864903
[schneider2018]: https://doi.org/10.1016/j.edurev.2017.11.001
[schroeder2018]: https://doi.org/10.1007/s10648-018-9435-9
[seckler2015]: https://doi.org/10.1016/j.chb.2015.02.056
[shen2014]: https://doi.org/10.1007/978-3-319-10584-0_3
[shneiderman1996]: https://doi.org/10.1109/VL.1996.545307
[sillence2004]: https://doi.org/10.1145/985692.985776
[skau2016]: https://doi.org/10.1111/cgf.12888
[sonderegger2010]: https://doi.org/10.1016/j.apergo.2009.09.002
[song2008]: https://doi.org/10.1111/j.1467-9280.2008.02189.x
[staggers1993]: https://doi.org/10.1006/imms.1993.1083
[still2018]: https://doi.org/10.1016/j.chb.2018.03.014
[stokes2022]: https://arxiv.org/abs/2208.01780
[tal2014]: https://doi.org/10.1177/0963662514549688
[tatler2007]: https://doi.org/10.1167/7.14.4
[thielsch2012]: https://doi.org/10.1080/00140139.2012.665496
[thielsch2019]: https://doi.org/10.1145/3340764.3340794
[thielsch2019b]: https://doi.org/10.7717/peerj.6516
[tractinsky1997]: https://doi.org/10.1145/258549.258626
[tractinsky2000]: https://doi.org/10.1016/S0953-5438(00)00031-X
[tractinsky2006]: https://doi.org/10.1016/j.ijhcs.2006.06.009
[treisman1980]: https://doi.org/10.1016/0010-0285(80)90005-5
[tuch2009]: https://doi.org/10.1016/j.ijhcs.2009.04.002
[tuch2012]: https://doi.org/10.1016/j.ijhcs.2012.06.003
[tuch2012b]: https://doi.org/10.1016/j.chb.2012.03.024
[tullis1983]: https://doi.org/10.1177/001872088302500604
[tversky2002]: https://doi.org/10.1006/ijhc.2002.1017
[ueyes]: https://doi.org/10.1145/3544548.3581096
[uiclip]: https://arxiv.org/abs/2404.12500
[uicrit]: https://arxiv.org/abs/2407.08850
[vessey1991]: https://doi.org/10.1111/j.1540-5915.1991.tb00344.x
[vlmcritic]: https://arxiv.org/abs/2604.05839
[wagemans2012]: https://doi.org/10.1037/a0029333
[wallace2022]: https://doi.org/10.1145/3502222
[wcag]: https://www.w3.org/TR/WCAG22/
[wcag148]: https://www.w3.org/WAI/WCAG22/Understanding/visual-presentation.html
[weinreich2008]: https://doi.org/10.1145/1326561.1326566
[wiserui]: https://arxiv.org/abs/2505.05026
[wolfe2017]: https://doi.org/10.1038/s41562-017-0058
[woods1984]: https://doi.org/10.1016/S0020-7373(84)80043-7
[xie2018]: https://doi.org/10.1007/s10648-018-9442-x
[xiong2021]: https://doi.org/10.1109/TVCG.2021.3114823
[zacks1999]: https://doi.org/10.3758/BF03201236
