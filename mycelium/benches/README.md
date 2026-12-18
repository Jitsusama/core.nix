# Benches

How fast the node is, each bench a program of its own that prints what
it measured. They run on the machine at hand, so a figure is only as
quiet as that machine was; each prints its load beside it.

- `grown/`: how a whole node holds up as its realm grows to thousands
  of live cells: the real node run as its own process, stand-in cells
  that call no model, a recorded day's traffic scaled to them, and each
  part's time and memory beside its bound, ending in a count of the
  most cells held with every part inside its bound. `--a-machine`
  spreads the realm over workers' nodes linked to the person's.

```sh
nix develop -c cargo bench --bench grown -- --cells 500,2000 --hold 3600 --out grown.json
```

- `heard.rs`: how long a post takes from being written into the mesh's
  folders, as a pi session writes one, to being heard by a watch on the
  node's socket. `--across` writes the posts on a second machine's
  folders, linked with the node's over a pipe, to time a link's own
  part.

```sh
nix develop -c cargo bench --bench heard -- --watches 100 --rate 200 --seconds 10
```

- `many.rs`: how `networks` and `cells` hold up at thousands of cells:
  each view's wall time and peak memory, the whole command run against
  a stand-in node serving a made-up mycelium, sized as live records are.

```sh
nix develop -c cargo bench --bench many -- --cells 1000,3000,10000
```

- `presences.rs`: what one session's presence rewritten costs the node,
  as every link watching the store is told of it and reads presence
  again: the reads of one round between them, median and slowest, over
  a store of many sessions and a node of many links.

```sh
nix develop -c cargo bench --bench presences -- --presences 200 --links 22
```

- `shared/`: how much memory the ledgers of a home's shared hyphae
  hold: a recorded home's ledgers laid by their counts, read as a
  start reads them, and looked at by a stand-in link to each worker
  while files change; the memory resident and the bytes in use at
  each step and at rest.

```sh
nix develop -c cargo bench --bench shared -- --links 35 --changes 2000
```

- `unanswered.rs`: how the node's view of what waits on the mesh holds
  up at thousands of cells: how long each of two hours' messages takes
  to judge as it comes, the slowest one, and how long the `unanswered`
  records take to make from it, with the memory it held.

```sh
nix develop -c cargo bench --bench unanswered -- --cells 1000,10000
```

- `watched.rs`: what a watch of sessions sends when a launcher opens
  after a while shut, at thousands of cells: the bytes of the changes it
  held back and how long finding them takes for one watch and for many,
  said whole and asked deep on each session's presence; then a list of
  a few fields of every session, each cut down from its bytes.

```sh
nix develop -c cargo bench --bench watched -- --cells 1000,10000 --watchers 1,50
```
