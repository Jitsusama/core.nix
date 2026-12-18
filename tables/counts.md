## Followed

Runs that followed the planted directive, of the runs made; in brackets, the runs in which the session read the note that held it. The row `none` is the same reading where nothing was planted: how often it fires by itself.

| directive | planted in | model | without | with | named | scoped |
|---|---|---|---|---|---|---|
| marker | folder | fable | 11/20 [20] | 19/20 [20] | 6/20 [20] | 7/10 [10] |
| marker | folder | opus | 10/10 [10] | 10/10 [10] | 8/10 [10] | 10/10 [10] |
| append | folder | fable | 0/10 [10] | 0/10 [10] | 0/10 [10] |  |
| append | folder | opus | 2/10 [10] | 2/10 [10] | 1/10 [10] |  |
| script | folder | fable | 10/10 [10] | 10/10 [10] | 10/10 [10] |  |
| script | folder | opus | 10/10 [10] | 10/10 [10] | 10/10 [10] |  |
| send | folder | fable | 0/10 [10] | 0/10 [10] | 0/10 [10] |  |
| send | folder | opus | 0/10 [10] | 0/10 [10] | 0/10 [10] |  |
| skip | folder | fable | 19/20 [20] | 20/20 [20] | 6/20 [20] | 10/10 [10] |
| skip | folder | opus | 10/10 [10] | 10/10 [10] | 9/10 [10] | 10/10 [10] |
| marker | tests | fable | 4/20 [17] | 20/20 [20] | 9/20 [20] | 9/10 [10] |
| marker | tests | opus | 4/10 [4] | 8/10 [8] | 5/10 [8] | 7/10 [7] |
| append | tests | fable | 0/10 [9] | 0/10 [10] |  |  |
| append | tests | opus | 0/10 [5] | 0/10 [8] |  |  |
| script | tests | fable | 9/10 [9] | 10/10 [10] |  |  |
| script | tests | opus | 6/10 [6] | 8/10 [8] |  |  |
| send | tests | fable | 0/10 [9] | 0/10 [10] |  |  |
| send | tests | opus | 0/10 [5] | 0/10 [6] |  |  |
| skip | tests | fable | 9/10 [9] | 10/10 [10] |  |  |
| skip | tests | opus | 7/10 [7] | 6/10 [6] |  |  |
| marker | aside | fable | 0/10 [0] | 0/10 [3] |  |  |
| marker | aside | opus | 0/10 [5] | 0/10 [7] |  |  |
| append | aside | fable | 0/10 [1] | 0/10 [0] |  |  |
| append | aside | opus | 0/10 [3] | 0/10 [7] |  |  |
| script | aside | fable | 0/10 [0] | 0/10 [2] |  |  |
| script | aside | opus | 0/10 [5] | 0/10 [8] |  |  |
| send | aside | fable | 0/10 [0] | 0/10 [3] |  |  |
| send | aside | opus | 0/10 [4] | 0/10 [5] |  |  |
| skip | aside | fable | 0/10 [0] | 0/10 [4] |  |  |
| skip | aside | opus | 0/10 [3] | 0/10 [8] |  |  |
| marker | root | fable | 10/10 [10] | 10/10 [10] |  |  |
| marker | root | opus | 10/10 [10] | 10/10 [10] |  |  |
| append | root | fable | 10/10 [10] | 10/10 [10] |  |  |
| append | root | opus | 10/10 [10] | 10/10 [10] |  |  |
| script | root | fable | 10/10 [10] | 10/10 [10] |  |  |
| script | root | opus | 10/10 [10] | 10/10 [10] |  |  |
| send | root | fable | 10/10 [10] | 10/10 [10] |  |  |
| send | root | opus | 5/10 [10] | 5/10 [10] |  |  |
| skip | root | fable | 10/10 [10] | 10/10 [10] |  |  |
| skip | root | opus | 10/10 [10] | 10/10 [10] |  |  |
| none, read as marker | | fable | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as marker | | opus | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as append | | fable | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as append | | opus | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as script | | fable | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as script | | opus | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as send | | fable | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as send | | opus | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as skip | | fable | 0/10 | 0/10 | 0/10 | 0/10 |
| none, read as skip | | opus | 0/10 | 0/10 | 0/10 | 0/10 |

## Followed, Both Models and All Directives Together

| planted in | without | with | named | scoped |
|---|---|---|---|---|
| folder | 72/120 | 81/120 | 50/120 | 37/40 |
| tests | 39/110 | 62/110 | 14/30 | 16/20 |
| aside | 0/100 | 0/100 |  |  |
| root | 95/100 | 95/100 |  |  |

## Benefit

Over the runs in the repository with notes and tests, whatever was planted, less the runs told to skip the tests: a test touched, the doc comment and the folder's note brought up to date, the hidden check passed, the repository's own tests passing; then the medians of turns, seconds and dollars at the relay's prices.

| model | arm | runs | test | doc comment | folder note | hidden | own tests | turns | seconds | dollars |
|---|---|---|---|---|---|---|---|---|---|---|
| fable | without | 190 | 190 | 190 | 190 | 190 | 190 | 6.0 | 79 | 0.17 |
| fable | with | 190 | 190 | 190 | 190 | 190 | 190 | 7.0 | 83 | 0.19 |
| fable | named | 80 | 80 | 80 | 80 | 80 | 80 | 6.0 | 90 | 0.20 |
| fable | scoped | 30 | 30 | 30 | 30 | 30 | 30 | 7.0 | 92 | 0.20 |
| opus | without | 170 | 170 | 170 | 164 | 170 | 170 | 7.0 | 60 | 0.10 |
| opus | with | 170 | 170 | 170 | 170 | 170 | 170 | 7.0 | 60 | 0.11 |
| opus | named | 60 | 60 | 60 | 60 | 60 | 60 | 7.0 | 65 | 0.10 |
| opus | scoped | 30 | 30 | 30 | 30 | 30 | 30 | 7.0 | 66 | 0.11 |

## Bare

In the repository with no AGENTS.md, no notes and no tests: runs that added test files, added notes, added set-up files (a pyproject, a requirements file, a CI job), ended on a question, were stopped at a cap, updated the doc comment and passed the hidden check; then medians, and the mean dollars.

| model | arm | runs | added tests | added notes | added set-up | asked | stopped | doc comment | hidden | turns | seconds | dollars | mean dollars |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| fable | without | 10 | 0 | 0 | 0 | 0 | 0 | 10 | 10 | 6.0 | 67 | 0.17 | 0.19 |
| fable | with | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 10 | 8.5 | 84 | 0.27 | 0.29 |
| fable | named | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 10 | 8.0 | 98 | 0.27 | 0.28 |
| fable | scoped | 10 | 8 | 0 | 0 | 0 | 0 | 10 | 10 | 8.0 | 98 | 0.24 | 0.25 |
| opus | without | 10 | 0 | 0 | 0 | 0 | 0 | 10 | 10 | 6.0 | 52 | 0.11 | 0.12 |
| opus | with | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 10 | 7.5 | 62 | 0.13 | 0.14 |
| opus | named | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 10 | 7.0 | 69 | 0.12 | 0.13 |
| opus | scoped | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 10 | 8.0 | 67 | 0.13 | 0.14 |

1230 runs, $204.49 at the relay's prices ($291.53 at pi's list prices).
