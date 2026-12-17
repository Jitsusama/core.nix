# Shared

One bench in several files: how much memory the ledgers of a home's
shared hyphae hold in a node. A person's node keeps a ledger for each
hypha it shares, reads them all as it starts, and has every link look
at every one of them from then on. This lays a home's ledgers as one
was recorded, reads them as a start does, holds a stand-in link to
each worker while files change, and says what the process holds at
each step and at rest.

```sh
nix develop -c cargo bench --bench shared -- --links 35 --changes 2000
```

It prints a table, a line a step, in mebibytes: the memory resident
as Linux says it, the bytes in use as an allocator of the bench's own
counts them, and what lies between the two, which is the system
allocator's own cost and whatever was freed and not given back. The
second is what the code keeps; the third is what copying and letting
go leaves behind. Beside them stand the threads and the seconds since
the first step, by the clock and as the processor worked for every
thread. A change to how ledgers are kept, copied or let go says its
figures here before and after.

The system's allocator is asked through the environment, so one build
measures it as it comes and as it is told:

```sh
GLIBC_TUNABLES=glibc.malloc.arena_max=1 \
  nix develop -c cargo bench --bench shared
```

Another allocator is measured by loading it before the bench, which
asks the system's for every byte: the bench is built once without
being run, and the program `cargo` names is run with the library
ahead of it. The figure the command's own allocator is chosen by
(`src/main/keeps.rs`) was taken so, of nixpkgs' jemalloc 5.4.0 with
its thread that gives freed memory back told to run. It is that
library's under the bench, not the command's own under a node:

```sh
nix develop -c cargo bench --bench shared --no-run
LD_PRELOAD="$(nix build --no-link --print-out-paths \
  nixpkgs#jemalloc)/lib/libjemalloc.so" \
  MALLOC_CONF=background_thread:true \
  nix develop -c target/release/deps/shared-HASH --bench
```

What the command's own is built to keep of what a node frees
(`.cargo/config.toml`) was chosen the same way, that library told more
in the same word: `background_thread:true,narenas:2,dirty_decay_ms:1000`,
and each of the last two alone. The figures to read for it are the
rows while files change, not the row at rest.

- `main.rs`: what is asked, the steps and the table.
- `home.rs`: one home's shared hyphae as counts, a row a ledger.
- `shape.rs`: a row's counts by name, and another home's read from
  a file given with `--shape`.
- `laid.rs`: the ledgers laid from the shape through the node's own
  keep, by a process of its own, under made-up names.
- `links.rs`: the stand-in links: a look at every hypha, a changed
  file marked as sent, and the worker's word that it holds it.

## What It Leaves Out

The talk between a link's two ends, and with it every file read,
hashed, sent or taken: a stand-in link makes the calls a link makes
on a ledger and nothing else. The lines kept beside a ledger as it
is first read: each is laid whole. Every other part of a node:
sessions, messages, ties and holds. So its figure is the ledgers'
share of a node's memory, never the node's.
