# Running the Gate

The week of 10 to 16 December 2026, dollars as billed now. Haiku 5.5 labelled every turn of the build and the wait-and-watch runs by what it does. A turn that starts a build, a test or a gate, only waits on one, or reads its output is a gate turn. Results weigh one token for each 3.9 characters, measured on these turns.


## In The runs that run builds, tests and gates and read them

1,515 runs, 30,231 turns, $2,942; 30,227 turns labelled.

| What the turn does | Turns | Share | $ of the turns | Share of $ | Tokens its results add, millions | $ to write them once | $ to read them again every later turn until a compaction |
| --- | --- | --- | --- | --- | --- | --- | --- |
| starts a build, test or gate | 3,563 | 12% | 324 | 11% | 1.0 | 14 | 9 |
| only waits or polls | 830 | 3% | 80 | 3% | 0.2 | 2 | 2 |
| reads its output | 2,310 | 8% | 236 | 8% | 1.8 | 24 | 16 |
| edits source, tests, configuration | 3,961 | 13% | 477 | 16% | 0.6 | 9 | 5 |
| commits, pushes, lands | 1,859 | 6% | 154 | 5% | 0.3 | 5 | 3 |
| messages or notes | 2,337 | 8% | 221 | 8% | 0.4 | 5 | 3 |
| reads source, looks around | 13,868 | 46% | 1,362 | 46% | 12.2 | 164 | 121 |
| text only, no call | 1,499 | 5% | 87 | 3% | 0.0 | 0 | 0 |


The background jobs' own reports (counted in the rows above at the turn they came before): 1,379 turns took one, 0.4 million tokens, $5 to write and $3 to read again. Capped at 300 tokens each they would cost $3 less.


4,673 episodes (a stretch of gate turns one after another): $544 as it is now, counting the turns, their results written once and read again until the next compaction. Median 1 turn, mean 1.4; results a median 269 tokens an episode, mean 641.

| Delegate | Handed over | Episodes | $ now | $ handed | $ saved | $ saved where handing is cheaper only | Of the $ handed, the delegate's own |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 | every episode | 4,673 | 544 | 292 | 252 | 277 | 63 |
| Sonnet 5.5 | episodes of two turns or more | 1,388 | 263 | 98 | 165 | 165 | 25 |
| Sonnet 5.5 | episodes of three turns or more | 407 | 103 | 31 | 73 | 73 | 9 |
| Haiku 5.5 | every episode | 4,673 | 544 | 236 | 308 | 315 | 8 |
| Haiku 5.5 | episodes of two turns or more | 1,388 | 263 | 76 | 187 | 187 | 3 |
| Haiku 5.5 | episodes of three turns or more | 407 | 103 | 22 | 81 | 81 | 1 |


How the episodes end: green 1,048, something failed 962, still running 2,061, no result shown 602. Of the 962 that failed, in 191 (20%, $43) the cell read further after it first saw the failure: there a verdict and one failing test would not have been enough.


## In The other build runs

2,169 runs, 43,011 turns, $4,487; 43,005 turns labelled.

| What the turn does | Turns | Share | $ of the turns | Share of $ | Tokens its results add, millions | $ to write them once | $ to read them again every later turn until a compaction |
| --- | --- | --- | --- | --- | --- | --- | --- |
| starts a build, test or gate | 3,945 | 9% | 371 | 8% | 1.1 | 15 | 10 |
| only waits or polls | 734 | 2% | 79 | 2% | 0.2 | 3 | 2 |
| reads its output | 1,888 | 4% | 215 | 5% | 1.6 | 22 | 15 |
| edits source, tests, configuration | 6,287 | 15% | 829 | 18% | 1.1 | 15 | 9 |
| commits, pushes, lands | 3,107 | 7% | 246 | 5% | 0.5 | 7 | 5 |
| messages or notes | 3,843 | 9% | 405 | 9% | 0.6 | 8 | 6 |
| reads source, looks around | 21,048 | 49% | 2,219 | 49% | 21.5 | 290 | 216 |
| text only, no call | 2,153 | 5% | 121 | 3% | 0.0 | 0 | 0 |


The background jobs' own reports (counted in the rows above at the turn they came before): 1,210 turns took one, 0.4 million tokens, $5 to write and $3 to read again. Capped at 300 tokens each they would cost $3 less.


5,036 episodes (a stretch of gate turns one after another): $564 as it is now, counting the turns, their results written once and read again until the next compaction. Median 1 turn, mean 1.3; results a median 242 tokens an episode, mean 586.

| Delegate | Handed over | Episodes | $ now | $ handed | $ saved | $ saved where handing is cheaper only | Of the $ handed, the delegate's own |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 | every episode | 5,036 | 564 | 336 | 228 | 259 | 66 |
| Sonnet 5.5 | episodes of two turns or more | 1,134 | 211 | 87 | 124 | 124 | 20 |
| Sonnet 5.5 | episodes of three turns or more | 263 | 75 | 23 | 52 | 52 | 6 |
| Haiku 5.5 | every episode | 5,036 | 564 | 278 | 286 | 295 | 8 |
| Haiku 5.5 | episodes of two turns or more | 1,134 | 211 | 69 | 142 | 142 | 2 |
| Haiku 5.5 | episodes of three turns or more | 263 | 75 | 18 | 57 | 57 | 1 |


