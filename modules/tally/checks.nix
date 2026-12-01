# The checks of tally, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  self,
  ...
}:
let
  table =
    (bareNixos [
      self.nixosModules.tally
      { jitsusama.tally.vpns = [ "wg0" ]; }
    ]).config.networking.nftables.tables.tally.content;
  lines = lib.splitString "\n" table;
  # What a rule says when it decides a packet's fate rather than counting it.
  deciding = [
    "drop"
    "reject"
    "queue"
    "set"
    "dnat"
    "snat"
    "masquerade"
    "redirect"
    "tproxy"
    "dup"
    "fwd"
  ];
  # Comments and the set's own declaration aren't rules.
  rules = lib.filter (
    line: !(lib.hasPrefix "#" (lib.trim line)) && !(lib.hasPrefix "set " (lib.trim line))
  ) lines;
  decides = lib.filter (
    line: lib.any (verb: lib.elem verb (lib.splitString " " (lib.trim line))) deciding
  ) rules;
  chains = lib.filter (line: lib.hasInfix "type filter hook" line) rules;
  passing = lib.filter (line: lib.hasSuffix "policy accept;" line) chains;
in
{
  # The tally only counts: none of its rules drops, rejects, queues, marks,
  # sets a priority or rewrites an address, each of its three chains lets
  # everything through, and a VPN named for it is in its set.
  tally-only-counts = holds "tally-only-counts" (
    if decides != [ ] then
      "A tally rule decides a packet: ${lib.concatStringsSep "; " decides}"
    else if lib.length chains != 3 || passing != chains then
      "The tally's chains aren't three that accept: ${lib.concatStringsSep "; " chains}"
    else
      "The VPN named isn't in the tally's set."
  ) (decides == [ ] && lib.length chains == 3 && passing == chains && lib.hasInfix ''"wg0"'' table);
}
