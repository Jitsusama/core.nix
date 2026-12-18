
## Start kind read from the first run's label

| Start row | Sessions | Compacted in the week | $ | $ build-like | Share |
|---|---|---|---|---|---|
| build | 88 | 72 | 9822 | 8063 | 82% |
| find | 16 | 7 | 518 | 263 | 51% |
| lead | 7 | 4 | 506 | 182 | 36% |
| config | 1 | 0 | 1 | 0 | 37% |
| report | 8 | 4 | 178 | 42 | 23% |
| list | 2 | 1 | 33 | 11 | 35% |
| watch | 8 | 7 | 7020 | 3504 | 50% |

### Sessions started on weak rows (find, lead, config, report, list)

33 of them started in the week; for the others the first stretch is the first of the week, not of the session.

| Namer | Sessions | Moved | $ build-like | before the first compaction | after it, before the move | after the move (caught) | never moved | $ other work after the move | Moves whose next stretch was not build-row |
|---|---|---|---|---|---|---|---|---|---|
| labels | 34 | 8 | 498 | 19 | 83 | 381 | 15 | 305 | 1 of 8 |
| opus | 34 | 12 | 498 | 19 | 102 | 365 | 13 | 292 | 5 of 12 |
| haiku-dig | 34 | 13 | 498 | 19 | 104 | 374 | 2 | 327 | 7 of 13 |
| haiku-sum | 34 | 12 | 498 | 19 | 1 | 477 | 2 | 423 | 6 of 12 |

What these sessions bill, the same tokens at 65% while on a weak row and in full once moved:

| Plan | $ billed | $ build-like done on a weak row | $ other work done on the build row |
|---|---|---|---|
| as the week ran, all on Fable | 1237 | 0 | 738 |
| start rows, no move | 804 | 498 | 0 |
| start rows, move up at a compaction, named by labels | 1044 | 117 | 305 |
| start rows, move up at a compaction, named by opus | 1033 | 134 | 292 |
| start rows, move up at a compaction, named by haiku-dig | 1049 | 125 | 327 |
| start rows, move up at a compaction, named by haiku-sum | 1119 | 22 | 423 |

