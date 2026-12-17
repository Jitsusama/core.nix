# Where a line that carries the fields is not heard from: the units the
# machine runs its agents in, as they stand below the account's manager.
# An agent's command is fenced from where the count is kept, and a line
# it wrote to the journal must not get round that. The whole of a slice
# would be too much: the node, the key agents and the person's own
# terminals run in `agents.slice` beside pi's hosts, and a portal typed
# in a session's window stays in that window's scope, so each part names
# only what is the agents'. `persons` is the part of those that is the
# person's all the same: the busy work of their own terminal, which the
# sorter moves into the jobs slice.
#
# Each part is held by checks.nix to the file that says it, so a place
# renamed there fails here: the node's own list of its agents' units, the
# slice a push's walk waits its turn in, and the pause's word for the
# person's part. Known wrong: timed work of core's own that runs in the
# jobs slice, as the merge net's, is passed over with the agents'.
{
  agents = [
    {
      part = "agents.slice/pi-host-";
      said = ../../../mycelium/src/node/asker.rs;
    }
    {
      part = "agents.slice/mycelium-pi-";
      said = ../../../mycelium/src/node/asker.rs;
    }
    {
      part = "jobs.slice/";
      said = ../../../mycelium/src/node/asker.rs;
    }
    {
      part = "offload.slice/";
      said = ../../../mycelium/src/node/asker.rs;
    }
    {
      part = "shared.slice/";
      said = ../../slices/nixos.nix;
    }
  ];
  persons = [
    {
      part = "jobs.slice/jobs-awaited.slice/";
      said = ../../pineapple/src/pause/cgroup.rs;
    }
  ];
}
