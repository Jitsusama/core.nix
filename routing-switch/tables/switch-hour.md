Prices: one-hour cache writes at twice fresh input. Dollars.

| From | Context | To | Switch cost | measured | in turns | Five prompts after it | Turn before | Turn after | Pays back after | Return read / wrote | Return, 5 prompts over staying | Round trip over staying |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Fable | 45,353 | (stay) | 0 | | | 0.22 | 0.046 | | | | five prompts 0.22, next five 0.23 | |
| Fable | 45,353 | Opus | 0.30 | 0.00 | 7 | 0.45 | 0.046 | 0.027 | 16 turns | 45,349 / 7,868 | +0.10 | +0.33 |
| Fable | 45,353 | Sonnet 5.5 | 0.11 | 0.00 | 2 | 0.17 | 0.046 | 0.010 | 3 turns | 45,351 / 7,848 | +0.10 | +0.05 |
| Fable | 45,353 | Haiku | 0.01 | 0.00 | 0 | 0.01 | 0.046 | 0.001 | 0 turns | 44,981 / 8,838 | +0.11 | -0.10 |
| Fable | 45,353 | Astra | 0.23 | 0.00 | 5 | 0.39 | 0.046 | 0.036 | 23 turns | 45,349 / 7,719 | +0.09 | +0.26 |
| Fable | 161,254 | (stay) | 0 | | | 0.41 | 0.065 | | | | five prompts 0.41, next five 0.43 | |
| Fable | 161,254 | Opus | 1.06 | 0.76 | 16 | 1.40 | 0.065 | 0.046 | 56 turns | 161,250 / 7,893 | +0.11 | +1.09 |
| Fable | 161,254 | Sonnet 5.5 | 0.40 | 0.29 | 6 | 0.53 | 0.065 | 0.017 | 8 turns | 161,252 / 7,885 | +0.11 | +0.22 |
| Fable | 161,254 | Haiku | 0.03 | 0.02 | 0 | 0.04 | 0.065 | 0.002 | 0 turns | 161,251 / 7,906 | +0.14 | -0.24 |
| Fable | 161,254 | Astra | 0.84 | 0.61 | 13 | 1.25 | 0.065 | 0.061 | 208 turns | 161,250 / 7,775 | +0.10 | +0.94 |
| Fable | 315,373 | (stay) | 0 | | | 0.67 | 0.091 | | | | five prompts 0.67, next five 0.68 | |
| Fable | 315,373 | Opus (1 failed calls); the harness compacted by its own rule during this run, so the return is not comparable | 2.07 | 1.77 | 23 | 2.67 | 0.091 | 0.072 | 109 turns | 315,369 / 8,005 |  |  |
| Fable | 315,373 | Sonnet 5.5 (1 failed calls); the harness compacted by its own rule during this run, so the return is not comparable | 0.77 | 0.66 | 9 | 1.00 | 0.091 | 0.027 | 12 turns | 315,371 / 7,877 |  |  |
| Fable | 315,373 | Haiku (2 failed calls); the harness compacted by its own rule during this run, so the return is not comparable | 0.05 | 0.04 | 1 | 0.07 | 0.091 | 0.003 | 1 turns | 44,981 / 10,974 |  |  |
| Fable | 315,373 | Astra: does not fit, pi compacts first (315,384 to 34,740) | 0.38 | 0.15 | 4 | 0.54 | 0.091 | 0.030 | not a like-for-like turn | 44,981 / 10,618 (old cache no use: the history changed) | | |
| Opus | 45,502 | (stay) | 0 | | | 0.15 | 0.027 | | | | five prompts 0.15, next five 0.16 | |
| Opus | 45,502 | Fable | 0.61 | 0.00 | 23 | 0.82 | 0.027 | 0.046 | never | 45,675 / 7,848 | +0.05 | +0.72 |
| Opus | 45,502 | Sonnet 5.5 | 0.11 | 0.00 | 4 | 0.17 | 0.027 | 0.010 | 7 turns | 45,677 / 7,778 | +0.05 | +0.06 |
| Opus | 45,502 | Haiku | 0.01 | 0.00 | 0 | 0.02 | 0.027 | 0.001 | 0 turns | 44,981 / 10,133 | +0.07 | -0.07 |
| Opus | 45,502 | Astra | 0.24 | 0.00 | 9 | 0.39 | 0.027 | 0.036 | never | 45,675 / 7,693 | +0.05 | +0.28 |
| Opus | 161,300 | (stay) | 0 | | | 0.35 | 0.046 | | | | five prompts 0.35, next five 0.36 | |
| Opus | 161,300 | Fable | 2.14 | 1.54 | 46 | 2.55 | 0.046 | 0.065 | never | 161,296 / 7,845 | +0.05 | +2.25 |
| Opus | 161,300 | Sonnet 5.5 | 0.40 | 0.29 | 9 | 0.52 | 0.046 | 0.017 | 14 turns | 161,298 / 7,865 | +0.05 | +0.22 |
| Opus | 161,300 | Haiku | 0.03 | 0.02 | 1 | 0.04 | 0.046 | 0.002 | 1 turns | 161,297 / 7,836 | +0.05 | -0.26 |
| Opus | 161,300 | Astra | 0.84 | 0.61 | 18 | 1.25 | 0.046 | 0.061 | never | 161,296 / 7,726 | +0.04 | +0.94 |
| Opus | 315,728 | (stay) | 0 | | | 0.61 | 0.072 | | | | five prompts 0.61, next five 0.62 | |
| Opus | 315,728 | Fable | 4.19 | 3.59 | 58 | 4.86 | 0.072 | 0.091 | never | 315,724 / 7,855 | +0.05 | +4.30 |
| Opus | 315,728 | Sonnet 5.5 | 0.78 | 0.66 | 11 | 1.00 | 0.072 | 0.027 | 17 turns | 315,726 / 8,048 | +0.05 | +0.45 |
| Opus | 315,728 | Haiku | 0.05 | 0.04 | 1 | 0.08 | 0.072 | 0.003 | 1 turns | 44,981 / 279,150 | +1.83 | +1.30 |
| Opus | 315,728 | Astra: does not fit, pi compacts first (315,833 to 34,882) | 0.38 | 0.15 | 5 | 0.54 | 0.072 | 0.030 | not a like-for-like turn | 44,981 / 10,773 (old cache no use: the history changed) | | |
