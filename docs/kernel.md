# The Kernel

Joel's NixOS machines run a kernel core.nix builds itself: kernel.org's stable
series as nixpkgs pins it, compiled with Clang and ThinLTO for each machine's
own CPU, with the BORE scheduler and a handful of settings chosen for a
development laptop that must never feel slow. [Decision 0006][decision] says
why it's built here rather than taken from a distribution.

Everything about it is in [`modules/kernel/`][module]:

| File           | What it holds                                                        |
| -------------- | -------------------------------------------------------------------- |
| `package.nix`  | the kernel: its series, compiler, CPU, profile, patch and strictness |
| `settings.nix` | the Kconfig settings, each with the intent behind it                 |
| `nixos.nix`    | the NixOS module, with the `jitsusama.kernel` options                |

`flake.nix` offers the module as `nixosModules.kernel`, and the kernel for any
x86-64 machine as `packages.x86_64-linux.kernel`.

## What It Is

- **The series:** 7.3, at 7.3.11, the release `package.nix` names in
  `stable`. nixpkgs's 7.3 package builds it, and `stable` applies only
  while nixpkgs's release is older, so a newer point release reaches the
  machines before nixpkgs takes it. 7.3 holds every fix the XPS 14 took
  onto 7.2 ahead of it, which [the hardware guide][hw] lists, so the laptop
  carries 23 fewer patches than it did on 7.2.
- **The compiler:** Clang 22, linked with LLD, which link-time optimization
  needs. Not nixpkgs's default LLVM 21: its LLD, compiled with GCC 16 as
  nixpkgs compiles it, writes objects the kernel's objtool rejects.
- **The CPU:** whichever one the machine's [hardware][hw] names in
  `jitsusama.kernel.cpu`, as Clang's `-march` names it: `pantherlake` for the
  XPS 14, `znver2` for a Zen 2 laptop. So each machine gets a kernel of its own,
  scheduled and tuned for its cores. Without one, the kernel runs on any x86-64
  machine, as upstream builds it.
