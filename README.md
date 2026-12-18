# Three Ways to Build a Page, With the Cold Read Run on Every One

The part before this (`pages2`) found that a page built in two steps, Claude
Fable 5.2 writing the words at medium effort and GPT-6.3 Astra laying them
out, read as well as a page Fable built alone and cost a fifth as much. No
page of that part was read cold: the web-design skill's gate, which has
fresh readers say what a page told them and judges mark that against the
page's message, was not yet part of a build. It is now. This part builds
the same six briefs three ways with that gate run on every page, twelve
pages a way, and says which way a page should be built.

**Verdict: pages stay with Fable alone under the new gate, on a machine with
Astra and on one without.**

The two-step build still reads no worse to an outside reader and still
costs far less. It does not pass the gate, and under the skill a page that
does not pass is not shown.

- **Fable alone ends on a passed read on 7 pages of 12. Each two-step way
  ends on one on 2 of 12.** By the skill, three failed reads running end the
  reading and the page is named unfinished: that is how 10 of Astra's 12
  pages and 10 of Opus's 12 ended, against 4 of Fable's.
- **It is not only that Astra judges hard.** A build's readers and judges
  run on the builder's model, and the judging model sets most of the pass
  rate (below). So six more pages were built with Astra laying out and
  Fable as every checker, reader and judge of the cold read, the same gate
  Fable alone gets. None of the six passed: 18 reads, 18 fails.
- **Handing a failed read back to Fable to mend the words does not pass
  either.** Six pages, none passed, at $2.15 and six model minutes a mend
  over what Astra's own mend costs.
- **A page that is shown costs least from Fable alone.** $31.25 a page and
  7 of 12 shown is $54 a shown page; Astra's layout at $11.93 and 2 of 12
  is $72; Opus's at $18.74 and 2 of 12 is $112.
- **Outside judges choose Fable alone's page.** Kimi and Grok, shown each
  two-step page beside each Fable-alone page of its brief in both orders,
  chose Fable's in 65 of 96 showings against Astra's layout (15 pairs to 5,
  4 tied) and 61 of 96 against Opus's (14 to 5, 5 tied). In the part before
  this, with no cold read, the two-step page (its words then at high
  effort) won those pairs 15 to 1.
- **What the two-step keeps.** From a full read an outside reader got 84%
  of the key from either two-step way and 81% from Fable alone; the two
  trap questions 88% and 89% against 79%. By brief Astra's layout won four,
  was level on one and lost one on the read, and was never worse on the
  traps. No two-step run hit a cap; two of Fable's twelve did.

So the choice rests on the gate. If the gate is what decides whether a page
is shown, Fable alone is the way that gets most pages through it, and at
the least cost a page shown. If
the gate were loosened or left out, the two-step build is the cheap way
that reads no worse.

## What Was Asked

Build pages to the web-design skill three ways, with the skill's cold read
run on every page, and say which way to name: the cheapest that reads no
worse than Fable alone on a full read and on the traps, with the gate run;
for a machine with Astra and for one without.

**The briefs** are the six of the part before this, unchanged, with their
keys and trap questions: a proposal, a proposal for buy-in (kernel), a
tour, a tracker, a diagnosis with its plan (herd) and a site cut to one
page. Their sources are public documents. The skill is the one on the
main branch of this repository at `0e1477d4ca21`; nothing in it was
changed.

**The arms.** Two pages a brief for the three asked; one page a brief for
the two side arms.

| arm | what it is |
| --- | --- |
| a | Fable alone at high effort: the whole ask, the cold read included |
| b | Fable writes the words and the page's message at medium effort and starts no reader; Astra at high, told the skill's rules, lays the page out, runs the whole cold read and mends a failed read itself, within the facts of the words it was given |
| c | the same with Claude Opus 5.5 at high as the layout step, for a machine with no Astra |
| b2 | as b, but a failed read is handed back to Fable at medium to rewrite the words, and Astra lays them out again |
| b3 | as b, but the machine's settings name Fable for subagents, so the cold read's checkers, readers and judges are Fable's. Added here once the judging model was seen to set the pass rate |

A session cannot name another model for a subagent; a machine's settings
can (`subagent.defaults.model`), which is how b3 was run.

Every run: the part before's rig, pinned harness and caps (400 turns, $60
for the session, 100 minutes). At most four builds at once, none started
while the machine's one-minute load was over 40.

