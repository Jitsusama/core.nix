# The harness's reader of its own sessions' logs (scripts/pi-recall.ts),
# which a mycelium node runs to answer a search of what this machine's
# sessions wrote (../../mycelium/node-readers/recalls.nix). A node runs
# its reader outside any session's fence, so the reader is the
# harness's source at a pinned revision, laid out in the store as
# pi-fence's is (../fence-run/package.nix) and run by the store's
# node, where no
# fenced command can write it. The version pi-packages installs lies
# under the account's home, which the switch warns of. Moving the pin
# takes the reader as it then stands, and with it what it reads of a log
# as the harness then writes one.
{
  bash,
  fetchFromGitHub,
  fetchurl,
  lib,
  nodejs,
  runCommandLocal,
}:
let
  harness = fetchFromGitHub {
    owner = "Jitsusama";
    repo = "agentic-harness.pi";
    rev = "69e2bfc9a2688c2d1e3a66b81ca5bb51ddbc6b71";
    hash = "sha256-fuJrMSrkxAWvmdxrWfcDhgjHBFniXfaydPNpp+EIdls=";
  };
  # The reader loads yaml, by way of what reads a quest's documents, and
  # nothing else it didn't come with. It is the version the harness's
  # pnpm-lock.yaml locks at this pin, which the build below holds it to,
  # as pi-fence's is held.
  yamlVersion = "2.9.0";
  yaml = fetchurl {
    url = "https://registry.npmjs.org/yaml/-/yaml-${yamlVersion}.tgz";
    hash = "sha256-AI+iBMsbpwDgJyugRau/Cab/5jRW6BRrqXysbCrR75E=";
  };
  # Node looks for a package in node_modules beside the real path of the
  # file importing it, so the harness is copied in beside it, not linked.
  program = runCommandLocal "pi-recall-harness" { } ''
    ${lib.getExe bash} ${../fence-run/harness.sh} ${harness} ${yaml} ${yamlVersion} $out
  '';
in
# The reader's words as a node is handed them: the store's node, told
# not to warn of the harness's package.json at every search, and the
# reader, each path its own store path.
lib.extendDerivation true {
  inherit harness;
  words = [
    (lib.getExe nodejs)
    "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
    "${program}/scripts/pi-recall.ts"
  ];
} program
