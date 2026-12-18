---
name: mycelium
description: >
  What the mycelium is doing: every session and machine as cells, and the
  networks they share, read from the node. Use when asked what the agents,
  sessions, swarm, teams, hyphae or machines are doing, what needs Joel,
  what's stuck, where the work is, what a network or a session is up to,
  which machine is busy, or which sessions cost most today.
---

# The Mycelium

The mycelium is a realm's sessions and machines, each a cell, and the
networks they share. A cell joins a network by carrying its shape: a
session joins the networks of the work it does, and the machines share a
network of their own. The node on each machine keeps it, and every view
draws the same model: the launcher, the map page, the command line and
you. So answer from the node, never from memory or a guess.

## Reading It

Both commands read the realm in `MYCELIUM_REALM`; `--realm` names another.
Add `-o json` for JSON lines: networks first, then cells.

```sh
mycelium networks -o json --counts # every network and its counts, no cells
mycelium cells --standing needs-you,stuck -o json  # only the cells standing so
mycelium networks -o json          # every network, then every cell
mycelium networks grow -o json     # one network, by name, short name or title words
mycelium cells -o json             # every session worst first, then the machines
mycelium cells NAME -o json        # one cell, by name or title words, and its networks
```

A network line has `name`, `short` (what a person types), `title` and
`title_by`, `shape` (`ties`, `orchestration`, `project`, `repository`,
`tree`, `files`, `group`, `machines` or `outside`), `within` (the
network it branched from), `glyph` (the shape an orchestration is drawn
by, such as `hexagon`, or null), `lead` and `lead_by`, `cells`,
`machines`, and `counts`: how many of its sessions stand as each of
`needs-you`, `stuck`, `moving`, `quiet`, `dormant` and `unreachable`.
Every network says a `title`, and `title_by` says where it came from:
`given` is one somebody gave it; `quests`, `repository` and `name` are
the node's own reckoning, from the hyphae its sessions work on, from its
repository or from its name. `lead` is the address of the session that
leads it, and `lead_by` says how: `named` so, or `standing` in it
longest. A network that holds no session says neither. A session cell has
`name` (its address), `title`, `standing` (one of those six), `doing`,
`asks` (what it asks the person, in its own words), `repo`, `machine`,
`quest`, `networks`, `leads` (the networks it leads) and `usage`:
`cost_today` in US dollars at list prices, `context` as `{used, limit}`, `turns_today`
and `last_turn`. A machine cell has `state` (such as `ready`), `busy` (a
percentage from 0 to 100 of the last ten seconds some task waited on a
processor; past 50 is busy) and `runs` (how many sessions it runs).

A realm can hold thousands of cells, far more JSON than belongs in your
context. Ask for the part you need, so the rest is never sent: `--counts`
gives the networks alone, and `--standing` only the cells standing so; no
lines from it means nothing stands so, not that the read failed.
Start from those, summarize with `jq` before reading, and read the whole
output only for one network or one cell:

```sh
# What needs the person, and what's stuck.
mycelium cells --standing needs-you,stuck -o json |
  jq -c '{title, standing, asks, doing, machine}'
# The ten networks with the most sessions moving, counts only.
mycelium networks -o json --counts |
  jq -sc 'sort_by(-.counts.moving) | .[:10] | map({short, title, shape, counts})'
```

## Answering

Answer in words, short, worst first, the way the person would scan it:

1. What needs him: each cell standing `needs-you`, by its title, with what
   it `asks` (or, without one, what it's `doing`). Say plainly when
   nothing does.
2. What's stuck, the same way.
3. Where the work is: the networks with the most `moving` sessions, each
   by its name as said below. The busiest has thickened into what the
   mycelium's pages call a cord.
4. Only when asked or unusual: dormant and unreachable counts, quiet
   networks, a machine that's off or busy past 50.

Asked what's costing most, name the few sessions with the highest
`usage.cost_today`, in dollars, with the networks they work in. It is each
session's own count at the list price of every call, which can run well
over the bill: say "at list prices" with any figure, and never give one as
the bill. A session can join several networks, so a sum by network counts
it more than once: say so if you give one. For what was billed, and for
spend over days or weeks, or by model or budget, the spend-watch skill is
the source: its reports say which of its figures are the bill, which an
estimate where the bill hasn't come, as for today, and which list prices
where it has no bill.

A few lines answer "what's it doing?"; one network or one cell gets a few
more. Name a network by its `title` where `title_by` is `given`, or where
its `shape` is `ties`, whose reckoned title is the only name it has. Name
any other network by its `short` name: a reckoned title there is what
most of its sessions work on now, which may not be what the network is
for. Name cells by title, never by a bare address or a hypha id unless
asked. Never paste the JSON; count and summarize it. Say the time you read
it, since it moves.

## What You Don't Do

Use only `mycelium networks` and `mycelium cells`, which only read. Never
run `send`, `steer`, `start`, `holds` or `carry` to answer a question:
they act on sessions and machines, and some act as the person.
