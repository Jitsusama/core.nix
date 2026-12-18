# The program that says a pi host was left down (host-down.sh says how).
# It is built here, apart from host.nix's unit that runs it, so that what
# is asked ahead of the saying (harness-swap/home.nix) ends as the very
# program the unit would have run.
{ pkgs }:
pkgs.writeShellApplication {
  name = "pi-host-down";
  runtimeInputs = [
    pkgs.systemd
    pkgs.libnotify
  ];
  text = builtins.readFile ./host-down.sh;
}
