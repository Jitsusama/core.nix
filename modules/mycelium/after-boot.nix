# Whether a machine's nodes begin no session again after a boot
# (home.nix's `bootBeginsNone`), and the word that tells each node so in
# its service's environment. It changes only when who brings a person's
# sessions back after a boot does, apart from how a node is run.
{
  config,
  lib,
  isLinux,
}:
let
  cfg = config.jitsusama.mycelium;
  # Whether the account runs the desktop's shell, which brings its
  # person's sessions back after a boot itself, each through the node,
  # with a window (modules/quickshell's Sessions.qml). The shell is a
  # systemd unit, so no Mac runs one.
  shellBringsBack = isLinux && config.systemd.user.services ? quickshell;
in
{
  options.bootBeginsNone = lib.mkOption {
    type = lib.types.bool;
    default = shellBringsBack;
    defaultText = lib.literalExpression "whether the account runs the desktop's shell";
    example = false;
    description = ''
      Whether each of this machine's nodes begins no session again
      after a boot. A node that knows the word begins again the
      sessions the boot before it ended, each held with no window, and
      the desktop's shell brings its person's sessions back too, with
      windows it can't yet give to one the node began. So a machine
      whose account runs that shell tells its nodes to begin none: each
      session the boot ended is kept and told as ever, and the shell,
      or a hand, begins it. By default set where the account runs the
      shell and unset elsewhere, so a machine nobody sits at, such as a
      room, has its node bring its sessions back. The word is said in
      the node's environment, as `MYCELIUM_BOOT_BEGINS_NONE`, rather
      than as a flag: a build from before the flag reads past it, where
      a flag would end that build as it starts, so a node its link
      starts as an older build is told safely. Such a build leaves the
      word in the environment of what it starts, where a newer one
      takes it out. On Linux, where no switch restarts a node, it takes
      hold at each node's next start. It comes off once the shell's
      press reaches a session the node began.
    '';
  };

  # What a node's service adds to its environment: the variable set to
  # one word, since mycelium reads an empty one as unsaid.
  environment = lib.optionalAttrs cfg.bootBeginsNone { MYCELIUM_BOOT_BEGINS_NONE = "1"; };
}
