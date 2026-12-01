# The checks of tally, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareNixos,
  failure,
  lib,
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
  hooks = lib.filter (line: lib.hasPrefix "type filter hook" line) lines;
  accepting = lib.length hooks == 3 && lib.all (lib.hasSuffix "policy accept;") hooks;
  joined = lib.concatStringsSep "; ";
  problems =
    lib.optional (strange != [ ]) "A tally rule says what counting never does: ${toString strange}"
    ++ lib.optional (!accepting) "The hooked chains aren't three that accept all: ${joined hooks}"
    ++ lib.optional (counting != [ ]) "A counted packet is counted again: ${joined counting}"
    ++ lib.optional (unused != [ ]) "A counter isn't counted by one rule: ${toString unused}"
    ++ lib.optional (setLine != ''elements = { "wg0" }'') "VPNs aren't the shaper's: ${setLine}";
in
{
  # The tally only counts: every word of its rules is one a counting rule says, its
  # three hooked chains let everything through, a packet is counted once in each, by
  # one counter of each kind, and its VPNs default to the shaper's. The ruleset with
  # them loads in nft, which nftables.service's rules check while they build.
  tally-only-counts =
    if problems == [ ] then
      pkgs.runCommandLocal "tally-only-counts" { } ''
        echo ${machine.config.systemd.units."nftables.service".unit} >"$out"
      ''
    else
      failure "tally-only-counts" (lib.concatStringsSep "\n" problems);
}
