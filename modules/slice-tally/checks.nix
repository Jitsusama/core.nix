# The checks of slice-tally, which checks.nix gathers with every other folder's: that
# its table only counts, and what its reader says over groups made for it. The opening
# comment of checks.nix says what each kind of check proves.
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
  machine = bareNixos [ self.nixosModules.slice-tally ];
  table = machine.config.networking.nftables.tables.slice-tally.content;
  trimmed = map lib.trim (lib.splitString "\n" table);
  lines = lib.filter (line: line != "" && !(lib.hasPrefix "#" line)) trimmed;

  # The table that only counts by group, line for line and in order: a set of each
  # kind at each depth; a hooked chain before the firewall that accepts everything,
  # turns first for a link that never leaves the machine, and else adds the packet's
  # group to its own kind's sets; and the chain it turns to, which adds to that kind's
  # sets of here. Any other line fails the check, so a rule that decides a packet's
  # fate, in any words, fails it, as does a rule that counts to another kind's set, or
  # counts a packet on a link of the machine's own before it turns.
  kinds = [
    "sent"
    "received"
    "sent_here"
    "received_here"
  ];
  depths = [
    "4"
    "5"
  ];
  within = ''{ "lo", "virbr*", "vnet*", "tap*", "podman*", "veth*", "docker*", "br-*" }'';
  sets = lib.concatMap (
    kind:
    lib.concatMap (depth: [
      "set ${kind}${depth} {"
      "typeof socket cgroupv2 level ${depth}; size 65535;"
      "flags dynamic, timeout; timeout 3650d; counter;"
      "}"
    ]) depths
  ) kinds;
  adding = kind: map (depth: "add @${kind}${depth} { socket cgroupv2 level ${depth} }") depths;
  chain = name: rules: [ "chain ${name} {" ] ++ rules ++ [ "}" ];
  hooked =
    {
      name,
      hook,
      link,
      kind,
      here,
    }:
    chain name (
      [
        "type filter hook ${hook} priority -400; policy accept;"
        "${link} ${within} goto ${here}"
      ]
      ++ adding kind
    )
    ++ chain here (adding "${kind}_here");
  wanted =
    sets
    ++ hooked {
      name = "leaving";
      hook = "output";
      link = "oifname";
      kind = "sent";
      here = "out_here";
    }
    ++ hooked {
      name = "arriving";
      hook = "input";
      link = "iifname";
      kind = "received";
      here = "in_here";
    };
  # The first line that isn't the one wanted in its place, or the one past the end.
  line = at: list: if at < lib.length list then lib.elemAt list at else "no line";
  first = lib.lists.findFirstIndex (at: line at lines != line at wanted) null (
    lib.range 0 (lib.max (lib.length lines) (lib.length wanted))
  );
  # The links that never leave the machine are the tally's own, each way, so the two
  # agree on what crossed the line.
  tally = builtins.readFile ../tally/tally.nft;
  apart = lib.filter (link: !(lib.hasInfix "${link} ${within} return" tally)) [
    "oifname"
    "iifname"
  ];
  problems =
    lib.optional (first != null)
      "Line ${toString (first + 1)} of the table, comments aside, is «${line first lines}» where a table that only counts holds «${line first wanted}»."
    ++
      lib.optional (apart != [ ])
        "The links within the machine aren't the tally's by ${lib.concatStringsSep " and " apart}: ${within}";
in
# What follows needs Linux to build, since it builds a NixOS machine's firewall rules.
onLinux {
  # The slice tally only counts: its table is, line for line, the one a count by group
  # holds, so its two hooks come before the firewall and let everything through, each
  # set is added to by one rule, in the chain of its own kind, and the links it holds as
  # within the machine are the tally's. The ruleset with it loads in nft but for the
  # rules that match a group, which nftables.service's rules check while they build.
  slice-tally-only-counts =
    if problems == [ ] then
      pkgs.runCommandLocal "slice-tally-only-counts" { } ''
        echo ${machine.config.systemd.units."nftables.service".unit} >"$out"
      ''
    else
      failure "slice-tally-only-counts" (lib.concatStringsSep "\n" problems);

  # The reader, over control groups made for it and an nft standing in for the
  # firewall's, says each standing group by its path with its counts and since when
  # they run, which a sleep doesn't move; takes out the elements of a group that has
  # ended and no other; takes nothing out where it is shown no control groups; and
  # leaves its file as it was where the firewall is down or its listing can't be read
  # or trusted.
  slice-tally-says-the-groups-that-stand =
    pkgs.runCommandLocal "slice-tally-says-the-groups-that-stand" { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        ${lib.getExe pkgs.bash} ${./reads-test.sh} ${./slice-tally-read.sh} ${./said.jq}
        touch $out
      '';
}
