# Research for the Four-Model Trial: Judging, Steering Writing and Mixing Models

Research document RSCH-20261216-E4VS59, written on 16 December 2026 for the
trial of GPT-6.3 Astra, Gemini 4 Neon, Claude Fable 5.2 and Claude Opus 5.5. It
holds nothing private: the trial's own figures quoted here are counts and marks
only.

## For the Reader

This is the research behind the four-model trial of GPT-6.3 Astra, Gemini 4
Neon, Claude Fable 5.2 and Claude Opus 5.5. It answers three questions from
published work and the makers' own documentation: how to judge models with
models so the answer can be trusted, how to change the way a model writes, and
when it pays to use different models for different work.

The short version is this. A model judge is repeatable but not proven right, so
the trial's rules (both orders, no judge on its own maker, the reader's view
only) are the correct ones, and what is missing is a small, regular sample of
the person's own choices to tie the model readers to him, and more items: six sessions
can show only a near-unanimous preference. For writing, the makers agree that a
described reader and chosen examples work better than rules, and nothing
published tests that well on these models, so the trial's own tests are the best
evidence there will be. For mixing models, caching makes it costly to bring a
second model into a session, and the measured gains from doing so are small; a
second model earns its place at the edges, working from a short text of its own.

The document is long because every claim carries its source. Each part can be
read alone. Part 1 is evaluation, Part 2 is writing, Part 3 is mixing models.
After them come two working sections: the methods the evaluation tool should
implement, with defaults, and the candidates to test, with exact texts. Then
where the sources disagree, the verdict, and the bibliography.

## Question

Three questions, set by the trial:

1. **Evaluation method.** When models judge models, what goes wrong and what
   corrects it: position, own-maker preference, length, marks against pairs,
   rubrics, how many judges and readings, agreement statistics, ranking with
   honest intervals, sample size and when to call a result thin, repeats,
   measures of what a reader can answer against measures of impression, and how
   a few choices by one person can calibrate many model readers. Which tools and
   benchmarks are worth copying, and which to avoid.
2. **Steering how a model writes.** What the makers say about their own models,
   which parameters exist, rules against examples, a described reader, a revise
   step, a second model as editor, and what each costs.
3. **Different models for different work.** Routers, cascades, planner and
   executor, a writer or editor apart from the worker, reviewers from another
   maker, and the cost of switching models when prompts are cached.

## Method

All of the reading was done on 16 December 2026.

**Sources.** Primary sources were preferred throughout. For the makers, that
means their own documentation pages for the four models, read whole: Anthropic's
prompting guides for Fable 5.2, Opus 5.5, Opus 5 and Fable 5.1, its
best-practices, cost, caching, pricing and advisor pages; OpenAI's guides for
GPT-6, 6.2 and 6.3 Astra, its caching, reasoning and text pages; Google's
prompting strategies and Neon guide. For research, about 160 arXiv records were
checked by number against arXiv's own listing, about 60 recent abstracts were
read, and the full text of about 57 papers was fetched and the figures quoted
here were checked against it. Tool documentation (Inspect, promptfoo, DeepEval,
Ragas, LangSmith) and practitioner essays were read from their own pages.

**Strength of evidence.** Each group of claims is marked in the text with one of
four strengths. *Replicated* means independent groups found it on different
data. *Single study* means one paper, however careful. *Maker's own measurement*
means the maker measured it on its own models and benchmarks, which is primary
but unrefereed and interested. *Practitioner lore* means experienced people say
it and nobody has measured it in public. Where a figure is from memory and could
not be checked today, the text says so; there are five such places (the
comparative-judgement meta-analysis, reading speed, best-worst scaling, the
thresholds for Krippendorff's alpha and Chatbot Arena's style-control post).

**Computed here.** The Wilson intervals, sign-test thresholds and sample sizes
for 80% power in Part 1 were computed for this document from the standard
formulas, not taken from a source.

**What was not done.** No experiment was run. No product was changed. Searches
for controlled studies of rules against examples for prose style, of cross-maker
editing of prose, and of cross-maker code review counting defects found nothing
on point; that absence is reported as a finding and may reflect the search as
much as the field.

**Who wrote it.** This document was written by Claude Fable 5.2, one of the four
models in the trial. By Part 1's own findings, a model's reading of evidence
about its own maker and its rivals deserves a check by a model of another maker,
and this document has not had one.

**How the trial's own results are used.** The trial's figures (marks, pair
counts, answer counts, repeat rates) were given to this research by the trial
and are quoted as given. They are used to say what each finding means for the
trial, never as evidence for the finding.

## Findings

The findings are set out in full in the three parts that follow. In brief:

- **Judging.** Model judges repeat themselves well and agree with each other,
  and still reach only part of the way to human agreement on matters of taste
  ([Mukherjee and others][1]; [Norman and others][2]). Position, own maker,
  length and the form of the question each move verdicts by measurable amounts,
  and each has a cheap correction (Part 1).
- **Calibration.** A few dozen human choices, drawn at random and used as a
  correction, turn many model readings into an estimate with a valid interval
  ([Angelopoulos and others][3]; [Boyeau and others][4]).
- **Sample size.** The item is the unit ([Miller][5]). Six items can show only a
  unanimous preference; a three-to-one preference needs about thirty.
- **Writing.** The three makers agree that a described reader and examples steer
  prose better than rules, and that reasoning settings do not steer it at all;
  independent tests of this on current models are missing (Part 2).