How the episodes end: green 1,099, something failed 838, still running 2,345, no result shown 754. Of the 838 that failed, in 122 (15%, $33) the cell read further after it first saw the failure: there a verdict and one failing test would not have been enough.


## In The wait-and-watch runs

7,661 runs, 26,533 turns, $3,149; 26,532 turns labelled.

| What the turn does | Turns | Share | $ of the turns | Share of $ | Tokens its results add, millions | $ to write them once | $ to read them again every later turn until a compaction |
| --- | --- | --- | --- | --- | --- | --- | --- |
| starts a build, test or gate | 1,489 | 6% | 178 | 6% | 0.4 | 6 | 4 |
| only waits or polls | 3,517 | 13% | 698 | 22% | 2.4 | 33 | 23 |
| reads its output | 1,206 | 5% | 149 | 5% | 0.6 | 8 | 6 |
| edits source, tests, configuration | 693 | 3% | 87 | 3% | 0.1 | 1 | 1 |
| commits, pushes, lands | 479 | 2% | 41 | 1% | 0.1 | 1 | 1 |
| messages or notes | 5,924 | 22% | 817 | 26% | 0.6 | 8 | 6 |
| reads source, looks around | 5,636 | 21% | 659 | 21% | 4.3 | 58 | 39 |
| text only, no call | 7,588 | 29% | 519 | 16% | 0.0 | 0 | 0 |


The background jobs' own reports (counted in the rows above at the turn they came before): 1,049 turns took one, 0.1 million tokens, $2 to write and $1 to read again. Capped at 300 tokens each they would cost $1 less.


5,295 episodes (a stretch of gate turns one after another): $919 as it is now, counting the turns, their results written once and read again until the next compaction. Median 1 turn, mean 1.2; results a median 269 tokens an episode, mean 658.

| Delegate | Handed over | Episodes | $ now | $ handed | $ saved | $ saved where handing is cheaper only | Of the $ handed, the delegate's own |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sonnet 5.5 | every episode | 5,295 | 919 | 243 | 676 | 689 | 67 |
| Sonnet 5.5 | episodes of two turns or more | 674 | 175 | 43 | 132 | 132 | 12 |
| Sonnet 5.5 | episodes of three turns or more | 150 | 40 | 10 | 30 | 30 | 3 |
| Haiku 5.5 | every episode | 5,295 | 919 | 185 | 735 | 738 | 8 |
| Haiku 5.5 | episodes of two turns or more | 674 | 175 | 33 | 142 | 142 | 1 |
| Haiku 5.5 | episodes of three turns or more | 150 | 40 | 7 | 33 | 33 | 0 |


How the episodes end: green 510, something failed 334, still running 2,747, no result shown 1,704. Of the 334 that failed, in 40 (12%, $8) the cell read further after it first saw the failure: there a verdict and one failing test would not have been enough.


## The Ten Shapes That Hold the Most Dollars

In the runs that run gates.

| Turns | Result tokens | Ends | Episodes | $ now | Median turns | Median result tokens | Median parent context | Median later turns that read it again | Median $ now | Start, wait, read turns | Read further after a failure |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | under 1k | PENDING | 1,659 | 122 | 1 | 158 | 193,602 | 52 | 0.061 | 1342/262/55 | 0 |
| 1 | under 1k | PASS | 583 | 49 | 1 | 166 | 180,536 | 52 | 0.058 | 339/3/241 | 0 |
| 2 to 3 | under 1k | PASS | 324 | 48 | 2.0 | 390 | 188,525 | 48.0 | 0.126 | 468/67/178 | 0 |
| 2 to 3 | under 1k | FAIL | 276 | 47 | 2.0 | 489 | 199,408 | 46.0 | 0.132 | 329/33/250 | 72 |
| 2 to 3 | under 1k | PENDING | 261 | 37 | 2 | 377 | 202,331 | 48 | 0.131 | 326/163/66 | 0 |
| 1 | under 1k | NONE | 367 | 36 | 1 | 109 | 175,838 | 55 | 0.057 | 41/99/227 | 0 |
| 1 | under 1k | FAIL | 399 | 34 | 1 | 315 | 194,016 | 48 | 0.06 | 155/1/243 | 0 |
| 2 to 3 | 1k to 5k | FAIL | 125 | 23 | 2 | 1,648 | 194,395 | 44 | 0.168 | 89/5/207 | 74 |
| 2 to 3 | 1k to 5k | PENDING | 77 | 16 | 2 | 1,601 | 203,953 | 40 | 0.167 | 88/18/63 | 0 |
| 2 to 3 | 5k to 20k | NONE | 33 | 13 | 2 | 6,855 | 168,268 | 52 | 0.236 | 6/0/63 | 0 |