Each session (index in the money helper's session-index; text stays in the scratch):

| Session | Start row | Started in the week | Compactions | $ | $ build-like | before the first compaction | Moves at compaction (labels) | (Opus) | (Haiku digest) |
|---|---|---|---|---|---|---|---|---|---|
| 12 | lead | yes | 27 | 389 | 168 | 1 | 5 | 9 | 6 |
| 13 | find | yes | 23 | 256 | 158 | 0 | 2 | 2 | 2 |
| 9 | report | no | 5 | 109 | 36 | 0 | 3 | 3 | 4 |
| 27 | find | yes | 5 | 74 | 32 | 0 | 3 | 2 | 3 |
| 113 | find | yes | 7 | 52 | 37 | 0 | 2 | 2 | 2 |
| 32 | lead | yes | 3 | 50 | 12 | 0 | never | never | 2 |
| 50 | lead | yes | 2 | 39 | 0 | 0 | never | never | never |
| 109 | find | yes | 2 | 35 | 16 | 0 | 2 | 1 | 2 |
| 77 | find | yes | 2 | 24 | 0 | 0 | never | 1 | 1 |
| 28 | find | yes | 1 | 23 | 8 | 6 | never | 1 | never |
| 123 | list | yes | 2 | 23 | 11 | 0 | 2 | 2 | 2 |
| 79 | report | yes | 1 | 22 | 0 | 0 | never | 1 | 1 |
| 29 | report | yes | 1 | 19 | 6 | 6 | never | 1 | never |
| 102 | find | yes | 2 | 18 | 12 | 6 | 1 | 1 | 1 |
| 78 | report | yes | 1 | 17 | 0 | 0 | never | never | 1 |
| 100 | lead | yes | 1 | 13 | 1 | 0 | never | never | 1 |
| 94 | list | yes | 0 | 10 | 0 | 0 | never | never | never |
| 71 | find | yes | 0 | 9 | 0 | 0 | never | never | never |
| 98 | lead | yes | 0 | 8 | 0 | 0 | never | never | never |
| 107 | find | yes | 0 | 6 | 0 | 0 | never | never | never |
| 104 | report | yes | 0 | 5 | 0 | 0 | never | never | never |
| 106 | lead | yes | 0 | 5 | 0 | 0 | never | never | never |
| 105 | report | yes | 0 | 4 | 0 | 0 | never | never | never |
| 103 | find | yes | 0 | 4 | 0 | 0 | never | never | never |
| 97 | find | yes | 0 | 4 | 0 | 0 | never | never | never |
| 120 | find | yes | 0 | 4 | 0 | 0 | never | never | never |
| 117 | lead | yes | 0 | 3 | 0 | 0 | never | never | never |
| 116 | find | yes | 0 | 3 | 0 | 0 | never | never | never |
| 118 | find | yes | 0 | 3 | 0 | 0 | never | never | never |
| 91 | find | yes | 0 | 2 | 0 | 0 | never | never | never |
| 62 | report | yes | 0 | 2 | 0 | 0 | never | never | never |
| 19 | find | yes | 0 | 2 | 0 | 0 | never | never | never |
| 22 | config | yes | 0 | 1 | 0 | 0 | never | never | never |
| 44 | report | yes | 0 | 0 | 0 | 0 | never | never | never |

### Sessions started on watch row (the machine's default)

1 of them started in the week; for the others the first stretch is the first of the week, not of the session.

| Namer | Sessions | Moved | $ build-like | before the first compaction | after it, before the move | after the move (caught) | never moved | $ other work after the move | Moves whose next stretch was not build-row |
|---|---|---|---|---|---|---|---|---|---|
| labels | 8 | 4 | 3504 | 19 | 24 | 3453 | 7 | 2103 | 0 of 4 |
| haiku-dig | 8 | 4 | 3504 | 19 | 16 | 3461 | 7 | 2103 | 0 of 4 |
| haiku-sum | 8 | 5 | 3504 | 19 | 38 | 3446 | 0 | 2114 | 1 of 5 |

### The other road: weak-row sessions that turn to a build before their first compaction

Sessions started in the week on a weak row. A spell is build-like runs one after another (waiting between them does not break it). Moving in place writes the whole context on Fable once (an hour-cache write, $13.44 a million, less the read it replaces).

| Largest build spell before the first compaction | Sessions | $ build-like before the first compaction | Context at the spell's start, median | $ to move each in place, median | $ to move them all |
|---|---|---|---|---|---|
| none | 27 | 0 | 0k | 0.00 | 0.00 |
| under $1 | 3 | 1 | 257k | 3.42 | 9.24 |
| $3 to $5 | 1 | 6 | 154k | 2.05 | 2.05 |
| $5 or more | 2 | 12 | 284k | 3.78 | 6.83 |
| all | 33 | 19 | | | |

## Start kind read from the starting words

| Start row | Sessions | Compacted in the week | $ | $ build-like | Share |
|---|---|---|---|---|---|
| build | 95 | 81 | 14279 | 10732 | 75% |
| find | 8 | 5 | 181 | 108 | 60% |
| lead | 7 | 5 | 1606 | 641 | 40% |
| config | 7 | 2 | 902 | 559 | 62% |
| list | 2 | 1 | 33 | 11 | 35% |
| watch | 11 | 1 | 1077 | 14 | 1% |

### Sessions started on weak rows (find, lead, config, report, list)

21 of them started in the week; for the others the first stretch is the first of the week, not of the session.

| Namer | Sessions | Moved | $ build-like | before the first compaction | after it, before the move | after the move (caught) | never moved | $ other work after the move | Moves whose next stretch was not build-row |
|---|---|---|---|---|---|---|---|---|---|
| labels | 24 | 10 | 1319 | 71 | 75 | 1161 | 12 | 1117 | 3 of 10 |
| opus | 24 | 8 | 1319 | 71 | 96 | 1137 | 15 | 1068 | 2 of 8 |
| haiku-dig | 24 | 8 | 1319 | 71 | 88 | 1157 | 3 | 1102 | 3 of 8 |
| haiku-sum | 24 | 8 | 1319 | 71 | 1 | 1244 | 3 | 1207 | 3 of 8 |

What these sessions bill, the same tokens at 65% while on a weak row and in full once moved:

| Plan | $ billed | $ build-like done on a weak row | $ other work done on the build row |
|---|---|---|---|
| as the week ran, all on Fable | 2722 | 0 | 1403 |
| start rows, no move | 1769 | 1319 | 0 |
| start rows, move up at a compaction, named by labels | 2567 | 158 | 1117 |
| start rows, move up at a compaction, named by opus | 2541 | 182 | 1068 |
| start rows, move up at a compaction, named by haiku-dig | 2560 | 162 | 1102 |
| start rows, move up at a compaction, named by haiku-sum | 2627 | 75 | 1207 |

Each session (index in the money helper's session-index; text stays in the scratch):

| Session | Start row | Started in the week | Compactions | $ | $ build-like | before the first compaction | Moves at compaction (labels) | (Opus) | (Haiku digest) |
|---|---|---|---|---|---|---|---|---|---|
| 11 | lead | no | 69 | 1002 | 411 | 1 | 2 | 3 | 3 |
| 5 | config | no | 54 | 878 | 552 | 8 | 2 | 1 | 1 |
| 12 | lead | yes | 27 | 389 | 168 | 1 | 5 | 9 | 6 |
| 9 | lead | no | 5 | 109 | 36 | 0 | 3 | 3 | 4 |
| 27 | find | yes | 5 | 74 | 32 | 0 | 3 | 2 | 3 |
| 32 | lead | yes | 3 | 50 | 12 | 0 | never | never | 2 |
| 64 | find | yes | 4 | 49 | 44 | 11 | 1 | 1 | 1 |
| 50 | lead | yes | 2 | 39 | 0 | 0 | never | never | never |
| 123 | list | yes | 2 | 23 | 11 | 0 | 2 | 2 | 2 |
| 29 | config | yes | 1 | 19 | 6 | 6 | never | 1 | never |
| 128 | find | yes | 1 | 18 | 15 | 12 | 1 | never | never |
| 76 | find | yes | 1 | 14 | 8 | 8 | 1 | never | never |
| 57 | lead | yes | 0 | 12 | 8 | 8 | never | never | never |
| 92 | find | yes | 1 | 11 | 8 | 8 | 1 | never | never |
| 94 | list | yes | 0 | 10 | 0 | 0 | never | never | never |
| 71 | find | yes | 0 | 9 | 0 | 0 | never | never | never |
| 84 | lead | yes | 0 | 6 | 5 | 5 | never | never | never |
| 97 | find | yes | 0 | 4 | 0 | 0 | never | never | never |
| 91 | find | yes | 0 | 2 | 0 | 0 | never | never | never |
| 19 | config | yes | 0 | 2 | 0 | 0 | never | never | never |
| 24 | config | yes | 0 | 1 | 1 | 1 | never | never | never |
| 22 | config | yes | 0 | 1 | 0 | 0 | never | never | never |
| 44 | config | yes | 0 | 0 | 0 | 0 | never | never | never |
| 23 | config | yes | 0 | 0 | 0 | 0 | never | never | never |

### Sessions started on watch row (the machine's default)

10 of them started in the week; for the others the first stretch is the first of the week, not of the session.

| Namer | Sessions | Moved | $ build-like | before the first compaction | after it, before the move | after the move (caught) | never moved | $ other work after the move | Moves whose next stretch was not build-row |
|---|---|---|---|---|---|---|---|---|---|
| labels | 11 | 0 | 14 | 13 | 0 | 0 | 0 | 0 | 0 of 0 |
| haiku-dig | 11 | 0 | 14 | 13 | 0 | 0 | 0 | 0 | 0 of 0 |
| haiku-sum | 11 | 0 | 14 | 13 | 0 | 0 | 0 | 0 | 0 of 0 |

### The other road: weak-row sessions that turn to a build before their first compaction

Sessions started in the week on a weak row. A spell is build-like runs one after another (waiting between them does not break it). Moving in place writes the whole context on Fable once (an hour-cache write, $13.44 a million, less the read it replaces).

| Largest build spell before the first compaction | Sessions | $ build-like before the first compaction | Context at the spell's start, median | $ to move each in place, median | $ to move them all |
|---|---|---|---|---|---|
| none | 9 | 0 | 0k | 0.00 | 0.00 |
| under $1 | 4 | 1 | 257k | 3.42 | 9.94 |
| $1 to $3 | 1 | 1 | 54k | 0.73 | 0.73 |
| $3 to $5 | 2 | 14 | 154k | 2.05 | 2.78 |
| $5 or more | 5 | 45 | 57k | 0.76 | 3.78 |
| all | 21 | 62 | | | |

## The Move Itself

First call after each of 1814 compactions of the week: context 93k tokens at the median (87k to 103k at the quarters), of which 50k was read from cache.
Moved to Fable there in place of staying on Opus, that one call costs $0.94 more at the median ($0.82 to $1.01).
