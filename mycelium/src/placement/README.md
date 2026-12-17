# Where Work Goes, in Parts

What `../placement.rs` keeps apart from itself for its length:

- `asked.rs`: where work asked on a worker is held to.
- `disks.rs`: the taints a machine's disks lay on it, its home's as
  its disk guard bands it and its work disk's as it reads, with the
  lines a work disk is held to, what a disk filling costs, and the
  key a session's return tolerates for a work disk.
- `drawn.rs`: which machines a choice is drawn among: the order of
  those that qualify, a machine heard with room whose work disk is
  filling after every one whose isn't, and the best with those near
  it or the tightest to fill.
- `fill.rs`: which machines work fills, and the tightest of them fit
  to fill.
- `lends.rs`: the cores a machine lends to work, those it declares
  else those it shows, and those counted as taken there where a run
  that names cores is ranked: the cores of runs placed and not yet
  shown, and those it keeps for its sessions.
- `newest.rs`: how new each machine's kit is as work weighs it, which
  orders machines after what the work prefers and before headroom.
- `runs_alone.rs`: which machines take runs and no session, by
  what their own records say a session there would lack or by the
  key they declare it under, and that all that refuses on one is
  of that.
- `said.rs`: why work went to no machine, in the words whoever asked
  reads.
- `saturation.rs`: whether a machine's processors are saturated, as
  its own node judges them from one measure to the next.
- `taken.rs`: the cores taken on a machine and whether a run's are
  free there: on one that costs money, what it measures busy and
  what its runs waiting said, with none free once half are busy; on
  any other, the greater of what its runs said and what is busy.
- `unkept.rs`: kits newly heard, on their way into the file a node
  keeps them in.
