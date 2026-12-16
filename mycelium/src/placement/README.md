# Where Work Goes, in Parts

What `../placement.rs` keeps apart from itself for its length:

- `asked.rs`: where work asked on a worker is held to.
- `fill.rs`: which machines work fills, and the tightest of them fit
  to fill.
- `judgement.rs`: how one machine was judged for work, as the
  placements log keeps it.
- `lends.rs`: the cores a machine lends to work, those it declares
  else those it shows, and those counted as taken there where a run
  that names cores is ranked: the cores of runs placed and not yet
  shown, and those it keeps for its sessions.
- `newest.rs`: how new each machine's kit is as work weighs it, which
  orders machines after what the work prefers and before headroom.
- `said.rs`: why work went to no machine, in the words whoever asked
  reads.
- `saturation.rs`: whether a machine's processors are saturated, as
  its own node judges them from one measure to the next.
