# The checks of the hardware report, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  bareNixos,
  exampleLaptop,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # The hardware report, built, which runs shellcheck over it.
  hardware-report = pkgs.callPackage ./package.nix { };

  # The report ends well and writes every part where nearly nothing it
  # asks is there, as on a machine missing a device or a service, with a
  # command's exit beside one that failed; it answers its help and
  # refuses a second folder (writes-every-part.sh). What each command says
  # on a real laptop is read there, beside the machine's checklist.
  hardware-report-writes-every-part = pkgs.runCommandLocal "hardware-report-writes-every-part" {
    report = lib.getExe (pkgs.callPackage ./package.nix { });
  } (builtins.readFile ./writes-every-part.sh);

  # A machine that imports the module has the command on its path, as
  # every laptop does by its role, and one that doesn't has none: the
  # module is one line, and nothing else would say it stopped installing
  # what it is named for, or that the role let it go.
  a-machine-that-reports-its-hardware-has-the-command =
    let
      named = machine: map lib.getName machine.config.environment.systemPackages;
      has = machine: lib.elem "hardware-report" (named machine);
      imports = bareNixos [ self.nixosModules.hardware-report ];
    in
    holds "a-machine-that-reports-its-hardware-has-the-command"
      "A machine with nixosModules.hardware-report, or the example laptop, lacks the command."
      (has imports && has exampleLaptop && !has (bareNixos [ ]));
}
