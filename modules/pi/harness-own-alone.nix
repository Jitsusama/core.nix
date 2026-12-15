# The settings the harness reads from the home folder's own config alone,
# `~/.config/pi/agentic-harness.pi/config.json`, the one file its fence
# keeps from every command, whatever config home it is started with, and
# which of them a machine's settings declare. A machine that declares one
# with its config home anywhere else writes it where nothing reads it,
# so its build is refused (harness-settings.nix) by what this says.
#
# The list is kept by hand beside the harness's readers, which no check
# ties to it:
#
# - harness/lib/internal/fence/fence-hidden.ts, the places hidden;
# - harness/lib/internal/workplace/own-config.ts, which the change host
#   (harness/lib/internal/workplace/change-host.ts), the key's command
#   (harness/host/service/settings.ts) and the real-model soak's base
#   (harness/tests/host/soak/upstream/soak-upstream.ts) are read through;
# - harness/lib/internal/fence/fence-repository-homes.ts, the
#   repository homes outside the home folder;
# - harness/lib/core/work/node-frees-config.ts, the node's word.
#
# A setting the harness comes to read so, and this doesn't name, builds
# with its config home moved.
{ lib }:
let
  # Each by its section, its key and what it says, as the refusal names
  # what the home's own file would go on saying in this machine's place.
  rows = [
    {
      section = "workplace";
      key = "hidden";
      says = "the places hidden from fenced commands";
    }
    {
      section = "workplace";
      key = "changeHost";
      says = "the host a fence's token is minted for";
    }
    {
      section = "workplace";
      key = "tokenCommand";
      says = "the command a host resolves its key by";
    }
    {
      section = "workplace";
      key = "modelProxy";
      says = "the base a real-model soak sends its requests to";
    }
    {
      section = "fence";
      key = "repositoryHomes";
      says = "the repository homes kept read-only outside the home folder";
    }
    {
      section = "work";
      key = "nodeWordFrees";
      says = "whether a node's word frees a tree outright";
    }
  ];

  name = row: "sections.${row.section}.${row.key}";

  # Whether `settings` declare `row`: its key is there at all, a null or
  # an empty list included, since either laid in the home's own config
  # turns a setting off and laid elsewhere turns nothing off; or its
  # section is there and no set, which at the home's own config would
  # take every key of it away.
  declares =
    settings: row:
    let
      sections = settings.sections or { };
      section = sections.${row.section};
    in
    builtins.isAttrs sections
    && sections ? ${row.section}
    && (!builtins.isAttrs section || section ? ${row.key});
in
{
  inherit rows name;

  # The rows `settings` declare, in the list's order.
  declared = settings: lib.filter (declares settings) rows;

  # The refusal for a machine declaring `declared` with its config home
  # at `configHome` and its home's own at `ownConfigHome`. It says what
  # the home's own file goes on saying, never what a value would do,
  # since a null or an empty list declared is a setting turned off that
  # stays on.
  refusal =
    {
      declared,
      configHome,
      ownConfigHome,
    }:
    "jitsusama.pi.harness.settings declares ${
      lib.concatMapStringsSep ", " name declared
    }, which the harness reads from ${ownConfigHome}/pi/agentic-harness.pi/config.json alone, and xdg.configHome is ${configHome}, where these settings are written. Nothing would read them there, so that file, as an earlier switch or a hand left it, and not this machine's settings, would go on saying ${
      lib.concatMapStringsSep "; " (row: row.says) declared
    }. Leave xdg.configHome at ${ownConfigHome} on this machine, or declare none of them and lay what each is to say in that file by hand, outside the fence.";
}
