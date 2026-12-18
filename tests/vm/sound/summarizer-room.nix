# The machine making the call summarizer's room out of its idle cache,
# as root, for an administrator's program that connects to its socket
# (modules/call-transcripts/nixos.nix; the making is modules/dictation's
# room.rs, proven on stand-in kernels). What only a real kernel and a
# real socket show: that root's unit, with the rights it is left, may
# ask the tree's root for cache at all; that the cache of a group under
# a floor stays while the rest is given; that nothing is asked where no
# floor leaves enough; that a round is followed by none for ten
# minutes; that the asking ends when whoever asked hangs up; that an
# account outside the administrators can't ask; and that the unit
# finds and reads, in the kernel's own files, how long what a user
# touches has waited for memory. A VM can't run the
# model, so a folder of one file as large stands in for it, which the
# tests make on the machine's own disk, with no block written: the
# making reads only its size. The tests are summarizer-room-vm-test.py,
# which pytest runs inside the driver.
{ self, pkgs }:
let
  # The series modules/kernel's kernel is of, as nixpkgs builds it: what
  # an ask of the tree's root gives is that kernel's answer.
  kernel = import ../../lib/kernel-series.nix pkgs;
  # The model's size: with the gibibyte a room has to spare, well over
  # half of the machine's memory, so a machine full of cache is short of
  # the room by more than two asks and of the model by more than one.
  model = 1536 * 1024 * 1024;
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "summarizer-room";

  nodes.machine = {
    imports = [
      self.nixosModules.memory
      self.nixosModules.call-transcripts
    ];
    # The memory module has the kernel rank pages by its older lists,
    # which the making counts idle cache by.
    boot.kernelPackages = kernel.kernelPackages;
    jitsusama.call-transcripts.summarizerDevice = "CPU";
    # Where the tests make the stand-in (summarizer-room-vm-test.py's MODEL).
    jitsusama.call-transcripts.summarizerModel = "/var/lib/stand-in-model";
    # The tests fill the machine's memory with cache and then have its
    # room made, so a making begins here with any memory free: what
    # holds one back under a least is modules/dictation's cases', and
    # that root's unit is told the figure is call-transcripts' check's.
    jitsusama.call-transcripts.summarizerLeastFree = 0;
    # And all the idle cache is counted on, as before the machine named
    # a share of it: the tests size their cache to the room, and the
    # share's turn back is those cases' and that check's the same way.
    jitsusama.call-transcripts.summarizerIdleCounted = 100;
    # And no load is held to a cover, whose figure is the XPS 14's
    # model's and more than this machine's memory: its turn back is
    # those cases' too, and that both programs are told it that
    # check's.
    jitsusama.call-transcripts.summarizerLoadCovered = 0;
    # And its asks are held to a wait of what a user touches that no
    # round here comes to, a million seconds: this machine fills its
    # memory with cache to have a room to make, so whatever alice runs
    # may wait for it, and an asking ended for that is those cases' as
    # well. Not 0, which minds no count: held to a most, root's unit
    # makes no ask where it can't read every user's count on a real
    # kernel with the rights it's left.
    jitsusama.call-transcripts.summarizerMostWaited = 1000000000000;
    # And alice has a count to read: the tests ask as her through su,
    # which starts no user manager, so hers is kept running (linger,
    # below) and runs one program, which systemd puts in her
    # app.slice, where the kernel then keeps how long it has waited.
    systemd.user.services.touched = {
      description = "A program alice has open";
      wantedBy = [ "default.target" ];
      serviceConfig.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
    };
    virtualisation.memorySize = 4096;
    # Room for the files whose cache fills the machine's memory.
    virtualisation.diskSize = 8192;
    users.users.alice = {
      isNormalUser = true;
      extraGroups = [ "wheel" ];
      linger = true;
    };
    users.users.bob.isNormalUser = true;
  };

  tests = ./summarizer-room-vm-test.py;
  values = pkgs.writeText "summarizer-room-values.json" (
    builtins.toJSON {
      inherit (kernel) series;
      inherit model;
      bin = "${pkgs.coreutils}/bin";
      bash = "${pkgs.bash}/bin/bash";
      python = "${pkgs.python3}/bin/python3";
    }
  );
}
