Base sample: 210 moments of 95 sessions; the stretch before was mostly build 178, watch 12, lead 7, report 7, find 4, config 1, list 1. Extra: 40 moments whose stretch before or after was not mostly build-row work.

## Naming the stretch before the compaction

| Namer | Moments | Kind right | Row right | Move right | Says build-row | of those, stretch before was | of those, stretch after was | Build-row stretches it missed | $ a moment |
|---|---|---|---|---|---|---|---|---|---|
| Opus 5.5 at high, asked in the summary request (the model a weak row runs on) (base) | 210 | 174 of 210 (83%) | 177 of 210 (84%) | 185 of 210 (88%) | 175 | 164 of 175 (94%) | 152 of 170 (89%) | 14 of 178 (8%) | 0.9985 |
| Opus 5.5 at high, asked in the summary request (the model a weak row runs on) (extra) | 40 | 22 of 40 (55%) | 24 of 40 (60%) | 27 of 40 (68%) | 24 | 14 of 24 (58%) | 8 of 24 (33%) | 3 of 17 (18%) | 0.9985 |
| Fable 5.2 at high, asked the same way (the model these sessions ran on) (base) | 40 | 34 of 40 (85%) | 34 of 40 (85%) | 37 of 40 (92%) | 32 | 31 of 32 (97%) | 31 of 32 (97%) | 2 of 33 (6%) | 1.8833 |
| Haiku 5.5, given the same request (base) | 209 | 149 of 209 (71%) | 161 of 209 (77%) | 170 of 209 (81%) | 154 | 146 of 154 (95%) | 134 of 150 (89%) | 31 of 177 (18%) | 0.0227 |
| Haiku 5.5, given the same request (extra) | 40 | 18 of 40 (45%) | 20 of 40 (50%) | 28 of 40 (70%) | 15 | 10 of 15 (67%) | 5 of 15 (33%) | 7 of 17 (41%) | 0.0227 |
| Haiku 5.5, given a digest of the stretch (base) | 209 | 149 of 209 (71%) | 156 of 209 (75%) | 164 of 209 (78%) | 154 | 143 of 154 (93%) | 128 of 149 (86%) | 34 of 177 (19%) | 0.0009 |
| Haiku 5.5, given a digest of the stretch (extra) | 40 | 21 of 40 (52%) | 21 of 40 (52%) | 28 of 40 (70%) | 11 | 8 of 11 (73%) | 3 of 11 (27%) | 9 of 17 (53%) | 0.0009 |
| Haiku 5.5, given a digest of the stretch (every moment) | 1820 | 1051 of 1820 (58%) | 1096 of 1820 (60%) | 1161 of 1820 (64%) | 984 | 923 of 984 (94%) | 876 of 975 (90%) | 598 of 1521 (39%) | 0.0009 |
| Haiku 5.5, given the summary (base) | 209 | 138 of 209 (66%) | 147 of 209 (70%) | 157 of 209 (75%) | 149 | 137 of 149 (92%) | 126 of 144 (88%) | 40 of 177 (23%) | 0.0016 |
| Haiku 5.5, given the summary (extra) | 40 | 15 of 40 (38%) | 18 of 40 (45%) | 24 of 40 (60%) | 19 | 10 of 19 (53%) | 6 of 19 (32%) | 7 of 17 (41%) | 0.0016 |
| Haiku 5.5, given the summary (every moment) | 1820 | 1028 of 1820 (56%) | 1102 of 1820 (61%) | 1163 of 1820 (64%) | 1082 | 973 of 1082 (90%) | 967 of 1075 (90%) | 548 of 1521 (36%) | 0.0016 |

## Naming the work ahead, scored against the stretch after

