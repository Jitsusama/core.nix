# The checks of the looks module, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  graphical,
  lib,
  macWorkstation,
  onLinux,
  pkgs,
  workstation,
  ...
}:
let
  program = lib.getExe (pkgs.callPackage ./package.nix { });
  # Compared as plain words: a pattern may hold no store path's context.
  plain = builtins.unsafeDiscardStringContext;
  named =
    home: lib.filter (package: (package.meta.mainProgram or "") == "look-whole") home.home.packages;
  # Whether an account's path holds the very program the doors run.
  onPath = home: lib.any (package: plain (lib.getExe package) == plain program) (named home);
  # The launcher runs it by the name its Options give it, lookWhole.
  options = plain (account graphical).xdg.configFile."quickshell/Options.qml".text;
  shells = lib.hasInfix "lookWhole: \"${plain program}\"" options;
  # A Mac's is built for a Mac, so it is held by its name alone.
  lacking = lib.attrNames (
    lib.filterAttrs (_: has: !has) {
      "a workstation" = onPath (account workstation);
      "a desktop" = onPath (account graphical);
      "a Mac workstation" = named (account macWorkstation) != [ ];
    }
  );
  unlaid = lib.concatMapStrings (
    who: "echo 'the account of ${who} has no look-whole'; exit 1\n"
  ) lacking;
in
onLinux {
  # The whole file a look from another machine names is copied out of its
  # quest's folder by look-whole only where no part of its path is a link,
  # it is a plain file of at most 5 MiB and its bytes are the ones the look
  # named, through each of those (look-whole-doors.sh), with no tool on its
  # path but what it brings, and a copy an earlier Open made is left as it
  # was where it isn't. Each ending that copies nothing says why and, under
  # it, what works from where its asker stands: the call that does, or that
  # no call here does and who is told. The program run through them is the one the shell's
  # Options name as lookWhole and the one on the path of each account a
  # portal runs under, a Mac's by its name, so the launcher and a program in
  # a terminal take a file by the one rule. The whole is cut at a minute.
  a-looks-whole-file-is-copied-through-no-link =
    pkgs.runCommandLocal "a-looks-whole-file-is-copied-through-no-link" { }
      ''
        ${lib.optionalString (!shells) "echo 'the shell runs another than ${program}'; exit 1"}
        ${unlaid}
        ${pkgs.coreutils}/bin/timeout 60 ${pkgs.bash}/bin/bash \
          ${./look-whole-doors.sh} ${program}
        touch $out
      '';
}
