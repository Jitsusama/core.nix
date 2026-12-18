# rests-on-battery, the look a unit that rests off the charger is asked
# by before it starts (rests-on-battery.sh), with systemd's own reading of
# the charger on its path. A package of its own so a program that starts
# its work some other way than by a timer, as the second copy's answer to
# its keeper does, asks the same look.
{
  coreutils,
  systemd,
  writeShellApplication,
}:
writeShellApplication {
  name = "rests-on-battery";
  runtimeInputs = [
    coreutils
    systemd
  ];
  text = builtins.readFile ./rests-on-battery.sh;
}