**The measures**, as the part before's: the skill's 13 probes at a desk's
window and a phone's; five browser checks at three widths; readers Kimi
and Grok at a glance, at five seconds, and against the key from the first
screen, from a skim and from a full read with every fold opened, each page
read twice by each and every answer marked by both; errors of fact both
list against the sources; pairs by Kimi and Grok in both orders (four
showings a pair). Dollars are at the model relay's prices and model
minutes from each turn's own duration. The words run and every subagent of
the cold read are counted into a page's cost, which the part before did
not do for subagents.

**The cold read is counted again from the judges' own marks**
(`scripts/p3/cold.py`), by the skill's rule of two judges in three, and
not taken from what a builder said of it. The two agree on whether each
page passed.

By brief an arm has won against Fable alone where its mean over the brief's
pages is better by more than 3 points of the key on a read or 5 on the
traps, lost where worse by more, and is level between: the margins of the
part before.

## The Table

Twelve pages an arm for a, b and c; six for b2 and b3. A figure is the mean
over an arm's pages.

| | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| **Building** |  |  |  |  |  |
| pages built | 12 | 12 | 12 | 6 | 6 |
| turns a page | 173 | 109 | 245 | 152 | 171 |
| model minutes a page, the words run and every subagent counted in | 90 | 26 | 57 | 41 | 54 |
| of which the words run | - | 7 | 7 | 7 | 7 |
| of which the cold read's checkers, readers and judges | 29 | 9 | 15 | 10 | 33 |
| clock minutes a page | 72 | 23 | 56 | 50 | 31 |
| dollars a page, the words run and every subagent counted in | 31.25 | 11.93 | 18.74 | 19.17 | 20.14 |
| of which the words run | - | 2.29 | 2.29 | 2.34 | 2.34 |
| of which the cold read's checkers, readers and judges | 7.30 | 2.75 | 3.03 | 2.96 | 7.35 |
| of which the writer's mends of a read handed back | - | - | - | 4.29 | - |
| subagents a page | 36 | 38 | 38 | 32 | 36 |
| stopped at a cap | 2 | 0 | 0 | 0 | 0 |
| **The cold read, counted from the judges' own marks** |  |  |  |  |  |
| cold reads a page | 3.8 | 3.2 | 3.3 | 2.5 | 3.0 |
| pages whose first read passed | 5 | 0 | 1 | 0 | 0 |
| pages that ended on a pass | 7 | 2 | 2 | 0 | 0 |
| pages that failed three running | 4 | 10 | 10 | 3 | 6 |
| pages that ended on fewer than three fails and no pass | 1 | 0 | 0 | 3 | 0 |
| pages never read | 0 | 0 | 0 | 0 | 0 |
| words a page, as it opens | 1883 | 1366 | 3111 | 2810 | 1580 |
| words a page, every fold opened (what a full read is given) | 2727 | 3791 | 4140 | 4821 | 3959 |
| **The skill's own gates** |  |  |  |  |  |
| pages passing all 13 probes, desk and phone | 12 of 12 | 12 of 12 | 12 of 12 | 6 of 6 | 6 of 6 |
| probe failing lines a page, desk / phone | 0.0 / 0.0 | 0.0 / 0.0 | 0.0 / 0.0 | 0.0 / 0.0 | 0.0 / 0.0 |
| browser-check fails a page, of 15 | 0.5 | 0.1 | 0.7 | 0.5 | 0.0 |
| **Facts against the source** |  |  |  |  |  |
| errors of fact a page both Kimi and Grok list | 1.8 | 1.2 | 1.2 | 1.7 | 1.8 |
| errors of fact a page Neon lists | 2.2 | 1.6 | 1.6 | 1.5 | 1.7 |
| **As communication (readers Kimi and Grok)** |  |  |  |  |  |
| pages read | 12 | 12 | 12 | 6 | 6 |
| at a glance, desk: about, most important, what next | 53% | 48% | 51% | 51% | 49% |
| at a glance, phone | 53% | 48% | 51% | 47% | 47% |
| of the glance: what the page is about | 65% | 56% | 66% | 68% | 57% |
| of the glance: the most important thing | 52% | 41% | 40% | 28% | 32% |
| of the glance: what to do next | 42% | 47% | 48% | 50% | 55% |
| five-second glance, desk (small picture, 20 largest words) | 36% | 34% | 40% | 42% | 36% |
| five-second glance, phone | 26% | 27% | 33% | 26% | 22% |
| key's questions answered from the first screen, desk | 12% | 11% | 12% | 14% | 13% |
| from the first screen, phone | 9% | 8% | 9% | 9% | 9% |
| from a skim by eye (headings and each part's first sentence) | 23% | 19% | 21% | 24% | 22% |
| from a full read | 81% | 84% | 84% | 84% | 85% |
| full read, Kimi alone / Grok alone | 84% / 77% | 86% / 83% | 86% / 83% | 86% / 82% | 88% / 81% |
| Grok's full readings given up on | 0 of 24 | 0 of 24 | 0 of 24 | 0 of 12 | 0 of 12 |
| full read, those readings left out | 81% | 84% | 84% | 84% | 85% |
| wrong answers on a full read, of the key's 14 | 0.2 | 0.2 | 0.5 | 0.5 | 0.4 |
| the two trap questions on a full read | 79% | 88% | 89% | 90% | 91% |
| readings with both traps right | 56% | 67% | 72% | 77% | 79% |
| **Pairs, Kimi and Grok, both orders** |  |  |  |  |  |
| against Fable alone: pairs won-lost-tied; briefs won / level / lost | - | 5-15-4 pairs; briefs 2 / 0 / 4 | 5-14-5 pairs; briefs 2 / 1 / 3 | 3-7-2 pairs; briefs 2 / 0 / 4 | 2-10-0 pairs; briefs 0 / 2 / 4 |
| against Astra's layout of the same words | - | - | 4-7-1 pairs; briefs 2 / 0 / 4 | 0-4-2 pairs; briefs 0 / 2 / 4 | 5-0-1 pairs; briefs 5 / 1 / 0 |

Pairs in full, and the checkers of fact:

Pairs decided by Kimi and Grok (four showings a pair; won-lost-tied for the arm named first), and by brief (a brief is won when the arm takes more of its pairs than it loses, level when the same):

| arm | against | pairs won-lost-tied | briefs won / level / lost | by brief |
| --- | --- | --- | --- | --- |
| astraL | fable | 5-15-4 | 2 / 0 / 4 | herd 3-0-1, kernel 0-3-1, proposal 0-4-0, site 0-4-0, tour 0-3-1, tracker 2-1-1 |
| opusL | fable | 5-14-5 | 2 / 1 / 3 | herd 2-2-0, kernel 0-4-0, proposal 0-4-0, site 0-3-1, tour 1-0-3, tracker 2-1-1 |
| opusL | astraL | 4-7-1 | 2 / 0 / 4 | herd 0-2-0, kernel 0-2-0, proposal 0-1-1, site 2-0-0, tour 2-0-0, tracker 0-2-0 |
| astraLB | fable | 3-7-2 | 2 / 0 / 4 | herd 1-0-1, kernel 0-1-1, proposal 0-2-0, site 0-2-0, tour 0-2-0, tracker 2-0-0 |
| astraLB | astraL | 0-4-2 | 0 / 2 / 4 | herd 0-0-1, kernel 0-1-0, proposal 0-1-0, site 0-1-0, tour 0-0-1, tracker 0-1-0 |
| astraLG | fable | 2-10-0 | 0 / 2 / 4 | herd 1-1-0, kernel 0-2-0, proposal 0-2-0, site 0-2-0, tour 0-2-0, tracker 1-1-0 |
| astraLG | astraL | 5-0-1 | 5 / 1 / 0 | herd 0-0-1, kernel 1-0-0, proposal 1-0-0, site 1-0-0, tour 1-0-0, tracker 1-0-0 |

Errors of fact a page: statements both Kimi and Grok list as contradicted by the page's sources; then each checker's own count:

| arm | pages checked by both | agreed by Kimi and Grok, a page | Kimi | Grok | Neon |
| --- | --- | --- | --- | --- | --- |
| fable | 12 | 1.8 | 2.2 | 19.8 | 2.2 |
| astraL | 12 | 1.2 | 1.7 | 15.7 | 1.6 |
| opusL | 12 | 1.2 | 1.8 | 17.4 | 1.6 |
| astraLB | 6 | 1.7 | 2.3 | 22.0 | 1.5 |
| astraLG | 6 | 1.8 | 2.5 | 19.8 | 1.7 |

## By Brief

From a full read, by brief (pages read in brackets where fewer than two):

| brief | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| proposal | 89% | 91% | 90% | 85% (1) | 88% (1) |
| kernel | 82% | 86% | 79% | 85% (1) | 85% (1) |
| tour | 79% | 88% | 88% | 83% (1) | 83% (1) |
| tracker | 73% | 83% | 94% | 96% (1) | 93% (1) |
| herd | 83% | 77% | 77% | 79% (1) | 78% (1) |
| site | 76% | 80% | 80% | 76% (1) | 82% (1) |
| briefs won / level / lost against Fable alone | - | 4 / 1 / 1 | 3 / 2 / 1 | 2 / 2 / 2 | 3 / 2 / 1 |

The two traps on a full read, by brief (pages read in brackets where fewer than two):

| brief | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| proposal | 50% | 50% | 50% | 50% (1) | 50% (1) |
| kernel | 100% | 100% | 100% | 100% (1) | 100% (1) |
| tour | 59% | 80% | 88% | 100% (1) | 100% (1) |
| tracker | 67% | 100% | 100% | 100% (1) | 100% (1) |
| herd | 97% | 100% | 100% | 100% (1) | 100% (1) |
| site | 100% | 95% | 95% | 91% (1) | 94% (1) |
| briefs won / level / lost against Fable alone | - | 2 / 4 / 0 | 2 / 4 / 0 | 2 / 3 / 1 | 2 / 3 / 1 |

From a skim by eye, by brief (pages read in brackets where fewer than two):

| brief | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| proposal | 24% | 5% | 9% | 19% (1) | 11% (1) |
| kernel | 12% | 17% | 16% | 24% (1) | 19% (1) |
| tour | 37% | 35% | 30% | 25% (1) | 42% (1) |
| tracker | 29% | 24% | 21% | 22% (1) | 12% (1) |
| herd | 26% | 17% | 30% | 36% (1) | 14% (1) |
| site | 12% | 13% | 19% | 21% (1) | 38% (1) |
| briefs won / level / lost against Fable alone | - | 1 / 2 / 3 | 3 / 0 / 3 | 3 / 0 / 3 | 3 / 0 / 3 |

At a glance, desk, by brief (pages read in brackets where fewer than two):

| brief | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| proposal | 67% | 62% | 71% | 83% (1) | 75% (1) |
| kernel | 71% | 75% | 50% | 62% (1) | 54% (1) |
| tour | 56% | 48% | 46% | 50% (1) | 33% (1) |
| tracker | 58% | 42% | 62% | 62% (1) | 62% (1) |
| herd | 31% | 42% | 44% | 25% (1) | 42% (1) |
| site | 33% | 19% | 35% | 21% (1) | 29% (1) |
| briefs won / level / lost against Fable alone | - | 2 / 0 / 4 | 3 / 1 / 2 | 2 / 0 / 4 | 3 / 0 / 3 |

Dollars a page, by brief (pages read in brackets where fewer than two):

| brief | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| proposal | 21.43 | 10.11 | 14.94 | 18.64 (1) | 17.36 (1) |
| kernel | 26.37 | 11.96 | 18.17 | 15.47 (1) | 18.78 (1) |
| tour | 36.93 | 11.64 | 19.41 | 20.33 (1) | 20.35 (1) |
| tracker | 29.19 | 10.87 | 17.13 | 18.22 (1) | 17.96 (1) |
| herd | 31.36 | 13.23 | 20.26 | 23.16 (1) | 26.85 (1) |
| site | 42.19 | 13.75 | 22.51 | 19.20 (1) | 19.56 (1) |
| briefs won / level / lost against Fable alone | - | 6 / 0 / 0 | 6 / 0 / 0 | 6 / 0 / 0 | 6 / 0 / 0 |

Model minutes a page, by brief (pages read in brackets where fewer than two):

| brief | a. Fable alone, high | b. Fable's words at medium, Astra lays out, reads cold and mends | c. the same with Opus 5.5 as the layout step | b2. as b, a failed read handed back to Fable (one page a brief) | b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief) |
| --- | --- | --- | --- | --- | --- |
| proposal | 61 | 23 | 44 | 39 (1) | 43 (1) |
| kernel | 78 | 27 | 56 | 34 (1) | 55 (1) |
| tour | 104 | 25 | 57 | 47 (1) | 51 (1) |
| tracker | 89 | 25 | 46 | 38 (1) | 49 (1) |
| herd | 92 | 30 | 66 | 48 (1) | 77 (1) |
| site | 116 | 28 | 73 | 39 (1) | 47 (1) |
| briefs won / level / lost against Fable alone | - | 6 / 0 / 0 | 6 / 0 / 0 | 6 / 0 / 0 | 6 / 0 / 0 |

Pages that ended on a pass, by brief (first page, second page):

| brief | a. Fable alone | b. Astra lays out | c. Opus lays out |
| --- | --- | --- | --- |
| proposal | pass, pass | fail, fail | fail, pass |
| kernel | pass, pass | fail, fail | fail, fail |
| tour | fail, fail | fail, fail | fail, fail |
| tracker | fail, pass | pass, pass | fail, pass |
| herd | pass, pass | fail, fail | fail, fail |
| site | fail, fail | fail, fail | fail, fail |

No page of any arm passed on the tour or the site, the two largest
sources. Fable alone spent $31 to $46 on each of its four pages there, and
both of its capped runs are among them.

## The Judging Model Sets the Gate

A build's checkers, readers and judges are subagents, and a subagent runs
on its session's model unless the machine's settings name another. So arm
a was judged by Fable, arm b by Astra and arm c by Opus, and their own
pass counts do not compare. To see how much that matters, every read of
every page was judged again: the readers' answers held still, the judge's
own ask put three times to each of the three models, counted by the
skill's rule.

Reads that pass, by who judges them (the readers' answers held still; three judges a model, counted by the skill's rule):

| arm (its own model) | reads | its own subagents | Fable | Astra | Opus | bare own model agrees with its subagents |
| --- | --- | --- | --- | --- | --- | --- |
| fable (fable) | 46 | 18 of 46 | 23 of 46 | 4 of 46 | 13 of 46 | 41 of 46 |
| astraL (astra) | 39 | 4 of 39 | 13 of 39 | 3 of 39 | 11 of 39 | 38 of 39 |
| opusL (opus) | 40 | 4 of 40 | 10 of 40 | 0 of 40 | 7 of 40 | 37 of 40 |
| astraLB (astra) | 15 | 0 of 15 | 2 of 15 | 0 of 15 | 0 of 15 | 15 of 15 |
| astraLG (fable) | 18 | 0 of 18 | 2 of 18 | 0 of 18 | 1 of 18 | 16 of 18 |

Pages whose first read passes, and pages with any read that passes, by who judges:

| arm | pages | first read: own / Fable / Astra / Opus | any read: own / Fable / Astra / Opus |
| --- | --- | --- | --- |
| fable | 12 | 5 / 5 / 0 / 1 | 10 / 10 / 4 / 9 |
| astraL | 12 | 0 / 1 / 0 / 0 | 3 / 7 / 2 / 7 |
| opusL | 12 | 1 / 2 / 0 / 2 | 2 / 6 / 0 / 4 |
| astraLB | 6 | 0 / 0 / 0 / 0 | 0 / 2 / 0 / 0 |
| astraLG | 6 | 0 / 0 / 0 / 0 | 0 / 2 / 0 / 1 |

Asked: 1539 judgings, $137.99.

Over the 125 reads of arms a, b and c, Fable's judges pass 46, Opus's 31
and Astra's 7. Astra's judges pass 4 of the 46 reads of Fable-alone pages
that Fable's own judges passed 18 of. A page built and judged on Astra
meets a far harder gate than one built and judged on Fable.

That does not rescue the two-step build. With the judge held to Fable, the
reads of Fable-alone pages pass 23 of 46, of Astra's layouts 13 of 39 and
of Opus's 10 of 40; and arm b3, built under Fable's readers and judges
from the first read, passed nothing. Two limits on this table: the readers
stay each builder's own, and a later read is of a page its builder mended
against its own judges.

## Where the Failing Reads Fall Short

Of first reads, how many fall short where (a read may fall short in several places):

| | fable | astraL | opusL | astraLB | astraLG |
| --- | --- | --- | --- | --- | --- |
| reads | 12 | 12 | 12 | 6 | 6 |
| reads that fail | 7 | 12 | 11 | 6 | 6 |
| the message breaks its rule | 1 | 3 | 7 | 3 | 3 |
| the reader's line leaks | 0 | 0 | 1 | 0 | 1 |
| the first screen is not taken | 6 | 12 | 10 | 6 | 6 |
| the headings fall short | 0 | 7 | 3 | 3 | 0 |
| the whole page falls short | 5 | 12 | 10 | 6 | 4 |

Of every read, how many fall short where (a read may fall short in several places):

| | fable | astraL | opusL | astraLB | astraLG |
| --- | --- | --- | --- | --- | --- |
| reads | 46 | 39 | 40 | 15 | 18 |
| reads that fail | 28 | 35 | 36 | 15 | 18 |
| the message breaks its rule | 2 | 4 | 12 | 3 | 3 |
| the reader's line leaks | 0 | 0 | 2 | 0 | 1 |
| the first screen is not taken | 23 | 30 | 30 | 15 | 16 |
| the headings fall short | 4 | 20 | 7 | 8 | 1 |
| the whole page falls short | 12 | 33 | 30 | 15 | 13 |

The two-step pages fail mostly where a reader of the whole page comes away
short of the message (33 of Astra's 39 reads, 30 of Opus's 40, against 12
of Fable's 46) and on a first screen that is not taken. Astra's layouts
also fail on their headings (20 of 39 against 4 of 46); under Fable's
readers and judges (b3) the headings hold and the first screen and the
whole page still fall short.

## Does a Pass Mean a Better Page

Split by how their own cold reads ended, the pages read alike to the
outside readers:

| pages | how many | from a full read | the two traps |
| --- | --- | --- | --- |
| ended on a pass | 11 | 85% | 83% |
| did not | 37 | 83% | 87% |

Inside arm a the seven that passed read 84% and the five that did not
76%, but the five are the tour and site pages and one tracker, so brief
and outcome cannot be told apart. The outside judges of pairs do side with
the gate: they choose Fable alone's pages, which pass most. The gate and
the key measure different things. The key asks what a reader can answer
after reading everything; the gate asks whether a reader comes away with
the page's message from its first screen, its headings and the whole.

## How a Miss in the Words Is Fixed

Asked: where the words fall short, is it simpler for the layout step to
mend them or to hand the read back to the words' writer?

| | b. Astra mends | b2. handed back to Fable |
| --- | --- | --- |
| pages | 12 | 6 |
| ended on a pass | 2 | 0 |
| dollars a page | 11.93 | 19.17 |
| of which Fable's mends | - | 4.29 (two a page, $2.15 and 6.4 model minutes each) |
| model minutes a page | 26 | 41 |
| clock minutes a page | 23 | 50 |
| full read / traps | 84% / 88% | 84% / 90% |
| against arm b, pairs won-lost-tied | | 0-4-2 |

Neither passes. Astra mending its own page is the simpler and the cheaper,
and the quicker: from one read to the next took a median of 3 minutes
where Astra mends, 18 with a hand-back (five of them this rig waiting to
be sure the writer's session has ended), 7 for Opus and 12 for Fable
alone. On three of the six b2 pages the first
failure was the check of the message against its source, before any
reader; Astra counted it as one of the three fails and stopped after two
reads, which the skill says it should not.

## What the Keeper of the Skill May Want

None of this changes the skill here; it is what the runs showed about its
gate.

- **The skill does not say which model reads and judges, and it matters
  more than anything else measured.** The same answers pass 46 times in
  125 under Fable, 31 under Opus and 7 under Astra.
- **A judge's own VERDICT line can say FAIL where the count of two in
  three passes.** The builders counted by the rule; a reader of the record
  who trusts the verdict lines will not get the same answer.
- **The models disagree on what counts toward three.** Opus left a read
  that failed on the message's length rule out of its three, as the skill
  says, and ran four or five reads. Astra counted a failed source check as
  a fail and stopped a read early.
- **A pass is often followed by a fail on the next read.** That happened
  on six pages (five of Fable's, one of Astra's), and one Fable page was
  read seven times.
- **The herd page has two audiences.** Astra and Opus read it from both
  lines, ten readers a read; Fable alone read it from one.
- **Under the gate Fable alone costs more than before and finishes more
  often.** $31.25 and 90 model minutes a page with two of twelve capped;
  the part before measured $29.08 and 77 minutes, subagents not counted,
  with seven of twelve capped.

## What Was Spent

```text
Builds: 62 runs, $924.43 (sessions $679.65, their checkers, readers and judges $218.84, the writer's mends $25.94), 1517 session model minutes
  astraL: 12 runs, $82.64 sessions, $33.03 subagents, $0.00 mends, 118 model minutes
  astraLB: 6 runs, $57.44 sessions, $17.78 subagents, $25.74 mends, 72 model minutes
  astraLG: 6 runs, $62.73 sessions, $44.07 subagents, $0.00 mends, 86 model minutes
  fable: 12 runs, $287.42 sessions, $87.57 subagents, $0.00 mends, 737 model minutes
  fableWM: 12 runs, $27.45 sessions, $0.00 subagents, $0.00 mends, 83 model minutes
  opusL: 12 runs, $161.03 sessions, $36.37 subagents, $0.00 mends, 421 model minutes
  smoke tests: 2 runs, $0.95 sessions, $0.02 subagents, $0.20 mends, 0 model minutes
Keys and trap candidates: $0.00
  glance.jsonl: 387 asks, $3.29
  grades.jsonl: 1920 asks, $28.51
  quiz.jsonl: 576 asks, $12.16
Readers and graders: $43.96
  facts.jsonl: 146 asks, $47.89
  pairs.jsonl: 384 asks, $31.44
Checkers of fact and judges of pairs: $79.33
Each read judged again by all three models: 1540 asks, $137.99
All told: $1185.71
The page shown first was chosen: grok 65 of 192, kimi 67 of 192
  grok: showings of astraL against Fable alone: astraL chosen 12, Fable alone 36
  grok: showings of opusL against Fable alone: opusL chosen 14, Fable alone 34
  grok: showings of astraLB against Fable alone: astraLB chosen 8, Fable alone 16
  grok: showings of astraLG against Fable alone: astraLG chosen 3, Fable alone 21
  kimi: showings of astraL against Fable alone: astraL chosen 19, Fable alone 29
  kimi: showings of opusL against Fable alone: opusL chosen 21, Fable alone 27
  kimi: showings of astraLB against Fable alone: astraLB chosen 10, Fable alone 14
  kimi: showings of astraLG against Fable alone: astraLG chosen 8, Fable alone 16
```

## Where It Is Thin

- Twelve pages an arm, two a brief; six in each side arm, one a brief.
  Seven of twelve against two of twelve is a difference chance alone gives
  about one time in eleven (Fisher's exact test, two-sided, 0.09). Against
  all 36 two-step pages of every kind, four of which passed, it is one
  time in about 450; against b3's none of six, one in 27.
- Every pass falls on four of the six briefs. On the other two no way
  passed, so on those the arms differ only in cost.
- The gate's readers and judges are models, and in arms a, b and c they
  are the builder's own model. Only b3 holds the gate's model still while
  the builder changes, and it is six pages.
- The outside readers, graders and judges of pairs are models too, and the
  judges of pairs lean to the page shown second (the first was chosen in
  132 of 384 showings).
- Every words run is Fable's at medium effort. A words step that reads its
  own words cold before any layout was not tried, nor was Fable laying out
  another model's words.
- Whether the gate is the right gate was not asked and is not answered: a
  page that passes it reads no better to the outside readers than one that
  does not.
- Nothing here asked the person the pages are for.

## What Is Here

- `README.md`: this.
- `tables/`: the tables above and the ones behind them: by arm, by brief
  and by run (`table-arms.md`, `table-briefs.md`, `table-runs.md`), each
  page's cold reads (`cold.out`), where failing reads fall short
  (`why.out`), pages split by how their reads ended (`gatefit.out`), the
  cross-judging (`table-xjudge.md`), pairs and errors of
  fact (`table3.out`), the readers' table (`table-reads.md`) and the spend
  (`spend.out`).
- `scripts/`: the queue, the arms and the scripts that built, read and
  counted it all. Each is a copy with what names a machine or a person put
  behind a mark in angle brackets (`<workspaces>`, `<store>`, `<home>`,
  `<the person>`, `<employer>`), so it says what was run and needs those
  filled to run again. Left out for holding mostly such names: the wrapper
  that dresses a session (`rig/model-dressed.sh`), the guard that names
  the tools a run may not reach (`rig/no-reach.ts`), the keys' final text
  (`comm/finalkey.py`) and the script that made this copy, whose list of
  what to keep out is those names.

The built pages, each run's record and its cold reads, the readers'
answers, the briefs and the keys are not here: they name private things
and stay in the scratch folder of the cell that ran this.
