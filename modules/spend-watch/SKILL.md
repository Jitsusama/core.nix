---
name: spend-watch
description: >
  What AI use has cost, from spend-watch's history: the bill where a feed
  gives one, pi's logs at list prices where not. Use when asked what
  something cost, where the money went, how spend compares with usual,
  how close a cap is, how each budget stands against its allowances, what's
  coming this week, which sessions, quests, models, agents or budgets cost
  most, or how much went on rebuilding context.
---

# spend-watch

spend-watch keeps a history of every dollar the account's AI use cost, by
hour, session, quest, model, agent, repo, machine and budget: the money a request
draws on, such as a proxy's cap, a team's token or a Claude plan. Its figures are the bill where a
feed gives one (a provider's warehouse, then its live meter), an estimate from
pi's logs times each model's learned ratio of bill to list where the bill
hasn't come ("about"), and pi's list prices where there's no bill at all.
Every report says which.

Prefer it to pricing pi's logs yourself: list prices run well above a
negotiated bill, and spend-watch has the bill.

## Asking

Reports answer whether the daemon runs or not: a period cut one way from
the daemon's last pass while it runs, everything else from the history. Add
`--json` for a machine to read, or `--format markdown` or `csv` to quote. A
JSON answer names its shape in `schema`, and a failure is said on stderr with
an exit that says why, which `spend-watch --help` lists.

```bash
spend-watch                                # the week at a glance
spend-watch report                         # the same
spend-watch report last week by quest      # a period, cut one way
spend-watch report today by session
spend-watch report this month by model
spend-watch report 30 days by agent
spend-watch report waste                   # context rebuilt, by cause
spend-watch report caps                    # caps and their changes
spend-watch report quests                  # spend beside status and PRs
spend-watch report outliers                # sessions costly per turn
spend-watch report forecast                # the week ahead, with ranges
spend-watch report this month by budget    # each budget's spend
spend-watch report this week by machine    # each machine's, this one's and others'
spend-watch budgets                        # each budget against its allowances
spend-watch budgets --session <id> --json  # and one session's, under its own
spend-watch findings                       # what holds now
```

Periods: today, yesterday, this week, last week, this month, last month, 30
days. Cuts: quest, model, agent, repo, session, tool, day, source, budget,
machine.

## Reading the Answers

- A figure reading "about" is estimated; a plain one is billed or at list
  prices, as the report's first line says.
- By agent, "pi sessions" is the person's own; an agent nobody types into
  is named with its kind, as "acp@team (swarm)" or "test-skeptic
  (council)". A council's or judge's reviewers count toward the session
  that asked for them and its quest, at the hours they worked; a swarm's
  agents toward the quest whose workspace they work in.
- A budget stands in its own unit: dollars against an allowance in
  dollars, or the share of a plan's window used, which is never turned
  into dollars. The whole across budgets is billed spend: what was metered
  and each plan's price, never its use. A budget marked undeclared was
  named in a log but not in the config; its spend still counts.
- A period cut one way comes from the watch's last pass while it runs,
  and says which pass. With no watch, a read of the history that takes
  longer than 4 seconds gives what the watch last wrote for that report,
  or nothing, and exits 75. With `--wait` that read has no deadline,
  though a writer holding the history past 10 seconds still ends it as
  busy. The watch's pass still answers first when there is one.
- A forecast's range is its 80% one, checked against the history by
  `spend-watch backtest`.
- A finding marked expected (`spend-watch findings <key> expect`) stays in
  the collection but never asks for the person again. Mark one only when
  the person says it was expected.
