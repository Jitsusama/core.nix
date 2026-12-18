# The admin VM tests' checks, which checks.nix gathers with every other
# folder's; README.md beside this says what each test proves.
{
  self,
  onLinux,
  vmHostPkgs,
  ...
}:
let
  pkgs = vmHostPkgs;
in
onLinux {
  # Whether libvirt's daemon stops in time shows only with the daemon
  # running and its threads short of CPU, as at a busy shutdown.
  vm-libvirt-stops-quickly = import ./libvirt.nix { inherit self pkgs; };
  # Whether the kernel took a slice's disk latency shows only with the
  # account's manager starting it on a real drive.
  vm-apps-come-first = import ./slices { inherit self pkgs; };
  # Whether the kernel shares a disk by its model shows only with the
  # system's systemd handing io.cost a real drive's queue.
  vm-a-measured-disk-shares-by-its-model = import ./slices/measured-disk.nix {
    inherit self pkgs;
  };
  # Whether the kernel takes an account's own ask of a slice for idle
  # cache, and what it answers, shows only with real cgroups handed down
  # to the account's manager.
  vm-an-account-asks-its-slices-for-cache = import ./slices/asked-cache.nix {
    inherit self pkgs;
  };
  # Whether the account may write a ceiling for each piece of agents'
  # work, what the kernel keeps a piece to at it, and whether a stopped or
  # killed sorter's unit lifts them show only with real cgroups handed
  # down to the account's manager.
  vm-a-piece-of-work-holds-its-own-cache = import ./slices/work-cache.nix {
    inherit self pkgs;
  };
  # Whether a host's runaway leaves the sessions beside it shows only with
  # the account's real slices, its sorter and the kernel's OOM scores; and
  # whether a call brakes builds, jobs and agents, each to the share the
  # machine gives it, only with PipeWire hearing one.
  # A failure's subtest says which.
  vm-a-pis-busy-work-goes-to-jobs = import ./slices/hosts.nix { inherit self pkgs; };
  # Whether the shell draws on time while work bursts for memory shows only
  # with the kernel reclaiming and swapping across the account's real slices.
  vm-joel-comes-first = import ./joel-first { inherit self pkgs; };
  # Whether a check's VM goes ahead of the builds shows only with a build
  # user's process in the daemon's own cgroup and the service's real rights.
  vm-checks-go-first = import ./vm-first.nix { inherit self pkgs; };
  # Whether polkit lets an account switch the machine shows only with
  # polkit, systemd and a system to switch to.
  vm-admins-switch-unasked = import ./switch-system.nix { inherit self pkgs; };
  # Whether a switch starts again what it stopped while an account's setup
  # hangs shows only with systemd, a real switch and home-manager.
  vm-a-switch-outruns-home-manager = import ./switch-outruns-home-manager.nix {
    inherit self pkgs;
  };
  # What the two tests of a switch under a running node share, apart from
  # any VM. Named without vm- so the machine queue doesn't take these
  # milliseconds for a VM test.
  switched-node-does-what-it-says =
    let
      python = pkgs.python3.withPackages (python: [ python.pytest ]);
    in
    pkgs.runCommandLocal "switched-node-does-what-it-says" { } ''
      cp ${./switched_node.py} switched_node.py
      cp ${./switched-node-test.py} switched-node-test.py
      PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
        -p no:cacheprovider --import-mode=importlib --quiet switched-node-test.py
      touch $out
    '';
  # Whether a switch's pace reaches a running node shows only with a real
  # switch, home-manager's links and the node's own reads together.
  vm-a-switch-paces-a-running-node = import ./switch-paces-a-running-node.nix {
    inherit self pkgs;
  };
  # Whether a switch's kit reaches a session a running node holds shows
  # only with a real switch, the links NixOS lays of an account's packages
  # and the node's own walk of them together.
  vm-a-switch-lays-a-node-s-kit = import ./switch-lays-a-node-s-kit.nix {
    inherit self pkgs;
  };
  # Whether the locked node answers a recall by the reader pi hands it
  # shows only with the unit's own words, that node and the reader's run.
  vm-the-locked-node-recalls-by-pi-s-reader = import ./locked-node-recalls.nix {
    inherit self pkgs;
  };
  # Whether a machine written from core's outputs alone runs the node, the
  # harness, the portal, the agents daemon and a sprout shows only with
  # the account's own systemd starting each from what core gives.
  vm-a-machine-of-core-alone-runs-the-mycelium = import ./core-alone.nix { inherit self pkgs; };
  # Whether a machine a cloud provider makes starts its node shows only
  # with tmpfiles, the node's account's manager at boot, this core's
  # mycelium given the start's own words and a metadata server to ask.
  vm-a-made-machine-starts-its-node = import ./made-node.nix { inherit self pkgs; };
  # Whether a made machine's session carries itself to the made machine
  # beside it, into that one's agent fence, with their maker stopped,
  # and whether that maker hears of it once it is back, shows only with
  # machines of two accounts, where a session asks at the worker socket
  # and runs through a launcher, and with three nodes linked over sshd,
  # one of them shut down and started again on the book it kept.
  vm-a-made-machines-session-carries-itself-beside-while-its-maker-is-stopped =
    import ./carries-beside
      { inherit self pkgs; };
  # Whether a machine updates itself to signed main, and goes back when it
  # isn't whole, shows only with systemd, a real switch and Nix building.
  vm-updates-itself-to-signed-main = import ./update-to-main.nix {
    inherit self pkgs;
  };
  # Whether a holder of an older build runs as mycelium says under this
  # tree's node shows only with two accounts, where a node names a
  # hold's next start, and with that build beside this tree's, which
  # nix builds from its pin.
  vm-an-older-holder-runs-under-this-node = import ./older-holder.nix { inherit self pkgs; };
  # Whether an agent's run reaches nothing its fence keeps out shows only
  # with a live user bus, runtime folder and the kernel's Landlock.
  vm-a-fenced-run-stays-fenced = import ./fenced-runs.nix { inherit self pkgs; };
  # Whether a holder freezes its parked program and a wake runs it on
  # shows only with a user manager that delegates a scope and a kernel
  # that stops a control group's processes.
  vm-a-parked-program-is-frozen-and-thawed = import ./frozen-hold.nix { inherit self pkgs; };
  # Whether polkit lets an administrator tune the work slices shows only
  # with polkit and systemd.
  vm-admins-tune-the-work-slices = import ./work-slices.nix { inherit self pkgs; };
  # Whether polkit lets a node's account start the units of the acts its
  # machine names, as root, and no other shows only with polkit and systemd.
  # So does what an act that reaches a host is joined to and sees, which
  # takes a kernel's namespaces and a network.
  vm-a-node-does-only-its-machine-s-named-acts = import ./named-acts.nix { inherit self pkgs; };
  # Whether polkit lets an administrator tune the kernel's memory, and
  # only to the values listed, shows only with polkit, systemd and a kernel.
  # So does what a new pipe holds for an account busy with two thousand,
  # and a mount taking the interval the btrfs module's unit remounts it with.
  vm-admins-tune-memory = import ./memory-tune.nix { inherit self pkgs; };
  # Whether root with no capability can hold a tracing instance, and
  # whether a wake for more than a page reaches the journal, shows only
  # with a kernel's tracefs and its kswapd.
  vm-memory-says-what-kswapd-woke-for = import ./kswapd-wakes.nix { inherit self pkgs; };
  # Whether a focused window's memory comes back from swap, and nobody
  # else's, shows only with polkit, systemd, swap and a kernel to hint.
  vm-a-focused-window-reads-its-swap-back = import ./swap-in.nix { inherit self pkgs; };
  # Whether polkit asks an administrator before firmware is written, even
  # of the seat's session, shows only with polkit, logind and fwupd's rules.
  vm-firmware-asks-an-administrator = import ./firmware-asks.nix { inherit self pkgs; };
  # Whether a niri's kernel stacks are traced for its account and nobody
  # else shows only with polkit, bpftrace and a kernel to trace.
  vm-niri-is-traced-by-its-own = import ./niri-off-cpu.nix { inherit self pkgs; };
  # Whether root is given only the builders nix-offload's lines trust,
  # in files the lender's account can't write, shows only with systemd
  # running the service as its own account; and whether root's unit, shut
  # in as it is, still brings back what a lent builder holds, only with
  # a real ssh, a real daemon and the unit's own fence.
  vm-root-builds-only-where-it-trusts = import ./offload-lines.nix { inherit self pkgs; };
  # Whether a pi host's unit restarts a wedged host, and leaves one that
  # keeps crashing down, shows only with the account's own systemd running it.
  vm-a-wedged-pi-starts-again = import ./pi-hosts-recover.nix { inherit self pkgs; };
  # Whether a crash's core stays from its owner, and a node's goes six hours
  # on, shows only with systemd-coredump, the journal and tmpfiles there.
  vm-cores-kept-from-their-owner = import ./cores-kept-from-their-owner.nix {
    inherit self pkgs;
  };
  # What the pi host test's failures say they read from the machine, apart
  # from any VM. Named without vm- so the machine queue doesn't take these
  # milliseconds for a VM test.
  pi-conversations-read-says-what-it-read =
    let
      python = pkgs.python3.withPackages (python: [ python.pytest ]);
    in
    pkgs.runCommandLocal "pi-conversations-read-says-what-it-read" { } ''
      cp ${./pi_conversations_read.py} pi_conversations_read.py
      cp ${./pi-conversations-read-test.py} pi-conversations-read-test.py
      PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
        -p no:cacheprovider --import-mode=importlib --quiet pi-conversations-read-test.py
      touch $out
    '';
  # Whether a pi host gives back what it held after a kill -9 and a reboot
  # shows only with the account's own systemd starting it, and a boot.
  vm-pi-conversations-come-back =
    let
      hostedPi = import ../../../modules/pi/hosted-pi.nix { inherit pkgs; };
    in
    import ./pi-conversations-come-back.nix {
      inherit self pkgs hostedPi;
      packageDir = "${hostedPi}/lib/node_modules/pi-monorepo";
    };
}
