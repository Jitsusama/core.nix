# The check of the kernel a made machine boots, which checks.nix
# gathers with every other folder's; its opening comment says what
# each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared.node) config;
  sysctl = config.boot.kernel.sysctl;
  closed = {
    "kernel.io_uring_disabled" = 1;
    "kernel.io_uring_group" = -1;
    "vm.unprivileged_userfaultfd" = 0;
    "fs.suid_dumpable" = 0;
    "kernel.kptr_restrict" = 2;
    "kernel.dmesg_restrict" = 1;
    "kernel.unprivileged_bpf_disabled" = 1;
  };
in
onLinux {
  # The machine boots its kernel closed: no unprivileged io_uring,
  # userfaultfd or BPF, no core dumped by systemd or the kernel, kernel
  # addresses and log hidden, and no 32-bit entry.
  a-made-machine-boots-its-kernel-closed =
    holds "a-made-machine-boots-its-kernel-closed"
      "A machine given gcp-node boots its kernel open where it must be closed, so code a session runs as worker could reach io_uring, userfaultfd, BPF, a core dump, the kernel's addresses or log, or the 32-bit entry."
      (
        lib.all (key: (sysctl.${key} or null) == closed.${key}) (lib.attrNames closed)
        && !config.systemd.coredump.enable
        && (config.systemd.settings.Manager.DefaultLimitCORE or null) == "0:0"
        && lib.hasPrefix "/dev/null/" (toString (sysctl."kernel.core_pattern" or ""))
        && lib.elem "ia32_emulation=0" config.boot.kernelParams
      );
}
