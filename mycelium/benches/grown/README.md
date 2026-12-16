# Grown

One bench in several files: a whole node held at thousands of live
cells, to find by a run what gives way first as a realm grows. It starts
the real `mycelium node` as its own process over a home of its own,
holds stand-in cells that are real to it and call no model, plays a
recorded day's traffic to them scaled to their number, and says each
part's time and memory beside the bound a person or a cell would feel.

```sh
nix develop -c cargo bench --bench grown -- \
  --cells 500,2000,15000 --hold 3600 --out grown.json
```

It prints a raw table, one line a measure, with `OVER` on each measure
past its bound, and then the count: the most cells it held with every
measure inside its bound, and the measure that failed first above it.
`--out` writes the same as JSON. A measure with no bound is a figure to
read, never a pass.

It needs room: a realm of 15,000 cells sends each of them every other's
presence as it opens, so run it on a cloud machine, never a laptop. The
home is laid under `--folder`, which must be a folder no other account
may write, since a node refuses a mesh that one may.

- `main.rs`: what is asked, and one size run from the home laid to the
  node stopped.
- `home.rs`: the home a node runs over, the node as a process, and what
  it holds read from `/proc`.
- `cells.rs`: the realm's cells: their presences, quests and the
  messages a node of that size finds as it starts.
- `day.rs`: a recorded day of the mesh as counts, and the traffic and
  presence changes played from it. `--day` takes another day's counts.
- `hearing.rs`: every cell's watch, and what each heard: how long a
  message took to reach the cells it was for, and how much the node
  sent.
- `views.rs`: the views a person reads and the asks a routed need, the
  launcher and the terminal make, asked each minute and timed.
- `bounds.rs`: a measure, its bound and where the bound is from, the
  table, the count and the result file.

## What It Leaves Out

Every run prints this list, since a count is only true of what was run:
links between machines, the worker socket, the harness's own work on
each message, need routing itself, receptors, shared quests, the
programs that draw the launcher, the map and the terminal, and parks,
wakes and starts. The words each of those asks of the node are timed
where they have any; the rest is still to add.
