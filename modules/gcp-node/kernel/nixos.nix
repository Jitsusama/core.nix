# The kernel a made machine boots (../nixos.nix says what the machine
# is), closed where agent code run as worker could reach it and nothing
# a session does needs it: what a sandbox's host closes, less what only
# such a host needs (KSM, the VMM's huge pages), and with ISXEG8's
# additions (e159f854).
#
# - io_uring is root's alone: unprivileged rings have the kernel's longest
#   run of local root bugs, and node and libuv fall back to threads.
# - userfaultfd is a privileged process's alone, since it holds a
#   kernel race open on purpose.
# - No process dumps core: systemd-coredump is off, every unit's core
#   limit is 0, the kernel's pattern is a path no file can be written
#   at, and a process that
#   changed its credentials to exec stays undumpable.
# - Kernel addresses, the kernel's log and unprivileged BPF are hidden
#   from worker.
# - The 32-bit system call entry is off, since no builder entry here
#   declares i686-linux and nothing here runs a 32-bit binary.
#
# User namespaces stay on: pi's fence runs bwrap in one. Freed memory is
# not zeroed (init_on_free): it made worker's compile of GNU hello on a
# 22-core room about 10% slower, over the 5% e159f854 allows.
{ lib, ... }:
{
  systemd.coredump.enable = false;
  systemd.settings.Manager.DefaultLimitCORE = "0:0";
  boot = {
    kernel.sysctl = {
      "kernel.io_uring_disabled" = 1;
      "kernel.io_uring_group" = -1;
      "vm.unprivileged_userfaultfd" = 0;
      "fs.suid_dumpable" = 0;
      # nixpkgs sets "core", a file in the dumping process's folder,
      # once systemd-coredump is off.
      "kernel.core_pattern" = lib.mkForce "/dev/null/core";
      "kernel.kptr_restrict" = 2;
      "kernel.dmesg_restrict" = 1;
      "kernel.unprivileged_bpf_disabled" = 1;
    };
    kernelParams = [ "ia32_emulation=0" ];
  };
}