- **Mixing models.** A change of model inside a cached session costs as much as
  25 to 50 ordinary turns, and measured gains from a second model on dependent
  coding work are small ([Anthropic's cost study][6]; [Lyu and others][7]). A
  second model pays when it works from a short text of its own (Part 3).

## Part 1: Judging Models With Models

The trial judges writing and code with model readers, so this part asks one
thing of the literature: when a model says reply A is better than reply B, how
far can that be trusted, and what has to be done to the reading before it can
be? The short answer is that a model judge is a repeatable instrument with known
distortions. Each distortion below has been measured, most of them more than
once, and each has a correction that costs little. What no correction supplies
is proof that the judge wants what the person wants. Only his own choices supply that,
and a few dozen of them are enough if they are drawn and used properly.

### What a Model Judge Can and Cannot Be Trusted For

The founding result is [Zheng and others][8], who built MT-Bench and compared
GPT-4's pairwise verdicts with those of expert people on 80 questions across six
models. Leaving ties out, GPT-4 agreed with people 85% of the time, and people
agreed with each other 81% of the time. That finding is why the practice spread.
It has been replicated in kind many times, and the replications are where the
limits show.

[Bavaresco and others][9] ran 11 models as judges over 20 datasets with human
labels and found the agreement varies widely from one dataset and one property
to the next, so that a judge validated on one task cannot be assumed valid on
another. [Thakur and others][10] found that judges with high percent agreement
with people could still give scores up to five points away from human scores,
and that only the strongest judges held up once agreement was corrected for
chance. [Mukherjee and others][1] took 42 judges and found that they agree with
each other about as much as people agree with each other, yet reach only 58 to
66% of human-level agreement with people on subjective rubrics. Judges converge
on an axis they share, and adding judges converges further onto that axis, not
onto the human one. [Norman and others][2], with 21 judges from 9 providers and
541,000 judgments, put the same point in their title: reliability without
validity. Their judges repeat themselves almost perfectly (test-retest above
0.95) while still showing position bias, and chance-corrected agreement on
MT-Bench sits 33 to 41 points below raw agreement. [He and others][11] add that
when model judges are compared against a human baseline matched for conditions,
the best judges fall below it.

Strength: replicated, across independent groups and several generations of
models. What it means for the trial: agreement among the three model readers
says the reading is repeatable. It does not say the reading is right. The
trial's finding that clear pairs repeat 23 times in 24 is a reliability figure,
and a good one. Whether the readers prefer what the person prefers is a separate
question that only the calibration step near the end of this part answers.

### Position: The Slot a Reply Sits In Changes the Verdict

[Wang and others][12] showed that by changing only the order in which two
answers were shown, a GPT-4 judge could be made to prefer Vicuna over ChatGPT on
66 of 80 questions. [Zheng and others][8] measured the same thing from the other
side: GPT-4 gave the same verdict in both orders on only 65% of pairs with the
default prompt, rising to 77.5% with examples in the prompt. [Shi and
others][13] ran 15 judges over about 150,000 instances and found position bias
is not random noise: it varies by judge and by task, and it grows as the two
answers get closer in quality. [Zarei and others][14], on summaries, found that
swapping order flips the verdict on up to 53% of pairs, and that offering an
Equal option together with a reflect-then-decide step cut order-driven
disagreement by 44 to 65%. For rankings of four or more, [Yuan and others][15]
show that rotating the list is not enough, because what a judge reads just
before an item also matters; a Williams square, in which every item follows
every other item equally often, balances both.

Strength: replicated. The correction is the one MT-Bench introduced and nobody
has bettered: show every pair in both orders to the same judge and count a
verdict only if it survives the swap; a verdict that flips is a tie. The trial
already reads both orders. Two refinements follow from the newer work. First,
allow the judge to say Equal. Second, report each judge's first-slot rate and
flip rate, because a judge that picks the first slot 70% of the time is
contributing noise to every close cell even after the swap.

### Own Maker: Judges Favour Their Own Text and Their Relatives'

[Panickssery and others][16] showed that models can recognize their own writing,
and that the more reliably a model does so the more it favours that writing as a
judge; fine-tuning a model to recognize itself better raised its self-preference
in step. [Wataoka and others][17] tie the effect to familiarity: judges score
text higher when it is more probable under their own distribution. [Li and
others][18] found the bias extends to relatives: a judge favours models from the
same family and models trained on its outputs. [Goel and others][19] found
judges favour models whose mistakes resemble their own, and that as models get
stronger their mistakes are becoming more alike. [Pombal and others][20] is the
result that matters most for a trial using observable checks: on objective,
rubric-based grading, judges are still over 50% more likely to wrongly pass
their own output than another model's, model scores on HealthBench shift by up
to 10 points, and panels reduce the effect without removing it. [Chae and
others][21] found that a bare label saying "yours" or "another model's" moves
scores in both directions on its own, and that with the label removed the effect
vanished on a task with no style to recognize.

The sources disagree on size. [Roytburg and others][22] re-ran earlier
measurements against a baseline that controls for the judged text actually being
better, and only 51% of the earlier cases stayed significant. [Chen and
others][23] make the same correction with a gold-judgment baseline. [Mahbub and
others][24] found that swapping synonyms to hide authorship reduced
self-preference, but that neutralizing style more completely brought it back,
which says the recognition happens at more than one level. I trust both sides:
the effect is real and replicated, and its size in any one setting is unknown
until measured there, because the judge's own model is often truly better on the
thing being judged.

What it means for the trial: the trial's own count, a Fable judge putting Fable
first in 8 of 8 and 11 of 11 readings, is far outside anything a quality
difference explains when the other makers' judges disagree, and it matches the
direction of every study above. The rule the trial reached (no judge reads its
own maker's work, no author labels) is the literature's rule. One more step is
worth taking: report the own-maker lift as a number every round, meaning how
often a judge puts its maker's arm first, less how often the other judges put
that arm first. That turns a known bias into a measured one, and it is the check
that would catch a relative (Opus judging Fable) leaking preference.

A second caution comes from [Kim and others][25], who compared the errors of 350
models: when two models are both wrong they give the same wrong answer 60% of
the time, and the largest, most accurate models err alike even across makers.
Three makers are better than one, but three frontier judges are less independent
than three people.

### Length and Looks

Judges favour longer answers. [Saito and others][26] measured it against human
preference and found the model's lean toward the longer text exceeds people's.
[Dubois and others][27] found AlpacaEval's ranking could be gamed by asking a
model to be more verbose, and fixed it by fitting a regression on the length
difference and reporting the win rate the model would have had at equal length;
the corrected ranking's Spearman correlation with human Arena votes rose from
0.94 to 0.98. [Hu and others][28] argue length acts through the amount of
information a longer answer carries, so the bias is partly a real preference for
content and partly not. [Zarei and others][14] separated the two on summaries:
the longer summary won 74% of decided pairs, and still 57% when both were held
to a fixed length budget. Against these, [Norman and others][2] found verbosity
bias under 0.011 on their rubric across 21 current judges.

I trust neither figure as a constant. Length bias depends on the rubric (it is
larger when the judge is asked which is "better" than when asked whether a
stated criterion is met) and on the judge. So the tool should measure it each
run: store word counts, print how often the longer reply won, and fit the
ranking model with a length term so the raw and length-adjusted results sit side
by side. This matters to the trial directly, since one arm (Astra when
explaining) runs to 4,200 words and another writes in lists.

Looks matter in the same way. Chatbot Arena's operators added markdown counts
(headers, lists, bold) beside length as covariates in their ranking model and
reported that rankings shift once style is controlled; I could not fetch that
post today and cite it from memory. [Zheng and others][8] found a cruder case:
an answer that only listed things repeatedly fooled Claude-v1 and GPT-3.5 judges
91.3% of the time. For a trial in which one arm writes nine lines in ten as list
items, the share of lines that are list items belongs in the stored record as a
covariate.

### Marks or Pairs

The older finding is that pairs track people better than marks. [Liusie and
others][29] found pairwise comparison beat absolute scoring for moderate-sized
models across summarization and dialogue sets, and [Liu and others][30] found
the same and built a ranking method on it. Marks have known defects: [Stureborg
and others][31] found judges give skewed distributions of marks, anchor one
property's mark on another's when several are judged together, and change their
marks on rewordings that mean nothing to a person; [Kim and others][32] found
the shape of the scale alone (1 to 5, 1 to 10, 0 to 100) moves the result while
the underlying judgment stays the same; [Li and others][33] found marks shift
with the order in which the rubric describes the scores, the labels used for
them and the score given to a reference answer.

Newer work shows pairs have their own failure. [Yagubyan and others][34], over
29 tasks and 50 repeated trials, found pair verdicts flip 13.6% of the time on
identical reruns, and that judges declare a winner in pairs whose own absolute
marks differ by only 0.19 to 0.36 points of ten: a forced choice manufactures a
winner out of a tie. Cross-judge agreement was 76% (kappa 0.51), and rewording
the prompt changed the majority in 25% of cases. [Tripathi and others][35] found
pairwise verdicts flipped in about 35% of cases when a distracting feature was
planted in one answer, against 9% for absolute scores, because a comparison
invites the judge to seize on any visible difference.

Where they disagree, I side with this reading: pairs are more sensitive, and
that cuts both ways. They detect real small differences that marks blur, and
they also amplify irrelevant differences and force winners. The designs that
survive both sets of findings use pairs with an explicit tie, in both orders,
repeated, and never treat a single pair verdict as data. Marks are kept only as
a secondary, on a short scale with each point described, and shown as a
distribution. A third form, yes or no answers to observable checks, is the most
stable of the three for explaining why one reply won (next section).

What it means for the trial: the marks out of ten (Astra 7.8, Opus 6.0, Fable
5.4, Neon 4.5) are the weakest evidence in it, and differences under about half
a point should not be read at all. The pairwise counts (Opus over Fable 78 to 18
readings) are the stronger evidence, with the caution that 96 readings on six
sessions are six data points.

### Rubrics and Checks

A rubric helps when it names something a reader could observe, and misleads when
it only names a quality. [Liu and others][36] (G-Eval) showed that a judge given
criteria and asked to reason first correlated better with people than earlier
metrics; [Chiang and Lee][37] then showed that the gain came from asking the
judge to explain itself, not from the auto-generated steps. [Hashemi and
others][38] found a nine-question rubric with a small calibration layer trained
on human labels predicted people's overall satisfaction, on a scale of 1 to 4,
with half the error of the uncalibrated judge. [Pan and others][39] tested
judges item by item on 3,486 checked instances of instruction following and
found even GPT-4o right only 56% of the time on the hard subset; asking the
judge to reason before answering helped. Two warnings stand out. [Bagaria and
others][40] found a judge's scores could be predicted from the rubric text
alone, without the answer: the rubric was steering the mark. [Han and
others][41] found that clarifying a rubric raised agreement among judges (alpha
up 0.069) while agreement with people did not move: a sharper rubric makes
judges agree with each other, not with the reader.

Practitioners who run these systems reach the same place by another road. [Hamel
Husain][42] and [Eugene Yan][43] both advise binary pass or fail checks tied to
one named failure each, written after reading real outputs, over 1 to 5 scales
for several qualities at once. [Shankar and others][44] observed why: people do
not know their criteria until they have graded outputs, and the criteria move as
they grade ("criteria drift"). Strength: the studies are single studies each;
the practitioner advice is lore, consistent with them.

What it means for the trial: the trial's observable checks ("the first sentence
answers what was asked", "a reader lost the thread") are the right form. They
should be written from the person's own remarks on real replies, kept few, and each
should be answerable yes or no from the text alone. They explain a preference;
they should not be summed into a score that replaces it.

### How Many Judges and How Many Readings

[Verga and others][45] found a panel of several smaller models from different
families agreed with people better than a single large judge, at under a seventh
of the cost. [Zhu and others][46] explain what a panel is for: each judge
carries a fixed offset that does not shrink however many items it reads, so
judge choice is a source of error that only varying the judge removes; assigning
judges in rotation cancels the offsets at the cost of a single judge. The limit
is the one already given: [Mukherjee and others][1] show a panel converges on
what the judges share, so it cannot correct an error they have in common. And a
split panel is not a failed panel: [Sasahara and others][47] show from a simple
binomial model that the more judges there are, the more often at least one
dissents, even when the majority is right, so splits should be reported and
expected, not hidden.

On repeats, [Yagubyan and others][34] give the only direct measurement I found:
taking 50 readings as the truth, a majority of 11 readings recovered it 95% of
the time, and noisy items needed 15. [Schroeder and others][48] make the general
point that a single reading of a judge is a draw from a distribution and should
be treated as one. And the thing being judged varies as well as the judge:
[Miller][5], [Song and others][49] and [Madaan and others][50] all find that the
spread between repeated runs of the same model is often as large as the gap
between models, so a comparison built on one generation per arm cannot tell a
model difference from a lucky draw.

Defaults that follow: three judges from three makers, none with an arm in the
comparison; every judge reads every cell in both orders, which gives six
readings; if the six agree, stop; if they split 4 to 2 or closer, read again to
twelve and mark the cell close whatever the majority says. Where money allows,
generate each reply twice per arm, because that is the variance nothing else in
the design can see. The trial's own figures support stopping early on clear
cells (23 of 24 repeat) and reading more on close ones (9 of 12).

### Agreement Statistics

Percent agreement flatters. If two readers both say "A is better" 80% of the
time, they agree 68% of the time by chance alone. The corrected statistics
subtract that: [Cohen's][51] kappa for two raters, [Scott's][52] pi (which
Thakur and others use) when the raters are treated as interchangeable, and
[Krippendorff's][53] alpha for a panel, for missing readings and for ordered
scales. The usual reading of alpha, from memory of Krippendorff's own advice, is
that under 0.667 should not be relied on, 0.667 to 0.8 supports tentative
conclusions, and above 0.8 is good. [Brocai and others][54] add a caution
specific to pairs: consistency figures are dominated by the close pairs, so a
set with many close pairs looks unreliable and a set with few looks reliable,
whatever the judge. Report agreement on far-apart pairs and close pairs
separately. For judging whether a model reader may stand in for a person,
[Calderon and others][55] give a test that needs only a few human annotators:
the model passes if it agrees with the group at least as well as a left-out
human does.

### Ranking Several Models With Honest Intervals

When several arms are compared pair by pair, the standard model is [Bradley and
Terry's][56]: each arm has a strength, and the chance A beats B is A's strength
over the sum of the two. [Davidson][57] extended it to ties. Chatbot Arena moved
from online Elo to Bradley-Terry fitted by maximum likelihood, with intervals
from bootstrap resampling, for the reasons [Chiang and others][58] give;
[Boubdir and others][59] showed online Elo's ratings depend on the order the
matches arrive in and on its update constant, and are unstable at small samples.
Elo should not be used in a trial this size.

Three things keep the intervals honest. First, resample items (sessions or
tasks), not readings: [Miller][5] shows that treating clustered observations as
independent can understate the error several-fold, and that comparing two arms
on the same items by paired differences removes the variance the items share.
Second, with few items one arm can win every comparison, and then the
maximum-likelihood strength is infinite; a weak prior (equivalently, half a win
and half a loss added for each pair) keeps it finite, and the report should say
it was used. Third, report what a reader can use: "A is preferred to B in 78% of
readings, interval 55 to 92% over six items" and "A ranks first in 71% of
resamples", not rating points. [Bakshi and others][60] found the model's central
assumption fails for near-copies: in Arena votes, matches between similar models
were 1.37 times as decisive as Bradley-Terry predicts. With two Claude arms in a
four-arm trial, the direct head-to-head between them should be reported from its
own readings, not inferred from how each did against the others.

For a single share, such as "5 of 6 sessions", use the [Wilson][61] score
interval, which [Brown, Cai and DasGupta][62] showed behaves properly at small
counts where the textbook interval does not. Computed for the trial's own
counts: 6 of 6 gives 61 to 100%; 5 of 6 gives 44 to 97%; 10 of 12 gives 55 to
95%; 23 of 24 gives 80 to 99%; 42 of 48 gives 75 to 94%, though that last one is
only honest if the 48 replies come from 48 separate items.

### How Many Items, and When to Say Thin

[Card and others][63] showed that most published comparisons in the field were
too small to detect the differences they claimed, and that underpowered studies
which do find something overstate it. The arithmetic for this trial, by exact
sign test on items (each item won by one arm or the other): with 6 items, only 6
of 6 rules out a coin flip; with 10, 9 are needed; with 12, 10; with 20, 15;
with 30, 21. Turned around, to find a true preference four times in five takes
12 items if the true split is 90 to 10, 20 items at 80 to 20, 30 at 75 to 25, 49
at 70 to 30, 90 at 65 to 35 and 199 at 60 to 40. Six sessions can establish only
a near-unanimous preference. Opus over Fable by 78 readings to 18 is probably
that; nothing closer can be claimed from six.

Human comparative judgement has the same shape. The method goes back to
[Thurstone][64] and is used to mark essays ([Pollitt][65]); [Verhavert and
others'][66] meta-analysis found, as I recall it, that reliability of 0.70 needs
roughly 10 to 14 comparisons per script and 0.90 needs 26 to 37. That is from
memory and should be checked before it is quoted.

The tool should therefore print THIN beside any headline where one of these
holds: fewer than 12 items; the interval crosses 50%; judges of different makers
disagree on direction; the cell's repeat rate is under 80%; one generation per
arm; no human labels yet. And the question, the primary measure and the stopping
rule should be written down before the readings are run, because choosing among
measures after seeing them is how a trial this size finds something that is not
there ([Simmons and others][67]).

### Measuring What the Reader Can Answer

The trial's most useful measure, how many of the reader's questions can be
answered from the reply alone, has a ten-year line of research behind it in
summarization. [Eyal and others][68] (APES) scored a summary by how many
questions written from the source a reader model could answer from the summary.
[Wang and others][69] (QAGS) turned it round to catch false statements:
questions are written from the summary and answered from the source, and
disagreement marks an unsupported claim; its correlation with human judgments of
factual consistency was 54.5 on CNN/DailyMail against 17.7 for ROUGE-2. [Durmus
and others][70] (FEQA) is the same idea. [Scialom and others][71] (QuestEval)
ran both directions, giving a recall measure and a precision measure, and needed
no reference summary. [Deutsch and others][72] showed such measures do capture
content quality and that their ceiling is set by the question-answering model's
own errors. [Fabbri and others][73] found, in a controlled comparison, that the
components matter a great deal: the choice of question-answering model and of
answer comparison moved the result more than the overall design. [Zhang and
others][74] (QAPyramid) break the reference into fine question-answer pairs,
descending from the [Pyramid method][75], and get high agreement among
annotators without experts. On the human side, [Agrawal and Carpuat][76] tested
simplified texts by giving people reading-comprehension questions, and found
that even the best system left readers unable to answer at least 14% of the
questions from the simplified text. [Krishna and others][77] found for long
summaries that judging small units gives higher agreement than judging the
whole.

Strength: replicated as a family; each paper is a single study. What it means
for the trial: the answer count is a real measure with a known weakness, which
is that its quality is the quality of its questions and of the answering model.
So the questions should be written from the source (the session) by a model that
sees no reply, keyed to what the person needs from a status reply (where the whole
stands, what needs him, what happens next, what changed). A reader model holding
only the reply answers, and a grader marks each answer right, wrong or not
answerable. Wrong is worse than not answerable and should be counted apart. Two
extra counts cost nothing: right answers per hundred words, and right answers
from the first hundred words alone, which is what a tired reader gets
([Brysbaert][78] puts silent reading of non-fiction near 240 words a minute,
from memory, so a 4,200-word reply is seventeen minutes).

The trial already shows why preference and answerability must be kept as two
axes: Fable's replies hold the most (70% answerable) and are followed least;
Astra's are the easiest and hold the least (37%). A single number would hide
exactly the trade the trial exists to see.

### Calibrating Many Model Readers With a Few of the person's Choices

This is the newest and most useful part of the literature. The idea,
prediction-powered inference, is from [Angelopoulos and others][3]: take many
cheap model labels and a few human labels on a random subset; the model labels
give the estimate its precision, and the difference between human and model on
the subset corrects its bias, with a valid interval. [Boyeau and others][4]
applied it to model evaluation and found it worth up to 50% more human labels
than were actually collected. [Chatzi and others][79] apply it to rankings from
pairs and report rank sets with coverage guarantees; [Sargent and others][80]
extend that to human labels gathered adaptively. [Lee and others][81] give the
simplest version for a pass rate: measure the judge's sensitivity and
specificity against human labels, correct the observed rate, and carry both
uncertainties into the interval. [Rizzuto and others][82] set out how to report
it.

The limits are stated just as clearly. [Dorner and others][83] prove that when
the judge is no more accurate than the model it judges, which is the case at the
frontier, no such method can save more than half the human labels. [Fiedler and
others][84] show that one calibration shared across arms can reverse the sign of
a comparison, because a judge's errors differ by arm; calibrate each pair of
arms on its own labels. [Shen and others][85] and [Gligoric and others][86] show
how to weight judges by how wrong they may be, and how to spend human labels
where the judge is least sure. [Jung and others][87] trust a judge only where
its confidence clears a bar that guarantees a chosen level of human agreement,
and send the rest to a person.

On making a judge resemble one person: [Dong and others][88] found a judge given
a persona is unreliable at predicting that person's preferences overall, but
accurate (above 80%) on the items where it reports high certainty. [Ryan and
others][89] built per-person judge prompts from a person's own past choices and
gained 4.4% in accuracy at predicting them. [Liu and others][90] calibrate a
judge by drafting criteria from human-labelled examples. So a handful of the person's
choices used as examples helps a little; used as a test set and a correction
they help a great deal more.

What it means for the trial, concretely: each round, the tool draws about 24
blind pairs for the person, which is ten minutes. Half are drawn at random from all
cells, so that his agreement with the panel can be estimated without bias; half
come from cells where the panel split, where his word decides most. The draw
probabilities are stored, since the correction needs them. The tool then prints
each judge's agreement with him as a count with a Wilson interval and a
chance-corrected figure, and reports the headline as the panel's estimate
corrected by the difference seen on his pairs. With 24 pairs, agreement on 20
puts the low end of the interval at 64%; agreement on 16 or fewer leaves the
interval reaching down past a coin flip, so that judge has not been shown to
track him at all. Choices of his that are put into a judge's prompt as examples
must never be among the ones the judge is tested on.

### Judging Code

Model judgment of code is weaker than model judgment of prose, and passing tests
is weaker than both as a stand-in for "would be merged". [Mittal and others][91]
compared 13 judges with developers on code evaluation and found even the best
fell short of human annotators by 12 to 23%, with different biases from the
developers'. [METR's note][92] of March 2026 had four maintainers review 296
model-written changes over 95 SWE-bench Verified tasks: about half of the
changes that passed the hidden tests would not have been merged, and the
maintainers' merge rate ran about 24 points under the automated grader's pass
rate (the human-written reference changes were accepted 68% of the time, which
is the ceiling to compare against). Strength: one study each, the second by a
careful independent group.

What it means for the trial: 23 of 23 changes passing hidden tests is a ceiling,
as the trial already says, and by METR's figures roughly half of such passes may
still fail a maintainer's review. The discriminating measure is the one the
trial has started on: a blind reading of each patch against what was actually
merged, by readers of other makers, with the person's own merge-or-not on a sample as
the calibration.

### Tools and Benchmarks: What to Copy and What to Avoid

[Inspect][93], from the UK AI Security Institute, is worth copying for its
structure: the thing that produces an answer is separate from the thing that
scores it; "epochs" repeat each sample and a named reducer combines the repeats;
standard errors are reported by default; every sample is logged whole. It also
has a default to avoid: its model-graded scorer grades, unless told otherwise,
with the model under test, which is the own-maker fault built in.
[promptfoo][94] is worth copying for its declared matrix (prompts by models by
checks), its caching, and the fact that a rerun costs nothing; OpenAI is
retiring its own [Evals product][95] on 30 November 2026 and points users to it.
Its model-graded checks (`llm-rubric`, `select-best`) use one grader, one
reading and no order swap, and should not be used as they come. [DeepEval][96]
and [Ragas][97] package single-judge scores from 0 to 1 under names like
"faithfulness"; the names are useful as a list of what to check, and the numbers
should not be trusted without the corrections above. [LangSmith's pairwise
evaluators][98] offer to randomize order per comparison, which hides position
bias in the average without measuring it; showing both orders is better.

Among benchmarks, MT-Bench gives the both-orders rule; AlpacaEval 2 the
length-controlled win rate; Chatbot Arena the Bradley-Terry fit with bootstrap
intervals and style covariates. Arena also supplies the cautions: [Singh and
others][99] documented how private testing and unequal sampling let makers pick
their best variant and distort the board, and [Fleisig and others][100] showed
that strategic votes, prompts and entries can each lift a model 15 to 20 places
on a Bradley-Terry board. The lesson for a private trial is to fix the arms and
the number of tries before looking. [Biderman and others][101] collect the dull
disciplines that make results repeatable: pin versions, keep every prompt and
output, report the spread across runs.

## Part 2: Steering How a Model Writes

The trial found that the models differ more in how they write to the person than in
what they build, and that his written standard helped one model, did nothing for
another and made a third worse. This part asks what is known about changing how
a model writes: what each maker says about its own model, which controls exist,
and what independent studies show about rules, examples, a described reader, a
revise step and a second model as editor.

The evidence here is of a different kind from Part 1. The makers' guides are
primary and specific to the four models in the trial, and they are the strongest
source available; but they are the makers' own observations, mostly without
published figures. Independent studies of prose style on current models are few.
I searched arXiv for controlled comparisons of rules against examples for
writing style, of prohibitions against positive instructions, and of one maker's
model editing another's prose for readability, and found nothing that answers
any of the three directly. So most of what follows is either a maker's word or a
study of an older or neighbouring question, and I say which each time. That
thinness is itself a finding: the trial's own tests of these levers will be
better evidence than anything published.

### What Each Maker Says About Its Own Model

**Claude Fable 5.2.** [Anthropic's guide][102] says outright that the reasoning
control is not a writing control: "Effort has little effect on the length of
assistant turn responses. Use prompting to change the length and tone of
replies." It says Fable follows style rules closely, to a fault: "a hard limit
such as 'one instruction per sentence, in 20 words or fewer' can make its prose
choppy", and advises removing rules no longer needed before adding more. It
names the final report after long work as the place Fable's writing is weakest,
and supplies a block of text headed "Communicating clearly" that describes a
reader who "has not seen your tool calls, your reasoning or the files you
opened, and may be switching in from other work", asks for the key points in the
first sentences, plain words, no term "that you made up during the work", and
"mostly" the style of Simplified Technical English. Anthropic reports that the
block made reports less dense and sentences shorter. Strength: maker's own
measurement, unquantified. It fits the trial exactly: Fable's replies hold the
most and are followed least, and a standard full of hard rules made them worse
(5.4 to 5.0).

**Claude Opus 5.5 and Opus 5.** The [Opus 5.5][103] and [Opus 5][104] guides
give the same two general laws as [Anthropic's best-practices page][105]. The
first is to say what to do and why, not what to avoid: "positive examples of the
communication style you want tend to be more effective than instructions about
what not to do", and the model "treats an instruction that contains 'never' as
absolute". The second is that the prompt's own style leaks into the output:
"removing markdown from your prompt can reduce the volume of markdown in the
output". Examples are called "one of the most reliable ways to steer format,
tone and structure", three to five of them, varied so the model takes the manner
and not the template. The [Fable 5.1 guide][106] notes that model's prose can
run dense, with longer sentences and fewer paragraph breaks, and gives a text
that defines "mannered prose" (metaphor and flourish in place of direct
statement) and asks for it to be removed. Strength: maker's guidance, lore in
form, but consistent across four documents and several model generations.

**GPT-6.3 Astra.** [OpenAI's GPT-6 guide][107] describes the model's default in
the trial's own words: it "tends toward detailed, formatted responses" and
"tends to use lists, tables and Markdown to make responses scannable", and gives
a text asking for paragraphs by default. The [6.2 guide][108] says that version
"is more concise and direct by default than earlier models" and that on longer
tasks it "can carry shorthand from its reasoning or from other agents into its
final answer"; it gives two more texts, one asking for a self-contained final
answer written "anew for the intended reader" and one asking for the reader's
own terminology with the technical detail kept. The [6.3 guide][109] adds a
"Writing for others" note ("include the intended audience and purpose with the
request") and one piece of method: start from the existing prompt and remove
broad instructions about formatting one at a time, keeping only the conventions
the application relies on. The trial saw both habits: Astra's status replies are
the easiest to read and hold the least, and its explanations run very long.
OpenAI's [personality cookbook][110] treats tone and verbosity as something to
define once in the system prompt and "validate through evals". Astra is also the
only one of the four with a parameter for writing: [`text.verbosity`][111], set
to `low`, `medium` (the default) or `high`. Strength: maker's guidance.

**Gemini 4 Neon.** [Google's prompting guide][112] and [Neon guide][113] give
the least. There is no writing parameter; temperature, top_p and top_k are
ignored on Neon; the default is "direct and efficient", and "if you need a more
conversational or detailed response, you must explicitly request it". Examples
that show the wanted length and form are the lever Google names. Strength:
maker's guidance.

Read together, the three makers agree on more than they differ. All three say:
describe the reader and the purpose; prefer examples to rules; state what is
wanted; remove instructions before adding them. None claims a parameter that
makes prose easier to follow.

### Parameters

The only writing parameter among the four is Astra's `text.verbosity`. It
governs how much is said, not how well, and OpenAI lists it among the settings
that change the cached prefix, so it is set at the start of a session and left.
The reasoning controls (`effort` on Claude, `reasoning.effort` on Astra,
`thinking_level` on Neon) govern how much the model thinks. Anthropic says
plainly, for Fable 5.2 and Opus 5, that effort barely moves reply length
([effort page][114]); OpenAI and Google make no claim about prose either way.
Sampling temperature is not available as a style lever on any of the four in the
way it once was.

Output length is, though, a cost lever. [Anthropic's cost page][6] reports a
task where asking for a one-line answer cost $0.49, two lines $0.57 and a memo
$1.40, with accuracy between 78 and 85% for all three. And the Fable 5.2 guide
notes that a text making the model write a message before its first tool call
raised output tokens per task by roughly 20%. So a style that says less costs
less; the trial's answer count is what protects against saying too little.

### Rules and Examples

Makers say examples beat rules, and positive instructions beat prohibitions.
Independent evidence on prose style is thin, and what exists points the same way
without settling it.

On prohibitions, [Freeburg][115] measured what happens when models are told to
avoid markdown: headers, bullets and bold were eliminated or nearly so, but em
dashes persisted in most models even under explicit prohibition, at up to 9.1
per thousand words. Structure can be forbidden; a habit of phrasing cannot, or
not reliably. [Castricato and others][116] studied the general problem (telling
a model not to mention something) and found prompting alone weak enough that
they fine-tuned to fix it. Both are single studies on models older than the
trial's.

On rules, the makers' own warnings are the best evidence: Fable follows hard
limits literally and its prose turns choppy; "never" is read as absolute. The
trial has reproduced this (the person's standard as rules took Fable from 5.4 to 5.0).
[Tam and others][117] found, on a different question, that the stricter the
format a model is held to, the worse it reasons. That is a single study and
about structured output, but it is the same shape of effect: constraint on form
has a cost in substance.

On form of the prompt, [Sclar and others][118] showed that meaning-preserving
changes to a prompt's layout move task accuracy widely, and that which layout is
best differs from model to model. That is a single, widely cited study, and it
has one direct consequence for the trial: a steering text tuned on one model
cannot be assumed to work on another. Each lever has to be tested per model,
which is how the trial is already set up.

On examples, I found no controlled study of example-led against rule-led
steering of prose on models of this generation. The makers' agreement is the
evidence, and it is lore. The known risk, which the makers state, is that a
model copies the examples' surface (their length, their headings) instead of
their manner; varying the examples and saying what to take from them is the
stated remedy.

### A Described Reader

Both Anthropic's and OpenAI's writing texts are built around a described reader:
someone intelligent who has not seen the work and is arriving from something
else. That is a different thing from a label. Studies of audience labels find
they work poorly: [Rooein and others][119] asked models to answer science
questions for stated ages and education levels and found each model has a
readability range it stays in, "even when prompted"; [Imperial and Tayyar
Madabushi][120] found the same for named readability standards. [Zheng and
others][121] found that giving the model itself a persona ("you are a...") does
not improve accuracy, and that which persona helps is close to random. Strength:
replicated for labels and personas; all on older models.

The reading that reconciles these with the makers is that a label ("for a busy
executive") gives the model nothing to act on, while a description of the
reader's situation (what he has not seen, what he knows already, how he reads)
tells it what to supply and what to leave out. That is an inference, not a
finding, and it is cheap to test: the described-reader candidate in the list
below is ninety tokens.

### Density

The trial's central tension, between holding everything and being followed, has
one direct study. [Adams and others][122] had GPT-4 write summaries of
increasing density at fixed length and asked people which they preferred, over
100 news articles: people preferred summaries denser than the model's default
and almost as dense as human-written ones; the authors conclude there is a trade
between informativeness and readability. On the other side, [Borisov and
others][123] measured excess length on prompts with a short ideal answer across
76 assistant models and found an order-of-magnitude spread between models, with
padding and formatting overhead as distinct habits of particular models. Both
are single studies. They support the trial's two-axis reading: there is a best
density for a reader, models sit on either side of it by habit, and the habit is
a property of the model that prompting moves only part of the way.

### A Revise Step

Asking a model to reread and improve its own text helps style and is unreliable
for substance. [Madaan and others][124] (Self-Refine) had a model critique and
rewrite its own output across seven tasks and found people and metrics preferred
the result, by about 20 points on average. [Xu and others][125] then measured
six models and found the loop does improve fluency and understandability, and
also amplifies the model's bias toward its own text: it rates its revisions
better than they are. Outside feedback that was accurate turned that into real
gains. [Huang and others][126] found models cannot reliably correct their own
reasoning without outside feedback and sometimes get worse. [Kamoi and
others'][127] survey concludes that self-correction works where feedback is
reliable and external, and that no earlier work shows it working from a model's
own prompted feedback outside tasks unusually suited to it. Against the worry
about self-bias, [Guey and others][128] found no detectable tendency for an
author model to reject verified-good fixes to its own draft more than a fresh
model does (gap -5.1 points, interval -12.9 to +2.7, 85 comparisons).

Strength: replicated that self-revision improves surface readability; replicated
that it does not find its own errors of fact. For the trial this is good news in
a narrow way, since readability is exactly what is wanted. But a writer
rereading in the same session still holds everything that makes its own
shorthand clear to it, which is why the trial's judges had to be denied the
evidence. A rewrite by a reader that does not hold the session removes that
advantage. I found no study of that arrangement for prose; it follows from the
trial's own finding about judges and is the candidate I would test first.

### A Second Model as Editor

No study I found measures one maker's model editing another's prose for a
reader. What exists is adjacent. The self-preference work in Part 1 says a model
rates its own maker's style higher, which is a reason to expect an editor from
another maker to see faults the author's maker passes. [Xu and others][125] say
outside feedback is what makes revision work. And the trial's own numbers say
the four models have different strengths: Fable holds the most, Opus explains
best, Astra reads easiest. An editor that is told to keep every fact and add
none cannot make a reply thinner than its draft, and may make it easier. That is
a prediction from the trial's data, not a result from the literature.

The costs are known. An editor that reads only the draft and the person's line costs a
few thousand tokens, cents per message and ten to twenty seconds. An editor that
reads the whole session costs the whole session at uncached price on a second
model, which Part 3 puts at about a dollar for a 200,000-token session. So the
editor should see the draft only. The risk is that an editor without the session
smooths over something it does not understand; the remedy is to have it mark
what it cannot make sense of instead of guessing, which also yields a free count
of how allusive each model's drafts are.

### Where This Leaves the Trial

The makers' advice, the studies and the trial's own results agree on an order of
trial. First remove: take hard limits and prohibitions out of the standard and
state it as prose with reasons. Then describe the reader. Then show examples
the person has chosen. Then add a cold rewrite, by the same model or another. Each
step is cheap, each is testable in a day with the tool Part 1 describes, and
each is expected to work differently per model, so each is tested per model. The
exact texts are in the candidates section.

## Part 3: Different Models for Different Work

The trial asks whether one model should do everything or whether the work should
be split: one model to plan and another to build, one to work and another to
write to the person, reviewers from another maker. This part sets out what has been
measured about each kind of split, and what it costs to change models inside a
conversation whose prompt is cached.

The evidence divides cleanly. For question-answering workloads, routing and
cascading between a cheap and a dear model is well studied and saves real money.
For long agentic coding work, the best evidence is recent, partly the makers'
own, and mostly cautious: a second model pays in a few named situations and
otherwise loses to the first model run at a different effort. The economics of
caching explain much of why.

### Routers and Cascades

A router picks a model per request before answering; a cascade tries the cheap
model first and escalates if the answer looks poor. [Chen and others][129]
(FrugalGPT) showed a learned cascade could match GPT-4's accuracy on several
question sets at up to 98% lower cost. [Ong and others][130] (RouteLLM) trained
routers on human preference data and cut cost by more than half on some
benchmarks without loss of quality. [Ding and others][131] sent up to 40% fewer
calls to the large model with no drop in quality, and [Aggarwal and others][132]
(AutoMix) cut cost by over half by having the small model check its own answer
and escalating on doubt. [Hu and others][133] (RouterBench) is the common
benchmark. [Dekoninck and others][134] proved what the best combined strategy is
and found the deciding factor in every case is how well answer quality can be
estimated beforehand. [Mahmood and others][135] modelled the choice and found
that in nearly all cases the best policy is a fixed route with no cascading.

Strength: replicated, on single-turn question answering. It transfers poorly to
long coding sessions for two reasons. The unit there is a session of hundreds of
turns, not a request, and difficulty is not visible at the start. And a cascade
inside a session means a model switch, which the caching section below shows is
expensive. What does transfer is the escalation idea applied to whole tasks,
which Anthropic has measured (below).

### What the Makers Measured About Pairing Their Own Models

[Anthropic's cost page][6] is the most useful single source in this part,
because it reports negative results. Its summary instruction is: "Tune one model
before you add a second: sweep effort on your current model first, because most
workloads end there... Build a pairing only if it beats the single model's whole
curve of score against spend."

Its measurements, all Anthropic's own, on its own benchmarks:

- Effort is the first lever. On a SWE-bench Pro subset, Opus 5.5 at `medium`
  solved 92.8% of tasks at $0.22 per solved task; Fable 5.2 at `high` solved
  96.3% at $1.39. Three and a half points cost six times as much.
- Escalating failures beats running everything high. Opus 5.5 at `low`, with
  only the failures re-run at `high`, solved about 97% for about $0.17 a task,
  against 95.3% for $0.29 with everything at `high`. This is a cascade over
  effort inside one model, and it needs a cheap test of failure (here, the
  task's tests).
- An advisor barely pays. Opus 5.5 working, with Fable 5.1 consulted through the
  [advisor tool][136], scored 1.7 points higher than Opus alone, "at the edge of
  run-to-run noise", for about 2.1 times the cost; where the worker rarely
  consulted, there was no gain or a loss.
- An orchestrator pays in two cases only: work larger than one context window,
  and routine work with a long cost tail. On a defect search over 22 million
  tokens, Opus 5.5 with Sonnet 5.5 subagents cost about a third less than Opus
  alone and scored about the same; putting Fable 5.2 in as the orchestrator cost
  19% more for the same score. "When the work is one dependent chain, or fits in
  a single context without a long cost tail, the orchestrator's model alone at
  lower effort came out ahead in every case measured."
- Cheap subagents trade quality for cost at about the rate lower effort does.
  Adding Haiku 5.5 subagents to Opus 5.5 on coding tasks cut cost per attempt by
  32% and the pass rate by about 4 points.

Strength: maker's own measurement, with methods and intervals published on the
page. It is unusual for a maker to publish that its own multi-model features
mostly do not pay, and I weigh it more heavily for that.

The makers' product guidance is more optimistic than their measurements. The
[Fable 5.2 guide][102] says "early testers had good results with Claude Fable
5.2 as the planner and orchestrator for other models". [Claude Code][137] ships
a mode that plans on Opus and executes on Sonnet, and an [advisor][138] setting.
[Google's Neon guide][113] documents Neon as planner or verifier with Hydrogen
running the worker steps. OpenAI's [model-selection page][139] advises trying
one model at two reasoning settings before reaching for another. These are lore
or product description, without figures.

### Planner and Executor

The best-known result is [Aider's][140] of September 2024: an "architect" model
describes the change and an "editor" model turns the description into file
edits; o1-preview as architect with DeepSeek or o1-mini as editor scored 85% on
Aider's editing benchmark, the best then recorded, and the split improved many
models over their solo scores. The stated reason matters: the reasoning models
of the day were poor at producing edits in the required format, so the split
relieved a weakness in the planner. Strength: one practitioner's benchmark, well
documented. It should not be read as showing that planning and building are
better apart in general; current frontier models do not have that weakness.

[Jiang and others][141] give the most relevant recent study: across role
assignments, teams that put different models in different roles sat on the
cost-accuracy frontier, up to 44% more accurate than same-model teams of equal
cost, and which role was the bottleneck (planner or executor) depended on the
domain. [Dong and others][142] found a strong model giving a weak one a short
hint (10 to 30% of a full answer) recovered most of the strong model's accuracy
on math and code benchmarks at 42 to 94% lower cost. Both are single studies;
both say a split can pay when the strong model's contribution is short and the
weak model's work is long.

What it means for the trial: the trial found Astra's patch weakest unless the
request names the repository's standard, and Fable's strongest. A Fable plan
that names the standard in words, handed to Astra with the repository, is the
arrangement these two studies favour (short strong contribution, long cheap
execution), and Anthropic's rule says what it must beat: Fable alone at a lower
effort.

### Many Agents, One Agent

The claim that several agents beat one has not held up well. [Du and
others][143] showed models debating each other improved reasoning and factual
accuracy; [Smit and others][144] then found debate does not reliably beat
simpler methods such as sampling one model several times, and is sensitive to
tuning. [Wang and others][145] (Mixture-of-Agents) layered several models and
topped AlpacaEval 2; [Li and others][146] (Self-MoA) found that aggregating
several outputs of the single best model beat mixing different models by 6.6% on
the same benchmark, because mixing lowers the average quality of what is
aggregated. [Xu and others][147] found one agent holding a multi-turn
conversation matched same-model multi-agent workflows across seven benchmarks,
more cheaply because it reuses its cache. [Kim and others][148] ran 260
configurations and found the effect of adding agents ranged from +80.8% on tasks
that decompose to -70% on sequential planning, with gains fading once a single
agent was already good. [Lyu and others][7], on repository-building tasks, found
parallel subagents raised hidden-test pass rates by only 1 to 5 points at up to
3.8 times the cost, and that one sentence telling a single agent to check its
work recovered most of the gain. [Cemri and others][149] catalogued 14 ways
multi-agent systems fail, from a set of over 1,600 traces, and grouped them
under system design, misalignment between agents and missing verification:
failures of the arrangement, not of the models in it.

Practitioners split on this along the same line as the studies. [Anthropic's
account][150] of its research system reports a lead agent with subagents beating
a single agent on breadth-first research, and says plainly that multi-agent runs
use about 15 times the tokens of a chat and suit work that is valuable and
parallel. [Cognition's][151] reply, "Don't Build Multi-Agents", argues that
parallel agents make conflicting decisions because they do not share context,
and that a single thread is more reliable for coding. [Anthropic's earlier
essay][152] advises the simplest arrangement that works. These agree once the
task is named: split work that is wide and independent; keep work that is one
chain in one context.

Strength: replicated across independent groups that a second agent of the same
model rarely beats one agent on dependent work. What it means for the trial:
nothing in this literature supports adding models to the main line of a coding
session. It supports small, bounded hand-offs with a short context of their own.

### A Writer or Editor Apart From the Worker

I found no study of using a different model to write to the person than the one
that did the work. The nearest evidence is in Part 2: outside feedback makes
revision work, and a reader without the session catches what the writer cannot
see. The trial's own numbers are the case for it (the model that holds the most
is the one followed least). The caching economics below decide its form: the
editor must work from the draft, not the session.

### Reviewers From Another Maker

The case for a reviewer from another maker rests on Part 1's findings read the
other way round. A judge favours its own maker's output even on objective checks
([Pombal and others][20]) and favours models whose errors resemble its own
([Goel and others][19]). Errors are shared within a maker more than across
makers, though [Kim and others][25] found the strongest models err alike even
across makers, so the gain from crossing makers is real but smaller at the
frontier than one would hope. I found no controlled study of cross-maker code
review that counts defects found; the searches returned nothing on point. The
measure to take is simple and the trial can take it: true defects found by
exactly one reviewer, by the reviewer's maker and the patch's maker, per dollar.

### What Switching Models Costs When Prompts Are Cached

This is arithmetic from the makers' price pages, and it governs every
arrangement above.

A cache is held per model and matches from the first byte of the request (tools,
then system prompt, then messages). On [Anthropic's prices][153], Fable 5.2
reads cached input at $0.20 a million tokens against $8 uncached and $10 to
write a five-minute cache; Opus 5.5 reads at $0.20 against $4 and $5. On
[OpenAI's][154], Astra reads at $0.40 against $8. So an ordinary turn in a long
session costs a fortieth (Fable), a twentieth (Opus or Astra) of what the same
context costs uncached.

The first turn on a different model finds no cache and pays for the whole
history at the write price. For a 200,000-token session that is about $2.00 on
Fable 5.2 or $1.00 on Opus 5.5, against $0.04 for a cached turn. One switch
therefore costs as much input as 25 cached turns on Opus or 50 on Fable, and
switching back after the first model's cache has lapsed costs it again.
Anthropic's own measurements show the same mechanism at smaller scale: at about
100,000 tokens, an edit to the system prompt cost up to $1.26 on the next
request, against $0.026 when the same instruction was sent as a message; and a
change made mid-session cost $0.95 a session against $0.75 when made on the
first request after compaction ([cost page][6], [caching page][155]).

The model's private reasoning does not cross either. [OpenAI][156] removes
reasoning items when the model family changes or the model is downgraded;
[Google][113] drops the earlier model's thought signatures on a hand-off; on
Fable 5.2 a changed prefix fails a prefix check. [OpenAI's guidance][157] is to
keep the prefix unchanged, and lists the verbosity and reasoning settings among
the things that change it.

Independent work agrees on the size of what is at stake. [Lumer and others][158]
measured caching across the three makers on over 500 agent sessions and found it
cut cost by 41 to 80%. [Zhang and others][159] studied 120 caching-related fixes
in ten open-source agent systems and found most caching mistakes fail silently:
nothing breaks, the bill just rises.

Three rules follow. First, a second model never joins the session; it gets a
short context of its own (the draft, the plan, the diff), which costs cents.
Second, anything that must change about a session (model, system prompt, effort,
verbosity) changes at compaction, when the cache is rewritten anyway. Third, a
harness that mixes models should record cache-read and cache-write tokens per
turn, since a broken cache is invisible otherwise.

### Where This Leaves the Trial

One model does the session. Other models are brought in at the edges, each with
a small context of its own: an editor for the reply to the person, a cold reader as a
gate, reviewers of another maker on the diff, a cheaper model for compaction. A
planner and executor split is worth one test, against the planner alone at lower
effort. An advisor is not expected to pay. Every one of these is a prediction
from general evidence and the trial's own numbers; the candidates section turns
each into something that can be run.

## For the Evaluation Tool: Methods and Defaults

This section is written for whoever builds the trial's evaluation tool. Each
method says what to do, the mistake it prevents, where it comes from and the
default I would ship. The evidence behind each is in Part 1. The defaults are my
choices where the literature leaves room; each is a number that can be changed,
and the tool should record which were used in every run.

**The unit.** Model a run as items by arms by judges by orders by readings, and
treat the item (one task or one session) as the unit of analysis. Forty-eight
readings of six sessions are six data points. This prevents intervals that are
several times too narrow. Source: [Miller][5] on clustered errors and paired
differences; [Card and others][63] on underpowered comparisons.

1. **Two views, never mixed.** A judge of prose gets only what the reader gets:
   the person's line and the reply. Evidence, the request's standard and the
   arms' identities stay out. A separate auditor pass, holding the evidence,
   checks whether the reply is true. This prevents rewarding density that only a
   holder of the evidence can decode, which is the reversal the trial itself
   found. Default: two named views, each with its own score, never summed.

2. **No judge on its own maker, and no author labels.** Prevents own-maker
   preference. Sources: [Panickssery and others][16]; [Li and others][18] (it
   extends to related models); [Pombal and others][20] (it persists on objective
   checks; panels reduce it and do not remove it); [Chae and others][21] (a bare
   label moves scores). Caveat: [Roytburg and others][22] found about half of
   earlier measured cases survive a quality control, so measure it. Default:
   judges come from makers with no arm in the comparison; where that cannot be
   done, drop each judge's votes on pairs holding its own maker's arm. Always
   print own-maker lift: how often a judge puts its maker's arm first, less how
   often the other judges put that arm first.

3. **Both orders, same judge, with Equal allowed.** Prevents position bias.
   Sources: [Wang and others][12]; [Zheng and others][8]; [Shi and others][13]
   (bias grows as the gap shrinks); [Zarei and others][14] (an Equal option with
   a reflect step cuts order-driven disagreement 44 to 65%); [Yuan and
   others][15] (for four or more, use a Williams square). Default: every pair is
   read A then B and B then A by the same judge; a verdict that flips with order
   counts as a tie; rankings of four or more use Williams-square orders; print
   each judge's first-slot rate and flip rate, and flag a judge over 60%
   first-slot or over 25% flips.

4. **Pairs to rank, yes or no checks to explain, marks last.** Prevents false
   precision from marks out of ten and false winners from forced pairs. Sources:
   [Liusie and others][29] and [Liu and others][30] (pairs track people better);
   [Stureborg and others][31] and [Kim and others][32] (marks are skewed,
   anchored and move with the scale); [Yagubyan and others][34] (pairs invent
   winners where marks differ by 0.2 to 0.4 of ten); [Tripathi and others][35]
   (pairs flip 35% under a planted distraction, marks 9%). Default: the headline
   is pairwise with a tie allowed; the diagnosis is a short list of observable
   yes or no checks written from the person's own remarks; a holistic mark is a
   secondary only, on 1 to 5 with each point described, shown as a distribution.
   Never report a difference in mean marks under half a point.

5. **Length and layout as covariates.** Prevents the longer or more formatted
   reply winning for that alone. Sources: [Dubois and others][27]
   (length-controlled win rate); [Saito and others][26]; [Zarei and others][14]
   (longer wins 74% of decided pairs, 57% at fixed length). Disagreement:
   [Norman and others][2] found almost none on one rubric. Default: store each
   reply's word count and the share of its lines that are list items or
   headings; print how often the longer reply won; fit the ranking with a log
   length-ratio term and show raw and adjusted results side by side.

6. **A panel of three makers, every judge on every cell.** Prevents one judge's
   taste being read as quality. Sources: [Verga and others][45]; [Zhu and
   others][46] (judge offsets do not average out over items; varying the judge
   cancels them). Limits: [Mukherjee and others][1] (a panel converges on what
   judges share, so agreement is reliability, not validity); [Kim and
   others][25] (frontier models err alike across makers). Default: three judges
   from three makers; results shown per judge and pooled; flag any result where
   judges of different makers disagree on direction. A split is reported, not
   hidden; [Sasahara and others][47] show splits are expected even from good
   panels.

7. **Readings per cell.** A cell is one item and one pair of arms. Default: six
   readings (three judges, two orders). If all six agree, stop. If they split 4
   to 2 or closer, read again to twelve and report the cell as close whatever
   the majority. Source: [Yagubyan and others][34] (11 readings recover the
   50-reading verdict 95% of the time; 15 on noisy items). Where affordable,
   also generate each reply twice per arm: [Miller][5] and [Song and others][49]
   show run-to-run spread is often as large as the gap between models. With one
   generation per arm, say so on the result.

8. **Intervals.** For a share over items, the [Wilson][61] score interval, never
   the textbook plus-or-minus at small counts ([Brown and others][62]). For A
   against B: per item, the share of readings for A; bootstrap over items
   (10,000 resamples, percentile interval, [Efron and Tibshirani][160]); and the
   exact sign test on items won and lost. For ranking several arms:
   [Bradley-Terry][56] with ties ([Davidson][57]), fitted by maximum likelihood
   with half a win and half a loss added per pair so that an unbeaten arm has a
   finite strength, intervals by bootstrap over items as Chatbot Arena does
   ([Chiang and others][58]). Report "A beats B in p% of readings, interval lo
   to hi, over n items" and "A ranks first in q% of resamples". Do not report
   rating points and do not use online Elo ([Boubdir and others][59]). Report
   the head-to-head between two arms of the same maker from its own readings,
   since the model's assumption fails for near-copies ([Bakshi and others][60]).
   Print the plain count beside every interval.

9. **the person as the calibrator.** Prevents a consistent panel that is consistently
   not him. Sources: [Shankar and others][44]; [Angelopoulos and others][3] and
   [Boyeau and others][4] (few human labels and many model labels give an
   unbiased estimate with a valid interval); [Lee and others][81] (correct a
   judge's rate by its measured error and carry both uncertainties); [Dorner and
   others][83] (expect at most a halving of human labels at the frontier);
   [Fiedler and others][84] (calibrate per pair of arms, or the sign can
   reverse). Default: each round, draw about 24 blind pairs for him, half at
   random over all cells and half from cells where the panel split, storing each
   pair's draw probability. Print each judge's agreement with him as a count, a
   Wilson interval and a chance-corrected figure. Of 24, a judge needs 17
   agreements before its interval clears a coin flip; down-weight or drop a
   judge below that. Report the headline as the panel's estimate corrected by
   the difference seen on his random pairs. Choices of his used as examples in a
   judge's prompt are never among those the judge is tested on.

10. **Agreement statistics.** Print raw agreement and a chance-corrected figure
    together: [Cohen's][51] kappa for two named raters, [Scott's][52] pi when
    raters are interchangeable, [Krippendorff's][53] alpha for a panel or with
    missing readings. Prevents 80% agreement that is mostly base rate. Sources:
    [Thakur and others][10]; [Norman and others][2] (kappa sits 33 to 41 points
    under raw agreement). Labels, by Krippendorff's convention: under 0.67 do
    not rely on it, 0.67 to 0.80 tentative, above that good. Also print
    agreement on far-apart and close pairs separately ([Brocai and others][54]).

11. **What the reader can answer.** Beside preference, measure what a reader
    holding only the text can answer. Sources: [Eyal and others][68]; [Wang and
    others][69]; [Scialom and others][71]; [Deutsch and others][72]; [Fabbri and
    others][73] (the question-answering components decide the measure's
    quality). Default: questions and gold answers are written from the session
    by a model that sees no reply, keyed to what the person needs (where the
    whole stands, what needs him, what happens next, what changed); a reader
    model holding only the reply answers; a grader of a third maker marks each
    right, wrong or not answerable. Report all three, plus right answers per
    hundred words, plus the same from the first hundred words alone. Preference
    and answerability are two axes and are never folded into one number.

12. **When to say thin.** Print THIN on any headline where one of these holds:
    fewer than 12 items; the interval crosses 50%; judges of different makers
    disagree on direction; the cell's repeat rate is under 80%; one generation
    per arm; no human labels yet. For scale, by exact sign test: with 6 items
    only 6 of 6 excludes a coin flip; with 12, 10 are needed; a true 75 to 25
    preference needs about 30 items to be found four times in five, 65 to 35
    about 90, 60 to 40 about 200.

13. **Code is judged against the merge, not the tests.** Passing hidden tests is
    a floor. Sources: [METR][92] (about half of test-passing changes would not
    be merged); [Mittal and others][91] (the best model judges of code fall 12
    to 23% short of human annotators). Default: each patch is read blind against
    the change that was actually merged, by readers of other makers, on named
    checks (does it follow the repository's conventions, is it the smallest
    change that does the job, would a maintainer ask for changes); the person's own
    merge-or-not on a sample calibrates the readers as in method 9.

14. **The record.** Fix the question, the primary measure, the arms, the number
    of tries and the stopping rule before any judging, and store them with the
    run ([Simmons and others][67]). Keep every prompt and raw verdict, cache
    every call by content hash, and make a rerun free. Record the judge's exact
    model version and the prompt's hash, since rewording a judge prompt changes
    the majority in a quarter of cases ([Yagubyan and others][34]).

**Worth copying.** [Inspect][93]: scorers apart from solvers, epochs with named
reducers, standard errors by default, every sample logged. [promptfoo][94]: a
declared matrix of prompts by models by checks, with caching. Chatbot Arena:
Bradley-Terry with bootstrap intervals and style covariates. AlpacaEval 2: the
length-controlled win rate. MT-Bench: both orders, a flip is a tie.

**To avoid.** Inspect's default of grading with the model under test. One
grader, one reading, no order swap, which is the default in promptfoo's
`llm-rubric` and `select-best`, [DeepEval][96] and [Ragas][97]. Randomizing
order in place of showing both ([LangSmith][98]). Unanchored marks out of ten.
Online Elo. Choosing the measure after seeing the results.

## Candidates to Test

These are the steering methods and two-model arrangements I would test, each
exact enough to run today: the text or setting, who sees what, what it costs,
and what the evidence predicts. The makers' texts are copied word for word from
their guides as read on 16 December 2026. Every arm is judged as the trial
already judges: readers of other makers, holding the reply and the person's line only,
both orders, plus the answer count. The baseline, S0, is today's prompt with no
writing text.

Each prediction is a guess from the evidence in Parts 2 and 3 and the trial's
own numbers. A prediction that fails is as useful as one that holds.

### Steering: One Change Each, Against the Baseline

**S1. The maker's own text**, appended to the system prompt of that maker's
model.

S1-F, for Fable 5.2 and also Opus 5.5, is [Anthropic's text][102] whole:

```text
# Communicating clearly
Write for an intelligent but low-context reader. The person reading has not seen your tool calls, your reasoning or the files you opened, and may be switching in from other work. Messages should generally be self-contained: the reader should understand what you mean without having to dig for other context. Put the key points in the first few sentences. Practice progressive disclosure in your sentence order, and do not use undefined references and ideas in line 1 that won't make sense until the reader reaches line 12.

Use plain words, and write in clear, understandable full sentences. Do not use a term or abbreviation that you made up during the work. Say what the thing is in a way any reader would understand. Write mostly in the style of ASD-STE100 Simplified Technical English: short sentences, one idea per sentence, active voice, and consistently using the same word for the same thing. Use a paragraph of flowing prose where ideas connect, and keep bullets for lists of separate items. Leave out unnecessary details unless the reader asks and practice concision, but do ensure that your messages have the key context. Aim to make your user-facing text as human-readable and clear as possible.
```

Prediction: fewer lost-thread readings for Fable, at some cost in density. The
risk for the person's taste is that "short sentences, one idea per sentence" trades
density for choppiness, so also run S1-F2, the same text with the sentence
naming ASD-STE100 removed.

S1-A, for Astra, is OpenAI's three texts whole, the first from the [GPT-6
guide][107] and the second and third from the [6.2 guide][108]:

```text
Default to using clear, concise paragraphs, each developing one main idea. Use lists only when the information is genuinely parallel, sequential, or easier to compare, and avoid nested lists unless the hierarchy cannot be expressed clearly in prose. Use plain, simple language: familiar words, concrete examples, and precise verbs. Prefer active voice and direct statements.

Make sure to state the main point clearly and early, then develop it with the explanation and detail the reader needs. Let each sentence build on what came before. Develop the points that matter and provide enough support to be useful.
```

```text
Treat your final answer as the user's first look at your work, and not as a continuation of intermediate commentary. The final answer must always be fully self-contained: users should never need to read earlier commentary updates for context, since they are collapsed when the final answer is shown to the user.

Write the final answer and all other human-facing material anew for the intended reader. Do not copy or closely paraphrase your reasoning or adopt its writing style. Do not carry over working shorthand, jargon, or abbreviations from your reasoning, tool calls, or instructions to subagents and automations.
```

```text
Write using terminology the user and sources use. Keep technical details and use domain-specific language when they make the explanation more precise. Use the active voice and keep closely related details together. Cover the key points up front, and avoid references that the reader can only make sense of later in the response. Give the user enough context to follow your reasoning.
```

Prediction: the third text raises Astra's answer count (now 37%), since it asks
for the technical detail Astra leaves out; the first two do little, since Astra
is already the easiest to read.

S1-N: Google publishes no such text for Neon. Give Neon S2.

**S2. A described reader and nothing else**, for all four models:

```text
The person you are writing to reads what you write once, in the middle of other work, often tired. He knows his products and his field better than you do. He does not have this session in his head: not what you did, in what order, what you named things, or what you concluded an hour ago. Write the reply he would want to receive: start from where he is and what he asked, say what each thing means for him, and let the sentences carry him from one point to the next.
```

Evidence: both makers' texts are built on a described low-context reader; labels
alone do not work ([Rooein and others][119]), which is why this describes his
situation and not a level. Cost: about 90 cached tokens. Prediction: replies
become more self-contained on all four; little effect on Fable's lists.

**S3b. the person's standard as prose with reasons.** The standard as rules has been
run (Astra 7.8, Opus 7.3, Fable 5.0, Neon 5.2). S3b is the same standard
rewritten as paragraphs, each rule turned into what to do and why, with every
hard limit (word counts, "never", "always") removed. Evidence: Anthropic's notes
that Fable makes hard limits into choppy prose and reads "never" as absolute.
Prediction: Fable recovers to at least its mark without the standard; Opus keeps
its gain.

**S4. Examples of good replies.** Three replies the person has picked blind as good,
on unlike subjects and of unlike length, each inside `<example>` tags within
`<examples>`, under this line:

```text
These are replies this reader found easy to follow. Take from them the register, the order of thought and how much is said; their subjects and layouts are not templates.
```

Evidence: Anthropic and Google both name examples the most reliable lever for
tone and length; no independent study. Cost: 600 to 1,500 cached tokens. Risk:
the model copies the examples' shape, so compare each reply's layout with the
examples'. Prediction: the largest single effect on flow and tone for Fable and
Neon; little for Astra.

**S5. The prompt written as it wants to be answered.** Rewrite only the part of
the system prompt about speaking to the person, from numbered rules into plain
paragraphs with no markdown, same content. Evidence: Anthropic's note that the
prompt's style leaks into the output. Prediction: fewer list lines from Fable,
now nine in ten.

**S6. Reread before sending, same model, same session.** After the draft, one
appended turn:

```text
Before this reaches him, read your draft as he will: he has seen none of your work and reads it once. Find each place where he would have to stop and work out what you mean, a name he has not been given, or a point that depends on something said later. Then write the reply again, whole, with those places mended. Send only the new reply.
```

Evidence: self-revision improves fluency and understandability ([Madaan and
others][124]; [Xu and others][125]) and does not fix substance. Cost: one more
reply's output and 10 to 40 seconds; no cache break, since it is appended.
Prediction: a modest gain, smaller than S7 or A1, because the writer still holds
the context that makes its shorthand clear to it.

**S7. Cold rewrite, same model, fresh context.** A new call with no session,
holding only the person's line, the draft and the S2 text:

```text
Rewrite this reply so that this reader follows it at one reading. Keep every fact, figure and name of a real thing. Add nothing that is not in the draft. Where you cannot tell what the draft means, do not guess: write [unclear: what you could not tell].
```

Any `[unclear]` goes back to the session once to be answered, and the rewrite is
then finished. Evidence: the trial's own finding that a judge must meet the text
as the reader does, applied to writing; outside feedback is what makes revision
work ([Kamoi and others][127]). Cost: a few thousand tokens. Prediction: removes
most lost-thread failures; the count of `[unclear]` marks is a free measure of
how allusive each model's drafts are.

### Parameters

- **P1.** Astra with `text: {"verbosity": "low"}` against `"medium"` (the
  default) and `"high"`, set at session start because it changes the cached
  prefix. Prediction: `low` cuts the 4,200-word explanations and lowers the
  answer count further; `high` is the arm that could raise 37%.
- **P2.** Fable at `medium` against `high` on the status reply alone, to confirm
  what Anthropic says, that effort does not move the prose. If it holds,
  `medium` is cheaper wherever the coding evals allow.
- **P3.** Astra at `reasoning.effort` `low`, `medium` and `high` on the status
  reply. OpenAI makes no claim about prose; unknown and cheap to learn.
- **P4.** Neon has no writing control; nothing to test beyond S2 and S4.

### Two-Model Arrangements

**A1. The worker drafts, another model speaks, from the draft only.** Fable does
the session and writes its reply as now. The harness sends Opus 5.5 a fresh call
holding the person's line, Fable's draft, the S2 text and the S7 instruction. Opus
never sees the session. A1-A is the same with Astra as editor. Prediction, from
the trial's numbers: Fable's drafts hold the most (70% answerable) and lose
readers in 42 of 48; an editor told to keep every fact cannot be thinner than
the draft, so the result should hold what Fable holds and read as Opus or Astra
reads. What must be checked: the answer count after editing is not below the
draft's, and no sentence in the edit lacks support in the draft. Cost at list
price: about 5,000 tokens in and 1,500 out, near $0.05 a message on Opus 5.5,
and 10 to 20 seconds.

**A2. The other model writes from the whole session.** This is the costly
control for A1, and the trial has run it (the six-session test). In production
its cost is the whole session read uncached on the second model: about $1.00 on
Opus 5.5 for a 200,000-token session, against $0.04 for a cached turn. Use it as
the yardstick: if A1 matches A2, the editor does not need the session.

**A3. A cold reader as a gate, not a writer.** Before a reply reaches the person, a
small model of another maker, holding only his line and the reply, must answer
four questions:

```text
What is the state of the whole effort? What, if anything, does he have to do or decide? What happens next without him? What changed since he last looked?
```

If it cannot answer one, or its answer differs from the session's own one-line
answer to the same question, the writer is told which and revises once.
Evidence: question-answer measures of summaries ([Wang and others][69]; [Scialom
and others][71]) used as a loop. Cost: cents. Prediction: catches missing
content, which is Astra's failure, more than hard prose, which is Fable's; pair
it with S7 or A1.

**A4. Fable plans, Astra builds.** Fable at `high` writes the plan, which must
name the repository's standard in words (the trial found Astra's patch weakest
unless the request names it). Astra gets the plan and the repository, not the
planning session. Evidence for: [Aider's][140] architect and editor result;
[Jiang and others][141]; the Fable guide's note on early testers. Evidence
against: Anthropic's "tune one model before you add a second", and its finding
that a single model at lower effort beat delegation on dependent work.
Prediction: Astra's patch, read blind against the merge, rises to near Fable's
where the plan names the standard, at Astra's speed. The fair rival is Fable
alone at `medium`, and A4 must beat it on cost for the same reading.

**A5. Advisor.** Opus 5.5 works and consults Fable through Anthropic's advisor
tool. Anthropic's own measurement: +1.7 points, at the edge of noise, for 2.1
times the cost. Prediction: not worth it. It is listed so that nobody proposes
it untested; run it only if it is nearly free to run.

**A6. Reviewers of another maker.** For each change, the review holds one
reviewer from each maker, and no reviewer is the only one on a patch from its
own maker. Evidence: [Pombal and others][20]; [Goel and others][19]; the caution
from [Kim and others][25] that frontier models err alike across makers. Measure:
true defects found by exactly one reviewer, per dollar, by maker of reviewer and
maker of patch. Prediction: other-maker reviewers find some defects the author's
maker passes; whether that earns a seat is what the count will say.

**A7. Compaction by a cheaper model.** Compaction by Opus 5.5 or Haiku 5.5 in
place of the session's model, judged by the answer count: questions are written
from the full session and answered by a model holding only the summary; and by
whether the session carries on without re-reading files. Compaction is also the
cheapest moment to change anything about a session, since the cache is rewritten
there anyway. Prediction: no loss on the answer count with Opus 5.5; a
measurable loss with Haiku 5.5.

**A8. Escalate on failure.** Run the task on Opus 5.5 at `low` or `medium`; only
where the tests fail, run it again at `high`, or on Fable. Evidence: Anthropic
measured about 97% solved for $0.17 a task this way against 95.3% for $0.29 with
everything at `high`. Prediction: the cheapest way to reach the trial's ceiling
on hidden tests; it does nothing for the reading against the merge, which is
where the models actually differ.

### The Order I Would Run Them In

S3b and S2 first, since they cost nothing and the trial already has their
baseline. Then S7 and A1 together, since they test the idea the trial's own data
points to most strongly. Then S4, which needs the person's chosen examples. Then P1.
A4 and A6 need more items than the others to show anything and should wait for
at least twelve tasks.

## Where Sources Disagree

Six disagreements matter to the trial. For each, this says who disagrees, about
what, and which side I trust.

**Is own-maker preference large or small?** [Panickssery and others][16],
[Pombal and others][20] and several more find it clearly; [Roytburg and
others][22] find only about half of earlier cases survive when the judged text's
real quality is controlled for, and [Guey and others][128] find none in one
revision setting. I trust both: the effect exists, and its size is unknown in
any setting until measured there. The trial's own count (a Fable judge choosing
Fable 19 times in 19) is far beyond what the sceptical papers would allow as a
quality effect, since the other makers' judges disagreed. Keep the rule and
print the number.

**Are pairs better than marks?** [Liusie and others][29] and [Liu and
others][30] say pairs track people better; [Tripathi and others][35] and
[Yagubyan and others][34] show pairs flip more under distraction and invent
winners from ties. These are not truly opposed. Pairs are more sensitive to
every difference, relevant or not. I trust the design that uses both findings:
pairs with a tie allowed, both orders, repeated, with checks to explain and
marks kept as a secondary.

**Does length bias exist in current judges?** [Dubois and others][27], [Saito
and others][26] and [Zarei and others][14] measure it; [Norman and others][2]
find almost none across 21 current judges. The difference is the rubric: asked
which is better, judges lean long; asked whether a named criterion is met, much
less. I trust neither as a constant and would measure it per run.

**Do panels of judges fix judge bias?** [Verga and others][45] and [Zhu and
others][46] say a varied panel beats a single judge; [Mukherjee and others][1]
and [Kim and others][25] say panels converge on what the judges share. Both
hold: a panel removes each judge's private offset and cannot remove a shared
one. Only human labels reach the shared one.

**Does a model judge agree with people as well as people do?** [Zheng and
others][8] found GPT-4 agreed with experts more than experts agreed with each
other; [He and others][11], [Thakur and others][10] and [Bavaresco and
others][9] find judges fall short once the comparison is matched, corrected for
chance, or moved to another task. I trust the later, larger studies: agreement
is task-specific and must be measured on the task in hand, which for this trial
means against the person.

**Do several models beat one?** [Wang and others][145], [Du and others][143] and
[Jiang and others][141] report gains from mixing; [Li and others][146], [Xu and
others][147], [Lyu and others][7] and [Anthropic's cost study][6] find one good
model, well used, usually matches or beats the mix. I trust the second group for
coding sessions, because they compare against a tuned single-model baseline at
equal cost, which the first group mostly do not. The exception both sides allow
is a short contribution from a strong model to long work by a cheaper one.

## Verdict

**On evaluation.** The trial's method is sound in kind and thin in quantity. Its
rules match the literature. Its weak points are three, in order of importance.
First, nothing yet ties the model readers to the person: about 24 blind pairs from him
each round, drawn half at random, turn the panel's reading from a consistent one
into a calibrated one. Second, six sessions can establish only a near-unanimous
preference; twelve items is the least that supports a headline, and thirty the
least that can find a three-to-one preference reliably. Third, one generation
per arm cannot tell a model's habit from a draw; two per arm would. The marks
out of ten should be retired as a headline in favour of pairs with ties, the
answer count and the named checks.

**On steering writing.** The makers' guidance and the trial's results agree
closely enough to act on. Hard rules hurt Fable; examples and a described reader
are the levers the makers trust; Astra's thinness and length are its documented
defaults, with a parameter and texts aimed at them; Neon has only the prompt.
The published research does not test these levers well on current models, so the
trial should, in this order: the standard rewritten as prose, a described
reader, a cold rewrite, then examples. The cold rewrite is the one I expect most
from, because it applies to writing the same discovery the trial made about
judging: a text has to be met by someone who does not hold the work.

**On mixing models.** One model should carry the session. Caching makes a
mid-session change of model cost as much as 25 to 50 ordinary turns, and the
measured gains from advisors and orchestrators on dependent coding work are at
the edge of noise. Other models earn a place at the edges, each working from a
short text: an editor for the reply to the person, a cold reader as a gate, reviewers
from another maker on the diff, a cheaper model at compaction, and escalation to
more effort or a stronger model only on failure. Fable planning for Astra is
worth one honest test against Fable alone at lower effort.

**What would change these verdicts.** the person's blind choices disagreeing with the
panel on more than a third of random pairs would mean the model readers measure
something other than his preference, and the judging prompts would need
rebuilding from his remarks before any model comparison is read. A cold rewrite
that lowers the answer count would mean the editor is smoothing away content,
and the editor would need the evidence after all. And a planner and executor
split that beats the planner alone at equal cost on twelve or more tasks would
overturn the caution in Part 3 for this workload.

## Bibliography

Numbered in the order the sources first appear above.

1. Sourabrata Mukherjee and others (2026). "The Geometry of LLM-as-Judge: Why
   Inter-LLM Consensus Is Not Human Alignment". arXiv:2606.03043.
2. Justin D. Norman and others (2026). "Reliability without Validity: A
   Systematic, Large-Scale Evaluation of LLM-as-a-Judge Models Across Agreement,
   Consistency, and Bias". arXiv:2606.19544.
3. Anastasios N. Angelopoulos and others (2023). "Prediction-Powered Inference".
   arXiv:2301.09633.
4. Pierre Boyeau and others (2024). "AutoEval Done Right: Using Synthetic Data
   for Model Evaluation". arXiv:2403.07008.
5. Evan Miller (2024). "Adding Error Bars to Evals: A Statistical Approach to
   Language Model Evaluations". arXiv:2411.00640.
6. Anthropic (2026). "Optimizing for Cost and Intelligence". Claude platform
   documentation, read 16 December 2026.
7. Zhiheng Lyu and others (2026). "When Are Parallel Subagents Effective for
   Coding? An Empirical Study on Repository Construction". arXiv:2611.33893.
8. Lianmin Zheng and others (2023). "Judging LLM-as-a-Judge with MT-Bench and
   Chatbot Arena". arXiv:2306.05685.
9. Anna Bavaresco and others (2024). "LLMs instead of Human Judges? A Large
   Scale Empirical Study across 20 NLP Evaluation Tasks". arXiv:2406.18403.
10. Aman Singh Thakur and others (2024). "Judging the Judges: Evaluating
    Alignment and Vulnerabilities in LLMs-as-Judges". arXiv:2406.12624.
11. Junda He and others (2026). "When Agreement Hides Disagreement: Are We
    Evaluating LLM Judges Fairly?". arXiv:2611.40719.
12. Peiyi Wang and others (2023). "Large Language Models are not Fair
    Evaluators". arXiv:2305.17926.
13. Lin Shi and others (2024). "Judging the Judges: A Systematic Study of
    Position Bias in LLM-as-a-Judge". arXiv:2406.07791.
14. Alireza Zarei and others (2026). "Disentangling and Mitigating Biases in
    LLM-as-a-Judge Evaluation of Summaries". arXiv:2611.37292.
15. Weiye Yuan and Xue Yuan (2026). "Rotation Is Not Enough: Precedence Cycles
    and the Design of Order Averaging for LLM Readers and Judges".
    arXiv:2611.40896.
16. Arjun Panickssery and others (2024). "LLM Evaluators Recognize and Favor
    Their Own Generations". arXiv:2404.13076.
17. Koki Wataoka and others (2024). "Self-Preference Bias in LLM-as-a-Judge".
    arXiv:2410.21819.
18. Dawei Li and others (2025). "Preference Leakage: A Contamination Problem in
    LLM-as-a-judge". arXiv:2502.01534.
19. Shashwat Goel and others (2025). "Great Models Think Alike and this
    Undermines AI Oversight". arXiv:2502.04313.
20. José Pombal and others (2026). "Self-Preference Bias in Rubric-Based
    Evaluation of Large Language Models". arXiv:2604.06996.
21. Songeun Chae and others (2026). "Self- and Other-Labels Induce Bidirectional
    Bias in LLM Judges". arXiv:2608.18091.
22. Dani Roytburg and others (2026). "Are LLM Evaluators Really Narcissists?
    Sanity Checking Self-Preference Evaluations". arXiv:2601.22548.
23. Zhi-Yuan Chen and others (2025). "Beyond the Surface: Measuring
    Self-Preference in LLM Judgments". arXiv:2506.02592.
24. Taslim Mahbub and Shi Feng (2025). "Mitigating Self-Preference by Authorship
    Obfuscation". arXiv:2512.05379.
25. Elliot Kim and others (2025). "Correlated Errors in Large Language Models".
    arXiv:2506.07962.
26. Keita Saito and others (2023). "Verbosity Bias in Preference Labeling by
    Large Language Models". arXiv:2310.10076.
27. Yann Dubois and others (2024). "Length-Controlled AlpacaEval: A Simple Way
    to Debias Automatic Evaluators". arXiv:2404.04475.
28. Zhengyu Hu and others (2024). "Explaining Length Bias in LLM-Based
    Preference Evaluations". arXiv:2407.01085.
29. Adian Liusie and others (2023). "LLM Comparative Assessment: Zero-shot NLG
    Evaluation through Pairwise Comparisons using Large Language Models".
    arXiv:2307.07889.
30. Yinhong Liu and others (2024). "Aligning with Human Judgement: The Role of
    Pairwise Preference in Large Language Model Evaluators". arXiv:2403.16950.
31. Rickard Stureborg and others (2024). "Large Language Models are Inconsistent
    and Biased Evaluators". arXiv:2405.01724.
32. Doyun Kim and others (2026). "Same Judgement, Different Scores: Numerical
    Scoring Topology in LLM-as-a-Judge Evaluation". arXiv:2611.26077.
33. Qingquan Li and others (2025). "Evaluating Scoring Bias in LLM-as-a-Judge".
    arXiv:2506.22316.
34. Abel Yagubyan (2026). "The Coin Flip Judge? Reliability and Bias in
    LLM-as-a-Judge Evaluation". arXiv:2606.13685.
35. Tuhina Tripathi and others (2025). "Pairwise or Pointwise? Evaluating
    Feedback Protocols for Bias in LLM-Based Evaluation". arXiv:2504.14716.
36. Yang Liu and others (2023). "G-Eval: NLG Evaluation using GPT-4 with Better
    Human Alignment". arXiv:2303.16634.
37. Cheng-Han Chiang and Hung-yi Lee (2023). "A Closer Look into Automatic
    Evaluation Using Large Language Models". arXiv:2310.05657.
38. Helia Hashemi and others (2024). "LLM-Rubric: A Multidimensional, Calibrated
    Approach to Automated Evaluation of Natural Language Texts".
    arXiv:2501.00274.
39. Tianjun Pan and others (2026). "RubricEval: A Rubric-Level Meta-Evaluation
    Benchmark for LLM Judges in Instruction Following". arXiv:2603.25133.
40. Anshul Bagaria and others (2026). "Judging LLM-as-a-Judge: Concerning Rubric
    Artifacts in LLM-based Automated Text Generation Evaluation".
    arXiv:2609.02942.
41. Sangdo Han and Moonsoo Kim (2026). "Agreement Without Alignment: Label-Free
    Rubric Clarification Increases LLM-Judge Consensus but Not Agreement with
    Humans". arXiv:2610.13303.
42. Husain (2024). "Creating a LLM-as-a-Judge That Drives Business Results".
43. Yan (2024). "Evaluating the Effectiveness of LLM-Evaluators".
44. Shreya Shankar and others (2024). "Who Validates the Validators? Aligning
    LLM-Assisted Evaluation of LLM Outputs with Human Preferences".
    arXiv:2404.12272.
45. Pat Verga and others (2024). "Replacing Judges with Juries: Evaluating LLM
    Generations with a Panel of Diverse Models". arXiv:2404.18796.
46. Ziyi Zhu and others (2026). "CyclicJudge: Mitigating Judge Bias Efficiently
    in LLM-based Evaluation". arXiv:2603.01865.
47. Kazutoshi Sasahara and others (2026). "A latent dimension of Condorcet's
    jury theorem for multiple AI advisers". arXiv:2609.14438.
48. Kayla Schroeder and Zach Wood-Doughty (2024). "Can You Trust LLM Judgments?
    Reliability of LLM-as-a-Judge". arXiv:2412.12509.
49. Yifan Song and others (2024). "The Good, The Bad, and The Greedy: Evaluation
    of LLMs Should Not Ignore Non-Determinism". arXiv:2407.10457.
50. Lovish Madaan and others (2024). "Quantifying Variance in Evaluation
    Benchmarks". arXiv:2406.10229.
51. Cohen (1960). "A Coefficient of Agreement for Nominal Scales". Educational
    and Psychological Measurement 20.
52. Scott (1955). "Reliability of Content Analysis: The Case of Nominal Scale
    Coding". Public Opinion Quarterly 19.
53. Krippendorff (2004). "Reliability in Content Analysis: Some Common
    Misconceptions and Recommendations". Human Communication Research 30.
    Thresholds cited from memory.
54. Bruno Brocai and Maria Becker (2026). "Pair Difficulty Matters: Rethinking
    Pairwise LLM-as-a-Judge Evaluation and Consistency". arXiv:2609.37577.
55. Nitay Calderon and others (2025). "The Alternative Annotator Test for
    LLM-as-a-Judge: How to Statistically Justify Replacing Human Annotators with
    LLMs". arXiv:2501.10970.
56. Bradley and Terry (1952). "Rank Analysis of Incomplete Block Designs: I. The
    Method of Paired Comparisons". Biometrika 39.
57. Davidson (1970). "On Extending the Bradley-Terry Model to Accommodate Ties
    in Paired Comparison Experiments". Journal of the American Statistical
    Association 65.
58. Wei-Lin Chiang and others (2024). "Chatbot Arena: An Open Platform for
    Evaluating LLMs by Human Preference". arXiv:2403.04132.
59. Meriem Boubdir and others (2023). "Elo Uncovered: Robustness and Best
    Practices in Language Model Evaluation". arXiv:2311.17295.
60. Soovadeep Bakshi and others (2026). "Similar Models, Broken Odds: Where
    Luce's Axiom Fails in Chatbot Arena". arXiv:2610.19095.
61. Wilson (1927). "Probable Inference, the Law of Succession, and Statistical
    Inference". Journal of the American Statistical Association 22.
62. Brown, Cai and DasGupta (2001). "Interval Estimation for a Binomial
    Proportion". Statistical Science 16(2). Cited from memory.
63. Dallas Card and others (2020). "With Little Power Comes Great
    Responsibility". arXiv:2010.06595.
64. Thurstone (1927). "A Law of Comparative Judgment". Psychological Review 34.
65. Pollitt (2012). "The Method of Adaptive Comparative Judgement". Assessment
    in Education 19.
66. Verhavert, Bouwer, Donche and De Maeyer (2019). "A Meta-Analysis on the
    Reliability of Comparative Judgement". Assessment in Education 26. Figures
    cited from memory.
67. Simmons, Nelson and Simonsohn (2011). "False-Positive Psychology:
    Undisclosed Flexibility in Data Collection and Analysis Allows Presenting
    Anything as Significant". Psychological Science 22. Cited from memory.
68. Matan Eyal and others (2019). "Question Answering as an Automatic Evaluation
    Metric for News Article Summarization". arXiv:1906.00318.
69. Alex Wang and others (2020). "Asking and Answering Questions to Evaluate the
    Factual Consistency of Summaries". arXiv:2004.04228.
70. Esin Durmus and others (2020). "FEQA: A Question Answering Evaluation
    Framework for Faithfulness Assessment in Abstractive Summarization".
    arXiv:2005.03754.
71. Thomas Scialom and others (2021). "QuestEval: Summarization Asks for
    Fact-based Evaluation". arXiv:2103.12693.
72. Daniel Deutsch and others (2020). "Towards Question-Answering as an
    Automatic Metric for Evaluating the Content Quality of a Summary".
    arXiv:2010.00490.
73. Alexander R. Fabbri and others (2021). "QAFactEval: Improved QA-Based
    Factual Consistency Evaluation for Summarization". arXiv:2112.08542.
74. Shiyue Zhang and others (2024). "QAPyramid: Fine-grained Evaluation of
    Content Selection for Text Summarization". arXiv:2412.07096.
75. Nenkova, Passonneau and McKeown (2007). "The Pyramid Method: Incorporating
    Human Content Selection Variation in Summarization Evaluation". ACM
    Transactions on Speech and Language Processing 4.
76. Sweta Agrawal and Marine Carpuat (2023). "Do Text Simplification Systems
    Preserve Meaning? A Human Evaluation via Reading Comprehension".
    arXiv:2312.10126.
77. Kalpesh Krishna and others (2023). "LongEval: Guidelines for Human
    Evaluation of Faithfulness in Long-form Summarization". arXiv:2301.13298.
78. Brysbaert (2019). "How Many Words Do We Read per Minute? A Review and
    Meta-Analysis of Reading Rate". Journal of Memory and Language 109. Figure
    cited from memory.
79. Ivi Chatzi and others (2024). "Prediction-Powered Ranking of Large Language
    Models". arXiv:2402.17826.
80. Gabriel Sargent and others (2026). "Prediction-Powered LLM Ranking with
    Adaptively Collected Human Feedback". arXiv:2611.13186.
81. Chungpa Lee and others (2025). "How to Correctly Report LLM-as-a-Judge
    Evaluations". arXiv:2511.21140.
82. Max Rizzuto and others (2026). "From Judge Scores to Assurance Evidence:
    Correcting and Reporting LLM-as-a-Judge Metrics". arXiv:2612.25066.
83. Florian E. Dorner and others (2024). "Limits to scalable evaluation at the
    frontier: LLM as Judge won't beat twice the data". arXiv:2410.13341.
84. James Fiedler (2026). "Bias and Uncertainty in LLM-as-a-Judge Estimation".
    arXiv:2605.06939.
85. Minghe Shen and others (2026). "Robust LLM Evaluation with Boundedly Bad
    Judges: A Constrained Maximum Likelihood Approach". arXiv:2604.03257.
86. Kristina Gligorić and others (2024). "Can Unconfident LLM Annotations Be
    Used for Confident Conclusions?". arXiv:2408.15204.
87. Jaehun Jung and others (2024). "Trust or Escalate: LLM Judges with Provable
    Guarantees for Human Agreement". arXiv:2407.18370.
88. Yijiang River Dong and others (2024). "Can LLM be a Personalized Judge?".
    arXiv:2406.11657.
89. Michael J Ryan and others (2025). "SynthesizeMe! Inducing Persona-Guided
    Prompts for Personalized Reward Models in LLMs". arXiv:2506.05598.
90. Yuxuan Liu and others (2023). "Calibrating LLM-Based Evaluator".
    arXiv:2309.13308.
91. Aditya Mittal and others (2026). "Comparing Developer and LLM Biases in Code
    Evaluation". arXiv:2603.24586.
92. Whitfill, Wu, Becker and Rush (2026). "Many SWE-bench-Passing PRs Would Not
    Be Merged into Main". METR research note, 10 March 2026.
93. UK AI Security Institute (2026). "Inspect: Scorers" and "Tasks". Read 16
    December 2026.
94. promptfoo (2026). "Model-Graded Metrics", "LLM Rubric" and "Select Best".
    Read 16 December 2026.
95. OpenAI (2026). "Evals" and "Evaluation Best Practices". API documentation,
    read 16 December 2026.
96. Confident AI (2026). "DeepEval: LLM Evals". Read 16 December 2026.
97. Ragas (2026). "List of Available Metrics". Read 16 December 2026.
98. LangChain (2026). "Run Pairwise Evaluations". LangSmith documentation, read
    16 December 2026.
99. Shivalika Singh and others (2025). "The Leaderboard Illusion".
    arXiv:2504.20879.
100. Eve Fleisig and others (2026). "Leaderboard Hacking: Preference-Based Model
     Evaluations are Vulnerable to Manipulation". arXiv:2611.14769.
101. Stella Biderman and others (2024). "Lessons from the Trenches on
     Reproducible Evaluation of Language Models". arXiv:2405.14782.
102. Anthropic (2026). "Prompting Claude Fable 5.2". Claude platform
     documentation, read 16 December 2026.
103. Anthropic (2026). "Prompting Claude Opus 5.5". Claude platform
     documentation, read 16 December 2026.
104. Anthropic (2026). "Prompting Claude Opus 5". Claude platform documentation,
     read 16 December 2026.
105. Anthropic (2026). "Claude Prompting Best Practices". Claude platform
     documentation, read 16 December 2026.
106. Anthropic (2026). "Prompting Claude Fable 5.1". Claude platform
     documentation, read 16 December 2026.
107. OpenAI (2026). "Using GPT-6 Astra". API documentation, read 16 December
     2026.
108. OpenAI (2026). "Using GPT-6.2 Astra". API documentation, read 16 December
     2026.
109. OpenAI (2026). "Using GPT-6.3 Astra". API documentation, read 16 December
     2026.
110. OpenAI (2026). "Shaping Your Agent's Personality". OpenAI Cookbook, read 16
     December 2026.
111. OpenAI (2026). "Text Generation". API documentation, read 16 December 2026.
112. Google (2026). "Prompt Design Strategies". Gemini API documentation, read
     16 December 2026.
113. Google (2026). "Gemini 4 Neon". Gemini Enterprise Agent Platform
     documentation, read 16 December 2026.
114. Anthropic (2026). "Effort". Claude platform documentation, read 16 December
     2026.
115. E. M. Freeburg (2026). "The Last Fingerprint: How Markdown Training Shapes
     LLM Prose". arXiv:2603.27006.
116. Louis Castricato and others (2024). "Suppressing Pink Elephants with Direct
     Principle Feedback". arXiv:2402.07896.
117. Zhi Rui Tam and others (2024). "Let Me Speak Freely? A Study on the Impact
     of Format Restrictions on Performance of Large Language Models".
     arXiv:2408.02442.
118. Melanie Sclar and others (2023). "Quantifying Language Models' Sensitivity
     to Spurious Features in Prompt Design or: How I learned to start worrying
     about prompt formatting". arXiv:2310.11324.
119. Donya Rooein and others (2023). "Know Your Audience: Do LLMs Adapt to
     Different Age and Education Levels?". arXiv:2312.02065.
120. Joseph Marvin Imperial and Harish Tayyar Madabushi (2023). "Flesch or
     Fumble? Evaluating Readability Standard Alignment of Instruction-Tuned
     Language Models". arXiv:2309.05454.
121. Mingqian Zheng and others (2023). "When "A Helpful Assistant" Is Not Really
     Helpful: Personas in System Prompts Do Not Improve Performances of Large
     Language Models". arXiv:2311.10054.
122. Griffin Adams and others (2023). "From Sparse to Dense: GPT-4 Summarization
     with Chain of Density Prompting". arXiv:2309.04269.
123. Vadim Borisov and others (2026). "Do Chatbot LLMs Talk Too Much? The
     YapBench Benchmark". arXiv:2601.00624.
124. Aman Madaan and others (2023). "Self-Refine: Iterative Refinement with
     Self-Feedback". arXiv:2303.17651.
125. Wenda Xu and others (2024). "Pride and Prejudice: LLM Amplifies Self-Bias
     in Self-Refinement". arXiv:2402.11436.
126. Jie Huang and others (2023). "Large Language Models Cannot Self-Correct
     Reasoning Yet". arXiv:2310.01798.
127. Ryo Kamoi and others (2024). "When Can LLMs Actually Correct Their Own
     Mistakes? A Critical Survey of Self-Correction of LLMs". arXiv:2406.01297.
128. William Guey and Pierrick Bougault (2026). "Self-Preference Is Weak or
     Absent in Verifiable Instruction-Following Revision: A Four-Model Test
     Under Genuine Authorship". arXiv:2606.20093.
129. Lingjiao Chen and others (2023). "FrugalGPT: How to Use Large Language
     Models While Reducing Cost and Improving Performance". arXiv:2305.05176.
130. Isaac Ong and others (2024). "RouteLLM: Learning to Route LLMs with
     Preference Data". arXiv:2406.18665.
131. Dujian Ding and others (2024). "Hybrid LLM: Cost-Efficient and
     Quality-Aware Query Routing". arXiv:2404.14618.
132. Pranjal Aggarwal and others (2023). "AutoMix: Automatically Mixing Language
     Models". arXiv:2310.12963.
133. Qitian Jason Hu and others (2024). "RouterBench: A Benchmark for Multi-LLM
     Routing System". arXiv:2403.12031.
134. Jasper Dekoninck and others (2024). "A Unified Approach to Routing and
     Cascading for LLMs". arXiv:2410.10347.
135. Rafid Mahmood (2026). "Routing, Cascades, and User Choice for LLMs".
     arXiv:2602.09902.
136. Anthropic (2026). "Advisor Tool". Claude platform documentation, read 16
     December 2026.
137. Anthropic (2026). "Model Configuration". Claude Code documentation, read 16
     December 2026.
138. Anthropic (2026). "Advisor". Claude Code documentation, read 16 December
     2026.
139. OpenAI (2026). "Model Selection". API documentation, read 16 December 2026.
140. Gauthier (2024). "Separating Code Reasoning and Editing". Aider blog, 26
     September 2024.
141. Yinsicheng Jiang and others (2026). "Specialize Roles, Mix Deployments:
     Pushing the Cost-Accuracy Frontier of LLM Agent Teams". arXiv:2606.20629.
142. Ziming Dong and others (2026). "Pay for Hints, Not Answers: LLM Shepherding
     for Cost-Efficient Inference". arXiv:2601.22132.
143. Yilun Du and others (2023). "Improving Factuality and Reasoning in Language
     Models through Multiagent Debate". arXiv:2305.14325.
144. Andries Smit and others (2023). "Should we be going MAD? A Look at
     Multi-Agent Debate Strategies for LLMs". arXiv:2311.17371.
145. Junlin Wang and others (2024). "Mixture-of-Agents Enhances Large Language
     Model Capabilities". arXiv:2406.04692.
146. Wenzhe Li and others (2025). "Rethinking Mixture-of-Agents: Is Mixing
     Different Large Language Models Beneficial?". arXiv:2502.00674.
147. Jiawei Xu and others (2026). "Rethinking the Value of Multi-Agent Workflow:
     A Strong Single Agent Baseline". arXiv:2601.12307.
148. Yubin Kim and others (2025). "Towards a Science of Scaling Agent Systems".
     arXiv:2512.08296.
149. Mert Cemri and others (2025). "Why Do Multi-Agent LLM Systems Fail?".
     arXiv:2503.13657.
150. Anthropic (2025). "How We Built Our Multi-Agent Research System".
     Engineering blog.
151. Yan (2025). "Don't Build Multi-Agents". Cognition blog, June 2025.
152. Anthropic (2024). "Building Effective Agents". Engineering blog.
153. Anthropic (2026). "Pricing". Claude platform documentation, read 16
     December 2026.
154. OpenAI (2026). "Prompt Caching". API documentation, read 16 December 2026.
155. Anthropic (2026). "Prompt Caching". Claude platform documentation, read 16
     December 2026.
156. OpenAI (2026). "Reasoning Models". API documentation, read 16 December
     2026.
157. OpenAI (2026). "Keep the Prefix Unchanged". API documentation, read 16
     December 2026.
158. Elias Lumer and others (2026). "Don't Break the Cache: An Evaluation of
     Prompt Caching for Long-Horizon Agentic Tasks". arXiv:2601.06007.
159. Ying Zhang and others (2026). "Silent and Costly: Characterizing and
     Detecting Prompt-Caching Mis-Integration in LLM Agents". arXiv:2610.34817.
160. Efron and Tibshirani (1993). "An Introduction to the Bootstrap". Chapman
     and Hall.

[1]: https://arxiv.org/abs/2606.03043
[2]: https://arxiv.org/abs/2606.19544
[3]: https://arxiv.org/abs/2301.09633
[4]: https://arxiv.org/abs/2403.07008
[5]: https://arxiv.org/abs/2411.00640
[6]: https://platform.claude.com/docs/en/about-claude/models/optimizing-for-cost-and-intelligence
[7]: https://arxiv.org/abs/2611.33893
[8]: https://arxiv.org/abs/2306.05685
[9]: https://arxiv.org/abs/2406.18403
[10]: https://arxiv.org/abs/2406.12624
[11]: https://arxiv.org/abs/2611.40719
[12]: https://arxiv.org/abs/2305.17926
[13]: https://arxiv.org/abs/2406.07791
[14]: https://arxiv.org/abs/2611.37292
[15]: https://arxiv.org/abs/2611.40896
[16]: https://arxiv.org/abs/2404.13076
[17]: https://arxiv.org/abs/2410.21819
[18]: https://arxiv.org/abs/2502.01534
[19]: https://arxiv.org/abs/2502.04313
[20]: https://arxiv.org/abs/2604.06996
[21]: https://arxiv.org/abs/2608.18091
[22]: https://arxiv.org/abs/2601.22548
[23]: https://arxiv.org/abs/2506.02592
[24]: https://arxiv.org/abs/2512.05379
[25]: https://arxiv.org/abs/2506.07962
[26]: https://arxiv.org/abs/2310.10076
[27]: https://arxiv.org/abs/2404.04475
[28]: https://arxiv.org/abs/2407.01085
[29]: https://arxiv.org/abs/2307.07889
[30]: https://arxiv.org/abs/2403.16950
[31]: https://arxiv.org/abs/2405.01724
[32]: https://arxiv.org/abs/2611.26077
[33]: https://arxiv.org/abs/2506.22316
[34]: https://arxiv.org/abs/2606.13685
[35]: https://arxiv.org/abs/2504.14716
[36]: https://arxiv.org/abs/2303.16634
[37]: https://arxiv.org/abs/2310.05657
[38]: https://arxiv.org/abs/2501.00274
[39]: https://arxiv.org/abs/2603.25133
[40]: https://arxiv.org/abs/2609.02942
[41]: https://arxiv.org/abs/2610.13303
[42]: https://hamel.dev/blog/posts/llm-judge/
[43]: https://eugeneyan.com/writing/llm-evaluators/
[44]: https://arxiv.org/abs/2404.12272
[45]: https://arxiv.org/abs/2404.18796
[46]: https://arxiv.org/abs/2603.01865
[47]: https://arxiv.org/abs/2609.14438
[48]: https://arxiv.org/abs/2412.12509
[49]: https://arxiv.org/abs/2407.10457
[50]: https://arxiv.org/abs/2406.10229
[51]: https://doi.org/10.1177/001316446002000104
[52]: https://doi.org/10.1086/266577
[53]: https://doi.org/10.1093/hcr/30.3.411
[54]: https://arxiv.org/abs/2609.37577
[55]: https://arxiv.org/abs/2501.10970
[56]: https://doi.org/10.1093/biomet/39.3-4.324
[57]: https://doi.org/10.1080/01621459.1970.10481082
[58]: https://arxiv.org/abs/2403.04132
[59]: https://arxiv.org/abs/2311.17295
[60]: https://arxiv.org/abs/2610.19095
[61]: https://doi.org/10.1080/01621459.1927.10502953
[62]: https://doi.org/10.1214/ss/1009213286
[63]: https://arxiv.org/abs/2010.06595
[64]: https://doi.org/10.1037/h0070288
[65]: https://doi.org/10.1080/0969594X.2012.665354
[66]: https://doi.org/10.1080/0969594X.2019.1602027
[67]: https://doi.org/10.1177/0956797611417632
[68]: https://arxiv.org/abs/1906.00318
[69]: https://arxiv.org/abs/2004.04228
[70]: https://arxiv.org/abs/2005.03754
[71]: https://arxiv.org/abs/2103.12693
[72]: https://arxiv.org/abs/2010.00490
[73]: https://arxiv.org/abs/2112.08542
[74]: https://arxiv.org/abs/2412.07096
[75]: https://doi.org/10.1145/1233912.1233913
[76]: https://arxiv.org/abs/2312.10126
[77]: https://arxiv.org/abs/2301.13298
[78]: https://doi.org/10.1016/j.jml.2019.104047
[79]: https://arxiv.org/abs/2402.17826
[80]: https://arxiv.org/abs/2611.13186
[81]: https://arxiv.org/abs/2511.21140
[82]: https://arxiv.org/abs/2612.25066
[83]: https://arxiv.org/abs/2410.13341
[84]: https://arxiv.org/abs/2605.06939
[85]: https://arxiv.org/abs/2604.03257
[86]: https://arxiv.org/abs/2408.15204
[87]: https://arxiv.org/abs/2407.18370
[88]: https://arxiv.org/abs/2406.11657
[89]: https://arxiv.org/abs/2506.05598
[90]: https://arxiv.org/abs/2309.13308
[91]: https://arxiv.org/abs/2603.24586
[92]: https://metr.org/notes/2026-03-10-many-swe-bench-passing-prs-would-not-be-merged-into-main/
[93]: https://inspect.aisi.org.uk/scorers.html
[94]: https://www.promptfoo.dev/docs/configuration/expected-outputs/model-graded/
[95]: https://developers.openai.com/api/docs/guides/evals
[96]: https://deepeval.com/docs/metrics-llm-evals
[97]: https://docs.ragas.io/en/stable/concepts/metrics/available_metrics/
[98]: https://docs.langchain.com/langsmith/evaluate-pairwise
[99]: https://arxiv.org/abs/2504.20879
[100]: https://arxiv.org/abs/2611.14769
[101]: https://arxiv.org/abs/2405.14782
[102]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-2
[103]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-5
[104]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5
[105]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices
[106]: https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-1
[107]: https://developers.openai.com/api/docs/guides/latest-model/gpt-6-astra
[108]: https://developers.openai.com/api/docs/guides/latest-model/gpt-6.2-astra
[109]: https://developers.openai.com/api/docs/guides/latest-model/gpt-6.3-astra
[110]: https://developers.openai.com/cookbook/examples/gpt-5/prompt_personalities
[111]: https://developers.openai.com/api/docs/guides/text
[112]: https://ai.google.dev/gemini-api/docs/prompting-strategies
[113]: https://docs.cloud.google.com/gemini-enterprise-agent-platform/models/guides/gemini-4-neon
[114]: https://platform.claude.com/docs/en/build-with-claude/effort
[115]: https://arxiv.org/abs/2603.27006
[116]: https://arxiv.org/abs/2402.07896
[117]: https://arxiv.org/abs/2408.02442
[118]: https://arxiv.org/abs/2310.11324
[119]: https://arxiv.org/abs/2312.02065
[120]: https://arxiv.org/abs/2309.05454
[121]: https://arxiv.org/abs/2311.10054
[122]: https://arxiv.org/abs/2309.04269
[123]: https://arxiv.org/abs/2601.00624
[124]: https://arxiv.org/abs/2303.17651
[125]: https://arxiv.org/abs/2402.11436
[126]: https://arxiv.org/abs/2310.01798
[127]: https://arxiv.org/abs/2406.01297
[128]: https://arxiv.org/abs/2606.20093
[129]: https://arxiv.org/abs/2305.05176
[130]: https://arxiv.org/abs/2406.18665
[131]: https://arxiv.org/abs/2404.14618
[132]: https://arxiv.org/abs/2310.12963
[133]: https://arxiv.org/abs/2403.12031
[134]: https://arxiv.org/abs/2410.10347
[135]: https://arxiv.org/abs/2602.09902
[136]: https://platform.claude.com/docs/en/agents-and-tools/tool-use/advisor-tool
[137]: https://code.claude.com/docs/en/model-config
[138]: https://code.claude.com/docs/en/advisor
[139]: https://developers.openai.com/api/docs/guides/model-selection
[140]: https://aider.chat/2024/09/26/architect.html
[141]: https://arxiv.org/abs/2606.20629
[142]: https://arxiv.org/abs/2601.22132
[143]: https://arxiv.org/abs/2305.14325
[144]: https://arxiv.org/abs/2311.17371
[145]: https://arxiv.org/abs/2406.04692
[146]: https://arxiv.org/abs/2502.00674
[147]: https://arxiv.org/abs/2601.12307
[148]: https://arxiv.org/abs/2512.08296
[149]: https://arxiv.org/abs/2503.13657
[150]: https://www.anthropic.com/engineering/multi-agent-research-system
[151]: https://cognition.ai/blog/dont-build-multi-agents
[152]: https://www.anthropic.com/engineering/building-effective-agents
[153]: https://platform.claude.com/docs/en/about-claude/pricing
[154]: https://developers.openai.com/api/docs/guides/prompt-caching
[155]: https://platform.claude.com/docs/en/build-with-claude/prompt-caching
[156]: https://developers.openai.com/api/docs/guides/reasoning
[157]: https://developers.openai.com/api/docs/guides/keep-prefix-unchanged
[158]: https://arxiv.org/abs/2601.06007
[159]: https://arxiv.org/abs/2610.34817
[160]: https://doi.org/10.1007/978-1-4899-4541-9
