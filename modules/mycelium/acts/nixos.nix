# A named act's road on NixOS (system.nix beside this says what an act
# is): a unit for each, which runs the act's one program as root and ends,
# and one polkit rule that lets the node's account start those units and
# no other, with no password. The unit takes nothing from whoever starts
# it, so the account reaches root's hands only as far as the commands the
# machine named. Without the rule systemd lets only root start a unit.
# An act the node's own account does (`as = "account"`) has no unit and
# no place in the rule: system.nix links its one program.
{ config, lib, ... }:
let
  cfg = config.jitsusama.mycelium;
  acts = lib.filterAttrs (_: act: act.as == "root") cfg.acts;
  units = map (name: "mycelium-act-${name}.service") (lib.attrNames acts);
in
{
  config = lib.mkIf (acts != { }) {
    systemd.services = lib.mapAttrs' (
      name: act:
      lib.nameValuePair "mycelium-act-${name}" {
        description = "mycelium's act ${name}: ${act.says}";
        # A switch that lands while an act runs leaves it to end: stopped
        # and started again there, it would run a second time unasked.
        restartIfChanged = false;
        serviceConfig = {
          Type = "oneshot";
          ExecStart = "${act.program}";
          # A oneshot has no end of its own, and the account can't stop
          # one, so the machine ends an act that outlasts what it names.
          TimeoutStartSec = act.lasts;
        };
      }
    ) acts;

    security.polkit.enable = true;
    # The rule is JavaScript in its own file, written with a made-up
    # account and unit that the machine's own stand in for here, each as
    # JSON, which JavaScript reads as it is.
    security.polkit.extraConfig =
      builtins.replaceStrings
        [ ''"the-nodes-account"'' ''["the-acts-units"]'' ]
        [ (builtins.toJSON cfg.account) (builtins.toJSON units) ]
        (builtins.readFile ./start.rules);
  };
}
