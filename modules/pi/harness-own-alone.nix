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
#   (harness/lib/internal/workplace/change-host.ts), how its token is
#   asked for and handed on
#   (harness/lib/internal/workplace/change-host-token.ts), the key's command
#   (harness/host/service/settings.ts) and the real-model soak's base
#   (harness/tests/host/soak/upstream/soak-upstream.ts) are read through,
#   the programs a fence's nest runs
#   (harness/lib/internal/workplace/nest-programs.ts), where a cloud
#   machine keeps what its sessions share
#   (harness/lib/internal/workplace/room.ts) and the list commits bound
#   for a public remote are read against
#   (harness/lib/internal/workplace/public-commits.ts);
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
      section = "workplace";
      key = "nestPrograms";
      says = "the programs a fence's nest runs outside its Landlock";
    }
    {
      section = "workplace";
      key = "changeHostToken";
      says = "how a fence's token is asked for and handed on";
    }
    {
      section = "workplace";
      key = "room";
      says = "where a cloud machine keeps what its sessions share";
    }
    {
      section = "workplace";
      key = "publicCommits";
      says = "the list commits bound for a public remote are read against";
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

  # What of `settings` declares `row`, by the name a person wrote, or
  # null where nothing does. Its key is there at all, a null or an
  # empty list included, since either laid in the home's own config
  # turns a setting off and laid elsewhere turns nothing off. Or its
  # section, or `sections` itself, is there and no set, which at the
  # home's own config would take every key under it away: that is
  # named, as the keys under it were never written. Sections, or a
  # workplace section, that are no set fail the shape too
  # (harness-hidden.nix), so a machine declaring one so is refused
  # twice, and mends the shape first.
  declaredBy =
    settings: row:
    let
      sections = settings.sections or { };
      section = sections.${row.section};
    in
    if !builtins.isAttrs sections then
      "sections as no set"
    else if !(sections ? ${row.section}) then
      null
    else if !builtins.isAttrs section then
      "sections.${row.section} as no set"
    else if section ? ${row.key} then
      name row
    else
      null;

  declared = settings: lib.filter (row: declaredBy settings row != null) rows;

  # What of `settings` declares a row, each said once, in the list's
  # order.
  names = settings: lib.unique (lib.filter (said: said != null) (map (declaredBy settings) rows));

  # A config home without its closing strokes, as two spellings of one
  # folder differ by them alone.
  unstroked =
    home:
    let
      shorter = lib.removeSuffix "/" home;
    in
    if shorter == home || shorter == "" then home else unstroked shorter;

  # Whether a config home at `configHome` is the home's own at
  # `ownConfigHome`, its closing strokes aside. A link that leads
  # to the same folder is another spelling Nix can't see, so a machine
  # naming one is refused and told to name the home's own.
  atOwn = configHome: ownConfigHome: unstroked configHome == ownConfigHome;
in
{
  inherit
    rows
    name
    declared
    names
    atOwn
    ;

  # Whether a machine declaring `settings` with its config home at
  # `configHome` and its home's own at `ownConfigHome` is refused: it
  # declares a row, and would write it elsewhere than where it is read.
  # The settings module asks this and `refusal` of the same three, and
  # counts nothing itself.
  refuses =
    {
      settings,
      configHome,
      ownConfigHome,
    }:
    declared settings != [ ] && !atOwn configHome ownConfigHome;

  # The refusal for a machine declaring `settings` with its config home
  # at `configHome` and its home's own at `ownConfigHome`. It says what
  # the home's own file goes on saying, never what a value would do,
  # since a null or an empty list declared is a setting turned off that
  # stays on.
  refusal =
    {
      settings,
      configHome,
      ownConfigHome,
    }:
    "jitsusama.pi.harness.settings declares ${lib.concatStringsSep ", " (names settings)}, which the harness reads from ${ownConfigHome}/pi/agentic-harness.pi/config.json alone, and xdg.configHome is ${configHome}, where these settings are written. Nothing would read them there, so that file, as an earlier switch or a hand left it, and not this machine's settings, would go on saying ${
      lib.concatMapStringsSep "; " (row: row.says) (declared settings)
    }. Leave xdg.configHome at ${ownConfigHome} on this machine, or declare none of them and lay what each is to say in that file by hand, outside the fence.";
}
