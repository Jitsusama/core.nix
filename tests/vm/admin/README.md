# The Admin VM Tests

What a machine lets its administrators do and how it keeps itself in hand,
on machines booted in QEMU: switching and updating its system, tuning its
memory and its slices, asking before firmware is written, tracing niri,
stopping libvirt at once, putting a check's VM ahead of the builds beside
it, giving root only the builders it trusts, and restarting a wedged pi
host, keeping an agent's run inside its fence, and keeping a crash's core
from the account it crashed in. Each test's opening
comment says what it proves and what stands in for what a VM lacks.

Many entries because each test is a `.nix` with its `-vm-test.py` beside
it, found by the test's name, so every test is two entries and a folder of
their own would hold only that pair; tests with stand-ins of their own get
a folder.

| File                                             | Holds                                                            |
| ------------------------------------------------ | ---------------------------------------------------------------- |
| `core-alone.nix`, `-vm-test.py`                  | a machine of core's outputs alone running its node, a harness session, the agents daemon and the portal |
| `cores-kept-from-their-owner.nix`, `-vm-test.py` | a crash's core kept from its owner, a pi's or a node's removed six hours on |
| `fenced-runs.nix`, `-vm-test.py`                 | an agent's run reaching no socket, secret or home past its fence |
| `firmware-asks.nix`, `-vm-test.py`               | writing firmware asking an administrator, even at the seat       |
| `frozen-hold.nix`, `-vm-test.py`                 | a holder freezing its parked program where it stands, a wake running the same process on, and the program ending with its hold |
| `kswapd-wakes.nix`, `-vm-test.py`                | what kswapd was woken for, over a page, said from its own tracing instance |
| `libvirt.nix`, `-vm-test.py`                     | libvirt's daemon stopping at once while its udev thread waits    |
| `locked-node-recalls.nix`, `-vm-test.py`         | the locked node answering a recall by the reader pi hands it     |
| `locked-node-recalls-ask.mjs`                    | one ask of a socket that answers a line of JSON a line, as the portal asks the node: that test's, and `core-alone`'s of the agents daemon |
| `made-node.nix`, `-vm-test.py`                   | a machine a cloud provider makes, of core's outputs alone, booting to a running node and its lend |
| `made-node-metadata.py`                          | that test's stand-in for the VM's metadata server, keeping what the machine says back, and `carries-beside/`'s for each of its two |
| `memory-tune.nix`, `-vm-test.py`                 | nine memory settings and the root's commit interval set with no password; a busy account's new pipe whole |
| `memory-tune-pipes.py`                           | that test's stand-in account, holding pipes open and asking for one more |
| `named-acts.nix`, `-vm-test.py`                  | a node's account doing its machine's named acts as root, no more, and as itself those that say so |
| `named-acts-tries.sh`                            | that test's act that says it only reads, trying to write         |
| `named-acts-reaches.sh`                          | that test's act that reaches one host, trying for more           |
| `named-acts-writes.sh`                           | that test's act that writes one folder and says what it was told |
| `niri-off-cpu.nix`, `-vm-test.py`                | an account in wheel tracing its own niri, and nobody else        |
| `offload-lines.nix`, `-vm-test.py`               | root's Nix given only the builders nix-offload's lines trust     |
| `offload-lines-gcloud.sh`                        | that test's stand-in gcloud, saying what it lent                 |
| `older-holder.nix`, `-vm-test.py`                | a holder of mycelium's pinned older build running under this tree's node as mycelium says one does |
| `pi-conversations-come-back.nix`, `-vm-test.py`  | a pi host's conversations back after a kill -9 and a reboot      |
| `pi-conversations-come-back-ask.mjs`             | that test's request to a pi host's socket                        |
| `pi_conversations_read.py`                       | how that test's failures say what they read, each read quoted    |
| `pi-conversations-read-test.py`                  | that module's cases, run apart from any VM                       |
| `pi-hosts-recover.nix`, `-vm-test.py`            | a wedged pi host restarted, one always crashing left down        |
| `pi-hosts-recover-host.sh`                       | that test's stand-in node, ready and pinging as a host is        |
| `switch-lays-a-node-s-kit.nix`, `-vm-test.py`    | a session a running node holds finding a switch's tool           |
| `switch-outruns-home-manager.nix`, `-vm-test.py` | a switch starting what it stopped while an account's setup hangs |
| `switch-paces-a-running-node.nix`, `-vm-test.py` | a running node taking a switch's pace, and one set again after   |
| `switch-system.nix`, `-vm-test.py`               | an administrator switching to a system it has run, no password   |
| `switched_node.py`, `switched-node.nix`          | what the tests of a switch under a running node share            |
| `switched-node-test.py`                          | that module's cases, run apart from any VM                       |
| `work-slices.nix`, `-vm-test.py`                 | an administrator changing how the work slices share the machine  |
| `update-to-main.nix`, `-vm-test.py`              | a machine updating itself to its repository's main when asked    |
| `update-to-main-signer`                          | the stand-in key that test signs main with                       |
| `vm-first.nix`, `-vm-test.py`                    | a check's VM going ahead of the builds beside it                 |
| `vm-first-guest.py`                              | that test's stand-in VM, its threads as vm-first sees them       |
| `uid-range.nix`                                  | the build that test asks for a range of user ids with            |

- `carries-beside/`: a session on a made machine carrying itself to the made
  machine beside it, into that one's agent fence, while the machine that
  made both is shut down, and that machine, started again, hearing of it and
  giving the other the quest, with its stand-ins for the maker's provider,
  the session that asks it for the two machines, the program a launcher
  starts a session by, and pi.
- `joel-first/`: Joel's shell drawing on time while agents' work bursts, with
  its stand-in shell timing each frame and its stand-in work using what it
  holds over and over.
- `niri-off-cpu/`: a stand-in for niri's main thread, waiting and asleep as
  niri does.
- `slices/`: what the kernel gives each slice, from disk latency and memory
  floors to agents' work shared by quest and by tier (`default.nix`, with
  its foreground program timing how late it wakes), a disk named with a
  model shared by it (`measured-disk.nix`), what the kernel answers an
  account asking its own slices for idle cache (`asked-cache.nix`), each
  piece of agents' work held to a page cache of its own (`work-cache.nix`), and a
  pi host's busy command sent to jobs while a session beside it wakes on
  time, builds, jobs and agents braked through a call PipeWire hears, and
  agents' work held to one processor on battery (`hosts.nix`).