| Namer | Moments | Kind right | Row right | Move right | Says build-row | of those, stretch before was | of those, stretch after was | Build-row stretches it missed | $ a moment |
|---|---|---|---|---|---|---|---|---|---|
| Opus 5.5 at high, asked what the work ahead will be (base) | 100 | 73 of 100 (73%) | 79 of 100 (79%) | 83 of 100 (83%) | 70 | 67 of 70 (96%) | 66 of 70 (94%) | 13 of 79 (16%) | 0.9324 |
| Haiku 5.5, same request, asked what the work ahead will be (base) | 202 | 130 of 202 (64%) | 141 of 202 (70%) | 152 of 202 (75%) | 131 | 124 of 131 (95%) | 121 of 131 (92%) | 40 of 161 (25%) | 0.0228 |
| Haiku 5.5, same request, asked what the work ahead will be (extra) | 40 | 18 of 40 (45%) | 17 of 40 (42%) | 23 of 40 (57%) | 20 | 10 of 20 (50%) | 8 of 20 (40%) | 5 of 13 (38%) | 0.0228 |

## Where each namer and the labels part (base sample, stretch before: label row -> named row)

- Opus 5.5 at high, asked in the summary request (the model a weak row runs on): build -> watch 6, build -> find 5, watch -> build 3, find -> build 3, report -> build 3, report -> lead 3, build -> lead 2, watch -> lead 2
- Fable 5.2 at high, asked the same way (the model these sessions ran on): config -> watch 1, watch -> list 1, watch -> lead 1, build -> report 1, build -> watch 1, find -> build 1
- Haiku 5.5, given the same request: build -> watch 15, build -> find 14, find -> build 3, report -> lead 3, watch -> lead 2, watch -> build 2, report -> build 2, config -> find 1
- Haiku 5.5, given a digest of the stretch: build -> watch 14, build -> find 13, build -> lead 7, report -> build 5, watch -> build 3, watch -> lead 2, lead -> build 2, config -> watch 1
- Haiku 5.5, given the summary: build -> watch 35, lead -> watch 4, find -> build 4, watch -> build 3, build -> find 3, lead -> build 2, report -> watch 2, report -> lead 2

## Do the namers agree with each other (base sample, on the move)

- opus-full and fable-full: same move 38 of 40 (95%), same kind 38 of 40 (95%)
- opus-full and haiku-full: same move 181 of 209 (87%), same kind 170 of 209 (81%)
- opus-full and haiku-dig: same move 171 of 209 (82%), same kind 165 of 209 (79%)
- opus-full and haiku-sum: same move 162 of 209 (78%), same kind 145 of 209 (69%)

## If moves down were allowed

Every session of the week, from its first compaction on. Both ways: at each compaction a session goes to the build row when build or study is named, to a weak row when find, lead, chore, report or list is named, and stays when watch is named. Up only: the first build or study is the last move. Dollars of build-like work are counted by the row the session is on while it is done.

| Namer | Both ways: moves up | moves down | Moves down whose next stretch was mostly build-row | Sessions with 3 moves or more | Most moves in one session | $ build-like done on a weak row, both ways | the same, up only from where the first naming puts it |
|---|---|---|---|---|---|---|---|
| the week's labels (a namer that is always right) | 90 | 89 | 58 | 10 | 40 | 774 | 108 |
| Haiku, digest | 189 | 187 | 147 | 13 | 109 | 2621 | 137 |
| Haiku, summary | 36 | 37 | 20 | 7 | 14 | 448 | 17 |

## A move down, where it would be named (base sample)

| Namer | Names a weak row | of those, stretch after was mostly build-row |
|---|---|---|
| Opus 5.5 at high, asked in the summary request (the model a weak row runs on) | 19 | 5 of 19 (26%) |
| Fable 5.2 at high, asked the same way (the model these sessions ran on) | 3 | 1 of 3 (33%) |
| Haiku 5.5, given the same request | 30 | 14 of 30 (47%) |
| Haiku 5.5, given a digest of the stretch | 30 | 18 of 30 (60%) |
| Haiku 5.5, given the summary | 9 | 4 of 9 (44%) |
