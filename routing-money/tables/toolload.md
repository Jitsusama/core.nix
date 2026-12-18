# What a Changed Tool List Costs

Turns that follow a change of the tool list (a tool loaded or put down) with no compaction and no change of model between, from the session logs. Whole: the turn wrote over half of its context to the cache. Dollars: the tokens written beyond what the context grew by, at 2 times input.

| Days | Idle before the turn | Turns | Whole | Share | Sessions with one | Sessions with a whole one | $ in the whole ones | $ in the rest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 10 to 15 Dec | under 5 minutes | 277 | 15 | 5% | 44 | 7 | 32 | 0 |
| 10 to 15 Dec | 5 to 60 minutes | 33 | 31 | 94% | 22 | 21 | 73 | 0 |
| 10 to 15 Dec | over an hour | 11 | 11 | 100% | 8 | 8 | 32 | 0 |
| 16 Dec | under 5 minutes | 277 | 21 | 8% | 89 | 19 | 54 | 1 |
| 16 Dec | 5 to 60 minutes | 72 | 22 | 31% | 36 | 18 | 60 | 0 |
| 16 Dec | over an hour | 33 | 21 | 64% | 21 | 14 | 52 | 0 |
| 17 Dec | under 5 minutes | 446 | 22 | 5% | 92 | 13 | 52 | 0 |
| 17 Dec | 5 to 60 minutes | 153 | 3 | 2% | 51 | 2 | 10 | 0 |
| 17 Dec | over an hour | 63 | 34 | 54% | 44 | 26 | 80 | 0 |
| 10 to 16 Dec, the week | under 5 minutes | 554 | 36 | 6% | 115 | 23 | 86 | 1 |
| 10 to 16 Dec, the week | 5 to 60 minutes | 105 | 53 | 50% | 45 | 30 | 133 | 0 |
| 10 to 16 Dec, the week | over an hour | 44 | 32 | 73% | 24 | 19 | 84 | 0 |
| 10 to 17 Dec | under 5 minutes | 1,000 | 58 | 6% | 169 | 32 | 138 | 1 |
| 10 to 17 Dec | 5 to 60 minutes | 258 | 56 | 22% | 80 | 31 | 143 | 0 |
| 10 to 17 Dec | over an hour | 107 | 66 | 62% | 57 | 42 | 164 | 0 |

## With the Cache Alive (Idle under Five Minutes), 10 to 17 December

| Which turns | Turns | Whole | Share | Sessions | Sessions with a whole one | $ in the whole ones |
| --- | --- | --- | --- | --- | --- | --- |
| all | 1,000 | 58 | 6% | 169 | 32 | 138 |
| directly after a tool_search call | 517 | 19 | 4% | 150 | 9 | 43 |
| directly after a skill read | 92 | 9 | 10% | 72 | 9 | 12 |
| after neither (the harness changed the list) | 391 | 30 | 8% | 92 | 20 | 84 |
| tools only added | 860 | 35 | 4% | 165 | 17 | 76 |
| a tool both taken away and added again (its text changed) | 140 | 23 | 16% | 68 | 19 | 62 |
| the session's log opens with a mesh message before its system message | 44 | 8 | 18% | 7 | 6 | 19 |
| the session's log opens with its system message | 956 | 50 | 5% | 162 | 26 | 119 |

A whole one: context a median 222,840 tokens, $2.30 each. Sessions read: 190, of which 7 open with a mesh message.
The five sessions with the most whole ones: 9 of 59, 8 of 28, 6 of 31, 3 of 15, 2 of 24.
