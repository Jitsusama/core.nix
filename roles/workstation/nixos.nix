# A NixOS machine Joel writes code on: the TPM for his keys, a passkey in it
# for the web through linux-id, and the YubiKey to get them back, with the
# workstation role in every account, and the pieces only Linux needs: Rust
# linking with mold and sharing its compiles between worktrees through
# sccache, the account's SSH keys in the TPM, or on the YubiKey and the
# disk where there's none (account-keys), commits signed with them, virtual
# machines through libvirt and containers through Podman. Builds churn its
# disk, so Btrfs keeps room for its metadata, Nix collects its
# garbage before the disk fills, crashes keep only a few days of cores, and a
# guard in the machine and in every account takes what regenerates before the
# disk fills. What wears its disk is counted for three minutes each hour, by
# who dirtied the pages it writes (disk-dirtiers). A device that stops
# working, or a disk that reports a fault, is
# named to whoever is signed in. The ErgoDox's devices are open to Joel, so it
# can be flashed, and its keys and the laptop's are counted, never what's
# typed, to weigh the layout against what he presses. Each account keeps a watch on what its AI use costs, runs its
# heavy upkeep at night only while memory is to spare (night-shift), and its
# administrators, agents included, switch it without a password. The doors
# its relays lay into pi's agent fence are written as one file
# (pi-fence-doors).
{ nixosModules, homeModules }:
{
  imports = [
    nixosModules.account-keys
    nixosModules.base
    nixosModules.btrfs
    nixosModules.cargo
    nixosModules.coredump
    nixosModules.device-check
    nixosModules.disk-dirtiers
    nixosModules.disk-guard
    nixosModules.ergodox
    nixosModules.key-counts
    nixosModules.libvirt
    nixosModules.linux-id
    nixosModules.memory
    nixosModules.mycelium
    nixosModules.nix-daemon
    nixosModules.perf
    nixosModules.pi
    nixosModules.pi-fence-doors
    nixosModules.podman
    nixosModules.switch-system
    nixosModules.tpm
    nixosModules.yubikey
  ];
  home-manager.sharedModules = [
    homeModules.workstation
    homeModules.cargo
    homeModules.collector
    homeModules.disk-account
    homeModules.disk-guard
    homeModules.libvirt
    homeModules.night-shift
    homeModules.pnpm
    homeModules.podman
    homeModules.sccache
    homeModules.spend-watch
  ];
}