- **The profile:** whichever AutoFDO profile the machine recorded of the
  kernel at work, in `jitsusama.kernel.profile`. Clang uses it to lay out and
  inline the code the machine actually runs. [Profiling It](#profiling-it)
  says how to record one.

### The Patches

BORE is fetched from its author at a fixed commit with its hash, so it can be
traced to where it came from and can't change underneath the build. The others
are fixes written here or sent upstream, kept until the kernel has its own:

| Patch                     | What it does                   | From               |
| ------------------------- | ------------------------------ | ------------------ |
| `bore.patch`              | the BORE scheduler             | [BORE's author][1] |
| `irq-resend-nested.patch` | no bad IRQ trap on resume      | written here       |
| `edp-sdp-caps.patch`      | a single eDP modeset at boot   | written here       |
| `iwlwifi-txq-entries-kvzalloc.patch` | a join that survives fragmented memory | written here |
| `vb2-dma-sg-orders.patch` | a camera that opens in fragmented memory | written here |
| `hibernate-progress.patch` | a hibernation's image read, on screen | written here |
| `virtio-gpu-panic-outside-panic.patch` | that bar drawn safely in a VM | written here |
| `sched-delayed-run-delay.patch` | no sleep counted as a wait | [sent upstream][4] |
| `btrfs-nocow-small-folios.patch` | a journal that writes what it touched | written here |

BORE is a small change to the kernel's own EEVDF scheduler: it favours tasks
that run in short bursts, such as the compositor, terminal and editor, over
ones that run flat out, such as a build. Its author releases it for every
stable series, and CachyOS has made it its default.

nixpkgs's own two patches, applied to every kernel it builds, are kept.

The IRQ fix is for interrupts that run in their parent's thread. When one
arrives while it's disabled, enabling it resends it by retriggering its
parent. An SDCA codec's interrupt, as on the XPS 14, nests in its SoundWire
master's, which is itself a nested thread with no handler of its own, so after
a resume the resend ran `handle_bad_irq()` and logged "unexpected IRQ trap".
The patch climbs to the first parent that has a handler, and does nothing when
none has, as the kernel already does for a nested interrupt with no parent.
The patch file is the diff to send upstream.

The eDP fix is for the screen going dark twice as the graphics driver starts.
The driver commits a display state while it loads, before anything has asked
the panel what it supports, and the console's first commit comes after. A
panel that can vary its refresh rate takes the Adaptive-Sync SDP, but the
driver only learns so in its detect hook, so the first state leaves the SDP
out and the console's puts it in. The driver can't change that without a full
modeset, which on the XPS 14's panel powers it off for its half-second power
cycle and costs about 1.1 s, and the card isn't ready for the desktop until it
ends. The patch reads the SDP caps when the panel is first set up, beside the
compression caps read there already, so the console's commit matches and
keeps the mode. One modeset is left: the firmware drives the panel at 8 bits
with Display Stream Compression, and the driver forces a modeset over any
firmware state that uses it, a FIXME it keeps until it can read that state
back.

A Wi-Fi fix written here is the kernel's own since 7.3.6, so it's no
longer carried. It was for networkd not knowing which network a card joined.
wpa_supplicant joins through its own authentication and association steps
rather than the kernel's connect command, and for that kind of join the
kernel only records the network's name at the end of the function that
finishes it, after passing the access point's country to the regulatory
code. That part returns early when the access point names no country, so
the name was never recorded, and networkd couldn't match a saved network's
file on it, or tell it had moved to another network and needed a new
address. The patch recorded the name first. Most access points name their
country, but hostapd doesn't unless it's told to. Upstream took it as
[577f690ce5dc][3], which reached the stable series in 7.3.6.
`wifi-names-a-network-without-a-country` reads core's kernel's source,
with its patches, to hold it there for each machine that builds core's
kernel. The two Apple laptops build kernels of their own, which it doesn't
read, and a machine whose own patches change `net/wireless/sme.c` would
need it read against its kernel too.

The Wi-Fi fix still carried is for a card that couldn't join an access point
while memory was fragmented. Intel's driver adds a send queue as it joins,
and it allocated that queue's bookkeeping, one entry for each of its
slots, as a single block of 64 to 128 KiB. The kernel doesn't try hard
for blocks that large, so under a build's memory pressure the block
wasn't there, the queue failed ("Tx queue alloc failed") and the join
timed out: a laptop roaming between access points on 14 November with a
third of its 64 GB free lost half a second and fell back to another radio. Only
the processor reads those entries, so the patch lets them come from
scattered pages when no single block is free. The rings the card itself
reads are left as they were; the IOMMU already lets them be scattered.
Neither 7.3.11 nor mainline changes it.

The camera fix is for a built-in camera that took 40 seconds to open
while memory was fragmented. Its capture buffers come from videobuf2's
scattered allocator, which fills each buffer from the largest blocks it
can get. For every piece it started again from the largest block size
that fit and stepped down one size at a time. Every size from 4 MiB down
to 64 KiB that failed paid for compaction and reclaim first; larger ones
fail at once, since the allocator keeps no block that large, and smaller
ones were retried until they came. So with no large blocks free, each
piece paid for every size again: on 23 November, under a load of 99, four
16.9 MB buffers took 40 seconds in one call. Of 15 seconds sampled, 12
were system time, with compaction in the stacks. The buffer needn't be
contiguous, so the patch never asks again for a size that has failed,
starts no larger than the allocator's largest block, and asks for any
block larger than a page without retrying, as the IOMMU's own allocator
does: such a block still pays one round of reclaim and compaction, but
no more. A buffer still gets single pages when
nothing larger is free. The XPS 14's checks read the patched source for
each of the patch's lines, each once and where it sits, since no test can
fragment memory on cue to run them.
Neither 7.3.11 nor mainline changes it.

The hibernation fix is for a hibernated machine that showed nothing while it
read its image back. The kernel freezes every process before it reads the
image, Plymouth included, so the boot screen held its last frame for the
whole read, the longer the more memory was in use. The patch has the panic
screen's drawing, which needs no process and writes straight into each
screen's buffer, fill a bar as `kernel/power/swap.c` counts the image's
pages. It draws nothing until told the bar's size and place through the
`drm` module's parameters, which the boot screen sets as the read starts
(`modules/plymouth/nixos.nix`), since its own pictures say where its empty
track goes, under the words saying the machine is restoring.

Drawing through the panic screen's hooks while the machine runs asks more of
a driver than a panic does, where nothing is freed and every other processor
has stopped. virtio-gpu, the virtual machines' screen, didn't hold up: its
panic flush wrote one object past what it had allocated and added to its
command queue without the queue's lock. The second patch gives that object
room and takes the lock when no panic is in progress. The laptops' own
drivers write the pixels straight into the screen's memory, with nothing
allocated or queued.

The scheduler fix is for waits that never happened. Since 6.12 a task that
sleeps can stay on its processor's queue for a while, marked as delayed,
rather than leave it at once. When the kernel moves such a task to another
processor, it marks it as queued from that moment, and the wakeup that
follows doesn't mark it again, so the whole sleep since the move is added to
the task's wait for a processor, the second field of its `schedstat`. On 26
November a thread sleeping a second at a time booked 982 ms of wait on one
sleep that took 1000 ms, after moving from processor 8 to 12. Slack's main
threads, read every 20 ms, booked waits of 217 to 758 ms while every read
saw them asleep. lag-watch and call-under-load both read that field, and
cadence reads them, so their worst waits showed spikes that weren't there.
The patch stops a delayed task being marked as queued; its wakeup still
marks it. Neither 7.3.11 nor mainline has it yet. It closes only the move:
of 23 such sleeps counted as waits over 20 minutes, 9 came with no move
between reads, which some other path marks. The fair scheduler's own
count, `wait_sum` in the thread's `sched` file, grew by at most 2 ms on
every one of them. It counts sleeps of its own, though: the time a sleeper
stays queued before it leaves, which over 30 s put Chrome's drawing thread
at 310 ms against run_delay's 125. Each counts every real wait, so
lag-watch takes the lesser of what the two grew by. call-under-load still
reads the schedstat's alone, so the 9 the patch leaves stay in its waits.

The Btrfs fix is for a journal that wrote 450 bytes to the drive for each
byte of message it was given. Since 7.x Btrfs keeps a file's cache in folios
of up to 256 KiB, and a write through a shared mapping dirties the whole
folio it lands in, where a plain `write()` dirties only the blocks it wrote.
journald appends each entry through such a mapping, at a couple of dozen
scattered spots, and its appends, read in order, are what read-ahead builds
the large folios from. The kernel writes a file's dirty folios out every 30
seconds, so each half minute rewrote most of each live journal file: over
two hours on 17 December 2026 a laptop's journal wrote 4.39 GiB for 9.8 MiB
of messages, a tenth of everything its drive was written. In a virtual
machine on 7.3.4 a 40 MiB journal taking six entries a second wrote 46 GiB a
day, 83% of its cache in folios of 64 KiB or more; with the patch it wrote
3.9, every folio 4 KiB. The patch keeps a file Btrfs never copies on write,
as journald marks its own, in 4 KiB folios, and leaves every other file as
it was. Such a file pays in bulk speed: one of 1 GiB read cold in order 29%
slower and was rewritten through the cache at a third of the speed, with
warm reads unchanged, which is why the patch stops at these files. A
copy-on-write file written through a mapping still pays for its large
folios, 234 KiB a store against 10 on 6.12, wherever something has read it
in order first. 7.3.11 doesn't change it. What the journal's mapped writes
cost on any filesystem, large folios aside, is systemd's
[issue 40262][5]. Capping the journal's files at 8 MiB
(`SystemMaxFileSize`) took a third more off, 4.6 GiB a day to 3.2, and was
left out for what it costs a reader: `journalctl` pays for each line it
prints once for every journal file, so a program's last 20 lines took 90 ms
over 47 files and 602 over the 512 the cap makes, and its last 3000 lines
3.7 seconds and 35. A cap also needs `SystemMaxFiles` raised with it, or
journald keeps 100 files and the journal holds days fewer.

7.3.2 to 7.3.3 gave a false W^X warning at boot, with a stack trace, on a
processor that needs the mitigation for Indirect Target Selection, while the
kernel wrote its ITS trampolines into text that was still writable. Upstream's
fix, carried here until then, reached 7.3.4, which says it in one quiet line.

### The Settings

[`settings.nix`][settings] sets each option on top of nixpkgs's common
configuration, and its own setting wins where the two differ. In short:

| Intent                            | Settings                            |
| --------------------------------- | ----------------------------------- |
| favour short bursts of work       | `SCHED_BORE`                        |
| preempt the kernel anywhere       | `PREEMPT`, not `PREEMPT_LAZY`       |
| tick at 1000 Hz, or not at all    | `HZ_1000`, `NO_HZ_FULL`             |
| optimize across the whole kernel  | `LTO_CLANG_THIN`                    |
| be ready to be profiled           | `AUTOFDO_CLANG`                     |
| huge pages for every program      | `TRANSPARENT_HUGEPAGE_ALWAYS`       |
| no Rust, which LTO and BTF forbid | `RUST` and the options that need it |
| build in what every boot loads    | AES-NI, vfat, the firewall's set    |
| decompress modules quickly        | `MODULE_COMPRESS_ZSTD`, not xz      |
| no allocation profiler            | `MEM_ALLOC_PROFILING` off           |
| check every indirect call         | `CFI`, permissive for now           |
| reboot after a panic              | `PANIC_TIMEOUT` of 10 s             |
| a panic screen in the theme       | `DRM_PANIC_*_COLOR` from its roles  |

nixpkgs gives huge pages only to programs that ask for them, with
`TRANSPARENT_HUGEPAGE_MADVISE`, and the ones that would gain most no longer
ask: Go's runtime and the allocator rustc uses. Giving them to every program
saves address lookups across a build. Waiting for memory to be compacted into
huge pages stays reserved for programs that ask, so nothing else stalls for
it. Omarchy runs the same.

nixpkgs builds in memory allocation profiling and starts it at boot, so the
kernel counts every allocation by the line that made it, for
`/proc/allocinfo`. On the XPS 14 its own tables held 210 MiB: 129.5 MB of
page extensions and 91.1 MB of slab object vectors. Over four interleaved
rounds of stress-ng, turned off at run time, fork ran 0.2 to 12.9% faster
per CPU second, about 3% in the middle, and dentry churn about 2%. Turning
it off at boot, with `sysctl.vm.mem_profiling=never`, frees the page
extensions but still leaves a tag slot in every slab object's vector, so
it comes out of the build. A leak hunt can build it back in.

A corrupted function pointer can send an indirect call anywhere that IBT
accepts as a landing pad. kCFI checks each indirect call against the type
of function it meant to reach, and on a processor with IBT the kernel
rewrites those checks into FineIBT as it boots, which costs less. It starts
permissive, with `CFI_PERMISSIVE`, so a driver built outside the kernel
that breaks the rule logs a warning rather than stopping the machine. It
turns strict after a week of boots with no warning. Module signing stays
unforced, since the build's throwaway key can't sign the drivers built
outside it, such as the cameras'.

A panic otherwise waits forever, and on the XPS 14 [both crashes][crashes]
froze it until the power button was held. Ten seconds later the record is
already in pstore, so rebooting loses nothing.

The ten seconds before it show the panic's log, drawn by the kernel over
whatever was on the screen. It's in the theme's text on its background, the
colours of the account the machine signs in, as the console and the boot
wear them, rather than the kernel's white on black. The kernel takes its
colours only as it's built, so changing the theme builds the kernel again.
A machine with no such account keeps the kernel's.

Preemption stays switchable at boot, with `preempt=`, because nixpkgs keeps
`PREEMPT_DYNAMIC` on. The rest of what a developer needs is already in
nixpkgs's configuration: KVM, user namespaces and overlayfs for containers,
BTF, BPF, sched_ext, kprobes, uprobes and ftrace for tracing, PSI for
systemd-oomd, and multi-gen LRU for memory, which the memory module turns
off at boot and a trial can turn on.

### Built In or a Module

A module costs a load at every boot that uses it: something runs modprobe,
which decompresses and links it, and whatever needs it waits. Built in, it's
there from the start, but its start-up runs on one CPU before `/init`, used or
not, and it can't be reloaded. Its code runs as fast either way: module code
sits on 2 MiB pages too, and instruction page walks cost 0.10 to 0.43% of the
XPS 14's cycles for all its code together, under fio on btrfs over dm-crypt.

So a module is built in here when every boot loads it, it loads no firmware,
and nobody needs to reload it. Measured on the XPS 14:

- **AES-NI's ciphers, built in.** As a module, `aesni_intel` isn't in the
  initrd, so the encrypted disk opened on the generic XTS code and kept it
  until the next boot. Through dm-crypt over a zero device, that read 7.2 to
  9.0 GB/s per CPU, against 18.1 to 22.3 GB/s for AES-NI's own XTS. Reading
  the disk in 1 MiB blocks, the generic code took a fifth of the kernel's
  cycles.
- **vfat and its two code pages, built in.** Mounting the EFI system
  partition took 0.19 to 2.03 s over four boots, and 5 to 44 ms with the
  modules already loaded. Everything after `local-fs.target` waits for it.
- **The firewall's netfilter set, built in.** `nf_tables`, conntrack,
  `nft_ct` and the fib lookups the reverse-path filter makes. On iptables,
  the firewall took 0.8 to 3.5 s at boot loading its set as its rules asked,
  and 0.4 s to reload with it loaded. On nftables, its first start on a
  running machine loaded these five modules and took 117 ms, against 82 ms
  with them loaded. The network waits for it.
- **iptables' matches, modules.** Nothing at boot loads them now the
  firewall, libvirt and Podman are on nftables. What still speaks iptables,
  such as k3s's network policies, loads them through `nft_compat`.
- **btrfs, dm-crypt and NVMe, modules.** They load in the initrd while the
  disk's PIN is typed, so the boot doesn't wait for them, and btrfs's 116 ms
  start-up, raid6's benchmark included, would only delay the PIN prompt.
  Built in, ThinLTO could inline across them and the kernel, but btrfs took
  at most a quarter of the kernel's cycles, under random writes, so the gain
  is too small to measure.
- **KVM, a module.** Loading `kvm_intel` takes 80 ms. Built in, every boot
  would wait for it before `/init`, and it couldn't be reloaded with other
  parameters.
- **Drivers that load firmware, modules.** The GPU, Wi-Fi, sound, camera and
  Bluetooth drivers. Built in, they'd ask for firmware before the root
  filesystem holds it, and a stuck device couldn't be reset by reloading.
- **What's loaded on demand, modules.** Overlayfs, FUSE, TUN, vhost, bridges,
  WireGuard and other filesystems. Built in, every boot pays their start-up:
  xfs's alone took 235 ms.

Modules are compressed with zstd rather than nixpkgs's xz. Loading xfs's
9.8 MB took 288 to 314 ms from xz, 236 to 255 ms from zstd and 232 to 242 ms
uncompressed. Decompressing all 288 modules a boot loads took about 1 s from
xz and 0.3 s from zstd, for 16.3 MB against 11.9 MB.

## Around It

The kernel module also turns on `intel_iommu=on`, so every device's DMA is
translated, where Intel's firmware opt-in translates only the Thunderbolt
ports. Six more modules tune the running kernel. The workstation role brings
in the first four, and the graphical role the last two:

- **[`btrfs`][btrfs]:** the kernel gives nearly empty chunks back once
  unallocated space runs short, so metadata always has room to grow and a
  write never fails while space is free. An administrator can have the root
  filesystem commit every one, two or five minutes rather than thirty
  seconds, with no password, to measure what that saves the disk.
- **[`memory`][memory]:** swap to zstd-compressed RAM, kill a runaway process
  before the machine thrashes, and write to disk steadily rather than in
  stalls, so a linking build never freezes the desktop. An account's pipes
  keep their whole size up to 65,536 of them, where the kernel allows 1,024.
  A service says in the journal what kswapd was woken for when it is more
  than a page, and by which program, which only root can read.
- **[`nix-daemon`][nix-daemon]:** builds run at the idle policy in a slice
  of their own, at a tenth of the weight of the user's programs, so they
  give a core up the moment anything else there wakes, systemd-oomd stops one
  that starves the machine of memory, and the daemon collects garbage before
  a build fills the disk.
- **[`perf`][perf]:** perf itself, and the settings that let Joel profile his
  own programs, kernel included, without root.
- **[`slices`][slices]:** the compositor and sound get ten times anyone
  else's share of the CPU, and a floor of memory a build can't reclaim; the
  work pi and terminals start, virtual machines and containers run behind
  what Joel uses; a call's audio may run in real time; and the work's disk
  writes give way while a save of his waits on the disk.
- **[`shaper`][shaper]:** the network in the same order: CAKE on every link
  with a default route, a little under the rate the connection takes, found
  as it goes, so the queue is here and sorted rather than in the modem;
  names, calls and what Joel uses go ahead of the work he started, both
  ways. Work that can't wait is put first by touching its quest's id, or
  its unit's name (a scope or service, never a slice), in
  `$XDG_RUNTIME_DIR/shaper/first/`, as `mkdir -p
  $XDG_RUNTIME_DIR/shaper/first && touch
  $XDG_RUNTIME_DIR/shaper/first/QEST-20261116-2LNVLS`: its upload then goes
  as what Joel uses does, ahead of offload and agents, while the file was
  touched within two hours of now, either way, and until it goes. Traffic
  that marks itself as background stays background, and the journal says
  what's put first whenever that changes.

## How It's Checked

Two things catch a kernel that has drifted from what it says:

- **Strict configuration.** `package.nix` sets `ignoreConfigErrors = false`,
  so building the configuration fails when nixpkgs or `settings.nix` names an
  option this kernel doesn't offer, rather than dropping it silently.
- **The `kernel-settings-hold` check.** Kconfig also drops a setting whose
  dependencies aren't met, without complaint. The check builds the finished
  configuration and confirms every setting in `settings.nix` is in it. A
  setting marked `option` may instead be missing altogether, when the kernel
  stops offering it.

Building the configuration applies the patches, so a patch that no longer
applies fails the check too. It takes minutes, which is why the checks run it
rather than building the kernel, which takes far longer. The CPU doesn't change the
configuration, so one check covers every machine.

## Building It

```bash
nix build .#packages.x86_64-linux.kernel
```

That's the kernel for any x86-64 machine. A machine's own, for its CPU, is the
one its configuration builds, from the machine repository:

```bash
nix build .#nixosConfigurations.<machine>.config.boot.kernelPackages.kernel
```

Either builds every module nixpkgs's configuration enables, so expect it to
take an hour or so on a laptop.

## Profiling It

The kernel is always built ready to be profiled, so a machine can record what
its kernel does in a day's work and have the next build optimized for it, with
Clang's AutoFDO. It needs a CPU that records the branches it takes: Intel's
last-branch records, which Panther Lake keeps on every core, or AMD's, from Zen
3 on. A Zen 2 machine can't, so it builds without a profile.

Record while the machine does its usual work, a build included. `-c` samples
one branch in every 500009, the period the kernel's own guide suggests:

```bash
sudo perf record -e BR_INST_RETIRED.NEAR_TAKEN:k -a -N -b -c 500009 \
  -o kernel.data -- sleep 1800
```

Turn the samples into a profile against the running kernel's `vmlinux`, with
the LLVM that built it:

```bash
dev=$(nix build --no-link --print-out-paths \
  .#nixosConfigurations.<machine>.config.boot.kernelPackages.kernel.dev)
nix shell nixpkgs#llvmPackages_22.llvm --command llvm-profgen --kernel \
  --binary="$dev/vmlinux" --perfdata=kernel.data --output=kernel.afdo
```

Commit `kernel.afdo` beside the machine's configuration and set
`jitsusama.kernel.profile = ./kernel.afdo;`. Clang matches a profile to code
by function and line, so an older profile still helps after a point release,
if less; record a new one after moving to a new series.

## Changing It

- **A setting:** add it to `settings.nix` with a comment saying why. Mark it
  `option` only when some kernels won't offer it, and say which.
- **A patch:** add it to `package.nix`, fetched from its author at a commit,
  with a comment saying what it adds. It has to earn its place: a clear
  purpose, a maintainer who releases it for every stable series, and other
  distributions shipping it.
- **A fix written here:** put it beside `package.nix` as a patch whose header
  says what it fixes and why, so the file can go upstream as it is, and drop
  it once the kernel has its own.
- **A newer point release:** set `stable` in `package.nix` to its version
  and the tarball's hash, from kernel.org's `sha256sums.asc`, converted with
  `nix hash convert --hash-algo sha256`. The configuration check applies
  every patch to it.
- **A machine's CPU:** set `jitsusama.kernel.cpu` in its hardware module, to a
  name from `clang --print-supported-cpus`.
- **A patch one model needs:** add it to that model's `boot.kernelPatches`,
  under the same bar; [the hardware guide][hw] has one.
- **A new series:** change `linux_7_3` in `package.nix` to the new series,
  or set `stable` to it as for a point release while nixpkgs has no package
  for it, as 7.3 was built from 7.2's until November 2026. nixpkgs
  removes a series once it reaches its end of life, and the input update
  that takes that removal moves `package.nix` on. Point BORE at its patch
  for that series, and update the hash and this document. The
  configuration check fails until the patch applies and every setting
  holds. `tests/vm/admin/slices/asked-cache.nix` and
  `tests/vm/sound/summarizer-room.nix`, which ask nixpkgs's build of the
  series what it answers an account's and root's asks for idle cache,
  follow the series by themselves, through `tests/lib/kernel-series.nix`.
  While nixpkgs has no package for it those two checks fail to evaluate,
  so `changed-checks` names them as no longer evaluating and builds
  nothing, until the series they stand on meanwhile is named in that
  file's `behind`, under the series built; `nix eval` of either check's
  `drvPath` says what to name. It moves on with the input update
  that brings the package.

## What's Left Out, and Why

- **`-O3`.** Upstream removed the option in 2022 ([a6036a41bffb][2]), and asks
  anyone bringing it back for a benchmark and disassembly showing a kernel
  loop that gains from it. Nobody has, and built here with Clang it tripped
  the kernel's own `FORTIFY_SOURCE` checks.
- **`-march=native`.** It ties the build to whichever machine runs it, so the
  same configuration builds different kernels. Naming the CPU builds the same
  kernel everywhere.
- **Rust.** The kernel can't build Rust with LTO while it keeps BTF type
  information, and BTF is what sched_ext schedulers and BPF tools read. No
  driver these machines use is written in Rust. Rust programs are unaffected.
- **Propeller.** It reorders the code within each function from a second
  profile, taken of a kernel AutoFDO already optimized. Its profile tool,
  Google's `create_llvm_prof`, isn't in nixpkgs, and AutoFDO should prove its
  worth on the XPS 14 first.
- **Turning off CPU mitigations.** The speed isn't worth the exposure.
- **An I/O scheduler.** NVMe runs without one. On the XPS 14, BFQ cut a
  desktop read's p99 from 3 ms to 0.15 ms behind a build's I/O, but lost up
  to nine tenths of the disk's throughput when uncontended; mq-deadline and
  Kyber changed nothing. `io.cost` needs no scheduler either, but needs a
  model of the disk, and the one it guesses is out by an order of
  magnitude, so a machine can give it one measured on its own disk, and the
  [`slices`][slices] module then shares the disk by each slice's weight. A
  machine that gives none keeps an `io.latency` target on the account's
  user.slice, which holds a build back while a synced write waits out the
  drive's cache. Inside the account none is set: on 10 November targets on
  Joel's slices beside the agents' held his own reads back.
  On the XPS 14's disk, which has no DRAM of its own, targets on Joel's
  slices won on 24 October: an app's worst synced save beside heavy writes
  took 55 to 170 ms under them, and 76 to 492 ms under every `io.cost`
  setting tried. Those targets are gone since, so the choice there is now
  `io.cost` against no order inside the account, on a measured model with
  a qos of 10 ms at the 95th percentile both ways, from 50 to 150% of it.
- **Building in every module a boot loads.** See
  [Built In or a Module](#built-in-or-a-module): only the ones the boot waits
  for earn it.
- **4096-byte sectors on an encrypted disk.** The XPS 14's disk was
  formatted with 512-byte sectors, so a 4 KiB read is eight XTS operations.
  Through dm-crypt over a zero device, 4096-byte sectors gave 9 to 20% more
  random 4 KiB operations a second, but from 820,000 to 1,050,000 already,
  two and a half to three times what the disk itself does. Not worth
  re-encrypting a disk for; free to choose when formatting one.
- **The TEO idle governor.** nixpkgs doesn't build it, and nothing measured
  here says menu, the one it builds, chooses idle states badly.
- **A sched_ext scheduler.** The kernel can load one, but the two meant for
  interactive use, scx_lavd and scx_bpfland, both lost to BORE's EEVDF on the
  XPS 14. With a kernel build on every core, another app's wakeups waited
  221 us at the 99th percentile under EEVDF, 3,409 us under scx_lavd and
  226 us under scx_bpfland, which made the compositor and sound wait 674 us
  against 106 us. The build took 158.8 s, against 164.8 s and 167.5 s. Idle
  terminal scopes, from the [`slices`][slices] module, did better than
  either: 68 us.

[decision]: decisions/0006-build-the-kernel-here.md
[module]: ../modules/kernel/
[settings]: ../modules/kernel/settings.nix
[btrfs]: ../modules/btrfs/nixos.nix
[memory]: ../modules/memory/nixos.nix
[nix-daemon]: ../modules/nix-daemon/nixos.nix
[perf]: ../modules/perf/nixos.nix
[shaper]: ../modules/shaper/nixos.nix
[slices]: ../modules/slices/nixos.nix
[hw]: hardware.md
[crashes]: hardware.md#the-two-crashes
[1]: https://github.com/firelzrd/bore-scheduler
[2]: https://git.kernel.org/torvalds/c/a6036a41bffb
[3]: https://git.kernel.org/torvalds/c/577f690ce5dc
[4]: https://lore.kernel.org/all/20261024042753.2276779-1-albin_yang@163.com/
[5]: https://github.com/systemd/systemd/issues/40262
