# The checks of tally, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareNixos,
  failure,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  # The shaper names the VPN, as a machine with both does, so the tally's own default
  # has to carry it over.
  machine = bareNixos [
    self.nixosModules.shaper
    self.nixosModules.tally
    { jitsusama.shaper.vpns = [ "wg0" ]; }
  ];
  table = machine.config.networking.nftables.tables.tally.content;
  trimmed = map lib.trim (lib.splitString "\n" table);
  lines = lib.filter (line: line != "" && !(lib.hasPrefix "#" line)) trimmed;
  counters = map (line: lib.head (lib.match "counter ([a-z_]+) \\{ }" line)) (
    lib.filter (line: lib.match "counter [a-z_]+ \\{ }" line != null) lines
  );
  # Every word a counting rule may say. A word outside it fails the check, so a rule
  # that decides a packet's fate, by a verb this list never thought of, fails too.
  vocabulary = [
    "{"
    "}"
    "="
    ","
    ";"
    "set"
    "vpns"
    "type"
    "ifname"
    "elements"
    "chain"
    "leaving"
    "arriving"
    "through"
    "towards"
    "filter"
    "hook"
    "output"
    "input"
    "forward"
    "priority"
    "-400"
    "policy"
    "accept"
    "oifname"
    "iifname"
    "@vpns"
    "meta"
    "l4proto"
    "tcp"
    "udp"
    "icmp"
    "ipv6-icmp"
    "skuid"
    "0"
    "counter"
    "name"
    "return"
    "goto"
  ]
  ++ counters;
  # A rule's words, its quoted link names aside, with its punctuation as words of its own.
  words =
    line:
    lib.filter (word: word != "" && !(lib.hasPrefix "\"" word)) (
      lib.flatten (lib.split " " (lib.replaceStrings [ ";" "," ] [ " ; " " , " ] line))
    );
  strange = lib.unique (lib.filter (word: !(lib.elem word vocabulary)) (lib.concatMap words lines));
  # The set may hold only the VPN named, which isn't the set's own syntax but a link.
  setLine = lib.findFirst (line: lib.hasPrefix "elements" line) "" lines;
  # Each chain's rules, so a counting rule can be held to end its chain or return.
  chains = map (block: lib.filter (line: line != "}") (lib.drop 1 (lib.splitString "\n" block))) (
    lib.drop 1 (lib.splitString "\nchain " (lib.concatStringsSep "\n" lines))
  );
  counting = lib.concatMap (
    rules:
    lib.filter (rule: lib.hasInfix "counter name" rule && !(lib.hasSuffix "return" rule)) (
      lib.init rules
    )
  ) chains;
  uses = name: lib.count (line: lib.hasInfix "counter name ${name}" line) lines;
  unused = lib.filter (name: uses name != 1) counters;
  # The three hooks, each before raw, conntrack and the firewall, and accepting all.
  hooks = lib.filter (line: lib.hasPrefix "type filter" line) lines;
  hooked = map (hook: "type filter hook ${hook} priority -400; policy accept;") [
    "output"
    "input"
    "forward"
  ];
  accepting = hooks == hooked;
  # set and priority are words only the set's own line and the hooks may say, since
  # "meta priority set" would change a packet.
  stray = lib.filter (
    line:
    line != "set vpns {"
    && !(lib.elem line hooked)
    && (lib.elem "set" (words line) || lib.elem "priority" (words line))
  ) lines;
  # Each chain ends on a counter that takes whatever its rules above let by, so the
  # kinds add up to everything that reached the chain.
  unending = lib.filter (
    rules: rules == [ ] || lib.match "counter name [a-z_]+" (lib.last rules) == null
  ) chains;
  joined = lib.concatStringsSep "; ";
  problems =
    lib.optional (strange != [ ]) "A tally rule says what counting never does: ${toString strange}"
    ++ lib.optional (stray != [ ]) "A tally rule sets or ranks a packet: ${joined stray}"
    ++ lib.optional (!accepting) "The hooked chains aren't the three at -400: ${joined hooks}"
    ++ lib.optional (unending != [ ]) "A chain doesn't end on its catch-all counter"
    ++ lib.optional (counting != [ ]) "A counted packet is counted again: ${joined counting}"
    ++ lib.optional (unused != [ ]) "A counter isn't counted by one rule: ${toString unused}"
    ++ lib.optional (setLine != ''elements = { "wg0" }'') "VPNs aren't the shaper's: ${setLine}";
in
# What follows needs Linux to build, since it builds a NixOS machine's firewall rules.
onLinux {
  # The tally only counts: every word of its rules is one a counting rule says, its
  # three hooks come before the firewall and let everything through, a packet is
  # counted once in each chain, which ends on a counter for whatever is left, by one
  # counter of each kind, and its VPNs default to the shaper's. The ruleset with them
  # loads in nft, which nftables.service's rules check while they build.
  tally-only-counts =
    if problems == [ ] then
      pkgs.runCommandLocal "tally-only-counts" { } ''
        echo ${machine.config.systemd.units."nftables.service".unit} >"$out"
      ''
    else
      failure "tally-only-counts" (lib.concatStringsSep "\n" problems);
}
